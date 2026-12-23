//! Every copy the game folder keeps, of all its worlds and of those no longer in the game, for «Место на диске»; and the
//! one way a copy is deleted for good.
//!
//! What is deleted is known by its place and name (`place`) and by what is in it, and is looked at again right before:
//! a zip the player keeps in `backups`, a link, a file changed since it was shown all stay.
//!
//! Simple Backups keeps a full copy and the additions to it in one folder, and writes the next addition into the newest
//! of them (`BackupChainManager.getLatestChain`: the greatest `lastUpdated`). With the newest gone and an older one
//! left, it would add only the latest changes to the old one, and that copy would lack all between. So the newest goes
//! only when no other is left.

use super::copies::{self, Found, Maker};
use super::{mods, nbt};
use crate::apply::Clean;
use crate::game::model::Profile;
use crate::game::{changes, scan};
use crate::share::world_pack::entry_names;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Component, Path, PathBuf};

/// Simple Backups' own file in the folder of a full copy and its additions: the mod knows the folder by it.
const CHAIN: &str = "metadata.json";

/// A copy, and what deleting it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub found: Found,
    pub goes: PathBuf, // the zip; Simple Backups' whole folder
    pub size: u64,     // of all that goes
    pub more: usize,   // Simple Backups: the additions to the full copy
    pub modivi: bool,  // made by Modivi, not by the game
    /// The game was moved to this version right after: with the undo of the move, its world comes back from here.
    pub before: Option<String>,
    chain: Option<bool>, // one of Simple Backups' folders; whether it is the newest of them, which the mod adds to
    time: u64,           // when it last changed
}

impl Kept {
    /// What deletes it.
    pub fn clean(&self) -> Clean {
        Clean::WorldCopy { path: self.goes.clone(), size: self.size, time: self.time, whole: self.found.inside.is_some() }
    }

    /// Whether Simple Backups adds to it.
    pub fn grows(&self) -> bool {
        self.chain == Some(true)
    }
}

/// The copies of one world, the newest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub world: String, // its folder
    pub name: String,  // as the game shows it
    pub here: bool,    // it is in the game
    pub copies: Vec<Kept>,
    sealed: bool, // a folder of Simple Backups that Modivi cannot read is beside: its newest copy never goes
}

impl Group {
    pub fn size(&self) -> u64 {
        self.copies.iter().map(|c| c.size).sum()
    }

    /// The newest copy the world can be put back from.
    pub fn newest(&self) -> Option<&Kept> {
        self.copies.iter().find(|c| c.found.inside.is_some())
    }

    /// Whether `c` may go with the copies `picked`.
    pub fn may_go(&self, c: &Kept, picked: &HashSet<PathBuf>) -> bool {
        !self.stuck(c) && (!c.grows() || self.copies.iter().all(|o| o.chain != Some(false) || picked.contains(&o.goes)))
    }

    /// Adds to `picked` all of its copies that may go, but `keep`.
    pub fn pick(&self, picked: &mut HashSet<PathBuf>, keep: Option<&Kept>) {
        picked.extend(self.copies.iter().filter(|c| keep.is_none_or(|k| k.goes != c.goes)).map(|c| c.goes.clone()));
        self.settle(picked);
    }

    /// Takes out of `picked` what may not go with the rest of it.
    pub fn settle(&self, picked: &mut HashSet<PathBuf>) {
        for c in &self.copies {
            if !self.may_go(c, picked) {
                picked.remove(&c.goes);
            }
        }
    }

    /// Whether `c` cannot go at all: Simple Backups adds to it, and one that Modivi cannot read is left beside.
    pub fn stuck(&self, c: &Kept) -> bool {
        c.grows() && self.sealed
    }

    /// Whether every copy that can go at all is picked, and there is one.
    pub fn all_picked(&self, picked: &HashSet<PathBuf>) -> bool {
        let mut can = self.copies.iter().filter(|c| !self.stuck(c)).peekable();
        can.peek().is_some() && can.all(|c| picked.contains(&c.goes))
    }

    /// The copies picked, in the order they go: the one Simple Backups adds to last, when the others are gone.
    pub fn going<'a>(&'a self, picked: &HashSet<PathBuf>) -> Vec<&'a Kept> {
        let mut out: Vec<&Kept> = self.copies.iter().rev().filter(|c| picked.contains(&c.goes)).collect();
        out.sort_by_key(|c| c.grows());
        out
    }
}

#[cfg(test)]
impl Kept {
    /// One for the tests of what is drawn of it.
    pub(super) fn made(found: Found, before: Option<&str>) -> Kept {
        Kept { goes: found.path.clone(), size: found.size, more: 0, modivi: false, before: before.map(str::to_string), chain: None, time: 0, found }
    }
}

#[cfg(test)]
impl Group {
    pub(super) fn made(world: &str, here: bool, copies: Vec<Kept>) -> Group {
        Group { world: world.into(), name: world.into(), here, copies, sealed: false }
    }
}

/// All the copies there are.
#[derive(Debug, Default, PartialEq)]
pub struct All {
    pub groups: Vec<Group>, // the worlds of the game first, then those it has no more; the biggest first
    pub rest: u64,          // bytes in the same folders that are no copies Modivi can read
}

impl All {
    /// Every copy but the newest one of each world of the game: «Выбрать все, кроме самых новых».
    pub fn extra(&self) -> HashSet<PathBuf> {
        let mut out = HashSet::new();
        self.groups.iter().filter(|g| g.here).for_each(|g| g.pick(&mut out, g.newest()));
        out
    }
}

/// Reads them: in the background, as every zip is opened.
pub fn read(root: &Path) -> All {
    let mut zips: Vec<(PathBuf, Maker)> = Vec::new();
    for (dir, maker) in [("backups", Maker::Game), ("ftbbackups3", Maker::Ftb3)] {
        zips.extend(files_in(&root.join(dir)).map(|p| (p, maker)));
    }
    for world in folders_in(&root.join("backup")) {
        zips.extend(files_in(&world).map(|p| (p, Maker::Textile)));
    }
    let simple = root.join("simplebackups");
    let mut known: BTreeSet<String> = folders_in(&root.join("saves")).map(|d| changes::name(&d)).collect();
    for world in folders_in(&simple) {
        for date in folders_in(&world) {
            if date.join(CHAIN).is_file() {
                known.insert(changes::name(&world)); // the mod's own folder: a broken copy in it is this world's
            }
            zips.push((date.join("full.zip"), Maker::Simple));
        }
    }
    zips.retain(|(p, _)| place(root, if changes::name(p) == "full.zip" { p.parent().unwrap_or(p) } else { p }).is_some());

    // A broken zip says nothing: whose it is, is told by its name or place, once the worlds are known.
    let seen: Vec<_> = zips.into_iter().map(|(p, m)| (peek(&p, m), p, m)).collect();
    known.extend(seen.iter().filter_map(|(peek, ..)| peek.as_ref()?.world.clone()));
    let known: Vec<String> = known.into_iter().collect();
    let moves: Vec<(PathBuf, String)> = changes::batches(root).into_iter().filter_map(|b| b.moved).flat_map(|m| m.copies.into_iter().map(move |c| (c.1, m.to.clone()))).collect();
    let mut now = HashMap::new();
    let mut groups: Vec<Group> = Vec::new();
    for (peek, path, maker) in seen {
        let (worlds, modivi) = match peek {
            Some(Peek { world: Some(w), modivi }) => (vec![w], modivi),
            Some(_) => continue,
            None => (known.clone(), false),
        };
        let Some(found) = copies::look(root, path, maker, &worlds, &mut now) else { continue };
        let goes = if maker == Maker::Simple { found.path.parent().unwrap_or(root).to_path_buf() } else { found.path.clone() };
        let Some((size, time)) = mark(&goes) else { continue };
        let more = if maker == Maker::Simple { files_in(&goes).count().saturating_sub(1) } else { 0 };
        let before = moves.iter().find(|m| found.path.strip_prefix(root).is_ok_and(|p| p == m.0)).map(|m| m.1.clone());
        let world = found.world.clone();
        let kept = Kept { modivi: modivi && found.maker == Maker::Game, found, goes, size, more, before, chain: None, time };
        match groups.iter_mut().find(|g| g.world == world) {
            Some(g) => g.copies.push(kept),
            None => groups.push(Group { name: String::new(), here: root.join("saves").join(&world).join("level.dat").is_file(), world, copies: vec![kept], sealed: false }),
        }
    }
    for g in &mut groups {
        g.copies.sort_by(|a, b| b.found.time.cmp(&a.found.time).then_with(|| a.goes.cmp(&b.goes)));
        let chains = chains(root, &g.world);
        for c in &mut g.copies {
            c.chain = chains.iter().position(|d| *d == c.goes).map(|k| k + 1 == chains.len());
        }
        g.sealed = chains.iter().any(|d| !g.copies.iter().any(|c| c.goes == *d));
        g.name = if g.here { mods::face(&root.join("saves").join(&g.world)).map(|w| w.shown().to_string()) } else { g.newest().and_then(|c| level_name(&c.found)) }.unwrap_or_else(|| g.world.clone());
    }
    groups.sort_by_key(|g| (!g.here, std::cmp::Reverse(g.size())));

    let kept = ["backups", "ftbbackups3", "simplebackups"].into_iter().chain(textile(root).then_some("backup"));
    let there: u64 = kept.map(|d| changes::size_of(&root.join(d)).0).sum();
    All { rest: there.saturating_sub(groups.iter().map(Group::size).sum()), groups }
}

/// Whether `backup` holds Textile Backup's copies: the mod may be gone, and others may have called a folder so.
pub fn textile(root: &Path) -> bool {
    folders_in(&root.join("backup")).any(|w| files_in(&w).any(|p| place(root, &p).is_some()))
}

/// The folders in `dir`, not links to ones elsewhere: nor when `dir` itself is one.
fn folders_in(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let real = fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()).then(|| fs::read_dir(dir).ok()).flatten();
    real.into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path())
}

/// The zips in `dir`, by the same rule.
fn files_in(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let real = fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()).then(|| fs::read_dir(dir).ok()).flatten();
    let files = real.into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_file())).map(|e| e.path());
    files.filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")))
}

/// Whose copy may be at `path`, by the place and the date its name begins with: a zip, or one of Simple Backups' folders.
/// Nothing on the way to it is a link.
fn place(root: &Path, path: &Path) -> Option<Maker> {
    let parts: Vec<&str> = path.strip_prefix(root).ok()?.components().map(|c| if let Component::Normal(n) = c { n.to_str() } else { None }).collect::<Option<_>>()?;
    let zip = |n: &str| n.to_ascii_lowercase().ends_with(".zip");
    let maker = match parts[..] {
        ["backups", f] if zip(f) => Maker::Game,
        ["ftbbackups3", f] if zip(f) => Maker::Ftb3,
        ["backup", _, f] if zip(f) => Maker::Textile,
        ["simplebackups", _, _] => Maker::Simple,
        _ => return None,
    };
    let real = |p: &Path, folder: bool| fs::symlink_metadata(p).is_ok_and(|m| if folder { m.is_dir() } else { m.is_file() });
    let way = path.ancestors().skip(1).take(parts.len() - 1).all(|p| real(p, true));
    (copies::time_in(parts[parts.len() - 1]).is_some() && way && real(path, maker == Maker::Simple)).then_some(maker)
}

/// What a zip says of itself.
struct Peek {
    world: Option<String>, // the one world it holds, where its maker puts it
    modivi: bool,
}

/// Looks into a zip; None when it cannot be read as one.
fn peek(path: &Path, maker: Maker) -> Option<Peek> {
    let mut zip = zip::ZipArchive::new(BufReader::new(File::open(path).ok()?)).ok()?;
    let names = entry_names(&zip);
    // The folder the copy is in is called as the world.
    let folder = |up: usize| path.ancestors().nth(up).map(changes::name);
    let mut worlds: Vec<String> = names
        .iter()
        .filter_map(|n| match (maker, n.split('/').collect::<Vec<_>>()[..].as_ref()) {
            (Maker::Game, [w, "level.dat"]) if *w != "saves" => Some(w.to_string()),
            (Maker::Game | Maker::Ftb3, ["saves", w, "level.dat"]) => Some(w.to_string()),
            (Maker::Simple, [w, "level.dat"]) => folder(2).filter(|f| f == w),
            (Maker::Textile, ["level.dat"]) => folder(1),
            _ => None,
        })
        .collect();
    let world = worlds.pop().filter(|w| worlds.is_empty() && scan::plain_name(w));
    // The first copies Modivi made had no word of it: the game packs a region's file, Modivi puts it in as it is.
    let stored = |zip: &mut zip::ZipArchive<_>| names.iter().position(|n| n.ends_with(".mca")).and_then(|k| zip.by_index_data(k).ok().map(|f| f.compression() == zip::CompressionMethod::Stored));
    let modivi = maker == Maker::Game && (zip.comment() == copies::MADE_BY.as_bytes() || stored(&mut zip) == Some(true));
    Some(Peek { world, modivi })
}

/// How the game shows the world in a copy.
fn level_name(f: &Found) -> Option<String> {
    let mut zip = zip::ZipArchive::new(BufReader::new(File::open(&f.path).ok()?)).ok()?;
    let level = format!("{}level.dat", copies::prefix(f.maker, &f.world));
    let k = entry_names(&zip).iter().position(|n| *n == level)?;
    mods::level_name(&nbt::gunzip(zip.by_index(k).ok()?, copies::LEVEL)?).filter(|n| !n.trim().is_empty())
}

/// How big `path` is, and when it, or the newest file in it, last changed: another one means it is not what was shown.
fn mark(path: &Path) -> Option<(u64, u64)> {
    let m = fs::symlink_metadata(path).ok()?;
    if m.is_file() {
        return Some((m.len(), crate::time::mtime(path)));
    }
    let newest = fs::read_dir(path).ok()?.flatten().map(|e| crate::time::mtime(&e.path())).max().unwrap_or(0);
    Some((changes::size_of(path).0, newest))
}

/// The folders Simple Backups may write the next addition for `world` into, in the order the mod keeps them. It looks for
/// them in the world's folder, or beside it when its `createSubDirs` is off.
fn chains(root: &Path, world: &str) -> Vec<PathBuf> {
    let simple = root.join("simplebackups");
    let mut out: Vec<(i64, PathBuf)> = folders_in(&simple.join(world))
        .chain(folders_in(&simple))
        .filter(|d| d.join(CHAIN).is_file())
        .map(|d| (scan::read_json::<serde_json::Value>(&d.join(CHAIN)).and_then(|j| j["lastUpdated"].as_i64()).unwrap_or(0), d))
        .collect();
    out.sort();
    out.into_iter().map(|c| c.1).collect()
}

/// Deletes a copy for good, when it is still what was shown (`Kept::clean`). Returns how many bytes went.
pub fn remove(root: &Path, p: &Profile, path: &Path, seen: (u64, u64), whole: bool) -> Result<u64, String> {
    let file = changes::name(path);
    // A copy may be being written, or read, by a mod or the game.
    if scan::game_running(root, p) {
        return Err(t!("copies_all-game"));
    }
    if matches!(fs::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound) {
        return Err(t!("copies_all-gone", file = file));
    }
    let Some(maker) = place(root, path) else { return Err(t!("copies_all-odd", file = file)) };
    let zip = if maker == Maker::Simple { path.join("full.zip") } else { path.to_path_buf() };
    if mark(path) != Some(seen) || !zip.is_file() {
        return Err(t!("copies_all-changed", file = file));
    }
    match peek(&zip, maker) {
        Some(Peek { world: None, .. }) => return Err(t!("copies_all-odd", file = file)),
        now if now.is_some() != whole => return Err(t!("copies_all-changed", file = file)),
        _ => {}
    }
    if maker == Maker::Simple {
        let chains = chains(root, &path.parent().map(changes::name).unwrap_or_default());
        if chains.len() > 1 && chains.last().is_some_and(|d| d == path) {
            return Err(t!("copies_all-chain", file = file));
        }
        // Renamed first, which fails while any file in it is held: it goes whole or stays whole.
        let aside = path.with_file_name(format!("{file}{}", copies::PART));
        fs::rename(path, &aside).map_err(|e| changes::busy(&file, &e))?;
        fs::remove_dir_all(&aside).map_err(|e| {
            let _ = fs::rename(&aside, path);
            changes::busy(&file, &e)
        })?;
    } else {
        fs::remove_file(path).map_err(|e| changes::busy(&file, &e))?;
    }
    Ok(seen.0)
}

/// The worlds the undo of move `b` cannot put back, as the game shows them: played since in another version, their copies
/// deleted.
pub fn lost(root: &Path, b: &changes::Batch) -> Vec<String> {
    let Some(m) = &b.moved else { return Vec::new() };
    let moved = b.time as i64 + crate::os::local_offset(b.time);
    let gone = |(world, copy): &(String, PathBuf)| {
        let here = copies::here(root, world);
        let played = here.time > moved && here.version.is_some_and(|v| v != m.from);
        (played && !root.join(copy).is_file()).then(|| mods::face(&root.join("saves").join(world)).map(|w| w.shown().to_string()))?
    };
    m.copies.iter().filter_map(gone).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::{Fix, Job, Shared, run};
    use crate::testkit::names;
    use crate::world::nbt::write::{V, file, gzip};
    use std::io::Write;

    fn level(name: &str, version: &str) -> Vec<u8> {
        gzip(&file(V::C(vec![("Data", V::C(vec![("LevelName", V::S(name)), ("Version", V::C(vec![("Name", V::S(version))]))]))])))
    }

    fn zip_of(root: &Path, path: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut z = zip::ZipWriter::new(File::create(&path).unwrap());
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
        path
    }

    /// A copy of `world` as the game makes one.
    fn copy(root: &Path, day: u32, world: &str) -> PathBuf {
        zip_of(root, &format!("backups/2026-12-{day:02}_10-00-00_{world}.zip"), &[(&format!("{world}/level.dat"), &level(world, "26.3")), (&format!("{world}/region/r.0.0.mca"), &[7; 500])])
    }

    fn save(root: &Path, world: &str) {
        fs::create_dir_all(root.join("saves").join(world)).unwrap();
        fs::write(root.join("saves").join(world).join("level.dat"), level(world, "26.3")).unwrap();
    }

    /// Simple Backups' folder: a full copy and `more` additions. `updated`: when the mod last added to it.
    fn chain(root: &Path, day: u32, world: &str, more: usize, updated: u32) -> PathBuf {
        let dir = root.join(format!("simplebackups/{world}/2026-12-{day:02}_10-00-00"));
        zip_of(&dir, "full.zip", &[(&format!("{world}/level.dat"), &level(world, "26.3"))]);
        for k in 0..more {
            zip_of(&dir, &format!("child-{:04}.zip", k + 1), &[(&format!("{world}/region/r.0.0.mca"), b"later")]);
        }
        fs::write(dir.join(CHAIN), format!(r#"{{"backupType":"MODIFIED_SINCE_LAST","fullBackup":"full.zip","children":[],"lastUpdated":{updated},"format":"ZIP"}}"#)).unwrap();
        dir
    }

    fn picked(paths: &[&PathBuf]) -> HashSet<PathBuf> {
        paths.iter().map(|p| p.to_path_buf()).collect()
    }

    fn drop_it(root: &Path, c: Clean) -> Result<u64, String> {
        let Clean::WorldCopy { path, size, time, whole } = c else { panic!() };
        remove(root, &Profile::default(), &path, (size, time), whole)
    }

    fn of<'a>(all: &'a All, world: &str) -> &'a Group {
        all.groups.iter().find(|g| g.world == world).unwrap_or_else(|| panic!("no {world}"))
    }

    /// Everything the folders hold, by worlds: the game's, a world it has no more, a broken copy; what is no copy, or
    /// one Modivi cannot read, is only counted.
    #[test]
    fn all_the_copies() {
        let root = crate::testkit::game_folder("copies-all");
        save(&root, "Остров");
        crate::world::copies::keep(&root, &Profile::default(), "Остров", &()).unwrap();
        let (old, castle) = (copy(&root, 1, "Остров"), copy(&root, 2, "Замок"));
        // Broken: one of a world known by its other copy, one of nobody known.
        fs::write(root.join("backups/2026-12-03_10-00-00_Замок.zip"), "PK").unwrap();
        fs::write(root.join("backups/2026-12-03_10-00-00_Ничей.zip"), "PK..").unwrap();
        zip_of(&root, "backups/2026-1-5_9-3-7.zip", &[("saves/Остров/level.dat", &level("Остров", "26.2"))]);
        zip_of(&root, "backup/Остров/2026.12.04_10-00-00.zip", &[("level.dat", &level("Остров", "26.3"))]);
        let not = [
            zip_of(&root, "backups/Мир с сайта.zip", &[("Остров/level.dat", &level("Остров", "26.3"))]),
            zip_of(&root, "backups/2026-12-05_10-00-00_photos.zip", &[("a.png", b"png")]),
            zip_of(&root, "backups/2026-12-05_10-00-00_two.zip", &[("A/level.dat", &level("A", "26.3")), ("B/level.dat", &level("B", "26.3"))]),
            zip_of(&root, "backups/Advanced/2026-12-05_10-00-00_full.zip", &[("Остров/level.dat", &level("Остров", "26.3"))]),
        ];
        fs::write(root.join("backups/2026-12-05_10-00-00_Остров.zip.modivi.part"), "PK").unwrap();
        let all = read(&root);
        assert_eq!(all.groups.iter().map(|g| (g.world.as_str(), g.here, g.copies.len())).collect::<Vec<_>>(), [("Остров", true, 4), ("Замок", false, 2)]);
        let island = of(&all, "Остров");
        assert_eq!(island.copies.iter().map(|c| (c.found.maker, c.modivi)).collect::<Vec<_>>(), [(Maker::Game, true), (Maker::Textile, false), (Maker::Game, false), (Maker::Ftb2, false)]);
        assert_eq!(island.copies[2].goes, old);
        let gone = of(&all, "Замок");
        assert_eq!((gone.name.as_str(), gone.copies[0].found.inside.is_none(), gone.newest().map(|c| &c.goes)), ("Замок", true, Some(&castle)), "the newest one is broken");
        assert_eq!(all.rest, not.iter().map(|p| fs::metadata(p).unwrap().len()).sum::<u64>() + 4 + 2, "with the nobody's broken one and the unfinished one");
        let _ = fs::remove_dir_all(&root);
    }

    /// «Выбрать все, кроме самых новых» keeps the newest whole copy of each world, when a newer one is broken too, and
    /// does not touch the worlds the game has no more.
    #[test]
    fn the_quick_pick() {
        let root = crate::testkit::temp("copies-pick");
        save(&root, "W");
        let (a, b, _) = (copy(&root, 1, "W"), copy(&root, 2, "W"), copy(&root, 1, "Gone"));
        let broken = root.join("backups/2026-12-09_10-00-00_W.zip");
        fs::write(&broken, "PK").unwrap();
        let all = read(&root);
        assert_eq!(all.extra(), picked(&[&a, &broken]));
        assert_eq!(of(&all, "W").newest().map(|c| &c.goes), Some(&b));
        // Only a broken one there is: it is not the newest, and goes.
        for p in [&a, &b] {
            fs::remove_file(p).unwrap();
        }
        assert_eq!(read(&root).extra(), picked(&[&broken]));
        let _ = fs::remove_dir_all(&root);
    }

    /// What was picked goes, and nothing else in the same folders.
    #[test]
    fn exactly_the_picked_go() {
        let root = crate::testkit::game_folder("copies-go");
        save(&root, "W");
        let (a, b) = (copy(&root, 1, "W"), copy(&root, 2, "W"));
        for f in ["backups/2026-12-05_10-00-00_W.zip.modivi.part", "backups/notes.txt", "backups/2026-12-05_10-00-00_photos.zip", "backups/2026-12-06_10-00-00_W/keep.txt"] {
            let f = root.join(f);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, "the player's").unwrap();
        }
        let before = names(&root.join("backups"));
        let all = read(&root);
        let g = of(&all, "W");
        let fixes: Vec<Fix> = g.going(&picked(&[&a])).into_iter().map(|c| Fix::Clean(c.clean())).collect();
        let size = fs::metadata(&a).unwrap().len();
        let ran = run(&Job { root: root.clone(), p: Profile::default(), stamp: "s".into(), what: changes::What::Change, fixes }, &Shared::default(), &|_, r| assert!(r.is_ok(), "{r:?}"));
        assert_eq!((ran.failed, ran.freed, ran.changed), (0, size, false));
        assert!(b.is_file() && changes::batches(&root).is_empty(), "for good: no entry in the history");
        let after = names(&root.join("backups"));
        assert_eq!(before.into_iter().filter(|n| !after.contains(n)).collect::<Vec<_>>(), [changes::name(&a)]);
        assert!(root.join("saves/W/level.dat").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    /// Whatever asks for it, only what is a copy by its place, its name and its insides goes.
    #[test]
    fn nothing_but_a_copy_goes() {
        let root = crate::testkit::temp("copies-odd");
        save(&root, "W");
        let l = level("W", "26.3");
        for f in ["backups/W.zip", "backups/sub/2026-12-01_10-00-00_W.zip", "2026-12-01_10-00-00_W.zip", "saves/2026-12-01_10-00-00_W.zip", "backup/2026-12-01_10-00-00_W.zip", "simplebackups/W/2026-12-01_10-00-00.zip"] {
            zip_of(&root, f, &[("W/level.dat", &l)]);
        }
        zip_of(&root, "backups/2026-12-01_10-00-00_photos.zip", &[("a.png", b"png")]);
        fs::create_dir_all(root.join("backups/2026-12-02_10-00-00_W.zip")).unwrap();
        let mut asked = 0;
        let mut todo = vec![root.clone()];
        while let Some(p) = todo.pop() {
            let Some((size, time)) = mark(&p) else { continue };
            assert!(remove(&root, &Profile::default(), &p, (size, time), true).is_err() && p.exists(), "{}", p.display());
            asked += 1;
            todo.extend(fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path()));
        }
        assert!(asked > 15);
        let out = root.join("backups/../saves/2026-12-01_10-00-00_W.zip");
        assert!(remove(&root, &Profile::default(), &out, mark(&out).unwrap(), true).is_err() && out.exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// Between the list and the deletion: the file gone, another in its place, a broken one that got whole, one held by
    /// another program. Each says so, and what is there stays.
    #[test]
    fn changed_since_it_was_shown() {
        let root = crate::testkit::temp("copies-since");
        save(&root, "W");
        let (a, b, c) = (copy(&root, 1, "W"), copy(&root, 2, "W"), root.join("backups/2026-12-03_10-00-00_W.zip"));
        let whole = fs::read(&a).unwrap();
        fs::write(&c, &whole[..whole.len() / 2]).unwrap();
        let all = read(&root);
        let clean = |p: &PathBuf| of(&all, "W").copies.iter().find(|c| c.goes == *p).unwrap().clean();
        fs::remove_file(&a).unwrap();
        assert_eq!(drop_it(&root, clean(&a)), Err(t!("copies_all-gone", file = changes::name(&a))));
        fs::write(&b, "another").unwrap();
        fs::write(&c, &whole).unwrap();
        for p in [&b, &c] {
            assert_eq!(drop_it(&root, clean(p)), Err(t!("copies_all-changed", file = changes::name(p))));
            assert!(p.is_file());
        }
        // Of the same size and time, but whole now: the player was told it was broken.
        let (size, time) = mark(&c).unwrap();
        assert!(remove(&root, &Profile::default(), &c, (size, time), false).is_err() && c.is_file());
        #[cfg(windows)]
        {
            let held = File::open(&c).unwrap(); // Rust shares deleting, others do not
            drop(held);
            use std::os::windows::fs::OpenOptionsExt;
            let held = File::options().read(true).share_mode(1).open(&c).unwrap();
            let said = remove(&root, &Profile::default(), &c, (size, time), true).unwrap_err();
            assert!(said.contains(&changes::name(&c)) && c.is_file(), "{said}");
            drop(held);
        }
        assert_eq!(remove(&root, &Profile::default(), &c, (size, time), true), Ok(size));
        let _ = fs::remove_dir_all(&root);
    }

    /// Links to elsewhere: neither listed nor deleted, and what they lead to stays.
    #[test]
    fn links_stay() {
        let root = crate::testkit::temp("copies-links");
        let (game, far) = (root.join("game"), root.join("far"));
        save(&game, "W");
        copy(&far, 1, "W");
        chain(&far, 1, "W", 0, 1);
        let link = |to: &Path, at: &Path| {
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            #[cfg(windows)]
            return std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).args([at, to].map(|p| p.to_string_lossy().replace('/', "\\"))).output().is_ok_and(|o| o.status.success());
            #[cfg(not(windows))]
            return std::os::unix::fs::symlink(to, at).is_ok();
        };
        assert!(link(&far.join("backups"), &game.join("backups")));
        assert!(link(&far.join("simplebackups/W/2026-12-01_10-00-00"), &game.join("simplebackups/W/2026-12-01_10-00-00")));
        assert_eq!(read(&game).groups, []);
        for p in ["backups/2026-12-01_10-00-00_W.zip", "simplebackups/W/2026-12-01_10-00-00"] {
            let p = game.join(p);
            let seen = mark(&far.join(p.strip_prefix(&game).unwrap())).unwrap();
            assert!(remove(&game, &Profile::default(), &p, seen, true).is_err() && p.exists(), "{}", p.display());
        }
        #[cfg(not(windows))]
        {
            fs::remove_file(game.join("backups")).unwrap();
            assert!(link(&far.join("backups/2026-12-01_10-00-00_W.zip"), &game.join("backups/2026-12-01_10-00-00_W.zip")));
            assert_eq!(read(&game).groups, []);
        }
        assert_eq!((names(&far.join("backups")).len(), far.join("simplebackups/W/2026-12-01_10-00-00/full.zip").is_file()), (1, true));
        let _ = fs::remove_dir_all(&root);
    }

    /// Simple Backups' newest folder never goes while an older one stays: not by itself, not with its world's tick or the
    /// quick pick when one beside cannot be read, not when an older one failed to go.
    #[test]
    fn the_copy_a_mod_adds_to() {
        let root = crate::testkit::temp("copies-chain");
        save(&root, "W");
        // The mod goes by its own time, not by the folder's name.
        let (a, b, c) = (chain(&root, 1, "W", 2, 10), chain(&root, 9, "W", 0, 20), chain(&root, 5, "W", 3, 30));
        let all = read(&root);
        let g = of(&all, "W");
        let by = |p: &PathBuf| g.copies.iter().find(|k| k.goes == *p).unwrap();
        assert_eq!((by(&a).more, by(&c).more, by(&c).size), (2, 3, changes::size_of(&c).0));
        assert_eq!(g.copies.iter().map(Kept::grows).collect::<Vec<_>>(), [false, true, false]);
        assert!(!g.may_go(by(&c), &picked(&[&c, &a])) && g.may_go(by(&c), &picked(&[&a, &b])) && g.may_go(by(&a), &picked(&[])));
        let mut p = picked(&[&a, &c]);
        g.settle(&mut p);
        assert_eq!(p, picked(&[&a]));
        g.pick(&mut p, None);
        assert_eq!(p, picked(&[&a, &b, &c]));
        assert_eq!(g.going(&p).last().map(|k| &k.goes), Some(&c), "the last to go");
        // The quick pick keeps b, the newest by its date: so c stays too.
        assert_eq!(all.extra(), picked(&[&a]));

        assert_eq!(drop_it(&root, by(&c).clean()), Err(t!("copies_all-chain", file = changes::name(&c))));
        drop_it(&root, by(&a).clean()).unwrap();
        assert!(drop_it(&root, by(&c).clean()).is_err() && c.join("full.zip").is_file() && c.join("child-0003.zip").is_file(), "b is still there");
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let held = File::options().read(true).share_mode(1).open(b.join("full.zip")).unwrap();
            assert!(drop_it(&root, by(&b).clean()).is_err() && b.join(CHAIN).is_file() && b.join("full.zip").is_file(), "held: whole as it was");
            drop(held);
        }
        drop_it(&root, by(&b).clean()).unwrap();
        drop_it(&root, by(&c).clean()).unwrap();
        assert_eq!(names(&root.join("simplebackups/W")), [""; 0]);

        // One in a kind Modivi cannot read lies beside.
        let (a, c) = (chain(&root, 1, "W", 0, 10), chain(&root, 5, "W", 0, 30));
        let sbk = root.join("simplebackups/W/2026-12-03_10-00-00");
        fs::create_dir_all(&sbk).unwrap();
        fs::write(sbk.join("full.sbk"), "SBK").unwrap();
        fs::write(sbk.join(CHAIN), r#"{"lastUpdated":20}"#).unwrap();
        let all = read(&root);
        let g = of(&all, "W");
        let mut p = HashSet::new();
        g.pick(&mut p, None);
        assert_eq!((p.clone(), g.all_picked(&p)), (picked(&[&a]), true));
        drop_it(&root, g.copies[1].clean()).unwrap();
        assert!(drop_it(&root, g.copies[0].clean()).is_err() && c.is_dir() && !a.exists());
        // The unread one is the newest: the mod adds to it, the others are free.
        fs::write(sbk.join(CHAIN), r#"{"lastUpdated":40}"#).unwrap();
        let all = read(&root);
        assert!(!of(&all, "W").copies[0].grows());
        drop_it(&root, of(&all, "W").copies[0].clean()).unwrap();
        assert!(sbk.join("full.sbk").is_file() && !c.exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// The game open: refused before the first, and, opened meanwhile, before each next one.
    #[cfg(windows)]
    #[test]
    fn open_in_the_game() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::game_folder("copies-open");
        save(&root, "W");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/a.jar"), "PK").unwrap();
        for day in 1..5 {
            copy(&root, day, "W");
        }
        let all = read(&root);
        let g = of(&all, "W");
        let fixes: Vec<Fix> = g.going(&g.copies.iter().map(|c| c.goes.clone()).collect()).into_iter().map(|c| Fix::Clean(c.clean())).collect();
        let open = || File::options().read(true).share_mode(0).open(root.join("mods/a.jar")).unwrap();
        for (before, left) in [(true, 4), (false, 3)] {
            let held = std::sync::Mutex::new(before.then(open));
            let said = std::sync::Mutex::new(Vec::new());
            let ran = run(&Job { root: root.clone(), p: Profile::default(), stamp: "s".into(), what: changes::What::Change, fixes: fixes.clone() }, &Shared::default(), &|_, r| {
                said.lock().unwrap().push(r);
                held.lock().unwrap().get_or_insert_with(open);
            });
            assert_eq!((names(&root.join("backups")).len(), ran.failed), (left, left), "before the first: {before}");
            let said = said.into_inner().unwrap();
            assert!(said.len() == 4 && said[4 - left..].iter().all(|r| *r == Err(t!("copies_all-game"))), "{said:?}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// A copy the undo of a move leans on is known as such. With it deleted, the undo still takes the game back, and says
    /// which world stays as it is.
    #[test]
    fn a_move_without_its_copy() {
        let root = crate::testkit::game_folder("copies-lost");
        let then = crate::time::now() - 1000;
        save(&root, "Остров");
        crate::world::copies::keep(&root, &Profile::default(), "Остров", &()).unwrap();
        let options = root.join("options.txt");
        fs::write(&options, "old").unwrap();
        changes::write_journal(&root, "move", &[changes::write(&root, &options, "new", "move").unwrap()]);
        let dir = changes::backup_dir(&root).join("move");
        changes::add_move(&dir, &changes::Move { from: "26.3".into(), to: "26.4".into(), copies: copies::as_now(&root) });
        copy(&root, 1, "Остров");
        let all = read(&root);
        assert_eq!(of(&all, "Остров").copies.iter().map(|c| c.before.as_deref()).collect::<Vec<_>>(), [Some("26.4"), None]);

        let b = changes::Batch { time: then, ..changes::batch(&dir).unwrap() };
        fs::write(root.join("saves/Остров/level.dat"), level("Остров", "26.4")).unwrap();
        assert_eq!(lost(&root, &b), [""; 0], "its copy is there");
        drop_it(&root, of(&all, "Остров").copies[0].clean()).unwrap();
        assert_eq!((lost(&root, &b), copies::after_move(&root, &b).len()), (vec!["Остров".to_string()], 0));
        let ran = run(&Job { root: root.clone(), p: Profile::default(), stamp: "undo".into(), what: changes::What::Undo, fixes: vec![Fix::Restore(dir)] }, &Shared::default(), &|_, _| ());
        assert_eq!((ran.failed, fs::read_to_string(&options).unwrap()), (0, "old".into()));
        // Not opened in the new version: nothing is lost.
        fs::write(root.join("saves/Остров/level.dat"), level("Остров", "26.3")).unwrap();
        assert_eq!(lost(&root, &b), [""; 0]);
        let _ = fs::remove_dir_all(&root);
    }
}
