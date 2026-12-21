//! Finding blocks all over a world, a hint the game does not give (asked about first: `hint.rs`). The blocks there are
//! to find, by the game's and the mods' names for them, an ore with its deepslate twin as one; and where some lie: every
//! chunk of a dimension the game made is read in the background, the nearest regions first, a section whose palette has
//! none of them stepped over, by as many threads as the computer spares (by one, out of the game's way, while it is open).
//! Several kinds are found in one reading, each chunk telling which of them it has. What is found is kept by chunk, so
//! a block that is everywhere (stone) does not fill the memory.

use super::chunk;
use super::nbt;
use super::region;
use super::solid::Square;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

/// No more places are kept than this (`Found::more` past it); the blocks are still counted.
pub(super) const MOST: usize = 100_000;
/// No more of a square's blocks are found for 3D than this.
pub(super) const MOST_INSIDE: usize = 5_000;
/// No more kinds are found at once than this: a place tells which of them it has by a bit each (`Place::kinds`).
pub(super) const KINDS: usize = 64;

/// The ids looked for, each with its kind: the number of the block it is found as (an ore and its deepslate twin are
/// one kind).
pub(super) type Ids = HashMap<String, u8>;

/// The ids of blocks `kinds` (each the ids it stands for), numbered by kind; past `KINDS` none.
pub(super) fn ids_of(kinds: &[Vec<String>]) -> Ids {
    kinds.iter().take(KINDS).enumerate().flat_map(|(k, ids)| ids.iter().map(move |id| (id.clone(), k as u8))).collect()
}

/// A block one may look for: its id (an ore's without "deepslate_"), the ids it stands for, its name, and its deepslate
/// twin's name, found with it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Block {
    pub id: String,
    pub ids: Vec<String>,
    pub name: String,
    pub with: Option<String>,
}

/// The blocks to find: the game's (`words`, its names: "block.minecraft.stone" -> "Камень") and the mods' (id, name),
/// those the jars have states of (the game's words have messages too: "block.minecraft.set_spawn"; of a namespace with
/// no states read, all); an ore and its deepslate twin are one, by the ore's name.
pub(super) fn known(words: &HashMap<String, String>, jars: &Jars) -> Vec<Block> {
    let game = words.iter().filter_map(|(k, v)| {
        let path = k.strip_prefix("block.minecraft.").filter(|p| !p.contains('.'))?;
        Some((format!("minecraft:{path}"), v.clone()))
    });
    let spaces: HashSet<&str> = jars.states.iter().filter_map(|s| Some(s.split_once(':')?.0)).collect();
    let block = |id: &str| jars.states.contains(id) || id.split_once(':').is_none_or(|(ns, _)| !spaces.contains(ns));
    let all: HashMap<String, String> = game.chain(jars.mods.iter().cloned()).filter(|(id, _)| block(id)).collect();
    let mut out: Vec<Block> = all
        .iter()
        .filter(|(id, _)| twin_of(id).is_none_or(|ore| !all.contains_key(&ore)))
        .map(|(id, name)| {
            let deep = deep_twin(id).filter(|d| all.contains_key(d));
            let with = deep.as_ref().and_then(|d| all.get(d)).cloned();
            Block { id: id.clone(), ids: std::iter::once(id.clone()).chain(deep).collect(), name: name.clone(), with }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    out
}

/// The ore a deepslate one is the twin of: "minecraft:deepslate_iron_ore" -> "minecraft:iron_ore".
fn twin_of(id: &str) -> Option<String> {
    let (ns, path) = id.split_once(':')?;
    let ore = path.strip_prefix("deepslate_").filter(|p| p.ends_with("_ore"))?;
    Some(format!("{ns}:{ore}"))
}

/// An ore's deepslate twin, were there one: "minecraft:iron_ore" -> "minecraft:deepslate_iron_ore".
fn deep_twin(id: &str) -> Option<String> {
    let (ns, path) = id.split_once(':')?;
    (path.ends_with("_ore") && !path.starts_with("deepslate_")).then(|| format!("{ns}:deepslate_{path}"))
}

/// What the jars tell of blocks: the mods' blocks with their names, and which are blocks at all.
#[derive(Debug, Default)]
pub(super) struct Jars {
    pub mods: Vec<(String, String)>,
    pub states: HashSet<String>, // the blocks, the game's too, that have states (`assets/<ns>/blockstates/<path>.json`)
}

/// The blocks a jar has states of: what is surely a block.
fn states_in(zip: &crate::game::jar::Jar, into: &mut HashSet<String>) {
    for n in zip.file_names().flatten() {
        if let Some((ns, path)) = n.strip_prefix("assets/").and_then(|r| r.strip_suffix(".json")).and_then(|r| r.split_once("/blockstates/"))
            && !path.contains('/')
        {
            into.insert(format!("{ns}:{path}"));
        }
    }
}

/// Of the game's jar (`game`) and the mods' (`mods`: by namespace, as `draw::Colors::jars` has them): the blocks that
/// have states, and the mods' blocks with their names in the game's language `code` (else English), from their
/// language files.
pub(super) fn read_jars(game: Option<&Path>, mods: &HashMap<String, Vec<PathBuf>>, code: &str) -> Jars {
    let mut states = HashSet::new();
    if let Some(zip) = game.and_then(crate::game::jar::open_jar) {
        states_in(&zip, &mut states);
    }
    let paths: HashSet<&PathBuf> = mods.values().flatten().collect();
    let mut out: HashMap<String, String> = HashMap::new();
    for p in paths {
        let Some(mut zip) = crate::game::jar::open_jar(p) else { continue };
        states_in(&zip, &mut states);
        let mut take = |words: HashMap<String, String>| {
            for (k, v) in words {
                if let Some((ns, path)) = k.strip_prefix("block.").and_then(|r| r.split_once('.'))
                    && ns != "minecraft"
                    && !path.contains('.')
                {
                    out.entry(format!("{ns}:{path}")).or_insert(v);
                }
            }
        };
        take(crate::game::jar::jar_lang(&mut zip, code));
        if code != "en_us" {
            take(crate::game::jar::jar_lang(&mut zip, "en_us"));
        }
    }
    Jars { mods: out.into_iter().collect(), states }
}

/// Where blocks were found in a chunk: the chunk, how many there are, their box, and of which kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub chunk: (i32, i32),
    pub n: u32,
    pub y: [i16; 2],  // the lowest and the highest
    pub x: [u8; 2],   // west and east inside the chunk
    pub z: [u8; 2],   // north and south
    pub kinds: u64,   // a bit for each kind found here
}

impl Place {
    /// Its box in the world's blocks: west, north, east, south, bottom, top (as `find`'s spots have it).
    pub fn bb(&self) -> [i32; 6] {
        let (bx, bz) = (self.chunk.0 * 16, self.chunk.1 * 16);
        [bx + self.x[0] as i32, bz + self.z[0] as i32, bx + self.x[1] as i32, bz + self.z[1] as i32, self.y[0] as i32, self.y[1] as i32]
    }
}

/// Each block of `ids` in a chunk's NBT (its unpacked bytes): its x and z inside the chunk, its height, its kind. Only
/// the sections' blocks are read; sections whose palette has none are stepped over. Whether the chunk could be read.
fn each_in(bytes: &[u8], ids: &Ids, mut f: impl FnMut(u8, i32, u8, u8)) -> bool {
    let Some(tag) = nbt::read_some(bytes, chunk::block_names) else { return false };
    // In the palettes a block looked for is its kind and one, any other 0.
    let Some(b) = chunk::Blocks::with(&tag, &mut |name, _| ids.get(name).map_or(0, |&k| k as u16 + 1)) else { return true };
    for s in b.sections.iter().filter(|s| s.may_have_other(0)) {
        for i in 0..4096 {
            let k = s.at(i);
            if k > 0 {
                f((i % 16) as u8, s.y * 16 + (i / 256) as i32, (i / 16 % 16) as u8, (k - 1) as u8);
            }
        }
    }
    true
}

/// Where in chunk (`cx`, `cz`) blocks of `ids` are, if any; each kind's blocks and chunks are counted in `each`.
fn place(bytes: &[u8], ids: &Ids, chunk: (i32, i32), each: &mut [(u64, u64)]) -> Option<Place> {
    let mut p = Place { chunk, n: 0, y: [i16::MAX, i16::MIN], x: [15, 0], z: [15, 0], kinds: 0 };
    each_in(bytes, ids, |x, y, z, k| {
        p.n += 1;
        p.kinds |= 1 << k;
        if let Some(e) = each.get_mut(k as usize) {
            e.0 += 1;
        }
        let y = y.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        (p.y, p.x, p.z) = ([p.y[0].min(y), p.y[1].max(y)], [p.x[0].min(x), p.x[1].max(x)], [p.z[0].min(z), p.z[1].max(z)]);
    });
    for (k, e) in each.iter_mut().enumerate() {
        if p.kinds >> k & 1 == 1 {
            e.1 += 1;
        }
    }
    (p.n > 0).then_some(p)
}

/// The blocks of `ids` in square `sq` of a dimension (its folder), in the world's blocks: at most `MOST_INSIDE`. Read
/// till `stop` is set (another square wanted).
pub(super) fn inside(dim: &Path, sq: Square, ids: &Ids, stop: &AtomicBool) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    super::solid::each_raw_while(&dim.join("region"), sq, &|| !stop.load(Ordering::Relaxed), |(cx, cz), bytes| {
        if out.len() < MOST_INSIDE {
            each_in(bytes, ids, |x, y, z, _| {
                if out.len() < MOST_INSIDE {
                    out.push([cx * 16 + x as i32, y, cz * 16 + z as i32]);
                }
            });
        }
    });
    out
}

/// What a search found so far.
#[derive(Clone, Debug, Default)]
pub(super) struct Found {
    pub places: Vec<Place>, // in the order they were read: the nearest regions first
    pub blocks: u64,
    pub chunks: u64,             // with any
    pub kinds: Vec<(u64, u64)>,  // each kind's blocks and chunks
    pub more: bool,              // places past `MOST` were not kept
    pub read: u64,               // bytes of the region files read
    pub all: u64,                // and of all of them
    pub done: bool,
    pub stopped: bool, // by the player, before it was done: what was found stays
    pub seen: u32,     // changed so many times
}

/// A region file to read: its path, its place, its size.
type File = (PathBuf, (i32, i32), u64);

/// What the threads share.
struct Shared {
    files: Mutex<VecDeque<File>>,
    wake: Condvar,
    stop: AtomicBool,
    game: AtomicBool,
    busy: AtomicUsize, // files being read now
    found: Mutex<Found>,
}

/// A search in the background; it stops once dropped.
pub(super) struct Search(Arc<Shared>);

impl Search {
    /// Reads the region files of `dir` (a dimension's `region` folder) for blocks `kinds` (each the ids it stands for, at
    /// most `KINDS`), those nearest block (`x`, `z`) first; `game`: the game is open.
    pub fn start(dir: &Path, kinds: &[Vec<String>], (x, z): (f64, f64), game: bool) -> Search {
        let (rx, rz) = ((x / 512.0).floor() as i64, (z / 512.0).floor() as i64);
        let mut files: Vec<File> = region::files(dir).into_iter().map(|f| (f.2, (f.0, f.1), f.3)).collect();
        files.sort_by_key(|f| (f.1.0 as i64 - rx).pow(2) + (f.1.1 as i64 - rz).pow(2));
        let n = kinds.len().min(KINDS);
        let found = Found { all: files.iter().map(|f| f.2).sum(), done: files.is_empty(), kinds: vec![(0, 0); n], ..Default::default() };
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 3).clamp(1, 4).min(files.len().max(1));
        let shared = Arc::new(Shared { files: Mutex::new(files.into()), wake: Condvar::new(), stop: AtomicBool::new(false), game: AtomicBool::new(game), busy: AtomicUsize::new(0), found: Mutex::new(found) });
        let ids = Arc::new(ids_of(kinds));
        for k in 0..threads {
            let (shared, ids) = (shared.clone(), ids.clone());
            std::thread::spawn(move || shared.work(&ids, n, k == 0));
        }
        Search(shared)
    }

    /// The game opened or closed.
    pub fn game(&self, open: bool) {
        if self.0.game.swap(open, Ordering::Relaxed) != open {
            let _q = self.0.files.lock(); // under the lock, so one about to fall asleep sees it first
            self.0.wake.notify_all();
        }
    }

    /// Stops reading; what was found stays.
    pub fn stop(&self) {
        let _q = self.0.files.lock();
        self.0.stop.store(true, Ordering::Relaxed);
        self.0.wake.notify_all();
        if let Ok(mut f) = self.0.found.lock() {
            f.stopped = !f.done;
            f.seen += 1;
        }
    }

    /// What was found so far.
    pub fn found(&self) -> Option<MutexGuard<'_, Found>> {
        self.0.found.lock().ok()
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        let _q = self.0.files.lock();
        self.0.stop.store(true, Ordering::Relaxed);
        self.0.wake.notify_all();
    }
}

impl Shared {
    /// The next file, and whether the game is open; none: all taken, or told to stop. While the game is open only the
    /// first thread reads.
    fn next(&self, first: bool) -> Option<(File, bool)> {
        let mut q = self.files.lock().ok()?;
        loop {
            if self.stop.load(Ordering::Relaxed) || q.is_empty() {
                return None;
            }
            let game = self.game.load(Ordering::Relaxed);
            if first || !game {
                self.busy.fetch_add(1, Ordering::Relaxed);
                return q.pop_front().map(|f| (f, game));
            }
            q = self.wake.wait(q).ok()?;
        }
    }

    /// Reads files till there are none: each one's chunks in the order they lie in it. `kinds`: how many kinds there are.
    fn work(&self, ids: &Ids, kinds: usize, first: bool) {
        let (mut buf, mut bytes, mut mode) = (Vec::new(), Vec::new(), None);
        while let Some(((path, (rx, rz), size), game)) = self.next(first) {
            if mode != Some(game) {
                crate::os::give_way(game);
                mode = Some(game);
            }
            let (mut hits, mut each) = (Vec::new(), vec![(0, 0); kinds]);
            let dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
            if let (Ok(slots), Ok(mut w)) = (region::read_slots(&path), region::Window::open(&path, std::mem::take(&mut buf))) {
                let mut here: Vec<usize> = (0..slots.len()).filter(|&i| slots[i].here()).collect();
                here.sort_by_key(|&i| slots[i].offset); // along the file
                for i in here {
                    if self.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let (cx, cz) = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
                    // A chunk caught half written while the game writes is passed over.
                    if region::read_raw(&mut w, slots[i], &dir, cx, cz).is_ok_and(|raw| region::unpack_into(&raw, &mut bytes).is_ok())
                        && let Some(p) = place(&bytes, ids, (cx, cz), &mut each)
                    {
                        hits.push(p);
                    }
                }
                buf = w.into_buf();
            }
            self.add(hits, &each, size);
        }
    }

    /// A file read: what it had, and each kind's blocks and chunks in it. Under the queue's lock, as a file is given out:
    /// no other thread takes the last one between this one's count going down and the queue found empty, so it is done
    /// only once all is read.
    fn add(&self, hits: Vec<Place>, each: &[(u64, u64)], size: u64) {
        let q = self.files.lock();
        let left = self.busy.fetch_sub(1, Ordering::Relaxed) - 1;
        let empty = q.as_ref().map_or(true, |q| q.is_empty());
        let Ok(mut f) = self.found.lock() else { return };
        f.read += size;
        for (all, e) in f.kinds.iter_mut().zip(each) {
            (all.0, all.1) = (all.0 + e.0, all.1 + e.1);
        }
        for p in hits {
            (f.blocks, f.chunks) = (f.blocks + p.n as u64, f.chunks + 1);
            if f.places.len() < MOST {
                f.places.push(p);
            } else {
                f.more = true;
            }
        }
        f.done |= left == 0 && empty && !self.stop.load(Ordering::Relaxed);
        f.seen += 1;
        drop(f);
        if empty {
            // The threads waiting for the game to close have nothing to wait for.
            self.wake.notify_all();
        }
        drop(q);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::solid::tests::dim;

    fn words(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// The game's blocks by their names, its other words left out (a message among the blocks' too); an ore and its
    /// deepslate twin are one line, by the ore's name; a mod's ore and its twin too.
    #[test]
    fn blocks_by_name_with_their_twins() {
        let w = words(&[
            ("block.minecraft.diamond_ore", "Алмазная руда"),
            ("block.minecraft.deepslate_diamond_ore", "Глубинносланцевая алмазная руда"),
            ("block.minecraft.stone", "Камень"),
            ("block.minecraft.banner.base.white", "Белое поле"),
            ("block.minecraft.set_spawn", "Точка возрождения установлена"),
            ("item.minecraft.diamond", "Алмаз"),
            ("block.minecraft.deepslate", "Глубинный сланец"),
        ]);
        let mods = vec![("create:zinc_ore".to_string(), "Цинковая руда".to_string()), ("create:deepslate_zinc_ore".to_string(), "Глубинносланцевая цинковая руда".to_string())];
        let states = ["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore", "minecraft:stone", "minecraft:deepslate", "minecraft:white_banner", "create:zinc_ore", "create:deepslate_zinc_ore"];
        let k = known(&w, &Jars { mods, states: states.map(String::from).into() });
        let ids: Vec<(&str, Vec<&str>)> = k.iter().map(|b| (b.id.as_str(), b.ids.iter().map(String::as_str).collect())).collect();
        assert_eq!(
            ids,
            vec![
                ("minecraft:diamond_ore", vec!["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"]),
                ("minecraft:deepslate", vec!["minecraft:deepslate"]),
                ("minecraft:stone", vec!["minecraft:stone"]),
                ("create:zinc_ore", vec!["create:zinc_ore", "create:deepslate_zinc_ore"]),
            ],
            "by name; the deepslate ores only with their ore"
        );
        assert_eq!(k[0].with.as_deref(), Some("Глубинносланцевая алмазная руда"), "said on hovering");
        assert_eq!(k[1].with, None);
        // A deepslate ore whose ore is not there stands alone.
        let alone = known(&words(&[("block.minecraft.deepslate_gold_ore", "Глубинносланцевая золотая руда")]), &Jars::default());
        assert_eq!(alone[0].ids, vec!["minecraft:deepslate_gold_ore".to_string()]);
    }

    /// Every chunk with the block is a place: how many, its box; a chunk without it is none. A search reads all the
    /// region and says it is done.
    #[test]
    fn places_by_chunk() {
        let dir = dim("blocks-places", &[(0, 0, vec![(1, 5, 2, "minecraft:diamond_ore"), (3, 7, 9, "minecraft:deepslate_diamond_ore"), (4, 4, 4, "minecraft:stone")]), (1, 0, vec![(0, 0, 0, "minecraft:stone")]), (2, 3, vec![(15, 15, 15, "minecraft:diamond_ore")])]);
        let ids = vec!["minecraft:diamond_ore".to_string(), "minecraft:deepslate_diamond_ore".to_string()];
        let s = Search::start(&dir.join("region"), std::slice::from_ref(&ids), (0.0, 0.0), false);
        let found = loop {
            let f = s.found().unwrap().clone();
            if f.done {
                break f;
            }
            std::thread::yield_now();
        };
        let mut places = found.places.clone();
        places.sort_by_key(|p| p.chunk);
        assert_eq!(places, vec![Place { chunk: (0, 0), n: 2, y: [5, 7], x: [1, 3], z: [2, 9], kinds: 1 }, Place { chunk: (2, 3), n: 1, y: [15, 15], x: [15, 15], z: [15, 15], kinds: 1 }]);
        assert_eq!((found.blocks, found.chunks, found.more, found.kinds.clone()), (3, 2, false, vec![(3, 2)]));
        assert_eq!(found.read, found.all, "all the region read");
        assert_eq!(places[1].bb(), [47, 63, 47, 63, 15, 15]);
        // The blocks of a square, for 3D.
        let sq = Square { x0: 0, z0: 0, n: 1 };
        let mut at = inside(&dir, sq, &ids_of(std::slice::from_ref(&ids)), &AtomicBool::new(false));
        at.sort();
        assert_eq!(at, vec![[1, 5, 2], [3, 7, 9]]);
        assert_eq!(inside(&dir, sq, &ids_of(&[ids]), &AtomicBool::new(true)), Vec::<[i32; 3]>::new(), "another square wanted");
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Several kinds in one reading: each place tells which of them it has, each kind has its own count; a chunk with
    /// none of them is no place.
    #[test]
    fn kinds_told_apart() {
        let dir = dim("blocks-kinds", &[(0, 0, vec![(1, 5, 2, "minecraft:diamond_ore"), (3, 7, 9, "minecraft:deepslate_diamond_ore"), (4, 4, 4, "minecraft:emerald_ore")]), (1, 0, vec![(0, 9, 0, "minecraft:emerald_ore")]), (2, 3, vec![(15, 15, 15, "minecraft:stone")])]);
        let kinds = [vec!["minecraft:diamond_ore".to_string(), "minecraft:deepslate_diamond_ore".to_string()], vec!["minecraft:emerald_ore".to_string()]];
        let s = Search::start(&dir.join("region"), &kinds, (0.0, 0.0), false);
        let found = loop {
            let f = s.found().unwrap().clone();
            if f.done {
                break f;
            }
            std::thread::yield_now();
        };
        let mut places: Vec<((i32, i32), u32, u64)> = found.places.iter().map(|p| (p.chunk, p.n, p.kinds)).collect();
        places.sort();
        assert_eq!(places, vec![((0, 0), 3, 0b11), ((1, 0), 1, 0b10)], "the first chunk has both kinds, the second the emerald alone");
        assert_eq!(found.kinds, vec![(2, 1), (2, 2)], "the diamond in one chunk (with its twin), the emerald in two");
        assert_eq!((found.blocks, found.chunks), (4, 2));
        // In a square, for 3D: all of them.
        let mut at = inside(&dir, Square { x0: 0, z0: 0, n: 2 }, &ids_of(&kinds), &AtomicBool::new(false));
        at.sort();
        assert_eq!(at, vec![[1, 5, 2], [3, 7, 9], [4, 4, 4], [16, 9, 0]]);
        // No more kinds are numbered than a place has bits for.
        let many: Vec<Vec<String>> = (0..KINDS + 6).map(|k| vec![format!("m:b{k}")]).collect();
        let ids = ids_of(&many);
        assert_eq!((ids.len(), ids.get("m:b63"), ids.get("m:b64")), (KINDS, Some(&63), None));
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A chunk as the game writes it since 26.3: a block with a state is `{id, properties}`, a plain name is wrapped as
    /// `{"": name}`. Both are found, in the region and in a square (a mod's waystone was not, by `Name` alone).
    #[test]
    fn found_in_the_newer_palettes() {
        use crate::world::region::tests::{region, zlib};
        let dir = crate::testkit::temp("blocks-newer");
        std::fs::create_dir_all(dir.join("region")).unwrap();
        let c = crate::world::chunk::tests::chunk_118(0, "minecraft:full", true, Vec::new());
        std::fs::write(dir.join("region").join("r.0.0.mca"), region(&[(0, 2, zlib(&c), 1)])).unwrap();
        let found = |id: &str| {
            let s = Search::start(&dir.join("region"), &[vec![id.to_string()]], (0.0, 0.0), false);
            loop {
                let f = s.found().unwrap().clone();
                if f.done {
                    break f;
                }
                std::thread::yield_now();
            }
        };
        // The grass on top, with its state: the whole layer at y 63.
        let grass = found("minecraft:grass_block");
        assert_eq!((grass.blocks, grass.places), (256, vec![Place { chunk: (0, 0), n: 256, y: [63, 63], x: [0, 15], z: [0, 15], kinds: 1 }]));
        assert_eq!(found("minecraft:diamond_block").blocks, 1, "a plain name");
        let sq = Square { x0: 0, z0: 0, n: 1 };
        assert_eq!(inside(&dir, sq, &ids_of(&[vec!["minecraft:grass_block".to_string()]]), &AtomicBool::new(false)).len(), 256);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Of the jars: the blocks with states, the game's and a mod's, and the mod's blocks by name in the language asked
    /// (else English); what is no block (a state's file in a folder of its own, a word of an item) is not.
    #[test]
    fn blocks_in_the_jars() {
        let dir = crate::testkit::temp("blocks-jars");
        let jar = |name: &str, files: &[(&str, &str)]| {
            let p = dir.join(name);
            let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
            for (f, text) in files {
                z.start_file(*f, zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut z, text.as_bytes()).unwrap();
            }
            z.finish().unwrap();
            p
        };
        let game = jar("game.jar", &[("assets/minecraft/blockstates/stone.json", "{}"), ("assets/minecraft/blockstates/old/stone.json", "{}"), ("assets/minecraft/models/block/dirt.json", "{}")]);
        let m = jar("zinc.jar", &[
            ("assets/create/blockstates/zinc_ore.json", "{}"),
            ("assets/create/lang/en_us.json", r#"{"block.create.zinc_ore": "Zinc Ore", "block.create.zinc_ore.tip": "Tip", "item.create.zinc": "Zinc"}"#),
            ("assets/create/lang/ru_ru.json", r#"{"block.create.zinc_ore": "Цинковая руда"}"#),
        ]);
        let j = read_jars(Some(&game), &HashMap::from([("create".to_string(), vec![m])]), "ru_ru");
        let mut states: Vec<&str> = j.states.iter().map(String::as_str).collect();
        states.sort();
        assert_eq!(states, ["create:zinc_ore", "minecraft:stone"]);
        assert_eq!(j.mods, vec![("create:zinc_ore".to_string(), "Цинковая руда".to_string())]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder with no regions is done at once.
    #[test]
    fn nothing_to_read() {
        let dir = crate::testkit::temp("blocks-none");
        let s = Search::start(&dir, &[vec!["minecraft:stone".to_string()]], (0.0, 0.0), true);
        let f = s.found().unwrap().clone();
        assert!(f.done && f.places.is_empty() && f.all == 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
