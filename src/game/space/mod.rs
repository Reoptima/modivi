//! «Место на диске»: what the game takes on this computer — worlds, mods, versions, caches of mods, other launchers'
//! games, Modivi's own data — with what each is, where it is, and what can be freed. It took over the old cleaning
//! window: old backups, crash reports, logs and the icon cache are cleaned here too.
//!
//! What is known about a mod's folder is only what the mod itself says (its sources, its docs, the comments in its
//! settings file): each rule in `what.rs` names where it comes from. A folder nobody knows is shown with its size and
//! never offered. Worlds, screenshots and maps are the player's own: shown, never offered.
//!
//! Counting (here) runs in its own thread at background priority. What was read is kept in `space-v2.tsv` (each
//! folder's time and the size of its own files): a folder whose time is as it was is not read again, only looked at.
//! A file rewritten in place does not change its folder's time, so a game folder whose game has run since the last
//! count (its `logs/latest.log` is newer) is read anew, and so is any after a week.
//!
//! Also here: the mods' settings that fill the disk (`knobs.rs`) and deleting (`clean.rs`). The screen is
//! `screens/space.rs`.

mod clean;
mod knobs;
mod what;

pub use clean::{clean, counted, freed};
pub use knobs::{Far, Hint, Knob, Maker, far};
pub use what::{GROUPS, Group, Label, Other, Part, What, WorldSpace};

use crate::game::model;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const GIB: u64 = 1 << 30;
const WEEK: u64 = 7 * 86400;
pub(crate) const CACHE: &str = "space-v2.tsv";
/// The cache of an older count, read no more.
const OLD_CACHE: &str = "space-v1.tsv";
/// Ledger's log of changed blocks in a world's folder, and its journal files beside it.
const LEDGER_FILE: &str = "ledger.sqlite";
/// Distant Horizons' file of far land in a dimension's `data` folder, and its journal files beside it.
const DH_FILE: &str = "DistantHorizons.sqlite";

// ---------- sizes, and the folders as last read ----------

/// How much room: bytes, files, and the newest file's time (Unix seconds).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub bytes: u64,
    pub files: u64,
    pub newest: u64,
}

impl Size {
    fn add(&mut self, o: Size) {
        self.bytes += o.bytes;
        self.files += o.files;
        self.newest = self.newest.max(o.newest);
    }

    fn less(self, o: Size) -> Size {
        Size { bytes: self.bytes.saturating_sub(o.bytes), files: self.files.saturating_sub(o.files), newest: self.newest }
    }
}

/// A folder as read: its time (it changes when something is added, removed or renamed in it, not when a file in it
/// is rewritten), its own files, and those looked at one by one: (name, bytes).
#[derive(Clone, Debug, Default)]
struct Dir {
    time: u64,
    own: Size,
    kept: Vec<(String, u64)>,
}

/// The folders of one count, with what each holds in all.
#[derive(Default)]
struct Tree {
    dirs: HashMap<PathBuf, Dir>,
    sums: HashMap<PathBuf, Size>,
    kids: HashMap<PathBuf, Vec<PathBuf>>,
    places: HashMap<PathBuf, u64>, // each place counted, and when (Unix seconds)
}

impl Tree {
    fn sum(&self, p: &Path) -> Size {
        self.sums.get(p).copied().unwrap_or_default()
    }

    fn kids(&self, p: &Path) -> &[PathBuf] {
        self.kids.get(p).map_or(&[], |v| v.as_slice())
    }

    fn kept(&self, p: &Path) -> &[(String, u64)] {
        self.dirs.get(p).map_or(&[], |d| d.kept.as_slice())
    }

    /// The sub-folder of `p` with this name, whatever its letters' case (Windows does not tell them apart).
    fn kid(&self, p: &Path, name: &str) -> Option<&PathBuf> {
        self.kids(p).iter().find(|k| named(k).eq_ignore_ascii_case(name))
    }
}

fn named(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// A file's or folder's time, as fine as the disk keeps it.
fn stamp(m: &fs::Metadata) -> u64 {
    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64)
}

fn secs(m: &fs::Metadata) -> u64 {
    stamp(m) / 1_000_000_000
}

/// Reads folders; a folder `old` knows with the same time is not read again.
struct Walk<'a> {
    old: &'a Tree,
    new: Tree,
}

impl Walk<'_> {
    /// `top`: the place's own folder, whose files are kept one by one. `live`: read everything anew.
    fn dir(&mut self, path: &Path, time: u64, top: bool, live: bool) -> Size {
        let old = self.old;
        let known = if live { None } else { old.dirs.get(path).filter(|d| d.time == time) };
        let (mut dir, subs) = match known {
            Some(d) => {
                // As it was: its own files too. The folders in it are only looked at, for their own times.
                let subs = old.kids(path).iter().filter_map(|k| fs::symlink_metadata(k).ok().filter(|m| m.is_dir()).map(|m| (k.clone(), stamp(&m)))).collect();
                (d.clone(), subs)
            }
            None => read(path, top),
        };
        dir.time = time;
        let mut sum = dir.own;
        let mut kids = Vec::with_capacity(subs.len());
        for (k, t) in subs {
            sum.add(self.dir(&k, t, false, live));
            kids.push(k);
        }
        self.new.dirs.insert(path.to_path_buf(), dir);
        self.new.sums.insert(path.to_path_buf(), sum);
        self.new.kids.insert(path.to_path_buf(), kids);
        sum
    }
}

/// One folder's own files, and the folders in it with their times. Links are not followed: a world can hold one
/// that leads back up, or to another disk.
fn read(path: &Path, top: bool) -> (Dir, Vec<(PathBuf, u64)>) {
    let mut dir = Dir::default();
    let mut subs = Vec::new();
    for e in fs::read_dir(path).into_iter().flatten().flatten() {
        let (Ok(kind), Ok(m)) = (e.file_type(), e.metadata()) else { continue };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            subs.push((e.path(), stamp(&m)));
        } else {
            let name = e.file_name().to_string_lossy().into_owned();
            dir.own.add(Size { bytes: m.len(), files: 1, newest: secs(&m) });
            if top || name.starts_with(DH_FILE) || name.starts_with(LEDGER_FILE) {
                dir.kept.push((name, m.len()));
            }
        }
    }
    (dir, subs)
}

/// What the last count kept: `R` a place and when it was counted, `D` a folder (time, bytes, files, newest, path),
/// `F` a file of the folder above kept one by one (bytes, name).
fn load(path: &Path) -> Tree {
    let mut t = Tree::default();
    let Ok(text) = fs::read_to_string(path) else { return t };
    let mut lines = text.lines();
    if lines.next() != Some("modivi-space 1") {
        return t;
    }
    let mut last: Option<PathBuf> = None;
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let n = |i: usize| f.get(i).and_then(|v| v.parse::<u64>().ok());
        match (f.first().copied(), f.len()) {
            (Some("R"), 3) => {
                if let Some(time) = n(1) {
                    t.places.insert(f[2].into(), time);
                }
            }
            (Some("D"), 6) => {
                let (Some(time), Some(bytes), Some(files), Some(newest)) = (n(1), n(2), n(3), n(4)) else { continue };
                let p = PathBuf::from(f[5]);
                if let Some(up) = p.parent() {
                    t.kids.entry(up.to_path_buf()).or_default().push(p.clone());
                }
                t.dirs.insert(p.clone(), Dir { time, own: Size { bytes, files, newest }, kept: Vec::new() });
                last = Some(p);
            }
            (Some("F"), 3) => {
                if let (Some(bytes), Some(d)) = (n(1), last.as_ref().and_then(|p| t.dirs.get_mut(p))) {
                    d.kept.push((f[2].to_string(), bytes));
                }
            }
            _ => {}
        }
    }
    t
}

fn save(path: &Path, t: &Tree) {
    use std::fmt::Write;
    let plain = |p: &Path| p.to_str().filter(|s| !s.contains(['\t', '\n', '\r'])).map(str::to_string);
    // A folder whose path cannot be written down is read anew next time; so are the folders above it, or they
    // would not know it is in them.
    let mut odd: HashSet<&Path> = HashSet::new();
    for p in t.dirs.keys().filter(|p| plain(p).is_none() || t.dirs[*p].kept.iter().any(|(n, _)| n.contains(['\t', '\n', '\r']))) {
        let mut up = Some(p.as_path());
        while let Some(u) = up.filter(|u| t.dirs.contains_key(*u)) {
            odd.insert(u);
            up = u.parent();
        }
    }
    let mut out = String::from("modivi-space 1\n");
    for (p, time) in &t.places {
        if let Some(s) = plain(p) {
            let _ = writeln!(out, "R\t{time}\t{s}");
        }
    }
    for (p, d) in t.dirs.iter().filter(|(p, _)| !odd.contains(p.as_path())) {
        let Some(s) = plain(p) else { continue };
        let _ = writeln!(out, "D\t{}\t{}\t{}\t{}\t{s}", d.time, d.own.bytes, d.own.files, d.own.newest);
        for (name, bytes) in &d.kept {
            let _ = writeln!(out, "F\t{bytes}\t{name}");
        }
    }
    let _ = fs::create_dir_all(path.parent().unwrap_or(path));
    let _ = crate::game::prefs::write_whole(path, out.as_bytes());
}

/// When the game in this folder last ran: its log is written all the time it is open.
fn played(dir: &Path) -> u64 {
    fs::metadata(dir.join("logs").join("latest.log")).map_or(0, |m| secs(&m))
}

/// A count's result.
#[derive(Clone, Debug, Default)]
pub struct Counted {
    pub at: u64, // Unix seconds
    pub root: PathBuf,
    pub total: Size,
    pub parts: Vec<Part>, // the game folder's, the biggest first; worlds' caches are among them
    pub worlds: Vec<WorldSpace>,
    pub others: Vec<Other>,
    pub hints: Vec<Hint>,
    pub far: Far,
}

impl Counted {
    pub fn freeable(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(|p| p.freeable())
    }

    /// Everything the game takes on this computer, other launchers' games too (the one shown counted once).
    pub(crate) fn everything(&self) -> u64 {
        let shown: u64 = self.others.iter().flat_map(|o| &o.games).filter(|g| g.3).map(|g| g.2).sum();
        self.total.bytes + self.others.iter().map(|o| o.total).sum::<u64>() - shown.min(self.others.iter().map(|o| o.total).sum())
    }

    pub fn world(&self, dir: &Path) -> Option<&WorldSpace> {
        self.worlds.iter().find(|w| w.dir == dir)
    }
}

/// What a count looks at; made in the window's thread.
pub struct Job {
    pub root: PathBuf,
    pub cache: PathBuf,
    pub mods: HashSet<String>, // ids of the mods in the game folder, on or off, with the ones inside them
    pub others: Vec<Place>,
    pub fresh: bool, // read every folder anew
}

/// Another launcher's folder, and its games (some may live elsewhere).
pub struct Place {
    pub title: String,
    pub dir: PathBuf,
    pub games: Vec<(String, PathBuf)>,
}

/// Counts everything `job` names. Slow only the first time and after the game ran (see the top of the file).
pub fn count(job: &Job) -> Counted {
    let old = if job.fresh { Tree::default() } else { load(&job.cache) };
    let mut walk = Walk { old: &old, new: Tree::default() };
    let now = crate::time::now();
    // Other launchers first, the game shown last: its folder's own files are kept one by one.
    let mut places: Vec<(PathBuf, u64, bool)> = Vec::new();
    for p in &job.others {
        let ran = p.games.iter().map(|(_, g)| played(g)).fold(played(&p.dir), u64::max);
        places.push((p.dir.clone(), ran, false));
        places.extend(p.games.iter().filter(|(_, g)| !g.starts_with(&p.dir)).map(|(_, g)| (g.clone(), played(g), false)));
    }
    places.push((job.root.clone(), played(&job.root), true));
    for (dir, ran, top) in places {
        let Ok(m) = fs::metadata(&dir) else { continue };
        let live = old.places.get(&dir).is_none_or(|&at| ran >= at || now.saturating_sub(at) > WEEK);
        walk.dir(&dir, stamp(&m), top, live);
        walk.new.places.insert(dir, now);
    }
    save(&job.cache, &walk.new);
    let _ = fs::remove_file(job.cache.with_file_name(OLD_CACHE));
    what::classify(job, &walk.new, now)
}

/// The ids of the mods in the game folder, on or off, with the ones inside them: whose caches are not leftovers.
pub(crate) fn installed(r: &model::Report) -> HashSet<String> {
    r.items.iter().filter(|it| it.kind == model::Kind::Mod).flat_map(|it| std::iter::once(it.local.id.clone()).chain(it.local.provides.iter().map(|(id, _)| id.clone()))).filter(|id| !id.is_empty()).collect()
}

/// The card on «Ещё»: its title and its line.
pub fn tile() -> (String, String) {
    (t!("space-title"), t!("space-tile"))
}

/// The game's own report of a crash, by its name in `crash-reports`: «crash-2026-10-09_10.00.00-client.txt». Whatever else
/// lies there (a folder of reports put aside, a note) is the player's.
fn crash_report(name: &str) -> bool {
    name.starts_with("crash-") && name.ends_with(".txt")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::temp;
    use std::io::Write;

    pub(super) fn file(path: &Path, bytes: usize) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![7u8; bytes]).unwrap();
    }

    /// A made-up game folder: a world with Voxy, Voxy Server Side and Distant Horizons caches (the last one's mod gone),
    /// a screenshot, a map, the Fabric copies and an unknown folder.
    pub(super) fn game(name: &str) -> PathBuf {
        let root = temp(name);
        let w = root.join("saves").join("Дом");
        file(&w.join("level.dat"), 100);
        file(&w.join("dimensions/minecraft/overworld/region/r.0.0.mca"), 4000);
        file(&w.join("dimensions/minecraft/the_nether/region/r.0.0.mca"), 1000);
        file(&w.join("dimensions/minecraft/overworld/data/DistantHorizons.sqlite"), 3000);
        file(&w.join("dimensions/minecraft/overworld/data/raids.dat"), 10);
        file(&w.join("players/data/abc.dat"), 50);
        file(&w.join("voxy/abc/storage/000001.sst"), 2000);
        file(&w.join("voxyworldgenv3/abc/minecraft_overworld.bin"), 30);
        file(&w.join("vss-lod/store.db"), 5000);
        file(&root.join("mods/voxy.jar"), 300);
        file(&root.join("screenshots/a.png"), 70);
        file(&root.join("xaero/world-map/Дом/0_0.zip"), 80);
        file(&root.join(".fabric/processedMods/a.jar"), 90);
        file(&root.join("wover-packs/x.zip"), 20);
        file(&root.join("options.txt"), 5);
        file(&root.join("launcher_log.txt"), 6);
        file(&root.join("logs/latest.log"), 1);
        file(&root.join("logs/2026-11-01-1.log.gz"), 9);
        root
    }

    pub(super) fn job(root: &Path, mods: &[&str], fresh: bool) -> Job {
        // Beside the folder, not in it: the counts compare its size.
        Job { root: root.to_path_buf(), cache: root.with_extension("tsv"), mods: mods.iter().map(|m| m.to_string()).collect(), others: Vec::new(), fresh }
    }

    pub(super) fn part(c: &Counted, what: What) -> &Part {
        c.parts.iter().find(|p| p.what == what).unwrap_or_else(|| panic!("no {what:?} in {:?}", c.parts.iter().map(|p| p.what).collect::<Vec<_>>()))
    }

    /// The second count reads only folders whose time changed; a new file in a known folder is seen, and so is a
    /// file grown in place once the game ran.
    #[test]
    fn counted_again_from_the_cache() {
        let root = game("space-cache");
        let first = count(&job(&root, &[], true));
        assert!(root.with_extension("tsv").is_file());
        let again = count(&job(&root, &[], false));
        assert_eq!(again.total, first.total);
        file(&root.join("mods/new.jar"), 1000);
        let more = count(&job(&root, &[], false));
        assert_eq!(more.total.bytes, first.total.bytes + 1000);
        // Grown in place: the folder's time stays, so only a run of the game (its log written later) makes it seen.
        let region = root.join("saves/Дом/dimensions/minecraft/overworld/region/r.0.0.mca");
        fs::OpenOptions::new().append(true).open(&region).unwrap().write_all(&[1u8; 500]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1100)); // the count's time is in seconds
        fs::OpenOptions::new().append(true).open(root.join("logs/latest.log")).unwrap().write_all(b"x").unwrap();
        let played = count(&job(&root, &[], false));
        assert_eq!(played.total.bytes, more.total.bytes + 500 + 1);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_file(root.with_extension("tsv"));
    }
}
