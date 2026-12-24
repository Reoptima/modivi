//! «Поставить рядом»: a newer game version as an installation of its own beside the old one, with the old game's worlds,
//! settings and packs copied in. The old game is only read: not a byte of it changes.
//!
//! Everything is copied into Modivi's folder of the new game first (`stage`) and moved into its place at the end, so a
//! copy broken off leaves no half game. The launcher hears of the installation just before that (`official::enter`):
//! from then on the player sees the game, whatever breaks off, and Modivi can finish it or take it away.

use crate::apply::{Done, Fix, Watch};
use crate::fault;
use crate::game::changes::{self, Undo};
use crate::game::model::{Kind, Profile};
use crate::game::wait::Wait;
use crate::game::{prefs, scan};
use crate::launcher::{official, others, prism, starter};
use crate::share::pack::err;
use crate::share::world_pack::{world_files, world_open};
use crate::world::{copies, mods};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// What goes from the old game into the new one.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carry {
    pub name: String, // the new installation's
    pub from: PathBuf,
    pub old: Profile,
    pub worlds: Vec<String>, // folders of `saves`
    pub parts: Vec<String>,  // files and folders of the game folder itself (`Take::names`)
    pub mods: Vec<String>,   // files of `mods` that run in the new game as they are
    pub gone: Vec<String>,   // the names of the mods that stay behind: not out for the new version
    pub wait: Option<Wait>,  // those waited for in the new game
}

/// Prism's records of the mods, inside the game.
const RECORDS: &str = "mods/.index";

/// How the window's list of files calls everything but the worlds.
pub const REST: &str = "@rest";

/// What may be taken along besides the worlds and the mods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Own,   // the game's own settings and the servers' list
    Mods,  // the mods' settings
    Packs, // resource packs and shaders
    Marks, // maps, waypoints and schematics that mods keep outside the worlds (as `game::space::what` knows them)
}

pub const PARTS: [Part; 4] = [Part::Own, Part::Mods, Part::Packs, Part::Marks];

fn part_of(name: &str) -> Option<Part> {
    Some(match name.to_lowercase().as_str() {
        "options.txt" | "servers.dat" | "hotbar.nbt" => Part::Own,
        "config" | "defaultconfigs" => Part::Mods,
        "resourcepacks" | "shaderpacks" => Part::Packs,
        "xaero" | "xaeroworldmap" | "journeymap" | "voxelmap" | "schematics" => Part::Marks,
        n if n.starts_with("xaerowaypoints") => Part::Marks,
        _ => return None,
    })
}

/// One of `PARTS` as the old game has it.
#[derive(Debug, Default)]
pub struct Take {
    pub names: Vec<String>,
    pub size: u64,
    pub n: usize, // archives and folders right inside: how many packs
}

/// The old game's worlds and parts with their sizes, for the question. Off the window's thread: a walk through them all.
pub struct Look {
    pub worlds: Vec<(mods::World, Result<u64, String>)>, // the last played first; why one cannot be copied
    pub takes: Vec<Take>,                                // as `PARTS`
}

pub fn look(root: &Path) -> Look {
    let worlds = copies::faces(root).into_iter().map(|w| { let size = copies::here(root, &w.name).size; (w, size) }).collect();
    let mut takes: Vec<Take> = PARTS.iter().map(|_| Take::default()).collect();
    for e in fs::read_dir(root).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if let Some(k) = part_of(&name).and_then(|p| PARTS.iter().position(|x| *x == p)) {
            // Of a folder of packs with a launcher's records alone (Prism's «.index») there is nothing to take.
            let kind = Kind::from_dir(&name.to_lowercase());
            let inside: Vec<PathBuf> = fs::read_dir(e.path()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| kind.is_none_or(|k| !scan::theirs(k, p))).collect();
            let mut files = Files::new();
            let _ = walk(&e.path(), name.clone(), &mut Vec::new(), &mut files); // what it is, the copy says
            if files.is_empty() || kind.is_some() && inside.is_empty() {
                continue; // an empty folder: the game makes its own
            }
            takes[k].size += files.iter().map(|f| f.2).sum::<u64>();
            takes[k].n += inside.iter().filter(|p| p.is_dir() || p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip"))).count();
            takes[k].names.push(name);
        }
    }
    takes.iter_mut().for_each(|t| t.names.sort());
    Look { worlds, takes }
}

/// The free room where folder `dir` will be: it, and the ones it goes into, may not be there yet.
pub fn room(dir: &Path) -> Option<u64> {
    dir.ancestors().find(|d| d.is_dir()).and_then(crate::os::free_space)
}

/// Where the files are: the path inside the new game, with '/'; the old game's file; how big.
type Files = Vec<(String, PathBuf, u64)>;

/// Every file at `at`, as `rel` in the new game. What a link leads to is taken for what it is there; `links` are the
/// folders come through, so one that leads back up ends.
fn walk(at: &Path, rel: String, links: &mut Vec<PathBuf>, out: &mut Files) -> std::io::Result<()> {
    let meta = fs::metadata(at)?;
    if !meta.is_dir() {
        out.push((rel, at.to_path_buf(), meta.len()));
        return Ok(());
    }
    let real = fs::canonicalize(at)?;
    if links.contains(&real) {
        return Ok(());
    }
    links.push(real);
    for e in fs::read_dir(at)? {
        let e = e?;
        walk(&e.path(), format!("{rel}/{}", e.file_name().to_string_lossy()), links, out)?;
    }
    links.pop();
    Ok(())
}

/// The folder a new game's own folder is made in: Prism plays in "minecraft" inside its instance's.
fn outer<'a>(root: &'a Path, p: &Profile) -> &'a Path {
    if p.launcher == others::PRISM { root.parent().unwrap_or(root) } else { root }
}

/// Nothing but Modivi's own folder is in the new game's folder, or there is none yet.
fn free(root: &Path, p: &Profile) -> bool {
    let only = |dir: &Path, name: &str| fs::read_dir(dir).map_or(true, |d| d.flatten().all(|e| e.file_name() == name));
    only(root, "modivi") && (outer(root, p) == root || only(outer(root, p), &changes::name(root)))
}

fn stage(root: &Path) -> (PathBuf, PathBuf) {
    let home = prefs::home(root);
    (home.join("new"), home.join("new.lock"))
}

/// Whether the launcher has a game in folder `root`.
fn listed(root: &Path, p: &Profile) -> bool {
    if p.launcher == others::PRISM {
        return root.with_file_name("instance.cfg").exists();
    }
    let home = p.launcher_home(root);
    official::launcher_read(&home).is_ok_and(|j| starter::own_dirs(&j, &home).iter().any(|(_, dir)| dir == root))
}

/// Takes the empty folders of a new game away, when nothing came of it.
fn tidy(root: &Path, p: &Profile) {
    let home = prefs::home(root);
    for dir in [&home.join("backup"), &home, root, outer(root, p)] {
        let _ = fs::remove_dir(dir); // only an empty one goes
    }
}

/// What a copy broken off with Modivi itself (switched off, killed) left beside: only Modivi's own unfinished folder in
/// a folder with nothing else, that no launcher knows. One being filled is locked.
fn sweep(root: &Path, p: &Profile) {
    let Some(games) = outer(root, p).parent() else { return };
    for e in fs::read_dir(games).into_iter().flatten().flatten() {
        let there = if outer(root, p) == root { e.path() } else { e.path().join(changes::name(root)) };
        let (new, lock) = stage(&there);
        if there != root && free(&there, p) && !listed(&there, p) && File::options().write(true).open(&lock).is_ok_and(|f| f.try_lock().is_ok()) {
            let _ = fs::remove_dir_all(new);
            let _ = fs::remove_file(lock);
            tidy(&there, p);
        }
    }
}

/// The old game is closed: its worlds and settings would change under the copy.
fn closed(c: &Carry) -> Result<(), String> {
    let open = scan::game_running(&c.from, &c.old) || cfg!(windows) && c.worlds.iter().any(|w| world_open(&c.from.join("saves").join(w)));
    if open { Err(t!("copies-game-open")) } else { Ok(()) }
}

/// Makes the new game in folder `root`: copies all, tells its launcher, and puts what is copied into its place. When it
/// does not go, nothing is left; its undo takes all of it out. `left`: this and what comes after it, for the game's
/// journal, should the computer go off in the middle. Then the launcher has the game already, and it is made anew here.
pub fn carry(root: &Path, p: &Profile, c: &Carry, left: &[Fix], stamp: &str, watch: &dyn Watch) -> Result<Done, String> {
    let (new, lock) = stage(root);
    let again = lock.exists() && listed(root, p);
    if !again && !free(root, p) {
        return Err(t!("net-install-folder", path = outer(root, p).display().to_string()));
    }
    // What would stop it at the end: better known before gigabytes are copied.
    let mut loader = None;
    if p.official() {
        starter::closed()?;
        loader = official::loader_file(&p.launcher_home(root), p)?;
    }
    closed(c)?;
    sweep(root, p);
    fs::create_dir_all(prefs::home(root)).map_err(err)?;
    let held = File::create(&lock).map_err(err)?;
    held.try_lock().map_err(|_| t!("net-install-folder", path = root.display().to_string()))?;
    let held = crate::os::Held(held);
    let _ = fs::remove_dir_all(&new);
    let made = fs::create_dir_all(&new).map_err(err).and_then(|()| fill(&new, root, c, watch)).and_then(|tops| {
        if p.official() {
            watch.launcher(); // opened meanwhile, it would write its own list over the new entry
        }
        if watch.stopped() {
            return Err(String::new());
        }
        changes::start_journal(root, stamp, Some(serde_json::json!({ "profile": &p.id, "fixes": left })))?;
        // Modivi's own notes: without them the game is whole all the same.
        let born = Born { from: c.old.mc.clone(), at: crate::time::now(), stamp: stamp.into() };
        let _ = serde_json::to_vec(&born).map(|b| prefs::write_whole(&prefs::home(root).join(BORN), &b));
        let _ = c.wait.as_ref().map(|w| crate::game::wait::save(root, Some(w)));
        let entry = official::enter(root, p, &c.name, loader.as_ref(), again, stamp)?;
        #[cfg(test)]
        tests::power_off();
        let mut steps = place(&new, root, tops, again).inspect_err(|_| official::leave(&entry))?;
        steps.extend(entry);
        Ok(steps)
    });
    let _ = fs::remove_dir_all(&new);
    drop(held);
    if made.is_ok() || !again {
        let _ = fs::remove_file(&lock); // else it still tells that the game there is a half-made one
    }
    let steps = made.inspect_err(|_| {
        let _ = fs::remove_file(prefs::home(root).join(BORN));
        let _ = crate::game::wait::save(root, None);
        changes::finish_empty(root, stamp);
        tidy(root, p);
    })?;
    Ok(Done { log: t!("beside-carried", version = &c.old.mc), steps, freed: 0 })
}

/// What goes into its place in one move: its folder in the game and its name.
type Top = (String, String);

/// Copies all into `new`, and says what is there.
fn fill(new: &Path, root: &Path, c: &Carry, watch: &dyn Watch) -> Result<Vec<Top>, String> {
    let mut tops: Vec<Top> = Vec::new();
    let mut lots: Vec<(&str, String, Files)> = Vec::new();
    for w in &c.worlds {
        let dir = c.from.join("saves").join(w);
        if !scan::plain_name(w) || !dir.join("level.dat").is_file() {
            return Err(t!("world_share-gone"));
        }
        let name = mods::face(&dir).map_or_else(|| w.clone(), |f| f.shown().to_string());
        let files = world_files(&dir).inspect_err(|e| watch.failed(w, &name, &fault::told(e), crate::apply::Help::Nothing))?;
        lots.push((w, name, files.into_iter().map(|(rel, at, size)| (format!("saves/{w}/{rel}"), at, size)).collect()));
        tops.push(("saves".into(), w.clone()));
    }
    let mut rest = Files::new();
    let mut take = |dir: &str, name: &str| {
        let rel = if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") };
        walk(&c.from.join(&rel), rel, &mut Vec::new(), &mut rest).map_err(|e| changes::busy(name, &e))
    };
    for name in c.parts.iter().filter(|n| scan::plain_name(n) && c.from.join(n).exists()) {
        take("", name)?;
        tops.push((String::new(), name.clone()));
    }
    for name in c.mods.iter().filter(|n| scan::plain_name(n)) {
        take("mods", name)?;
        tops.push(("mods".into(), name.clone()));
        if let Some(record) = prism::record_of(&c.from, name) {
            take(RECORDS, &record)?;
            tops.push((RECORDS.into(), record));
        }
    }
    lots.push((REST, t!("beside-rest"), rest));

    let size = |f: &Files| f.iter().map(|f| f.2).sum::<u64>();
    let need = lots.iter().map(|l| size(&l.2)).sum();
    if let Some(lack) = copies::lack(room(root), need) {
        let why = t!("copies-no-room", lack = crate::ui::size_text(lack));
        watch.failed(lots[0].0, &lots[0].1, &why, crate::apply::Help::Space);
        return Err(why);
    }
    for (id, name, files) in &lots {
        watch.coming(id, name, 0, size(files));
    }
    let mut buf = vec![0; 1 << 20];
    let mut asked = Instant::now();
    for (id, name, files) in &lots {
        let (all, mut done) = (size(files), 0);
        let result = files.iter().try_for_each(|f| {
            copy(f, new, &mut buf, &mut |n| {
                if watch.stopped() {
                    return Err(String::new());
                }
                if asked.elapsed() > Duration::from_secs(3) {
                    closed(c)?;
                    asked = Instant::now();
                }
                done += n;
                watch.coming(id, name, done, all);
                Ok(())
            })
        });
        if let Err(e) = result {
            if !watch.stopped() {
                watch.failed(id, name, &fault::told(&e), if fault::of_text(&e) == Some(fault::Fault::Full) { crate::apply::Help::Space } else { crate::apply::Help::Retry });
            }
            return Err(e);
        }
    }
    closed(c)?;
    Ok(tops)
}

/// One file with its time, which tells a world played later (`played`). What changed meanwhile is not a copy.
fn copy((rel, at, size): &(String, PathBuf, u64), new: &Path, buf: &mut [u8], step: &mut dyn FnMut(u64) -> Result<(), String>) -> Result<(), String> {
    let to = new.join(rel);
    fs::create_dir_all(to.parent().unwrap_or(new)).map_err(err)?;
    let time = |f: &File| f.metadata().and_then(|m| m.modified()).ok();
    let mut from = File::open(at).map_err(|e| changes::busy(&changes::name(at), &e))?;
    let before = time(&from);
    let mut file = File::create(&to).map_err(err)?;
    let mut done = 0;
    step(0)?;
    loop {
        let n = from.read(buf).map_err(|e| changes::busy(&changes::name(at), &e))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(err)?;
        done += n as u64;
        step(n as u64)?;
    }
    if done != *size || fs::metadata(at).and_then(|m| m.modified()).ok() != before {
        return Err(t!("copies-changed"));
    }
    if let Some(t) = before {
        file.set_modified(t).map_err(err)?;
    }
    Ok(())
}

/// Moves what is copied into the game's folder: renames on one disk. When one does not go, those before it go back.
/// `again`: the player may have opened the half-made game, and what is there by now stays.
fn place(new: &Path, root: &Path, tops: Vec<Top>, again: bool) -> Result<Vec<Undo>, String> {
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut go = |rel: String| -> std::io::Result<()> {
        let (from, to) = (new.join(&rel), root.join(&rel));
        fs::create_dir_all(to.parent().unwrap_or(root))?;
        fs::rename(&from, &to)?;
        moved.push((from, to));
        Ok(())
    };
    let mut steps = Vec::new();
    for (dir, name) in tops {
        if again && root.join(&dir).join(&name).exists() {
            continue;
        }
        if let Err(e) = go(if dir.is_empty() { name.clone() } else { format!("{dir}/{name}") }) {
            moved.iter().rev().for_each(|(from, to)| { let _ = fs::rename(to, from); });
            for dir in [RECORDS, "mods", "saves"] {
                let _ = fs::remove_dir(root.join(dir)); // only an empty one goes
            }
            return Err(changes::busy(&name, &e));
        }
        steps.push(Undo { dir, new: Some(name), ..Default::default() });
    }
    Ok(steps)
}

const BORN: &str = "beside.json";

/// That a game was made beside another one: kept in Modivi's folder of it.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Born {
    pub from: String,  // the old game's version
    pub at: u64,       // when
    pub stamp: String, // the change that made it, in its history
}

pub fn born(root: &Path) -> Option<Born> {
    scan::read_json(&prefs::home(root).join(BORN))
}

/// The worlds of the new game played since it was made: what goes with it is not in the old game.
pub fn played(root: &Path, b: &Born) -> Vec<mods::World> {
    copies::faces(root).into_iter().filter(|w| w.played > b.at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::{Fix, Job, Shared, run};
    use crate::testkit;
    use crate::launcher::starter::tests::OPEN;
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::{Arc, Mutex};

    thread_local! {
        static OFF: Cell<bool> = const { Cell::new(false) };
    }

    /// The computer goes off here, when a test asks for it: nothing after it is done, nothing is cleaned up.
    pub(super) fn power_off() {
        assert!(!OFF.take(), "off");
    }

    /// Every file under `dir` with its bytes and time.
    fn all(dir: &Path) -> BTreeMap<String, (Vec<u8>, std::time::SystemTime)> {
        let mut files = Files::new();
        walk(dir, String::new(), &mut Vec::new(), &mut files).unwrap();
        files.into_iter().map(|(rel, at, _)| (rel, (fs::read(&at).unwrap(), fs::metadata(&at).unwrap().modified().unwrap()))).collect()
    }

    /// An old game with a world, settings, packs and mods, in a launcher's folder of its own.
    fn old_game(name: &str) -> PathBuf {
        let home = testkit::game_folder(name);
        testkit::world(&home, "Остров", "26.3", 5, 3000);
        for (file, text) in [
            ("options.txt", "lang:ru_ru\nresourcePacks:[\"file/p.zip\"]\n"),
            ("servers.dat", "servers"),
            ("config/iris.properties", "a=1"),
            ("config/deep/er/x.toml", "b = 2"),
            ("resourcepacks/p.zip", "pack"),
            ("resourcepacks/.index/p.pw.toml", "record"),
            ("shaderpacks/.index/s.pw.toml", "a record of no pack"),
            ("XaeroWaypoints_BACKUP/w.txt", "home"),
            ("screenshots/s.png", "png"),
            ("logs/latest.log", "log"),
            ("mods/keep.jar", "keep"),
            ("mods/stay.jar", "stay"),
        ] {
            let at = home.join(file);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        }
        let id = "fabric-loader-0.21.0-26.4";
        fs::create_dir_all(home.join("versions").join(id)).unwrap();
        fs::write(home.join("versions").join(id).join(format!("{id}.json")), "{}").unwrap();
        fs::write(home.join("launcher_profiles.json"), r#"{"profiles":{"old":{"name":"Old","lastVersionId":"fabric-loader-0.20.1-26.3"}},"settings":{"keep":1}}"#).unwrap();
        home
    }

    fn new_game(home: &Path, name: &str) -> (PathBuf, Profile) {
        let p = Profile {
            id: "fabric-loader-0.21.0-26.4".into(), mc: "26.4".into(), loader: "fabric".into(), loader_ver: "0.21.0".into(),
            install: "key".into(), launcher_dir: Some(home.to_path_buf()), ..Default::default()
        };
        (home.join("games").join(name), p)
    }

    fn carry_of(home: &Path) -> Carry {
        let l = look(home);
        assert_eq!(l.takes.iter().map(|t| t.names.join(" ")).collect::<Vec<_>>(), ["options.txt servers.dat", "config", "resourcepacks", "XaeroWaypoints_BACKUP"]);
        assert_eq!(l.takes[2].n, 1);
        assert!(l.worlds.len() == 1 && l.worlds[0].1.as_ref().is_ok_and(|s| *s > 0));
        let parts = l.takes.into_iter().flat_map(|t| t.names).collect();
        Carry { name: "Fabric 26.4".into(), from: home.to_path_buf(), old: testkit::fabric_game(), worlds: vec!["Остров".into()], parts, mods: vec!["keep.jar".into()], gone: Vec::new(), wait: Some(Wait { mc: "26.4".into(), ..Default::default() }) }
    }

    fn go(root: &Path, p: &Profile, stamp: &str, fixes: Vec<Fix>) -> (crate::apply::Ran, Vec<bool>) {
        watched(root, p, stamp, fixes, Shared::default(), &|| {})
    }

    /// `after`: called when a fix is done.
    fn watched(root: &Path, p: &Profile, stamp: &str, fixes: Vec<Fix>, shared: Shared, after: &(dyn Fn() + Sync)) -> (crate::apply::Ran, Vec<bool>) {
        let told = Mutex::new(Vec::new());
        let job = Job { root: root.to_path_buf(), p: p.clone(), stamp: stamp.into(), what: changes::What::Change, fixes };
        let ran = run(&job, &shared, &|_, r| { told.lock().unwrap().push(r.is_ok()); after() });
        (ran, told.into_inner().unwrap())
    }

    /// The player at the launcher: opened once all is copied, and closed when asked to (or not).
    struct Opens {
        closes: bool,
    }

    impl Watch for Opens {
        fn coming(&self, file: &str, _: &str, got: u64, size: u64) {
            if file == REST && got == size {
                OPEN.set(Some(true));
            }
        }
        fn launcher(&self) {
            assert_eq!(OPEN.get(), Some(true));
            OPEN.set(Some(!self.closes));
        }
    }

    /// Stopped from outside: «Остановить», «Пауза», «Закрыть сейчас».
    #[derive(Default)]
    struct Stops(AtomicBool);

    impl Watch for Stops {
        fn stopped(&self) -> bool {
            self.0.load(Relaxed)
        }
    }

    /// The games Modivi finds in the launcher's folder besides the main one.
    fn found(home: &Path) -> Vec<PathBuf> {
        starter::own_folders(home).into_iter().map(|g| g.dir).collect()
    }

    fn get(file: &str) -> Fix {
        Fix::Get { kind: crate::game::model::Kind::Mod, new: crate::game::model::Remote { file: file.into(), project: file.into(), ..Default::default() } }
    }

    /// The new game has all that was ticked, the old one is the same to the byte, and the undo takes the whole new one out.
    #[test]
    fn the_old_game_is_only_read() {
        let home = old_game("beside");
        let (root, p) = new_game(&home, "Fabric 26.4");
        let before = all(&home);
        let list = fs::read(home.join("launcher_profiles.json")).unwrap();
        let (ran, told) = go(&root, &p, "s1", vec![Fix::Carry(Box::new(carry_of(&home)))]);
        assert_eq!((ran.failed, told, found(&home)), (0, vec![true], vec![root.clone()]));

        let there = |home: &Path| all(home).into_iter().filter(|(k, _)| !k.starts_with("/games/") && k != "/launcher_profiles.json").collect::<BTreeMap<_, _>>();
        let mut was = before.clone();
        was.remove("/launcher_profiles.json");
        assert_eq!(there(&home), was, "the old game changed");
        let new = all(&root);
        for (file, had) in &before {
            let taken = ["/saves/", "/config/", "/options.txt", "/servers.dat", "/resourcepacks/", "/XaeroWaypoints_BACKUP/", "/mods/keep.jar"].iter().any(|t| file.starts_with(t)) && !file.ends_with("session.lock");
            assert_eq!(new.get(file), taken.then_some(had), "{file}");
        }
        let j = scan::read_json::<serde_json::Value>(&home.join("launcher_profiles.json")).unwrap();
        assert_eq!((j["profiles"]["key"]["name"].as_str(), j["profiles"]["old"]["name"].as_str(), j["settings"]["keep"].as_i64()), (Some("Fabric 26.4"), Some("Old"), Some(1)));
        assert!(!stage(&root).0.exists() && !stage(&root).1.exists());
        assert_eq!(crate::game::wait::load(&root).unwrap().mc, "26.4");

        // Played there since: told by the time of the world itself.
        let mut b = born(&root).unwrap();
        assert_eq!((b.from.as_str(), b.stamp.as_str(), played(&root, &b).len()), ("26.3", "s1", 0));
        b.at = 1;
        assert_eq!(played(&root, &b)[0].name, "Остров");

        let batch = changes::backup_dir(&root).join("s1");
        assert_eq!(go(&root, &p, "s2", vec![Fix::Restore(batch)]).0.failed, 0);
        assert!(["saves/Остров", "config", "options.txt", "mods/keep.jar"].iter().all(|f| !root.join(f).exists() && changes::backup_dir(&root).join("s2").join(f).exists()));
        let j = scan::read_json::<serde_json::Value>(&home.join("launcher_profiles.json")).unwrap();
        assert_eq!(j["profiles"], serde_json::from_slice::<serde_json::Value>(&list).unwrap()["profiles"]);
        assert_eq!(there(&home), was);
        let _ = fs::remove_dir_all(home);
    }

    /// «Убрать установку»: the whole folder into the launcher's folder's backup, with the worlds played there.
    #[test]
    fn taken_away_whole() {
        let home = old_game("beside-away");
        let (root, p) = new_game(&home, "Новая");
        assert_eq!(go(&root, &p, "s1", vec![Fix::Carry(Box::new(carry_of(&home)))]).0.failed, 0);
        fs::write(root.join("saves/Остров/region.new"), "built").unwrap();
        let old = testkit::fabric_game();
        assert_eq!(go(&home, &old, "s2", vec![Fix::Unmake { key: "key".into(), dir: root.clone() }]).0.failed, 0);
        assert!(!root.exists());
        assert_eq!(fs::read(changes::backup_dir(&home).join("s2/games/Новая/saves/Остров/region.new")).unwrap(), b"built");
        assert_eq!(go(&home, &old, "s3", vec![Fix::Restore(changes::backup_dir(&home).join("s2"))]).0.failed, 0);
        assert!(root.join("saves/Остров/region.new").is_file());
        let _ = fs::remove_dir_all(home);
    }

    /// Something that cannot be copied stops all: no folder, nothing in the launcher, nothing to undo. What a copy cut
    /// short with Modivi left is taken away by the next one, and nobody else's folder is.
    #[test]
    fn a_copy_that_fails_leaves_nothing() {
        let home = old_game("beside-fail");
        let (root, p) = new_game(&home, "Fabric 26.4");
        let bad = Carry { worlds: vec!["Остров".into(), "Нет такого".into()], ..carry_of(&home) };
        let list = fs::read(home.join("launcher_profiles.json")).unwrap();
        let (ran, told) = go(&root, &p, "s1", vec![Fix::Carry(Box::new(bad)), get("a.jar")]);
        assert_eq!((ran.changed, ran.held, told), (false, vec![get("a.jar")], vec![false]));
        assert!(!root.exists() && fs::read(home.join("launcher_profiles.json")).unwrap() == list);

        let left = home.join("games/Брошенная");
        let mine = home.join("games/Чужая");
        for dir in [&left, &mine] {
            fs::create_dir_all(stage(dir).0.join("saves")).unwrap();
            fs::write(stage(dir).1, "").unwrap();
        }
        fs::write(mine.join("options.txt"), "").unwrap();
        fs::create_dir_all(&root).unwrap();
        assert_eq!(go(&root, &p, "s2", vec![Fix::Carry(Box::new(carry_of(&home)))]).0.failed, 0);
        assert!(!left.exists() && stage(&mine).0.is_dir());
        // A folder with a game in it is never written into.
        assert_eq!(go(&root, &p, "s3", vec![Fix::Carry(Box::new(carry_of(&home)))]).0.failed, 1);
        // A loader Modivi cannot get is known before anything is copied.
        let (other, q) = (home.join("games/Другая"), Profile { id: "forge-26.4".into(), loader: "forge".into(), ..p });
        let seen = Shared::default().watched(Arc::new(Opens { closes: true }));
        assert_eq!(watched(&other, &q, "s4", vec![Fix::Carry(Box::new(carry_of(&home)))], seen, &|| {}).0.failed, 1);
        assert!(!other.exists() && OPEN.get() == Some(false), "copied all the same");
        let _ = fs::remove_dir_all(home);
    }

    /// The launcher opened while the copy was made: its list is changed once it closes. When the entry does not go in all
    /// the same, nothing of the new game is left, and it can be made again.
    #[test]
    fn the_launcher_opened_meanwhile() {
        let home = old_game("beside-open");
        let (root, p) = new_game(&home, "Fabric 26.4");
        let list = fs::read(home.join("launcher_profiles.json")).unwrap();
        let fixes = || vec![Fix::Carry(Box::new(carry_of(&home)))];
        let with = |closes| Shared::default().watched(Arc::new(Opens { closes }));
        let (ran, _) = watched(&root, &p, "s1", fixes(), with(false), &|| {});
        OPEN.set(Some(false));
        assert_eq!((ran.failed, ran.changed), (1, false));
        assert!(!root.exists() && fs::read(home.join("launcher_profiles.json")).unwrap() == list && home.join("versions").join(&p.id).is_dir());
        assert_eq!(watched(&root, &p, "s2", fixes(), with(true), &|| {}).0.failed, 0);
        assert_eq!(found(&home), std::slice::from_ref(&root));
        let _ = fs::remove_dir_all(home);
    }

    /// Stopped while the mods come, or Modivi closed then: the game is there with its worlds, it offers the rest, and it
    /// can be taken away whole. Stopped while the copy is made: nothing is left, and nothing is kept for next time.
    #[test]
    fn stopped_after_the_copy() {
        let home = old_game("beside-stop");
        let (root, p) = new_game(&home, "Fabric 26.4");
        let fixes = vec![Fix::Carry(Box::new(carry_of(&home))), get("a.jar"), get("b.jar")];
        let stops = Arc::new(Stops::default());
        let shared = |s: &Arc<Stops>| Shared::default().watched(s.clone());
        let (_, told) = watched(&root, &p, "s1", fixes.clone(), shared(&stops), &|| stops.0.store(true, Relaxed));
        assert_eq!((told, found(&home)), (vec![true], vec![root.clone()]));
        assert!(root.join("saves/Остров/level.dat").is_file());
        let rest = vec![get("a.jar"), get("b.jar")];
        let game = crate::queue::Game { root: root.clone(), p: p.clone(), at: None, name: String::new() };
        crate::queue::keep(&[(game.clone(), "Fabric 26.4".into(), rest.clone())]);
        let shown = starter::own_folders(&home).remove(0).profile;
        let left = crate::queue::left(&root).unwrap();
        assert_eq!(left.of(&shown.id).flat_map(|t| t.fixes.clone()).collect::<Vec<_>>(), rest);
        assert_eq!(go(&home, &testkit::fabric_game(), "s2", vec![Fix::Unmake { key: "key".into(), dir: root.clone() }]).0.failed, 0);
        assert!(!root.exists() && found(&home).is_empty());

        assert!(watched(&root, &p, "s3", fixes.clone(), shared(&stops), &|| {}).1.is_empty());
        crate::queue::keep(&[(game, "Fabric 26.4".into(), fixes)]);
        assert!(!root.exists() && found(&home).is_empty());
        let _ = fs::remove_dir_all(home);
    }

    /// The computer goes off just as the launcher was told, before the worlds are in their place: the game is seen, it
    /// offers to be finished, and is then whole. It can be taken away as it is, too.
    #[test]
    fn the_computer_goes_off() {
        let home = old_game("beside-off");
        let (root, p) = new_game(&home, "Fabric 26.4");
        let fixes = vec![Fix::Carry(Box::new(carry_of(&home))), get("a.jar")];
        let off = |stamp: &str| {
            OFF.set(true);
            assert!(catch_unwind(AssertUnwindSafe(|| go(&root, &p, stamp, fixes.clone()))).is_err());
        };
        off("s1");
        assert_eq!(found(&home), std::slice::from_ref(&root));
        assert!(!root.join("saves").exists());
        assert_eq!(go(&home, &testkit::fabric_game(), "t1", vec![Fix::Unmake { key: "key".into(), dir: root.clone() }]).0.failed, 0);
        assert!(!root.exists() && found(&home).is_empty());

        off("s2");
        // Another game put beside does not take it for litter.
        let (second, q) = (home.join("games/Вторая"), Profile { install: "second".into(), ..p.clone() });
        assert_eq!(go(&second, &q, "s1", vec![Fix::Carry(Box::new(carry_of(&home)))]).0.failed, 0);
        let left = crate::queue::left(&root).unwrap();
        let kept: Vec<Fix> = left.of(&p.id).flat_map(|t| t.fixes.clone()).collect();
        assert_eq!(kept, fixes);
        // Finishing it may be stopped, too, and go on.
        let stopped = Arc::new(Stops(true.into()));
        crate::queue::forget(&left, &p.id);
        watched(&root, &p, "s3", kept[..1].to_vec(), Shared::default().watched(stopped), &|| {});
        fs::create_dir_all(root.join("config")).unwrap(); // the player opened it meanwhile
        assert_eq!(go(&root, &p, "s4", kept[..1].to_vec()).0.failed, 0);
        assert!(root.join("saves/Остров/level.dat").is_file() && root.join("options.txt").is_file() && root.join("mods/keep.jar").is_file());
        assert_eq!((born(&root).unwrap().stamp.as_str(), stage(&root).1.exists(), found(&home).len()), ("s4", false, 2));
        assert_eq!(go(&root, &p, "s5", vec![Fix::Restore(changes::backup_dir(&root).join("s4"))]).0.failed, 0);
        assert_eq!(found(&home), [second]);
        let _ = fs::remove_dir_all(home);
    }

    /// The same in Prism.
    #[test]
    fn the_computer_goes_off_in_prism() {
        let top = testkit::game_folder("beside-prism-off");
        let from = top.join("Old/minecraft");
        testkit::world(&from, "Остров", "26.3", 5, 300);
        let root = top.join("Fabric 26.4/minecraft");
        let p = Profile { id: "Fabric 26.4".into(), mc: "26.4".into(), loader: "fabric".into(), loader_ver: "0.21.0".into(), launcher: others::PRISM.into(), ..Default::default() };
        let fixes = vec![Fix::Carry(Box::new(Carry { name: "Fabric 26.4".into(), from, old: testkit::fabric_game(), worlds: vec!["Остров".into()], ..Default::default() }))];
        OFF.set(true);
        assert!(catch_unwind(AssertUnwindSafe(|| go(&root, &p, "s1", fixes.clone()))).is_err());
        let seen = others::at(&root).expect("an instance").profile;
        let left = crate::queue::left(&root).unwrap();
        assert_eq!(left.of(&seen.id).flat_map(|t| t.fixes.clone()).collect::<Vec<_>>(), fixes);
        assert_eq!(go(&root, &p, "s2", fixes).0.failed, 0);
        assert!(root.join("saves/Остров/level.dat").is_file() && others::at(&root).is_some());
        let _ = fs::remove_dir_all(top);
    }

    /// A Prism instance: its own files are there before the mods come, and a mod copied keeps Prism's record of it.
    #[test]
    fn a_prism_instance() {
        let top = testkit::game_folder("beside-prism");
        let from = top.join("Old/minecraft");
        testkit::world(&from, "Остров", "26.3", 5, 300);
        fs::write(top.join("Old/mmc-pack.json"), "{}").unwrap();
        fs::create_dir_all(from.join("mods/.index")).unwrap();
        fs::write(from.join("mods/keep.jar"), "keep").unwrap();
        fs::write(from.join("mods/.index/keep.pw.toml"), "name = \"Keep\"\nfilename = \"keep.jar\"\n").unwrap();
        let root = top.join("Fabric 26.4/minecraft");
        let p = Profile { id: "Fabric 26.4".into(), mc: "26.4".into(), loader: "fabric".into(), loader_ver: "0.21.0".into(), launcher: others::PRISM.into(), ..Default::default() };
        let c = Carry { name: "Fabric 26.4".into(), from: from.clone(), old: testkit::fabric_game(), worlds: vec!["Остров".into()], mods: vec!["keep.jar".into()], ..Default::default() };
        let before = all(&top.join("Old"));
        assert_eq!(go(&root, &p, "s1", vec![Fix::Carry(Box::new(c))]).0.failed, 0);
        let inst = others::at(&root).expect("an instance");
        assert_eq!((inst.name.as_str(), inst.profile.mc.as_str(), inst.profile.loader_ver.as_str()), ("Fabric 26.4", "26.4", "0.21.0"));
        assert!(root.join("mods/.index/keep.pw.toml").is_file() && root.join("saves/Остров/level.dat").is_file());
        fs::remove_dir_all(root.join("saves/Остров")).unwrap(); // a world gone by then does not stand in the undo's way
        assert_eq!(go(&root, &p, "s2", vec![Fix::Restore(changes::backup_dir(&root).join("s1"))]).0.failed, 0);
        assert!(others::at(&root).is_none() && !root.join("mods/keep.jar").exists() && !root.join("mods/.index/keep.pw.toml").exists());
        assert_eq!(all(&top.join("Old")), before);
        let _ = fs::remove_dir_all(top);
    }
}
