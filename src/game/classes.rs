//! Which classes a jar has, and which of other mods' its code names. Two mods may go together by all they write of
//! themselves while the code of one calls what the other has no more (`checks::gone`), or not yet (`checks::early`): the
//! game stops there.
//!
//! What was found out of a file is known by its sum. Names are kept as letters made of them: a few for each.

use super::model::{Item, Local};
use super::{jar, prefs, scan};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// What the game and the loaders bring themselves. Some of it mods had to carry inside before the loaders did
/// (MixinExtras): a new version without it takes nothing away.
const GIVEN: [&str; 20] = [
    "java/", "javax/", "net/minecraft/", "com/mojang/", "net/fabricmc/loader/", "org/quiltmc/loader/", "net/minecraftforge/", "net/neoforged/", "cpw/mods/",
    "org/spongepowered/asm/", "com/llamalad7/mixinextras/", "org/objectweb/asm/", "com/electronwill/nightconfig/", "com/google/", "it/unimi/", "io/netty/",
    "org/apache/", "org/joml/", "org/lwjgl/", "org/slf4j/",
];

/// The class a file in a jar is. One that lies in fewer than two folders tells nothing of whose it is (`jar::packages`).
fn class(file: &str) -> Option<&str> {
    let name = file.strip_suffix(".class")?;
    // Those for a newer Java stand apart.
    let name = name.strip_prefix("META-INF/versions/").and_then(|n| n.split_once('/')).map_or(name, |(_, n)| n);
    own(name).then_some(name)
}

/// Whether the class `name` is of a mod.
fn own(name: &str) -> bool {
    name.matches('/').nth(1).is_some() && !GIVEN.iter().any(|g| name.starts_with(g))
}

/// The folder of a class as `Local::packages` has it.
pub(super) fn package(name: &str) -> String {
    let mut dirs: Vec<&str> = name.split('/').collect();
    dirs.pop();
    dirs.truncate(4);
    dirs.join(".")
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// A name in letters (FNV-1a, folded).
type Mark = [u8; 8];

/// How many of them are in the list of a version from afar (`Local::classes`), which is kept for each version looked at.
/// With four one update in some hundreds would be said to call what it does not.
const FAR: usize = 6;

fn mark(name: &str) -> Mark {
    let n = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let n = n ^ n >> 48;
    std::array::from_fn(|i| LETTERS[(n >> (6 * i) & 63) as usize])
}

/// Names in one text, in the order of their letters: the first `N` of each.
fn listed<const N: usize>(mut all: Vec<[u8; N]>) -> String {
    all.sort_unstable();
    all.dedup();
    String::from_utf8_lossy(all.as_flattened()).into_owned()
}

fn has<const N: usize>(list: &str, m: &Mark) -> bool {
    list.as_bytes().as_chunks::<N>().0.binary_search_by(|x| x[..].cmp(&m[..N])).is_ok()
}

/// The names in a list of whole marks.
fn marks(list: &str) -> &[Mark] {
    list.as_bytes().as_chunks::<8>().0
}

// ---------- the list of a version that is not on this computer (`Local::classes`) ----------

/// In a list: not all of the jar was read.
const PART: char = '?';

/// Adds the classes of `zip` to the list. `nested`: the jars in it that are read next; of any other nothing is known.
pub(super) fn note<R: Read + Seek>(list: &mut String, zip: &zip::ZipArchive<R>, nested: &[String]) {
    for file in zip.file_names().flatten() {
        if let Some(name) = class(&file) {
            list.extend(mark(name)[..FAR].iter().map(|c| char::from(*c)));
        } else if file.ends_with(".jar") && !nested.iter().any(|n| *n == file) {
            part(list);
        }
    }
}

pub(super) fn part(list: &mut String) {
    list.push(PART);
}

/// The list in order, once all is in it.
pub(super) fn tidy(list: &str) -> String {
    if list.contains(PART) {
        return PART.into();
    }
    listed(list.as_bytes().as_chunks::<FAR>().0.to_vec())
}

// ---------- jars on this computer ----------

/// What is in a jar, and in those packed inside it.
#[derive(Default)]
struct Code {
    has: HashSet<String>,
    calls: HashSet<String>,
    part: bool, // one of those was not read
}

impl Code {
    /// `calls`: what its classes name is wanted too, for which each of them is read.
    fn of(path: &Path, calls: bool) -> Option<Code> {
        let mut out = Code::default();
        out.fill(&mut jar::open_jar(path)?, calls, 0);
        Some(out)
    }

    fn fill<R: Read + Seek>(&mut self, zip: &mut zip::ZipArchive<R>, calls: bool, depth: u8) {
        let files: Vec<String> = zip.file_names().flatten().map(|n| n.into_owned()).collect();
        for file in files {
            if file.ends_with(".jar") {
                match (depth < jar::DEEP).then(|| jar::inside(zip, &file)).flatten() {
                    Some(mut z) => self.fill(&mut z, calls, depth + 1),
                    None => self.part = true,
                }
                continue;
            }
            if calls && file.ends_with(".class") && let Some(b) = jar::entry(zip, &file) {
                named(&b, &mut self.calls);
            }
            if let Some(name) = class(&file) {
                self.has.insert(name.to_string());
            }
        }
    }
}

/// Adds the classes of mods that a compiled class names, in the table of names every class begins with. None: it is not
/// one.
fn named(b: &[u8], out: &mut HashSet<String>) -> Option<()> {
    let at = |i: usize| Some(usize::from(u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?])));
    b.starts_with(&[0xCA, 0xFE, 0xBA, 0xBE]).then_some(())?;
    let count = at(8)?;
    let (mut texts, mut classes) = (vec![(0, 0); count], Vec::new());
    let (mut i, mut k) = (10, 1);
    while k < count {
        match b.get(i)? {
            1 => {
                texts[k] = (i + 3, at(i + 1)?);
                i += 3 + texts[k].1;
            }
            5 | 6 => (i, k) = (i + 9, k + 1), // a long number takes two places
            7 => {
                classes.push(at(i + 1)?);
                i += 3;
            }
            8 | 16 | 19 | 20 => i += 3,
            15 => i += 4,
            _ => i += 5,
        }
        k += 1;
    }
    for (from, len) in classes.into_iter().filter_map(|c| texts.get(c)) {
        let name = std::str::from_utf8(b.get(*from..from + len)?).unwrap_or_default();
        // An array is of a class too: `[[Lnet/some/Thing;`.
        let name = name.strip_prefix('[').map_or(name, |n| n.trim_start_matches('[').trim_start_matches('L').trim_end_matches(';'));
        if own(name) && !out.contains(name) {
            out.insert(name.to_string());
        }
    }
    Some(())
}

// ---------- what is known by the files' sums ----------

/// What a mod calls of others (but for what it has itself), and the day it was last wanted.
type Calls = BTreeMap<String, (u64, String)>;

struct Kept {
    has: HashMap<u64, (Arc<str>, bool)>, // and whether that is all of it
    missed: HashMap<u64, Arc<Vec<String>>>, // by three files
    early: HashMap<u64, Arc<str>>, // by four
    calls: Calls,
    changed: bool, // `calls`, since they were written
}

/// How long what nobody wants stays.
const DAYS: u64 = 30;

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn kept<T>(f: impl FnOnce(&mut Kept) -> T) -> T {
    let mut now = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    f(now.get_or_insert_with(|| Kept { has: HashMap::new(), missed: HashMap::new(), early: HashMap::new(), calls: store().map(|p| load(&p)).unwrap_or_default(), changed: false }))
}

/// Where `Calls` stay between runs, for all the games: to find them out each mod is read whole, hundreds of megabytes for
/// a big game. None in tests.
fn store() -> Option<PathBuf> {
    let root = prefs::main_root();
    (!root.as_os_str().is_empty()).then(|| prefs::home(&root).join("calls.json"))
}

/// Read otherwise by an older Modivi: not taken.
fn load(path: &Path) -> Calls {
    scan::read_json::<HashMap<String, Calls>>(path).and_then(|mut all| all.remove(scan::READ)).unwrap_or_default()
}

fn save(path: &Path, calls: &mut Calls) {
    calls.retain(|_, (day, _)| *day + DAYS >= today());
    if let Ok(bytes) = serde_json::to_vec(&HashMap::from([(scan::READ, &*calls)])) {
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(Path::new("")));
        let _ = prefs::write_whole(path, &bytes);
    }
}

fn today() -> u64 {
    crate::time::now() / 86_400
}

/// Files by their sums; None: one of them has none.
fn key(sums: &[&str]) -> Option<u64> {
    let mut h = DefaultHasher::new();
    sums.hash(&mut h);
    sums.iter().all(|s| !s.is_empty()).then(|| h.finish())
}

/// A mod's file as a try has it: here, or a version that is only looked at from afar.
#[derive(Clone, Copy)]
pub(super) struct File<'a> {
    pub local: &'a Local,
    pub path: &'a Path,
    pub sum: &'a str,
    pub far: bool,
}

/// The classes of a file.
enum List<'a> {
    Far(&'a str),
    Here(Arc<str>),
}

impl List<'_> {
    fn has(&self, m: &Mark) -> bool {
        match self {
            List::Far(l) => has::<FAR>(l, m),
            List::Here(l) => has::<8>(l, m),
        }
    }
}

impl<'a> File<'a> {
    pub(super) fn of(it: &'a Item, far: bool) -> Self {
        let sum = if far { it.current.as_ref().map_or("", |c| &c.sha1) } else { &it.local.sha1 };
        File { local: &it.local, path: &it.path, sum, far }
    }

    fn path(&self) -> &Path {
        self.local.at.as_deref().unwrap_or(self.path)
    }

    /// The list of a version from afar, if all of it is known.
    pub(super) fn list(&self) -> Option<&'a str> {
        self.local.classes.as_deref().filter(|l| self.local.unread.is_empty() && !l.contains(PART))
    }

    /// What it has, as far as it could be read, and whether that is all.
    fn classes(&self) -> Option<(List<'a>, bool)> {
        if self.far {
            return Some((List::Far(self.list()?), true));
        }
        let sum = key(&[self.sum]);
        let (list, whole) = sum.and_then(|k| kept(|all| all.has.get(&k).cloned())).or_else(|| {
            let code = Code::of(self.path(), false)?;
            let got: (Arc<str>, bool) = (listed(code.has.iter().map(|n| mark(n)).collect()).into(), !code.part);
            sum.map(|k| kept(|all| all.has.insert(k, got.clone())));
            Some(got)
        })?;
        Some((List::Here(list), whole))
    }

    /// Whether it has the class, as far as anyone knows: one of which not all could be read may.
    pub(super) fn may_have(&self, name: &str) -> bool {
        self.classes().is_none_or(|(l, whole)| !whole || l.has(&mark(name)))
    }

    /// What it calls of others. From afar it is not known, unless that very file was here: downloaded, and not put in.
    fn known(&self) -> Option<String> {
        kept(|all| {
            let (day, calls) = all.calls.get_mut(self.sum)?;
            all.changed |= *day != today();
            *day = today();
            Some(calls.clone())
        })
    }

    fn calls(&self) -> Option<String> {
        if let Some(c) = self.known() {
            return Some(c);
        }
        let code = Code::of(self.path(), true)?;
        // What it calls may be in the part of it that was not read.
        let calls = listed(code.calls.difference(&code.has).filter(|_| !code.part).map(|n| mark(n)).collect());
        if !self.sum.is_empty() {
            kept(|all| {
                all.calls.insert(self.sum.into(), (today(), calls.clone()));
                all.changed = true;
            });
        }
        Some(calls)
    }
}

/// For each of `users`, the classes it calls that the file `old` has and `new` in its place has not. None are told where
/// something is not known. Reads the users' files whole, but only once a class is gone.
pub(super) fn missed(old: File, new: File, users: &[File]) -> Vec<Arc<Vec<String>>> {
    let sums: Vec<Option<u64>> = users.iter().map(|u| key(&[old.sum, new.sum, u.sum])).collect();
    let mut out: Vec<Option<Arc<Vec<String>>>> = kept(|all| sums.iter().map(|k| all.missed.get(k.as_ref()?).cloned()).collect());
    for (o, u) in out.iter_mut().zip(users) {
        if o.is_none() && u.far && u.known().is_none() {
            *o = Some(Arc::default());
        }
    }
    if out.contains(&None) {
        let gone = gone(old, new);
        let want: Vec<usize> = (0..users.len()).filter(|&i| out[i].is_none()).collect();
        let calls = if gone.as_ref().is_none_or(Vec::is_empty) { Vec::new() } else { crate::net::each(&want, 8, |&i| users[i].calls()) };
        for (n, &i) in want.iter().enumerate() {
            let hits = match (&gone, calls.get(n)) {
                (Some(gone), Some(Some(calls))) => Some(gone.iter().filter(|g| has::<8>(calls, &mark(g))).cloned().collect()),
                (Some(gone), None) if gone.is_empty() => Some(Vec::new()),
                _ => None, // a file could not be read now
            };
            let sure = hits.is_some();
            let hits = Arc::new(hits.unwrap_or_default());
            if let Some(k) = sums[i].filter(|_| sure) {
                kept(|all| all.missed.insert(k, hits.clone()));
            }
            out[i] = Some(hits);
        }
        store_calls();
    }
    out.into_iter().flatten().collect()
}

fn store_calls() {
    if let Some(path) = store().filter(|_| !prefs::looks(&prefs::main_root())) {
        kept(|all| if std::mem::take(&mut all.changed) { save(&path, &mut all.calls) });
    }
}

/// Finds out what the files call, several at once: each that is here is read whole, but for those known by their sums.
pub(super) fn learn(files: &[File]) {
    let new: Vec<File> = files.iter().filter(|f| !f.far && f.known().is_none()).copied().collect();
    if !new.is_empty() {
        crate::net::each(&new, 8, |f| f.calls().is_some());
        store_calls();
    }
}

/// What the file `new` calls that the mod `beside` it has not, but in its version `newer`; without one, whatever it has not.
/// But for what the file `old`, in the place of which it comes, called too: that did no harm. None where something is not
/// known; nor of a mod that calls what only the version beside it has as well: it is written for both, and looks which one
/// is there.
pub(super) fn early(new: File, old: Option<File>, beside: File, newer: Option<File>) -> Arc<str> {
    let sum = |f: Option<File>| f.map_or("-".to_string(), |f| f.sum.to_string());
    let k = key(&[new.sum, &sum(old), beside.sum, &sum(newer)]);
    if let Some(was) = k.and_then(|k| kept(|all| all.early.get(&k).cloned())) {
        return was;
    }
    let look = || -> Option<Arc<str>> {
        let calls = if new.far { new.known() } else { new.calls() }?;
        let (has_now, whole) = beside.classes()?;
        let then = match newer {
            Some(f) => Some(f.classes()?.0),
            None => None,
        };
        if then.as_ref().is_some_and(|l| marks(&calls).iter().any(|m| has_now.has(m) && !l.has(m))) {
            return Some("".into());
        }
        let mut left: Vec<Mark> = marks(&calls).iter().filter(|m| whole && !has_now.has(m) && then.as_ref().is_none_or(|l| l.has(m))).copied().collect();
        // One that calls nothing is one of which not all was read.
        if !left.is_empty() && let Some(old) = old {
            let was = old.calls().filter(|c| !c.is_empty())?;
            left.retain(|m| !has::<8>(&was, m));
        }
        Some(listed(left).into())
    };
    let Some(got) = look() else { return "".into() };
    if let Some(k) = k {
        kept(|all| all.early.insert(k, got.clone()));
    }
    got
}

/// Whether one of the classes `list` is in none of `files`. Of a file that is known not to be read whole (`.1`: it matters)
/// nobody can say.
pub(super) fn nowhere(list: &str, files: &[(File, bool)]) -> bool {
    let mut left = marks(list).to_vec();
    for (got, (_, matters)) in crate::net::each(files, 8, |(f, _)| f.classes()).into_iter().zip(files) {
        if left.is_empty() || *matters && got.as_ref().is_none_or(|(_, whole)| !whole) {
            return false;
        }
        left.retain(|m| got.as_ref().is_none_or(|(l, _)| !l.has(m)));
    }
    !left.is_empty()
}

/// The classes `old` has and `new` has not; None: not known.
fn gone(old: File, new: File) -> Option<Vec<String>> {
    let there: Box<dyn Fn(&String) -> bool> = if new.far {
        let list = new.list()?;
        Box::new(move |n| has::<FAR>(list, &mark(n)))
    } else {
        let now = Code::of(new.path(), false).filter(|c| !c.part)?;
        Box::new(move |n| now.has.contains(n))
    };
    let mut gone: Vec<String> = Code::of(old.path(), false)?.has.into_iter().filter(|n| !there(n)).collect();
    gone.sort();
    Some(gone)
}

/// As if the file with this sum had been here once: it calls these.
#[cfg(test)]
pub(crate) fn was_here(sum: &str, calls: &[&str]) {
    kept(|all| all.calls.insert(sum.into(), (today(), listed(calls.iter().map(|n| mark(n)).collect()))));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::linked;
    use crate::game::model::{Kind, Local, Remote, Report};
    use crate::game::together::{self, Ask, Doubt, Study, Why};
    use crate::game::{checks, scan};
    use crate::testkit::{self, coded, compiled};
    use std::path::PathBuf;

    /// What a version that is only looked at from afar tells.
    fn afar(file: &[u8]) -> Local {
        let mut l = Local { classes: Some(String::new()), ..Default::default() };
        jar::read_mod(&mut zip::ZipArchive::new(std::io::Cursor::new(file)).unwrap(), &mut l, 0, 1 << 20, "fabric");
        l
    }

    #[test]
    fn a_class_names_others() {
        let mut out = HashSet::new();
        named(&compiled(&["map/api/Pin", "[[Lmap/api/Line;", "[I", "java/lang/Object", "net/minecraft/class_1", "com/llamalad7/mixinextras/Op", "Main", "one/Folder"]), &mut out).unwrap();
        let mut out: Vec<String> = out.into_iter().collect();
        out.sort();
        assert_eq!(out, ["map/api/Line", "map/api/Pin"]);
        assert!(named(b"\xCA\xFE\xBA\xBE\0\0\0\x41\0\x09\x01\xFF", &mut HashSet::new()).is_none() && named(b"text", &mut HashSet::new()).is_none());
        assert_eq!((class("META-INF/versions/21/a/b/C.class"), class("a/b/C$1.class"), class("a/C.class"), class("a/b/c.txt")), (Some("a/b/C"), Some("a/b/C$1"), None, None));
        assert_eq!(package("a/b/c/d/e/F"), "a.b.c.d");
    }

    /// The list of a jar has what is packed inside; with a part of it unread, or a jar nobody says anything of, there is
    /// none.
    #[test]
    fn a_list_from_afar() {
        let inner = coded(r#"{"id":"api","version":"1"}"#, &["map/api/Pin"], &[], &[]);
        let about = r#"{"id":"map","version":"2","jars":[{"file":"in/api.jar"}]}"#;
        let c = afar(&coded(about, &["map/main/Map", "map/main/Map$1"], &[], &[("in/api.jar", &inner)])).classes.unwrap();
        assert_eq!(c.len(), 3 * FAR);
        assert!(["map/main/Map", "map/main/Map$1", "map/api/Pin"].iter().all(|n| has::<FAR>(&c, &mark(n))) && !has::<FAR>(&c, &mark("map/api/Line")));
        assert_eq!(afar(&coded(about, &["map/main/Map"], &[], &[("in/api.jar", &inner), ("in/other.jar", &inner)])).classes.as_deref(), Some("?"));
        assert_eq!(afar(&coded(about, &["map/main/Map"], &[], &[("in/api.jar", b"no zip")])).classes.as_deref(), Some("?"));
        let l = afar(&coded(about, &["map/main/Map"], &[], &[("in/api.jar", &vec![0; 2 << 20])]));
        assert!(!l.unread.is_empty() && File::of(&Item { local: l, ..Default::default() }, true).list().is_none());
    }

    /// What mods call stays between runs, but for what nobody wanted for long and what an older Modivi read otherwise.
    #[test]
    fn calls_are_kept() {
        let root = testkit::temp("classes-kept");
        let path = root.join("modivi/calls.json");
        let calls = listed(vec![mark("map/api/Pin"), mark("map/api/Line")]);
        let mut all = Calls::from([("a".into(), (today(), calls)), ("b".into(), (today() - DAYS - 1, String::new()))]);
        save(&path, &mut all);
        let back = load(&path);
        assert!(back.len() == 1 && has::<8>(&back["a"].1, &mark("map/api/Pin")) && !has::<8>(&back["a"].1, &mark("map/api/Pins")));
        std::fs::write(&path, std::fs::read_to_string(&path).unwrap().replace(scan::READ, "v0")).unwrap();
        assert!(load(&path).is_empty() && load(&root.join("none.json")).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Mods in a folder of the test's own, and versions of them that are out.
    struct Game {
        r: Report,
        out: HashMap<String, Local>,
    }

    /// A mod's file of the game: its id, its version and what else its description says, its classes and what they name.
    fn file(id: &str, v: &str, more: &str, has: &[&str], names: &[&str]) -> Vec<u8> {
        coded(&format!(r#"{{"id":"{id}","name":"{id}","version":"{v}"{more}}}"#), has, names, &[])
    }

    const NEEDS: &str = r#","depends":{"map":"*"}"#;
    const LIKES: &str = r#","suggests":{"map":"*"}"#;

    fn remote(id: &str, v: &str) -> Remote {
        Remote { project: id.into(), version: v.into(), version_id: format!("{id}-{v}"), sha1: format!("{id}-{v}"), file: format!("{id}-{v}.jar"), date: format!("2026-0{v}"), channel: "release".into(), ..Default::default() }
    }

    impl Game {
        fn new(name: &str, mods: &[(&str, Vec<u8>)]) -> Game {
            let root = testkit::temp(name);
            let items = mods.iter().map(|(id, bytes)| {
                let path = root.join(format!("{id}.jar"));
                std::fs::write(&path, bytes).unwrap();
                let local = Local { at: None, ..scan::read_file(&path, "", "fabric") };
                Item { current: Some(Remote { sha1: local.sha1.clone(), ..remote(id, "1") }), ..testkit::item(&path.to_string_lossy(), local) }
            }).collect();
            let mut r = Report { profile: testkit::fabric_game(), items, channel: "release".into(), ..Default::default() };
            scan::relations(&mut r);
            r.issues = checks::check(&r, &HashMap::new()).0;
            Game { r, out: HashMap::new() }
        }

        fn out(mut self, id: &str, v: &str, bytes: &[u8]) -> Game {
            // The sums are the test's own, and what is known by them is kept: by its place it is this game's alone.
            self.out.insert(format!("{id}-{v}"), afar(bytes));
            self
        }

        fn path(&self, id: &str) -> PathBuf {
            self.r.items.iter().find(|it| it.local.id == id).unwrap().path.clone()
        }

        fn new_of(&self, id: &str, v: &str) -> (PathBuf, Remote) {
            let r = remote(id, v);
            (self.path(id), Remote { sha1: format!("{} {}", r.sha1, self.path(id).display()), ..r })
        }

        fn read(&self) -> impl Fn(Vec<(PathBuf, Remote)>) -> crate::net::modrinth::Peeked + Copy + '_ {
            |list| (list.into_iter().map(|(p, v)| (p, self.out[&v.version_id].clone())).collect(), Vec::new())
        }

        /// `asked` to be updated, with the updates of `more` if need be.
        fn ask(&self, asked: &[(&str, &str)], more: &[(&str, &str)]) -> (Ask, Study) {
            let of = |l: &[(&str, &str)]| l.iter().map(|(id, v)| self.new_of(id, v)).collect();
            let ask = Ask { asked: of(asked), more: of(more), ..Default::default() };
            let s = together::study(&self.r, &ask, Default::default(), self.read(), |_| Vec::new()).1;
            (ask, s)
        }

        /// Whether the new map goes in: who is in its way, or may be the worse for it (`?`).
        fn map(&self) -> String {
            let s = self.ask(&[("map", "2")], &[]).1;
            let u = s.up(&self.path("map")).unwrap();
            match (&u.why, &u.doubt) {
                (Some(Why::Uses(w)), _) => format!("{} {}", w.name, w.version),
                (None, Some(Doubt::Uses(w))) => format!("? {} {}", w.name, w.version),
                (None, None) => "goes".into(),
                x => format!("{x:?}"),
            }
        }
    }

    const OLD: [&str; 2] = ["map/main/Map", "map/api/Pin"];
    const NEW: [&str; 2] = ["map/main/Map", "map/plugin/Pin"];

    /// The map's new version has moved what one mod beside it calls: it stays, by that mod's name. The other, which has a new
    /// version too, does not hold it back: what that one calls is seen once it is here.
    #[test]
    fn a_mod_that_calls_what_is_gone_holds_the_update() {
        let map = |v: &str, has: &[&str]| file("map", v, "", has, &[]);
        let g = Game::new("classes-map", &[
            ("map", map("1", &OLD)),
            ("pins", file("pins", "1", NEEDS, &["pins/main/Pins"], &["map/api/Pin", "map/main/Map"])),
            ("roads", file("roads", "1", NEEDS, &["roads/main/Roads"], &["map/main/Map"])),
        ]).out("map", "2", &map("2", &NEW)).out("map", "3", &map("3", &["map/main/Map", "map/api/Pin", "map/api/Line"]))
            .out("pins", "2", &file("pins", "2", NEEDS, &["pins/main/Pins"], &["map/plugin/Pin"]));
        assert_eq!(g.map(), "pins 1");
        let s = g.ask(&[("map", "2")], &[]).1;
        let b = &s.blockers[..];
        assert!(b.len() == 1 && b[0].who.name == "pins" && b[0].frees == [g.path("map")] && s.others.is_empty(), "{b:?}");
        assert_eq!(s.ups[0].stops[0].text, t!("scan-gone", sure = 1, name = "pins", version = "1", other = "map", new = "2"));
        // With the other one's new version.
        let s = g.ask(&[("map", "2")], &[("pins", "2")]).1;
        assert!(s.ups.iter().all(|u| u.why.is_none()) && s.up(&g.path("map")).unwrap().with == [g.path("pins")], "{:?}", s.ups);
        // Where nothing it calls is gone, or it is switched off.
        assert!(g.ask(&[("map", "3")], &[]).1.ups[0].why.is_none());
        let mut off = Game { r: g.r.clone(), out: g.out.clone() };
        off.r.items[1].enabled = false;
        scan::relations(&mut off.r);
        assert_eq!(off.map(), "goes");
        // Back to a version that has not got it yet is no better.
        let back = Game::new("classes-back", &[("map", map("2", &NEW)), ("pins", file("pins", "2", NEEDS, &["pins/main/Pins"], &["map/plugin/Pin"]))]).out("map", "1", &map("1", &OLD));
        assert!(matches!(&back.ask(&[("map", "1")], &[]).1.ups[0].why, Some(Why::Uses(w)) if w.name == "pins"));
    }

    /// The other way round: the new pins call what only the new map has. They go in with it, or not at all; and nothing is said
    /// where not all is known, or the class is not the map's.
    #[test]
    fn a_mod_that_calls_what_is_not_there_yet() {
        let (old, new) = (file("map", "1", "", &OLD, &[]), file("map", "2", "", &NEW, &[]));
        let pins = |v: &str, more: &str, calls: &[&str]| file("pins", v, more, &["pins/main/Pins"], calls);
        // `calls`: of the new pins, if their file was here once. The map's new version is out, and not to be taken.
        let game = |name: &str, more: &str, calls: Option<&[&str]>, kit: &[(&'static str, Vec<u8>)]| {
            let mods = [&[("map", old.clone()), ("pins", pins("1", more, &["map/main/Map"]))], kit].concat();
            let mut g = Game::new(name, &mods).out("map", "2", &new).out("pins", "2", &pins("2", more, &[]));
            if let Some(calls) = calls { was_here(&g.new_of("pins", "2").1.sha1, calls); }
            g.r.items[0].update = Some(g.new_of("map", "2").1);
            g
        };
        let calls: Option<&[&str]> = Some(&["map/main/Map", "map/plugin/Pin"]);
        let look = |g: &Game, more: &[(&str, &str)]| {
            let s = g.ask(&[("pins", "2")], more).1;
            let u = s.up(&g.path("pins")).unwrap();
            match (&u.why, &u.doubt) {
                (Some(Why::Refuses(w)), _) => format!("{} {}: {}", w.name, w.version, u.stops[0].text),
                (None, Some(Doubt::Calls(text))) => format!("? {text}"),
                (None, None) => format!("goes with {}", u.with.len()),
                x => format!("{x:?}"),
            }
        };
        let told = |sure: i64| t!("scan-gone", sure = sure, name = "pins", version = "2", other = "map", new = "1");
        let g = game("classes-early", NEEDS, calls, &[]);
        assert_eq!(look(&g, &[("map", "2")]), "goes with 1");
        assert_eq!(look(&g, &[]), format!("map 1: {}", told(1)));
        assert_eq!(look(&game("classes-early-likes", LIKES, calls, &[]), &[]), format!("? {}", told(0)));
        // The new version is not known of, or not read.
        let mut none = game("classes-early-none", NEEDS, calls, &[]);
        none.out.insert("map-2".into(), Local { classes: None, ..afar(&new) });
        assert_eq!(look(&none, &[]), "goes with 0");
        none.r.items[0].update = None;
        assert_eq!(look(&none, &[]), "goes with 0");
        assert_eq!(look(&game("classes-early-far", NEEDS, None, &[]), &[]), "goes with 0");
        // What neither map has may be of a mod that is not here; and another mod may have it.
        assert_eq!(look(&game("classes-early-odd", NEEDS, Some(&["map/main/Map", "roads/api/Road"]), &[]), &[]), "goes with 0");
        assert_eq!(look(&game("classes-early-kit", NEEDS, calls, &[("kit", file("kit", "1", "", &["map/plugin/Pin"], &[]))]), &[]), "goes with 0");
        // Pins for both maps.
        assert_eq!(look(&game("classes-early-both", NEEDS, Some(&["map/api/Pin", "map/plugin/Pin"]), &[]), &[]), "goes with 0");
        // The pins that are here call it as well, and do no harm.
        let was = game("classes-early-was", NEEDS, calls, &[]);
        std::fs::write(was.path("pins"), pins("1.1", NEEDS, &["map/plugin/Pin"])).unwrap();
        let mut was = was;
        was.r.items[1].local = Local { at: None, ..scan::read_file(&was.r.items[1].path, "", "fabric") };
        assert_eq!(look(&was, &[]), "goes with 0");
    }

    /// The new map is held by the roads, in their new version too: that one is named. The new pins, which call what only the
    /// new map has, stay for that.
    #[test]
    fn each_is_told_its_own_reason() {
        let roads = |v: &str| file("roads", v, NEEDS, &["roads/main/Roads"], &["map/api/Pin"]);
        let pins = |v: &str| file("pins", v, NEEDS, &["pins/main/Pins"], &["map/main/Map"]);
        let g = Game::new("classes-reasons", &[("map", file("map", "1", "", &OLD, &[])), ("roads", roads("1")), ("pins", pins("1"))])
            .out("map", "2", &file("map", "2", "", &NEW, &[])).out("roads", "2", &roads("2")).out("pins", "2", &pins("2"));
        was_here(&g.new_of("roads", "2").1.sha1, &["map/api/Pin"]);
        was_here(&g.new_of("pins", "2").1.sha1, &["map/plugin/Pin"]);
        let s = g.ask(&[("map", "2"), ("roads", "2"), ("pins", "2")], &[]).1;
        let up = |id: &str| s.up(&g.path(id)).unwrap();
        assert!(matches!(&up("map").why, Some(Why::Uses(w)) if w.name == "roads" && w.version == "2"), "{:?}", up("map"));
        assert_eq!(up("map").stops[0].text, t!("scan-gone", sure = 1, name = "roads", version = "2", other = "map", new = "2"));
        assert!(matches!(&up("pins").why, Some(Why::Needs(w)) if w.name == "map"), "{:?}", up("pins"));
        assert_eq!(up("pins").stops[0].text, t!("scan-gone", sure = 1, name = "pins", version = "2", other = "map", new = "1"));
        assert!(up("roads").why.is_none(), "{:?}", up("roads"));
    }

    /// Nothing is said where the class is still there for the mod: in itself, in another mod, in a jar inside; nor where
    /// not all is known. A mod that can do without the map is only worth a word.
    #[test]
    fn a_class_that_is_somewhere_is_not_gone() {
        let calls = ["map/api/Pin"];
        let pins = |more: &str, has: &[&str]| file("pins", "1", more, has, &calls);
        let (old, new) = (file("map", "1", "", &OLD, &[]), file("map", "2", "", &NEW, &[]));
        let game = |name: &str, more: Vec<(&'static str, Vec<u8>)>| Game::new(name, &[vec![("map", old.clone())], more].concat()).out("map", "2", &new);
        let own = game("classes-own", vec![("pins", pins(NEEDS, &["pins/main/Pins", "map/api/Pin"]))]);
        assert_eq!(own.map(), "goes");
        let kit = |v: &str, has: &[&str]| file("kit", v, "", has, &[]);
        let mut other = game("classes-other", vec![("pins", pins(NEEDS, &["pins/main/Pins"])), ("kit", kit("1", &["kit/main/Kit", "map/api/Pin"]))])
            .out("kit", "2", &kit("2", &["kit/main/Kit", "map/api/Line"]));
        assert_eq!(other.map(), "goes");
        assert!(other.ask(&[("map", "2"), ("kit", "2")], &[]).1.ups.iter().any(|u| u.why.is_some()), "gone from both");
        other.r.items[2].enabled = false;
        assert_eq!(other.map(), "pins 1");
        assert_eq!(game("classes-likes", vec![("pins", pins(LIKES, &["pins/main/Pins"]))]).map(), "? pins 1");
        // The new version has it in a jar inside; and one with such a jar that was not read.
        let api = coded(r#"{"id":"api","version":"1"}"#, &["map/api/Pin"], &[], &[]);
        let about = r#"{"id":"map","name":"map","version":"2","jars":[{"file":"in/api.jar"}]}"#;
        let with = |name: &str, inside: &[u8]| Game::new(name, &[("map", old.clone()), ("pins", pins(NEEDS, &["pins/main/Pins"]))]).out("map", "2", &coded(about, &["map/main/Map"], &[], &[("in/api.jar", inside)]));
        assert_eq!(with("classes-inside", &api).map(), "goes");
        assert!(with("classes-unread", &vec![7; 2 << 20]).map().contains("Parts"));
        // A list that did not come.
        let mut none = with("classes-none", &api);
        none.out.insert("map-2".into(), Local { classes: None, ..afar(&new) });
        assert_eq!(none.map(), "goes");
        // A file that cannot be read, and that nobody has read before.
        let g = game("classes-busy", vec![("pins", pins(NEEDS, &["pins/main/Busy"]))]);
        std::fs::write(g.path("pins"), "no zip").unwrap();
        assert_eq!(g.map(), "goes");
    }

    /// The version of the mod in the way that would do is a beta: it is told of, not taken.
    #[test]
    fn a_beta_is_told_of() {
        let g = Game::new("classes-beta", &[("map", file("map", "1", "", &OLD, &[])), ("pins", file("pins", "1", NEEDS, &["pins/main/Pins"], &["map/api/Pin"]))])
            .out("map", "2", &file("map", "2", "", &NEW, &[]))
            .out("pins", "3", &file("pins", "3", r#","depends":{"map":">=9"}"#, &["pins/main/Pins"], &[]))
            .out("pins", "2", &file("pins", "2", r#","depends":{"map":">=2"}"#, &["pins/main/Pins"], &[]));
        let beta = |v: &str| Remote { channel: "beta".into(), ..g.new_of("pins", v).1 };
        let told = |r: &Report, versions: &[Remote]| {
            let (ask, mut s) = g.ask(&[("map", "2")], &[]);
            linked::betas(r, &ask, &mut s, |it| { assert_eq!(it.local.id, "pins"); versions.to_vec() }, g.read());
            s.blockers[0].beta.as_ref().map(|v| v.version.clone())
        };
        assert_eq!(told(&g.r, &[beta("3"), beta("2"), beta("1")]).as_deref(), Some("2"));
        assert_eq!(told(&g.r, &[beta("3")]), None);
        assert_eq!(told(&Report { channel: "beta".into(), ..g.r.clone() }, &[beta("2")]), None, "it is offered as any other");
        assert_eq!(g.r.items[1].kind, Kind::Mod);
    }
}
