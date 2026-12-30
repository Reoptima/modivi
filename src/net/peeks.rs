//! What the new versions' own files say (`modrinth::peek`), kept between looks: a file on Modrinth does not change, so it
//! is read once, by its SHA-1. Only that is kept. Which versions are out, whether a lacking mod is there and whether an
//! update goes in is asked and worked out each time.
//!
//! One store for a game, shared by all who read at the moment (the count made ahead, the questions): none of them reads a
//! file another is reading. It lies in `versions-v14.json` in Modivi's folder in the game's.

use super::modrinth::{self, Peeked};
use crate::game::model::{Local, Remote, Report};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};

/// How many bytes may still be read (once they are out, or it is told to stop, no more is), and whether what was asked for
/// came.
#[derive(Default)]
pub(crate) struct Purse {
    left: AtomicU64,
    out: AtomicBool,
    missed: AtomicBool,
}

impl Purse {
    pub fn new(bytes: u64) -> Arc<Purse> {
        Arc::new(Purse { left: bytes.into(), ..Default::default() })
    }

    /// Takes `n` bytes before they are asked of the network; false: there is not that much. What is left is still there for
    /// a smaller file.
    pub fn take(&self, n: u64) -> bool {
        let ok = self.left.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(n)).is_ok();
        if !ok {
            self.out.store(true, Ordering::Relaxed);
        }
        ok
    }

    #[cfg(test)]
    pub fn left(&self) -> u64 {
        self.left.load(Ordering::Relaxed)
    }

    pub fn stop(&self) {
        self.left.store(0, Ordering::Relaxed);
        self.out.store(true, Ordering::Relaxed);
    }

    /// A request got no answer: what was read, or is known by it, is not all there is.
    pub fn miss(&self) {
        self.missed.store(true, Ordering::Relaxed);
    }

    pub fn missed(&self) -> bool {
        self.missed.load(Ordering::Relaxed)
    }

    /// Something was left unread because of it.
    pub fn out(&self) -> bool {
        self.out.load(Ordering::Relaxed)
    }
}

/// What a file says, and the day it was last wanted.
type Kept = BTreeMap<String, (u64, Local)>;

pub(crate) struct Peeks {
    path: PathBuf,
    now: Mutex<Now>,
    read: Condvar, // a file another was reading is read
}

#[derive(Default)]
struct Now {
    kept: Kept,
    busy: HashSet<String>,
    changed: usize, // since it was written
}

/// How long what nobody wants stays: the updates of another version of the game in the same folder are not read anew each
/// time the player goes from one to the other.
const DAYS: u64 = 7;
/// Written after so many new files: Modivi may be closed while it reads.
const SOME: usize = 16;

static OPEN: Mutex<Vec<(PathBuf, Weak<Peeks>)>> = Mutex::new(Vec::new());
/// One at a time reads or writes the file.
static FILE: Mutex<()> = Mutex::new(());

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn today() -> u64 {
    crate::time::now() / 86_400
}

/// The store of the game in `root`; let go (and written, if there is anything new) once nobody holds it.
pub(crate) fn open(root: &Path) -> Arc<Peeks> {
    let home = crate::game::prefs::home(root);
    let path = home.join(format!("versions-{}.json", crate::game::scan::READ));
    let mut open = locked(&OPEN);
    open.retain(|(_, p)| p.strong_count() > 0);
    if let Some(p) = open.iter().filter(|(at, _)| *at == path).find_map(|(_, p)| p.upgrade()) {
        return p;
    }
    if crate::game::prefs::looks(root) {
        return Arc::new(Peeks { path: PathBuf::new(), now: Mutex::new(Now { kept: load(&path), ..Default::default() }), read: Condvar::new() });
    }
    // Read otherwise by an older Modivi: not taken.
    for e in std::fs::read_dir(&home).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().into_owned();
        if file.starts_with("versions-") && file.ends_with(".json") && e.path() != path {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let kept = load(&path);
    let p = Arc::new(Peeks { path: path.clone(), now: Mutex::new(Now { kept, ..Default::default() }), read: Condvar::new() });
    open.push((path, Arc::downgrade(&p)));
    p
}

/// One of its own, for a look into another game than the one here: nothing of it is kept.
pub(crate) fn apart() -> Peeks {
    Peeks { path: PathBuf::new(), now: Mutex::default(), read: Condvar::new() }
}

fn load(path: &Path) -> Kept {
    let _one = locked(&FILE);
    crate::game::scan::read_json(path).unwrap_or_default()
}

impl Peeks {
    /// What the version `r` says of itself, for the loader `reader` (`Profile::reader`).
    pub fn one(&self, r: &Remote, reader: &str, purse: Option<&Arc<Purse>>) -> Result<Local, String> {
        self.look(r, reader, false, purse)
    }

    /// `classes`: with the list of its classes. One read without it is read again.
    fn look(&self, r: &Remote, reader: &str, classes: bool, purse: Option<&Arc<Purse>>) -> Result<Local, String> {
        let key = format!("{reader} {}", r.sha1);
        let mut now = locked(&self.now);
        loop {
            let Now { kept, busy, changed } = &mut *now;
            if let Some((day, l)) = kept.get_mut(&key).filter(|(_, l)| !classes || l.classes.is_some()) {
                if *day != today() {
                    (*day, *changed) = (today(), *changed + 1);
                }
                return told(l.clone());
            }
            if busy.insert(key.clone()) {
                break;
            }
            now = self.read.wait(now).unwrap_or_else(PoisonError::into_inner);
        }
        drop(now);
        let got = modrinth::peek_with(r, reader, classes, purse);
        let mut now = locked(&self.now);
        now.busy.remove(&key);
        self.read.notify_all();
        let p = got?;
        // One that broke off says less than there is, and only this time.
        if p.whole && !r.sha1.is_empty() {
            now.kept.insert(key, (today(), p.local.clone()));
            now.changed += 1;
            if now.changed >= SOME {
                self.write(&mut now);
            }
        }
        told(p.local)
    }

    /// `one` for several new versions, six at a time, the smallest first: (old file, what its new version says), and (old
    /// file, why it was not read).
    pub fn read(&self, list: Vec<(PathBuf, Remote)>, reader: &str, purse: Option<&Arc<Purse>>) -> Peeked {
        self.all(list, reader, |_| false, purse)
    }

    /// `read` for the game `game`: of the mods that others there use, with the lists of their classes (`checks::gone`).
    pub fn read_for(&self, list: Vec<(PathBuf, Remote)>, game: &Report, purse: Option<&Arc<Purse>>) -> Peeked {
        let used: HashSet<&str> = game.items.iter().zip(&game.needed_by).filter(|(_, by)| !by.is_empty()).filter_map(|(it, _)| Some(it.current.as_ref()?.project.as_str())).collect();
        self.all(list, game.profile.reader(), |r| used.contains(r.project.as_str()), purse)
    }

    fn all(&self, mut list: Vec<(PathBuf, Remote)>, reader: &str, classes: impl Fn(&Remote) -> bool + Sync, purse: Option<&Arc<Purse>>) -> Peeked {
        list.sort_by_key(|(_, r)| r.size);
        let (mut found, mut failed) = (Vec::new(), Vec::new());
        for (p, res) in super::each(&list, 6, |(p, r)| (p.clone(), self.look(r, reader, classes(r), purse))) {
            match res {
                Ok(l) => found.push((p, l)),
                Err(e) => failed.push((p, e)),
            }
        }
        (found, failed)
    }

    fn write(&self, now: &mut Now) {
        now.changed = 0;
        if self.path.as_os_str().is_empty() {
            return;
        }
        let _one = locked(&FILE);
        now.kept.retain(|_, (day, _)| *day + DAYS >= today());
        if let Ok(bytes) = serde_json::to_vec(&now.kept) {
            let _ = std::fs::create_dir_all(self.path.parent().unwrap_or(Path::new("")));
            let _ = crate::game::prefs::write_whole(&self.path, &bytes);
        }
    }
}

impl Drop for Peeks {
    fn drop(&mut self) {
        let mut now = std::mem::take(&mut *locked(&self.now));
        if now.changed > 0 {
            self.write(&mut now);
        }
    }
}

/// A file with no mod in it is kept too, so it is not read each time to find that out.
fn told(l: Local) -> Result<Local, String> {
    if l.loaders.is_empty() { Err(t!("net-unreadable")) } else { Ok(l) }
}

/// New versions the tests make up, by SHA-1: what each says of itself, and how many bytes reading it takes.
#[cfg(test)]
pub(crate) mod fake {
    use super::*;
    use std::collections::HashMap;

    type Made = HashMap<String, (Local, u64, usize)>;
    static ALL: Mutex<Option<Made>> = Mutex::new(None);

    pub fn add(sha1: &str, l: Local, bytes: u64) {
        locked(&ALL).get_or_insert_default().insert(sha1.into(), (l, bytes, 0));
    }

    /// It cannot be read.
    pub fn lose(sha1: &str) {
        if let Some(x) = locked(&ALL).as_mut().and_then(|a| a.get_mut(sha1)) {
            x.1 = u64::MAX;
        }
    }

    /// How many times it was read.
    pub fn reads(sha1: &str) -> usize {
        locked(&ALL).as_ref().and_then(|a| a.get(sha1)).map_or(0, |x| x.2)
    }

    pub(in crate::net) fn peek(r: &Remote, classes: bool, purse: Option<&Arc<Purse>>) -> Option<Result<modrinth::Peek, String>> {
        let mut all = locked(&ALL);
        let (l, bytes, reads) = all.as_mut()?.get_mut(&r.sha1)?;
        if *bytes == u64::MAX {
            return Some(Err("http status: 507".into()));
        }
        if purse.is_some_and(|p| !p.take(*bytes)) {
            return Some(Err("enough".into()));
        }
        *reads += 1;
        let list = l.classes.clone().or(Some("?".into())).filter(|_| classes); // "?": not told
        Some(Ok(modrinth::Peek { local: Local { classes: list, ..l.clone() }, whole: true, bytes: *bytes }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(sha1: &str, id: &str, ver: &str) -> (Remote, Local) {
        (Remote { sha1: sha1.into(), size: 10, ..Default::default() }, crate::testkit::fabric_mod("x.jar", id, ver, &[], &[]).local)
    }

    /// Read once, also by the next run of Modivi; another file, another loader or another way to read a jar: anew.
    #[test]
    fn read_once() {
        let root = crate::testkit::temp("peeks-once");
        let ((a, one), (b, two)) = (version("peeks-a", "m", "1"), version("peeks-b", "m", "2"));
        fake::add("peeks-a", one, 10);
        fake::add("peeks-b", two, 10);
        for _ in 0..2 {
            assert_eq!(open(&root).one(&a, "fabric", None).unwrap().version, "1");
        }
        assert_eq!(fake::reads("peeks-a"), 1, "it lies in the file between the two");
        assert_eq!(open(&root).one(&b, "fabric", None).unwrap().version, "2", "a new version of the same mod is another file");
        open(&root).one(&a, "quilt", None).unwrap();
        assert_eq!(fake::reads("peeks-a"), 2, "read for another loader");
        let home = crate::game::prefs::home(&root);
        let now = home.join(format!("versions-{}.json", crate::game::scan::READ));
        std::fs::rename(&now, home.join("versions-v0.json")).unwrap();
        open(&root).one(&a, "fabric", None).unwrap();
        assert_eq!(fake::reads("peeks-a"), 3, "what an older Modivi read is not taken");
        assert!(now.is_file() && !home.join("versions-v0.json").exists());
        std::fs::write(&now, [0u8; 64]).unwrap();
        assert_eq!(open(&root).one(&a, "fabric", None).unwrap().version, "1", "a spoilt file is as none");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The list of a mod's classes is asked for only where others use the mod; what was read without it is read once more.
    #[test]
    fn lists_for_those_that_are_used() {
        let root = crate::testkit::temp("peeks-lists");
        let mut r = Report { profile: crate::testkit::fabric_game(), ..Default::default() };
        let mut list = Vec::new();
        for (id, needs) in [("peeks-lib", &[][..]), ("peeks-app", &[("peeks-lib", "*")][..])] {
            let mut it = crate::testkit::fabric_mod(&format!("{id}.jar"), id, "1", needs, &[]);
            it.current = Some(Remote { project: id.into(), ..Default::default() });
            let (v, l) = version(&format!("{id}-2"), id, "2");
            fake::add(&v.sha1, Local { classes: Some("abcd".into()), ..l }, 10);
            list.push((it.path.clone(), Remote { project: id.into(), ..v }));
            r.items.push(it);
        }
        crate::game::scan::relations(&mut r);
        open(&root).read(list.clone(), "fabric", None);
        for _ in 0..2 {
            let found = open(&root).read_for(list.clone(), &r, None).0;
            let has = |id: &str| found.iter().find(|(_, l)| l.id == id).unwrap().1.classes.clone();
            assert_eq!((has("peeks-lib").as_deref(), has("peeks-app")), (Some("abcd"), None));
        }
        assert_eq!(["peeks-lib-2", "peeks-app-2"].map(fake::reads), [2, 1]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// What nobody wanted for a week goes; the file is not written while nothing in it changes.
    #[test]
    fn what_nobody_wants_goes() {
        let root = crate::testkit::temp("peeks-old");
        let ((a, one), (b, two)) = (version("peeks-c", "m", "1"), version("peeks-d", "n", "1"));
        fake::add("peeks-c", one.clone(), 10);
        fake::add("peeks-d", two, 10);
        let home = crate::game::prefs::home(&root);
        std::fs::create_dir_all(&home).unwrap();
        let file = home.join(format!("versions-{}.json", crate::game::scan::READ));
        let day = today();
        let kept: Kept = [("fabric old", 8), ("fabric peeks-c", 8), ("fabric new", 7)].map(|(k, ago)| (k.to_string(), (day - ago, one.clone()))).into();
        std::fs::write(&file, serde_json::to_vec(&kept).unwrap()).unwrap();
        let p = open(&root);
        p.one(&a, "fabric", None).unwrap();
        p.one(&b, "fabric", None).unwrap();
        drop(p);
        let left: Kept = crate::game::scan::read_json(&file).unwrap();
        assert_eq!(left.keys().collect::<Vec<_>>(), ["fabric new", "fabric peeks-c", "fabric peeks-d"]);
        assert_eq!(fake::reads("peeks-c"), 0);
        std::fs::remove_file(&file).unwrap();
        let p = open(&root);
        p.one(&b, "fabric", None).unwrap();
        drop(p);
        std::fs::remove_file(&file).unwrap();
        std::fs::write(&file, serde_json::to_vec(&left).unwrap()).unwrap();
        let at = std::fs::metadata(&file).unwrap().modified().unwrap();
        open(&root).one(&b, "fabric", None).unwrap();
        assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), at);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The bytes there are for reading ahead go to the small files first; what is read stays, and without a limit the rest
    /// is read too.
    #[test]
    fn as_far_as_the_purse_goes() {
        let root = crate::testkit::temp("peeks-purse");
        let list: Vec<(PathBuf, Remote)> = [("big", 90), ("mid", 40), ("small", 10)].map(|(n, bytes)| {
            let sha1 = format!("peeks-{n}");
            let (r, l) = version(&sha1, n, "1");
            fake::add(&sha1, l, bytes);
            (n.into(), Remote { size: bytes, ..r })
        }).into();
        let purse = Purse::new(60);
        let (found, failed) = open(&root).read(list.clone(), "fabric", Some(&purse));
        assert_eq!((found.len(), failed.len(), purse.out()), (2, 1, true));
        assert_eq!(failed[0].0, Path::new("big"));
        let (found, failed) = open(&root).read(list, "fabric", None);
        assert_eq!((found.len(), failed.len()), (3, 0));
        assert_eq!(["big", "mid", "small"].map(|n| fake::reads(&format!("peeks-{n}"))), [1, 1, 1]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Two who want the same file at once: one reads it.
    #[test]
    fn two_at_once() {
        let root = crate::testkit::temp("peeks-two");
        let (a, l) = version("peeks-e", "m", "1");
        fake::add("peeks-e", l, 10);
        let p = open(&root);
        std::thread::scope(|s| (0..8).for_each(|_| _ = s.spawn(|| open(&root).one(&a, "fabric", None).unwrap())));
        assert_eq!(fake::reads("peeks-e"), 1);
        drop(p);
        let _ = std::fs::remove_dir_all(&root);
    }
}
