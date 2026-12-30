//! Everything that reads the game folder: mods, resource packs, shader packs and datapacks, the launcher's
//! versions, and how the mods hang together. What it finds is `model.rs`, the checks that turn it into a list of
//! problems `checks.rs`. No network here — that lives in `net/`.

use super::checks::check;
use super::model::{Config, Item, Kind, Local, Profile, Report, mark_key};
use super::prefs::{home, load_channel, load_marks};
pub use super::version_file::version_profile;
use crate::game::jar::{asset_names, entry, json, pack_meta, read_mod};
use crate::game::version::cmp_ver;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufReader, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
use std::time::Instant;

/// Is the game open right now (`os::game_running`): its jar or a mod held open, or a Java program in its folder.
pub fn game_running(root: &Path, p: &Profile) -> bool {
    crate::os::game_running(root, &p.game_jar(root))
}

/// The main mod at the top of an add-on chain.
pub fn root(r: &Report, mut i: usize) -> usize {
    for _ in 0..8 {
        match r.parent.get(i).copied().flatten() {
            Some(p) => i = p,
            None => break,
        }
    }
    i
}

/// Who needs whom, and which mods are add-ons. An add-on either names its parent (Mod Menu),
/// or requires a mod that is not a library — Sodium Extra -> Sodium, Voxygen -> Voxy.
pub fn relations(r: &mut Report) {
    let n = r.items.len();
    let mixed = r.ambiguous_loader();
    let loaded = |it: &Item| !mixed && it.kind == Kind::Mod && it.enabled && r.profile.accepts(it) && !r.profile.skips(&it.local);
    // id -> the file providing it. The mod's own file comes before the ones that have it packed inside; of several, the
    // one with the newer copy.
    let mut best: HashMap<&str, (usize, &str)> = HashMap::new();
    for (i, it) in r.items.iter().enumerate().filter(|(_, it)| loaded(it)) {
        for (id, v) in &it.local.provides {
            let own = |i: usize| r.items[i].local.id == *id;
            let (p, had) = best.entry(id).or_insert((i, v));
            if own(i).cmp(&own(*p)).then_with(|| cmp_ver(v, had)).is_gt() {
                (*p, *had) = (i, v);
            }
        }
    }
    let provider: HashMap<&str, usize> = best.into_iter().map(|(id, (i, _))| (id, i)).collect();
    // Two switched-on copies of one mod: the game loads only one, so the older is a spare that should go
    // (see `check`). Updating it would only make one more copy of the newer one.
    let mut newest: HashMap<&str, usize> = HashMap::new();
    for (i, it) in r.items.iter().enumerate().filter(|(_, it)| loaded(it) && !it.local.id.is_empty()) {
        keep_newer(&mut newest, &it.local.id, i, &r.items);
    }
    let copy_of: Vec<Option<usize>> =
        r.items.iter().enumerate().map(|(i, it)| newest.get(it.local.id.as_str()).copied().filter(|&k| loaded(it) && k != i)).collect();
    let (mut requires, mut needed_by) = (vec![Vec::new(); n], vec![Vec::new(); n]);
    for (i, it) in r.items.iter().enumerate().filter(|(_, it)| loaded(it)) {
        let find = |id: &str| provider.get(id).copied().filter(|&p| p != i);
        let mut hard: Vec<usize> = it.needs().filter_map(|d| find(&d.id)).collect();
        hard.dedup();
        for p in hard.iter().copied().chain(it.local.optional.iter().filter_map(|id| find(id))) {
            if !needed_by[p].contains(&i) {
                needed_by[p].push(i);
            }
        }
        requires[i] = hard;
    }
    let library = libraries(r, &requires);
    let parent = parents(r, &provider, &requires, &library);
    for (it, copy) in r.items.iter_mut().zip(&copy_of) {
        if copy.is_some() || r.profile.unconfirmed {
            it.update = None;
        }
    }
    let series = families(&r.items);
    (r.requires, r.needed_by, r.parent, r.copy_of, r.series) = (requires, needed_by, parent, copy_of, series);
    for (it, lib) in r.items.iter_mut().zip(library) {
        it.library = lib;
    }
}

/// Of the files that give `id`, `map` keeps the one of the highest version: `i`, if it is newer.
fn keep_newer<'a>(map: &mut HashMap<&'a str, usize>, id: &'a str, i: usize, items: &[Item]) {
    map.entry(id)
        .and_modify(|p| {
            if cmp_ver(&items[i].local.version, &items[*p].local.version).is_gt() {
                *p = i
            }
        })
        .or_insert(i);
}

/// Which files are libraries. A library says so itself (Mod Menu badge). Modrinth's "library" tag alone is weaker:
/// authors also put it on ordinary mods, so it counts only when it is the only tag, or when some installed mod
/// requires the file.
fn libraries(r: &Report, requires: &[Vec<usize>]) -> Vec<bool> {
    r.items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let tags = it.project.as_ref().map_or(&[][..], |p| &p.categories[..]);
            let guess = it.local.library
                || (tags.iter().any(|c| c == "library")
                    && (tags.iter().all(|c| c == "library") || requires.iter().any(|q| q.contains(&i))));
            it.kind == Kind::Mod && r.marks.get(&mark_key(it)).copied().unwrap_or(guess) // the user's mark wins
        })
        .collect()
}

/// The main mod of each add-on. Requiring a mod is not enough to be its add-on (many mods need Mod Menu or
/// Sodium), and neither is the same author (the RPG Series all need Runes, yet they are siblings). An add-on
/// carries the main mod's name in its own (Sodium Extra -> Sodium). Families of siblings are found by `series_of`
/// instead.
fn parents(r: &Report, provider: &HashMap<&str, usize>, requires: &[Vec<usize>], library: &[bool]) -> Vec<Option<usize>> {
    let related = |a: &Item, b: &Item| {
        let (name, id) = (a.name().to_lowercase(), a.local.id.to_lowercase());
        let main = b.name().to_lowercase();
        (main.len() >= 3 && name.contains(&main)) || (b.local.id.len() >= 3 && id.starts_with(&b.local.id))
    };
    let mut parent = vec![None; r.items.len()];
    for (i, it) in r.items.iter().enumerate().filter(|(_, it)| it.kind == Kind::Mod && it.enabled && r.profile.accepts(it)) {
        if !library[i] {
            let find = |id: &str| provider.get(id).copied().filter(|&p| p != i);
            parent[i] = find(&it.local.parent)
                .or_else(|| requires[i].iter().copied().find(|&p| !library[p] && related(it, &r.items[p])));
        }
    }
    // A chain that loops (A -> B -> A) has no main mod: drop it.
    for i in 0..parent.len() {
        let mut j = i;
        for _ in 0..8 {
            j = match parent[j] {
                Some(p) => p,
                None => break,
            };
        }
        if parent[j].is_some() {
            parent[i] = None;
        }
    }
    parent
}

/// Families by name ("Macaw's Bridges", "Macaw's Doors"): a family needs two files of one kind.
fn families(items: &[Item]) -> Vec<Option<String>> {
    let names: Vec<Option<String>> = items.iter().map(|it| series_of(it.name())).collect();
    let mut count: HashMap<(Kind, &str), usize> = HashMap::new();
    for (it, s) in items.iter().zip(&names) {
        if let Some(s) = s {
            *count.entry((it.kind, s.as_str())).or_default() += 1;
        }
    }
    items.iter().zip(&names).map(|(it, s)| s.clone().filter(|s| count[&(it.kind, s.as_str())] > 1)).collect()
}

// ---------- launcher versions ----------

/// Is the launcher's version `id` in place? A version is a folder with its own description: the launcher keeps its
/// lists of versions next to them, and an undone loader install leaves its folder empty.
pub fn version_here(root: &Path, id: &str) -> bool {
    root.join("versions").join(id).join(format!("{id}.json")).is_file()
}

/// All installed versions, and the one the launcher used last. Another launcher's game folder has one: the
/// version and loader that launcher keeps for it.
pub fn profiles(root: &Path) -> (Vec<Profile>, usize) {
    if !root.join("versions").is_dir()
        && let Some(i) = crate::launcher::others::at(root)
    {
        return (vec![i.profile], 0);
    }
    let mut list = Vec::new();
    for e in fs::read_dir(root.join("versions")).into_iter().flatten().flatten() {
        let id = e.file_name().to_string_lossy().into_owned();
        if version_here(root, &id) {
            list.push(version_profile(root, &id));
        }
    }
    list.sort_by(|a, b| (a.loader.is_empty(), &b.id).cmp(&(b.loader.is_empty(), &a.id)));
    // The launcher remembers which version was played last.
    let last = crate::launcher::official::launcher_read(root).ok().and_then(|j| crate::launcher::starter::played_last(&j, root, &list));
    if let Some(sel) = list.iter().position(|p| Some(&p.id) == last.as_ref()) {
        return (list, sel);
    }
    // Sorting is for display. Without evidence of a last launch, the first of several
    // loaders is not grounds for telling the player to remove files.
    if let Some((first, rest)) = list.split_first_mut()
        && rest.iter().any(|p| !p.loader.is_empty() && p.loader != first.loader)
    {
        first.unconfirmed = true;
    }
    (list, 0)
}

/// Resource pack format, data pack format and Java version the game itself declares.
#[allow(clippy::type_complexity)] // three plain numbers, named where the one caller takes them apart
pub(crate) fn game_info(root: &Path, p: &Profile) -> (Option<(u32, u32)>, Option<(u32, u32)>, Option<u32>) {
    let jar = p.game_jar(root);
    let Some(j) = crate::game::jar::open_jar(&jar)
        .and_then(|mut z| entry(&mut z, "version.json"))
        .and_then(|b| json(&b))
    else {
        return (None, None, None);
    };
    let pv = &j["pack_version"];
    let format = |kind: &str| match pv {
        Value::Number(n) => n.as_u64().map(|n| (n as u32, 0)),
        _ => pv[format!("{kind}_major")]
            .as_u64()
            .or(pv[kind].as_u64())
            .map(|m| (m as u32, pv[format!("{kind}_minor")].as_u64().unwrap_or(0) as u32)),
    };
    (format("resource"), format("data"), j["java_version"].as_u64().map(|v| v as u32))
}

// ---------- scanning ----------

/// Scans, asks Modrinth, and reports twice: first the local result, then the full one.
pub fn full_scan(root: &Path, p: &Profile, mut send: impl FnMut(Report, bool)) {
    let t = Instant::now();
    // First: what is changed while the game is read is seen by the next look (`screens::ahead`).
    let files = mark(root);
    let mut r = scan_local(root, p);
    r.files = Some(files);
    relations(&mut r);
    r.configs = configs(root, &r.items);
    let (issues, mut missing) = check(&r, &HashMap::new());
    r.issues = issues;
    crate::game::care::hold(root, &mut r);
    // A server's logs are its own, not the game's: their crashes are not told about.
    let batches = if p.server() { Vec::new() } else { crate::game::changes::batches(root) };
    let crashes = |r: &mut Report| {
        if !p.server() {
            // Looked at first: a crash written while they are read is read again later (`crash::Watch`).
            r.crashes_at = crate::game::crash::stamp(root);
            r.crashes = crate::game::crash::analyse(root, r, &batches);
        }
    };
    crashes(&mut r);
    send(r.clone(), false);
    r.online = Some(crate::net::modrinth::lookup(&mut r.items, p, &r.channel).err().unwrap_or_default());
    if r.online.as_deref() == Some("") {
        crate::net::modrinth::remember(root, &r.items);
        r.gone = crate::net::modrinth::vanished(root, &r.items, p);
    } else {
        // No answer: the names, icons and authors Modrinth gave last time (no updates: they could not come).
        r.remembered = crate::net::modrinth::recall(root, &mut r.items);
    }
    if r.online.as_deref() == Some("") {
        super::rollback::suggest(&mut r, &batches);
        r.loader_latest = crate::net::loaders::loader_latest(&p.loader, &p.mc);
    }
    // Online incompatibilities can rule out a local choice.
    if r.disabled.is_some() { missing = check(&r, &HashMap::new()).1; }
    let mut found = match r.online.as_deref() {
        Some("") => crate::net::modrinth::resolve(&missing),
        _ => HashMap::new(),
    };
    with_fabric_api(&mut found, &missing, p);
    r.missing_titles = found.iter().map(|(id, (_, title))| (id.clone(), title.clone())).collect();
    if r.online.as_deref() == Some("") {
        let (channel, reader, peeks) = (r.channel.clone(), p.reader(), crate::net::peeks::open(root));
        super::causes::settle(&mut r, &mut found, |l| crate::net::modrinth::lacking(l, p, &channel), |v| peeks.one(v, reader, None).ok());
    }
    relations(&mut r); // Modrinth may have marked more libraries
    r.issues = check(&r, &found).0;
    crate::game::care::hold(root, &mut r); // after the check: a problem may still be fixed by updating a pinned mod
    crashes(&mut r);
    r.ms = t.elapsed().as_millis();
    send(r, true);
}

/// Tells whether the files a game is read from changed: names, sizes and times, no content.
pub(crate) fn mark(root: &Path) -> u64 {
    let options = fs::metadata(crate::game::options::path(root)).map_or(0, |m| one_mark((m.len(), m.modified().ok())));
    mark_of(root, &[("mods", 0), ("resourcepacks", 0), ("shaderpacks", 0), ("config", 3)]).wrapping_add(options)
}

/// The same of these folders in it, each looked into so many folders deep.
pub(crate) fn mark_of(root: &Path, folders: &[(&str, u8)]) -> u64 {
    fn dir(at: &Path, depth: u8) -> u64 {
        fs::read_dir(at).into_iter().flatten().flatten().fold(0, |all, e| {
            let path = e.path();
            let one = match e.metadata() {
                Ok(m) if m.is_dir() && depth > 0 => dir(&path, depth - 1).wrapping_add(one_mark(&path)),
                // Asked itself: in the list of the folder above, Windows may have its time from before the last change.
                Ok(m) if m.is_dir() => one_mark((&path, fs::metadata(&path).and_then(|m| m.modified()).ok())),
                Ok(m) => one_mark((&path, m.len(), m.modified().ok())),
                Err(_) => 0,
            };
            all.wrapping_add(one) // in any order
        })
    }
    folders.iter().fold(0, |all, (at, depth)| all.wrapping_add(dir(&root.join(at), *depth)))
}

fn one_mark(of: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}

/// A missing Fabric API can be put in even when Modrinth did not say where it is: its project is known, and while
/// Modrinth does not answer it comes from Fabric's own server (`apply::install`).
fn with_fabric_api(found: &mut HashMap<String, (String, String)>, missing: &[String], p: &Profile) {
    if p.loader == "fabric" && missing.iter().any(|m| m == "fabric-api") {
        found.entry("fabric-api".into()).or_insert_with(|| (crate::net::modrinth::FABRIC_API.into(), "Fabric API".into()));
    }
}

/// The mods' settings files, which mod each belongs to, and the broken ones with their last good text.
pub(super) fn configs(root: &Path, items: &[Item]) -> Vec<Config> {
    let mods: Vec<usize> = (0..items.len()).filter(|&i| items[i].kind == Kind::Mod && !items[i].local.id.is_empty()).collect();
    let names: Vec<(&str, &str)> = mods.iter().map(|&i| (items[i].local.id.as_str(), items[i].local.name.as_str())).collect();
    crate::game::config::check(root)
        .into_iter()
        .map(|(path, broken, before)| {
            // Of two copies of a mod, the one switched on.
            let id = crate::game::config::owner(root, &path, &names).map(|k| names[k].0);
            let owner = id.and_then(|id| mods.iter().copied().filter(|&i| items[i].local.id == id).max_by_key(|&i| items[i].enabled));
            let rel = path.strip_prefix(root.join("config")).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            let good = broken.as_ref().and_then(|_| crate::game::config::good_text(root, &path));
            Config { path, rel, owner, broken, good, before }
        })
        .collect()
}

pub fn scan_local(root: &Path, profile: &Profile) -> Report {
    let t = Instant::now();
    let cache_path = cache_file(root);
    let kept = fs::read(&cache_path).unwrap_or_default();
    let mut cache: HashMap<String, Local> = serde_json::from_slice(&kept).unwrap_or_default();
    if super::prefs::looks(root) {
        cache.retain(|_, l| l.problem.is_empty()); // its words may be in the window's language
    }
    let (mut items, stray, nested) = files(root);
    let sure = read_all(&mut items, &cache, profile.reader());
    let keep: BTreeMap<String, &Local> =
        items.iter().zip(&sure).filter(|(_, sure)| **sure).map(|(i, _)| (i.path.to_string_lossy().into_owned(), &i.local)).collect();
    // In one order each time, and written only when something in it changed.
    let keep = serde_json::to_vec(&keep).unwrap_or_default();
    if keep != kept && !super::prefs::looks(root) {
        let _ = fs::create_dir_all(home(root));
        let _ = fs::write(&cache_path, keep);
    }

    // Which resource packs are switched on, in game order (last one wins).
    let options = crate::game::options::read(root).unwrap_or_default();
    let packs = |list| crate::game::options::packs(&options, list).into_iter().filter_map(|p| p.strip_prefix("file/").map(String::from)).collect::<Vec<_>>();
    let on = packs(crate::game::options::PACKS);
    let shader = active_shader(root);
    for it in items.iter_mut() {
        match it.kind {
            Kind::Pack => it.enabled = on.contains(&it.file),
            Kind::Shader => it.enabled = shader.as_deref() == Some(it.file.as_str()),
            Kind::Mod | Kind::Datapack | Kind::Plugin => {}
        }
    }
    items.sort_by_cached_key(|i| (i.kind as u8, i.name().to_lowercase()));
    let (missing_packs, overlaps) = packs_on(&items, &on);

    let (pack_format, data_format, java) = game_info(root, profile);
    let mut report = Report {
        profile: profile.clone(),
        items,
        pack_format,
        java,
        stray,
        nested,
        missing_packs,
        agreed: packs(crate::game::options::AGREED),
        overlaps,
        marks: load_marks(root),
        channel: load_channel(root),
        data_format,
        amends: super::amend::read(root, profile),
        ..Default::default()
    };
    super::amend::apply(&mut report);
    report.worlds = crate::world::mods::read(root, &report.items);
    report.disabled = super::enable::Inputs::read(root, &mut report).map(std::sync::Arc::new);
    report.ms = t.elapsed().as_millis();
    report
}

/// A same-name replacement can have the same size and whole-second timestamp.
pub(super) fn forget_cached(root: &Path, old: &Path, new: &Path) {
    let file = cache_file(root);
    if let Some(mut entries) = read_json::<HashMap<String, Local>>(&file) {
        entries.remove(old.to_string_lossy().as_ref());
        entries.remove(new.to_string_lossy().as_ref());
        if let Ok(data) = serde_json::to_vec(&entries) {
            let _ = fs::write(file, data);
        }
    }
}

/// Which way of reading a file what is kept of it comes from. Bump it when `Local` gains fields, so old entries are read
/// again (here and in `net::peeks`).
pub(crate) const READ: &str = "v14";

/// Where what the files say is kept between scans. A file's entry keeps a few words in the window's language (what is wrong with it): one
/// cache per language, and the one of another language goes when the language changes.
fn cache_file(root: &Path) -> PathBuf {
    let name = match crate::i18n::current() {
        "ru" => format!("cache-{READ}.json"),
        lang => format!("cache-{READ}-{lang}.json"),
    };
    for e in fs::read_dir(home(root)).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().into_owned();
        if file.starts_with("cache") && file.ends_with(".json") && file != name {
            if super::prefs::looks(root) {
                if file.starts_with(&format!("cache-{READ}")) {
                    return e.path(); // the window's, as good for reading
                }
                continue;
            }
            let _ = fs::remove_file(e.path());
        }
    }
    home(root).join(name)
}

/// The mods, resource packs and shader packs, and the worlds' datapacks, not read yet; the stray files in those
/// folders that are none of them; and the folders inside `mods` with jars in them, with how many.
#[allow(clippy::type_complexity)] // three plain lists, named where the one caller takes them apart
fn files(root: &Path) -> (Vec<Item>, Vec<(Kind, PathBuf)>, Vec<(PathBuf, usize)>) {
    let mut items = Vec::new();
    let mut stray = Vec::new();
    let mut nested = Vec::new();
    for kind in [Kind::Mod, Kind::Pack, Kind::Shader] {
        for e in fs::read_dir(root.join(kind.dir())).into_iter().flatten().flatten() {
            let (path, file) = (e.path(), e.file_name().to_string_lossy().into_owned());
            let (is_dir, low) = (path.is_dir(), file.to_lowercase());
            if theirs(kind, &path) {
                continue;
            }
            let ok = match kind {
                Kind::Mod => !is_dir && (low.ends_with(".jar") || low.ends_with(".jar.disabled")),
                _ => is_dir || low.ends_with(".zip"),
            };
            if kind == Kind::Mod && is_dir {
                let n = jars_in(&path, 3);
                if n > 0 {
                    nested.push((path, n));
                }
                continue;
            }
            if !ok {
                // Iris keeps shader settings in "<pack>.zip.txt", Prism its records of the packs (`launcher::prism`) —
                // those belong there.
                if !is_dir && !(kind == Kind::Shader && (low.ends_with(".txt") || low.ends_with(".pw.toml"))) {
                    stray.push((kind, path));
                }
                continue;
            }
            let enabled = kind != Kind::Mod || low.ends_with(".jar");
            items.push(Item { kind, path, file, enabled, ..Default::default() });
        }
    }
    // Datapacks belong to worlds: saves/<world>/datapacks.
    for w in fs::read_dir(root.join("saves")).into_iter().flatten().flatten() {
        let world = w.file_name().to_string_lossy().into_owned();
        for e in fs::read_dir(w.path().join("datapacks")).into_iter().flatten().flatten() {
            let (path, file) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if (path.is_dir() || file.to_lowercase().ends_with(".zip")) && !theirs(Kind::Datapack, &path) {
                items.push(Item { kind: Kind::Datapack, path, file, enabled: true, world: world.clone(), ..Default::default() });
            }
        }
    }
    (items, stray, nested)
}

/// Whether `path`, in the game's folder for `kind`, is a tool's own and not the player's: Prism's «.index», a mod's cache,
/// «.DS_Store». Not a folder the game reads as a pack all the same: it and Iris do not look at the dot (`PackDetector`,
/// `Iris.isValidShaderpack`).
pub(crate) fn theirs(kind: Kind, path: &Path) -> bool {
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    if !file.starts_with('.') {
        return false; // nearly every file: the disk is not asked
    }
    if !path.is_dir() {
        return dotted(&file);
    }
    let there = |file: &str| !matches!(path.join(file).try_exists(), Ok(false));
    !match kind {
        Kind::Pack | Kind::Datapack => there("pack.mcmeta"),
        Kind::Shader => there("shaders"),
        Kind::Mod | Kind::Plugin => false,
    }
}

/// Whether a name with a dot first is one of a tool's own. An archive's or a jar's is not («.sodium.jar.part» too): the
/// player may look for what is in it.
pub(crate) fn dotted(file: &str) -> bool {
    file.starts_with('.') && !names_archive(file)
}

/// Whether a file's name says there is, or was, an archive or a jar.
pub(crate) fn names_archive(file: &str) -> bool {
    let low = file.to_lowercase();
    [".jar", ".zip", ".rar", ".7z"].iter().any(|e| low.contains(e))
}

/// How many jars a folder holds, `depth` folders down at most.
fn jars_in(dir: &Path, depth: u8) -> usize {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() && depth > 1 => jars_in(&e.path(), depth - 1),
            Ok(t) if t.is_file() => usize::from(e.file_name().to_string_lossy().to_lowercase().ends_with(".jar")),
            _ => 0,
        })
        .sum()
}

/// What every file says about itself, read on all cores: each thread takes the next file in line. A file the cache
/// has with its size and time is not read again. `reader`: for which loader (`Profile::reader`). For each file: may what
/// it says be kept (`read_local`).
pub(crate) fn read_all(items: &mut [Item], cache: &HashMap<String, Local>, reader: &str) -> Vec<bool> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8).min(items.len());
    let list: &[Item] = items;
    let results: Vec<(usize, (Local, bool))> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, AtomicOrdering::Relaxed);
                        let Some(it) = list.get(i) else { break };
                        out.push((i, read_local(it, cache, reader)));
                    }
                    out
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
    });
    let mut sure = vec![false; items.len()];
    for (i, (l, ok)) in results {
        (items[i].local, sure[i]) = (l, ok);
    }
    // One pause for the whole batch, even if a scanner has locked hundreds of new files.
    if cfg!(windows) && items.iter().any(|it| it.local.busy) {
        std::thread::sleep(std::time::Duration::from_millis(200));
        for (i, it) in items.iter_mut().enumerate().filter(|(_, it)| it.local.busy) {
            (it.local, sure[i]) = read_local(it, cache, reader);
        }
    }
    sure
}

/// Of the resource packs switched on (`on`, in game order): the ones not here, and the pairs that change the same
/// files (higher pack, lower pack, files covered).
#[allow(clippy::type_complexity)] // two plain lists, named where the one caller takes them apart
fn packs_on(items: &[Item], on: &[String]) -> (Vec<String>, Vec<(usize, usize, usize)>) {
    let pack_at = |n: &String| items.iter().position(|i| i.kind == Kind::Pack && &i.file == n);
    let missing = on.iter().filter(|n| pack_at(n).is_none()).cloned().collect();
    let order: Vec<usize> = on.iter().filter_map(pack_at).collect();
    let sets: Vec<HashSet<String>> = order.iter().map(|&i| asset_names(&items[i].path)).collect();
    let mut overlaps = Vec::new();
    for a in 0..order.len() {
        for b in 0..a {
            let n = sets[a].intersection(&sets[b]).count();
            if n > 0 {
                overlaps.push((order[a], order[b], n));
            }
        }
    }
    (missing, overlaps)
}

/// What a file says about itself, and whether that may be kept for the next scans: not when the file could not be
/// read just now (`Unread::busy`), nor when its size and time could not be looked at.
fn read_local(it: &Item, cache: &HashMap<String, Local>, reader: &str) -> (Local, bool) {
    let meta = fs::metadata(&it.path).ok();
    let sure = meta.is_some();
    let size = meta.as_ref().map_or(0, |m| m.len());
    let mtime = meta.and_then(|m| m.modified().ok()).map_or(0, crate::time::secs);
    let kept = cache.get(it.path.to_string_lossy().as_ref()).filter(|c| sure && c.size == size && c.mtime == mtime);
    // Read in a server's folder, any file may tell other things: its entry always says so.
    let server = reader.ends_with(" server");
    if let Some(c) = kept.filter(|c| c.read_for == reader || c.read_for.is_empty() && !server) {
        return (c.clone(), true);
    }
    // Read for another loader: only the description is another, the file is the same.
    let sha1 = kept.map(|c| c.sha1.clone()).unwrap_or_default();
    let known = !sha1.is_empty();
    let mut l = Local { size, mtime, sha1, ..Default::default() };
    if let Err(e) = if known { describe(&it.path, it.kind, &mut l, reader) } else { fill(&it.path, it.kind, &mut l, reader) } {
        if e.busy {
            // Discard even a hash obtained before a second open failed.
            return (Local { size, mtime, busy: true, ..Default::default() }, false);
        }
        l.problem = e.why;
    }
    if server {
        l.read_for = reader.into();
    }
    (l, sure)
}

/// What a mod's file that is not in the game yet says of itself, read whole. `path`: where it waits; `file`: its name.
pub(crate) fn read_file(path: &Path, file: &str, reader: &str) -> Local {
    let it = Item { kind: Kind::Mod, path: path.to_path_buf(), file: file.into(), ..Default::default() };
    let read = || read_local(&it, &HashMap::new(), reader).0;
    // A new file is often held by an antivirus for a moment.
    let mut l = read();
    if l.busy {
        std::thread::sleep(std::time::Duration::from_millis(300));
        l = read();
    }
    l.at = Some(path.to_path_buf());
    l
}

/// Why a file told nothing about itself. What is wrong with the file itself is kept in the scan cache: it stays so
/// until the file changes. A file that could not be read just now (`busy`: held by an antivirus or another program,
/// no access, a disk error) is read again by the next scan.
pub(crate) struct Unread {
    pub why: String,
    pub busy: bool,
}

impl From<String> for Unread {
    fn from(why: String) -> Unread {
        Unread { why, busy: false }
    }
}

impl From<std::io::Error> for Unread {
    fn from(e: std::io::Error) -> Unread {
        Unread { busy: passing(&e), why: e.to_string() }
    }
}

/// An error of the system while reading, not of the file: a file cut short or garbled is the file's own.
fn passing(e: &std::io::Error) -> bool {
    !matches!(e.kind(), ErrorKind::UnexpectedEof | ErrorKind::InvalidData)
}

pub(crate) fn fill(path: &Path, kind: Kind, l: &mut Local, reader: &str) -> Result<(), Unread> {
    if path.is_dir() {
        return unpacked(path, kind, l);
    }
    l.sha1 = sha1_file(path)?;
    packed(path, kind, l, reader)
}

/// What a file (or an unpacked pack) says of itself: its name, version, loaders and what it needs. Without its SHA-1,
/// which reads the whole file: alone, for a name to show.
pub(crate) fn describe(path: &Path, kind: Kind, l: &mut Local, reader: &str) -> Result<(), Unread> {
    if path.is_dir() { unpacked(path, kind, l) } else { packed(path, kind, l, reader) }
}

/// An unpacked pack: shader folders need nothing; resource packs need their pack.mcmeta.
fn unpacked(path: &Path, kind: Kind, l: &mut Local) -> Result<(), Unread> {
    if matches!(kind, Kind::Pack | Kind::Datapack) {
        let b = fs::read(path.join("pack.mcmeta")).map_err(|e| Unread { busy: e.kind() != ErrorKind::NotFound && passing(&e), why: t!("scan-file-not-pack") })?;
        pack_meta(&b, l);
    }
    Ok(())
}

/// A file: what its archive says of it.
fn packed(path: &Path, kind: Kind, l: &mut Local, reader: &str) -> Result<(), Unread> {
    let f = File::open(path)?;
    let mut zip = zip::ZipArchive::new(BufReader::new(f))
        .map_err(|e| Unread { busy: matches!(&e, zip::result::ZipError::Io(e) if passing(e)), why: t!("scan-file-broken") })?;
    match kind {
        Kind::Mod => {
            read_mod(&mut zip, l, 0, u64::MAX, reader);
            if l.loaders.is_empty() && crate::own_server::plugins::is_plugin(&mut zip) {
                return Err(t!("scan-plugin-not-mod").into());
            }
        }
        Kind::Pack => match entry(&mut zip, "pack.mcmeta") {
            Some(b) => pack_meta(&b, l),
            None => return Err(t!("scan-file-not-resourcepack").into()),
        },
        Kind::Shader => {
            if !zip.file_names().flatten().any(|n| shader_entry(&n)) {
                return Err(t!("scan-file-not-shader").into());
            }
        }
        Kind::Datapack => match entry(&mut zip, "pack.mcmeta") {
            Some(b) => pack_meta(&b, l),
            None => return Err(t!("scan-file-not-datapack").into()),
        },
        Kind::Plugin => crate::own_server::plugins::meta(&mut zip, l)?,
    }
    Ok(())
}

/// A shader pack's file, as Iris finds one: under a shaders/ folder, at the top or a folder down.
fn shader_entry(name: &str) -> bool {
    name.contains("shaders/")
}

/// What an archive is, told by the names in it (a .zip says nothing by its name).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zip {
    Pack,     // a resource pack: pack.mcmeta at the top
    Datapack, // pack.mcmeta at the top with data/ and no assets/: it belongs in a world
    Shader,   // a shaders/ folder
    Modpack,  // a Modrinth pack (or a world with its mods): its list at the top
    Unknown,
}

/// Which `Zip` the names of an archive's files make. A resource pack may carry shaders of its own
/// (assets/minecraft/shaders/), so its pack.mcmeta is asked about first.
pub fn zip_kind<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> Zip {
    let (mut meta, mut assets, mut data, mut shaders) = (false, false, false, false);
    for n in names {
        let n = n.as_ref();
        if n == crate::share::pack::INDEX {
            return Zip::Modpack;
        }
        meta |= n == "pack.mcmeta";
        assets |= n.starts_with("assets/");
        data |= n.starts_with("data/");
        shaders |= shader_entry(n);
    }
    match (meta, shaders) {
        (true, _) if data && !assets => Zip::Datapack,
        (true, _) => Zip::Pack,
        (false, true) => Zip::Shader,
        (false, false) => Zip::Unknown,
    }
}

/// `zip_kind` of a file: only the archive's list of names is read. A file that is no archive: `Unknown`.
pub fn zip_kind_of(path: &Path) -> Zip {
    crate::game::jar::open_jar(path).map_or(Zip::Unknown, |z| zip_kind(z.file_names().flatten()))
}

pub(crate) fn sha1_file(path: &Path) -> std::io::Result<String> {
    let mut f = File::open(path)?;
    let mut h = Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

/// The shader pack Iris has switched on, if any.
pub fn active_shader(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join("config").join("iris.properties")).ok()?;
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(|v| v.trim().to_string());
    if get("enableShaders").as_deref() == Some("false") {
        return None;
    }
    get("shaderPack").map(|v| crate::game::changes::iris_unescape(&v)).filter(|s| !s.is_empty())
}

/// Without the UTF-8 mark that Windows programs often put at the start of a text file.
pub fn no_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)
}

/// A JSON file (a UTF-8 mark at its start is let through); None when it is not there or not such JSON.
pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(no_bom(&fs::read(path).ok()?)).ok()
}

/// A plain file or folder name from outside (a pack, a friend's list, Modrinth): safe to join to a folder. Not a
/// path, not hidden, and nothing Windows reads otherwise: `C:x.jar` would leave the folder for drive C, `x.jar:y`
/// is a hidden stream of `x.jar`, and a dot or space at the end is dropped by it.
pub fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && !name.starts_with('.')
        && !name.ends_with(['.', ' '])
        && !name.chars().any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
}

/// The family a name puts a mod in: "Archers (RPG Series)" -> "RPG Series", "Fresh Animations: Creepers" ->
/// "Fresh Animations", "Macaw's Bridges" -> "Macaw's". A family of one is no family: callers check the count.
pub fn series_of(name: &str) -> Option<String> {
    let name = name.trim();
    if let Some((_, inner)) = name.strip_suffix(')').and_then(|n| n.rsplit_once('(')) {
        let low = inner.trim().to_lowercase();
        let loader = ["fabric", "forge", "neoforge", "quilt", "fabric/forge", "unofficial", "port"].contains(&low.as_str());
        if !loader && !low.starts_with(|c: char| c.is_ascii_digit()) && !low.is_empty() {
            return Some(inner.trim().to_string());
        }
    }
    if let Some((head, _)) = name.split_once(": ").or_else(|| name.split_once(" - ")) {
        return Some(head.trim().to_string());
    }
    let first = name.split_whitespace().next()?;
    (first.ends_with("'s") && name.contains(' ')).then(|| first.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::Fix;
    use crate::game::model::{Cause, Note, Remote};
    use crate::game::prefs::{save_mark, save_setting, setting, settings_path};
    use crate::testkit::fabric_mod as item;

    /// The mark of the files stays while nothing changes, however often they are looked at, and tells of each change.
    #[test]
    fn the_mark_of_the_files() {
        let root = crate::testkit::temp("scan-mark");
        let put = |file: &str, text: &str| {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        assert_eq!(mark(&root), 0, "no game");
        for file in ["mods/a.jar", "mods/1.12.2/b.jar", "resourcepacks/p.zip", "config/a.toml", "config/m/s/deep.json", "options.txt", "logs/latest.log"] {
            put(file, "x");
        }
        let mut last = mark(&root);
        for _ in 0..5 {
            assert_eq!(mark(&root), last);
        }
        put("logs/latest.log", "xx");
        assert_eq!(mark(&root), last, "`crash::Watch` looks at those");
        let at = |t: u64| File::options().write(true).open(root.join("mods/a.jar")).unwrap().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(t)).unwrap();
        let changes: [(&str, &dyn Fn()); 6] = [
            ("a mod of the same size", &|| at(1_700_000_000)),
            ("a mod switched off", &|| fs::rename(root.join("mods/a.jar"), root.join("mods/a.jar.disabled")).unwrap()),
            ("a mod in a folder", &|| {
                std::thread::sleep(std::time::Duration::from_millis(30)); // told by the folder's time, which goes in steps
                put("mods/1.12.2/c.jar", "x");
            }),
            ("settings", &|| put("config/m/s/deep.json", "xy")),
            ("the game's own", &|| put("options.txt", "xy")),
            ("a pack gone", &|| fs::remove_file(root.join("resourcepacks/p.zip")).unwrap()),
        ];
        for (what, change) in changes {
            change();
            assert_ne!(std::mem::replace(&mut last, mark(&root)), last, "{what}");
            assert_eq!(mark(&root), last, "{what}, looked at again");
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// A mod's `.jsonc` settings from the list to their repair: listed as its mod's, then broken, told on its line and put
    /// back from the good copy.
    #[test]
    fn jsonc_settings_from_the_list_to_the_repair() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("scan-jsonc");
        fs::create_dir_all(root.join("config")).unwrap();
        let path = root.join("config/demo-client.jsonc");
        let good = "{\n  // Whether blocks break.\n  \"destroyBlocks\": true,\n}\n";
        fs::write(&path, good).unwrap();
        let items = vec![item("other.jar", "other", "1", &[], &[]), item("demo.jar", "demo", "1", &[], &[])];
        let list = configs(&root, &items);
        assert!(matches!(&list[..], [c] if c.owner == Some(1) && c.rel == "demo-client.jsonc" && c.broken.is_none()));
        fs::write(&path, "{\n  // Whether blocks break.\n  \"destroyBlocks\": tr").unwrap();
        let configs = configs(&root, &items);
        assert_eq!(configs[0].broken.as_ref().map(|b| b.line), Some(3));
        let r = Report { profile: crate::testkit::fabric_game(), items, configs, ..Default::default() };
        let (issues, _) = check(&r, &HashMap::new());
        assert!(issues.iter().any(|i| matches!(&i.fix, Some((_, Fix::Write { path: p, text, .. })) if *p == path && text == good)), "{issues:?}");
        let _ = fs::remove_dir_all(&root);
    }

    /// What the files say is written again only when it changed, whatever order it is kept in.
    #[test]
    fn the_same_is_not_written_again() {
        let root = crate::testkit::temp("scan-same");
        fs::create_dir_all(root.join("mods")).unwrap();
        for id in ["a", "b", "c", "d", "e"] {
            let json = format!(r#"{{"schemaVersion":1,"id":"{id}","version":"1","depends":{{"x":"*","y":">=1"}}}}"#);
            fs::write(root.join(format!("mods/{id}.jar")), crate::testkit::jar(&[("fabric.mod.json", json.as_bytes())])).unwrap();
        }
        let p = crate::testkit::fabric_game();
        assert_eq!(scan_local(&root, &p).items.len(), 5);
        let cache = fs::read_dir(root.join("modivi")).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("cache-")).unwrap().path();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(1000);
        fs::File::options().write(true).open(&cache).unwrap().set_modified(old).unwrap();
        let at = || fs::metadata(&cache).unwrap().modified().unwrap();
        let was = at();
        scan_local(&root, &p);
        assert_eq!(at(), was);
        fs::remove_file(root.join("mods/c.jar")).unwrap();
        scan_local(&root, &p);
        assert_ne!(at(), was, "a file less");
        let _ = fs::remove_dir_all(&root);
    }

    /// What starts with a dot is a tool's own, in every folder of packs, unless the game reads it as a pack. An archive or
    /// a jar is told of all the same: the player may have put it there.
    #[test]
    fn what_starts_with_a_dot_is_not_the_players() {
        let root = crate::testkit::temp("scan-dots");
        for dir in ["resourcepacks", "shaderpacks", "saves/World/datapacks", "mods"] {
            let dir = root.join(dir);
            fs::create_dir_all(dir.join(".index/shaders.d")).unwrap();
            fs::create_dir_all(dir.join(".git/deep/shaders")).unwrap();
            fs::create_dir_all(dir.join(".mine/shaders")).unwrap();
            fs::write(dir.join(".mine/pack.mcmeta"), "{}").unwrap();
            [".DS_Store", ".listing.json", ".sodium.jar", ".old.zip", ".x.rar"].iter().for_each(|f| fs::write(dir.join(f), "").unwrap());
        }
        fs::create_dir_all(root.join("resourcepacks/plain")).unwrap();
        let (items, mut stray, nested) = files(&root);
        let mut all: Vec<_> = items.iter().map(|it| (it.kind, it.file.as_str())).collect();
        all.sort_by_key(|(kind, file)| (kind.dir(), *file));
        assert_eq!(all, [
            (Kind::Datapack, ".mine"), (Kind::Datapack, ".old.zip"), (Kind::Mod, ".sodium.jar"),
            (Kind::Pack, ".mine"), (Kind::Pack, ".old.zip"), (Kind::Pack, "plain"), (Kind::Shader, ".mine"), (Kind::Shader, ".old.zip"),
        ]);
        stray.sort_by_key(|(kind, path)| (kind.dir(), path.clone()));
        let stray: Vec<_> = stray.iter().map(|(kind, path)| (*kind, path.file_name().unwrap().to_str().unwrap())).collect();
        assert_eq!(stray, [(Kind::Mod, ".old.zip"), (Kind::Mod, ".x.rar"), (Kind::Pack, ".sodium.jar"), (Kind::Pack, ".x.rar"), (Kind::Shader, ".sodium.jar"), (Kind::Shader, ".x.rar")]);
        assert!(nested.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    /// Datapacks are found inside worlds, with their format read from pack.mcmeta.
    #[test]
    fn finds_datapacks_in_worlds() {
        let root = crate::testkit::temp("dp");
        let dir = root.join("saves/My World/datapacks");
        fs::create_dir_all(dir.join("folder-pack")).unwrap();
        fs::write(dir.join("folder-pack/pack.mcmeta"), r#"{"pack":{"pack_format":48,"description":"x"}}"#).unwrap();
        crate::testkit::zip(&dir.join("zipped.zip"), &[("pack.mcmeta", r#"{"pack":{"min_format":80,"max_format":[121,0],"description":"y"}}"#)]);
        let r = scan_local(&root, &Profile::default());
        let dps: Vec<&Item> = r.items.iter().filter(|i| i.kind == Kind::Datapack).collect();
        assert_eq!(dps.len(), 2);
        assert!(dps.iter().all(|i| i.world == "My World"));
        let zipped = dps.iter().find(|i| i.file == "zipped.zip").unwrap();
        assert_eq!(zipped.local.formats.range(), Some(((80, 0), (121, 0))));
        let _ = fs::remove_dir_all(&root);
    }

    /// Who holds the game's jars open is seen; the game is a Java program holding them (`os::game_running`). Modivi's
    /// own reading of a jar (its scan, right after an install) is not the game.
    #[cfg(windows)]
    #[test]
    fn sees_who_holds_the_game() {
        let root = crate::testkit::temp("run");
        fs::create_dir_all(root.join("versions/26.3")).unwrap();
        fs::create_dir_all(root.join("mods")).unwrap();
        let jar = root.join("versions/26.3/26.3.jar");
        fs::write(&jar, "x").unwrap();
        fs::write(root.join("mods/a.jar"), "x").unwrap();
        let p = Profile { mc: "26.3".into(), ..Default::default() };
        assert_eq!(crate::os::holders(&root, &p.game_jar(&root)), Some(vec![]));
        let me = std::env::current_exe().unwrap();
        for held in [&jar, &root.join("mods/a.jar")] {
            let reading = File::open(held).unwrap(); // as the scan reads a jar
            assert_eq!(crate::os::holders(&root, &p.game_jar(&root)), Some(vec![Some(me.clone())]), "{held:?}");
            assert!(!game_running(&root, &p), "Modivi reading {held:?} is not the game");
            drop(reading);
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// Another launcher keeps the game's jar outside the game folder (Modrinth App: in its "meta"): that jar is the
    /// one held while the game runs, even in a game with no mods yet.
    #[cfg(windows)]
    #[test]
    fn looks_at_another_launchers_game_jar() {
        let root = crate::testkit::temp("run-other");
        let jar = root.join("meta/versions/26.3/26.3.jar");
        fs::create_dir_all(jar.parent().unwrap()).unwrap();
        fs::write(&jar, "x").unwrap();
        let game = root.join("profiles/Fabric 26.3");
        fs::create_dir_all(game.join("mods")).unwrap();
        let p = Profile { mc: "26.3".into(), launcher: crate::launcher::others::MODRINTH.into(), jar: Some(jar.clone()), ..Default::default() };
        assert_eq!(crate::os::holders(&game, &p.game_jar(&game)), Some(vec![]));
        let held = File::open(&jar).unwrap();
        assert_eq!(crate::os::holders(&game, &p.game_jar(&game)), Some(vec![Some(std::env::current_exe().unwrap())]), "the game's own jar is looked at");
        drop(held);
        let _ = fs::remove_dir_all(&root);
    }

    /// Mods in folders inside `mods` are counted by folder and told as a note with «Убрать»; not on Quilt, which may
    /// read such folders.
    #[test]
    fn mods_in_folders_inside_mods() {
        let root = crate::testkit::temp("scan-nested");
        crate::testkit::zip(&root.join("mods/old/a.jar"), &[("fabric.mod.json", "{}")]);
        crate::testkit::zip(&root.join("mods/old/deeper/b.jar"), &[("fabric.mod.json", "{}")]);
        fs::create_dir_all(root.join("mods/empty")).unwrap();
        crate::testkit::zip(&root.join("mods/.cache/c.jar"), &[("fabric.mod.json", "{}")]); // a tool's own
        let mut r = scan_local(&root, &crate::testkit::fabric_game());
        assert_eq!(r.nested, [(root.join("mods/old"), 2)]);
        let issue = check(&r, &HashMap::new()).0.into_iter().find(|i| i.text.contains("«old»")).expect("told");
        assert!(matches!(issue.fix, Some((_, Fix::Backup(p))) if p == root.join("mods/old")) && issue.level == crate::game::model::Level::Info);
        r.profile.loader = "quilt".into();
        assert!(!check(&r, &HashMap::new()).0.iter().any(|i| i.text.contains("«old»")));
        let _ = fs::remove_dir_all(&root);
    }

    /// One folder of mods for a game without a loader and one with Fabric, and there and back between them: plain
    /// Minecraft has no word about the mods, Fabric does, and neither changes what the other says.
    #[test]
    fn one_folder_for_a_plain_game_and_fabric() {
        use crate::testkit::{MOJANG, version, zip};
        let root = crate::testkit::game_folder("scan-switch");
        version(&root, "26.3", MOJANG);
        version(&root, "fabric-loader-0.20.1-26.3", r#"{"inheritsFrom":"26.3","libraries":[{"name":"net.fabricmc:fabric-loader:0.20.1"}]}"#);
        zip(&root.join("mods/app.jar"), &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"app","version":"1","depends":{"lost":"*"}}"#)]);
        fs::write(root.join("mods/notes.txt"), "x").unwrap();
        let (list, _) = profiles(&root);
        let [fabric, plain] = &list[..] else { panic!("{list:?}") };
        assert!(plain.plain() && !fabric.plain() && !fabric.unconfirmed && fabric.loader == "fabric");
        let told = |p: &Profile| {
            let mut r = scan_local(&root, p);
            relations(&mut r);
            let mut texts: Vec<String> = check(&r, &HashMap::new()).0.into_iter().map(|i| i.text).collect();
            texts.sort();
            (r.items.len(), texts)
        };
        let first = told(fabric);
        assert_eq!((first.0, first.1.len()), (1, 2), "the mod it needs and the stray file: {first:?}");
        for _ in 0..2 {
            assert_eq!(told(plain), (1, vec![]));
            assert_eq!(told(fabric), first);
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// Forge for 1.12 and older, by the name it gave itself, with the mods of its time: they say nothing Modivi reads,
    /// and none is called no mod for it; nor is what that Forge loads besides (a .zip, the folder of its game). A file
    /// that is broken, or made for another loader, is told as ever.
    #[test]
    fn old_forge_with_its_mods() {
        use crate::testkit::{MOJANG, version, zip};
        let root = crate::testkit::game_folder("scan-old-forge");
        let id = "1.12.2-forge1.12.2-14.23.5.2847";
        version(&root, "1.12.2", MOJANG);
        version(&root, id, r#"{"inheritsFrom":"1.12.2","mainClass":"net.minecraft.launchwrapper.Launch","libraries":[{"name":"net.minecraftforge:forge:1.12.2-14.23.5.2847"}]}"#);
        zip(&root.join("mods/jei.jar"), &[("mcmod.info", r#"[{"modid":"jei","name":"JEI"}]"#), ("mezz/jei/JustEnoughItems.class", "x")]);
        zip(&root.join("mods/silent.jar"), &[("a/B.class", "x")]);
        zip(&root.join("mods/old.zip"), &[("a/B.class", "x")]);
        zip(&root.join("mods/1.12.2/lib.jar"), &[("a/B.class", "x")]);
        zip(&root.join("mods/away/c.jar"), &[("a/B.class", "x")]);
        zip(&root.join("mods/fabric.jar"), &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"f","version":"1"}"#)]);
        fs::write(root.join("mods/broken.jar"), "x").unwrap();
        let (list, _) = profiles(&root);
        let [forge, plain] = &list[..] else { panic!("{list:?}") };
        assert_eq!((forge.id.as_str(), forge.mc.as_str(), forge.loader.as_str(), forge.loader_ver.as_str()), (id, "1.12.2", "forge", "14.23.5.2847"));
        assert!(plain.plain() && !forge.plain());
        assert_eq!(forge.game_jar(&root), root.join("versions/1.12.2/1.12.2.jar"));
        let told = |p: &Profile| {
            let mut r = scan_local(&root, p);
            relations(&mut r);
            check(&r, &HashMap::new()).0.into_iter().map(|i| i.text).collect::<Vec<_>>()
        };
        let texts = told(forge);
        assert_eq!(texts.len(), 3, "{texts:#?}");
        for part in ["broken.jar", "«fabric»", "«away»"] {
            assert!(texts.iter().any(|t| t.contains(part)), "{part}: {texts:#?}");
        }
        assert_eq!(told(plain), Vec::<String>::new());
        // A newer Forge is only told of, with its page: its installer is run by hand.
        let newer = Report { profile: forge.clone(), loader_latest: Some("14.23.5.2859".into()), ..Default::default() };
        let (issues, _) = check(&newer, &HashMap::new());
        let [one] = &issues[..] else { panic!("{issues:?}") };
        assert!(one.fix.is_none() && one.text.contains("14.23.5.2859") && one.link.as_ref().is_some_and(|l| l.ends_with("/index_1.12.2.html")), "{one:?}");
        // The launcher's list tells which of them was played last, by the same name.
        for (n, played) in [(0, id), (1, "1.12.2")] {
            let j = serde_json::json!({ "profiles": { "a": { "lastVersionId": played, "lastUsed": "2026-12-20T10:00:00.000Z", "type": "custom", "name": "" } } });
            fs::write(root.join("launcher_profiles.json"), j.to_string()).unwrap();
            assert_eq!(profiles(&root).1, n, "{played}");
        }
        // They go by their own names, of which nothing is checked.
        let names: Vec<String> = scan_local(&root, forge).items.iter().map(|it| it.name().to_string()).collect();
        assert!(names.contains(&"JEI".to_string()), "{names:?}");
        // Their ids are not known, so none is said to be missing for a server that names its mods.
        let refused = crate::game::crash::Refusal { host: "x".into(), port: 1, ids: vec!["jei".into()] };
        assert!(crate::game::server::lacking(&refused, &scan_local(&root, forge)).is_empty());
        // The same files under a newer Forge, which asks every mod for its description.
        assert_eq!(told(&Profile { mc: "1.16.5".into(), ..forge.clone() }).len(), 7);
        let _ = fs::remove_dir_all(&root);
    }

    /// The empty folder an undone first start leaves is no version: a first start tried again must stop when
    /// its loader does not come, not put the mods in without it.
    #[test]
    fn an_empty_version_folder_is_no_version() {
        let root = crate::testkit::temp("scan-version-here");
        let id = "fabric-loader-0.20.1-26.3";
        fs::create_dir_all(root.join("versions").join(id)).unwrap();
        assert!(!version_here(&root, id));
        fs::write(root.join("versions").join(id).join(format!("{id}.json")), "{}").unwrap();
        assert!(version_here(&root, id));
        let _ = fs::remove_dir_all(&root);
    }

    /// Without Modrinth a missing Fabric API still gets its button: its project is known. Not on Quilt, which has
    /// its own.
    #[test]
    fn fabric_api_without_modrinth() {
        let r = Report {
            profile: Profile { id: "x".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.18.1".into(), ..Default::default() },
            items: vec![item("a.jar", "a", "1.0", &[("fabric-api", "*")], &[])],
            online: Some("http status: 503".into()),
            ..Default::default()
        };
        let (_, missing) = check(&r, &HashMap::new());
        let mut found = HashMap::new();
        with_fabric_api(&mut found, &missing, &r.profile);
        let fixes: Vec<Fix> = check(&r, &found).0.into_iter().filter_map(|i| i.fix.map(|f| f.1)).collect();
        assert!(fixes.iter().any(|f| matches!(f, Fix::Install { project, .. } if project == crate::net::modrinth::FABRIC_API)), "{fixes:?}");
        let quilt = Profile { loader: "quilt".into(), ..r.profile.clone() };
        let mut found = HashMap::new();
        with_fabric_api(&mut found, &missing, &quilt);
        assert!(found.is_empty());
    }

    #[test]
    fn addons_and_libraries() {
        let mut api = item("api.jar", "api", "1.0", &[], &[]);
        api.local.library = true;
        let mut lonely = item("lonely.jar", "lonely", "1.0", &[], &[]);
        lonely.local.library = true;
        let mut extra = item("extra.jar", "extra", "1.0", &[("api", "*")], &[]);
        extra.local.parent = "main".into(); // says so itself
        let addon = item("addon.jar", "main_addon", "1.0", &[("api", "*"), ("main", "*")], &[]); // needs "main", named after it
        let main = item("main.jar", "main", "1.0", &[("api", "*")], &[]);
        let user = item("user.jar", "user", "1.0", &[("main", "*")], &[]); // needs "main", but unrelated
        let mut r = Report { items: vec![api, lonely, extra, addon, main, user], ..Default::default() };
        relations(&mut r);
        assert_eq!(r.parent, vec![None, None, Some(4), Some(4), None, None]);
        assert_eq!(r.needed_by[0], vec![2, 3, 4]);
        let text: Vec<String> = check(&r, &HashMap::new()).0.into_iter().map(|i| i.text).collect();
        assert!(text.iter().any(|t| t.contains("«lonely» — библиотека")), "{text:#?}");
        assert!(!text.iter().any(|t| t.contains("«api» — библиотека")), "{text:#?}");

        // Marks survive a restart.
        let dir = crate::testkit::temp("marks");
        save_mark(&dir, "api", Some(false));
        save_mark(&dir, "main", Some(true));
        save_mark(&dir, "gone", Some(true));
        save_mark(&dir, "gone", None);
        assert_eq!(load_marks(&dir), HashMap::from([("api".to_string(), false), ("main".to_string(), true)]));
        // A spoilt settings file (cut off halfway) is kept aside before the settings start anew.
        let spoilt = b"{\"lang\": \"ru\", \"tour\": ";
        fs::write(settings_path(&dir), spoilt).unwrap();
        save_setting(&dir, "channel", "beta".into());
        assert_eq!(fs::read(settings_path(&dir).with_file_name("settings.bad.json")).unwrap(), spoilt);
        assert_eq!(setting(&dir, "channel"), "beta");
        let _ = fs::remove_dir_all(&dir);

        // The user's marks beat the guess both ways.
        r.marks.insert("api".into(), false);
        r.marks.insert("main".into(), true);
        relations(&mut r);
        assert!(!r.items[0].library && r.items[4].library);
    }

    /// A library is left alone when a mod may use it, or is written in the language it brings; when a mod carries a copy
    /// of it, the file of its own is the one in use. One that gives no mod id is not said to be of no use: no mod could
    /// name it.
    #[test]
    fn a_library_in_use() {
        let lib = |file: &str, id: &str| {
            let mut it = item(file, id, "2.0", &[], &[]);
            it.local.library = true;
            it
        };
        let mut carrier = item("carrier.jar", "carrier", "1.0", &[], &[]);
        carrier.local.provides.push(("own".into(), "3.0".into())); // newer, but packed inside
        let user = item("user.jar", "user", "1.0", &[("own", "*")], &[]);
        let mut may = item("may.jar", "may", "1.0", &[], &[]);
        may.local.optional = vec!["maybe".into(), "language".into()];
        let mut unnamed = lib("unnamed.jar", "");
        unnamed.local.provides.clear();
        let mut r = Report { items: vec![lib("own.jar", "own"), lib("maybe.jar", "maybe"), lib("language.jar", "language"), unnamed, carrier, user, may], ..Default::default() };
        relations(&mut r);
        assert_eq!((&r.needed_by[0], &r.needed_by[1], &r.needed_by[2]), (&vec![5], &vec![6], &vec![6]));
        let unused: Vec<_> = check(&r, &HashMap::new()).0.into_iter().filter(|i| matches!(i.cause, Some(Cause::Note(Note::Unused, _)))).collect();
        assert!(unused.is_empty(), "{unused:#?}");
    }

    /// One folder shown as Fabric's and then as NeoForge's: a jar for both is read anew, not told by what the cache
    /// kept of it for the other.
    #[test]
    fn a_jar_for_two_loaders_is_read_for_the_one_shown() {
        let root = crate::testkit::temp("scan-two-loaders");
        let files = [
            ("fabric.mod.json", r#"{"id":"a","version":"1","depends":{"fabric-api":"*"}}"#),
            ("META-INF/neoforge.mods.toml", "[[mods]]\nmodId = \"a\"\nversion = \"1\"\n[[dependencies.a]]\nmodId = \"other\"\nversionRange = \"[1,)\""),
        ];
        crate::testkit::zip(&root.join("mods/a.jar"), &files);
        for (loader, need) in [("fabric", "fabric-api"), ("neoforge", "other"), ("neoforge", "other"), ("fabric", "fabric-api")] {
            let r = scan_local(&root, &Profile { mc: "1.21.1".into(), loader: loader.into(), ..Default::default() });
            let needs: Vec<&str> = r.items[0].local.depends.iter().map(|d| d.id.as_str()).collect();
            assert_eq!(needs, [need], "{loader}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// A folder shown as the game's and as a server's: what a mod says to the one is not what the other is told.
    #[test]
    fn a_jar_is_read_for_the_side_shown() {
        let root = crate::testkit::temp("scan-two-sides");
        let rule = |id: &str, side: &str| format!("[[dependencies.a]]\nmodId = \"{id}\"\nversionRange = \"[1,)\"\nmandatory = true\nside = \"{side}\"\n");
        let toml = format!("[[mods]]\nmodId = \"a\"\nversion = \"1\"\n{}{}", rule("hud", "CLIENT"), rule("admin", "SERVER"));
        let game = |loader: &str, mc: &str, launcher: &str| Profile { mc: mc.into(), loader: loader.into(), launcher: launcher.into(), ..Default::default() };
        for (loader, mc, file) in [("forge", "1.20.1", "META-INF/mods.toml"), ("neoforge", "1.20.1", "META-INF/mods.toml"), ("neoforge", "1.21.1", "META-INF/neoforge.mods.toml")] {
            crate::testkit::zip(&root.join("mods/a.jar"), &[(file, &toml)]);
            for (launcher, need) in [("", "hud"), (crate::game::model::SERVER, "admin"), (crate::game::model::SERVER, "admin"), ("", "hud")] {
                let r = scan_local(&root, &game(loader, mc, launcher));
                let needs: Vec<&str> = r.items[0].local.depends.iter().map(|d| d.id.as_str()).collect();
                assert_eq!(needs, [need], "{loader} {mc} {launcher}");
            }
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn spare_copy_gets_no_update() {
        let item = |file: &str, v: &str| Item {
            kind: Kind::Mod,
            file: file.into(),
            path: file.into(),
            enabled: true,
            local: Local { id: "collective".into(), name: "Collective".into(), version: v.into(), ..Default::default() },
            update: Some(Remote { version: "9.0".into(), ..Default::default() }),
            ..Default::default()
        };
        let mut r = Report { items: vec![item("old.jar", "8.72"), item("new.jar", "8.83")], ..Default::default() };
        relations(&mut r);
        assert_eq!(r.copy_of, vec![Some(1), None]);
        assert!(r.items[0].update.is_none() && r.items[1].update.is_some());
    }

    #[test]
    fn series_from_names() {
        assert_eq!(series_of("Paladins & Priests (RPG Series)").as_deref(), Some("RPG Series"));
        assert_eq!(series_of("Fresh Animations: Creepers").as_deref(), Some("Fresh Animations"));
        assert_eq!(series_of("Macaw's Bridges").as_deref(), Some("Macaw's"));
        assert_eq!(series_of("Construction Wand (Fabric)"), None);
        assert_eq!(series_of("Sodium"), None);
    }

    /// A read the system refused just then may go right the next time; a file cut short or not a zip stays so.
    #[test]
    fn errors_of_the_system_pass() {
        use std::io::Error;
        assert!(Unread::from(Error::from(ErrorKind::PermissionDenied)).busy);
        assert!(Unread::from(Error::from_raw_os_error(32)).busy, "held by another program (Windows)");
        assert!(!Unread::from(Error::from(ErrorKind::UnexpectedEof)).busy);
        assert!(!Unread::from(t!("scan-file-broken")).busy);
    }

    /// A mod held by another program while it is scanned (an antivirus checking it) is not remembered as no mod:
    /// the next scan reads it again. A file that is no mod at all is remembered, and not read again.
    #[cfg(windows)]
    #[test]
    fn locked_mod_is_not_a_bad_archive_or_a_missing_dependency() {
        use std::os::windows::fs::OpenOptionsExt;
        use crate::share::pack;
        let root = crate::testkit::temp("scan-locked-dep");
        let jar = root.join("mods/lib.jar");
        crate::testkit::zip(&jar, &[("fabric.mod.json", r#"{"id":"lib","version":"1"}"#)]);
        crate::testkit::zip(&root.join("mods/app.jar"), &[("fabric.mod.json", r#"{"id":"app","version":"1","depends":{"lib":"*"}}"#)]);
        fs::write(root.join("mods/bad.jar"), "broken").unwrap();
        for code in [32, 33] {
            let lock = if code == 32 {
                fs::OpenOptions::new().read(true).share_mode(0).open(&jar).unwrap()
            } else {
                let f = File::open(&jar).unwrap();
                f.try_lock().unwrap();
                f
            };
            assert_eq!(fs::read(&jar).unwrap_err().raw_os_error(), Some(code));
            let mut r = scan_local(&root, &Profile::default());
            relations(&mut r);
            r.online = Some(String::new());
            r.items.iter_mut().find(|i| i.file == "app.jar").unwrap().current = Some(Remote::default());
            let (issues, missing) = check(&r, &HashMap::new());
            let keep = [jar.clone()].into_iter().collect();
            let strangers = pack::strangers(&r, &keep);
            assert!(pack::check_selection(&r, &keep).is_err());
            assert!(pack::export(&r, &root, &keep).is_err());
            assert!(issues.iter().any(|i| i.text == t!("scan-unread", file = "lib.jar") && i.fix.is_none()));
            let removed: Vec<_> = issues.iter().filter_map(|i| match &i.fix {
                Some((_, Fix::Backup(p))) => Some(p.clone()),
                _ => None,
            }).collect();
            assert!(missing.is_empty() && strangers.is_empty() && removed == [root.join("mods/bad.jar")],
                "{code}: missing {missing:?}, strangers {strangers:?}, removed {removed:?}");
            drop(lock);
        }
        let r = scan_local(&root, &Profile::default());
        assert!(r.items.iter().any(|it| it.local.id == "lib" && it.local.sha1.len() == 40));
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(windows)]
    #[test]
    fn short_locks_clear_in_one_scan() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("scan-short");
        let mut locks = Vec::new();
        for n in 0..12 {
            let jar = root.join(format!("mods/{n}.jar"));
            crate::testkit::zip(&jar, &[("fabric.mod.json", r#"{"id":"fine","version":"1"}"#)]);
            locks.push(fs::OpenOptions::new().read(true).share_mode(0).open(jar).unwrap());
        }
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            drop(locks);
        });
        let r = scan_local(&root, &Profile::default());
        release.join().unwrap();
        assert_eq!(r.items.len(), 12);
        assert!(r.items.iter().all(|it| it.local.id == "fine" && it.local.sha1.len() == 40));
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(windows)]
    #[test]
    fn a_busy_file_is_read_again() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("scan-busy");
        let jar = root.join("mods/fine.jar");
        crate::testkit::zip(&jar, &[("fabric.mod.json", r#"{"id":"fine","version":"1.0"}"#)]);
        fs::write(root.join("mods/notes.jar"), "not a zip").unwrap();
        let local = |r: &Report, file: &str| r.items.iter().find(|i| i.file == file).map(|i| i.local.clone()).unwrap();
        // The files the scan cache keeps (its name goes with the window's language).
        let kept = || -> Vec<String> {
            let cache = fs::read_dir(home(&root)).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("cache")).unwrap();
            let mut files: Vec<String> = read_json::<HashMap<String, Local>>(&cache.path()).unwrap().into_keys().map(|k| k.rsplit(['/', '\\']).next().unwrap().to_string()).collect();
            files.sort();
            files
        };
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&jar).unwrap(); // nobody else may read it
        let r = scan_local(&root, &Profile::default());
        assert!(local(&r, "fine.jar").loaders.is_empty() && local(&r, "fine.jar").busy, "not read while held");
        assert_eq!(kept(), ["notes.jar"]);
        drop(held);
        let r = scan_local(&root, &Profile::default());
        assert_eq!(local(&r, "fine.jar").loaders, ["fabric"]);
        assert!(local(&r, "fine.jar").problem.is_empty());
        assert_eq!(local(&r, "notes.jar").problem, t!("scan-file-broken"));
        assert_eq!(kept(), ["fine.jar", "notes.jar"]);
        let _ = fs::remove_dir_all(&root);
    }
}
