//! Trimming land nobody stayed in, the way MCA Selector does it by hand: which chunks go (players spent less than a
//! chosen time near them; never near the players' places, the world's spawn, the marks, nor where something lies that
//! does not appear by itself; never what the player pinned), and taking them out of the dimension's region, entity
//! and point-of-interest files. A chunk taken out is made anew by the game when someone comes there.
//!
//! Each original goes to the backup whole, and its journal entry is checked before replacement, so
//! the history of changes puts the world back even if the trim was cut short.

use crate::game::changes::{self, Undo};
use crate::world::chunk;
use crate::world::marks::Mark;
use crate::world::region::{self, Outcome, Refused};
use crate::world::structures::{Blueprints, Nearby};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::SystemTime;

/// A chunk's place: chunk x, z (block x >> 4, z >> 4).
pub type Pos = (i32, i32);

/// Ticks in a minute: the game counts 20 a second.
pub const MINUTE: u64 = 1200;

/// What the chunk scan knows about a chunk (`state`).
pub const HERE: u8 = 1; // the region file has it
pub const READ: u8 = 2; // it was read without an error
pub const FULL: u8 = 4; // finished (else the game only began to make it)
pub const BIG: u8 = 8; // too big for its region file: it lies in a .mcc file

/// The chunks of one region file as the scan found them, and the file as it was then.
pub struct Area {
    pub inhabited: [u32; 1024], // ticks, at most u32::MAX (41 days)
    pub sectors: [u8; 1024],
    pub finds: [u8; 1024], // `chunk::BEACON` and the rest
    pub state: [u8; 1024],
    pub len: u64,
    pub modified: Option<SystemTime>,
    pub big: u64, // bytes of its chunks' .mcc files
    /// The same place in `entities` and `poi`: (file size, sectors of each chunk).
    pub beside: [(u64, Box<[u8; 1024]>); 2],
    pub saved: [u16; 1024], // the day the game last saved each chunk (days since 1970; 0: never)
    pub biome: [u8; 1024],  // each chunk's biome on its surface: 1 + its place in the window's list (0: not known)
    pub starts: Vec<(u16, [i32; 6])>, // structures that start here: (their place in the window's list, box: `chunk::starts`)
    pub spawners: Vec<[i32; 3]>,
}

impl Default for Area {
    fn default() -> Self {
        Area {
            inhabited: [0; 1024],
            sectors: [0; 1024],
            finds: [0; 1024],
            state: [0; 1024],
            len: 0,
            modified: None,
            big: 0,
            beside: [(0, Box::new([0; 1024])), (0, Box::new([0; 1024]))],
            saved: [0; 1024],
            biome: [0; 1024],
            starts: Vec::new(),
            spawners: Vec::new(),
        }
    }
}

/// The folders of a dimension's chunks that a trim changes: the land, then what lives in it.
pub const FOLDERS: [&str; 3] = ["region", "entities", "poi"];

impl Area {
    /// Reads one region file (and the same place in `entities` and `poi`) for the trim: every chunk is unpacked,
    /// so its time and finds are known, and an unreadable one is marked as such (and kept). With `blueprints`, a
    /// find that a structure's blueprint put there is left out (`structures`). `each` gets every chunk read: its
    /// place in the region, its NBT, what was read of it.
    pub fn scan(dim: &Path, rx: i32, rz: i32, blueprints: Option<&Blueprints>, mut each: impl FnMut(usize, &crate::world::nbt::Tag, &chunk::Read, &chunk::Names)) -> Area {
        let mut a = Area::default();
        let path = dim.join("region").join(format!("r.{rx}.{rz}.mca"));
        if let Ok(m) = fs::metadata(&path) {
            (a.len, a.modified) = (m.len(), m.modified().ok());
        }
        // The reader's buffers, kept from the region before: the file's window and the unpacked chunk.
        let (window, mut bytes) = BUFFERS.take();
        // A quarter of a megabyte at a time: several readers at once each keep one.
        let (Ok(slots), Ok(mut w)) = (region::read_slots(&path), region::Window::sized(&path, window, 256 << 10)) else {
            // Not read just now (held by another program, no access): without its size and time the summary on the
            // disk does not keep it as read (`cache::load`), and the next opening reads it again.
            (a.len, a.modified) = (0, None);
            return a;
        };
        let dir = dim.join("region");
        let mut order: Vec<usize> = (0..1024).filter(|&i| slots[i].here()).collect();
        order.sort_by_key(|&i| slots[i].offset); // read along the file
        let mut names = chunk::Names::default();
        let mut near = Nearby::default();
        for i in order {
            let (cx, cz) = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
            a.state[i] = HERE;
            a.sectors[i] = slots[i].sectors;
            a.saved[i] = (slots[i].time / 86_400).min(u16::MAX as u32) as u16;
            let Ok(raw) = region::read_raw(&mut w, slots[i], &dir, cx, cz) else { continue };
            if raw.external {
                a.state[i] |= BIG;
                a.big += raw.data.len() as u64;
            }
            if region::unpack_into(&raw, &mut bytes).is_err() {
                continue;
            }
            drop(raw);
            let Some(tag) = chunk::tree(&bytes) else { continue };
            let read = chunk::read(&tag, &mut names);
            a.state[i] |= READ | if read.facts.full { FULL } else { 0 };
            a.inhabited[i] = read.facts.inhabited.min(u32::MAX as u64) as u32;
            a.finds[i] = read.facts.finds;
            if let Some(b) = blueprints.filter(|_| read.facts.finds != 0)
                && let Some(more) = chunk::finds_tree(&bytes)
            {
                // The finds one by one are all of them: where nobody came, a player's traces still do not count.
                let left = b.left(&more, &chunk::finds(&more, read.blocks.as_ref(), &names, (cx, cz)), dim, &mut near);
                a.finds[i] = chunk::by_players(left, read.facts.inhabited);
            }
            each(i, &tag, &read, &names);
        }
        BUFFERS.set((w.into_buf(), bytes));
        for (k, folder) in FOLDERS[1..].iter().enumerate() {
            let p = dim.join(folder).join(format!("r.{rx}.{rz}.mca"));
            if let (Ok(m), Ok(s)) = (fs::metadata(&p), region::read_slots(&p)) {
                a.beside[k].0 = m.len();
                for (i, slot) in s.iter().enumerate() {
                    a.beside[k].1[i] = slot.sectors;
                }
            }
        }
        a
    }
}

thread_local! {
    /// A reader's buffers between regions: a region file's window (a megabyte) and an unpacked chunk. Made once per
    /// reader instead of once per region and chunk; they go with the reader.
    static BUFFERS: std::cell::Cell<(Vec<u8>, Vec<u8>)> = const { std::cell::Cell::new((Vec::new(), Vec::new())) };
}

/// A reader with nothing to read lets its buffers go (a few megabytes each, with several readers).
pub fn let_go() {
    drop(BUFFERS.take());
}

/// What the player chose.
#[derive(Clone, Debug, Default)]
pub struct Rules {
    pub minutes: u32,       // chunks where players spent less than this go
    pub radius: i32,        // in chunks, around each place worth keeping
    pub keep: HashSet<Pos>, // pinned by hand: never go
    pub cut: HashSet<Pos>,  // picked by hand: go even if something speaks against it (with a warning)
    pub opened: bool,       // the chests players opened keep their chunks (`chunk::OPENED`: a sign they were there)
    pub age: u32,           // and only where the game last saved the chunk this many days ago or more (0: any time)
    pub edges: bool,        // only the chunks the game began to make and never finished (instead of time and age)
    pub today: u16,         // the day it is (as `Area::saved` counts them)
    pub margin: i32,        // chunks: the finished land this near a chunk where players spent `minutes` stays too (0: none)
}

/// Why a chunk is worth keeping.
#[derive(Clone, Debug, PartialEq)]
pub enum Reason {
    Time(u64),    // players spent this many ticks near it
    Mark(usize),  // near this mark (an index into the marks given)
    Finds(u8),    // things that do not appear by themselves
}

/// The chunks of one region picked for something: bit `i` is chunk `x + 32 z` of the region.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bits(pub [u64; 16]);

impl Bits {
    pub fn get(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 == 1
    }

    pub fn set(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }

    pub fn count(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
}

/// The region of a chunk, and the chunk's index inside it.
pub fn split((cx, cz): Pos) -> ((i32, i32), usize) {
    ((cx >> 5, cz >> 5), (cx & 31) as usize + 32 * (cz & 31) as usize)
}

/// What a trim would do. Kept per region (a few bytes each), not per chunk: a big world has a million chunks.
#[derive(Debug, Default)]
pub struct Plan {
    pub gone: HashMap<(i32, i32), Bits>,
    pub chunks: usize,             // how many go
    pub all: usize,                // how many the regions read have
    pub freed: u64,                // bytes the world's files get smaller by
    pub files: usize,              // region files changed
    pub warnings: Vec<Reason>,     // what was in the chunks picked by hand that speaks against taking them
    pub important: HashMap<(i32, i32), Bits>, // those chunks: picked by hand, with something that speaks against it
    pub unreadable: usize,         // chunks that would go but are kept: they could not be read
    pub protected: HashMap<(i32, i32), Bits>, // kept for the marks and finds around them (shown on the map)
    pub played: HashMap<(i32, i32), Bits>,    // within `Rules::margin` of where players stayed (the regions read)
}

impl Plan {
    /// How many chunks picked by hand have something that speaks against taking them.
    pub fn warned(&self) -> usize {
        self.important.values().map(Bits::count).sum()
    }

    /// Those chunks, one by one.
    pub fn important(&self) -> impl Iterator<Item = Pos> + '_ {
        self.important.iter().flat_map(|(&(rx, rz), b)| (0..1024).filter(|&i| b.get(i)).map(move |i| (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32)))
    }

    pub fn goes(&self, at: Pos) -> bool {
        let (r, i) = split(at);
        self.gone.get(&r).is_some_and(|b| b.get(i))
    }

    pub fn guarded(&self, at: Pos) -> bool {
        let (r, i) = split(at);
        self.protected.get(&r).is_some_and(|b| b.get(i))
    }
}

/// Finds that mean a player built here, so the land around them is kept like the land around the players'
/// places. A container with things is kept only with its own chunk: the buildings that mods put in the world bring
/// many filled ones by themselves.
pub const STRONG: u8 = chunk::BEACON | chunk::DIAMOND | chunk::NETHERITE | chunk::SHULKER | chunk::PORTAL;

/// Works out the trim. Chunks near `marks` (of this dimension) and near finds are kept whatever the time; what
/// was pinned stays; what was picked by hand goes, and whatever speaks against that is in `warnings`.
pub fn plan(areas: &HashMap<(i32, i32), Box<Area>>, marks: &[&Mark], rules: &Rules) -> Plan {
    let mut p = Plan::default();
    let mut near: HashMap<Pos, usize> = HashMap::new();
    let r = rules.radius.max(0);
    let guard = |c: Pos, r: i32, why: Option<usize>, near: &mut HashMap<Pos, usize>, protected: &mut HashMap<(i32, i32), Bits>| {
        for dx in -r..=r {
            for dz in -r..=r {
                let at = (c.0 + dx, c.1 + dz);
                let (reg, i) = split(at);
                protected.entry(reg).or_default().set(i);
                if let Some(m) = why {
                    near.entry(at).or_insert(m);
                }
            }
        }
    };
    for (k, m) in marks.iter().enumerate() {
        guard((m.x >> 4, m.z >> 4), r, Some(k), &mut near, &mut p.protected);
    }
    let mask = if rules.opened { u8::MAX } else { !chunk::OPENED };
    let found = |a: &Area, i: usize| a.finds[i] & mask;
    for (&(rx, rz), a) in areas {
        for i in (0..1024).filter(|&i| found(a, i) != 0) {
            let around = if a.finds[i] & STRONG != 0 { r } else { 0 };
            guard((rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32), around, None, &mut near, &mut p.protected);
        }
    }
    let limit = rules.minutes as u64 * MINUTE;
    // The land the game and the mods make around a player anyway, around where players stayed.
    if !rules.edges && limit > 0 && rules.margin > 0 {
        p.played = around(areas, limit, rules.margin);
    }
    let mut time = 0u64;
    let (mut finds, mut seen_marks) = (0u8, Vec::new());
    for (&(rx, rz), a) in areas {
        let mut bits = Bits::default();
        let guarded = p.protected.get(&(rx, rz)).copied().unwrap_or_default();
        let played = p.played.get(&(rx, rz)).copied().unwrap_or_default();
        for i in (0..1024).filter(|&i| a.state[i] & HERE != 0) {
            p.all += 1;
            let at = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
            let ticks = a.inhabited[i] as u64;
            let by_hand = rules.cut.contains(&at);
            let unfinished = a.state[i] & FULL == 0 && a.state[i] & READ != 0;
            let by_rules = if rules.edges {
                unfinished
            } else {
                // The margin keeps finished land: the unfinished edges go at every way, as the gentle one takes them.
                ticks < limit && (rules.age == 0 || rules.today.saturating_sub(a.saved[i]) as u32 >= rules.age) && (unfinished || !played.get(i))
            };
            let goes = !rules.keep.contains(&at) && (by_hand || (by_rules && !guarded.get(i)));
            if !goes {
                continue;
            }
            if a.state[i] & READ == 0 {
                p.unreadable += 1; // nobody knows what is in it
                continue;
            }
            if by_hand {
                let mut warn = false;
                if ticks >= limit.max(1) {
                    time = time.max(ticks);
                    warn = true;
                }
                if let Some(&m) = near.get(&at) {
                    if !seen_marks.contains(&m) {
                        seen_marks.push(m);
                    }
                    warn = true;
                }
                // Finds in this chunk, or close enough to be guarded by them.
                if found(a, i) != 0 || (guarded.get(i) && !near.contains_key(&at)) {
                    finds |= found(a, i);
                    warn = true;
                }
                if warn {
                    p.important.entry((rx, rz)).or_default().set(i);
                }
            }
            bits.set(i);
        }
        if bits.count() > 0 {
            p.files += 1;
            p.chunks += bits.count();
            p.freed += freed(a, |i| bits.get(i));
            p.gone.insert((rx, rz), bits);
        }
    }
    if time > 0 {
        p.warnings.push(Reason::Time(time));
    }
    seen_marks.sort();
    p.warnings.extend(seen_marks.into_iter().map(Reason::Mark));
    if finds != 0 || p.warned() > 0 && p.warnings.is_empty() {
        p.warnings.push(Reason::Finds(finds));
    }
    p
}

/// The chunks of the regions read that lie within `r` chunks of one where players spent at least `limit` ticks: a square
/// of `2r + 1` around each, as the game loads land around a player. Linear in the land whatever `r` (it may be hundreds
/// of chunks, and a world has a million): each row of chunks where players stayed becomes a few spans, `r` wider on each
/// side and merged; then each region takes, for its 32 rows, the spans of the rows within `r` above and below. That
/// window of `2r + 1` rows runs over the rows once (van Herk and Gil–Werman's sliding maximum), not over each square.
fn around(areas: &HashMap<(i32, i32), Box<Area>>, limit: u64, r: i32) -> HashMap<(i32, i32), Bits> {
    let stayed = |a: &Area, i: usize| a.inhabited[i] as u64 >= limit;
    let mut rows: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
    for (&(rx, rz), a) in areas {
        for j in 0..32 {
            let mut x = 0;
            while x < 32 {
                if !stayed(a, 32 * j + x) {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < 32 && stayed(a, 32 * j + x) {
                    x += 1;
                }
                rows.entry(rz * 32 + j as i32).or_default().push((rx * 32 + start as i32 - r, rx * 32 + x as i32 - 1 + r));
            }
        }
    }
    let mut rows: Vec<(i32, Vec<(i32, i32)>)> = rows.into_iter().map(|(z, s)| (z, merged(s))).collect();
    rows.sort_unstable_by_key(|row| row.0);
    let mut out = HashMap::new();
    if rows.is_empty() {
        return out;
    }
    let w = 2 * r as usize + 1;
    // The spans' chunks in one region's columns, for the rows from `r` above its first to `r` below its last.
    let mut m = vec![0u32; w + 31];
    let below = m.len() as i32;
    for &(rx, rz) in areas.keys() {
        let (x0, top) = (rx * 32, rz * 32 - r);
        let from = rows.partition_point(|row| row.0 < top);
        let mut any = false;
        m.fill(0);
        for (z, spans) in rows[from..].iter().take_while(|row| row.0 < top + below) {
            let bits = span_bits(spans, x0);
            m[(z - top) as usize] = bits;
            any |= bits != 0;
        }
        if !any {
            continue;
        }
        let mut b = Bits::default();
        for (j, row) in window_or(&m, w).into_iter().enumerate() {
            b.0[j / 2] |= (row as u64) << (32 * (j % 2));
        }
        out.insert((rx, rz), b);
    }
    out
}

/// Spans of x, overlapping or touching ones joined, in order.
fn merged(mut spans: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    spans.sort_unstable();
    let mut out: Vec<(i32, i32)> = Vec::with_capacity(spans.len());
    for s in spans {
        match out.last_mut() {
            Some(last) if s.0 <= last.1 + 1 => last.1 = last.1.max(s.1),
            _ => out.push(s),
        }
    }
    out
}

/// The 32 chunks from `x0` that the spans (merged, in order) cover, a bit each.
fn span_bits(spans: &[(i32, i32)], x0: i32) -> u32 {
    let from = spans.partition_point(|s| s.1 < x0);
    let mut bits = 0u32;
    for &(a, b) in spans[from..].iter().take_while(|s| s.0 <= x0 + 31) {
        let (lo, hi) = (a.max(x0) - x0, b.min(x0 + 31) - x0);
        bits |= (u32::MAX >> (31 - (hi - lo))) << lo;
    }
    bits
}

/// For each of 32 rows, the OR of `w` rows of `m` from it (`m` holds `w + 31`). Every window holds rows 31 to `w - 1`
/// when `w` is 32 or more: those are ORed once, and each window adds the rows before them (from the left) and after them.
fn window_or(m: &[u32], w: usize) -> [u32; 32] {
    let mut out = [0u32; 32];
    if w < 32 {
        for (j, o) in out.iter_mut().enumerate() {
            *o = m[j..j + w].iter().fold(0, |a, b| a | b);
        }
        return out;
    }
    let core = m[31..w].iter().fold(0, |a, b| a | b);
    let mut before = [0u32; 32];
    for j in (0..31).rev() {
        before[j] = before[j + 1] | m[j];
    }
    let mut after = 0;
    for (j, o) in out.iter_mut().enumerate() {
        if j > 0 {
            after |= m[w + j - 1];
        }
        *o = before[j] | core | after;
    }
    out
}

/// How much smaller a region file (and its entities and poi) gets without the chunks `gone(i)`: the new file holds
/// the header and the chunks that stay, packed; a file with nothing left goes whole.
fn freed(a: &Area, gone: impl Fn(usize) -> bool) -> u64 {
    let shrink = |len: u64, sectors: &[u8; 1024], here: &dyn Fn(usize) -> bool| {
        let any = (0..1024).any(|i| here(i) && gone(i));
        if !any {
            return 0;
        }
        let kept: u64 = (0..1024).filter(|&i| here(i) && !gone(i)).map(|i| sectors[i] as u64).sum();
        if kept == 0 { len } else { len.saturating_sub(2 * region::SECTOR as u64 + kept * region::SECTOR as u64) }
    };
    let mut total = shrink(a.len, &a.sectors, &|i| a.state[i] & HERE != 0);
    // The .mcc files of big chunks: their sizes are known only together, so a share of them.
    if a.big > 0 {
        let all_big = (0..1024).filter(|&i| a.state[i] & BIG != 0).count() as u64;
        let gone_big = (0..1024).filter(|&i| a.state[i] & BIG != 0 && gone(i)).count() as u64;
        total += a.big * gone_big / all_big.max(1);
    }
    for (len, sectors) in &a.beside {
        total += shrink(*len, sectors, &|i| sectors[i] > 0);
    }
    total
}

/// How a trim went.
#[derive(Debug, Default)]
pub struct Done {
    pub steps: Vec<Undo>,
    pub chunks: usize,                 // chunks taken out
    pub freed: u64,                    // bytes the world's files got smaller by (they are in the backup now)
    pub skipped: Vec<(String, Skip)>,  // region files left as they were, and why
    pub cancelled: bool,
    pub removed: HashMap<Pos, Bits>, // only the starting dimension, for its hand picks
    pub stopped: bool,                 // the game opened the world: the rest was left
    pub open: bool,                    // the game, or the world in it, was open: nothing was tried (`App::world_trim`)
}

#[derive(Debug, PartialEq)]
pub enum Skip {
    Open,
    Changed,          // the file changed since the world was read
    Refused(Refused), // it could not be rewritten safely
    Busy(String),     // it could not be moved to the backup or put in place
}

/// Takes the chunks `gone` out of the dimension in `dim` (a folder with `region`, `entities`, `poi`). `seen` is
/// each region file's (size, time) when the world was read: a file that changed since is left alone. `open` says
/// whether the game has the world open now; it is asked before every file. The journal of batch `stamp` is
/// checked before replacing each file. A true return from step requests a stop.
pub fn apply(root: &Path, dim: &Path, gone: &HashMap<(i32, i32), Bits>, seen: &HashMap<(i32, i32), (u64, Option<SystemTime>)>, stamp: &str, open: impl Fn() -> bool, mut step: impl FnMut(usize, usize) -> bool) -> Done {
    let mut done = Done::default();
    let mut regions: Vec<((i32, i32), Vec<usize>)> = gone.iter().map(|(&r, b)| (r, (0..1024).filter(|&i| b.get(i)).collect())).filter(|(_, l): &(_, Vec<usize>)| !l.is_empty()).collect();
    regions.sort_by_key(|r| r.0);
    let all = regions.len();
    'regions: for (n, ((rx, rz), list)) in regions.into_iter().enumerate() {
        // Stop between regions, keeping the land, creatures and points of interest together.
        if step(n, all) {
            done.cancelled = true;
            break;
        }
        if open() {
            done.stopped = true;
            break;
        }
        let name = format!("r.{rx}.{rz}.mca");
        let land = dim.join("region").join(&name);
        let now = fs::metadata(&land).ok().map(|m| (m.len(), m.modified().ok()));
        if now.is_none() || seen.get(&(rx, rz)) != now.as_ref() {
            done.skipped.push((name, Skip::Changed));
            continue;
        }
        let Ok(slots) = region::read_slots(&land) else {
            done.skipped.push((name, Skip::Refused(Refused::Unreadable)));
            continue;
        };
        let mut removed = Bits::default();
        for &i in &list {
            if slots[i].here() {
                removed.set(i);
            }
        }
        let drop = |i| removed.get(i);
        let mut files = vec![land];
        for &i in &list {
            if removed.get(i) {
                let p = region::external(&dim.join("region"), rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
                if p.exists() {
                    files.push(p);
                }
            }
        }
        for folder in &FOLDERS[1..] {
            let p = dim.join(folder).join(&name);
            if p.exists() {
                files.push(p);
            }
        }
        for (index, path) in files.iter().enumerate() {
            before_file();
            if open() {
                done.stopped = true;
                break 'regions;
            }
            let Some(before) = signature(path) else {
                done.skipped.push((path.display().to_string(), Skip::Changed));
                if index == 0 {
                    continue 'regions;
                }
                continue;
            };
            if index == 0 && Some(before) != now {
                done.skipped.push((name, Skip::Changed));
                continue 'regions;
            }
            let outcome = if path.extension().is_some_and(|s| s == "mcc") {
                Ok(Outcome::Gone)
            } else {
                region::rewrite(path, drop).map_err(Skip::Refused)
            };
            match outcome.and_then(|out| change(root, path, stamp, out, before, &mut done.steps, &open)) {
                Ok(None) if index == 0 => continue 'regions,
                Ok(None) => {}
                Ok(Some(freed)) => {
                    if index == 0 {
                        done.chunks += removed.count();
                        done.removed.insert((rx, rz), removed);
                    }
                    done.freed += freed;
                }
                Err(Skip::Open) => {
                    done.stopped = true;
                    break 'regions;
                }
                Err(why) => {
                    done.skipped.push((path.display().to_string(), why));
                    if index == 0 {
                        continue 'regions;
                    }
                }
            }
        }
    }
    if !done.stopped && !done.cancelled {
        step(all, all);
    }
    done
}

#[cfg(test)]
thread_local! {
    /// What a test looks at before each file a trim changes: the backup and the journal as Modivi closed then leaves them.
    static BEFORE_FILE: std::cell::RefCell<Option<Box<dyn FnMut()>>> = const { std::cell::RefCell::new(None) };
}

/// A trim is about to change another file (`BEFORE_FILE`).
fn before_file() {
    #[cfg(test)]
    BEFORE_FILE.with(|f| {
        if let Some(f) = f.borrow_mut().as_mut() {
            f();
        }
    });
}

fn signature(path: &Path) -> Option<(u64, Option<SystemTime>)> {
    let m = fs::metadata(path).ok()?;
    Some((m.len(), Some(m.modified().ok()?)))
}

/// Never give a partial copy the name used by Restore, even if the disk fills on the first file.
fn save_copy(mut source: impl std::io::Read, copy: &Path, len: u64) -> std::io::Result<()> {
    let part = copy.with_extension("modivi-part");
    let mut file = fs::File::create_new(&part)?;
    let result = (|| {
        let written = std::io::copy(&mut source, &mut file)?;
        if written != len || file.metadata()?.len() != len {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&part, copy)
    })();
    if result.is_err() {
        let _ = fs::remove_file(part);
    }
    result
}

/// The history reader also accepts legacy folders without a journal. Here only the exact
/// steps on disk count, including the paths and which files were replaced.
fn recorded(journal: &Path, steps: &[Undo]) -> bool {
    crate::game::scan::read_json::<serde_json::Value>(journal)
        .is_some_and(|j| j["time"].is_u64() && j["steps"] == serde_json::json!(steps))
}

/// The original stays in place until the backup and journal are complete. On failure
/// withdraw the unused copy as well: restore must never overwrite a later save with it.
fn change(root: &Path, path: &Path, stamp: &str, out: Outcome, before: (u64, Option<SystemTime>), steps: &mut Vec<Undo>, open: &impl Fn() -> bool) -> Result<Option<u64>, Skip> {
    let (temp, freed) = match out {
        Outcome::Same => return Ok(None),
        Outcome::Gone => (None, before.0),
        Outcome::New(temp, freed) => (Some(temp), freed),
    };
    let busy = |e: std::io::Error| Skip::Busy(e.to_string());
    let result = (|| {
        let batch = changes::backup_dir(root).join(stamp);
        let journal = batch.join("journal.json");
        let rel = path.strip_prefix(root).map_err(|_| Skip::Changed)?;
        let dir = rel.parent().and_then(Path::to_str).ok_or(Skip::Changed)?.replace('\\', "/");
        let name = changes::name(path);
        let copy = batch.join(&dir).join(&name);
        if copy.try_exists().map_err(busy)? || signature(path) != Some(before) {
            return Err(Skip::Changed);
        }
        fs::create_dir_all(batch.join(&dir)).map_err(busy)?;
        save_copy(fs::File::open(path).map_err(busy)?, &copy, before.0).map_err(busy)?;
        steps.push(Undo { dir, new: temp.as_ref().map(|_| name.clone()), old: Some(name), ..Default::default() });
        changes::write_journal(root, stamp, steps);
        let changed = if !recorded(&journal, steps) {
            Err(Skip::Busy("journal.json".into()))
        } else if open() {
            Err(Skip::Open)
        } else if signature(path) != Some(before) {
            Err(Skip::Changed)
        } else {
            match &temp {
                Some(file) => fs::rename(file, path),
                None => fs::remove_file(path),
            }.map_err(busy)
        };
        if let Err(why) = changed {
            steps.pop();
            // A missing old file makes undo_step skip this step even if the journal is locked.
            let _ = fs::remove_file(copy);
            if steps.is_empty() {
                let _ = fs::remove_file(journal);
            } else if !recorded(&journal, steps) {
                changes::write_journal(root, stamp, steps);
            }
            return Err(why);
        }
        Ok(Some(freed))
    })();
    if result.is_err() && let Some(file) = temp {
        let _ = fs::remove_file(file);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::marks::{Kind, Mark};
    use crate::world::region::tests::{region, zlib};

    fn area(chunks: &[(usize, u32, u8)]) -> Box<Area> {
        let mut a = Box::new(Area::default());
        for &(i, ticks, finds) in chunks {
            a.state[i] = HERE | READ | FULL;
            a.inhabited[i] = ticks;
            a.finds[i] = finds;
            a.sectors[i] = 1;
        }
        a.len = (2 + chunks.len() as u64) * region::SECTOR as u64;
        a
    }

    fn bits(list: &[Pos]) -> HashMap<(i32, i32), Bits> {
        let mut out: HashMap<(i32, i32), Bits> = HashMap::new();
        for &at in list {
            let (r, i) = split(at);
            out.entry(r).or_default().set(i);
        }
        out
    }

    fn mark(x: i32, z: i32) -> Mark {
        Mark { kind: Kind::Player, x, y: 64, z, ..Default::default() }
    }

    /// Whatever the time chosen, the chunks around the players' places and around finds stay; pinned chunks stay
    /// even when picked by hand; unreadable ones stay.
    #[test]
    fn protected_chunks_never_go() {
        let mut areas = HashMap::new();
        let mut all: Vec<(usize, u32, u8)> = (0..1024).map(|i| (i, 0, 0)).collect();
        all[5 * 32 + 5].2 = chunk::BEACON; // a beacon at chunk (5, 5)
        all[20 * 32 + 20].1 = 50 * MINUTE as u32; // where players spent 50 minutes
        all[9 * 32 + 9].2 = chunk::ITEMS; // a chest with things in it
        all[12 * 32 + 12].2 = chunk::OPENED; // a chest a player looted
        let mut a = area(&all);
        a.state[31] = HERE; // could not be read
        areas.insert((0, 0), a);
        let player = mark(16 * 25 + 3, 16 * 2 + 9); // in chunk (25, 2)
        let marks = [&player];
        for minutes in [0, 1, 10, 49, 51, 60 * 24 * 365] {
            for radius in [0, 1, 3] {
                let p = plan(&areas, &marks, &Rules { minutes, radius, opened: true, ..Default::default() });
                // Asked to let the opened chests go: their chunk goes like any other.
                let without = plan(&areas, &marks, &Rules { minutes, radius, ..Default::default() });
                assert!(!p.goes((12, 12)) && without.goes((12, 12)) == (minutes > 0), "a looted chest: {minutes}");
                assert_eq!(p.goes((12, 13)), minutes > 0, "only its own chunk");
                for dx in -radius..=radius {
                    for dz in -radius..=radius {
                        assert!(!p.goes((25 + dx, 2 + dz)), "near the player: {minutes} {radius}");
                        assert!(!p.goes((5 + dx, 5 + dz)), "near the beacon: {minutes} {radius}");
                    }
                }
                assert!(!p.goes((31, 0)), "unreadable");
                assert!(!p.goes((9, 9)), "a chest with things: its own chunk");
                assert_eq!(p.goes((9, 10)), minutes > 0, "but not the land around it");
                assert_eq!(p.goes((20, 20)), minutes > 50);
                assert_eq!(p.gone.is_empty(), minutes == 0);
                assert_eq!(p.chunks, p.gone.values().map(Bits::count).sum::<usize>());
            }
        }
        // By hand: taken anyway, with the reasons; pinned: kept anyway.
        let cut: HashSet<Pos> = [(25, 2), (5, 5), (20, 20), (31, 0), (7, 7)].into();
        let keep: HashSet<Pos> = [(7, 7), (8, 8)].into();
        let p = plan(&areas, &marks, &Rules { minutes: 1, radius: 2, keep, cut, opened: true, ..Default::default() });
        assert!(p.goes((25, 2)) && p.goes((5, 5)) && p.goes((20, 20)));
        assert!(!p.goes((7, 7)) && !p.goes((8, 8)) && !p.goes((31, 0)));
        assert_eq!(p.unreadable, 1);
        assert_eq!(p.warned(), 3);
        let mut important: Vec<Pos> = p.important().collect();
        important.sort();
        assert_eq!(important, [(5, 5), (20, 20), (25, 2)], "the chunks that were warned of, not the unreadable one");
        assert_eq!(p.warnings, vec![Reason::Time(50 * MINUTE), Reason::Mark(0), Reason::Finds(chunk::BEACON)]);
    }

    /// Age only narrows the time rule: a chunk saved lately stays however little time was spent there. The
    /// unfinished-edges rule takes only the chunks the game never finished, whatever the time, and still spares
    /// the places worth keeping and the chunks picked by hand to stay.
    #[test]
    fn age_and_edges_rules() {
        let mut all: Vec<(usize, u32, u8)> = (0..1024).map(|i| (i, 0, 0)).collect();
        all[3].1 = 90 * MINUTE as u32; // long time spent, finished
        let mut a = area(&all);
        for i in 0..1024 {
            a.saved[i] = 1000; // saved on day 1000
        }
        a.saved[1] = 1095; // saved five days before day 1100
        a.state[2] = HERE | READ; // unfinished
        a.state[3] = HERE | READ; // unfinished, but players spent time there
        a.state[4] = HERE | READ; // unfinished, pinned
        a.state[5] = HERE; // unreadable: no telling
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), a)].into();
        let today = 1100;
        let by_age = |age| plan(&areas, &[], &Rules { minutes: 10, age, today, ..Default::default() });
        let any = by_age(0);
        assert!(any.goes((0, 0)) && any.goes((1, 0)) && !any.goes((3, 0)));
        let week = by_age(7);
        assert!(week.goes((0, 0)) && !week.goes((1, 0)), "saved five days ago: stays");
        assert!(!by_age(365).goes((0, 0)), "a hundred days is not a year");
        let keep: HashSet<Pos> = [(4, 0)].into();
        let edges = plan(&areas, &[], &Rules { minutes: 10, age: 365, edges: true, today, keep, ..Default::default() });
        assert!(edges.goes((2, 0)) && edges.goes((3, 0)), "unfinished: go whatever the time and age");
        assert!(!edges.goes((0, 0)) && !edges.goes((1, 0)), "finished: stay");
        assert!(!edges.goes((4, 0)) && !edges.goes((5, 0)), "pinned and unreadable: stay");
        assert_eq!(edges.chunks, 2);
    }

    /// A region file of made-up chunks in a made-up world: trimmed, then put back by the history's undo — byte
    /// for byte; the entity file of the same place loses the same chunk; a big chunk's .mcc goes to the backup too.
    #[test]
    fn a_trim_is_undone_by_the_history() {
        let root = crate::testkit::temp("trim-apply");
        let dim = root.join("saves/W/dimensions/minecraft/overworld");
        for f in FOLDERS {
            fs::create_dir_all(dim.join(f)).unwrap();
        }
        let land = region(&[(0, 2, zlib(b"keep me"), 7), (1, 2, zlib(b"go"), 8), (33, 2 | 0x80, Vec::new(), 9)]);
        let creatures = region(&[(0, 2, zlib(b"cow"), 7), (1, 2, zlib(b"zombie"), 8)]);
        fs::write(dim.join("region/r.0.0.mca"), &land).unwrap();
        fs::write(dim.join("region/c.1.1.mcc"), zlib(b"a very big chunk")).unwrap();
        fs::write(dim.join("entities/r.0.0.mca"), &creatures).unwrap();
        let only = region(&[(5, 2, zlib(b"alone"), 1)]);
        fs::write(dim.join("region/r.-1.0.mca"), &only).unwrap();
        let seen: HashMap<(i32, i32), (u64, Option<SystemTime>)> = [(0, 0), (-1, 0)]
            .into_iter()
            .map(|(x, z)| {
                let m = fs::metadata(dim.join(format!("region/r.{x}.{z}.mca"))).unwrap();
                ((x, z), (m.len(), m.modified().ok()))
            })
            .collect();
        let gone = bits(&[(1, 0), (1, 1), (-27, 0)]);
        let done = apply(&root, &dim, &gone, &seen, "2026-11-15_10-00-00", || false, |_, _| false);
        assert!(done.skipped.is_empty() && !done.stopped, "{:?}", done.skipped);
        assert_eq!(done.chunks, 3);
        assert!(!dim.join("region/r.-1.0.mca").exists(), "nothing left: the file goes");
        assert!(!dim.join("region/c.1.1.mcc").exists());
        let slots = region::read_slots(&dim.join("region/r.0.0.mca")).unwrap();
        assert!(slots[0].here() && !slots[1].here() && !slots[33].here());
        assert!(!region::read_slots(&dim.join("entities/r.0.0.mca")).unwrap()[1].here());
        assert!(fs::read_dir(dim.join("region")).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with("modivi-new")));
        // Undone from the history, as its window does it.
        let batch = changes::backup_dir(&root).join("2026-11-15_10-00-00");
        assert_eq!(changes::batch(&batch).unwrap().steps.len(), 4); // two files changed, one gone, one .mcc
        changes::restore(&root, &batch, "2026-11-15_10-05-00").unwrap();
        assert_eq!(fs::read(dim.join("region/r.0.0.mca")).unwrap(), land);
        assert_eq!(fs::read(dim.join("region/r.-1.0.mca")).unwrap(), only);
        assert_eq!(fs::read(dim.join("entities/r.0.0.mca")).unwrap(), creatures);
        assert_eq!(fs::read(dim.join("region/c.1.1.mcc")).unwrap(), zlib(b"a very big chunk"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn partial_copies_and_wrong_journals_are_not_backups() {
        use std::io::Read;
        let root = crate::testkit::game_folder("trim-copy-error");
        let batch = changes::backup_dir(&root).join("s");
        let file = batch.join("saves/W/region/r.0.0.mca");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        struct Full;
        impl Read for Full {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::StorageFull.into())
            }
        }
        let short = b"short".as_slice().chain(Full);
        assert!(save_copy(short, &file, 100).is_err());
        assert!(!file.exists() && !file.with_extension("modivi-part").exists());
        assert!(changes::batch(&batch).is_none());
        let journal = batch.join("journal.json");
        let step = Undo { dir: "saves/W/region".into(), old: Some("r.0.0.mca".into()), ..Default::default() };
        fs::create_dir_all(batch.join("mods")).unwrap();
        fs::write(batch.join("mods/x.jar"), b"x").unwrap();
        fs::write(&journal, b"{").unwrap();
        assert_eq!(changes::batch(&batch).unwrap().steps.len(), 1);
        assert!(!recorded(&journal, std::slice::from_ref(&step)));
        changes::write_journal(&root, "s", &[Undo { dir: "saves/B/region".into(), ..step.clone() }]);
        assert!(!recorded(&journal, &[step]));
        let _ = fs::remove_dir_all(root);
    }

    /// A request during a region finishes that region, including all companions, but no other one.
    #[test]
    fn stop_and_write_errors_keep_the_world_recoverable() {
        for mode in ["stop", "journal", "temp", "backup", "open", "replace", "modified"] {
            let root = crate::testkit::game_folder(&format!("trim-{mode}-test"));
            let dim = root.join("saves/W");
            let batch = changes::backup_dir(&root).join("s");
            let original = region(&[(0, 2, zlib(b"house"), 7), (1, 2, zlib(b"trail"), 8)]);
            let mut seen = HashMap::new();
            for folder in FOLDERS {
                fs::create_dir_all(dim.join(folder)).unwrap();
                for x in 0..2 {
                    let p = dim.join(folder).join(format!("r.{x}.0.mca"));
                    fs::write(&p, &original).unwrap();
                    if folder == "region" {
                        let m = fs::metadata(p).unwrap();
                        seen.insert((x, 0), (m.len(), m.modified().ok()));
                    }
                }
            }
            let file = dim.join("region/r.0.0.mca");
            let stop = std::rc::Rc::new(std::cell::Cell::new(false));
            let signal = stop.clone();
            fs::create_dir_all(changes::backup_dir(&root)).unwrap();
            let log = batch.join("journal.json.part");
            let temp = region::temp_of(&file);
            match mode {
                "backup" => fs::write(&batch, b"busy").unwrap(),
                "temp" => fs::write(&temp, b"not ours").unwrap(),
                _ => {}
            }
            let mut n = 0;
            BEFORE_FILE.with(|f| *f.borrow_mut() = Some(Box::new(move || {
                n += 1;
                if n == 1 && mode == "stop" {
                    signal.set(true);
                }
                if n == 4 && mode == "journal" {
                    fs::create_dir(&log).unwrap();
                }
            })));
            let mut progress = Vec::new();
            let done = apply(&root, &dim, &bits(&[(1, 0), (33, 0)]), &seen, "s", || {
                if batch.join("journal.json").exists() {
                    if mode == "replace" {
                        let _ = fs::remove_file(&temp);
                    }
                    if mode == "modified" {
                        fs::write(&file, b"new save").unwrap();
                    }
                    return mode == "open";
                }
                false
            }, |n, _| {
                progress.push(n);
                stop.get()
            });
            BEFORE_FILE.with(|f| *f.borrow_mut() = None);
            if mode == "stop" || mode == "journal" {
                assert_eq!((done.chunks, done.steps.len()), (1, 3), "{mode}");
                assert_eq!(done.cancelled, mode == "stop");
                assert_eq!(done.skipped.len(), usize::from(mode == "journal"));
                if done.cancelled {
                    assert_eq!(progress, [0, 1]);
                }
                for folder in FOLDERS {
                    assert_ne!(fs::read(dim.join(folder).join("r.0.0.mca")).unwrap(), original);
                    assert_eq!(fs::read(dim.join(folder).join("r.1.0.mca")).unwrap(), original);
                }
            } else if matches!(mode, "open" | "replace" | "modified") {
                assert_eq!(done.stopped, mode == "open");
                assert!(done.steps.iter().all(|s| s.old.as_deref() != Some("r.0.0.mca")));
                assert!(!batch.join("saves/W/region/r.0.0.mca").exists());
                if mode == "open" {
                    assert!(done.chunks == 0 && changes::batch(&batch).is_none());
                }
                if mode == "modified" {
                    assert_eq!(fs::read(&file).unwrap(), b"new save");
                } else {
                    assert_eq!(fs::read(&file).unwrap(), original);
                }
            } else {
                assert!(!done.skipped.is_empty());
                assert_eq!(fs::read(&file).unwrap(), original);
                if mode == "temp" {
                    assert_eq!(fs::read(&temp).unwrap(), b"not ours");
                }
            }
            if !done.steps.is_empty() {
                assert_eq!(changes::batch(&batch).unwrap().steps.len(), done.steps.len());
                changes::restore(&root, &batch, "undo").unwrap();
            }
            for folder in FOLDERS {
                for x in 0..2 {
                    let path = dim.join(folder).join(format!("r.{x}.0.mca"));
                    if mode == "modified" && path == file {
                        assert_eq!(fs::read(path).unwrap(), b"new save", "undo must leave the game's later save alone");
                    } else {
                        assert_eq!(fs::read(path).unwrap(), original, "{mode}");
                    }
                }
            }
            let _ = fs::remove_dir_all(root);
        }
    }

    /// Closing between any two files of a trim leaves every
    /// file it moved to the backup in the journal, so the history puts the world back: before each file, each file of
    /// the batch is one of the journal's steps. A region's land, its big chunk and its creatures are three files.
    #[test]
    fn every_file_is_in_the_journal_at_once() {
        let root = crate::testkit::temp("trim-journal");
        let dim = root.join("saves/W/dimensions/minecraft/overworld");
        for f in FOLDERS {
            fs::create_dir_all(dim.join(f)).unwrap();
        }
        fs::write(dim.join("region/r.0.0.mca"), region(&[(0, 2, zlib(b"keep me"), 7), (1, 2, zlib(b"go"), 8), (33, 2 | 0x80, Vec::new(), 9)])).unwrap();
        fs::write(dim.join("region/c.1.1.mcc"), zlib(b"a very big chunk")).unwrap();
        fs::write(dim.join("entities/r.0.0.mca"), region(&[(0, 2, zlib(b"cow"), 7), (1, 2, zlib(b"zombie"), 8)])).unwrap();
        fs::write(dim.join("region/r.1.0.mca"), region(&[(0, 2, zlib(b"far"), 3), (2, 2, zlib(b"away"), 3)])).unwrap();
        let seen: HashMap<(i32, i32), (u64, Option<SystemTime>)> = [(0, 0), (1, 0)]
            .into_iter()
            .map(|(x, z)| {
                let m = fs::metadata(dim.join(format!("region/r.{x}.{z}.mca"))).unwrap();
                ((x, z), (m.len(), m.modified().ok()))
            })
            .collect();
        let batch = changes::backup_dir(&root).join("s");
        let looked = std::rc::Rc::new(std::cell::Cell::new(0));
        let (b, n) = (batch.clone(), looked.clone());
        BEFORE_FILE.with(|f| {
            *f.borrow_mut() = Some(Box::new(move || {
                let mut kept = Vec::new();
                let mut todo = vec![b.clone()];
                while let Some(d) = todo.pop() {
                    for e in fs::read_dir(&d).into_iter().flatten().flatten() {
                        let p = e.path();
                        if p.is_dir() {
                            todo.push(p);
                        } else if !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("journal.json")) {
                            kept.push(p.strip_prefix(&b).unwrap().to_string_lossy().replace('\\', "/"));
                        }
                    }
                }
                let steps = changes::batch(&b).map(|b| b.steps).unwrap_or_default();
                let listed: Vec<String> = steps.iter().filter_map(|s| Some(format!("{}/{}", s.dir, s.old.as_ref()?))).collect();
                for k in &kept {
                    assert!(listed.contains(k), "{k} is in the backup, not in the journal: {listed:?}");
                }
                n.set(n.get() + 1);
            }))
        });
        let gone = bits(&[(1, 0), (1, 1), (33, 0)]);
        let done = apply(&root, &dim, &gone, &seen, "s", || false, |_, _| false);
        BEFORE_FILE.with(|f| *f.borrow_mut() = None);
        assert!(done.skipped.is_empty(), "{:?}", done.skipped);
        assert_eq!(looked.get(), 4, "the first region's land, its .mcc, its creatures; the second's land");
        assert_eq!(changes::batch(&batch).unwrap().steps.len(), 3, "the second region had none of its chunks to take");
        let _ = fs::remove_dir_all(&root);
    }

    /// A file that changed since the world was read, and a world the game opened meanwhile: left alone.
    #[test]
    fn changed_or_open_worlds_are_left_alone() {
        let root = crate::testkit::temp("trim-changed");
        let dim = root.join("saves/W");
        fs::create_dir_all(dim.join("region")).unwrap();
        let land = region(&[(0, 2, zlib(b"a"), 1), (1, 2, zlib(b"b"), 1)]);
        fs::write(dim.join("region/r.0.0.mca"), &land).unwrap();
        let gone = bits(&[(1, 0)]);
        let stale: HashMap<(i32, i32), (u64, Option<SystemTime>)> = [((0, 0), (1, None))].into();
        let done = apply(&root, &dim, &gone, &stale, "s1", || false, |_, _| false);
        assert_eq!(done.skipped, vec![("r.0.0.mca".to_string(), Skip::Changed)]);
        let m = fs::metadata(dim.join("region/r.0.0.mca")).unwrap();
        let seen: HashMap<(i32, i32), (u64, Option<SystemTime>)> = [((0, 0), (m.len(), m.modified().ok()))].into();
        let done = apply(&root, &dim, &gone, &seen, "s2", || true, |_, _| false);
        assert!(done.stopped && done.steps.is_empty());
        assert_eq!(fs::read(dim.join("region/r.0.0.mca")).unwrap(), land);
        let _ = fs::remove_dir_all(&root);
    }

    /// A made-up world's land where players stayed here and there, some by the regions' edges, with regions missing
    /// between them: the margin is every chunk of the regions read within `r` of such a chunk, a square around each,
    /// as a plain search over each chunk finds it, for margins short and long, within a region and over several.
    #[test]
    fn the_margin_is_a_square_around_where_players_stayed() {
        let mut areas: HashMap<(i32, i32), Box<Area>> = HashMap::new();
        let mut seed = 7u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        for rx in -3..=2 {
            for rz in -2..=2 {
                if (rx + rz) % 3 == 0 && rx != 0 {
                    continue; // a hole: nothing read there
                }
                let mut a = area(&(0..1024).map(|i| (i, 0, 0)).collect::<Vec<_>>());
                for _ in 0..3 {
                    a.inhabited[next() % 1024] = 2 * MINUTE as u32;
                }
                areas.insert((rx, rz), a);
            }
        }
        // By the edges and corners of a region, and a minute short of the time.
        let a = areas.get_mut(&(0, 0)).unwrap();
        for i in [0, 31, 32 * 31, 1023, 32 * 15] {
            a.inhabited[i] = MINUTE as u32;
        }
        a.inhabited[500] = MINUTE as u32 - 1;
        let stayed: Vec<Pos> = areas.iter().flat_map(|(&(rx, rz), a)| (0..1024).filter(|&i| a.inhabited[i] >= MINUTE as u32).map(move |i| (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32))).collect();
        assert!(stayed.len() > 60);
        for r in [1, 2, 7, 15, 16, 17, 31, 32, 33, 40, 70] {
            let got = around(&areas, MINUTE, r);
            for &(rx, rz) in areas.keys() {
                for i in 0..1024 {
                    let at = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
                    let near = stayed.iter().any(|s| (s.0 - at.0).abs() <= r && (s.1 - at.1).abs() <= r);
                    assert_eq!(got.get(&(rx, rz)).is_some_and(|b| b.get(i)), near, "margin {r}, chunk {at:?}");
                }
            }
            assert!(got.keys().all(|k| areas.contains_key(k)), "only the regions read");
        }
        assert!(around(&areas, 100 * MINUTE, 5).is_empty(), "nobody stayed that long");
    }

    /// The usual way's rule: what players hardly saw goes only farther than the margin from where they stayed this long;
    /// nearer, finished land stays (its reason in `played`) and the unfinished edges still go. The age, the marks, the
    /// finds, what was pinned and picked by hand count as without a margin; a margin of 0 is the rule without one.
    #[test]
    fn the_margin_keeps_the_land_around_where_players_stayed() {
        let mut all: Vec<(usize, u32, u8)> = (0..1024).map(|i| (i, 0, 0)).collect();
        all[10 * 32 + 10].1 = 3 * MINUTE as u32; // players stayed at (10, 10)
        all[10 * 32 + 12].1 = MINUTE as u32 / 2; // half a minute: no place of its own
        let mut a = area(&all);
        a.state[10 * 32 + 14] = HERE | READ; // unfinished, near
        a.saved = [100; 1024];
        a.saved[10 * 32 + 25] = 118; // far, saved two days before day 120
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), a), ((5, 0), area(&[(0, 0, 0)]))].into();
        let rules = |margin| Rules { minutes: 1, radius: 0, opened: true, margin, today: 100, ..Default::default() };
        let p = plan(&areas, &[], &rules(5));
        for (x, z) in [(10, 10), (5, 5), (15, 15), (12, 10), (10, 15)] {
            assert!(!p.goes((x, z)) && (p.played[&(0, 0)].get(x as usize + 32 * z as usize)), "near: stays ({x}, {z})");
        }
        assert!(p.goes((14, 10)), "unfinished: goes, as the gentle way takes it");
        for at in [(16, 10), (4, 4), (10, 16), (31, 31), (160, 0)] {
            assert!(p.goes(at), "farther than the margin: goes {at:?}");
        }
        assert!(!p.played.contains_key(&(5, 0)), "a region far from where players stayed has no margin");
        assert_eq!(p.chunks, 1024 + 1 - 11 * 11 + 1);
        let without = plan(&areas, &[], &rules(0));
        assert!(without.played.is_empty() && without.goes((5, 5)) && !without.goes((10, 10)) && without.chunks == 1024 + 1 - 1);
        // An age, a mark and a find, a pin and a pick by hand, with the margin.
        let player = mark(16 * 30, 16 * 30);
        let r = Rules { age: 7, today: 120, keep: [(20, 20)].into(), cut: [(9, 9)].into(), radius: 1, ..rules(5) };
        let p = plan(&areas, &[&player], &r);
        assert!(!p.goes((25, 10)) && p.goes((26, 10)), "saved two days ago: kept by the age");
        assert!(!p.goes((30, 30)) && !p.goes((29, 29)) && p.goes((28, 28)), "the player's mark keeps its own around");
        assert!(!p.goes((20, 20)) && p.goes((9, 9)), "pinned stays, picked goes");
        assert_eq!(p.warned(), 0, "near where players stayed is no warning by itself");
        // The edges' rule and no time: no margin.
        assert!(plan(&areas, &[], &Rules { edges: true, ..rules(5) }).played.is_empty());
        assert!(plan(&areas, &[], &Rules { minutes: 0, ..rules(5) }).played.is_empty());
    }

    /// How long a plan of a big world takes with the margin and without it: 702 regions full of chunks (718 848), players
    /// along two long trails and at a few bases. Run by hand: `cargo test --profile fast plan_speed -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn plan_speed() {
        let mut areas: HashMap<(i32, i32), Box<Area>> = HashMap::new();
        for rx in -13..13 {
            for rz in -13..14 {
                let mut a = area(&(0..1024).map(|i| (i, 0, 0)).collect::<Vec<_>>());
                for i in 0..1024 {
                    let (x, z) = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
                    let base = [(0, 0), (200, -150), (-300, 250)].iter().any(|b| (x - b.0).abs() < 8 && (z - b.1).abs() < 8);
                    let trail = (x - z).abs() < 4 || (z + 2 * x).abs() < 3;
                    a.inhabited[i] = if base { 30 * MINUTE as u32 } else if trail { 2 * MINUTE as u32 } else { (i % 7) as u32 * 100 };
                }
                areas.insert((rx, rz), a);
            }
        }
        let chunks: usize = areas.values().map(|a| (0..1024).filter(|&i| a.state[i] & HERE != 0).count()).sum();
        println!("regions {}, chunks {chunks}", areas.len());
        for margin in [0, 12, 32, 128, 218, 1024] {
            let rules = Rules { minutes: 1, radius: 3, opened: true, margin, ..Default::default() };
            let mut times: Vec<f64> = (0..7)
                .map(|_| {
                    let t = std::time::Instant::now();
                    let p = plan(&areas, &[], &rules);
                    std::hint::black_box(p.chunks);
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            let p = plan(&areas, &[], &rules);
            let alone = (0..7)
                .map(|_| {
                    let t = std::time::Instant::now();
                    std::hint::black_box(around(&areas, MINUTE, margin.max(1)).len());
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .fold(f64::INFINITY, f64::min);
            println!("margin {margin:>4}: plan median {:.1} ms, min {:.1} ms; the margin alone min {alone:.1} ms; {} of {} go", times[3], times[0], p.chunks, p.all);
        }
    }

    #[test]
    fn freed_bytes() {
        let a = area(&[(0, 0, 0), (1, 0, 0), (2, 0, 0)]);
        assert_eq!(freed(&a, |i| i == 1), region::SECTOR as u64);
        assert_eq!(freed(&a, |_| true), a.len);
        assert_eq!(freed(&a, |_| false), 0);
    }
}
