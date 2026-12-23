//! Sharing a set of mods with a friend: an .mrpack file (Modrinth's modpack format, which Prism and the
//! Modrinth App open too). Files from Modrinth go in as links; anything else is packed inside the file.

use crate::game::scan;
use crate::apply::Fix;
use crate::game::model::{Choice, Item, Kind, Local, Profile, Remote, Report};
use crate::game::model;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha1::{Digest, Sha1};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

pub(crate) fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn downloads_dir() -> PathBuf {
    crate::os::downloads()
}

/// What can go into a pack: switched-on mods and resource packs, and every shader pack (only one is on at a time).
pub fn can_share(it: &Item) -> bool {
    (it.enabled || it.kind == Kind::Shader) && it.kind != Kind::Datapack && it.path.is_file()
}

/// Files that the picked ones cannot work without, and who needs each: path -> the name of a picked mod.
/// They go into the pack too, picked or not.
pub fn needed(r: &Report, picked: &HashSet<PathBuf>) -> HashMap<PathBuf, String> {
    let mut out = HashMap::new();
    let mut todo: Vec<(usize, usize)> = (0..r.items.len()).filter(|&i| picked.contains(&r.items[i].path)).map(|i| (i, i)).collect();
    while let Some((i, by)) = todo.pop() {
        for &d in r.requires.get(i).into_iter().flatten() {
            let path = &r.items[d].path;
            if can_share(&r.items[d]) && !picked.contains(path) && !out.contains_key(path) {
                out.insert(path.clone(), r.items[by].name().to_string());
                todo.push((d, by));
            }
        }
    }
    out
}

/// A missing hash would silently drop a file over Wi-Fi or mislabel it in a picture.
/// An unread mod may also be a dependency of a selected mod.
pub(crate) fn check_selection(r: &Report, keep: &HashSet<PathBuf>) -> Result<(), String> {
    let mods = r.items.iter().any(|it| it.enabled && it.kind == Kind::Mod && keep.contains(&it.path));
    if let Some(it) = r.items.iter().find(|it| it.local.busy && (keep.contains(&it.path) || (mods && it.enabled && it.kind == Kind::Mod))) {
        return Err(t!("scan-unread", file = &it.file));
    }
    // A file may disappear while the picker is open. Never silently shrink a verified selection.
    let mut seen = HashSet::new();
    let mut stack: Vec<_> = r.items.iter().enumerate().filter_map(|(i, it)| keep.contains(&it.path).then_some(i)).collect();
    if stack.len() != keep.len() {
        let missing = keep.iter().find(|path| !r.items.iter().any(|it| it.path == **path));
        let name = missing.and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy();
        return Err(t!("scan-unread", file = &name));
    }
    while let Some(i)=stack.pop() {
        if !seen.insert(i) { continue; }
        let it = &r.items[i];
        if !can_share(it) { return Err(t!("scan-unread", file = &it.file)); }
        stack.extend(r.requires.get(i).into_iter().flatten().copied());
    }
    Ok(())
}

/// The files that go into a pack of `keep`: those of them that can go (`can_share`), and whatever they need.
fn chosen<'a>(r: &'a Report, keep: &HashSet<PathBuf>) -> Vec<&'a Item> {
    let extra = needed(r, keep);
    r.items.iter().filter(|it| can_share(it) && (keep.contains(&it.path) || extra.contains_key(&it.path))).collect()
}

/// A mod Modrinth does not know by its SHA-1, as far as this Modivi can tell (Modrinth answered, now or before): at a
/// friend's it comes unticked (`decide`). Before any answer nobody can tell, and nothing is marked.
pub fn stranger(r: &Report, it: &Item) -> bool {
    it.kind == Kind::Mod && !it.local.sha1.is_empty() && it.current.is_none() && (r.online.as_deref() == Some("") || r.remembered.is_some())
}

/// The names of the `stranger`s in a pack of `keep` (and of whatever they need).
pub fn strangers(r: &Report, keep: &HashSet<PathBuf>) -> Vec<String> {
    let mut names: Vec<String> = chosen(r, keep).into_iter().filter(|it| stranger(r, it)).map(|it| it.name().to_string()).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// A new file in `dir`: "<stem>.<ext>", or "<stem> (2).<ext>"… when there is one (two saved in the same minute).
pub(crate) fn new_file(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    dir.join(format!("{}.{ext}", free_name(stem, |n| dir.join(format!("{n}.{ext}")).exists())))
}

/// Writes a pack as "<path>.part" and names it only when whole: a pack broken off halfway (a file gone, a full
/// disk, the player stopped it) leaves nothing behind. `Err(None)`: stopped (`write` said `Err("")`).
pub(crate) fn write_pack(path: PathBuf, write: impl FnOnce(zip::ZipWriter<BufWriter<File>>) -> Result<(), String>) -> Result<PathBuf, Option<String>> {
    let part = path.with_extension("mrpack.part");
    let written = File::create(&part).map_err(err).and_then(|f| write(zip::ZipWriter::new(BufWriter::new(f))));
    match written.and_then(|_| fs::rename(&part, &path).map_err(err)) {
        Ok(()) => Ok(path),
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err((!e.is_empty()).then_some(e))
        }
    }
}

/// Saves the files in `keep` (and whatever they need) as an .mrpack in `dir`.
pub fn export(r: &Report, dir: &Path, keep: &HashSet<PathBuf>) -> Result<PathBuf, String> {
    check_selection(r, keep)?;
    let p = &r.profile;
    fs::create_dir_all(dir).map_err(err)?;
    let path = new_file(dir, &t!("share-pack-file", mc = &p.mc, time = &crate::apply::stamp()[..16]), "mrpack");
    let pack = write_pack(path, |mut zip| {
        let files = put_files(&mut zip, chosen(r, keep).into_iter(), &mut |_| Ok(()))?;
        finish(zip, &t!("share-pack-name", mc = &p.mc), &t!("share-pack-summary"), files, p)
    });
    pack.map_err(Option::unwrap_or_default)
}

/// The Modrinth file a pack names instead of packing it in.
pub(crate) fn link(it: &Item) -> Option<&Remote> {
    it.current.as_ref().filter(|c| !c.sha512.is_empty() && c.url.starts_with("https://"))
}

/// Puts files into a pack: those from Modrinth go into the list as links (returned), the others inside, under
/// `overrides/`. `step` hears how many bytes went in, and may stop it all.
pub(crate) fn put_files<'a, W: Write + std::io::Seek>(zip: &mut zip::ZipWriter<W>, items: impl Iterator<Item = &'a Item>, step: &mut dyn FnMut(u64) -> Result<(), String>) -> Result<Vec<serde_json::Value>, String> {
    // Jars and zips are compressed already: store them as they are.
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(true);
    let (mut files, mut buf) = (Vec::new(), copy_buf());
    for it in items {
        let inside = format!("{}/{}", it.kind.dir(), it.file);
        match link(it) {
            Some(c) => files.push(json!({
                "path": inside,
                "hashes": { "sha1": c.sha1, "sha512": c.sha512 },
                "downloads": [c.url],
                "fileSize": c.size,
            })),
            None => {
                zip.start_file(format!("overrides/{inside}"), stored).map_err(err)?;
                copy(&mut File::open(&it.path).map_err(err)?, zip, &mut buf, step)?;
            }
        }
    }
    Ok(files)
}

/// The piece `copy` moves at a time: one for all the files of a pack (a world has thousands).
pub(crate) fn copy_buf() -> Vec<u8> {
    vec![0u8; 256 << 10]
}

/// Copies a file into the pack in pieces of `buf`, telling `step` about each.
pub(crate) fn copy(from: &mut impl Read, to: &mut impl Write, buf: &mut [u8], step: &mut dyn FnMut(u64) -> Result<(), String>) -> Result<(), String> {
    loop {
        let n = from.read(buf).map_err(crate::fault::reading)?;
        if n == 0 {
            return Ok(());
        }
        to.write_all(&buf[..n]).map_err(err)?;
        step(n as u64)?;
    }
}

/// The pack's list, and the end of the file.
pub(crate) fn finish<W: Write + std::io::Seek>(mut zip: zip::ZipWriter<W>, name: &str, summary: &str, files: Vec<serde_json::Value>, p: &model::Profile) -> Result<(), String> {
    let index = json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": crate::apply::stamp(),
        "name": name,
        "summary": summary,
        "files": files,
        "dependencies": game(&p.mc, &p.loader, &p.loader_ver),
    });
    zip.start_file(INDEX, zip::write::SimpleFileOptions::default()).map_err(err)?;
    zip.write_all(&serde_json::to_vec_pretty(&index).map_err(err)?).map_err(err)?;
    zip.finish().map_err(err)?;
    Ok(())
}

/// Saves a pack's picture (RGBA, a row after another) as a PNG in `dir`.
pub fn save_picture(dir: &Path, mc: &str, width: u32, height: u32, rgba: &[u8]) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(err)?;
    let path = new_file(dir, &t!("share-pack-file", mc = mc, time = &crate::apply::stamp()[..16]), "png");
    image::save_buffer(&path, rgba, width, height, image::ColorType::Rgba8).map_err(err)?;
    Ok(path)
}

/// What a pack needs, as .mrpack writes it: {"minecraft": "26.3", "fabric-loader": "0.20.1"}.
fn game(mc: &str, loader: &str, version: &str) -> serde_json::Value {
    let mut deps = json!({ "minecraft": mc });
    let key = match loader {
        "fabric" => "fabric-loader",
        "quilt" => "quilt-loader",
        other => other,
    };
    if !key.is_empty() {
        deps[key] = json!(version);
    }
    deps
}

/// Copies the mods a server needs into a new folder in `dir`, with a note on what to do and what was left out.
/// Left out: mods that only make sense in the game window (Modrinth says "not needed on a server",
/// or the mod itself says "client only") — minimaps, shaders loaders, sound and animation mods.
pub fn server_folder(r: &Report, dir: &Path) -> Result<PathBuf, String> {
    let p = &r.profile;
    if let Some(it) = r.busy_mod() {
        return Err(t!("scan-unread", file = &it.file));
    }
    let name = t!("share-server-folder", mc = &p.mc, time = &crate::apply::stamp()[..16]);
    let out = dir.join(free_name(&name, |n| dir.join(n).exists()));
    fs::create_dir_all(&out).map_err(err)?;
    let (mut taken, mut left, mut unsure) = (Vec::new(), Vec::new(), Vec::new());
    for it in r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled) {
        if model::client_only(it) {
            left.push(it.name());
            continue;
        }
        fs::copy(&it.path, out.join(&it.file)).map_err(err)?;
        if it.project.is_none() {
            unsure.push(it.name());
        }
        taken.push(it.name());
    }
    let needs = if p.loader.is_empty() {
        t!("share-server-no-loader", mc = &p.mc)
    } else {
        t!("share-server-loader", loader = model::loader_name(&p.loader), version = &p.loader_ver, mc = &p.mc)
    };
    let (title, put, took) = (t!("share-server-title", mc = &p.mc), t!("share-server-put"), t!("share-server-taken", n = taken.len()));
    let mut note = format!("{title}\n\n{put}\n{needs}\n\n{took}\n");
    if !left.is_empty() {
        note += &format!("\n{}\n- {}\n", t!("share-server-left", n = left.len()), left.join("\n- "));
    }
    if !unsure.is_empty() {
        note += &format!("\n{}\n- {}\n", t!("share-server-unsure", n = unsure.len()), unsure.join("\n- "));
    }
    fs::write(out.join(format!("{}.txt", t!("share-server-readme"))), note).map_err(err)?;
    Ok(out)
}

/// What importing a pack would do. Nothing is changed until the ticked choices run.
pub struct Plan {
    pub name: String,
    pub choices: Vec<Choice>,
    pub strange: Option<&'static str>, // the group of mods Modrinth does not know: ticking any of them asks first
    pub antivirus: Option<bool>,       // when there are such: whether an antivirus is on to look at them (`os::antivirus`)
    pub kept: Vec<String>, // what stays as it is, and why
    pub warn: Vec<String>, // the pack is for another game version or loader
    pub notes: Vec<String>,
    pub world: Option<String>, // the pack brings a world (a friend's world with its mods): its name
    pub game: Profile,         // the game the pack is made for: its version and loader, as the launcher names them
    /// The same pack for an installation of its own (`alone`): an empty game folder of the pack's game.
    pub alone: Option<Box<Plan>>,
    pub places: Places, // where that installation can be made, read with the pack (off the window's thread)
}

/// Where an installation of its own can be made for a pack's game: in the official launcher (`official`, its folder
/// `home`), and in the other launchers on this computer (`launchers`: where Modivi makes it in each, or None for
/// Modrinth App, which is handed the pack when it has not got that game or its database is one Modivi does not know).
#[derive(Clone, Debug, Default)]
pub struct Places {
    pub home: PathBuf,
    pub official: bool,
    pub launchers: Vec<(&'static str, Option<PathBuf>)>,
}

/// `Places` for game `game`: it reads the launchers' files and Modrinth App's database, so never on the window's thread.
pub fn places(game: &Profile) -> Places {
    use crate::launcher::others::{self, MODRINTH};
    let home = crate::game::prefs::main_root();
    let official = official_can(&home, game);
    // Modrinth App only for a game it has installed already: the new instance is ready to play at once.
    let ready = |l: &str| l != MODRINTH || others::modrinth_ready(game);
    let mut launchers: Vec<(&'static str, Option<PathBuf>)> = others::new_places().into_iter().filter(|(l, _)| ready(l)).map(|(l, d)| (l, Some(d))).collect();
    if !launchers.iter().any(|(l, _)| *l == MODRINTH) && others::program(MODRINTH).is_some() {
        launchers.push((MODRINTH, None));
    }
    Places { home, official, launchers }
}

/// "mods/x.jar" -> (Mod, "x.jar"). Other folders, subfolders and names that are not plain (`scan::plain_name`)
/// are refused.
fn split(path: &str) -> Option<(Kind, &str)> {
    let (dir, file) = path.split_once('/')?;
    let kind = Kind::from_dir(dir)?;
    scan::plain_name(file).then_some((kind, file))
}

/// One file in the pack: a Modrinth download (`remote`), or a file packed inside (`entry`).
#[derive(Clone, Default)]
struct Want {
    kind: Kind,
    file: String,
    sha1: String,
    remote: Option<Remote>,
    known: bool,   // this version's number and date are known (from Modrinth, or from the friend's Modivi)
    checked: bool, // Modrinth itself knows this very file (by its SHA-1)
    vouched: bool, // the friend's Modivi knew it from Modrinth by its SHA-1: what counts without the internet
    title: String, // the project's name on Modrinth
    slug: String,
    icon: String,  // its picture and what it does, on Modrinth
    about: String,
    entry: Option<String>,
    local: Local, // a packed mod: what its own metadata says
}

impl Want {
    fn name(&self) -> &str {
        [&self.title, &self.local.name].into_iter().find(|n| !n.is_empty()).map_or(self.file.as_str(), |n| n.as_str())
    }

    fn version(&self) -> &str {
        match &self.remote {
            Some(r) if self.known => &r.version,
            _ => &self.local.version,
        }
    }

    /// As the lists show a mod: its picture, name, `version` (or what happens to it), what it does.
    fn look(&self, version: String) -> crate::game::model::Look {
        crate::game::model::Look { icon: self.icon.clone(), name: self.name().to_string(), version, about: self.about.clone(), letter: String::new() }
    }

    /// A mod Modrinth does not know, from the pack's file or from a friend: a program nothing can vouch for. It comes
    /// unticked, and the antivirus looks at it before it goes in. Without the internet (`online` false) what the
    /// friend's Modivi knew from Modrinth counts; a file packed inside a pack is then known to nobody.
    fn strange(&self, online: bool) -> bool {
        self.kind == Kind::Mod && self.entry.is_some() && !(self.checked || (!online && self.vouched))
    }

    /// Download it or take it out of the pack — instead of `old` when the player has another version. A file that
    /// is here already (inside the pack, or taken from a friend) is never downloaded. `scan`: it is `strange`.
    fn fix(&self, pack: &Path, old: Option<&Item>, scan: bool) -> Fix {
        let kind = self.kind;
        if let Some(entry) = &self.entry {
            let (pack, entry, old) = (pack.to_path_buf(), entry.clone(), old.map(|o| o.path.clone()));
            return if scan { Fix::Foreign { pack, entry, kind, old } } else { Fix::Extract { pack, entry, kind, old } };
        }
        // Every other file is a Modrinth download (`download`); an empty one would be refused by its link.
        let new = self.remote.clone().unwrap_or_default();
        match old {
            Some(o) => Fix::Update { kind, old: o.path.clone(), new },
            None => Fix::Get { kind, new },
        }
    }
}

/// The SHA-1 of a packed file, and its bytes when `keep` (a mod: to read what mod it is).
fn read_entry<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, name: &str, keep: bool) -> Option<(String, Vec<u8>)> {
    let mut f = zip.by_name(name).ok()?;
    let (mut h, mut buf, mut all) = (Sha1::new(), vec![0u8; 1 << 16], Vec::new());
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        if keep && all.len() < 64 << 20 {
            all.extend_from_slice(&buf[..n]);
        }
    }
    Some((format!("{:x}", h.finalize()), all))
}

/// Is the pack's copy newer than the player's? None when there is no honest way to tell.
fn newer(w: &Want, mine: &Item) -> Option<Ordering> {
    let known = w.remote.as_ref().filter(|_| w.known);
    crate::game::version::newer((known, w.version()), (mine.current.as_ref(), &mine.local.version), known.is_some())
}

/// The name of a Modrinth pack's list, at the top of its archive.
pub const INDEX: &str = "modrinth.index.json";

/// The pack's list (`INDEX`), if it is there and of a sane size (`jar::entry`).
/// The pack's list (`INDEX`): None when there is none; one that cannot be read makes the pack a broken file.
fn index_of<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>) -> Result<Option<serde_json::Value>, String> {
    let Some(bytes) = crate::game::jar::entry(zip, INDEX) else { return Ok(None) };
    match crate::game::jar::json(&bytes) {
        Some(index) => Ok(Some(index)),
        None => Err(crate::fault::broken(format!("{INDEX}: {}", serde_json::from_slice::<serde_json::Value>(&bytes).err().map(|e| e.to_string()).unwrap_or_default()))),
    }
}

/// Reads an .mrpack and works out, file by file, what to download, what to update and what to leave alone.
/// It asks Modrinth about the pack's files, so run it off the UI thread.
///
/// - the very same file is there: nothing to do (a switched-off one may be switched on);
/// - the player has the same mod: the newer copy wins — an update is offered when the pack's one is newer,
///   and when nobody can tell, a swap is offered but not ticked;
/// - the mod is missing: download it, or take it out of the pack.
///
/// The same mod is recognised by its Modrinth project, the mod id inside the jar, its name or its file name,
/// so a copy from CurseForge is not installed a second time.
pub fn plan_import(pack: &Path, r: &Report) -> Result<Plan, String> {
    let f = File::open(pack).map_err(err)?;
    let mut zip = zip::ZipArchive::new(BufReader::new(f)).map_err(crate::fault::zip)?;
    let Some(index) = index_of(&mut zip)? else {
        // Not a Modrinth pack: a world from a site of maps (`world_roots`), if there is one in it.
        let worlds = worlds_in(&mut zip, &stem_of(pack));
        let name = worlds.first().ok_or_else(|| t!("share-no-index"))?.0.clone();
        let mut plan = Plan { name, choices: Vec::new(), strange: None, antivirus: None, kept: Vec::new(), warn: Vec::new(), notes: Vec::new(), world: None, game: Profile::default(), alone: None, places: Places::default() };
        add_worlds(&mut plan, worlds, pack, r);
        return Ok(plan);
    };
    let name = index["name"].as_str().map_or_else(|| t!("share-no-name"), String::from);
    let (mut wants, mut foreign, mut other, mut settings) = (Vec::new(), 0, 0, Vec::new());
    for f in index["files"].as_array().into_iter().flatten() {
        let Some((kind, file)) = f["path"].as_str().and_then(split) else { continue };
        if f["env"]["client"] == "unsupported" {
            continue; // only for servers
        }
        let url = f["downloads"].as_array().into_iter().flatten().filter_map(|u| u.as_str()).find(|u| crate::net::modrinth::on_cdn(u));
        let Some(url) = url else {
            foreign += 1;
            continue;
        };
        let hash = |k: &str| f["hashes"][k].as_str().unwrap_or("");
        wants.push(download(kind, file, url, hash("sha1"), hash("sha512"), f["fileSize"].as_u64().unwrap_or(0)));
    }
    let names: Vec<String> = zip.file_names().flatten().map(|n| n.into_owned()).filter(|n| !n.ends_with('/')).collect();
    let worlds = worlds_in(&mut zip, &stem_of(pack));
    for n in names {
        let Some(rest) = n.strip_prefix("overrides/").or(n.strip_prefix("client-overrides/")) else { continue };
        if rest.starts_with("saves/") {
            continue; // a world's files: the world is put in whole, below
        }
        let Some((kind, file)) = split(rest) else {
            if setting(rest) {
                settings.push(n.clone());
            }
            other += 1;
            continue;
        };
        let file = file.to_string();
        let Some((sha1, bytes)) = read_entry(&mut zip, &n, kind == Kind::Mod) else { continue };
        let mut local = Local::default();
        if let Ok(mut jar) = zip::ZipArchive::new(std::io::Cursor::new(bytes)) {
            crate::game::jar::read_mod(&mut jar, &mut local, 0, u64::MAX, r.profile.reader());
        }
        wants.push(Want { kind, file, sha1, entry: Some(n), local, ..Default::default() });
    }
    let online = ask_modrinth(&mut wants);
    let again = wants.clone();
    let mut plan = decide(name.clone(), &index["dependencies"], wants, pack, r, false, online);
    plan.alone = alone(name, &index["dependencies"], again, pack, r, online, settings);
    if foreign > 0 {
        plan.notes.push(t!("share-foreign", n = foreign));
    }
    if other > 0 {
        plan.notes.push(t!("share-other-files", n = other));
    }
    add_worlds(&mut plan, worlds, pack, r);
    Ok(plan)
}

/// The worlds of a pack (`worlds_in`) go in first, each under a name no world here has yet (looked for again when it
/// goes in).
fn add_worlds(plan: &mut Plan, worlds: Vec<(String, u64, usize)>, pack: &Path, r: &Report) {
    let group = ts!("share-group-world");
    for (k, (folder, size, programs)) in worlds.into_iter().enumerate() {
        let free = free_name(&folder, |n| r.worlds.iter().any(|w| w.name.to_lowercase() == n.to_lowercase()));
        let text = if free == folder { t!("share-world-line", world = &folder, size = crate::ui::size_text(size)) } else { t!("share-world-line-renamed", world = &folder, name = &free, size = crate::ui::size_text(size)) };
        if programs > 0 {
            plan.notes.push(t!("share-world-programs", world = &folder, n = programs));
        }
        plan.world.get_or_insert_with(|| folder.clone());
        let fix = Fix::World { pack: pack.to_path_buf(), folder: folder.clone() };
        // «Отдельной установкой» too: its game folder is new, so the world keeps its name there.
        if let Some(alone) = plan.alone.as_mut() {
            alone.world.get_or_insert_with(|| folder.clone());
            if programs > 0 {
                alone.notes.push(t!("share-world-programs", world = &folder, n = programs));
            }
            let text = t!("share-world-line", world = &folder, size = crate::ui::size_text(size));
            alone.choices.insert(k, Choice { look: None, group, text, more: String::new(), fix: fix.clone(), on: true });
        }
        plan.choices.insert(k, Choice { look: None, group, text, more: String::new(), fix, on: true });
    }
}

/// A file to download from Modrinth.
fn download(kind: Kind, file: &str, url: &str, sha1: &str, sha512: &str, size: u64) -> Want {
    let remote = Remote {
        project: url.split('/').nth(4).unwrap_or("").to_string(), // https://cdn.modrinth.com/data/<project>/versions/...
        url: url.to_string(),
        file: file.to_string(),
        sha1: sha1.to_string(),
        sha512: sha512.to_string(),
        size,
        ..Default::default()
    };
    Want { kind, file: file.to_string(), sha1: sha1.to_string(), remote: Some(remote), ..Default::default() }
}

/// The game a pack is made for (`deps`, as in an .mrpack): its version, loader and the launcher's name for that
/// version, as the loaders' installers name it.
pub(crate) fn pack_game(deps: &serde_json::Value) -> Profile {
    let mc = deps["minecraft"].as_str().unwrap_or_default().to_string();
    let found = ["fabric-loader", "quilt-loader", "neoforge", "forge"].iter().find_map(|k| Some((k.trim_end_matches("-loader"), deps[*k].as_str()?)));
    let (loader, ver) = found.unwrap_or_default();
    let id = match loader {
        "fabric" | "quilt" => crate::launcher::starter::target(loader, &mc, ver).id,
        "neoforge" if mc != "1.20.1" => format!("neoforge-{ver}"),
        "neoforge" | "forge" => format!("{mc}-forge-{ver}"), // the first NeoForge kept Forge's names
        _ => mc.clone(),
    };
    Profile { id, mc, loader: loader.into(), loader_ver: ver.into(), ..Default::default() }
}

/// Whether the official launcher (in folder `home`) can have an installation of its own for game `game`: its list of
/// installations is there, and the loader is Fabric or Quilt (Modivi puts them in), none, or a NeoForge or Forge
/// version already in the launcher (their installers rebuild the game: Modivi does not run them).
pub fn official_can(home: &Path, game: &Profile) -> bool {
    let made = matches!(game.loader.as_str(), "fabric" | "quilt" | "") || scan::version_here(home, &game.id);
    made && home.join("launcher_profiles.json").is_file()
}

/// The pack for an installation of its own: what an empty game folder of the pack's game would get, and the pack's
/// settings files (`settings`, from an .mrpack) for it. Made by the official launcher (`official_can`) or by another
/// launcher the pack is handed to.
fn alone(name: String, deps: &serde_json::Value, wants: Vec<Want>, pack: &Path, r: &Report, online: bool, settings: Vec<String>) -> Option<Box<Plan>> {
    let game = pack_game(deps);
    if game.mc.is_empty() {
        return None;
    }
    let empty = Report { profile: game, channel: r.channel.clone(), ..Default::default() };
    let mut plan = decide(name, deps, wants, pack, &empty, false, online);
    plan.places = places(&plan.game);
    if !settings.is_empty() {
        let text = t!("share-settings-line", n = settings.len());
        plan.choices.push(Choice { look: None, group: ts!("share-group-settings"), text, more: String::new(), fix: Fix::Settings { pack: pack.to_path_buf(), entries: settings }, on: true });
    }
    Some(Box::new(plan))
}

/// A pack to hand to another launcher, made of Modrinth's files only (a pack from a picture): written into `dir` as an
/// .mrpack naming them, for game `p`. Files without their SHA-512 are left out (the format asks for it).
pub fn write_remotes(dir: &Path, name: &str, p: &Profile, files: &[(Kind, Remote)]) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(err)?;
    let list = files
        .iter()
        .filter(|(_, r)| !r.sha512.is_empty() && r.url.starts_with("https://") && scan::plain_name(&r.file))
        .map(|(kind, r)| json!({ "path": format!("{}/{}", kind.dir(), r.file), "hashes": { "sha1": r.sha1, "sha512": r.sha512 }, "downloads": [r.url], "fileSize": r.size }))
        .collect();
    let path = new_file(dir, name, "mrpack");
    write_pack(path, |zip| finish(zip, name, &t!("share-pack-summary"), list, p)).map_err(Option::unwrap_or_default)
}

/// A file of a pack's `overrides` that is a settings file for a game folder of its own: `config/…`, `options.txt` and
/// such. Names that are not plain (`..`, hidden ones, separators), programs and Modivi's own folder are not.
fn setting(rel: &str) -> bool {
    !rel.starts_with("modivi/") && !rel.starts_with("saves/") && !program(rel) && rel.split('/').all(scan::plain_name)
}

/// Puts a pack's settings files (`entries` of `pack`, checked again) into game folder `root`: each written whole, one
/// that is there already kept in the backup first.
pub fn put_settings(root: &Path, pack: &Path, entries: &[String], stamp: &str) -> Result<crate::apply::Done, String> {
    let f = File::open(pack).map_err(err)?;
    let mut zip = zip::ZipArchive::new(BufReader::new(f)).map_err(crate::fault::zip)?;
    let mut steps = Vec::new();
    for n in entries {
        let Some(rel) = n.strip_prefix("overrides/").or(n.strip_prefix("client-overrides/")).filter(|r| setting(r)) else { continue };
        let mut bytes = Vec::new();
        zip.by_name(n).map_err(crate::fault::zip)?.take(64 << 20).read_to_end(&mut bytes).map_err(crate::fault::reading)?;
        steps.push(crate::game::changes::write(root, &root.join(rel), &bytes, stamp)?);
    }
    Ok(crate::apply::Done { log: t!("share-settings-put", n = steps.len()), steps, freed: 0 })
}

/// A pack made for another game version or another mod loader (`deps`, as in an .mrpack) than game `p`.
fn warnings(deps: &serde_json::Value, p: &Profile) -> Vec<String> {
    let mut warn = Vec::new();
    if let Some(mc) = deps["minecraft"].as_str().filter(|mc| *mc != p.mc) {
        warn.push(t!("share-other-game", theirs = mc, mine = &p.mc));
    }
    if let Some(l) = ["fabric-loader", "quilt-loader", "forge", "neoforge"].iter().find(|k| deps[**k].is_string()) {
        let l = l.trim_end_matches("-loader");
        if l != p.loader && !(l == "forge" && p.runs(l)) {
            warn.push(t!("share-other-loader", theirs = model::loader_name(l), mine = model::loader_name(&p.loader)));
        }
    }
    warn
}

/// Asks Modrinth about the pack's files by their SHA-1: their version numbers and dates, to tell which copy is newer,
/// and, for the files packed inside or taken from a friend, whether they are Modrinth's very files (`checked`).
/// False: no answer.
fn ask_modrinth(wants: &mut [Want]) -> bool {
    let hashes: Vec<&str> = wants.iter().map(|w| w.sha1.as_str()).collect();
    let Ok(found) = crate::net::modrinth::identify(&hashes) else { return false };
    for w in wants {
        if let Some(f) = found.get(&w.sha1) {
            let old = w.remote.take().unwrap_or_default();
            let url = if old.url.is_empty() { f.remote.url.clone() } else { old.url };
            let file = if old.file.is_empty() { w.file.clone() } else { old.file };
            w.remote = Some(Remote { url, file, ..f.remote.clone() });
            (w.known, w.checked, w.title, w.slug) = (true, true, f.title.clone(), f.slug.clone());
            (w.icon, w.about) = (f.icon.clone(), f.about.clone());
        }
    }
    true
}

/// What the pack's files would change, for a pack made for `deps` (as in an .mrpack). See `plan_import`.
/// `friend`: the files come from a friend's computer over Wi-Fi; `online`: Modrinth answered (`ask_modrinth`).
/// A mod Modrinth does not know (`Want::strange`), missing or newer, is offered unticked in a group of its own: the
/// player ticks it, and is asked once for them all (`Plan::strange`).
fn decide(name: String, deps: &serde_json::Value, wants: Vec<Want>, pack: &Path, r: &Report, friend: bool, online: bool) -> Plan {
    let game = pack_game(deps);
    let mut plan = Plan { name, choices: Vec::new(), strange: None, antivirus: None, kept: Vec::new(), warn: warnings(deps, &r.profile), notes: Vec::new(), world: None, game, alone: None, places: Places::default() };
    if !online {
        plan.notes.push(if friend { t!("share-lan-offline") } else { t!("share-offline") });
    }

    let [get, take, friendly, stranger, update, strange, unsure, off] = groups();
    let norm = |s: &str| s.to_lowercase().replace('_', "-");
    let same_mod = |w: &Want, it: &Item| {
        let project = w.remote.as_ref().map_or("", |r| r.project.as_str());
        it.kind == w.kind
            && (it.file == w.file
                || (!project.is_empty() && it.current.as_ref().is_some_and(|c| c.project == project))
                || (!it.local.id.is_empty() && (it.local.id == w.local.id || norm(&it.local.id) == norm(&w.slug)))
                || it.name().eq_ignore_ascii_case(w.name()))
    };
    let mut have = 0;
    for w in &wants {
        if let Some(it) = r.items.iter().find(|it| it.local.sha1 == w.sha1) {
            if it.enabled || it.kind == Kind::Shader {
                have += 1;
            } else {
                let fix = Fix::Toggle { kind: it.kind, path: it.path.clone(), on: true };
                let look = Some(crate::game::model::Look::of(it, crate::ui::version_of(it).to_string()));
                plan.choices.push(Choice { look, group: off, text: it.name().into(), more: String::new(), fix, on: false });
            }
            continue;
        }
        // The same mod in another version (a switched-on copy first).
        let odd = w.strange(online);
        let Some(mine) = r.items.iter().filter(|it| same_mod(w, it)).max_by_key(|it| it.enabled) else {
            let group = match (friend, w.entry.is_some()) {
                _ if odd => strange,
                (true, _) if online && !w.checked => stranger,
                (true, _) => friendly,
                (false, true) => take,
                (false, false) => get,
            };
            let look = Some(w.look(w.version().to_string()));
            plan.choices.push(Choice { look, group, text: w.name().into(), more: String::new(), fix: w.fix(pack, None, odd), on: !odd });
            continue;
        };
        let (ours, theirs) = (or_file(crate::ui::version_of(mine), &mine.file), or_file(w.version(), &w.file));
        let more = w.remote.as_ref().map(|r| r.changelog.clone()).unwrap_or_default();
        let fix = w.fix(pack, Some(mine), odd);
        // A beta in the pack is offered, but ticked only when the player takes betas (see Settings).
        let channel = w.remote.as_ref().map_or("", |r| r.channel.as_str());
        let wanted = match r.channel.as_str() {
            "alpha" => true,
            "beta" => channel != "alpha",
            _ => channel.is_empty() || channel == "release",
        };
        let theirs = format!("{theirs}{}", crate::ui::tag(channel));
        match newer(w, mine) {
            Some(Ordering::Equal) => have += 1,
            Some(Ordering::Less) => plan.kept.push(t!("share-kept-newer", name = mine.name(), ours = ours, theirs = &theirs)),
            Some(Ordering::Greater) => {
                let text = t!("share-update-line", name = mine.name(), ours = ours, theirs = &theirs);
                let look = Some(crate::game::model::Look { name: mine.name().to_string(), ..w.look(t!("common-ver-update", from = ours, to = &theirs)) });
                plan.choices.push(Choice { look, group: if odd { strange } else { update }, text, more, fix, on: wanted && !odd });
            }
            None => {
                let text = t!("share-unsure-line", name = mine.name(), ours = ours, theirs = &theirs);
                let look = Some(crate::game::model::Look { name: mine.name().to_string(), ..w.look(t!("share-ver-unsure", ours = ours, theirs = &theirs)) });
                plan.choices.push(Choice { look, group: if odd { strange } else { unsure }, text, more, fix, on: false });
            }
        }
    }
    if plan.choices.iter().any(|c| c.group == strange) {
        (plan.strange, plan.antivirus) = (Some(strange), crate::os::antivirus());
        plan.notes.push(if online { t!("share-strange") } else { t!("share-strange-offline") });
    }
    let order = groups();
    plan.choices.sort_by_key(|c| (order.iter().position(|g| *g == c.group), c.text.to_lowercase()));
    plan.kept.sort();
    if have > 0 {
        plan.notes.push(t!("share-have", n = have));
    }
    plan
}

// ---------- a pack in a picture ----------

const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const KINDS: [Kind; 3] = [Kind::Mod, Kind::Pack, Kind::Shader];

/// A Modrinth id (8 letters and digits) as a number: 62^8 fits in 6 bytes.
fn id_number(id: &str) -> Option<u64> {
    if id.len() != 8 {
        return None;
    }
    id.bytes().try_fold(0u64, |n, c| Some(n * 62 + DIGITS.iter().position(|&d| d == c)? as u64))
}

fn id_text(mut n: u64) -> String {
    let mut s = [0u8; 8];
    for c in s.iter_mut().rev() {
        *c = DIGITS[(n % 62) as usize];
        n /= 62;
    }
    s.iter().map(|&c| c as char).collect()
}

/// How many mods, resource packs and shaders a pack of `keep` (and of whatever they need) has.
pub fn counts(r: &Report, keep: &HashSet<PathBuf>) -> [usize; 3] {
    let mut out = [0; 3];
    for it in chosen(r, keep) {
        if let Some(k) = KINDS.iter().position(|k| *k == it.kind) {
            out[k] += 1;
        }
    }
    out
}

pub(super) fn picture_key(it: &Item) -> Option<(u64, u8)> {
    Some((id_number(&it.current.as_ref()?.version_id)?, u8::from_str_radix(it.local.sha1.get(..2)?, 16).ok()?))
}

pub(super) fn picture_paths(r: &Report, keep: &HashSet<PathBuf>) -> HashSet<PathBuf> {
    chosen(r, keep).into_iter().filter(|it| picture_key(it).is_some()).map(|it| it.path.clone()).collect()
}

pub(super) fn lan_ready(it: &Item) -> bool {
    it.local.sha1.len() == 40 && it.local.sha1.bytes().all(|c| c.is_ascii_hexdigit())
}

/// What goes into a picture of the files in `keep` (and whatever they need): the game, then each file as its
/// Modrinth version and the first byte of its SHA-1, as a version may have several files. 7 bytes a file.
/// Files Modrinth does not have cannot go in: their names come back, with how many mods, resource packs and
/// shaders went in.
pub fn picture_bytes(r: &Report, keep: &HashSet<PathBuf>) -> (Vec<u8>, Vec<String>, [usize; 3]) {
    let (p, all) = (&r.profile, chosen(r, keep));
    let mut out = vec![1u8]; // the format; a newer one gets another number
    for s in [&p.mc, &p.loader, &p.loader_ver] {
        let b = &s.as_bytes()[..s.len().min(64)];
        out.push(b.len() as u8);
        out.extend_from_slice(b);
    }
    let (mut left, mut counts) = (Vec::new(), [0; 3]);
    for (k, kind) in KINDS.into_iter().enumerate() {
        let mut files = Vec::new();
        for it in all.iter().filter(|it| it.kind == kind) {
            match picture_key(it) {
                Some(key) => files.push(key),
                None => left.push(it.name().to_string()),
            }
        }
        counts[k] = files.len();
        crate::share::picture::write_varint(files.len(), &mut out);
        for (id, head) in files {
            out.extend_from_slice(&id.to_be_bytes()[2..]);
            out.push(head);
        }
    }
    (out, left, counts)
}

/// What a picture holds: the game, and each file as (kind, Modrinth version, the first byte of its SHA-1).
struct Code {
    mc: String,
    loader: String,
    loader_ver: String,
    files: Vec<(Kind, String, u8)>,
}

fn read_code(b: &[u8]) -> Option<Code> {
    fn text(b: &[u8], at: &mut usize) -> Option<String> {
        let n = *b.get(*at)? as usize;
        let s = std::str::from_utf8(b.get(*at + 1..*at + 1 + n)?).ok()?.to_string();
        *at += 1 + n;
        Some(s)
    }
    let mut at = 1;
    let (mc, loader, loader_ver) = (text(b, &mut at)?, text(b, &mut at)?, text(b, &mut at)?);
    let mut files = Vec::new();
    for kind in KINDS {
        let (n, used) = crate::share::picture::read_varint(b.get(at..)?)?;
        at += used;
        for _ in 0..n {
            let e = b.get(at..at + 7)?;
            let id = e[..6].iter().fold(0u64, |n, &x| n << 8 | x as u64);
            if id >= 62u64.pow(8) {
                return None;
            }
            files.push((kind, id_text(id), e[6]));
            at += 7;
        }
    }
    Some(Code { mc, loader, loader_ver, files })
}

/// What putting in the pack from a picture would do, as for a file. `gray`: the picture's brightness, a byte a
/// pixel. It asks Modrinth about the versions, so run it off the UI thread.
pub fn plan_picture(width: usize, height: usize, gray: &[u8], r: &Report) -> Result<Plan, String> {
    let bytes = crate::share::picture::read(width, height, gray).ok_or_else(|| t!("share-picture-none"))?;
    plan_code(&bytes, r)
}

fn plan_code(bytes: &[u8], r: &Report) -> Result<Plan, String> {
    if bytes.first().is_some_and(|&f| f > 1) {
        return Err(t!("share-picture-newer"));
    }
    let code = read_code(bytes).ok_or_else(|| t!("share-picture-none"))?;
    let ids: Vec<&str> = code.files.iter().map(|f| f.1.as_str()).collect();
    let found = crate::net::modrinth::versions_by_id(&ids)?;
    let by_id: HashMap<&str, &serde_json::Value> = found.iter().filter_map(|v| Some((v["id"].as_str()?, v))).collect();
    let head = |f: &serde_json::Value| f["hashes"]["sha1"].as_str().and_then(|h| u8::from_str_radix(h.get(..2)?, 16).ok());
    let (mut wants, mut gone) = (Vec::new(), 0);
    for (kind, id, first) in &code.files {
        // The sender's file: its SHA-1 starts with `first`; of two such, the version's main one.
        let files = by_id.get(id.as_str()).and_then(|v| v["files"].as_array());
        let f = files.and_then(|fs| fs.iter().filter(|f| head(f) == Some(*first)).max_by_key(|f| f["primary"] == true));
        let want = f.and_then(|f| {
            let (url, file) = (f["url"].as_str()?, f["filename"].as_str()?);
            let hash = |k: &str| f["hashes"][k].as_str().unwrap_or("");
            let safe = crate::net::modrinth::on_cdn(url) && split(&format!("{}/{file}", kind.dir())).is_some();
            safe.then(|| download(*kind, file, url, hash("sha1"), hash("sha512"), f["size"].as_u64().unwrap_or(0)))
        });
        match want {
            Some(w) => wants.push(w),
            None => gone += 1,
        }
    }
    let online = ask_modrinth(&mut wants);
    let (name, deps, again) = (t!("share-pack-name", mc = &code.mc), game(&code.mc, &code.loader, &code.loader_ver), wants.clone());
    let mut plan = decide(name.clone(), &deps, wants, Path::new(""), r, false, online);
    plan.alone = alone(name, &deps, again, Path::new(""), r, online, Vec::new());
    if gone > 0 {
        plan.notes.push(t!("share-picture-gone", n = gone));
    }
    Ok(plan)
}

/// The groups of an import's choices, in the order shown: missing (download it), missing (take it from the pack's
/// file), missing (take it from a friend's computer: a file Modrinth has, or a resource pack or shader it does not
/// know), newer in the pack; then the unticked ones: mods Modrinth does not know (missing or newer), cannot tell which
/// is newer, there but switched off.
fn groups() -> [&'static str; 8] {
    [
        ts!("share-group-get"),
        ts!("share-group-take"),
        ts!("share-group-friend"),
        ts!("share-group-friend-unknown"),
        ts!("share-group-newer"),
        ts!("share-group-strange"),
        ts!("share-group-unsure"),
        ts!("common-group-off"),
    ]
}

// ---------- a pack over Wi-Fi ----------

/// One file of a pack shared over Wi-Fi, with what the sharer's Modivi knows of it: so that the friend can tell
/// which copy is newer even without the internet.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LanFile {
    pub kind: String, // its folder: mods, resourcepacks, shaderpacks
    pub file: String,
    pub sha1: String,
    pub sha512: String,
    pub size: u64,
    pub url: String, // on Modrinth, if it is there
    pub project: String,
    pub version_id: String,
    pub version: String,
    pub date: String,
    pub channel: String,
    pub title: String,
    pub slug: String,
    pub mod_id: String, // what the file says of itself
    pub mod_name: String,
    pub mod_version: String,
}

/// What a friend gets first: the pack's game and its files.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LanList {
    pub id: String, // the same files give the same id
    pub name: String,
    pub mc: String,
    pub loader: String,
    pub loader_ver: String,
    pub files: Vec<LanFile>,
}

/// The list of a pack of `keep` (and of whatever it needs) to share over Wi-Fi, and where each file is here, by
/// SHA-1: only those files are ever handed out.
pub fn lan_list(r: &Report, keep: &HashSet<PathBuf>) -> (LanList, HashMap<String, PathBuf>) {
    let p = &r.profile;
    let (mut files, mut paths) = (Vec::new(), HashMap::new());
    for it in chosen(r, keep).into_iter().filter(|it| lan_ready(it)) {
        let c = it.current.as_ref().cloned().unwrap_or_default();
        let pr = it.project.as_ref();
        files.push(LanFile {
            kind: it.kind.dir().into(),
            file: it.file.clone(),
            sha1: it.local.sha1.clone(),
            sha512: c.sha512,
            size: it.local.size,
            url: if crate::net::modrinth::on_cdn(&c.url) { c.url } else { String::new() },
            project: c.project,
            version_id: c.version_id,
            version: c.version,
            date: c.date,
            channel: c.channel,
            title: pr.map(|p| p.title.clone()).unwrap_or_default(),
            slug: pr.map(|p| p.slug.clone()).unwrap_or_default(),
            mod_id: it.local.id.clone(),
            mod_name: it.local.name.clone(),
            mod_version: it.local.version.clone(),
        });
        paths.insert(it.local.sha1.clone(), it.path.clone());
    }
    files.sort_by(|a, b| a.sha1.cmp(&b.sha1));
    let id = lan_id(&files);
    let list = LanList { id, name: t!("share-pack-name", mc = &p.mc), mc: p.mc.clone(), loader: p.loader.clone(), loader_ver: p.loader_ver.clone(), files };
    (list, paths)
}

fn lan_id(files: &[LanFile]) -> String {
    let mut h = Sha1::new();
    for f in files { h.update(f.sha1.as_bytes()); }
    format!("{:x}", h.finalize())[..16].to_string()
}

impl LanList {
    /// A new share can use the same four digits, even at the same address.
    pub(super) fn matches_offer(&self, offered: &str) -> bool {
        self.id == offered && self.id == lan_id(&self.files)
    }
}

/// What putting in a pack taken over Wi-Fi would do. Its files are to come into `dir` as `<sha1>/<name>`, and the
/// fixes take them from there. Modrinth is asked about the versions if it can be; without the internet, what the
/// sharer's Modivi knew of each file is used.
pub fn plan_lan(list: &LanList, dir: &Path, r: &Report) -> Plan {
    let (mut wants, odd) = lan_wants(list);
    let online = ask_modrinth(&mut wants);
    lan_decide(list, wants, odd, dir, r, online)
}

/// The files of a friend's list (`plan_lan`), and how many of them were refused.
fn lan_wants(list: &LanList) -> (Vec<Want>, usize) {
    let mut odd = 0;
    let mut wants = Vec::new();
    for f in &list.files {
        let path = format!("{}/{}", f.kind, f.file);
        let Some((kind, file)) = split(&path).filter(|_| f.sha1.len() == 40 && f.sha1.bytes().all(|b| b.is_ascii_hexdigit())) else {
            odd += 1;
            continue;
        };
        let on_modrinth = !f.version_id.is_empty() || crate::net::modrinth::on_cdn(&f.url);
        let remote = on_modrinth.then(|| Remote {
            project: f.project.clone(),
            version_id: f.version_id.clone(),
            version: f.version.clone(),
            channel: f.channel.clone(),
            date: f.date.clone(),
            url: f.url.clone(),
            file: file.to_string(),
            sha1: f.sha1.clone(),
            sha512: f.sha512.clone(),
            size: f.size,
            ..Default::default()
        });
        wants.push(Want {
            kind,
            file: file.to_string(),
            sha1: f.sha1.to_lowercase(),
            known: on_modrinth && !f.date.is_empty(),
            vouched: !f.version_id.is_empty(), // its Modivi found it on Modrinth by the SHA-1 (`modrinth::lookup`)
            remote,
            title: f.title.clone(),
            slug: f.slug.clone(),
            entry: Some(format!("{}/{file}", f.sha1.to_lowercase())),
            local: Local { id: f.mod_id.clone(), name: f.mod_name.clone(), version: f.mod_version.clone(), ..Default::default() },
            ..Default::default()
        });
    }
    (wants, odd)
}

/// `plan_lan` once Modrinth was asked (`online`: it answered).
fn lan_decide(list: &LanList, wants: Vec<Want>, odd: usize, dir: &Path, r: &Report, online: bool) -> Plan {
    let mut plan = decide(list.name.clone(), &game(&list.mc, &list.loader, &list.loader_ver), wants, dir, r, true, online);
    if odd > 0 {
        plan.notes.push(t!("share-other-files", n = odd));
    }
    plan
}

// ---------- a world with its mods ----------

/// `want`, or "want (2)", "want (3)"… — the first name `taken` says no world has.
pub fn free_name(want: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(want) {
        return want.to_string();
    }
    (2..).map(|k| format!("{want} ({k})")).find(|n| !taken(n)).unwrap_or_default()
}

/// The worlds in a pack (`world_roots`): each one's folder, how big it is, and how many programs it has (`program`:
/// those are left out). `stem`: the pack file's name without its extension.
pub(crate) fn worlds_in<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, stem: &str) -> Vec<(String, u64, usize)> {
    let roots = world_roots(zip, stem);
    let mut found: Vec<(String, u64, usize)> = roots.iter().map(|(folder, _)| (folder.clone(), 0, 0)).collect();
    for k in 0..zip.len() {
        let Ok(f) = zip.by_index_raw(k) else { continue };
        let Some(name) = f.name().ok().map(|n| n.into_owned()) else { continue };
        for (w, (_, prefix)) in found.iter_mut().zip(&roots) {
            let Some(rest) = name.strip_prefix(prefix.as_str()).filter(|r| !r.is_empty() && !r.ends_with('/') && !junk(r)) else { continue };
            if program(rest) {
                w.2 += 1;
            } else {
                w.1 += f.size();
            }
        }
    }
    found
}

/// Where each world of a pack lies in it: (its folder's name, the path before its files). A Modrinth pack keeps them
/// as `overrides/saves/<folder>/`. Any other archive is a world from a site of maps: each folder with a `level.dat`
/// straight in it (not one inside another world: a copy kept in its folder), or the archive itself when its
/// `level.dat` is at the top, named after the file. Every part of the path is a plain name.
pub(crate) fn world_roots<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, stem: &str) -> Vec<(String, String)> {
    let names: Vec<String> = zip.file_names().flatten().map(|n| n.into_owned()).collect();
    let modrinth = names.iter().any(|n| n == INDEX);
    let mut roots: Vec<(String, String)> = Vec::new();
    for dir in names.iter().filter_map(|n| n.strip_suffix("level.dat")).filter(|d| d.is_empty() || d.ends_with('/')) {
        let parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
        if parts.iter().any(|p| !scan::plain_name(p)) || junk(dir) {
            continue;
        }
        let folder = if modrinth {
            match parts[..] {
                ["overrides", "saves", folder] => folder.to_string(),
                _ => continue,
            }
        } else {
            parts.last().map_or_else(|| world_name(stem), |p| p.to_string())
        };
        roots.push((folder, dir.to_string()));
    }
    let all = roots.clone();
    roots.retain(|(_, d)| !all.iter().any(|(_, o)| o.len() < d.len() && d.starts_with(o.as_str())));
    roots.sort();
    roots.dedup_by(|a, b| a.0 == b.0); // the same name twice: the first
    roots
}

/// What an archive made on a Mac adds beside the files (`__MACOSX/`, `._name`): no part of a world.
fn junk(path: &str) -> bool {
    path.split('/').any(|p| p == "__MACOSX" || p.starts_with("._"))
}

/// A pack file's name without its extension: what a world at the top of a map's archive is called.
pub(crate) fn stem_of(pack: &Path) -> String {
    pack.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

/// A world's folder name from a file's name: what a folder cannot have becomes "_"; none left: "World".
fn world_name(stem: &str) -> String {
    let name: String = stem.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let name = name.trim().trim_start_matches('.').trim_end_matches(['.', ' ']).chars().take(100).collect::<String>();
    if scan::plain_name(&name) { name } else { "World".into() }
}

/// Kinds of files that run as programs when opened (Windows', macOS's and Linux's own, scripts, shortcuts, Java): a
/// world needs none of them, so they never come in with one. By the extension of any part of the path, so a macOS
/// app (a folder "X.app") counts too.
const PROGRAMS: &[&str] = &[
    "exe", "com", "scr", "pif", "cpl", "msi", "msp", "msu", "dll", "sys", "ocx", "bat", "cmd", "ps1", "psm1", "psd1", "vb", "vbs", "vbe", "js", "jse",
    "wsf", "wsh", "hta", "lnk", "url", "scf", "reg", "jar", "jnlp", "appref-ms", "application", "sh", "bash", "zsh", "command", "app", "dmg", "pkg",
    "deb", "rpm", "apk", "appimage", "run", "py", "pyw", "so", "dylib",
];

/// Is this file of a world (its path inside the world, with '/') a program (`PROGRAMS`)?
pub(crate) fn program(rel: &str) -> bool {
    rel.split('/').any(|part| part.rsplit_once('.').is_some_and(|(_, ext)| PROGRAMS.iter().any(|p| ext.eq_ignore_ascii_case(p))))
}

fn or_file<'a>(version: &'a str, file: &'a str) -> &'a str {
    if version.is_empty() { file } else { version }
}

/// A plain list to paste into a chat: names and Modrinth links.
pub fn text_list(r: &Report) -> String {
    let mut out = format!("{}\n", t!("share-list-title", game = r.profile.label()));
    for kind in [Kind::Mod, Kind::Pack, Kind::Shader] {
        let list: Vec<&Item> = r.items.iter().filter(|i| i.kind == kind && i.enabled).collect();
        if list.is_empty() {
            continue;
        }
        let n = list.len();
        let title = match kind {
            Kind::Mod => t!("share-list-mods", n = n),
            Kind::Pack => t!("share-list-packs", n = n),
            _ => t!("share-list-shaders", n = n),
        };
        out += &format!("\n{title}\n");
        for it in list {
            let link = it.project.as_ref().map(|p| format!(" — https://modrinth.com/project/{}", p.slug)).unwrap_or_default();
            out += &format!("- {}{link}\n", it.name());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pack from a picture handed to another launcher: an .mrpack naming Modrinth's files for the pack's game; a file
    /// without its SHA-512 (the format asks for it) or with an odd name is left out.
    #[test]
    fn a_pack_for_another_launcher() {
        let dir = crate::testkit::temp("pack-remotes");
        let p = model::Profile { mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let file = |name: &str, sha512: &str| Remote { file: name.into(), url: format!("https://cdn.modrinth.com/data/AANobbMI/versions/x/{name}"), sha1: "1".repeat(40), sha512: sha512.into(), size: 10, ..Default::default() };
        let files = [(Kind::Mod, file("sodium.jar", &"5".repeat(128))), (Kind::Mod, file("nohash.jar", "")), (Kind::Pack, file("../evil.zip", &"6".repeat(128)))];
        let path = write_remotes(&dir, "Летние приключения 26.3", &p, &files).unwrap();
        let mut zip = zip::ZipArchive::new(File::open(&path).unwrap()).unwrap();
        let index: serde_json::Value = serde_json::from_reader(zip.by_name(INDEX).unwrap()).unwrap();
        assert_eq!(index["name"], "Летние приключения 26.3");
        assert_eq!(index["dependencies"]["fabric-loader"], "0.20.1");
        let paths: Vec<&str> = index["files"].as_array().unwrap().iter().filter_map(|f| f["path"].as_str()).collect();
        assert_eq!(paths, vec!["mods/sodium.jar"]);
        let _ = fs::remove_dir_all(&dir);
    }

    /// The game a pack is for, as the launcher names its version; and which of its files are settings for an
    /// installation of its own (not programs, not hidden, nothing that leads out of the folder).
    #[test]
    fn a_packs_game_and_its_settings() {
        let game = |deps: serde_json::Value| {
            let p = pack_game(&deps);
            (p.id, p.mc, p.loader, p.loader_ver)
        };
        let s = String::from;
        assert_eq!(game(json!({"minecraft": "26.2", "fabric-loader": "0.19.3"})), (s("fabric-loader-0.19.3-26.2"), s("26.2"), s("fabric"), s("0.19.3")));
        assert_eq!(game(json!({"minecraft": "26.2", "quilt-loader": "0.30.0"})).0, "quilt-loader-0.30.0-26.2");
        assert_eq!(game(json!({"minecraft": "1.21.1", "neoforge": "21.1.77"})).0, "neoforge-21.1.77");
        assert_eq!(game(json!({"minecraft": "1.20.1", "forge": "47.3.0"})).0, "1.20.1-forge-47.3.0");
        let first = pack_game(&json!({"minecraft": "1.20.1", "neoforge": "47.1.106"}));
        assert_eq!((first.id.as_str(), first.loader.as_str()), ("1.20.1-forge-47.1.106", "neoforge"));
        // It runs Forge's packs; Forge does not run its.
        let forge = json!({"minecraft": "1.20.1", "forge": "47.3.0"});
        assert!(warnings(&forge, &first).is_empty());
        assert_eq!(warnings(&json!({"minecraft": "1.20.1", "neoforge": "47.1.106"}), &pack_game(&forge)).len(), 1);
        assert_eq!(game(json!({"minecraft": "26.3"})), (s("26.3"), s("26.3"), String::new(), String::new()));
        for good in ["config/sodium-options.json", "options.txt", "config/xaero/minimap.txt", "servers.dat"] {
            assert!(setting(good), "{good}");
        }
        for bad in ["config/../../x.txt", "config/.hidden", "run.bat", "config/tool.exe", "modivi/settings.json", "saves/w/level.dat", "config/a:b"] {
            assert!(!setting(bad), "{bad}");
        }

        // Put into a game folder of its own: the good ones only, each a step of the batch.
        let root = crate::testkit::temp("pack-settings");
        let pack = root.join("p.mrpack");
        let mut z = zip::ZipWriter::new(File::create(&pack).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        for (name, text) in [("overrides/config/a/b.json", "{}"), ("overrides/options.txt", "lang:de_de"), ("client-overrides/config/c.toml", "x = 1"), ("overrides/config/run.bat", "echo")] {
            z.start_file(name, opts).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let game = root.join("game");
        let entries: Vec<String> = ["overrides/config/a/b.json", "overrides/options.txt", "client-overrides/config/c.toml", "overrides/config/run.bat"].map(String::from).into();
        let done = put_settings(&game, &pack, &entries, "s1").unwrap();
        assert_eq!(done.steps.len(), 3, "the program is left out");
        assert_eq!(fs::read_to_string(game.join("options.txt")).unwrap(), "lang:de_de");
        assert!(game.join("config/a/b.json").is_file() && game.join("config/c.toml").is_file() && !game.join("config/run.bat").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn server_folder_leaves_client_mods() {
        let base = crate::testkit::temp("server");
        fs::create_dir_all(base.join("mods")).unwrap();
        let item = |file: &str, server: Option<&str>, env: &str| {
            fs::write(base.join("mods").join(file), file).unwrap();
            Item {
                kind: Kind::Mod,
                path: base.join("mods").join(file),
                file: file.into(),
                enabled: true,
                local: model::Local { name: file.into(), env: env.into(), ..Default::default() },
                project: server.map(|s| model::Project { server: s.into(), ..Default::default() }),
                ..Default::default()
            }
        };
        let r = Report {
            profile: model::Profile { id: "x".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() },
            items: vec![item("both.jar", Some("required"), "*"), item("minimap.jar", Some("unsupported"), "*"), item("hud.jar", None, "client"), item("odd.jar", None, "*")],
            ..Default::default()
        };
        let out = server_folder(&r, &base).unwrap();
        assert!(out.join("both.jar").exists() && out.join("odd.jar").exists());
        assert!(!out.join("minimap.jar").exists() && !out.join("hud.jar").exists());
        let note = fs::read_to_string(out.join("ПРОЧТИ.txt")).unwrap();
        assert!(note.contains("minimap.jar") && note.contains("Fabric 0.20.1"), "{note}");
        let _ = fs::remove_dir_all(&base);
    }

    /// A jar with just a fabric.mod.json — enough for the scan to know the mod.
    fn jar(path: &Path, id: &str, version: &str) {
        crate::testkit::zip(path, &[("fabric.mod.json", &json!({"schemaVersion": 1, "id": id, "name": id.to_uppercase(), "version": version}).to_string())]);
    }

    /// Mods packed inside the pack (not Modrinth's: these test jars are unknown to it, online or not) are matched to
    /// the player's by mod id; the newer copy is offered, but unticked, with the missing one, in the group of mods
    /// Modrinth does not know. Ticked, they go in after the antivirus's look.
    #[test]
    fn import_keeps_newer_and_skips_the_same() {
        let base = crate::testkit::temp("import");
        let (mods, src) = (base.join("game/mods"), base.join("src"));
        fs::create_dir_all(&mods).unwrap();
        fs::create_dir_all(&src).unwrap();
        jar(&mods.join("a-1.0.jar"), "a", "1.0.0"); // older than the pack's
        jar(&mods.join("b-3.0.jar"), "b", "3.0.0"); // newer than the pack's
        jar(&mods.join("d.jar"), "d", "1.0.0"); // the very same file
        jar(&mods.join("e.jar.disabled"), "e", "1.0.0"); // the same file, switched off
        for (file, id, v) in [("a-2.0.jar", "a", "2.0.0"), ("b-1.0.jar", "b", "1.0.0"), ("c.jar", "c", "1.0.0")] {
            jar(&src.join(file), id, v);
        }
        fs::copy(mods.join("d.jar"), src.join("d.jar")).unwrap();
        fs::copy(mods.join("e.jar.disabled"), src.join("e.jar")).unwrap();
        let pack = base.join("p.mrpack");
        let mut z = zip::ZipWriter::new(File::create(&pack).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        z.start_file("modrinth.index.json", opts).unwrap();
        z.write_all(json!({"formatVersion": 1, "name": "test", "files": [], "dependencies": {"minecraft": "26.3"}}).to_string().as_bytes()).unwrap();
        for e in fs::read_dir(&src).unwrap().flatten() {
            z.start_file(format!("overrides/mods/{}", e.file_name().to_string_lossy()), opts).unwrap();
            z.write_all(&fs::read(e.path()).unwrap()).unwrap();
        }
        z.finish().unwrap();

        let p = model::Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let game = base.join("game");
        let plan = plan_import(&pack, &scan::scan_local(&game, &p)).unwrap();
        let line = |group: &str| plan.choices.iter().filter(|c| c.group == group).map(|c| (c.text.clone(), c.on)).collect::<Vec<_>>();
        let [.., strange, _, off] = groups();
        assert_eq!(line(strange), vec![("A: с 1.0.0 до 2.0.0".to_string(), false), ("C".to_string(), false)], "{:?}", plan.choices);
        assert_eq!(line(off), vec![("E".to_string(), false)]);
        assert_eq!((plan.choices.len(), plan.strange), (3, Some(strange)));
        assert!(plan.choices.iter().filter(|c| c.group == strange).all(|c| matches!(c.fix, Fix::Foreign { .. })));
        assert!(plan.kept.len() == 1 && plan.kept[0].starts_with("B: у тебя 3.0.0"), "{:?}", plan.kept);
        assert!(plan.notes.iter().any(|n| n.contains("точно такие же: 1")), "{:?}", plan.notes);

        // Ticked by the player: c arrives, a is swapped (the old one goes to the backup), b stays.
        for c in plan.choices.iter().filter(|c| c.group == strange) {
            crate::apply::apply(&c.fix, &game, &p, "s", &Default::default()).unwrap();
        }
        let mut have: Vec<String> = fs::read_dir(&mods).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        have.sort();
        assert_eq!(have, ["a-2.0.jar", "b-3.0.jar", "c.jar", "d.jar", "e.jar.disabled"]);
        assert!(game.join("modivi/backup/s/mods/a-1.0.jar").exists());
        let again = plan_import(&pack, &scan::scan_local(&game, &p)).unwrap();
        assert!(again.choices.iter().all(|c| c.group == off), "{:?}", again.choices);
        let _ = fs::remove_dir_all(&base);
    }

    /// Real network: a folder with two Modrinth mods and one home-made jar is exported, then imported
    /// into an empty folder, which must end up with the same files. A pack with an older Fabric API
    /// does not downgrade it, and a newer one offers the update. Run with `--ignored`.
    #[test]
    #[ignore]
    fn export_then_import() {
        let base = crate::testkit::temp("share");
        let (from, to, old) = (base.join("from"), base.join("to"), base.join("old"));
        let p = model::Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        for project in ["fabric-api", "cloth-config"] {
            crate::apply::apply(&Fix::Install { project: project.into(), kind: Kind::Mod, have: vec![], version: None }, &from, &p, "s", &Default::default()).unwrap();
        }
        fs::write(from.join("mods/homemade.jar"), b"not from modrinth").unwrap();
        let scanned = |d: &Path| {
            let mut r = scan::scan_local(d, &p);
            crate::net::modrinth::lookup(&mut r.items, &p, "release").unwrap();
            scan::relations(&mut r);
            r
        };
        let all = |r: &Report| r.items.iter().filter(|it| can_share(it)).map(|it| it.path.clone()).collect::<HashSet<_>>();
        let r = scanned(&from);
        let pack = export(&r, &base, &all(&r)).unwrap();

        fs::create_dir_all(to.join("mods")).unwrap();
        let plan = plan_import(&pack, &scan::scan_local(&to, &p)).unwrap();
        assert_eq!(plan.choices.len(), 3, "{:?}", plan.notes);
        let [get, _, _, _, newer, strange, ..] = groups();
        // The two from Modrinth are ticked; the home-made one is not.
        assert!(plan.choices.iter().all(|c| (c.on && c.group == get) || (!c.on && c.group == strange && c.text == "homemade.jar")), "{:?}", plan.choices);
        assert!(plan.warn.is_empty(), "{:?}", plan.warn);
        for c in &plan.choices {
            crate::apply::apply(&c.fix, &to, &p, "i", &Default::default()).unwrap();
        }
        let files = |d: &Path| {
            let mut v: Vec<(String, u64)> = fs::read_dir(d.join("mods")).unwrap().flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.metadata().unwrap().len())).collect();
            v.sort();
            v
        };
        assert_eq!(files(&from), files(&to));
        // Importing again changes nothing.
        assert!(plan_import(&pack, &scan::scan_local(&to, &p)).unwrap().choices.is_empty());

        // An older Fabric API in a pack: the newer one stays. The other way round: an update is offered.
        let older = crate::net::modrinth::versions("fabric-api", Kind::Mod, &p).unwrap().remove(1);
        crate::apply::apply(&Fix::Get { kind: Kind::Mod, new: older }, &old, &p, "s", &Default::default()).unwrap();
        let r_old = scanned(&old);
        let old_pack = export(&r_old, &base.join("old-pack"), &all(&r_old)).unwrap();
        let plan = plan_import(&old_pack, &scanned(&to)).unwrap();
        assert!(plan.choices.is_empty(), "{:?}", plan.choices);
        assert!(plan.kept.iter().any(|k| k.starts_with("Fabric API: у тебя")), "{:?}", plan.kept);
        let plan = plan_import(&pack, &r_old).unwrap();
        assert!(plan.choices.iter().any(|c| c.group == newer && c.on && c.text.starts_with("Fabric API: с ") && !c.more.is_empty()), "{:?}", plan.choices);
        let _ = fs::remove_dir_all(&base);
    }

    /// A pack saved twice in the same minute keeps both files; one that breaks off halfway (a file that cannot be
    /// read) leaves nothing behind.
    #[test]
    fn saved_packs_are_whole_and_kept() {
        let base = crate::testkit::temp("export");
        let mods = base.join("game/mods");
        fs::create_dir_all(&mods).unwrap();
        jar(&mods.join("a.jar"), "a", "1.0.0");
        let p = model::Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let r = scan::scan_local(&base.join("game"), &p);
        let keep: HashSet<PathBuf> = r.items.iter().map(|it| it.path.clone()).collect();
        let out = base.join("out");
        let (one, two) = (export(&r, &out, &keep).unwrap(), export(&r, &out, &keep).unwrap());
        assert!(one != two && one.exists() && two.exists(), "{one:?} {two:?}");
        #[cfg(windows)]
        {
            // Locked by another program: it opens, but cannot be read.
            let lock = File::options().read(true).write(true).open(mods.join("a.jar")).unwrap();
            lock.lock().unwrap();
            let broken = base.join("broken");
            assert!(export(&r, &broken, &keep).is_err());
            assert_eq!(fs::read_dir(&broken).unwrap().count(), 0, "no half pack");
        }
        let _ = fs::remove_dir_all(&base);
    }

    /// A pack's list far bigger than any real one (a trap: a small file that unpacks into gigabytes) is not read.
    #[test]
    fn a_huge_pack_list_is_not_read() {
        let base = crate::testkit::temp("huge-index");
        let pack = base.join("p.mrpack");
        let index = format!("{{\"formatVersion\": 1, \"name\": \"big\", \"files\": [], \"summary\": \"{}\"}}", "x".repeat(crate::game::jar::ENTRY_LIMIT as usize));
        crate::testkit::zip(&pack, &[("modrinth.index.json", &index)]);
        assert_eq!(plan_import(&pack, &Report::default()).err(), Some(t!("share-no-index")));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn refuses_odd_paths() {
        assert!(split("mods/a.jar").is_some());
        // On Windows "C:x.jar" joined to a folder is "x.jar" in drive C's own folder, and "x.jar:s" a hidden stream.
        for bad in ["config/a.json", "mods/../../evil.jar", "mods/sub/a.jar", "mods/.hidden", "../mods/a.jar", "mods/", "mods/C:x.jar", "mods/x.jar:s", "mods/a\\b.jar", "mods/x.jar."] {
            assert!(split(bad).is_none(), "{bad}");
        }
    }

    /// A friend's pack over Wi-Fi without the internet, decided by what the sharer's Modivi knew: a newer copy it knew
    /// from Modrinth is offered as an update, a missing mod it did not know comes unticked, the very same file is left
    /// alone. With Modrinth's answer, what Modrinth does not confirm is unticked too. Then the files, as they come over
    /// Wi-Fi (<dir>/<sha1>/<name>), are put in, the old copy into the backup.
    #[test]
    fn a_friends_pack_over_wifi() {
        let base = crate::testkit::temp("wifi-pack");
        let (friend, game, got) = (base.join("friend"), base.join("game"), base.join("got"));
        fs::create_dir_all(friend.join("mods")).unwrap();
        fs::create_dir_all(game.join("mods")).unwrap();
        jar(&friend.join("mods/a-2.0.jar"), "a", "2.0.0");
        jar(&friend.join("mods/b.jar"), "b", "1.0.0");
        jar(&friend.join("mods/c.jar"), "c", "1.0.0");
        jar(&game.join("mods/a-1.0.jar"), "a", "1.0.0");
        fs::copy(friend.join("mods/c.jar"), game.join("mods/c.jar")).unwrap();
        let p = model::Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let on_modrinth = |r: &mut Report, file: &str, version: &str, date: &str| {
            let it = r.items.iter_mut().find(|it| it.file == file).unwrap();
            it.current = Some(Remote { project: "AAAAAAAA".into(), version_id: format!("v{version}"), version: version.into(), date: date.into(), channel: "release".into(), sha1: it.local.sha1.clone(), ..Default::default() });
        };
        let mut theirs = scan::scan_local(&friend, &p);
        on_modrinth(&mut theirs, "a-2.0.jar", "2.0.0", "2026-10-01T00:00:00Z");
        let mut mine = scan::scan_local(&game, &p);
        on_modrinth(&mut mine, "a-1.0.jar", "1.0.0", "2026-01-01T00:00:00Z");

        let all = theirs.items.iter().filter(|it| can_share(it)).map(|it| it.path.clone()).collect();
        let (list, paths) = lan_list(&theirs, &all);
        assert_eq!((list.files.len(), paths.len()), (3, 3));
        assert!(list.matches_offer(&list.id));
        let mut changed = list.clone();
        changed.files.pop();
        assert!(!changed.matches_offer(&list.id));
        assert!(!list.matches_offer("a different offer"));
        let (again, _) = lan_list(&theirs, &all);
        assert_eq!(list.id, again.id, "the same files give the same id");
        // As it goes over the network.
        let list: LanList = serde_json::from_slice(&serde_json::to_vec(&list).unwrap()).unwrap();
        let (wants, odd) = lan_wants(&list);
        let plan = lan_decide(&list, wants, odd, &got, &mine, false);
        let [.., newer, strange, _, _] = groups();
        let line = |plan: &Plan, text: &str| plan.choices.iter().find(|c| c.text.starts_with(text)).map(|c| (c.group, c.on)).unwrap_or_else(|| panic!("{text}: {:?}", plan.choices));
        assert_eq!(plan.choices.len(), 2, "{:?}", plan.choices);
        assert_eq!(line(&plan, "B"), (strange, false));
        assert_eq!(line(&plan, "A: "), (newer, true));
        assert!(plan.notes.iter().any(|n| n.contains(": 1")), "the same c is left alone: {:?}", plan.notes);
        assert!(plan.notes.contains(&t!("share-lan-offline")) && plan.notes.contains(&t!("share-strange-offline")), "{:?}", plan.notes);
        // Modrinth answered and knows neither: both are unticked, whatever the friend's Modivi said.
        let online = lan_decide(&list, lan_wants(&list).0, 0, &got, &mine, true);
        assert_eq!((line(&online, "B"), line(&online, "A: ")), ((strange, false), (strange, false)));

        // The files come over Wi-Fi into <got>/<sha1>/<name>; then the ticked fixes put them in.
        for f in &list.files {
            fs::create_dir_all(got.join(&f.sha1)).unwrap();
            fs::copy(&paths[&f.sha1], got.join(&f.sha1).join(&f.file)).unwrap();
        }
        for c in &plan.choices {
            crate::apply::apply(&c.fix, &game, &p, "w", &Default::default()).unwrap();
        }
        let mut have: Vec<String> = fs::read_dir(game.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        have.sort();
        assert_eq!(have, ["a-2.0.jar", "b.jar", "c.jar"]);
        assert!(game.join("modivi/backup/w/mods/a-1.0.jar").exists(), "the old copy is in the backup");
        let _ = fs::remove_dir_all(&base);
    }

    /// Which files come ticked: Modrinth's own (downloaded, or packed in and known by their SHA-1), and resource packs and
    /// shaders, as before. A mod Modrinth does not know, from the pack's file or a friend, missing or newer, comes
    /// unticked in a group of its own, and the antivirus looks at it before it goes in (`Fix::Foreign`). Without the
    /// internet a friend's mod counts as known only when the friend's Modivi knew it from Modrinth.
    /// A mod of a pack is shown as the lists show mods: its picture and what it does come from Modrinth with the file's
    /// version; a mod the player has goes by the player's own name, with both versions.
    #[test]
    fn a_packs_mods_have_their_faces() {
        crate::i18n::set("ru");
        let mine = Item { kind: Kind::Mod, file: "lith-1.0.jar".into(), path: "game/mods/lith-1.0.jar".into(), enabled: true, local: Local { name: "Lithium".into(), id: "lithium".into(), version: "1.0.0".into(), sha1: "1".repeat(40), ..Default::default() }, ..Default::default() };
        let r = Report { profile: Profile { mc: "26.3".into(), loader: "fabric".into(), ..Default::default() }, items: vec![mine], ..Default::default() };
        let known = |file: &str, id: &str, title: &str, version: &str| {
            let remote = Remote { project: id.into(), version: version.into(), file: file.into(), url: format!("https://cdn.modrinth.com/data/{id}/x/{file}"), ..Default::default() };
            Want { kind: Kind::Mod, file: file.into(), sha1: format!("{file:0>40}"), remote: Some(remote), known: true, checked: true, title: title.into(), slug: id.into(), icon: format!("https://cdn.modrinth.com/{id}.png"), about: format!("{title} does things."), local: Local { id: id.to_lowercase(), ..Default::default() }, ..Default::default() }
        };
        let plan = decide("p".into(), &json!({"minecraft": "26.3"}), vec![known("fc.jar", "FerriteCore", "FerriteCore", "9.0.0"), known("lith-2.0.jar", "lithium", "Lithium", "2.0.0")], Path::new("p.mrpack"), &r, false, true);
        let look = |name: &str| plan.choices.iter().find_map(|c| c.look.as_ref().filter(|l| l.name == name)).unwrap_or_else(|| panic!("{name}: {:?}", plan.choices));
        let fc = look("FerriteCore");
        assert_eq!((fc.icon.as_str(), fc.version.as_str(), fc.about.as_str()), ("https://cdn.modrinth.com/FerriteCore.png", "9.0.0", "FerriteCore does things."));
        // Modrinth's version names are free text: held against a jar's number, nobody can tell which is newer.
        assert_eq!(look("Lithium").version, t!("share-ver-unsure", ours = "1.0.0", theirs = "2.0.0"));
    }

    #[test]
    fn mods_nobody_vouches_for_come_unticked() {
        let local = |id: &str, version: &str| Local { id: id.into(), version: version.into(), ..Default::default() };
        let mine = Item { kind: Kind::Mod, file: "old-1.0.jar".into(), path: "game/mods/old-1.0.jar".into(), enabled: true, local: Local { name: "Old".into(), sha1: "1".repeat(40), ..local("old", "1.0.0") }, ..Default::default() };
        let r = Report { profile: Profile { mc: "26.3".into(), loader: "fabric".into(), ..Default::default() }, items: vec![mine], ..Default::default() };
        // A file packed in (or come from a friend), and whether Modrinth knows it now or the friend's Modivi knew it.
        let packed = |kind, file: &str, checked: bool, vouched: bool| Want {
            kind,
            file: file.into(),
            sha1: format!("{file:0>40}"),
            entry: Some(format!("x/{file}")),
            checked,
            vouched,
            local: local(file.split(['-', '.']).next().unwrap_or(file), "2.0.0"),
            ..Default::default()
        };
        let [get, take, friendly, stranger, _, strange, ..] = groups();
        let got = |plan: &Plan, text: &str| {
            let c = plan.choices.iter().find(|c| c.text.starts_with(text)).unwrap_or_else(|| panic!("{text}: {:?}", plan.choices));
            (c.group, c.on, matches!(c.fix, Fix::Foreign { .. }))
        };
        let deps = json!({"minecraft": "26.3"});

        // From a pack's file, Modrinth answering.
        let wants = || {
            vec![
                download(Kind::Mod, "get.jar", "https://cdn.modrinth.com/data/AAAAAAAA/versions/v/get.jar", &"2".repeat(40), "", 1),
                packed(Kind::Mod, "known.jar", true, false),
                packed(Kind::Mod, "home.jar", false, false),
                packed(Kind::Pack, "look.zip", false, false),
                packed(Kind::Mod, "old-2.0.jar", false, false),
            ]
        };
        let plan = decide("p".into(), &deps, wants(), Path::new("p.mrpack"), &r, false, true);
        assert_eq!(got(&plan, "get.jar"), (get, true, false));
        assert_eq!(got(&plan, "known.jar"), (take, true, false));
        assert_eq!(got(&plan, "look.zip"), (take, true, false), "a resource pack as before");
        assert_eq!(got(&plan, "home.jar"), (strange, false, true));
        assert_eq!(got(&plan, "Old: "), (strange, false, true), "a newer copy nobody vouches for is not ticked either");
        assert_eq!(plan.strange, Some(strange));
        assert!(plan.notes.contains(&t!("share-strange")), "{:?}", plan.notes);

        // The same without the internet: nothing is checked, and the note says so.
        let mut offline = wants();
        offline.iter_mut().for_each(|w| w.checked = false);
        let plan = decide("p".into(), &deps, offline, Path::new("p.mrpack"), &r, false, false);
        assert_eq!((got(&plan, "known.jar"), got(&plan, "look.zip")), ((strange, false, true), (take, true, false)));
        assert!(plan.notes.contains(&t!("share-offline")) && plan.notes.contains(&t!("share-strange-offline")), "{:?}", plan.notes);

        // From a friend: what Modrinth confirms is ticked; without the internet, what the friend's Modivi knew.
        let friends = || vec![packed(Kind::Mod, "sure.jar", true, true), packed(Kind::Mod, "said.jar", false, true), packed(Kind::Mod, "home.jar", false, false), packed(Kind::Shader, "sky.zip", false, false)];
        let plan = decide("f".into(), &deps, friends(), Path::new("dir"), &r, true, true);
        assert_eq!((got(&plan, "sure.jar"), got(&plan, "said.jar"), got(&plan, "home.jar")), ((friendly, true, false), (strange, false, true), (strange, false, true)));
        assert_eq!(got(&plan, "sky.zip"), (stranger, true, false), "a shader Modrinth does not know: as before");
        let mut offline = friends();
        offline.iter_mut().for_each(|w| w.checked = false);
        let plan = decide("f".into(), &deps, offline, Path::new("dir"), &r, true, false);
        assert_eq!((got(&plan, "sure.jar"), got(&plan, "said.jar"), got(&plan, "home.jar")), ((friendly, true, false), (friendly, true, false), (strange, false, true)));

        // Nothing of the kind: no question.
        let plan = decide("p".into(), &deps, vec![packed(Kind::Mod, "known.jar", true, false)], Path::new("p.mrpack"), &r, false, true);
        assert_eq!(plan.strange, None);
    }

    /// A world's programs are told apart by the extension of any part of their path.
    #[test]
    fn programs_in_a_world() {
        for yes in ["start.exe", "run.BAT", "a/b/x.jar", "tools/Evil.app/Contents/MacOS/evil", "s.ps1", "link.lnk", "go.sh", "x.vbs", "lib.dll"] {
            assert!(program(yes), "{yes}");
        }
        for no in ["level.dat", "level.dat_old", "region/r.0.0.mca", "datapacks/d.zip", "data/raids.dat", "icon.png", "stats/x.json", "DIM-1/data", "serverconfig/a.toml", "data/DistantHorizons.sqlite"] {
            assert!(!program(no), "{no}");
        }
    }

    /// A picture holds every Modrinth file with its kind, 7 bytes each; a file Modrinth does not have stays out.
    #[test]
    fn picture_bytes_read_back() {
        let base = crate::testkit::temp("picture-bytes");
        let item = |kind, file: &str, version: &str, sha1: &str| {
            fs::write(base.join(file), file).unwrap();
            Item {
                kind,
                path: base.join(file),
                file: file.into(),
                enabled: true,
                local: model::Local { name: file.into(), sha1: sha1.into(), ..Default::default() },
                current: (!version.is_empty()).then(|| Remote { version_id: version.into(), ..Default::default() }),
                ..Default::default()
            }
        };
        let r = Report {
            profile: model::Profile { id: "x".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() },
            items: vec![
                item(Kind::Mod, "a.jar", "9mx5Zplf", "ab12"),
                item(Kind::Pack, "b.zip", "00000000", "07ff"),
                item(Kind::Shader, "c.zip", "zzzzzzzz", "ff00"),
                item(Kind::Mod, "home.jar", "", "1234"),
            ],
            ..Default::default()
        };
        let all = r.items.iter().map(|it| it.path.clone()).collect();
        let (bytes, left, counts) = picture_bytes(&r, &all);
        assert_eq!((left, counts), (vec!["home.jar".to_string()], [1, 1, 1]));
        assert_eq!(bytes.len(), 1 + 5 + 7 + 7 + 3 + 3 * 7);
        let code = read_code(&bytes).unwrap();
        assert_eq!((code.mc.as_str(), code.loader.as_str(), code.loader_ver.as_str()), ("26.3", "fabric", "0.20.1"));
        let files: Vec<(Kind, &str, u8)> = code.files.iter().map(|(k, id, h)| (*k, id.as_str(), *h)).collect();
        assert_eq!(files, [(Kind::Mod, "9mx5Zplf", 0xab), (Kind::Pack, "00000000", 0x07), (Kind::Shader, "zzzzzzzz", 0xff)]);
        assert!(read_code(&bytes[..bytes.len() - 1]).is_none(), "cut short");
        let _ = fs::remove_dir_all(&base);
    }

    /// Real network: the picture of two Modrinth mods fills an empty folder with the same files, and putting
    /// it in again changes nothing. Run with `--ignored`.
    #[test]
    #[ignore]
    fn picture_then_import() {
        let base = crate::testkit::temp("picture");
        let (from, to) = (base.join("from"), base.join("to"));
        let p = model::Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        for project in ["fabric-api", "cloth-config"] {
            crate::apply::apply(&Fix::Install { project: project.into(), kind: Kind::Mod, have: vec![], version: None }, &from, &p, "s", &Default::default()).unwrap();
        }
        let mut r = scan::scan_local(&from, &p);
        crate::net::modrinth::lookup(&mut r.items, &p, "release").unwrap();
        scan::relations(&mut r);
        let all = r.items.iter().filter(|it| can_share(it)).map(|it| it.path.clone()).collect();
        let (bytes, left, counts) = picture_bytes(&r, &all);
        assert!(left.is_empty() && counts == [2, 0, 0], "{left:?} {counts:?}");
        assert!(crate::share::picture::encode(&bytes).is_some());

        fs::create_dir_all(to.join("mods")).unwrap();
        let plan = plan_code(&bytes, &scan::scan_local(&to, &p)).unwrap();
        let [get, ..] = groups();
        assert!(plan.warn.is_empty(), "{:?}", plan.warn);
        assert!(plan.choices.len() == 2 && plan.choices.iter().all(|c| c.on && c.group == get), "{:?}", plan.choices);
        for c in &plan.choices {
            crate::apply::apply(&c.fix, &to, &p, "i", &Default::default()).unwrap();
        }
        let files = |d: &Path| {
            let mut v: Vec<(String, u64)> = fs::read_dir(d.join("mods")).unwrap().flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.metadata().unwrap().len())).collect();
            v.sort();
            v
        };
        assert_eq!(files(&from), files(&to));
        assert!(plan_code(&bytes, &scan::scan_local(&to, &p)).unwrap().choices.is_empty());
        let _ = fs::remove_dir_all(&base);
    }
}
