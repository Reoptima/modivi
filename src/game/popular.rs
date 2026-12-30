//! Popular modpacks, read as the game folders they make: put together by people who know mods, and played by many. So
//! nearly every problem told of one is a false alarm, for which a player would switch off a mod that works.
//!
//! `cargo test popular_packs -- --ignored --nocapture` reads the packs below and prints what Modivi would tell of each.
//! No mod is downloaded whole: of each jar only its descriptions are read, in pieces, and put into a hollow jar of the
//! same names. They stay in `<temp>/modivi-popular`, so the next run needs no network; delete a pack's folder there to
//! read it anew.
//!
//! `cargo test popular_updates -- --ignored --nocapture` updates every mod of those packs, but for the changes: which go
//! in by themselves, which with others, with which mods that are not in the pack, which not and why (`together`), and that
//! what is let in brings no problem. The same goes into `<temp>/modivi-popular/out/<pack>.json`, by files and versions,
//! for a judge that shares no code with this program.

use super::together::{Doubt, Found, Lack, Why};
use std::cell::RefCell;
use super::checks::check;
use super::model::{Kind, Level, Profile, Project, Remote, Report};
use super::scan::{configs, plain_name, read_json, relations, scan_local};
use crate::net::{each, enc, modrinth, q};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The newest release of a pack (its name on Modrinth) for a loader and, if named, a game version.
const PACKS: [(&str, &str, &str); 23] = [
    ("fabulously-optimized", "fabric", ""),
    ("fabulously-optimized", "fabric", "1.18.2"),
    ("vanilla-perfected", "fabric", ""),
    ("better-adventures-plus-plus", "fabric", ""),
    ("cobblemon-fabric", "fabric", ""),
    ("cobbleverse", "fabric", ""),
    ("better-mc-fabric-bmc2", "fabric", ""),
    ("prominence-2-fabric", "fabric", ""),
    ("homestead", "fabric", ""),
    ("cabricality", "quilt", ""),
    ("the-content-smp", "quilt", ""),
    ("optimized-fps", "neoforge", ""),
    ("technical-electrical", "neoforge", ""),
    ("fom", "neoforge", ""),
    ("better-mc-neoforge-bmc5", "neoforge", ""),
    ("the-pixelmon-modpack", "neoforge", ""),
    ("terrafirmacraftmodpack", "neoforge", ""),
    ("better-mc-forge-bmc4", "forge", ""),
    ("medieval-mc-forge-mmc4", "forge", ""),
    ("prehistoric-world-modpack", "forge", ""),
    ("zombie-invade-100-days", "forge", ""),
    ("create_plus", "forge", "1.19.2"),
    ("new-berks-dawn", "forge", ""),
];

/// A jar packed in a mod, or a mod packed in the pack itself, is read whole up to this size, unless it lies unpacked.
const WHOLE: u64 = 8 << 20;

/// What of a jar is kept: the files that say what it is. Of the rest only names, one for each folder.
fn telling(name: &str) -> bool {
    const FILES: [&str; 8] = ["fabric.mod.json", "quilt.mod.json", "META-INF/mods.toml", "META-INF/neoforge.mods.toml", "META-INF/jarjar/metadata.json", "META-INF/MANIFEST.MF", "mcmod.info", "pack.mcmeta"];
    FILES.contains(&name) || name.starts_with("META-INF/services/")
}

/// One type for a jar and for the jars inside it.
trait Source: Read + Seek {}
impl<T: Read + Seek> Source for T {}

/// The same jar with nothing in it but what tells of it, the jars packed inside too; those too big go to `unread`.
fn hollow(jar: &mut dyn Source, unread: &mut Vec<String>) -> zip::result::ZipResult<Vec<u8>> {
    let mut zip = zip::ZipArchive::new(jar)?;
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let plain = zip::write::SimpleFileOptions::default();
    let mut dirs = HashSet::new();
    let list: Vec<(String, u64, bool)> =
        (0..zip.len()).filter_map(|i| zip.by_index_data(i).ok().and_then(|e| Some((e.name().ok()?.into_owned(), e.size(), e.compression() == zip::CompressionMethod::Stored)))).collect();
    for (name, size, stored) in list {
        let bytes = if name.ends_with(".jar") {
            if stored {
                let inner = zip.by_name_seek(&name)?;
                hollow(&mut std::io::BufReader::new(inner), unread).unwrap_or_default()
            } else if size <= WHOLE {
                let mut b = Vec::new();
                zip.by_name(&name)?.read_to_end(&mut b)?;
                hollow(&mut Cursor::new(b), unread).unwrap_or_default()
            } else {
                unread.push(format!("{name} ({} MB)", size >> 20));
                continue;
            }
        } else if telling(&name) {
            let mut b = Vec::new();
            zip.by_name(&name)?.read_to_end(&mut b)?;
            b
        } else {
            let dir: Vec<&str> = name.split('/').collect();
            if name.ends_with('/') || !dirs.insert(dir[..dir.len() - 1].join("/")) {
                continue;
            }
            Vec::new()
        };
        if out.start_file(name, plain).is_ok() {
            out.write_all(&bytes)?;
        }
    }
    Ok(out.finish()?.into_inner())
}

/// The size of a file on the server: some packs tell another one.
fn real_size(url: &str) -> Option<u64> {
    let said = crate::net::web().get(url).header("Range", "bytes=0-0").call().ok()?;
    said.headers().get("Content-Range")?.to_str().ok()?.rsplit('/').next()?.parse().ok()
}

/// What Modrinth says of a file: its version there, its project, the update.
type Said = (Option<Remote>, Option<Project>, Option<Remote>);

/// What stays of a pack between runs, besides its folder.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Kept {
    name: String,
    game: Value,                   // the pack's own `dependencies`
    sums: HashMap<String, String>, // path -> the SHA-1 of the real file
    unread: Vec<String>,
    online: Option<HashMap<String, Said>>, // by SHA-1
    loader: Option<String>,
    found: HashMap<String, Option<(String, String)>>, // mod ids looked for on Modrinth
    #[serde(default)]
    updates: Option<HashMap<String, Remote>>, // the newest releases, by SHA-1 of what is there
    #[serde(default)]
    whole: HashMap<String, Result<super::model::Local, String>>, // what they, and the mods they lack, say of themselves, by version
    #[serde(default)]
    lacking: HashMap<String, Vec<Lacked>>, // the mods they lack, by the id and the projects named
}

/// `together::Found`, as it is kept.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Lacked(String, String, String, bool, Vec<Remote>);

fn get(root: &Path, slug: &str, loader: &str, mc: &str) -> Result<Kept, String> {
    let games = if mc.is_empty() { String::new() } else { format!("&game_versions={}", q(json!([mc]))) };
    let list = modrinth::get(&format!("/project/{}/version?loaders={}{games}&include_changelog=false", enc(slug), q(json!([loader]))))?;
    let v = list.as_array().into_iter().flatten().find(|v| v["version_type"] == "release").ok_or("no release")?;
    let r = modrinth::remote(v, None).ok_or("no file")?;
    let mut pack = modrinth::in_pieces(&r.url, r.size, 256 << 20)?;
    let index = super::jar::entry(&mut pack, crate::share::pack::INDEX).and_then(|b| super::jar::json(&b)).ok_or("no index")?;
    let mut kept = Kept { name: format!("{slug} {}", r.version), game: index["dependencies"].clone(), ..Default::default() };
    let put = |rel: &str, bytes: &[u8]| {
        let to = root.join(rel);
        fs::create_dir_all(to.parent().unwrap_or(root)).and_then(|()| fs::write(&to, bytes)).map_err(|e| format!("{rel}: {e}"))
    };
    let fine = |rel: &str| rel.split('/').all(plain_name) && !rel.starts_with("modivi/") && !rel.starts_with("saves/");

    let files: Vec<(String, String, String, u64)> = index["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["env"]["client"] != "unsupported")
        .filter_map(|f| Some((f["path"].as_str()?.to_string(), f["downloads"][0].as_str()?.to_string(), f["hashes"]["sha1"].as_str()?.to_string(), f["fileSize"].as_u64()?)))
        .filter(|(path, url, ..)| fine(path) && modrinth::on_cdn(url))
        .collect();
    let read = each(&files, 24, |(path, url, sha1, size)| {
        let mut unread = Vec::new();
        let mut bytes = Err(String::new());
        for size in std::iter::once(Some(*size)).chain((0..2).map(|_| real_size(url))).flatten() {
            unread.clear();
            bytes = modrinth::in_pieces(url, size, 64 << 20).and_then(|z| hollow(&mut z.into_inner(), &mut unread).map_err(|e| e.to_string()));
            if bytes.is_ok() {
                break;
            }
        }
        (path.clone(), sha1.clone(), bytes, unread)
    });
    for (path, sha1, bytes, unread) in read {
        kept.unread.extend(unread.into_iter().map(|u| format!("{path}: {u}")));
        match bytes {
            Ok(b) => put(&path, &b)?,
            Err(e) => kept.unread.push(format!("{path} ({e})")),
        }
        kept.sums.insert(path, sha1);
    }

    let inside: Vec<(String, u64)> = (0..pack.len()).filter_map(|i| pack.by_index_data(i).ok().and_then(|e| Some((e.name().ok()?.into_owned(), e.size())))).collect();
    for (name, size) in inside {
        let Some(rel) = name.strip_prefix("overrides/").or(name.strip_prefix("client-overrides/")).filter(|r| fine(r)) else { continue };
        let archive = Kind::from_dir(rel.split('/').next().unwrap_or_default()).is_some() && [".jar", ".zip", ".disabled"].iter().any(|e| rel.ends_with(e));
        let settings = rel.starts_with("config/") && [".json", ".json5", ".jsonc", ".toml", ".properties", ".yml", ".yaml", ".cfg", ".conf", ".txt"].iter().any(|e| rel.ends_with(e)) && size <= 256 << 10;
        if !(archive || settings || rel == "options.txt" || rel.starts_with("mods/")) {
            continue;
        }
        if size > WHOLE {
            kept.unread.push(format!("{rel} ({} MB)", size >> 20));
            continue;
        }
        let mut b = Vec::new();
        pack.by_name(&name).and_then(|mut f| Ok(f.read_to_end(&mut b)?)).map_err(|e| format!("{rel}: {e}"))?;
        if archive {
            use sha1::{Digest, Sha1};
            kept.sums.insert(rel.to_string(), format!("{:x}", Sha1::digest(&b)));
            let mut unread = Vec::new();
            b = hollow(&mut Cursor::new(b), &mut unread).unwrap_or_default();
            kept.unread.extend(unread.into_iter().map(|u| format!("{rel}: {u}")));
        }
        put(rel, &b)?;
    }
    Ok(kept)
}

/// The game's jar with the one file the scan reads of it: its Java and the formats of its packs, from Mojang's own.
fn game_jar(home: &Path, mc: &str) -> Result<PathBuf, String> {
    let at = home.join("games").join(format!("{mc}.jar"));
    if !at.is_file() {
        let list = crate::net::get_url("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")?;
        let one = list["versions"].as_array().into_iter().flatten().find(|v| v["id"] == mc).and_then(|v| v["url"].as_str()).ok_or("no such game")?;
        let jar = &crate::net::get_url(one)?["downloads"]["client"];
        let mut z = modrinth::in_pieces(jar["url"].as_str().unwrap_or_default(), jar["size"].as_u64().unwrap_or(0), 32 << 20)?;
        let info = super::jar::entry(&mut z, "version.json").ok_or("no version.json")?;
        crate::testkit::zip(&at, &[("version.json", &String::from_utf8_lossy(&info))]);
    }
    Ok(at)
}

/// Modrinth's answers for `popular_installs` by their addresses: a run again asks nothing. Not asked faster than it lets.
static ANSWERS: Mutex<Option<HashMap<String, Value>>> = Mutex::new(None);

pub(crate) fn kept(path: &str, ask: impl FnOnce() -> Result<Value, String>) -> Result<Value, String> {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    match &*ANSWERS.lock().unwrap() {
        None => return ask(),
        Some(had) if had.contains_key(path) => return Ok(had[path].clone()),
        _ => {}
    }
    {
        let mut last = LAST.lock().unwrap();
        // The parts of a run share the limit.
        let step = Duration::from_millis(240 * std::env::var("MODIVI_PARTS").ok().and_then(|n| n.parse().ok()).unwrap_or(1));
        if let Some(rest) = last.and_then(|t| step.checked_sub(t.elapsed())) {
            std::thread::sleep(rest);
        }
        *last = Some(Instant::now());
    }
    let v = ask()?;
    ANSWERS.lock().unwrap().get_or_insert_default().insert(path.into(), v.clone());
    Ok(v)
}

/// The lacking mods as Modrinth has them, asked once.
fn find(lacking: &RefCell<HashMap<String, Vec<Lacked>>>, list: Vec<Lack>, p: &Profile) -> Vec<Found> {
    let key = |l: &Lack| format!("{} {}", l.id, l.projects.join(" "));
    let new: Vec<Lack> = list.iter().filter(|l| !lacking.borrow().contains_key(&key(l))).cloned().collect();
    let found = modrinth::lacking(new.clone(), p, "release");
    let of = |l: &Lack| found.iter().filter(|f| f.id == l.id).map(|f| Lacked(f.project.clone(), f.title.clone(), f.icon.clone(), f.sure, f.options.clone())).collect();
    lacking.borrow_mut().extend(new.iter().map(|l| (key(l), of(l))));
    let back = |l: &Lack| lacking.borrow()[&key(l)].iter().cloned().map(|Lacked(project, title, icon, sure, options)| Found { id: l.id.clone(), project, title, icon, sure, options, ..Default::default() }).collect::<Vec<_>>();
    list.iter().flat_map(back).collect()
}

/// The report of a pack's folder as `full_scan` makes it, with Modrinth's answers from the run before.
fn report(home: &Path, root: &Path, kept: &mut Kept) -> Result<Report, String> {
    let mut p: Profile = crate::share::pack::pack_game(&kept.game);
    p.jar = Some(game_jar(home, &p.mc)?);
    let mut r = scan_local(root, &p);
    for it in &mut r.items {
        let rel = it.path.strip_prefix(root).unwrap_or(&it.path).to_string_lossy().replace('\\', "/");
        it.local.sha1 = kept.sums.get(&rel).cloned().unwrap_or_default();
    }
    match &kept.online {
        Some(said) => {
            for it in &mut r.items {
                if let Some((c, p, u)) = said.get(&it.local.sha1) {
                    (it.current, it.project, it.update) = (c.clone(), p.clone(), u.clone());
                }
            }
        }
        None => {
            modrinth::lookup(&mut r.items, &p, "alpha")?;
            let lean = |r: &Option<Remote>| r.clone().map(|r| Remote { changelog: String::new(), ..r });
            kept.online = Some(r.items.iter().map(|it| (it.local.sha1.clone(), (lean(&it.current), it.project.clone(), lean(&it.update)))).collect());
            kept.loader = crate::net::loaders::loader_latest(&p.loader, &p.mc);
        }
    }
    (r.online, r.loader_latest) = (Some(String::new()), kept.loader.clone());
    relations(&mut r);
    r.configs = configs(root, &r.items);
    let missing = check(&r, &HashMap::new()).1;
    let ask: Vec<String> = missing.into_iter().filter(|id| !kept.found.contains_key(id)).collect();
    let mut found = modrinth::try_resolve(&ask)?;
    kept.found.extend(ask.into_iter().map(|id| (id.clone(), found.remove(&id))));
    let mut found = kept.found.iter().filter_map(|(id, f)| Some((id.clone(), f.clone()?))).collect::<HashMap<_, _>>();
    r.missing_titles = found.iter().map(|(id, (_, title))| (id.clone(), title.clone())).collect();
    let (whole, lacking) = (std::sync::Mutex::new(std::mem::take(&mut kept.whole)), RefCell::new(std::mem::take(&mut kept.lacking)));
    super::causes::settle(&mut r, &mut found, |l| find(&lacking, l, &p), |v| {
        if let Some(l) = whole.lock().unwrap().get(&v.version_id) {
            return l.clone().ok();
        }
        let l = modrinth::peek(v, p.reader()).map(|x| x.0);
        whole.lock().unwrap().insert(v.version_id.clone(), l.clone());
        l.ok()
    });
    (kept.whole, kept.lacking) = (whole.into_inner().unwrap(), lacking.into_inner());
    r.issues = check(&r, &found).0;
    Ok(r)
}

/// Each pack (`MODIVI_PACKS`: only these) read, or taken from the run before, and what `look` makes of it.
fn each_pack(mut look: impl FnMut(&mut Kept, Report)) {
    let home = std::env::temp_dir().join("modivi-popular");
    let only = std::env::var("MODIVI_PACKS").unwrap_or_default();
    // One more folder left there in the same form.
    let own = std::env::var("MODIVI_OWN").ok().map(|slug| (&*slug.leak(), "", ""));
    for (slug, loader, mc) in PACKS.into_iter().chain(own).filter(|(slug, ..)| only.is_empty() || only.split(',').any(|o| o == *slug)) {
        let root = home.join(format!("{slug}{mc}"));
        let saved = home.join(format!("{slug}{mc}.json"));
        let mut kept: Kept = match read_json(&saved) {
            Some(k) => k,
            None => match get(&root, slug, loader, mc) {
                Ok(k) => k,
                Err(e) => {
                    println!("{slug}: {e}");
                    continue;
                }
            },
        };
        let r = report(&home, &root, &mut kept);
        let save = |kept: &Kept| fs::write(&saved, serde_json::to_vec(kept).unwrap()).unwrap();
        save(&kept);
        look(&mut kept, r.unwrap_or_else(|e| panic!("{slug}: {e}")));
        save(&kept);
    }
}

#[test]
#[ignore]
fn popular_packs() {
    crate::i18n::set("en");
    let (mut all, mut causes) = (0, 0);
    each_pack(|kept, r| {
        let told: Vec<_> = r.issues.iter().filter(|i| i.level != Level::Info).collect();
        println!("\n== {}: {}, {} files, {} problems, {} notes", kept.name, r.profile.label(), r.items.len(), told.len(), r.issues.len() - told.len());
        for i in &r.issues {
            println!("{:?} | {:?} | {} | {:?}", i.level, i.cause, i.text, i.fix.as_ref().map(|f| &f.0));
        }
        let cards = super::causes::problems(&r);
        for c in cards.iter().filter(|c| c.one().is_none()) {
            println!("CARD {} | {} | [{}]", c.title(&r), c.line(&r, false), c.button(&r).unwrap_or_default());
        }
        println!("-- {} problems, {} causes", told.len(), cards.len());
        (all, causes) = (all + told.len(), causes + cards.len());
    });
    println!("\n{all} problems in all, {causes} causes");
}

/// The new versions, each read once.
fn read(whole: &RefCell<HashMap<String, Result<super::model::Local, String>>>, reader: &str, list: Vec<(PathBuf, Remote)>) -> modrinth::Peeked {
    let new: Vec<Remote> = list.iter().filter(|(_, n)| !whole.borrow().contains_key(&n.version_id)).map(|(_, n)| n.clone()).collect();
    whole.borrow_mut().extend(each(&new, 24, |n| (n.version_id.clone(), modrinth::peek(n, reader).map(|x| x.0))));
    let (mut found, mut failed) = (Vec::new(), Vec::new());
    for (p, n) in list {
        match &whole.borrow()[&n.version_id] {
            Ok(l) => found.push((p, l.clone())),
            Err(e) => failed.push((p, e.clone())),
        }
    }
    (found, failed)
}

/// The newest releases for the mods of the pack, as `Item::update`.
fn updated(kept: &mut Kept, r: &mut Report) {
    if kept.updates.is_none() {
        let mut items = r.items.clone();
        modrinth::lookup(&mut items, &r.profile, "release").unwrap();
        kept.updates = Some(items.into_iter().filter_map(|it| Some((it.local.sha1.clone(), Remote { changelog: String::new(), ..it.update? }))).collect());
    }
    for it in &mut r.items {
        it.update = kept.updates.as_ref().and_then(|u| u.get(&it.local.sha1)).cloned();
    }
    relations(r); // a spare copy is not updated
}

fn why(w: &Why) -> String {
    match w {
        Why::Refuses(w) => format!("does not take {} {}", w.name, w.version),
        Why::Refused(w) => format!("is not taken by {} {}", w.name, w.version),
        Why::Uses(w) => format!("lacks what {} {} calls", w.name, w.version),
        Why::Needs(w) => format!("needs the new {}", w.name),
        Why::Twice(w) => format!("is here already: {} {}", w.name, w.version),
        Why::Other(i) => i.text.clone(),
    }
}

/// A file on Modrinth, and one of the pack, for the judge.
fn new_file(n: &Remote) -> Value {
    json!({ "project": n.project, "version_id": n.version_id, "version": n.version, "file": n.file, "url": n.url, "sha1": n.sha1, "size": n.size })
}

fn file_here(r: &Report, p: &Path) -> Option<Value> {
    let root = r.items.first().and_then(|it| it.path.parent()?.parent()).unwrap_or(Path::new(""));
    let rel = p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/");
    r.items.iter().find(|it| it.path == p).map(|it| json!({ "file": rel, "sha1": it.local.sha1, "version_id": it.current.as_ref().map(|c| &c.version_id) }))
}

fn write_out(name: &str, out: &Value) {
    let to = std::env::temp_dir().join("modivi-popular").join("out");
    fs::create_dir_all(&to).unwrap();
    fs::write(to.join(format!("{}.json", name.replace(['/', ' '], "_"))), serde_json::to_vec_pretty(out).unwrap()).unwrap();
}

#[test]
#[ignore]
fn popular_updates() {
    use super::together::{Ask, Read, study};
    crate::i18n::set("en");
    each_pack(|kept, mut r| {
        updated(kept, &mut r);
        let ups: Vec<(PathBuf, Remote)> = r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| Some((it.path.clone(), it.update.clone()?))).collect();
        let reader = r.profile.reader();
        let (whole, lacking) = (RefCell::new(std::mem::take(&mut kept.whole)), RefCell::new(std::mem::take(&mut kept.lacking)));
        let read = |list: Vec<(PathBuf, Remote)>| read(&whole, reader, list);
        let find = |list: Vec<Lack>| find(&lacking, list, &r.profile);
        let ask = Ask { asked: ups.clone(), ..Default::default() };
        let start = std::time::Instant::now();
        // The network once, before the clock starts.
        study(&r, &ask, Read::default(), read, find);
        let ms_all = start.elapsed().as_millis();
        let start = std::time::Instant::now();
        let (_, s) = study(&r, &ask, Read::default(), read, find);
        let ms = start.elapsed().as_millis();
        let name = |p: &PathBuf| r.items.iter().find(|it| &it.path == p).map(|it| it.name().to_string()).or_else(|| Some(s.up(p)?.fresh.as_ref()?.title.clone())).unwrap_or_default();
        let old: Vec<_> = s.ups.iter().filter(|u| u.fresh.is_none()).collect();
        let free: Vec<_> = old.iter().filter(|u| u.why.is_none()).collect();
        let fresh: Vec<_> = s.ups.iter().filter(|u| u.fresh.is_some() && u.why.is_none()).collect();
        let alone = free.iter().filter(|u| u.with.is_empty()).count();
        let unread: Vec<_> = s.ups.iter().filter(|u| matches!(u.doubt, Some(Doubt::Unread(_) | Doubt::Parts))).collect();
        println!(
            "\n== {} | {} | {} mods | {} updates | {alone} alone | {} together | {} not | {} added | {} in the way | {} other reasons | {} unread | {ms} ms (first {ms_all})",
            kept.name, r.profile.label(), r.items.iter().filter(|it| it.kind == Kind::Mod).count(), ups.len(), free.len() - alone, old.len() - free.len(), fresh.len(), s.blockers.len(), s.others.len(), unread.len(),
        );
        for u in &s.ups {
            let with = u.with.iter().map(&name).collect::<Vec<_>>().join(", ");
            match (&u.why, &u.fresh) {
                (None, Some(f)) => println!("  added: {} {} for {} (with {with})", f.title, u.new.version, f.users.join(", ")),
                (_, Some(_)) => {}
                (None, _) if with.is_empty() => {}
                (None, _) => println!("  together: {} + {with}", name(&u.path)),
                (Some(w), _) => println!("  not: {} {}: {} (with {with})", name(&u.path), u.new.version, why(w)),
            }
        }
        for u in &unread {
            println!("  unread: {}: {:?}", name(&u.path), u.doubt);
        }
        for b in &s.blockers {
            println!("  in the way: {} {}, holds {}, needed {}, frees {}", b.who.name, b.who.version, b.holds, b.needed, b.frees.len());
        }
        // What is let in, all at once, brings no problem.
        let (mut now, was) = (r.clone(), r.issues.iter().map(|i| super::checks::key(i, |k| r.items[k].local.id.clone())).collect::<HashSet<_>>());
        for u in s.ups.iter().filter(|u| u.why.is_none()) {
            let Ok(l) = whole.borrow()[&u.new.version_id].clone() else { continue };
            match now.items.iter_mut().find(|it| it.path == u.path) {
                Some(it) => (it.local, it.current) = (l, Some(u.new.clone())),
                None => now.items.push(super::model::Item { kind: Kind::Mod, enabled: true, path: u.path.clone(), file: u.new.file.clone(), local: l, current: Some(u.new.clone()), ..Default::default() }),
            }
        }
        super::amend::apply(&mut now);
        relations(&mut now);
        for i in check(&now, &HashMap::new()).0.iter().filter(|i| i.level != Level::Info && !was.contains(&super::checks::key(i, |k| now.items[k].local.id.clone()))) {
            println!("  BROKEN: {:?} {}", i.cause, i.text);
        }

        let root = r.items.first().and_then(|it| it.path.parent()?.parent()).unwrap_or(Path::new("")).to_path_buf();
        let rel = |p: &PathBuf| p.strip_prefix(&root).unwrap_or(p).to_string_lossy().replace('\\', "/");
        let list = |of: &dyn Fn(&&super::together::Up) -> bool| -> Vec<Value> {
            s.ups.iter().filter(of).map(|u| {
                let mut v = json!({ "name": name(&u.path), "new": new_file(&u.new), "with": u.with.iter().map(&rel).collect::<Vec<_>>() });
                if let Some(old) = file_here(&r, &u.path) {
                    v["old"] = old;
                }
                if let Some(w) = &u.why {
                    v["why"] = why(w).into();
                }
                if let Some(f) = &u.fresh {
                    v["for"] = json!(f.users);
                }
                match &u.doubt {
                    Some(Doubt::Unread(e)) => v["not_read"] = json!({ "whole": e }),
                    Some(Doubt::Parts) => v["not_read"] = json!({ "parts": whole.borrow()[&u.new.version_id].as_ref().map(|l| l.unread.clone()).unwrap_or_default() }),
                    _ => {}
                }
                v
            }).collect()
        };
        let out = json!({
            "pack": kept.name, "mc": r.profile.mc, "loader": r.profile.loader, "loader_version": r.profile.loader_ver,
            "mods": r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| file_here(&r, &it.path)).collect::<Vec<_>>(),
            "in": list(&|u| u.why.is_none() && u.fresh.is_none()),
            "added": list(&|u| u.why.is_none() && u.fresh.is_some()),
            "held": list(&|u| u.why.is_some() && u.fresh.is_none()),
        });
        write_out(&kept.name, &out);
        (kept.whole, kept.lacking) = (whole.into_inner(), lacking.into_inner());
    });
}

/// Thirty popular mods put into each pack that has none of them, one after another: what comes, what is updated along,
/// what is in the way. Into `<temp>/modivi-popular/out/installs-<pack>.json`, for the judge. `MODIVI_MODS`: only these
/// projects, by their addresses.
/// What counting the updates ahead costs, with nothing read before, and again: how many go in, and what is read for it.
#[test]
#[ignore]
fn popular_counts() {
    crate::i18n::set("ru");
    each_pack(|kept, mut r| {
        updated(kept, &mut r);
        r.channel = "release".into();
        let root = std::env::temp_dir().join(format!("modivi-count-{}-{}", std::process::id(), kept.name.len()));
        for (what, most) in [("first", super::ahead::MOST), ("the rest", u64::MAX), ("again", u64::MAX)] {
            let (purse, t) = (crate::net::peeks::Purse::new(most), std::time::Instant::now());
            r.ahead = super::ahead::count(&root, &r, &purse);
            let store = fs::read_dir(root.join("modivi")).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum::<u64>();
            println!("{} | {what}: {:?} | {:.1} MB in {} ms | store {} KB", kept.name, r.ups(|it| it.kind == Kind::Mod), (most - purse.left()) as f64 / 1e6, t.elapsed().as_millis(), store / 1000);
        }
        let _ = fs::remove_dir_all(&root);
    });
}

#[test]
#[ignore]
fn popular_installs() {
    use super::install::{self, Order};
    use super::together::Read;
    crate::i18n::set("en");
    let only: Vec<String> = std::env::var("MODIVI_MODS").unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(String::from).collect();
    each_pack(|kept, mut r| {
        updated(kept, &mut r);
        r.channel = "release".into();
        let answers = std::env::temp_dir().join("modivi-popular").join("answers").join(format!("{}.json", kept.name.replace(['/', ' '], "_")));
        *ANSWERS.lock().unwrap() = Some(read_json(&answers).unwrap_or_default());
        let have: Vec<String> = r.items.iter().filter_map(|it| Some(it.current.as_ref()?.project.clone())).collect();
        let mut asks: Vec<(String, String)> = Vec::new();
        if only.is_empty() {
            let facets = json!([["project_type:mod"], [format!("versions:{}", r.profile.mc)], [format!("categories:{}", r.profile.loader)]]);
            for page in 0..4 {
                asks.extend(modrinth::search_by("", &facets, "downloads", 100, page * 100).unwrap().0.into_iter().filter(|h| !have.contains(&h.id)).map(|h| (h.id, h.title)));
            }
            asks.truncate(30);
        } else {
            asks.extend(modrinth::faces(&only.iter().map(String::as_str).collect::<Vec<_>>()).into_iter().map(|(id, f)| (id, f.title)).filter(|(id, _)| !have.contains(id)));
        }
        println!("\n== {} | {} | {} mods | {} asked", kept.name, r.profile.label(), r.items.iter().filter(|it| it.kind == Kind::Mod).count(), asks.len());
        let reader = r.profile.reader();
        let (whole, lacking) = (RefCell::new(std::mem::take(&mut kept.whole)), RefCell::new(std::mem::take(&mut kept.lacking)));
        let read = |list: Vec<(PathBuf, Remote)>| read(&whole, reader, list);
        let find = |list: Vec<Lack>| find(&lacking, list, &r.profile);
        // The window it is all told in.
        let ctx = eframe::egui::Context::default();
        let mut app = crate::App::before_check(&ctx, crate::testkit::game_folder("popular-installs"));
        app.queue.pause();
        app.tab = crate::Tab::Home;
        app.report = Some(r.clone());
        let mut win = crate::testkit::Window::new(&ctx, 1280.0, 2000.0);
        let mut out = Vec::new();
        for (id, title) in &asks {
            let order = Order { kind: Kind::Mod, projects: vec![(id.clone(), None)], have: have.clone() };
            let plan = match install::plan(&r, &order, read) {
                Ok(p) => p,
                Err(e) => {
                    println!("  no: {title}: {e}");
                    continue;
                }
            };
            let ask = plan.ask(&r);
            install::study(&r, &ask, Read::default(), read, find); // the network once, before the clock starts
            let start = Instant::now();
            let (_, s, loader) = install::study(&r, &ask, Read::default(), read, find);
            let ms = start.elapsed().as_millis();
            let name = |p: &Path| r.items.iter().find(|it| it.path == p).map(|it| it.name().to_string()).or_else(|| plan.coming.iter().find(|c| Path::new(&c.new.file) == p).map(|c| c.title.clone())).or_else(|| Some(s.up(p)?.fresh.as_ref()?.title.clone())).unwrap_or_default();
            let goes = s.ups.iter().filter(|u| !u.added).all(|u| u.why.is_none());
            let list = |new: bool, on: bool| s.ups.iter().filter(|u| (file_here(&r, &u.path).is_none() == new) && u.why.is_none() == on).collect::<Vec<_>>();
            println!("  {} {title}: new {}, updated {}, held {}, in the way {}, loader {:?} | {ms} ms", if goes { "goes" } else { "HELD" }, list(true, true).len(), list(false, true).len(), list(true, false).len() + list(false, false).len(), s.blockers.len(), loader.as_ref().map(|l| &l.version));
            for u in s.ups.iter().filter(|u| u.why.is_some() || file_here(&r, &u.path).is_some() || u.fresh.is_some() || u.doubt.is_some()) {
                let kind = if file_here(&r, &u.path).is_some() { "up" } else { "new" };
                println!("    {kind} {} {} with [{}] wanted by [{}] for [{}]{}{}", name(&u.path), u.new.version, u.with.iter().map(|p| name(p)).collect::<Vec<_>>().join(", "), u.wanted.join(", "), u.fresh.as_ref().map(|f| f.users.join(", ")).unwrap_or_default(), u.why.as_ref().map(|w| format!(" NOT: {}", why(w))).unwrap_or_default(), u.doubt.as_ref().map(|d| format!(" doubt {d:?}")).unwrap_or_default());
            }
            for x in s.ups.iter().filter(|u| !u.added).flat_map(|u| &u.stops) {
                println!("    stops: {} [{}]", x.text, x.on.iter().map(|p| name(p)).collect::<Vec<_>>().join(", "));
            }
            for b in &s.blockers {
                println!("    in the way: {} {}, holds {}, needed {}, frees {}", b.who.name, b.who.version, b.holds, b.needed, b.frees.len());
            }
            for x in s.loader.iter().map(|x| &x.text).chain(plan.lost.iter().map(|l| &l.why)) {
                println!("    besides: {x}");
            }
            let one = |u: &&super::together::Up| {
                let mut v = json!({ "name": name(&u.path), "new": new_file(&u.new), "with": u.with.iter().map(|p| name(p)).collect::<Vec<_>>() });
                if let Some(old) = file_here(&r, &u.path) {
                    v["old"] = old;
                }
                if let Some(w) = &u.why {
                    v["why"] = why(w).into();
                }
                match &u.doubt {
                    Some(Doubt::Unread(e)) => v["not_read"] = json!({ "whole": e }),
                    Some(Doubt::Parts) => v["not_read"] = json!({ "parts": whole.borrow()[&u.new.version_id].as_ref().map(|l| l.unread.clone()).unwrap_or_default() }),
                    _ => {}
                }
                v
            };
            // Another version of the same mod that needs nothing here changed: for the judge an install of its own.
            let shown = plan.coming.iter().find(|c| c.new.project == *id).map(|c| c.new.clone());
            if let Some(shown) = shown.filter(|v| install::changes(&s, &loader) && !s.up(v.file.as_ref()).is_some_and(|u| matches!(u.why, Some(Why::Twice(_))))) {
                let versions = modrinth::versions_only(id, Kind::Mod, &r.profile).unwrap_or_default();
                let start = Instant::now();
                let planned = |v: &Remote| install::plan(&r, &Order { projects: vec![(id.clone(), Some(v.version_id.clone()))], ..order.clone() }, read);
                let (seen, found) = install::other(&r, &versions, &shown, read, planned, find);
                println!("    OTHER {} of {}: {} | {seen} looked at, {} ms", shown.version, versions.len(), found.as_ref().map_or("none", |f| f.0.version.as_str()), start.elapsed().as_millis());
                if let Some((v, _, _, s)) = found {
                    let files: Vec<Value> = s.ups.iter().map(|u| json!({ "name": u.fresh.as_ref().map(|f| f.title.clone()), "new": new_file(&u.new), "with": [] })).collect();
                    out.push(json!({ "ask": id, "title": format!("{title}, {}", v.version), "goes": true, "ms": 0, "in": files, "up": [], "held": [], "off": [], "loader": null, "said": [] }));
                }
            }
            let words = crate::screens::installing::said(&mut app, &mut win, order.clone(), title, (plan.clone(), s.clone(), loader.clone()));
            println!("    said: {}", words.join(" | "));
            let all = |new: bool, on: bool| list(new, on).iter().map(one).collect::<Vec<_>>();
            // What the button beside a mod in the way lets in.
            let off: Vec<Value> = s.blockers.iter().map(|b| json!({ "name": b.who.name, "old": file_here(&r, &b.who.path), "needed": b.needed, "frees": b.frees.iter().map(|p| name(p)).collect::<Vec<_>>() })).collect();
            out.push(json!({
                "ask": id, "title": title, "goes": goes, "ms": ms as u64,
                "in": all(true, true), "up": all(false, true), "held": all(true, false).into_iter().chain(all(false, false)).collect::<Vec<_>>(),
                "off": off, "loader": loader.map(|l| l.version), "said": words,
            }));
        }
        write_out(&format!("installs-{}", kept.name), &json!({
            "pack": kept.name, "mc": r.profile.mc, "loader": r.profile.loader, "loader_version": r.profile.loader_ver,
            "mods": r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| file_here(&r, &it.path)).collect::<Vec<_>>(),
            "installs": out,
        }));
        (kept.whole, kept.lacking) = (whole.into_inner(), lacking.into_inner());
        fs::create_dir_all(answers.parent().unwrap()).unwrap();
        fs::write(&answers, serde_json::to_vec(&ANSWERS.lock().unwrap().take()).unwrap()).unwrap();
    });
}
