//! A new game in a folder of its own: a pack's «Отдельной установкой» (`Fix::NewInstall`), or a newer version put beside
//! the old one (`Fix::Carry`). Whatever breaks it off, either the player sees the game and Modivi offers to finish it, or
//! nothing of it is there.
//!
//! What goes in at first waits in Modivi's folder of the new game (`stage`). Once it is all there and what is left to do
//! is in the journal, the launcher is told (`official::enter`), and only then are the files moved into their place.

use crate::apply::{Done, Fix, Watch};
use crate::game::changes::{self, Undo};
use crate::game::model::Profile;
use crate::game::prefs;
use crate::launcher::{beside, official, others, starter};
use crate::share::pack::err;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

/// Prism's name for the game's folder inside its instance's.
pub(crate) const PRISM_GAME: &str = "minecraft";

/// The game to be made.
pub(crate) struct New<'a> {
    pub root: &'a Path,
    pub p: &'a Profile,
    pub key: &'a str, // in its launcher's list
    pub name: &'a str,
    pub left: &'a [Fix], // this and what comes after it, for the journal
    pub stamp: &'a str,
}

/// What goes into its place in one move: its folder in the game and its name.
pub(crate) type Top = (String, String);

/// Does fix `f` (`Fix::makes_game`) of a batch with `left` to do, itself first.
pub fn put(root: &Path, p: &Profile, f: &Fix, left: &[Fix], stamp: &str, watch: &dyn Watch) -> Result<Done, String> {
    match f {
        Fix::Carry(c) => beside::carry(&New { root, p, key: &p.install, name: &c.name, left, stamp }, c, watch),
        Fix::NewInstall { key, name, from, .. } => {
            let steps = make(&New { root, p, key, name, left, stamp }, watch, |new| mine(new, from.as_deref()))?;
            let log = if p.official() { t!("fresh-made", name = name) } else { t!("fresh-made-in", name = name, launcher = others::title(&p.launcher)) };
            Ok(Done { log, steps, freed: 0 })
        }
        _ => Err(String::new()),
    }
}

/// The options and the servers' list of game folder `from` (a pack's own come over them later, these kept in the backup).
fn mine(new: &Path, from: Option<&Path>) -> Result<Vec<Top>, String> {
    let mut tops = Vec::new();
    for file in ["options.txt", "servers.dat"] {
        if let Some(src) = from.map(|f| f.join(file)).filter(|s| s.is_file()) {
            fs::copy(&src, new.join(file)).map_err(|e| changes::busy(file, &e))?;
            tops.push((String::new(), file.into()));
        }
    }
    Ok(tops)
}

/// Makes game `g`: `fill` puts what goes in at first into the folder it is given, and says what is there. When it does not
/// go, nothing is left. One broken off once its launcher knew it (`begun`) is finished here; when that does not go, it
/// stays as it was, with what is left in its journal.
pub(crate) fn make(g: &New, watch: &dyn Watch, fill: impl FnOnce(&Path) -> Result<Vec<Top>, String>) -> Result<Vec<Undo>, String> {
    let (root, p) = (g.root, g.p);
    let (new, lock) = stage(root);
    let again = begun(root) && listed(root, p)?;
    if !again && !free(root, p) {
        return Err(t!("fresh-folder", path = outer(root, p).display().to_string()));
    }
    let journal = || changes::start_journal(root, g.stamp, Some(serde_json::json!({ "profile": &p.id, "fixes": g.left })));
    if again {
        journal()?;
    }
    // What would stop it at the end: better known before anything is copied.
    let mut loader = None;
    if p.official() {
        starter::closed()?;
        loader = official::loader_file(&p.launcher_home(root), p)?;
    }
    if let Some(games) = outer(root, p).parent() {
        sweep(games, p, root);
    }
    fs::create_dir_all(prefs::home(root)).map_err(err)?;
    let held = File::create(&lock).map_err(err)?;
    held.try_lock().map_err(|_| t!("fresh-folder", path = root.display().to_string()))?;
    let held = crate::os::Held(held);
    let _ = fs::remove_dir_all(&new);
    let made = fs::create_dir_all(&new).map_err(err).and_then(|()| fill(&new)).and_then(|tops| {
        if p.official() {
            watch.launcher(); // opened meanwhile, it would write its own list over the new entry
        }
        if watch.stopped() {
            return Err(String::new());
        }
        if !again {
            journal()?;
        }
        #[cfg(test)]
        tests::power_off(tests::Off::Journal);
        let entry = official::enter(g, loader.as_ref(), again)?;
        #[cfg(test)]
        tests::power_off(tests::Off::Entry);
        let mut steps = place(&new, root, tops, again).inspect_err(|_| if !again { official::leave(&entry) })?;
        steps.extend(entry);
        Ok(steps)
    });
    let _ = fs::remove_dir_all(&new);
    drop(held);
    #[cfg(test)]
    if made.is_ok() {
        tests::power_off(tests::Off::Place);
    }
    made.inspect_err(|_| {
        if !again {
            let _ = fs::remove_file(&lock);
            changes::finish_empty(root, g.stamp);
            tidy(root, p);
        }
    })
}

/// The game in `root` is made, and its journal says so: until then it is taken for one half made.
pub fn settled(root: &Path) {
    let _ = fs::remove_file(stage(root).1);
}

/// A game half made in folder `root`: broken off with Modivi itself, or finished without luck since.
pub fn begun(root: &Path) -> bool {
    stage(root).1.exists()
}

/// Whether Modivi made the installation `key` of the official launcher that plays in `root`, as its journals there tell.
pub(crate) fn ours(root: &Path, key: &str) -> bool {
    begun(root) || changes::batches(root).iter().any(|b| b.steps.iter().any(|s| s.dir == changes::INSTALL_STEP && s.new.as_deref() == Some(key)))
}

/// Whether a change with these steps made the game in `root`: undone, it takes the game out of its launcher.
pub fn made_by(root: &Path, steps: &[Undo]) -> bool {
    steps.iter().any(|s| match s.dir.as_str() {
        changes::INSTALL_STEP | others::MODRINTH_STEP => s.new.is_some(),
        "" => s.old.is_none() && s.new.as_deref() == Some("instance.cfg") && s.base.as_deref() == root.parent(),
        _ => false,
    })
}

/// The folder a new game's own folder is made in: Prism plays in "minecraft" inside its instance's.
fn outer<'a>(root: &'a Path, p: &Profile) -> &'a Path {
    if p.launcher == others::PRISM { root.parent().unwrap_or(root) } else { root }
}

fn only(dir: &Path, names: &[&str]) -> bool {
    fs::read_dir(dir).map_or(true, |d| d.flatten().all(|e| names.iter().any(|n| e.file_name() == *n)))
}

/// Nothing but Modivi's own folder is in the new game's folder, or there is none yet.
fn free(root: &Path, p: &Profile) -> bool {
    only(root, &["modivi"]) && (outer(root, p) == root || only(outer(root, p), &[&changes::name(root)]))
}

/// Where the files of a new game wait, and the file that says one is being made here.
pub(crate) fn stage(root: &Path) -> (PathBuf, PathBuf) {
    let home = prefs::home(root);
    (home.join("new"), home.join("new.lock"))
}

/// Whether the launcher has a game in folder `root`. An error: its list cannot be read now, so nobody knows.
fn listed(root: &Path, p: &Profile) -> Result<bool, String> {
    if p.launcher == others::PRISM {
        return root.with_file_name("instance.cfg").try_exists().map_err(err);
    }
    if p.launcher == others::MODRINTH {
        return others::modrinth_has_folder(root).ok_or_else(|| t!("others-install-busy", launcher = others::title(&p.launcher)));
    }
    let home = p.launcher_home(root);
    official::launcher_read(&home).map(|j| starter::own_dirs(&j, &home).iter().any(|(_, dir)| dir == root))
}

/// Takes the empty folders of a new game away, when nothing came of it.
fn tidy(root: &Path, p: &Profile) {
    let home = prefs::home(root);
    for dir in [&home.join("backup"), &home, root, outer(root, p)] {
        let _ = fs::remove_dir(dir); // only an empty one goes
    }
}

/// What games broken off with Modivi itself (switched off, killed) before their launcher knew them left in a launcher's
/// folder of games: only Modivi's own unfinished folder in a folder with nothing else. One being filled is locked.
/// `but`: the one to be made now.
fn sweep(games: &Path, p: &Profile, but: &Path) {
    for e in fs::read_dir(games).into_iter().flatten().flatten() {
        let there = if p.launcher == others::PRISM { e.path().join(PRISM_GAME) } else { e.path() };
        let (new, lock) = stage(&there);
        if there == but || !prefs::home(&there).is_dir() || listed(&there, p) != Ok(false) {
            continue;
        }
        let half = File::options().write(true).open(&lock).is_ok_and(|f| f.try_lock().is_ok());
        // Of Prism's two files only the first one was written (`others::prism_entry`).
        if half && p.launcher == others::PRISM && only(&e.path(), &[PRISM_GAME, "mmc-pack.json"]) && only(&there, &["modivi"]) {
            let _ = fs::remove_file(e.path().join("mmc-pack.json"));
        }
        if !free(&there, p) {
            continue;
        }
        if half {
            let _ = fs::remove_dir_all(new);
            // Its journal has only what was to be done; no change was made here.
            changes::batch_dirs(&there).iter().for_each(|b| changes::finish_empty(&there, &changes::name(b)));
            let _ = fs::remove_file(lock);
        }
        tidy(&there, p); // one that failed left empty folders up to 0.1.1
    }
}

/// `sweep` as Modivi starts, wherever it makes games: in the official launcher's folder `home` and in the other launchers'.
pub fn sweep_all(home: &Path) {
    sweep(&home.join("games"), &Profile { launcher_dir: Some(home.to_path_buf()), ..Default::default() }, Path::new(""));
    for (launcher, games) in others::new_places() {
        sweep(&games, &Profile { launcher: launcher.into(), ..Default::default() }, Path::new(""));
    }
}

/// Moves what waits into the game's folder: renames on one disk. When one does not go, those before it go back.
/// `again`: what is there by now (moved before it was broken off, or the player's own since) stays, and goes with the undo.
fn place(new: &Path, root: &Path, tops: Vec<Top>, again: bool) -> Result<Vec<Undo>, String> {
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut go = |rel: String| -> std::io::Result<()> {
        let (from, to) = (new.join(&rel), root.join(&rel));
        fs::create_dir_all(to.parent().unwrap_or(root))?;
        changes::rename(&from, &to)?;
        moved.push((from, to));
        Ok(())
    };
    let mut steps = Vec::new();
    for (dir, name) in tops {
        if !(again && root.join(&dir).join(&name).exists())
            && let Err(e) = go(if dir.is_empty() { name.clone() } else { format!("{dir}/{name}") })
        {
            moved.iter().rev().for_each(|(from, to)| { let _ = fs::rename(to, from); });
            for dir in [beside::RECORDS, "mods", "saves"] {
                let _ = fs::remove_dir(root.join(dir)); // only an empty one goes
            }
            return Err(changes::busy(&name, &e));
        }
        steps.push(Undo { dir, new: Some(name), ..Default::default() });
    }
    Ok(steps)
}

/// An installation asked for in Modivi up to 0.1.1 and never made: it was closed before that, and the list of what to do
/// waits in a folder no launcher knows.
#[derive(Clone, Debug, PartialEq)]
pub struct Unmade {
    pub name: String,
    pub root: PathBuf,
    pub p: Profile,
    pub fixes: Vec<Fix>,
}

/// The first of them in the launcher's folder `home`. Only the official launcher's: of the others' the list does not say
/// what game it was for.
pub fn unmade(home: &Path) -> Option<Unmade> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(home.join("games")).ok()?.flatten().map(|e| e.path()).collect();
    dirs.sort();
    dirs.into_iter().find_map(|root| {
        let left = crate::queue::left(&root)?;
        let task = left.tasks.into_iter().find(|t| matches!(t.fixes.first(), Some(Fix::NewInstall { .. })))?;
        let Some(Fix::NewInstall { key, name, version, .. }) = task.fixes.first().cloned() else { return None };
        let mut p = crate::game::version_file::version_profile(home, &version);
        (p.install, p.launcher_dir, p.jar) = (key, Some(home.to_path_buf()), Some(p.game_jar(home)));
        if !free(&root, &p) || listed(&root, &p) != Ok(false) || p.mc.is_empty() {
            return None;
        }
        // The loader comes with the installation now (`make`).
        let fixes = task.fixes.into_iter().filter(|f| !matches!(f, Fix::Loader { .. })).collect();
        Some(Unmade { name, root, p, fixes })
    })
}

impl Unmade {
    /// Put in the queue again, or not wanted: Modivi's own list goes, and with it the folder, which has nothing else.
    pub fn forget(&self) {
        if let Some(l) = crate::queue::left(&self.root) {
            l.tasks.iter().for_each(|t| crate::queue::forget(&l, &t.profile));
        }
        for b in changes::batch_dirs(&self.root) {
            changes::finish_empty(&self.root, &changes::name(&b));
        }
        tidy(&self.root, &self.p);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::apply::{Job, Ran, Shared, run};
    use crate::game::model::Kind;
    use crate::launcher::starter::tests::OPEN;
    use crate::testkit;
    use std::cell::Cell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    /// Where the computer goes off in a test, in the order things are done.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub(crate) enum Off {
        Journal, // what is left to do is written down, nobody else knows
        List,    // the official launcher has the entry, but not the version
        Entry,   // the launcher has all of it
        Place,   // the files are in their place, and the journal does not say so yet
    }

    thread_local! {
        pub(crate) static OFF: Cell<Option<Off>> = const { Cell::new(None) };
    }

    /// The computer goes off here, when a test asks for it: nothing after it is done, nothing is cleaned up.
    pub(crate) fn power_off(at: Off) {
        if OFF.get() == Some(at) {
            OFF.set(None);
            panic!("off");
        }
    }

    /// A pack going in as an installation of its own in one of the launchers: two mods and the player's settings.
    struct Pack {
        top: PathBuf,
        launcher: &'static str,
        root: PathBuf,
        p: Profile,
        key: String,
        fixes: Vec<Fix>,
    }

    const OFFICIAL: &str = "";

    impl Pack {
        fn new(name: &str, launcher: &'static str) -> Pack {
            let top = testkit::temp(&format!("fresh-{name}-{launcher}"));
            others::APPS.set(Some(top.clone()));
            let mine = top.join("mine");
            fs::create_dir_all(&mine).unwrap();
            fs::write(mine.join("options.txt"), "lang:ru_ru\n").unwrap();
            let mut p = Profile { mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), launcher: launcher.into(), ..Default::default() };
            let mut key = "key".to_string();
            let root = match launcher {
                others::PRISM => {
                    fs::create_dir_all(top.join("PrismLauncher")).unwrap();
                    fs::write(top.join("PrismLauncher/prismlauncher.cfg"), "").unwrap();
                    (p.id, key) = ("Пак".into(), "Пак".into());
                    top.join("PrismLauncher/instances/Пак/minecraft")
                }
                others::MODRINTH => {
                    #[cfg(windows)]
                    others::made::modrinth_app(&top, &p);
                    (p.id, key) = ("local:1".into(), "local:1".into());
                    top.join("ModrinthApp/profiles/Пак")
                }
                _ => {
                    let home = top.join("mc");
                    p.id = "fabric-loader-0.20.1-26.3".into();
                    testkit::version(&home, &p.id, r#"{"inheritsFrom":"26.3"}"#);
                    fs::write(home.join("launcher_profiles.json"), r#"{"profiles":{"old":{"name":"Old"}}}"#).unwrap();
                    (p.install, p.launcher_dir) = (key.clone(), Some(home.clone()));
                    home.join("games/Пак")
                }
            };
            let pack = top.join("pack.mrpack");
            let jar = |id: &str| testkit::jar(&[("fabric.mod.json", format!(r#"{{"schemaVersion":1,"id":"{id}","version":"1"}}"#).as_bytes())]);
            fs::write(&pack, testkit::jar(&[("overrides/mods/a.jar", &jar("a")), ("overrides/mods/b.jar", &jar("b"))])).unwrap();
            let get = |entry: &str| Fix::Extract { pack: pack.clone(), entry: entry.into(), kind: Kind::Mod, old: None };
            let make = Fix::NewInstall { key: key.clone(), name: "Пак".into(), version: p.id.clone(), from: Some(mine) };
            let fixes = vec![make, get("overrides/mods/a.jar"), get("overrides/mods/b.jar")];
            Pack { top, launcher, root, p, key, fixes }
        }

        fn run(&self, stamp: &str, fixes: &[Fix], watch: Option<Arc<Stops>>, after: &(dyn Fn(&Fix) + Sync)) -> Ran {
            let job = Job { root: self.root.clone(), p: self.p.clone(), stamp: stamp.into(), what: changes::What::Change, fixes: fixes.to_vec() };
            let shared = watch.map_or_else(Shared::default, |w| Shared::default().watched(w));
            run(&job, &shared, &|f, r| { if r.is_ok() { after(f) } })
        }

        /// The game as Modivi finds it in its launcher.
        fn seen(&self) -> Option<Profile> {
            match self.launcher {
                OFFICIAL => starter::own_folders(&self.home()).into_iter().find(|g| g.dir == self.root).map(|g| g.profile),
                others::PRISM => others::at(&self.root).map(|g| g.profile),
                _ => others::all().into_iter().find(|g| g.dir == self.root).map(|g| g.profile),
            }
        }

        fn home(&self) -> PathBuf {
            self.top.join("mc")
        }

        fn sweep(&self) {
            sweep_all(&self.home());
        }

        /// The folder in the launcher's list of folders.
        fn folder(&self) -> &Path {
            outer(&self.root, &self.p)
        }

        fn whole(&self) -> bool {
            ["options.txt", "mods/a.jar", "mods/b.jar"].iter().all(|f| self.root.join(f).is_file())
        }

        /// Its rest is offered, taken up, and done; then all is undone, as «Вернуть» of each of its changes does it.
        fn finish(&self, what: &str) {
            let seen = self.seen().unwrap_or_else(|| panic!("{what}: nobody sees it"));
            assert_eq!((&seen.mc, &seen.loader, &seen.loader_ver), (&self.p.mc, &self.p.loader, &self.p.loader_ver), "{what}");
            let left = crate::queue::left(&self.root).unwrap_or_else(|| panic!("{what}: nothing to finish"));
            let rest: Vec<Fix> = left.of(&seen.id).flat_map(|t| t.fixes.clone()).collect();
            crate::queue::forget(&left, &seen.id);
            let ran = self.run("z1", &rest, None, &|_| {});
            assert!(ran.failed == 0 && self.whole() && !begun(&self.root) && self.seen().is_some(), "{what}: {rest:?}");
            assert!(crate::queue::left(&self.root).is_none(), "{what}: offered again");
            self.undo(what);
        }

        fn undo(&self, what: &str) {
            for (n, b) in changes::batches(&self.root).into_iter().enumerate() {
                assert_eq!(self.run(&format!("zz{n}"), &[Fix::Restore(b.path)], None, &|_| {}).failed, 0, "{what}");
            }
            assert!(self.seen().is_none() && only(&self.root, &["modivi", "mods"]) && only(&self.root.join("mods"), &[]), "{what}: not undone");
            fs::remove_dir_all(self.folder()).unwrap();
        }

        fn nothing(&self, what: &str) {
            assert!(self.seen().is_none() && listed(&self.root, &self.p) == Ok(false) && !self.folder().exists(), "{what}: something is left");
        }
    }

    impl Drop for Pack {
        fn drop(&mut self) {
            others::APPS.set(None);
            let _ = fs::remove_dir_all(&self.top);
        }
    }

    #[derive(Default)]
    struct Stops(AtomicBool);

    impl Watch for Stops {
        fn stopped(&self) -> bool {
            self.0.load(Relaxed)
        }
    }

    fn each(name: &str, test: impl Fn(Pack)) {
        let all = if cfg!(windows) { &[OFFICIAL, others::PRISM, others::MODRINTH][..] } else { &[OFFICIAL, others::PRISM] };
        all.iter().for_each(|l| test(Pack::new(name, l)));
    }

    /// The computer goes off at each step: before the launcher knows the game nothing of it is left, after that it is
    /// seen, offers its rest, and is whole.
    #[test]
    fn the_computer_goes_off_at_any_step() {
        each("off", |t| {
            for off in [Off::Journal, Off::List, Off::Entry, Off::Place] {
                if off == Off::List && t.launcher != OFFICIAL {
                    continue;
                }
                OFF.set(Some(off));
                assert!(catch_unwind(AssertUnwindSafe(|| t.run("s1", &t.fixes, None, &|_| {}))).is_err(), "{off:?}");
                t.sweep();
                let what = format!("{} {off:?}", t.launcher);
                if off == Off::Journal { t.nothing(&what) } else { t.finish(&what) }
            }
            // And after each of its changes.
            for f in &t.fixes {
                let off = |done: &Fix| assert!(done != f, "off");
                assert!(catch_unwind(AssertUnwindSafe(|| t.run("s1", &t.fixes, None, &off))).is_err());
                // A download broke off with it: its part is there for the next try to go on from.
                let part = crate::apply::downloads(&t.root).join("0a.part");
                fs::create_dir_all(part.parent().unwrap()).unwrap();
                fs::write(&part, "half").unwrap();
                t.sweep();
                assert!(part.is_file());
                let what = format!("{} {f:?}", t.launcher);
                if f == t.fixes.last().unwrap() {
                    assert!(t.whole() && crate::queue::left(&t.root).is_none(), "{what}");
                    t.undo(&what);
                } else {
                    t.finish(&what);
                }
            }
        });
    }

    /// A pack without a loader, for a game the official launcher has not got: the launcher fetches it at the first start,
    /// so there is nothing to ask for. It goes in, is finished after a break, and is known when left by an earlier Modivi.
    #[test]
    fn no_loader_and_no_game_yet() {
        let mut t = Pack::new("plain", OFFICIAL);
        fs::remove_dir_all(t.home().join("versions")).unwrap();
        let game = crate::share::pack::pack_game(&serde_json::json!({ "minecraft": "26.3" }));
        assert!(crate::share::pack::official_can(&t.home(), &game));
        t.p = Profile { install: t.p.install.clone(), launcher_dir: t.p.launcher_dir.clone(), ..game };
        let Fix::NewInstall { version, .. } = &mut t.fixes[0] else { panic!() };
        version.clone_from(&t.p.id);

        let ran = t.run("s1", &t.fixes, None, &|_| {});
        assert!(ran.failed == 0 && t.whole() && t.seen().is_some_and(|p| (p.mc.as_str(), p.loader.as_str()) == ("26.3", "")));
        assert!(!t.home().join("versions").exists(), "the launcher's own work");
        t.undo("whole");
        for off in [Off::Journal, Off::List, Off::Entry, Off::Place] {
            OFF.set(Some(off));
            assert!(catch_unwind(AssertUnwindSafe(|| t.run("s1", &t.fixes, None, &|_| {}))).is_err(), "{off:?}");
            t.sweep();
            if off == Off::Journal { t.nothing("plain") } else { t.finish(&format!("plain {off:?}")) }
        }

        fs::create_dir_all(t.root.join("modivi")).unwrap();
        fs::write(t.root.join("modivi/queue.json"), serde_json::json!([{ "title": "Пак", "profile": "26.3", "fixes": &t.fixes }]).to_string()).unwrap();
        let u = unmade(&t.home()).unwrap();
        assert_eq!((u.p.id.as_str(), u.p.mc.as_str(), u.p.loader.as_str(), &u.fixes), ("26.3", "26.3", "", &t.fixes));
        u.forget();
        assert_eq!(run(&Job { root: u.root, p: u.p, stamp: "s1".into(), what: changes::What::Change, fixes: u.fixes }, &Shared::default(), &|_, _| {}).failed, 0);
        t.undo("left by an earlier Modivi");
    }

    /// Modivi closed (or «Остановить»): before its turn, while it is made, and between the mods. The queue keeps what a
    /// game that is there lacks, and nothing for one that is not.
    #[test]
    fn closed_at_any_step() {
        each("closed", |t| {
            let game = crate::queue::Game { root: t.root.clone(), p: t.p.clone(), at: None, name: String::new() };
            let keep = |fixes: &[Fix]| crate::queue::keep(&[(game.clone(), "Пак".into(), fixes.to_vec())]);
            keep(&t.fixes); // it waited behind another task
            t.nothing(t.launcher);
            assert!(crate::queue::lost(&game, &t.fixes), "closing asks");
            t.run("s1", &t.fixes, Some(Arc::new(Stops(true.into()))), &|_| {});
            keep(&t.fixes);
            t.nothing(t.launcher);
            for n in 1..t.fixes.len() {
                let stops = Arc::new(Stops::default());
                t.run("s1", &t.fixes, Some(stops.clone()), &|f| if *f == t.fixes[n - 1] { stops.0.store(true, Relaxed) });
                assert!(!crate::queue::lost(&game, &t.fixes[n..]));
                keep(&t.fixes[n..]);
                t.finish(&format!("{} {n}", t.launcher));
            }
        });
    }

    /// No space left, its launcher is open, no loader: nothing of it stays, and it goes in when
    /// tried again. The same for one that is finished: it stays as it was, and is offered again.
    #[test]
    fn what_does_not_go_leaves_nothing() {
        each("fails", |t| {
            let lock = |on: bool| match t.launcher {
                OFFICIAL => OPEN.set(Some(on)),
                #[cfg(windows)]
                others::MODRINTH => others::made::MODRINTH_OPEN.set(on),
                _ => (),
            };
            // No space left halfway through the player's files.
            let g = New { root: &t.root, p: &t.p, key: &t.key, name: "Пак", left: &t.fixes, stamp: "s0" };
            let full = |new: &Path| fs::write(new.join("options.txt"), "la").map_err(err).and(Err("full".to_string()));
            assert_eq!(make(&g, &(), full).unwrap_err(), "full");
            t.nothing(t.launcher);
            if t.launcher != others::PRISM { // Prism may be open
                lock(true);
                let ran = t.run("s1", &t.fixes, None, &|_| {});
                assert_eq!((ran.changed, ran.failed), (false, 3));
                t.nothing(t.launcher);
                lock(false);
            }
            if t.launcher == OFFICIAL {
                let (mut q, was) = (t.p.clone(), t.p.clone());
                (q.id, q.loader) = ("forge-1".into(), "forge".into()); // one Modivi does not get
                let job = Job { root: t.root.clone(), p: q, stamp: "s1".into(), what: changes::What::Change, fixes: t.fixes.clone() };
                assert_eq!(run(&job, &Shared::default(), &|_, _| {}).failed, 3);
                assert!(!t.root.exists() && was == t.p);
            }
            OFF.set(Some(Off::Entry));
            assert!(catch_unwind(AssertUnwindSafe(|| t.run("s1", &t.fixes, None, &|_| {}))).is_err());
            if t.launcher == OFFICIAL {
                lock(true);
                let left = crate::queue::left(&t.root).unwrap();
                crate::queue::forget(&left, &t.p.id);
                assert_eq!(t.run("s2", &t.fixes, None, &|_| {}).failed, 3);
                lock(false);
                assert!(begun(&t.root), "still half made");
            }
            t.finish(t.launcher);
        });
    }

    /// The launcher's list cannot be read as Modivi starts (held, or half written): a game half made there is not taken
    /// for nobody's, and is finished once the list is read again.
    #[test]
    fn a_list_that_cannot_be_read() {
        each("unread", |t| {
            let list = match t.launcher {
                OFFICIAL => t.home().join("launcher_profiles.json"),
                others::MODRINTH => t.top.join("ModrinthApp/app.db"),
                _ => return, // Prism's is the instance's own file
            };
            OFF.set(Some(Off::Entry));
            assert!(catch_unwind(AssertUnwindSafe(|| t.run("s1", &t.fixes, None, &|_| {}))).is_err());
            let good = fs::read(&list).unwrap();
            fs::write(&list, "{ half").unwrap();
            t.sweep();
            assert_eq!(t.run("s2", &t.fixes, None, &|_| {}).failed, 3);
            fs::write(&list, good).unwrap();
            assert!(begun(&t.root));
            t.finish(t.launcher);
        });
    }

    /// Another's folder is never written into, nor swept.
    #[test]
    fn a_folder_with_something_in_it() {
        each("taken", |t| {
            fs::create_dir_all(t.folder()).unwrap();
            fs::write(t.folder().join("notes.txt"), "mine").unwrap();
            fs::create_dir_all(stage(&t.root).0).unwrap();
            fs::write(stage(&t.root).1, "").unwrap();
            t.sweep();
            assert_eq!(t.run("s1", &t.fixes, None, &|_| {}).failed, 3);
            assert!(stage(&t.root).0.is_dir() && t.folder().join("notes.txt").is_file() && listed(&t.root, &t.p) == Ok(false), "{}", t.key);
        });
    }

    /// What Modivi 0.1.0 and 0.1.1 left: a list of what to do in a folder no launcher knows (closed before its turn), empty
    /// folders (it failed), and an installation whose loader never came.
    #[test]
    fn left_by_an_earlier_modivi() {
        let t = Pack::new("old", OFFICIAL);
        let mut old = t.fixes.clone();
        old.insert(1, Fix::Loader { version: "0.20.1".into(), mc: "26.3".into() });
        let saved = serde_json::json!([{ "title": "Пак", "profile": &t.p.id, "fixes": &old }]);
        let wait = || {
            fs::create_dir_all(t.root.join("modivi/backup")).unwrap();
            fs::write(t.root.join("modivi/queue.json"), saved.to_string()).unwrap();
        };
        wait();
        let empty = t.home().join("games/Пустая");
        fs::create_dir_all(empty.join("modivi/backup")).unwrap();
        let theirs = t.home().join("games/Чужая");
        fs::create_dir_all(&theirs).unwrap();
        t.sweep();
        assert!(!empty.exists() && theirs.is_dir(), "an empty folder of someone else's is not ours to take");
        let u = unmade(&t.home()).unwrap();
        assert_eq!((u.name.as_str(), &u.root, &u.fixes), ("Пак", &t.root, &t.fixes));
        assert_eq!((&u.p.id, &u.p.mc, &u.p.loader, &u.p.loader_ver, &u.p.install), (&t.p.id, &t.p.mc, &t.p.loader, &t.p.loader_ver, &t.p.install));
        u.forget();
        t.nothing("not wanted");
        assert!(unmade(&t.home()).is_none());
        wait();
        let u = unmade(&t.home()).unwrap();
        u.forget();
        assert_eq!(t.run("s1", &u.fixes, None, &|_| {}).failed, 0);
        assert!(t.whole() && t.seen().is_some());
        t.undo("made after all");

        // In the launcher's list, without the version it starts: seen once Modivi's journal says it is its own.
        fs::remove_dir_all(t.home().join("versions").join(&t.p.id)).unwrap();
        let mut j = official::launcher_read(&t.home()).unwrap();
        starter::add_own(&mut j, "key", "Пак", &t.p.id, &t.root);
        fs::write(t.home().join("launcher_profiles.json"), j.to_string()).unwrap();
        fs::create_dir_all(&t.root).unwrap();
        assert!(t.seen().is_none(), "the player's own");
        changes::write_journal(&t.root, "s1", &[Undo { dir: changes::INSTALL_STEP.into(), new: Some("key".into()), base: Some(t.home()), ..Default::default() }]);
        assert_eq!(t.seen().map(|p| (p.mc, p.loader)), Some(("26.3".into(), "fabric".into())));
        let away = Job { root: t.home(), p: testkit::fabric_game(), stamp: "s2".into(), what: changes::What::Change, fixes: vec![Fix::Unmake { key: "key".into(), dir: t.root.clone() }] };
        assert_eq!(run(&away, &Shared::default(), &|_, _| {}).failed, 0);
        t.nothing("taken away");
    }
}
