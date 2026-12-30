//! Copies of a world: made as the game makes its own («Создать резервную копию»), found again among the game's and the
//! backup mods' ones, and put back in the world's place.
//!
//! The game's copy (26.3, `LevelStorageAccess.makeWorldBackup`) is `backups/<yyyy-MM-dd_HH-mm-ss>_<world>.zip`, by the
//! clock on the wall, with every file of the world but `session.lock` under `<world>/`. A copy is a zip and never hard
//! links: the game changes its region files in place, and would change such a copy with them.

use crate::apply::{Done, Help, Watch};
use crate::fault::{self, Fault};
use crate::game::model::Profile;
use crate::game::{changes, prefs, scan};
use crate::share::pack::{copy, copy_buf, err};
use crate::share::world_pack::{entry_names, unpack, world_files, world_open};
use crate::world::{mods, nbt};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Seek};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// What a copy is called until it is whole and checked.
pub(super) const PART: &str = ".modivi.part";

/// The comment of a zip Modivi made: by its name and place it is as the game's.
pub(super) const MADE_BY: &str = "Modivi";

/// Textile Backup's own file beside the world's in its zip.
const TEXTILE: &str = "textile_status.data";

/// How often it is looked whether the game was opened meanwhile.
const ASK_EVERY: Duration = if cfg!(test) { Duration::ZERO } else { Duration::from_secs(3) };

/// No level.dat is near this big unpacked.
pub(super) const LEVEL: u64 = 64 << 20;

/// Who made a copy: the game (and Modivi, the same way), or a mod.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    Game,
    Ftb2,
    Ftb3,
    Simple,
    Textile,
}

impl Maker {
    /// The mod's name; none for the game.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Maker::Game => None,
            Maker::Ftb2 => Some("FTB Backups 2"),
            Maker::Ftb3 => Some("FTB Backups 3"),
            Maker::Simple => Some("Simple Backups"),
            Maker::Textile => Some("Textile Backup"),
        }
    }
}

/// A copy of a world on the disk.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub world: String, // the world's folder
    pub path: PathBuf,
    pub maker: Maker,
    pub time: i64, // when it was made, by the clock on the wall, in seconds since 1970
    pub size: u64, // of the zip
    pub inside: Option<Inside>, // none: the file is broken or was not written to its end
}

/// What is in a copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Inside {
    pub version: Option<String>, // the game's, as the world keeps it
    pub unpacked: u64,           // how much room the world takes out of the zip
    pub same: bool,              // the world is still as it was then: another copy would hold the same
}

/// The copies of `worlds` (their folders), the newest first.
pub fn list(root: &Path, worlds: &[String]) -> Vec<Found> {
    let mut zips: Vec<(PathBuf, Maker)> = Vec::new();
    zips.extend(zips_in(&root.join("backups")).map(|p| (p, Maker::Game)));
    zips.extend(zips_in(&root.join("ftbbackups3")).map(|p| (p, Maker::Ftb3)));
    for world in worlds {
        zips.extend(zips_in(&root.join("backup").join(world)).map(|p| (p, Maker::Textile)));
        // The other zips there hold only the files changed since the full one.
        let dates = fs::read_dir(root.join("simplebackups").join(world)).into_iter().flatten().flatten();
        zips.extend(dates.map(|e| e.path().join("full.zip")).filter(|p| p.is_file()).map(|p| (p, Maker::Simple)));
    }
    let mut now = HashMap::new(); // the worlds' files, for those that have copies
    let mut out: Vec<Found> = zips.into_iter().filter_map(|(path, maker)| look(root, path, maker, worlds, &mut now)).collect();
    out.sort_by(|a, b| b.time.cmp(&a.time).then_with(|| a.path.cmp(&b.path)));
    out
}

fn zips_in(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let files = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    files.filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) && p.is_file())
}

type Files = Vec<(String, PathBuf, u64)>;

/// The copy in zip `path`, when it is of one of `worlds`.
pub(super) fn look(root: &Path, path: PathBuf, maker: Maker, worlds: &[String], now: &mut HashMap<String, Option<Files>>) -> Option<Found> {
    let size = fs::metadata(&path).ok()?.len();
    let dated = if maker == Maker::Simple { path.parent()? } else { &path };
    let time = time_in(&changes::name(dated)).unwrap_or_else(|| {
        let at = crate::time::mtime(&path);
        at as i64 + crate::os::local_offset(at)
    });
    let Ok(mut zip) = File::open(&path).map_err(zip::result::ZipError::from).and_then(|f| zip::ZipArchive::new(BufReader::new(f))) else {
        // It cannot say whose it is: its place or its name does.
        let world = worlds.iter().find(|w| match maker {
            Maker::Game => named_for(&changes::name(&path), w),
            Maker::Simple | Maker::Textile => path.starts_with(root.join(if maker == Maker::Simple { "simplebackups" } else { "backup" }).join(w)),
            Maker::Ftb2 | Maker::Ftb3 => false,
        })?;
        return Some(Found { world: world.clone(), path, maker, time, size, inside: None });
    };
    let names = entry_names(&zip);
    let (world, maker) = world_in(&names, maker, worlds)?;
    let prefix = prefix(maker, &world);
    let mut files = HashMap::new();
    let mut unpacked = 0;
    for (k, rest) in names.iter().enumerate().filter_map(|(k, n)| Some((k, n.strip_prefix(&prefix)?))) {
        if let Ok(f) = zip.by_index_data(k) {
            unpacked += f.size();
            files.insert(rest, (k, f.size(), f.crc32()));
        }
    }
    let (level, _, crc) = *files.get("level.dat")?;
    let version = zip.by_index(level).ok().and_then(|f| nbt::gunzip(f, LEVEL)).and_then(|b| version_in(&b));
    // The game writes level.dat anew every time it is played; what Modivi itself takes out of a world (its trimming)
    // shows in the other files' sizes.
    let here = now.entry(world.clone()).or_insert_with(|| world_files(&root.join("saves").join(&world)).ok());
    let same = here.as_ref().is_some_and(|here| {
        !here.is_empty()
            && here.iter().all(|(rel, _, size)| files.get(rel.as_str()).is_some_and(|f| f.1 == *size))
            && fs::read(root.join("saves").join(&world).join("level.dat")).is_ok_and(|b| {
                let mut sum = flate2::Crc::new();
                sum.update(&b);
                sum.sum() == crc
            })
    });
    Some(Found { world, path, maker, time, size, inside: Some(Inside { version, unpacked, same }) })
}

/// Which of `worlds` a zip holds, by where its level.dat lies, and who made it: in `backups` both the game and FTB
/// Backups 2 keep theirs.
fn world_in(names: &[String], maker: Maker, worlds: &[String]) -> Option<(String, Maker)> {
    let makers: &[Maker] = if maker == Maker::Game { &[Maker::Game, Maker::Ftb2] } else { std::slice::from_ref(&maker) };
    let levels: Vec<&str> = names.iter().map(String::as_str).filter(|n| n.ends_with("level.dat")).collect();
    makers.iter().find_map(|&m| {
        let world = worlds.iter().find(|w| levels.contains(&format!("{}level.dat", prefix(m, w)).as_str()))?;
        Some((world.clone(), m))
    })
}

/// Where the world's files are inside a copy.
pub(super) fn prefix(maker: Maker, world: &str) -> String {
    match maker {
        Maker::Game | Maker::Simple => format!("{world}/"),
        Maker::Ftb2 | Maker::Ftb3 => format!("saves/{world}/"),
        Maker::Textile => String::new(),
    }
}

/// The game's version that wrote a level.dat (unpacked).
fn version_in(level: &[u8]) -> Option<String> {
    Some(nbt::read(level)?.get("Data")?.get("Version")?.get("Name")?.text()?.into_owned())
}

/// A world as it is now, for a copy and beside one.
#[derive(Debug, PartialEq)]
pub struct Here {
    pub version: Option<String>, // the game's it was last played in
    pub time: i64,               // when it was last saved, as `Found::time`
    pub size: Result<u64, String>, // of its files that go into a copy, or why it cannot be copied
}

pub fn here(root: &Path, world: &str) -> Here {
    let dir = root.join("saves").join(world);
    let level = dir.join("level.dat");
    let at = crate::time::mtime(&level);
    Here {
        version: nbt::gunzip_file(&level, LEVEL).and_then(|b| version_in(&b)),
        time: at as i64 + crate::os::local_offset(at),
        size: world_files(&dir).map(|f| f.iter().map(|f| f.2).sum()),
    }
}

/// A world in a question about several of them.
#[derive(Debug, PartialEq)]
pub struct Save {
    pub world: mods::World,
    pub here: Here,
    /// Before the game moves: a copy that holds the world as it is now. When the move is undone: as it was then.
    pub copy: Option<Found>,
}

/// The worlds of the game as the game shows them, the last played first.
pub fn faces(root: &Path) -> Vec<mods::World> {
    let mut worlds: Vec<mods::World> = fs::read_dir(root.join("saves")).into_iter().flatten().flatten().filter_map(|e| mods::face(&e.path())).collect();
    worlds.sort_by(|a, b| b.played.cmp(&a.played).then_with(|| a.name.cmp(&b.name)));
    worlds
}

/// The worlds of the game for the question before it moves to another version.
pub fn before_move(root: &Path) -> Vec<Save> {
    before_change(root, faces(root))
}

/// Check sizes and existing copies only for worlds offered in this question.
pub fn before_change(root: &Path, worlds: Vec<mods::World>) -> Vec<Save> {
    let names: Vec<String> = worlds.iter().map(|w| w.name.clone()).collect();
    let mut copies = current(root, &names);
    let save = |world: mods::World| Save { here: here(root, &world.name), copy: copies.iter().position(|f| f.world == world.name).map(|k| copies.remove(k)), world };
    worlds.into_iter().map(save).collect()
}

fn current(root: &Path, names: &[String]) -> Vec<Found> {
    list(root, names).into_iter().filter(|f| f.inside.as_ref().is_some_and(|i| i.same)).collect()
}

/// The worlds as they are now in their copies, for the undo of the move just made (`changes::Move`): each with
/// its copy's place in the game folder.
pub fn as_now(root: &Path) -> Vec<(String, PathBuf)> {
    copies_of(root, &faces(root).into_iter().map(|w| w.name).collect::<Vec<_>>())
}

/// Tie current copies to the mods actually removed (or to the change undone that brought them), even after a partial retry.
pub fn record_removal(root: &Path, batch: &Path, removal: Vec<(PathBuf, Vec<String>)>, went: &[crate::apply::Fix]) {
    use crate::apply::Fix;
    let left = |p: &Path| went.iter().any(|f| matches!(f, Fix::Backup(q) | Fix::Disable(q) | Fix::Restore(q) if q == p));
    let mut names: Vec<_> = removal.into_iter().filter(|(p, _)| left(p)).flat_map(|(_, w)| w).collect();
    if !names.is_empty() {
        names.sort();
        names.dedup();
        changes::add_removal(batch, &copies_of(root, &names));
    }
}

fn copies_of(root: &Path, names: &[String]) -> Vec<(String, PathBuf)> {
    let copies = current(root, names);
    names.iter().filter_map(|name| {
        let copy = copies.iter().find(|c| c.world == *name)?;
        Some((name.clone(), copy.path.strip_prefix(root).ok()?.to_path_buf()))
    }).collect()
}

pub(super) fn played_since(here: &Here, b: &changes::Batch) -> bool {
    here.time > b.time as i64 + crate::os::local_offset(b.time)
        && b.moved.as_ref().is_none_or(|m| here.version.as_ref().is_some_and(|v| *v != m.from))
}

/// Worlds played since the change. For a move, only those played in a different version.
pub fn after_move(root: &Path, b: &changes::Batch) -> Vec<Save> {
    let save = |(name, path): &(String, PathBuf)| {
        let (here, path) = (here(root, name), root.join(path));
        if !played_since(&here, b) {
            return None;
        }
        let maker = maker_at(root, &path);
        let copy = look(root, path, maker, std::slice::from_ref(name), &mut HashMap::new()).filter(|f| f.inside.is_some())?;
        Some(Save { world: mods::face(&root.join("saves").join(name))?, here, copy: Some(copy) })
    };
    let mut out: Vec<Save> = b.world_copies().iter().filter_map(save).collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.here.time));
    out
}

/// The date and time a copy's name begins with: "2026-12-20_14-20-11_Остров.zip", FTB Backups' "2026-1-5_9-3-7.zip",
/// Textile Backup's "2026.12.20_14-20-11#comment.zip".
pub(super) fn time_in(name: &str) -> Option<i64> {
    let mut rest = name;
    let mut n = [0i64; 6];
    for (i, v) in n.iter_mut().enumerate() {
        if i > 0 {
            rest = rest.strip_prefix(['-', '_', '.', ' '])?;
        }
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        *v = rest[..end].parse().ok()?;
        rest = &rest[end..];
    }
    let [y, mo, d, h, mi, s] = n;
    let fits = (1970..=9999).contains(&y) && h < 24 && mi < 60 && s < 60;
    fits.then(|| crate::time::secs_of(&format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")))?
}

/// A world's folder as the game puts it into its copy's name (`FileUtil.findAvailableName`), short enough for any system
/// to take the whole name.
fn in_name(world: &str) -> String {
    let mut name = world.replace(['.', '"'], "_");
    let end = (0..=name.len().min(200)).rev().find(|&i| name.is_char_boundary(i)).unwrap_or(0);
    name.truncate(end);
    name
}

/// Is this the name of the game's copy of `world`: "<time>_<world>.zip", or "<time>_<world> (1).zip"?
fn named_for(file: &str, world: &str) -> bool {
    let Some(rest) = file.get(20..).and_then(|r| r.strip_suffix(".zip")) else { return false };
    let more = rest.strip_prefix(&in_name(world)).and_then(|r| r.strip_prefix(" (").and_then(|r| r.strip_suffix(')')).or(r.is_empty().then_some("1")));
    time_in(file).is_some() && more.is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
}

/// Why a copy was not made or not put back, and what would help.
#[derive(Debug)]
struct No {
    why: String,
    help: Help,
}

impl From<String> for No {
    fn from(why: String) -> No {
        No { help: if fault::of_text(&why) == Some(Fault::Full) { Help::Space } else { Help::Retry }, why }
    }
}

/// Refuses when `free` bytes will not hold `need`; when the system did not say how many are free, the disk itself will.
fn fits(free: Option<u64>, need: u64) -> Result<(), No> {
    match lack(free, need) {
        Some(lack) => Err(No { why: t!("copies-no-room", lack = crate::ui::size_text(lack)), help: Help::Space }),
        None => Ok(()),
    }
}

/// How much is lacking for `need` bytes when `free` are.
pub fn lack(free: Option<u64>, need: u64) -> Option<u64> {
    free.and_then(|free| need.checked_sub(free)).filter(|&lack| lack > 0)
}

/// Tells the window that a world's copy did not go, unless the player stopped it.
fn told<T>(watch: &dyn Watch, world: &str, name: &str, result: Result<T, No>) -> Result<T, String> {
    result.map_err(|no| {
        if !watch.stopped() {
            watch.failed(world, name, &fault::told(&no.why), no.help);
        }
        no.why
    })
}

/// A world's name, as the game's list shows it.
fn shown(dir: &Path) -> String {
    mods::face(dir).map_or_else(|| changes::name(dir), |w| w.shown().to_string())
}

/// Tells the window how much there will be to copy, before the first of the copies begins.
pub fn expect(root: &Path, worlds: &[&str], watch: &dyn Watch) {
    for world in worlds {
        let dir = root.join("saves").join(world);
        let size = world_files(&dir).map_or(0, |f| f.iter().map(|f| f.2).sum());
        watch.coming(world, &shown(&dir), 0, size);
    }
}

/// `make` for the queue.
pub fn keep(root: &Path, p: &Profile, world: &str, watch: &dyn Watch) -> Result<Done, String> {
    let name = shown(&root.join("saves").join(world));
    told(watch, world, &name, make(root, p, world, &name, watch))?;
    Ok(Done { log: t!("copies-made", world = name), steps: Vec::new(), freed: 0 })
}

/// Whether the game is open: while it is, its worlds are neither copied nor put back. Windows shows a lock on the world
/// itself, but not the game at its menu or in another world, which could open this one any moment: that one is known by
/// its jar (`game_running`), and asking who holds it may take half a second.
struct Game<'a> {
    root: &'a Path,
    p: &'a Profile,
    world: &'a Path,
    asked: Instant,
}

impl Game<'_> {
    fn closed(&mut self) -> Result<(), String> {
        let open = scan::game_running(self.root, self.p) || cfg!(windows) && world_open(self.world);
        self.asked = Instant::now();
        if open { Err(t!("copies-game-open")) } else { Ok(()) }
    }

    /// The same while a world's files go by: asked every few seconds.
    fn still_closed(&mut self) -> Result<(), String> {
        if self.asked.elapsed() < ASK_EVERY { Ok(()) } else { self.closed() }
    }
}

/// Makes a copy of `world` in `backups`, as the game does. It has its real name only when it is whole: written to the
/// disk, read back and checked, and the world did not change meanwhile. Broken off, it leaves nothing.
fn make(root: &Path, p: &Profile, world: &str, name: &str, watch: &dyn Watch) -> Result<PathBuf, No> {
    let from = root.join("saves").join(world);
    let mut game = Game { root, p, world: &from, asked: Instant::now() };
    game.closed()?;
    if !from.join("level.dat").is_file() {
        return Err(t!("world_share-gone").into());
    }
    let files = world_files(&from)?;
    let dir = root.join("backups");
    fs::create_dir_all(&dir).map_err(err)?;
    sweep(&dir);
    fits(crate::os::free_space(&dir), files.iter().map(|f| f.2).sum())?;
    let now = crate::time::now();
    let [y, mo, d, h, mi, s] = crate::time::civil(now as i64 + crate::os::local_offset(now));
    let stem = format!("{y:04}-{mo:02}-{d:02}_{h:02}-{mi:02}-{s:02}_{}", in_name(world));
    let path = (0u32..).map(|n| dir.join(if n == 0 { format!("{stem}.zip") } else { format!("{stem} ({n}).zip") })).find(|p| !p.exists()).unwrap();
    let part = dir.join(format!("{}{PART}", changes::name(&path)));
    let made = write(&part, (world, name), &from, &files, &mut game, watch).and_then(|()| fs::rename(&part, &path).map_err(err));
    if let Err(e) = made {
        let _ = fs::remove_file(&part);
        return Err(e.into());
    }
    Ok(path)
}

/// Writes the copy into `part` and checks it.
fn write(part: &Path, (world, name): (&str, &str), from: &Path, files: &Files, game: &mut Game, watch: &dyn Watch) -> Result<(), String> {
    let times = || files.iter().map(|f| fs::metadata(&f.1).and_then(|m| m.modified()).ok()).collect::<Vec<_>>();
    let before = times();
    let size: u64 = files.iter().map(|f| f.2).sum();
    let mut done = 0;
    // Every byte goes twice: into the copy, and through the check, which takes about a tenth of the time.
    let mut step = |n: u64| {
        if watch.stopped() {
            return Err(String::new());
        }
        game.still_closed()?;
        done += n;
        watch.coming(world, name, (done / 10).min(size), size);
        Ok(())
    };
    let file = File::options().read(true).write(true).create_new(true).open(part).map_err(err)?;
    file.try_lock().map_err(err)?; // until it is whole: `sweep` of another Modivi leaves it alone
    let mut zip = zip::ZipWriter::new(BufWriter::with_capacity(1 << 20, file));
    zip.set_comment(MADE_BY).map_err(err)?;
    let plain = zip::write::SimpleFileOptions::default();
    let mut buf = copy_buf();
    for (rel, at, size) in files {
        // A region's chunks are packed already: put in as they are, a world goes four times as fast as through the
        // quickest packing, for a quarter more room (1.5 GB: 3.4 s against 15).
        let how = if rel.ends_with(".mca") { plain.compression_method(zip::CompressionMethod::Stored) } else { plain.compression_level(Some(1)) };
        zip.start_file(format!("{world}/{rel}"), how.large_file(*size >= u32::MAX as u64)).map_err(err)?;
        copy(&mut File::open(at).map_err(err)?, &mut zip, &mut buf, &mut |n| step(n * 9))?;
    }
    let mut file = zip.finish().map_err(err)?.into_inner().map_err(err)?;
    file.sync_all().map_err(err)?;
    file.rewind().map_err(err)?;
    let mut zip = zip::ZipArchive::new(BufReader::new(file)).map_err(crate::fault::zip)?;
    for (rel, _, size) in files {
        let mut f = zip.by_name(&format!("{world}/{rel}")).map_err(crate::fault::zip)?;
        if f.size() != *size {
            return Err(t!("copies-changed"));
        }
        copy(&mut f, &mut std::io::sink(), &mut buf, &mut step)?; // its end is an error when the sum does not match
    }
    game.closed()?;
    if times() != before || world_files(from)? != *files {
        return Err(t!("copies-changed"));
    }
    Ok(())
}

/// Takes away what a copy broken off with Modivi itself (switched off, killed) left. One being written is locked.
fn sweep(dir: &Path) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().ends_with(PART) && File::options().write(true).open(e.path()).is_ok_and(|f| f.try_lock().is_ok()) {
            let _ = fs::remove_file(e.path());
        }
    }
}

/// Puts `world` back from its copy `path`. The copy is unpacked beside first, so a broken one changes nothing; then the
/// world as it is now goes whole into the backup, and the one from the copy into its place: one step, which its undo
/// takes back. Programs in the copy stay out (`unpack`): the zip may have come from anyone.
pub fn put_back(root: &Path, p: &Profile, path: &Path, world: &str, stamp: &str, watch: &dyn Watch) -> Result<Done, String> {
    let name = shown(&root.join("saves").join(world));
    told(watch, world, &name, back(root, p, path, (world, &name), stamp, watch))
}

fn back(root: &Path, p: &Profile, path: &Path, (world, name): (&str, &str), stamp: &str, watch: &dyn Watch) -> Result<Done, No> {
    let to = root.join("saves").join(world);
    if !scan::plain_name(world) {
        return Err(t!("world_share-odd").into());
    }
    let mut game = Game { root, p, world: &to, asked: Instant::now() };
    game.closed()?;
    let maker = maker_at(root, path);
    let mut zip = zip::ZipArchive::new(BufReader::new(File::open(path).map_err(err)?)).map_err(crate::fault::zip)?;
    let names = entry_names(&zip);
    let (_, maker) = world_in(&names, maker, &[world.to_string()]).ok_or_else(|| t!("world_share-odd"))?;
    let prefix = prefix(maker, world);
    let size: u64 = (0..names.len()).filter(|&k| names[k].starts_with(&prefix)).filter_map(|k| zip.by_index_data(k).ok()).map(|f| f.size()).sum();
    let home = prefs::home(root).join("unpacking");
    let tmp = home.join(world);
    let _ = fs::remove_dir_all(&tmp);
    let ready: Result<_, No> = (|| {
        fs::create_dir_all(&home).map_err(err)?;
        fits(crate::os::free_space(&home), size)?;
        let mut done = 0;
        let skipped = unpack(&mut zip, &prefix, &tmp, &mut |n| {
            if watch.stopped() {
                return Err(String::new());
            }
            game.still_closed()?;
            done += n;
            watch.coming(world, name, done, size);
            Ok(())
        })?;
        if maker == Maker::Textile {
            let _ = fs::remove_file(tmp.join(TEXTILE));
        }
        nbt::gunzip_file(&tmp.join("level.dat"), LEVEL).ok_or_else(|| t!("world_share-odd"))?;
        game.closed()?;
        Ok((swap(root, &tmp, &to, world, stamp)?, skipped))
    })();
    let _ = fs::remove_dir_all(&tmp);
    let _ = fs::remove_dir(&home);
    let (step, skipped) = ready?;
    let log = if skipped > 0 { t!("copies-back-skipped", world = name, n = skipped) } else { t!("copies-back", world = name) };
    Ok(Done { log, steps: vec![step], freed: 0 })
}

/// The unpacked world `tmp` in the place of the one at `to`, which goes into the backup; when it cannot go there, the one
/// that was there comes back.
fn swap(root: &Path, tmp: &Path, to: &Path, world: &str, stamp: &str) -> Result<changes::Undo, String> {
    let step = changes::Undo { dir: "saves".into(), old: to.exists().then(|| world.to_string()), new: Some(world.to_string()), ..Default::default() };
    crate::game::doing::intend(root, stamp, [step.clone()])?;
    if step.old.is_some() {
        changes::put_away(root, root, to, stamp)?;
    }
    let saves = to.parent().unwrap_or(root);
    if let Err(e) = fs::create_dir_all(saves).and_then(|()| changes::move_whole(tmp, to)) {
        if step.old.is_some() {
            changes::move_whole(&changes::backup_dir(root).join(stamp).join("saves").join(world), to).map_err(|e| changes::busy(world, &e))?;
        }
        return Err(changes::busy(world, &e));
    }
    Ok(step)
}

/// Whose copies are kept where `path` is.
fn maker_at(root: &Path, path: &Path) -> Maker {
    let kept = [("ftbbackups3", Maker::Ftb3), ("simplebackups", Maker::Simple), ("backup", Maker::Textile)];
    kept.into_iter().find(|(dir, _)| path.starts_with(root.join(dir))).map_or(Maker::Game, |(_, m)| m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file, gzip};
    use std::io::Write;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    fn make(root: &Path, p: &Profile, world: &str, watch: &dyn Watch) -> Result<PathBuf, String> {
        super::make(root, p, world, world, watch).map_err(|no| no.why)
    }

    /// Watches a copy: runs `each` with the bytes done so far, and stops it when that says so.
    struct Eyes<F: Fn(u64) -> bool + Send + Sync>(F, AtomicU64);

    impl<F: Fn(u64) -> bool + Send + Sync> Watch for Eyes<F> {
        fn coming(&self, _: &str, _: &str, got: u64, _: u64) {
            self.1.store(got, Relaxed);
        }
        fn stopped(&self) -> bool {
            (self.0)(self.1.load(Relaxed))
        }
    }

    fn eyes(each: impl Fn(u64) -> bool + Send + Sync) -> impl Watch {
        Eyes(each, AtomicU64::new(0))
    }

    /// A game with no jar of its own to hold: seen open by its mods.
    fn game() -> Profile {
        Profile::default()
    }

    fn level(version: &str, played: i64) -> Vec<u8> {
        gzip(&file(V::C(vec![("Data", V::C(vec![("LastPlayed", V::L(played)), ("Version", V::C(vec![("Name", V::S(version))]))]))])))
    }

    /// A made-up world: its level.dat, a lock, two regions with empty room in them.
    fn world(root: &Path, name: &str) -> PathBuf {
        let w = root.join("saves").join(name);
        for d in ["region", "data", "datapacks"] {
            fs::create_dir_all(w.join(d)).unwrap();
        }
        fs::write(w.join("level.dat"), level("26.3", 1)).unwrap();
        fs::write(w.join("session.lock"), "\u{2603}").unwrap();
        for (n, seed) in [("r.0.0.mca", 7u32), ("r.-1.0.mca", 11)] {
            let mut b: Vec<u8> = (0..700_000u32).map(|i| (i.wrapping_mul(seed).wrapping_mul(2_654_435_761) >> 24) as u8).collect();
            b.resize(1 << 20, 0);
            fs::write(w.join("region").join(n), b).unwrap();
        }
        fs::write(w.join("data/имя с пробелом.dat"), "x").unwrap();
        fs::write(w.join("empty.txt"), "").unwrap();
        w
    }

    /// Everything in a world's folder but the lock, to compare.
    fn all(w: &Path) -> Vec<(String, Vec<u8>)> {
        world_files(w).unwrap().into_iter().map(|(rel, at, _)| (rel, fs::read(at).unwrap())).collect()
    }

    fn names(root: &Path, dir: &str) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(root.join(dir)).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    fn zip_of(path: &Path, files: &[(&str, &[u8])]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut z = zip::ZipWriter::new(File::create(path).unwrap());
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    }

    fn one(name: &str) -> Vec<String> {
        vec![name.to_string()]
    }

    #[test]
    fn names_of_copies() {
        let at = |s: &str| crate::time::secs_of(s);
        assert_eq!(time_in("2026-12-20_14-20-11_Остров 2.zip"), at("2026-12-20 14:20:11"));
        assert_eq!(time_in("2026-1-5_9-3-7.zip"), at("2026-01-05 09:03:07"), "FTB Backups 2 writes no zeros");
        assert_eq!(time_in("2026-12-20-14-20-11.zip"), at("2026-12-20 14:20:11"), "FTB Backups 3");
        assert_eq!(time_in("2026.12.20_14-20-11#before the End.zip"), at("2026-12-20 14:20:11"), "Textile Backup");
        for odd in ["", "Остров.zip", "2026-12-20.zip", "2026-13-20_14-20-11.zip", "2026-12-20_24-20-11.zip", "99999999999999999999-1-1_1-1-1.zip"] {
            assert_eq!(time_in(odd), None, "{odd}");
        }
        assert_eq!(in_name("v1.2 \"дом\""), "v1_2 _дом_");
        assert!(in_name(&"Ы".repeat(150)).len() <= 200);
        assert!(named_for("2026-12-20_14-20-11_v1_2.zip", "v1.2") && named_for("2026-12-20_14-20-11_Остров (3).zip", "Остров"));
        for no in ["2026-12-20_14-20-11_Остров 2.zip", "2026-12-20_14-20-11_Остр.zip", "Остров.zip", "2026-12-20_14-20-11_Остров ().zip", "2026-12-20_14-20-11_Остров (a).zip"] {
            assert!(!named_for(no, "Остров"), "{no}");
        }
    }

    #[test]
    fn room_for_a_copy() {
        assert!(fits(Some(10), 10).is_ok() && fits(None, u64::MAX).is_ok());
        let no = fits(Some(1 << 30), 3 << 30).unwrap_err();
        assert_eq!((no.why, no.help), (t!("copies-no-room", lack = crate::ui::size_text(2 << 30)), Help::Space));
    }

    /// The whole way: a copy as the game makes it, found with its version, the world played on, put back as it was,
    /// and that undone, and done again.
    #[test]
    fn there_and_back() {
        let root = crate::testkit::temp("copy-round");
        for name in ["Мой мир v1.2 (дом)", "ワールド 世界"] {
            let w = world(&root, name);
            let was = all(&w);
            let seen = Mutex::new(Vec::new());
            struct Told<'a>(&'a Mutex<Vec<(u64, u64)>>);
            impl Watch for Told<'_> {
                fn coming(&self, _: &str, _: &str, got: u64, size: u64) {
                    self.0.lock().unwrap().push((got, size));
                }
            }
            let copy = make(&root, &game(), name, &Told(&seen)).unwrap();
            let seen = seen.into_inner().unwrap();
            assert!(seen.windows(2).all(|p| p[0].0 <= p[1].0) && seen.last().is_some_and(|l| l.0 == l.1), "it goes up to the whole");
            // As the game's own: its name, the world's folder inside, no lock.
            assert!(named_for(&changes::name(&copy), name) && copy.parent() == Some(&root.join("backups")));
            let zip = zip::ZipArchive::new(BufReader::new(File::open(&copy).unwrap())).unwrap();
            let mut inside = entry_names(&zip);
            inside.sort();
            assert_eq!(inside, was.iter().map(|f| format!("{name}/{}", f.0)).collect::<Vec<_>>());
            assert!(!inside.iter().any(|n| n.ends_with("session.lock")));
            drop(zip);

            let found = list(&root, &one(name));
            assert_eq!(found.len(), 1);
            let inside = found[0].inside.as_ref().unwrap();
            assert_eq!((found[0].maker, inside.version.as_deref(), inside.same), (Maker::Game, Some("26.3"), true));
            assert_eq!(inside.unpacked, was.iter().map(|f| f.1.len() as u64).sum::<u64>());
            let now = crate::time::now();
            assert!((now as i64 + crate::os::local_offset(now) - found[0].time).abs() < 120, "by the clock on the wall");

            // Played on in a newer version: another level.dat, a new region, an old one gone.
            fs::write(w.join("level.dat"), level("26.4", 2)).unwrap();
            fs::write(w.join("region/r.5.5.mca"), "new").unwrap();
            fs::remove_file(w.join("region/r.0.0.mca")).unwrap();
            let later = all(&w);
            let here = here(&root, name);
            assert_eq!((here.version.as_deref(), here.size), (Some("26.4"), Ok(later.iter().map(|f| f.1.len() as u64).sum())));
            assert!(!list(&root, &one(name))[0].inside.as_ref().unwrap().same);

            let back = put_back(&root, &game(), &copy, name, "back", &()).unwrap();
            assert_eq!((all(&w), back.log), (was.clone(), t!("copies-back", world = name)));
            assert_eq!(all(&changes::backup_dir(&root).join("back/saves").join(name)), later, "the present world is whole in the backup");
            assert!(copy.is_file() && !prefs::home(&root).join("unpacking").exists());
            changes::write_journal(&root, "back", &back.steps);
            let undone = changes::restore(&root, &changes::backup_dir(&root).join("back"), "undo").unwrap();
            assert_eq!(all(&w), later);
            changes::write_journal(&root, "undo", &undone);
            changes::restore(&root, &changes::backup_dir(&root).join("undo"), "redo").unwrap();
            assert_eq!(all(&w), was);
            fs::remove_dir_all(changes::backup_dir(&root)).unwrap();
        }
        // Two in one second get names of their own.
        let (a, b) = (make(&root, &game(), "ワールド 世界", &()).unwrap(), make(&root, &game(), "ワールド 世界", &()).unwrap());
        assert!(a != b && a.is_file() && b.is_file());
        assert_eq!(list(&root, &one("ワールド 世界")).len(), 3);
        // The world was deleted: it comes back too, and the undo takes it away again.
        let w = root.join("saves/ワールド 世界");
        fs::remove_dir_all(&w).unwrap();
        let back = put_back(&root, &game(), &a, "ワールド 世界", "gone", &()).unwrap();
        assert!(w.join("level.dat").is_file());
        changes::write_journal(&root, "gone", &back.steps);
        changes::restore(&root, &changes::backup_dir(&root).join("gone"), "gone-undo").unwrap();
        assert!(!w.exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// The game moved to a newer version, one world was opened there: the undo of the move offers that one back, goes
    /// with it as one entry of the history, and is undone as one. When the undo of the move does not go, the worlds stay.
    #[test]
    fn worlds_come_back_with_the_move() {
        use crate::apply::{Fix, Job, Shared, run};
        let root = crate::testkit::game_folder("copy-move");
        let then = crate::time::now() - 1000;
        let at = |w: &str, t: u64| File::options().write(true).open(root.join("saves").join(w).join("level.dat")).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_secs(t)).unwrap();
        for w in ["Остров", "Не открывал", "Без копии"] {
            world(&root, w);
            at(w, then - 10);
        }
        make(&root, &game(), "Остров", &()).unwrap();
        make(&root, &game(), "Не открывал", &()).unwrap();
        let before = before_move(&root);
        assert_eq!(before.iter().filter(|s| s.copy.is_some()).count(), 2);
        assert_eq!(before.iter().find(|s| s.world.name == "Без копии").unwrap().copy, None);
        // The move: a file written, and what its journal keeps.
        let options = root.join("options.txt");
        fs::write(&options, "old").unwrap();
        changes::write_journal(&root, "move", &[changes::write(&root, &options, "new", "move").unwrap()]);
        let dir = changes::backup_dir(&root).join("move");
        assert!(changes::batch(&dir).unwrap().moved.is_none());
        let m = changes::Move { from: "26.3".into(), to: "26.4".into(), copies: as_now(&root) };
        assert_eq!(m.copies.len(), 2);
        assert!(m.copies.iter().all(|c| c.1.starts_with("backups")), "places inside the game folder");
        changes::add_move(&dir, &m);
        let b = changes::Batch { time: then, ..changes::batch(&dir).unwrap() };
        assert_eq!(b.moved.as_ref(), Some(&m));
        assert_eq!(after_move(&root, &b), [], "none was opened since");
        let w = root.join("saves/Остров");
        let was = all(&w);
        for (v, there) in [("26.3", 0), ("26.4", 1)] {
            fs::write(w.join("level.dat"), level(v, 9)).unwrap();
            assert_eq!(after_move(&root, &b).len(), there, "opened in {v}");
        }
        let (now, offered) = (all(&w), after_move(&root, &b));
        let back = Fix::WorldBack { copy: offered[0].copy.as_ref().unwrap().path.clone(), world: offered[0].world.name.clone() };
        let go = |stamp: &str, fixes: Vec<Fix>| run(&Job { root: root.clone(), p: game(), stamp: stamp.into(), what: changes::What::Undo, fixes }, &Shared::default(), &|_, _| ());
        let state = || (fs::read_to_string(&options).unwrap(), all(&w));
        let ran = go("no", vec![back.clone(), Fix::Restore(changes::backup_dir(&root).join("not there"))]);
        assert_eq!((ran.held, ran.failed, ran.changed), (vec![back.clone()], 2, false), "the game stays, so do its worlds");
        assert_eq!(state(), ("new".into(), now.clone()));
        let ran = go("undo", vec![Fix::Restore(dir), back]);
        assert!(ran.failed == 0 && ran.changed);
        assert_eq!(state(), ("old".into(), was.clone()));
        go("again", vec![Fix::Restore(changes::backup_dir(&root).join("undo"))]);
        assert_eq!(state(), ("new".into(), now));
        go("once more", vec![Fix::Restore(changes::backup_dir(&root).join("again"))]);
        assert_eq!(state(), ("old".into(), was));
        let _ = fs::remove_dir_all(&root);
    }

    /// Stopped at any point, the first piece or the check at the end: no copy and no piece of one, and the world as it was.
    #[test]
    fn stopped_halfway() {
        let root = crate::testkit::temp("copy-stopped");
        let w = world(&root, "W");
        let was = all(&w);
        let size: u64 = was.iter().map(|f| f.1.len() as u64).sum();
        for at in [0, size / 4, size / 10 * 9 + 1, size / 100 * 95] {
            assert_eq!(make(&root, &game(), "W", &eyes(move |got| got >= at)), Err(String::new()), "stopped at {at}");
            assert_eq!(names(&root, "backups"), [""; 0]);
        }
        let copy = make(&root, &game(), "W", &()).unwrap();
        fs::write(w.join("level.dat"), level("26.4", 2)).unwrap();
        let later = all(&w);
        for at in [0, size / 2] {
            assert_eq!(put_back(&root, &game(), &copy, "W", "s", &eyes(move |got| got >= at)).err(), Some(String::new()));
            assert!(all(&w) == later && !prefs::home(&root).join("unpacking").exists() && !changes::backup_dir(&root).join("s").exists());
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// Modivi was killed while it wrote: the piece is not taken for a copy, and goes at the next one. A piece another
    /// Modivi is writing now stays.
    #[test]
    fn a_piece_left_by_a_killed_modivi() {
        let root = crate::testkit::temp("copy-killed");
        world(&root, "W");
        let dir = root.join("backups");
        fs::create_dir_all(&dir).unwrap();
        let (dead, live) = (format!("2026-12-01_10-00-00_W.zip{PART}"), format!("2026-12-01_10-00-01_W.zip{PART}"));
        fs::write(dir.join(&dead), "PK").unwrap();
        let writing = File::create(dir.join(&live)).unwrap();
        writing.lock().unwrap();
        fs::write(dir.join("notes.part"), "the player's own").unwrap();
        assert!(list(&root, &one("W")).is_empty());
        make(&root, &game(), "W", &()).unwrap();
        let left = names(&root, "backups");
        assert!(!left.contains(&dead) && left.contains(&live) && left.contains(&"notes.part".to_string()) && left.len() == 3, "{left:?}");
        drop(writing);
        let _ = fs::remove_dir_all(&root);
    }

    /// The world changed under the copy, by whatever it was: such a copy would be torn.
    #[test]
    fn changed_meanwhile() {
        let root = crate::testkit::temp("copy-changed");
        let w = world(&root, "W");
        for how in ["written", "new", "gone"] {
            let (at, once) = (w.clone(), Mutex::new(false));
            let got = make(&root, &game(), "W", &eyes(move |got| {
                let mut once = once.lock().unwrap();
                if got > 0 && !*once {
                    *once = true;
                    match how {
                        "written" => File::options().append(true).open(at.join("level.dat")).unwrap().write_all(b"x").unwrap(),
                        "new" => fs::write(at.join("region/r.9.9.mca"), "x").unwrap(),
                        _ => fs::remove_file(at.join("empty.txt")).unwrap(),
                    }
                }
                false
            }));
            // A file gone before its turn is the disk's error, one gone after it the check's: either way no copy.
            assert!(got.is_err_and(|e| how == "gone" || e == t!("copies-changed")), "{how}");
            assert_eq!(names(&root, "backups"), [""; 0], "{how}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// The game open, in this world, at its menu or in another world: nothing is copied or put back. Opened meanwhile, it
    /// stops the copy, which leaves nothing, and the return, which changes nothing.
    #[cfg(windows)]
    #[test]
    fn open_in_the_game() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("copy-open");
        let w = world(&root, "W");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/a.jar"), "PK").unwrap();
        let copy = make(&root, &game(), "W", &()).unwrap();
        let was = all(&w);
        let said = t!("copies-game-open");
        for menu in [false, true] {
            let open = || {
                if menu {
                    return File::options().read(true).share_mode(0).open(root.join("mods/a.jar")).unwrap();
                }
                let f = File::options().read(true).write(true).open(w.join("session.lock")).unwrap();
                f.lock().unwrap();
                f
            };
            let held = Mutex::new(Some(open()));
            assert_eq!(make(&root, &game(), "W", &()), Err(said.clone()));
            assert_eq!(put_back(&root, &game(), &copy, "W", "s", &()).err(), Some(said.clone()));
            let opens = |got: u64| {
                let mut held = held.lock().unwrap();
                if got > 0 && held.is_none() {
                    *held = Some(open());
                }
                false
            };
            *held.lock().unwrap() = None;
            assert_eq!(make(&root, &game(), "W", &eyes(opens)), Err(said.clone()));
            *held.lock().unwrap() = None;
            assert_eq!(put_back(&root, &game(), &copy, "W", "s", &eyes(opens)).err(), Some(said.clone()));
            *held.lock().unwrap() = None;
            assert!(all(&w) == was && names(&root, "backups").len() == 1 && !prefs::home(&root).join("unpacking").exists());
            assert!(!changes::backup_dir(&root).join("s").exists());
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// A broken copy is shown as broken when it cannot even be opened, and changes nothing when only its insides are.
    #[test]
    fn broken_copies() {
        let root = crate::testkit::temp("copy-broken");
        let w = world(&root, "Мир");
        let was = all(&w);
        let copy = make(&root, &game(), "Мир", &()).unwrap();
        let whole = fs::read(&copy).unwrap();
        let broken = |e: Option<String>| e.and_then(|e| crate::fault::of_text(&e)) == Some(crate::fault::Fault::Broken);
        fs::write(&copy, &whole[..whole.len() / 2]).unwrap();
        let found = list(&root, &["Другой".to_string(), "Мир".to_string()]);
        assert!(found.len() == 1 && found[0].world == "Мир" && found[0].inside.is_none(), "{found:?}");
        assert!(broken(put_back(&root, &game(), &copy, "Мир", "s", &()).err()));
        // A spoilt byte in the middle of a region: the list of files is whole, the sum does not match.
        let mut spoilt = whole.clone();
        spoilt[whole.len() / 2] ^= 0x55;
        fs::write(&copy, &spoilt).unwrap();
        let e = put_back(&root, &game(), &copy, "Мир", "s", &()).err();
        assert!(broken(e.clone()), "{e:?}");
        // No world in it, or one with a level.dat that is none.
        zip_of(&root.join("backups/2026-12-01_10-00-00_Мир.zip"), &[("readme.txt", b"hi")]);
        let empty = root.join("backups/2026-12-02_10-00-00_Мир.zip");
        zip_of(&empty, &[("Мир/level.dat", b"not nbt")]);
        assert_eq!(put_back(&root, &game(), &empty, "Мир", "s", &()).err(), Some(t!("world_share-odd")));
        assert!(all(&w) == was && !prefs::home(&root).join("unpacking").exists() && !changes::backup_dir(&root).join("s").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// The backup mods' copies, each laid out as its mod does, are found and put back whole; what is not a whole world is
    /// not shown.
    #[test]
    fn copies_of_the_mods() {
        let root = crate::testkit::temp("copy-mods");
        let level = level("26.2", 5);
        let region = [7u8; 9000];
        let (l, r): (&[u8], &[u8]) = (&level, &region);
        zip_of(&root.join("backups/2026-1-5_9-3-7.zip"), &[("saves\\Мой дом\\level.dat", l), ("saves\\Мой дом\\region\\r.0.0.mca", r)]);
        zip_of(&root.join("ftbbackups3/2026-01-06-09-03-07.zip"), &[("saves/Мой дом/level.dat", l), ("saves/Мой дом/region/r.0.0.mca", r), ("config/x.toml", b"x")]);
        zip_of(&root.join("simplebackups/Мой дом/2026-01-07_09-03-07/full.zip"), &[("Мой дом/level.dat", l), ("Мой дом/region/r.0.0.mca", r)]);
        zip_of(&root.join("simplebackups/Мой дом/2026-01-07_09-03-07/child-0001.zip"), &[("Мой дом/level.dat", l)]);
        zip_of(&root.join("backup/Мой дом/2026.01.08_09-03-07#тест.zip"), &[("level.dat", l), ("region/r.0.0.mca", r), (TEXTILE, b"java")]);
        zip_of(&root.join("backups/Мир с сайта.zip"), &[("Чужой/level.dat", l)]);
        let found = list(&root, &one("Мой дом"));
        assert_eq!(found.iter().map(|f| f.maker).collect::<Vec<_>>(), [Maker::Textile, Maker::Simple, Maker::Ftb3, Maker::Ftb2]);
        assert_eq!(found[3].time, crate::time::secs_of("2026-01-05 09:03:07").unwrap());
        for (k, f) in found.iter().enumerate() {
            assert_eq!(f.inside.as_ref().unwrap().version.as_deref(), Some("26.2"), "{:?}", f.maker);
            put_back(&root, &game(), &f.path, "Мой дом", &format!("s{k}"), &()).unwrap();
            let got = all(&root.join("saves/Мой дом"));
            assert_eq!(got.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), ["level.dat", "region/r.0.0.mca"], "{:?}", f.maker);
            assert!(got[0].1 == level && got[1].1 == region);
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// A copy that came from who knows where: nothing outside the world's folder, no programs, no links.
    #[test]
    fn odd_copies() {
        let root = crate::testkit::temp("copy-odd");
        let level = level("26.3", 1);
        let at = |n: u32| root.join(format!("game/backups/2026-12-0{n}_10-00-00_W.zip"));
        let folder = root.join("game");
        for (n, evil) in [(1, "W/../../../evil.txt"), (2, "W/a:b"), (3, "W/a\\..\\..\\..\\evil.txt"), (4, "W//evil.txt")] {
            zip_of(&at(n), &[("W/level.dat", &level), (evil, b"evil")]);
            assert_eq!(put_back(&folder, &game(), &at(n), "W", "s", &()).err(), Some(t!("world_share-odd")), "{evil}");
        }
        assert!(!root.join("evil.txt").exists() && !folder.join("saves/W").exists());
        zip_of(&at(5), &[("W/level.dat", &level), ("W/start.bat", b"@echo off"), ("W/mods/x.jar", b"PK"), ("Z/level.dat", &level)]);
        assert_eq!(put_back(&folder, &game(), &at(5), "W", "s", &()).unwrap().log, t!("copies-back-skipped", world = "W", n = 2));
        assert_eq!(all(&folder.join("saves/W")).len(), 1);
        for bad in ["../W", "", ".."] {
            assert!(put_back(&folder, &game(), &at(5), bad, "s", &()).is_err());
        }
        let mut z = zip::ZipWriter::new(File::create(at(6)).unwrap());
        z.start_file("W/level.dat", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(&level).unwrap();
        z.add_symlink("W/data", "../../..", zip::write::SimpleFileOptions::default()).unwrap();
        z.finish().unwrap();
        put_back(&folder, &game(), &at(6), "W", "s6", &()).unwrap();
        assert!(fs::symlink_metadata(folder.join("saves/W/data")).unwrap().is_file());
        let _ = fs::remove_dir_all(&root);
    }

    /// A folder of the world that is a link to another disk: the copy would be without it, so there is none, said aloud.
    #[test]
    fn a_world_with_a_link() {
        let root = crate::testkit::temp("copy-link");
        let (w, far) = (world(&root, "W"), root.join("far"));
        fs::create_dir_all(&far).unwrap();
        #[cfg(windows)]
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(w.join("DIM1")).arg(&far).output().is_ok_and(|o| o.status.success());
        #[cfg(not(windows))]
        let made = std::os::unix::fs::symlink(&far, w.join("DIM1")).is_ok();
        assert!(made);
        assert_eq!(make(&root, &game(), "W", &()), Err(t!("world_share-link", name = "DIM1")));
        assert_eq!(names(&root, "backups"), [""; 0]);
        let _ = fs::remove_dir_all(&root);
    }
}
