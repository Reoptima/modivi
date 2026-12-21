//! Nether portals as the game finds them (Java Edition 26.3, its code read with javap): where a portal leads, which
//! portal the game takes there, and what a plan of portals to build and to break does («Где строить портал»). The logic
//! only: the window's part is `portal_view.rs` (the map, the cards) and `view3d/plan_view.rs`.
//!
//! - Where a portal leads (`NetherPortalBlock.getPortalDestination`): where the player stands in it, x and z ÷ 8 into
//!   the Nether and × 8 out of it, the height as it is; kept inside the world border there (`WorldBorder.clampToBounds`)
//!   and rounded down to a block. Along a portal one stands from 0.3 into its first block to 0.3 short of its last
//!   block's end (the body is 0.6 wide), across it wherever the body touches the portal's thin middle: a wide portal,
//!   and any portal out of the Nether, leads to more than one block.
//! - Which portal the game takes there (`PortalForcer.findClosestPortalPosition`): of the portal blocks it knows, in a
//!   square 16 blocks each way in the Nether and 128 in the Overworld, at any height, inside the border, the nearest by
//!   x, y and z together; of two as near, the lower. None: it builds a new one near the place.
//! - Which blocks it knows (`PoiManager.ensureLoadedAndValid`): its records in `poi/`. A section of them that is missing
//!   or not valid is made again from the blocks first; a valid one is believed, so a portal block without its record
//!   there is not found (a world changed by a program, not by the game).
//! - Pairs are not kept: each way through is a new search, so the way back may lead to a third portal.

use crate::world::chunk;
use crate::world::cut::Pos;
use crate::world::marks::{NETHER, OVERWORLD};
use crate::world::nbt::{self, Tag};
use crate::world::region;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::SystemTime;

/// How far the game looks for a portal around the place one comes to, each way: in the Overworld, in the Nether
/// (`PortalForcer`).
pub const REACH: [i32; 2] = [128, 16];

/// The widest and highest a portal's opening may be (`PortalShape`, 21): all of a portal is this near any of its blocks.
const SPAN: i32 = 21;

/// The name of a portal's block.
const NAME: &str = "minecraft:nether_portal";

/// The side of a dimension in pairs of them (`REACH`, `Known`): the Overworld 0, the Nether 1.
pub fn side(nether: bool) -> usize {
    usize::from(nether)
}

/// Into the Nether (true) or out of it (false) from dimension `id`; None for the End and mods' dimensions.
pub fn way(id: &str) -> Option<bool> {
    match id {
        OVERWORLD => Some(true),
        NETHER => Some(false),
        _ => None,
    }
}

/// The way a portal's opening runs: along x (its blocks one after another in x, at one z) or along z.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Axis {
    #[default]
    X,
    Z,
}

impl Axis {
    /// The coordinate along it (x 0, z 2), and across it.
    pub fn along(self) -> usize {
        match self {
            Axis::X => 0,
            Axis::Z => 2,
        }
    }

    pub fn across(self) -> usize {
        2 - self.along()
    }
}

/// A portal's opening: its blocks from `lo` to `hi`, both in; one block thick across its axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Opening {
    pub axis: Axis,
    pub lo: [i32; 3],
    pub hi: [i32; 3],
}

impl Opening {
    /// The smallest portal, 2 × 3 in a frame of 4 × 5, as the game builds one: its lowest block at `at`, the other
    /// one east of it (along x) or south (along z).
    pub fn small(at: [i32; 3], axis: Axis) -> Opening {
        let mut hi = [at[0], at[1] + 2, at[2]];
        hi[axis.along()] += 1;
        Opening { axis, lo: at, hi }
    }

    /// How wide (along its axis) and how high.
    pub fn size(&self) -> (i32, i32) {
        let a = self.axis.along();
        (self.hi[a] - self.lo[a] + 1, self.hi[1] - self.lo[1] + 1)
    }

    pub fn holds(&self, b: [i32; 3]) -> bool {
        (0..3).all(|k| (self.lo[k]..=self.hi[k]).contains(&b[k]))
    }

    /// Its block nearest to `to`: each coordinate on its own.
    pub fn nearest(&self, to: [i32; 3]) -> [i32; 3] {
        std::array::from_fn(|k| to[k].clamp(self.lo[k], self.hi[k]))
    }

    #[cfg(test)]
    pub fn blocks(&self) -> Vec<[i32; 3]> {
        let (lo, hi) = (self.lo, self.hi);
        (lo[0]..=hi[0]).flat_map(|x| (lo[1]..=hi[1]).flat_map(move |y| (lo[2]..=hi[2]).map(move |z| [x, y, z]))).collect()
    }
}

/// How far apart two blocks are, squared (`Vec3i.distSqr`: x, y and z together).
fn dist2(a: [i32; 3], b: [i32; 3]) -> i64 {
    (0..3).map(|k| (a[k] as i64 - b[k] as i64).pow(2)).sum()
}

/// Blocks from `lo` to `hi` (x, z; both in), at any height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub lo: [i32; 2],
    pub hi: [i32; 2],
}

impl Area {
    pub fn of(o: &Opening) -> Area {
        Area { lo: [o.lo[0], o.lo[2]], hi: [o.hi[0], o.hi[2]] }
    }

    /// The square of `r` blocks each way around block `at`.
    pub fn around(at: [i32; 3], r: i32) -> Area {
        Area { lo: [at[0] - r, at[2] - r], hi: [at[0] + r, at[2] + r] }
    }

    fn grown(self, by: i32) -> Area {
        Area { lo: [self.lo[0] - by, self.lo[1] - by], hi: [self.hi[0] + by, self.hi[1] + by] }
    }

    pub fn meets(&self, o: &Opening) -> bool {
        o.lo[0] <= self.hi[0] && o.hi[0] >= self.lo[0] && o.lo[2] <= self.hi[1] && o.hi[2] >= self.lo[1]
    }

    /// Its first and last chunk.
    pub fn chunks(&self) -> (Pos, Pos) {
        ((self.lo[0] >> 4, self.lo[1] >> 4), (self.hi[0] >> 4, self.hi[1] >> 4))
    }
}

/// The farthest the border may be from the world's middle (`WorldBorder.absoluteMaxSize`).
const FARTHEST: f64 = 29_999_984.0;
/// How far inside its far edges the game keeps a place (`WorldBorder.clampVec3ToBound`: 1e-5 as a float).
const INSIDE: f64 = 9.999_999_747_378_752e-6;

/// A dimension's world border: x and z from `min` (in) to `max` (out), as the game has it (`WorldBorder`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Border {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Border {
    pub const WHOLE: Border = Border { min: [-FARTHEST; 2], max: [FARTHEST; 2] };

    /// A border `size` wide around (x, z) `center` (`StaticBorderExtent`: no farther out than the farthest).
    pub fn new(center: [f64; 2], size: f64) -> Border {
        let edge = |c: f64, d: f64| (c + d).clamp(-FARTHEST, FARTHEST);
        Border { min: [edge(center[0], -size / 2.0), edge(center[1], -size / 2.0)], max: [edge(center[0], size / 2.0), edge(center[1], size / 2.0)] }
    }

    /// A place (x, z) kept inside and rounded down to its block (`clampToBounds`).
    fn clamp(&self, v: [f64; 2]) -> [i32; 2] {
        std::array::from_fn(|k| {
            // `Mth.clamp`: below the least, the least; else at most the most.
            let x = if v[k] < self.min[k] { self.min[k] } else { v[k].min(self.max[k] - INSIDE) };
            x.floor() as i32
        })
    }

    /// Whether a block is inside (`isWithinBounds`: its corner).
    pub fn holds(&self, x: i32, z: i32) -> bool {
        let (x, z) = (x as f64, z as f64);
        x >= self.min[0] && x < self.max[0] && z >= self.min[1] && z < self.max[1]
    }

    /// The blocks inside along x (0) or z (1): the first and the last.
    fn blocks(&self, k: usize) -> (i32, i32) {
        (self.min[k].ceil() as i32, self.max[k].ceil() as i32 - 1)
    }
}

/// The border of the dimension in `dim` (of the world in `world`): its own file since 26.x
/// (`data/minecraft/world_border.dat`), the world's `level.dat` before (the same in each dimension then); the whole
/// world where neither tells.
pub fn border(world: &Path, dim: &Path) -> Border {
    let num = |t: &Tag, k: &str| t.get(k).and_then(Tag::num);
    if let Some(bytes) = nbt::gunzip_file(&dim.join("data").join("minecraft").join("world_border.dat"), 1 << 20)
        && let Some(root) = nbt::read(&bytes)
    {
        let d = root.get("data").unwrap_or(&root);
        if let (Some(x), Some(z), Some(size)) = (num(d, "center_x"), num(d, "center_z"), num(d, "size")) {
            return Border::new([x, z], size);
        }
    }
    if let Some(bytes) = nbt::gunzip_file(&world.join("level.dat"), 64 << 20)
        && let Some(d) = nbt::read(&bytes).as_ref().and_then(|r| r.get("Data"))
        && let (Some(x), Some(z), Some(size)) = (num(d, "BorderCenterX"), num(d, "BorderCenterZ"), num(d, "BorderSize"))
    {
        return Border::new([x, z], size);
    }
    Border::WHOLE
}

/// The blocks a portal leads to: x and z from `lo` to `hi` (both in), at height `y` (its opening's bottom, where one
/// stands in it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Targets {
    pub lo: [i32; 2],
    pub hi: [i32; 2],
    pub y: i32,
}

impl Targets {
    pub fn each(self) -> impl Iterator<Item = [i32; 3]> {
        (self.lo[0]..=self.hi[0]).flat_map(move |x| (self.lo[1]..=self.hi[1]).map(move |z| [x, self.y, z]))
    }

    /// The blocks the game looks in from any of them, with reach `r`.
    pub fn square(&self, r: i32) -> Area {
        Area { lo: self.lo, hi: self.hi }.grown(r)
    }
}

/// Where one's middle may be in `o` (x, z): the first place and the last. Along it from 0.3 into its first block to
/// 0.3 short of its last block's end (the body is 0.6 wide and stays out of the frame); across it wherever the body
/// touches the portal's thin middle (6/16 to 10/16 of the block): 0.075 to 0.925.
fn room(o: &Opening) -> ([f64; 2], [f64; 2]) {
    let (mut lo, mut hi) = ([0.0; 3], [0.0; 3]);
    let (a, c) = (o.axis.along(), o.axis.across());
    (lo[a], hi[a]) = (o.lo[a] as f64 + 0.3, o.hi[a] as f64 + 0.7);
    (lo[c], hi[c]) = (o.lo[c] as f64 + 0.075, o.hi[c] as f64 + 0.925);
    ([lo[0], lo[2]], [hi[0], hi[2]])
}

/// Where a middle at (x, z) is taken, into the Nether (`into`) or out of it, inside the border there.
fn carry(v: [f64; 2], into: bool, border: &Border) -> [i32; 2] {
    let s = if into { 0.125 } else { 8.0 }; // `DimensionType.getTeleportationScale`
    border.clamp([v[0] * s, v[1] * s])
}

/// Where portal `o` takes one, into the Nether (`into`) or out of it: from all the places one may stand in it.
pub fn targets(o: &Opening, into: bool, border: &Border) -> Targets {
    let (lo, hi) = room(o);
    Targets { lo: carry(lo, into, border), hi: carry(hi, into, border), y: o.lo[1] }
}

/// Where one standing in the middle of `o` is taken: the place to build a portal at, so that it is the nearest.
pub fn middle(o: &Opening, into: bool, border: &Border) -> [i32; 3] {
    let (lo, hi) = room(o);
    let [x, z] = carry([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0], into, border);
    [x, o.lo[1], z]
}

/// Where one stepping into `o` at (x, z) is taken.
pub fn target_at(o: &Opening, v: [f64; 2], into: bool, border: &Border) -> [i32; 3] {
    let (lo, hi) = room(o);
    let [x, z] = carry([v[0].clamp(lo[0], hi[0]), v[1].clamp(lo[1], hi[1])], into, border);
    [x, o.lo[1], z]
}

/// A lit portal: the box round its blocks, and which of them the game finds.
#[derive(Clone, Debug, PartialEq)]
pub struct Portal {
    pub at: Opening,
    pub found: Found,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// The box is all portal, and the game finds every block of it.
    All,
    /// Only these: a portal that is not a whole box (a world changed by a program), or one with blocks the game has
    /// no record of. None of them: the game does not see this portal at all.
    Some(Vec<[i32; 3]>),
}

impl Portal {
    /// A portal one builds: the game finds all of it.
    pub fn new(at: Opening) -> Portal {
        Portal { at, found: Found::All }
    }

    /// The game finds none of its blocks.
    pub fn unseen(&self) -> bool {
        matches!(&self.found, Found::Some(b) if b.is_empty())
    }

    /// Its block the game takes for `to`, with reach `r` inside `border`: how far (squared) and how high it is, and
    /// which; None when none of its blocks it finds is in the square.
    fn nearest(&self, to: [i32; 3], r: i32, border: &Border) -> Option<(i64, i32, [i32; 3])> {
        let fits = |b: &[i32; 3]| (b[0] - to[0]).abs() <= r && (b[2] - to[2]).abs() <= r && border.holds(b[0], b[2]);
        let best = match &self.found {
            // Its box less what is past the border: the nearest block of that is the nearest of all that count.
            Found::All => {
                let ((x0, x1), (z0, z1)) = (border.blocks(0), border.blocks(1));
                let (lo, hi) = (&self.at.lo, &self.at.hi);
                let o = Opening { lo: [lo[0].max(x0), lo[1], lo[2].max(z0)], hi: [hi[0].min(x1), hi[1], hi[2].min(z1)], ..self.at };
                if o.lo[0] > o.hi[0] || o.lo[2] > o.hi[2] {
                    return None;
                }
                Some(o.nearest(to)).filter(fits)
            }
            Found::Some(blocks) => blocks.iter().filter(|b| fits(b)).min_by_key(|b| (dist2(**b, to), b[1])).copied(),
        }?;
        Some((dist2(best, to), best[1], best))
    }
}

/// What the game does at a place it takes one to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Take {
    /// It takes this portal.
    Portal(Opening),
    /// There is none in reach: it builds a new one near the place.
    New,
    /// Two or more are as near and as low: which one, the order the game keeps them in decides.
    Either(Vec<Opening>),
}

/// What the game does at block `to`, among `portals` (with reach `r` and the border there).
pub fn take<'a>(to: [i32; 3], r: i32, border: &Border, portals: impl IntoIterator<Item = &'a Portal>) -> Take {
    let (mut best, mut who): (Option<(i64, i32)>, Vec<Opening>) = (None, Vec::new());
    for p in portals {
        let Some((d, y, _)) = p.nearest(to, r, border) else { continue };
        match best.map(|b| (d, y).cmp(&b)) {
            None | Some(std::cmp::Ordering::Less) => (best, who) = (Some((d, y)), vec![p.at]),
            Some(std::cmp::Ordering::Equal) if !who.contains(&p.at) => who.push(p.at),
            _ => {}
        }
    }
    match who.len() {
        0 => Take::New,
        1 => Take::Portal(who[0]),
        _ => {
            who.sort();
            Take::Either(who)
        }
    }
}

/// Where a portal leads: the blocks it takes one to, and what the game does there, in order along the portal from its
/// west (or north) end; one way for most portals, more where it depends on the place one stands at.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Leads {
    pub to: Targets,
    pub ways: Vec<Way>,
}

/// One of them: what the game does, and where along the other side (x or z of the blocks) it does it: first, last.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub take: Take,
    pub from: i32,
    pub till: i32,
}

impl Leads {
    /// What the game does from anywhere in the portal, when it is one thing.
    pub fn only(&self) -> Option<&Take> {
        (self.ways.len() == 1).then(|| &self.ways[0].take)
    }

    /// Two ways, each from one end of the portal: «у западного края — …, у восточного — …».
    pub fn by_ends(&self) -> bool {
        self.ways.len() == 2 && self.ways[0].till < self.ways[1].from
    }

    /// The portals it may take.
    pub fn portals(&self) -> impl Iterator<Item = Opening> + '_ {
        self.ways.iter().flat_map(|w| match &w.take {
            Take::Portal(o) => vec![*o],
            Take::Either(v) => v.clone(),
            Take::New => Vec::new(),
        })
    }
}

/// What the game does at each of targets `t` (of a portal along `axis`), among `portals`.
fn ways(t: Targets, axis: Axis, r: i32, border: &Border, portals: &[&Portal]) -> Leads {
    let mut ways: Vec<Way> = Vec::new();
    for to in t.each() {
        let take = take(to, r, border, portals.iter().copied());
        let along = to[axis.along()];
        match ways.iter_mut().find(|w| w.take == take) {
            Some(w) => (w.from, w.till) = (w.from.min(along), w.till.max(along)),
            None => ways.push(Way { take, from: along, till: along }),
        }
    }
    ways.sort_by_key(|w| (w.from, w.till));
    Leads { to: t, ways }
}

/// A portal block as read: where, its axis, and whether the game finds it (its record in `poi/`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub at: [i32; 3],
    pub axis: Axis,
    pub seen: bool,
}

/// A file's size and time when read, to tell whether it changed since.
pub type Stamp = Option<(u64, SystemTime)>;

pub fn stamp(path: &Path) -> Stamp {
    let m = std::fs::metadata(path).ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// The two files of a region a portal is read from: its land and its `poi/` records.
fn files(dim: &Path, (rx, rz): Pos) -> [std::path::PathBuf; 2] {
    let name = format!("r.{rx}.{rz}.mca");
    [dim.join("region").join(&name), dim.join("poi").join(&name)]
}

/// Chunks read: the portal blocks of each (most have none), the regions' files as they were; what could not be read
/// now (a file busy), to be asked for again.
#[derive(Debug, Default)]
pub struct Got {
    pub chunks: Vec<(Pos, Vec<Block>)>,
    pub files: Vec<(Pos, [Stamp; 2])>,
    pub failed: Vec<Pos>,
}

/// What is known of one dimension's portals: the chunks read, the portals in them, the border.
#[derive(Debug, Default)]
pub struct Known {
    pub border: Option<Border>,
    chunks: HashMap<Pos, Vec<Block>>,
    portals: Vec<Portal>,
    files: HashMap<Pos, [Stamp; 2]>,
}

impl Known {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.border.is_none()
    }

    /// Takes in chunks read; the portals are made again.
    pub fn add(&mut self, got: Got) {
        self.files.extend(got.files);
        self.chunks.extend(got.chunks);
        self.group();
    }

    /// Forgets the regions whose files changed since: read again when wanted.
    pub fn forget(&mut self, regions: &[Pos]) {
        if regions.is_empty() {
            return;
        }
        self.chunks.retain(|c, _| !regions.contains(&(c.0 >> 5, c.1 >> 5)));
        self.files.retain(|r, _| !regions.contains(r));
        self.group();
    }

    /// The regions read, and their files as they were then.
    pub fn stamps(&self) -> Vec<(Pos, [Stamp; 2])> {
        self.files.iter().map(|(k, v)| (*k, *v)).collect()
    }

    /// All the portals known.
    pub fn portals(&self) -> &[Portal] {
        &self.portals
    }

    /// The portal with block `at`.
    pub fn at(&self, at: [i32; 3]) -> Option<&Portal> {
        self.portals.iter().find(|p| p.at.holds(at))
    }

    /// The portals with a block in `area`; the chunks to read before they are all known go to `wants`.
    pub fn within(&self, area: Area, wants: &mut HashSet<Pos>) -> Vec<&Portal> {
        // A portal reaching into the area may lie mostly outside it: read that far round it.
        let (lo, hi) = area.grown(SPAN).chunks();
        for cx in lo.0..=hi.0 {
            for cz in lo.1..=hi.1 {
                if !self.chunks.contains_key(&(cx, cz)) {
                    wants.insert((cx, cz));
                }
            }
        }
        self.portals.iter().filter(|p| area.meets(&p.at)).collect()
    }

    /// The portals of the blocks read: blocks of one axis touching along it or up and down are one portal (side by
    /// side across it they are two: each has a frame of its own).
    fn group(&mut self) {
        let blocks: HashMap<[i32; 3], (Axis, bool)> = self.chunks.values().flatten().map(|b| (b.at, (b.axis, b.seen))).collect();
        let mut order: Vec<[i32; 3]> = blocks.keys().copied().collect();
        order.sort();
        let mut left: HashSet<[i32; 3]> = order.iter().copied().collect();
        self.portals.clear();
        for start in order {
            if !left.remove(&start) {
                continue;
            }
            let axis = blocks[&start].0;
            let (mut todo, mut all) = (vec![start], vec![start]);
            while let Some(b) = todo.pop() {
                for (k, d) in [(axis.along(), 1), (axis.along(), -1), (1, 1), (1, -1)] {
                    let mut n = b;
                    n[k] += d;
                    if blocks.get(&n).is_some_and(|v| v.0 == axis) && left.remove(&n) {
                        todo.push(n);
                        all.push(n);
                    }
                }
            }
            let lo = std::array::from_fn(|k| all.iter().map(|b| b[k]).min().unwrap_or(0));
            let hi = std::array::from_fn(|k| all.iter().map(|b| b[k]).max().unwrap_or(0));
            let at = Opening { axis, lo, hi };
            let mut seen: Vec<[i32; 3]> = all.iter().filter(|b| blocks[*b].1).copied().collect();
            let volume: i64 = (0..3).map(|k| (hi[k] - lo[k] + 1) as i64).product();
            let found = if seen.len() == all.len() && all.len() as i64 == volume {
                Found::All
            } else {
                seen.sort();
                Found::Some(seen)
            };
            self.portals.push(Portal { at, found });
        }
    }
}

/// The regions among `stamps` whose files are not as they were (the game saved them since).
pub fn changed(dim: &Path, stamps: &[(Pos, [Stamp; 2])]) -> Vec<Pos> {
    stamps.iter().filter(|(k, was)| files(dim, *k).iter().zip(was).any(|(f, w)| stamp(f) != *w)).map(|(k, _)| *k).collect()
}

/// Whether the bytes have the portal's name: a chunk without it has no portal, and is not taken apart.
fn named(bytes: &[u8]) -> bool {
    let name = NAME.as_bytes();
    bytes.windows(name.len()).any(|w| w == name)
}

/// A portal block as its chunk has it: where, along which axis.
type Gate = ([i32; 3], Axis);

/// The portal blocks of a chunk's NBT.
fn portal_blocks(bytes: &[u8], (cx, cz): Pos) -> Vec<Gate> {
    let Some(tag) = chunk::tree_3d(bytes) else { return Vec::new() }; // with the states: the axis
    // Each palette entry: 0 another block, 1 a portal along x, 2 along z (before 1.13, without a state: along x).
    let Some(blocks) = chunk::Blocks::with(&tag, &mut |n: &str, e: Option<&Tag>| match n {
        NAME if e.is_some_and(|e| chunk::state(e).split(',').any(|p| p == "axis=z")) => 2,
        NAME => 1,
        _ => 0,
    }) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for s in blocks.sections.iter().filter(|s| s.has(1) || s.has(2)) {
        for i in 0..4096 {
            let id = s.at(i);
            if id != 0 {
                let at = [cx * 16 + (i % 16) as i32, s.y * 16 + (i / 256) as i32, cz * 16 + (i / 16 % 16) as i32];
                out.push((at, if id == 2 { Axis::Z } else { Axis::X }));
            }
        }
    }
    out
}

/// A chunk's `poi/` sections: by their height (section y), whether each is valid and the portal blocks it records.
fn records(bytes: &[u8]) -> HashMap<i32, (bool, HashSet<[i32; 3]>)> {
    let mut out = HashMap::new();
    let Some(root) = nbt::read(bytes) else { return out };
    let Some(Tag::Compound(sections)) = root.get("Sections").map(Tag::unwrap) else { return out };
    for (name, s) in sections {
        let Some(y) = std::str::from_utf8(name).ok().and_then(|n| n.parse::<i32>().ok()) else { continue };
        let valid = s.get("Valid").and_then(Tag::int).is_some_and(|v| v != 0);
        let mut at = HashSet::new();
        for r in s.get("Records").map_or(&[][..], Tag::items) {
            if r.get("type").and_then(Tag::text).as_deref() != Some(NAME) {
                continue;
            }
            // [I; x, y, z] since 1.16, {X, Y, Z} before.
            let pos = r.get("pos").and_then(|p| {
                let of = |k: &str| p.get(k).and_then(Tag::int).map(|v| v as i32);
                p.ints().and_then(|v| <[i32; 3]>::try_from(v).ok()).or_else(|| Some([of("X")?, of("Y")?, of("Z")?]))
            });
            match pos {
                Some(p) => {
                    at.insert(p);
                }
                // A record not understood: the section is not believed, as if the game made it again.
                None => {
                    out.insert(y, (false, HashSet::new()));
                    continue;
                }
            }
        }
        out.entry(y).or_insert((valid, at));
    }
    out
}

/// Reads chunks `chunks` of the dimension in `dim`: the portal blocks of each, each with whether the game finds it. A
/// chunk the game has not made has none; one that cannot be read now (its file busy) goes to `failed`.
pub fn read(dim: &Path, chunks: &[Pos]) -> Got {
    let mut got = Got::default();
    let mut by_region: HashMap<Pos, Vec<Pos>> = HashMap::new();
    for &c in chunks {
        by_region.entry((c.0 >> 5, c.1 >> 5)).or_default().push(c);
    }
    let (mut bytes, mut buf) = (Vec::new(), Vec::new());
    for (key, list) in by_region {
        let [land, poi] = files(dim, key);
        let stamps = [stamp(&land), stamp(&poi)];
        // No file: no chunk of it is made, so none has a portal.
        let slots = match region::read_slots(&land) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                got.chunks.extend(list.into_iter().map(|c| (c, Vec::new())));
                got.files.push((key, stamps));
                continue;
            }
            Err(_) => {
                got.failed.extend(list);
                continue;
            }
        };
        let Ok(mut w) = region::Window::sized(&land, std::mem::take(&mut buf), 256 << 10) else {
            got.failed.extend(list);
            continue;
        };
        let slot = |c: Pos| slots[(c.0 & 31) as usize + 32 * (c.1 & 31) as usize];
        let mut order = list;
        order.sort_by_key(|&c| slot(c).offset); // along the file: one read serves several
        let mut found: Vec<(Pos, Vec<Gate>)> = Vec::new();
        for c in order {
            let blocks = if !slot(c).here() {
                Vec::new()
            } else {
                match region::read_raw(&mut w, slot(c), &dim.join("region"), c.0, c.1) {
                    Ok(raw) if region::unpack_into(&raw, &mut bytes).is_ok() && named(&bytes) => portal_blocks(&bytes, c),
                    // Unreadable as it lies (broken, or being written): the game cannot use it either.
                    _ => Vec::new(),
                }
            };
            found.push((c, blocks));
        }
        buf = w.into_buf();
        // The records of the chunks that have portals.
        let poi_slots = region::read_slots(&poi).ok();
        let mut pw = poi_slots.as_ref().and_then(|_| region::Window::sized(&poi, Vec::new(), 64 << 10).ok());
        for (c, blocks) in found {
            let mut recs = HashMap::new();
            if !blocks.is_empty()
                && let (Some(slots), Some(pw)) = (poi_slots.as_ref(), pw.as_mut())
            {
                let s = slots[(c.0 & 31) as usize + 32 * (c.1 & 31) as usize];
                if s.here()
                    && let Ok(raw) = region::read_raw(pw, s, &dim.join("poi"), c.0, c.1)
                    && region::unpack_into(&raw, &mut bytes).is_ok()
                {
                    recs = records(&bytes);
                }
            }
            // A section missing or not valid is made again from the blocks before the game looks: those are found.
            let seen = |b: [i32; 3]| match recs.get(&b[1].div_euclid(16)) {
                Some((true, at)) => at.contains(&b),
                _ => true,
            };
            got.chunks.push((c, blocks.into_iter().map(|(at, axis)| Block { at, axis, seen: seen(at) }).collect()));
        }
        got.files.push((key, stamps));
    }
    got
}

/// A plan («Где строить портал»): the portal one wants (`place`, in the Nether or the Overworld), standing already
/// (`built`) or to be built; the portal one will build on the other side (`own`); the portals one will break, on either
/// side (in the Nether, the portal).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub nether: bool,
    pub place: Opening,
    pub built: bool,
    pub own: Option<Opening>,
    pub gone: Vec<(bool, Opening)>,
}

impl Plan {
    /// The portals it builds: (side, portal).
    fn adds(&self) -> impl Iterator<Item = (usize, Opening)> + '_ {
        let place = (!self.built).then_some((side(self.nether), self.place));
        place.into_iter().chain(self.own.map(|o| (side(!self.nether), o)))
    }

    /// The place moved, and `v` is what the game does with it now: a portal to break that no square the game looks in
    /// has any more is let go (the card ticks «Уберу» only in those: nothing could untick it), and so is the own portal
    /// out of the square there (built for the place before, the game would not find it).
    pub fn keep_near(&mut self, v: &Verdict) {
        let (nether, here, there) = (self.nether, side(self.nether), side(!self.nether));
        let far = v.there.to.square(REACH[there]);
        let near: Vec<Area> = v.back.iter().map(|(_, l)| l.to.square(REACH[here])).collect();
        self.gone.retain(|(n, o)| if *n == nether { near.iter().any(|a| a.meets(o)) } else { far.meets(o) });
        self.own = self.own.filter(|o| far.meets(o));
    }
}

/// What the game will do with a plan.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Verdict {
    pub there: Leads,                // from the place to the other side
    pub back: Vec<(Opening, Leads)>, // from each portal it takes there, back
    pub fix: Option<Fix>,            // the next step to a pair, when it is not one
    pub changes: Vec<Change>,        // other portals that will lead elsewhere
}

impl Verdict {
    /// The place leads to one portal, and that one back to the place.
    pub fn meets(&self, place: &Opening) -> bool {
        match self.there.only() {
            Some(Take::Portal(q)) => self.back.iter().any(|(o, l)| o == q && l.only() == Some(&Take::Portal(*place))),
            _ => false,
        }
    }
}

/// The next step to a pair: build a portal there, or break this one (in the Nether?).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    Build(Opening),
    Break(bool, Opening),
}

/// A portal that will lead elsewhere with the plan: where it leads now, and then.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub nether: bool,
    pub portal: Opening,
    pub was: Vec<Take>,
    pub will: Vec<Take>,
}

/// What a plan needs that is not read yet: chunks of each side, the borders.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wants {
    pub chunks: [HashSet<Pos>; 2],
    pub border: [bool; 2],
}

impl Wants {
    pub fn none(&self) -> bool {
        self.chunks.iter().all(HashSet::is_empty) && !self.border.iter().any(|&b| b)
    }

    pub fn take_in(&mut self, other: Wants) {
        for s in 0..2 {
            self.chunks[s].extend(other.chunks[s].iter().copied());
            self.border[s] |= other.border[s];
        }
    }
}

/// The world as plans would have it (the planner's place, or both places of «Дорога через Незер»): what is known of both
/// sides, with the portals they build and without those they break; what it needs and is not read yet.
struct World<'a> {
    known: [&'a Known; 2],
    added: [Vec<Portal>; 2],
    gone: [Vec<Opening>; 2],
    wants: Wants,
}

impl<'a> World<'a> {
    fn new(known: [&'a Known; 2], plans: &[&Plan]) -> World<'a> {
        let mut w = World { known, added: Default::default(), gone: Default::default(), wants: Wants::default() };
        for p in plans {
            for (s, o) in p.adds() {
                w.added[s].push(Portal::new(o));
            }
            for &(n, o) in &p.gone {
                w.gone[side(n)].push(o);
            }
        }
        w
    }

    fn border(&mut self, s: usize) -> Border {
        self.known[s].border.unwrap_or_else(|| {
            self.wants.border[s] = true;
            Border::WHOLE
        })
    }

    /// The portals of side `s` with a block in `area`.
    fn within(&mut self, s: usize, area: Area) -> Vec<&Portal> {
        let known = self.known[s];
        let found = known.within(area, &mut self.wants.chunks[s]);
        let gone = &self.gone[s];
        found.into_iter().filter(|p| !gone.contains(&p.at)).chain(self.added[s].iter().filter(|p| area.meets(&p.at))).collect()
    }

    /// Where portal `o` of the Nether (`nether`) or the Overworld leads.
    fn leads(&mut self, o: &Opening, nether: bool) -> Leads {
        let to = side(!nether);
        let border = self.border(to);
        let t = targets(o, !nether, &border);
        let portals = self.within(to, t.square(REACH[to]));
        ways(t, o.axis, REACH[to], &border, &portals)
    }

    /// Where the plan's place leads, and where each portal it takes there leads back.
    fn pair(&mut self, plan: &Plan) -> (Leads, Vec<(Opening, Leads)>) {
        let there = self.leads(&plan.place, plan.nether);
        let back = there.portals().collect::<Vec<_>>().into_iter().map(|q| (q, self.leads(&q, !plan.nether))).collect();
        (there, back)
    }
}

/// What the game will do with `plan`, as far as what is known tells, in a world that has the plans `with` too (the other
/// place of «Дорога через Незер»); `full`: also the next step to a pair and what else changes (a chunk's card needs
/// neither). What is still to be read for it is in the `Wants`.
pub fn judge(known: [&Known; 2], plan: &Plan, with: &[&Plan], full: bool) -> (Verdict, Wants) {
    let mut w = World::new(known, &[&[plan][..], with].concat());
    let (there, back) = w.pair(plan);
    let mut wants = w.wants;
    let mut v = Verdict { there, back, fix: None, changes: Vec::new() };
    if full {
        if !v.meets(&plan.place) {
            v.fix = fix(known, plan, with, &v, &mut wants);
        }
        v.changes = changes(known, plan, with, &v, &mut wants);
    }
    (v, wants)
}

/// The next step that makes `plan` a pair (`v`: what it does now): build a portal where the place leads, or break a
/// portal the way takes instead; the first that works, the least work first.
fn fix(known: [&Known; 2], plan: &Plan, with: &[&Plan], v: &Verdict, wants: &mut Wants) -> Option<Fix> {
    let (a, b) = (plan.nether, !plan.nether);
    let border = known[side(b)].border.unwrap_or(Border::WHOLE);
    let build = Opening::small(middle(&plan.place, b, &border), plan.place.axis);
    // What a plan does: whether it is a pair, the portals it takes there, and those the way back takes.
    let takes = |v: &Verdict| (v.there.portals().collect::<Vec<_>>(), v.back.iter().flat_map(|(_, l)| l.portals()).collect::<Vec<_>>());
    let mut look = |p: &Plan| {
        let mut w = World::new(known, &[&[p][..], with].concat());
        let (there, back) = w.pair(p);
        wants.take_in(w.wants);
        let v = Verdict { there, back, ..Default::default() };
        (v.meets(&p.place), takes(&v))
    };
    let with_own = Plan { own: Some(build), ..plan.clone() };
    let (built, built_takes) = look(&with_own);
    if plan.own != Some(build) && built {
        return Some(Fix::Build(build));
    }
    // Break what the way takes instead of the plan's portals: as the plan is, then with the portal built where the
    // place leads (whose first step is to build it).
    let standing = |s: usize, o: &Opening| known[s].portals().iter().any(|p| p.at == *o);
    let blockers = |p: &Plan, (there, back): &(Vec<Opening>, Vec<Opening>)| {
        let mut out: Vec<(bool, Opening)> = there.iter().filter(|o| Some(**o) != p.own && standing(side(b), o)).map(|o| (b, *o)).collect();
        out.extend(back.iter().filter(|o| **o != p.place && standing(side(a), o)).map(|o| (a, *o)));
        out.retain(|g| !p.gone.contains(g));
        out
    };
    for (base, now) in [(plan, takes(v)), (&with_own, built_takes)] {
        for g in blockers(base, &now) {
            let mut p = base.clone();
            p.gone.push(g);
            if look(&p).0 {
                return Some(if base.own == plan.own { Fix::Break(g.0, g.1) } else { Fix::Build(build) });
            }
        }
    }
    None
}

/// The portals other than the plan's own whose way changes with it (the plans `with` stay as they are): those that
/// reach the portals it builds and breaks, on the other side of each.
fn changes(known: [&Known; 2], plan: &Plan, with: &[&Plan], v: &Verdict, wants: &mut Wants) -> Vec<Change> {
    let (mut before, mut after) = (World::new(known, with), World::new(known, &[&[plan][..], with].concat()));
    let changed: Vec<(usize, Opening)> = plan.adds().chain(plan.gone.iter().map(|&(n, o)| (side(n), o))).collect();
    let skip: HashSet<Opening> = v.back.iter().map(|(o, _)| *o).chain([plan.place]).chain(plan.own).collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (s, x) in changed {
        let e_side = 1 - s;
        let area = reaching(&x, s);
        let es: Vec<Opening> = known[e_side].within(area, &mut after.wants.chunks[e_side]).iter().map(|p| p.at).collect();
        for e in es {
            if skip.contains(&e) || after.gone[e_side].contains(&e) || !seen.insert((e_side, e)) {
                continue;
            }
            let nether = e_side == 1;
            let (was, will) = (before.leads(&e, nether), after.leads(&e, nether));
            let takes = |l: &Leads| l.ways.iter().map(|w| w.take.clone()).collect::<Vec<_>>();
            if takes(&was) != takes(&will) {
                out.push(Change { nether, portal: e, was: takes(&was), will: takes(&will) });
            }
        }
    }
    wants.take_in(before.wants);
    wants.take_in(after.wants);
    out.sort_by_key(|c| (c.nether, c.portal));
    out
}

/// Where the portals are, on the other side of side `s`, whose way may reach portal `x` of side `s` (the square the game
/// looks in round `x`): into the Nether (`s` the Nether) those whose blocks ÷ 8 fall in it, out of it those whose
/// places × 8 do (8a + 2 … 8b + 5 along, 8c … 8c + 7 across), a little wider.
fn reaching(x: &Opening, s: usize) -> Area {
    let near = Area::of(x).grown(REACH[s]);
    if s == 1 {
        Area { lo: [near.lo[0] * 8, near.lo[1] * 8], hi: [near.hi[0] * 8 + 7, near.hi[1] * 8 + 7] }
    } else {
        Area { lo: [(near.lo[0] - 7).div_euclid(8), (near.lo[1] - 7).div_euclid(8)], hi: [near.hi[0].div_euclid(8), near.hi[1].div_euclid(8)] }
    }
}

/// Reads what `wants` asks of the dimensions in `dims` (the Overworld's, the Nether's) of the world in `world`, into
/// `known`: for a thread of its own (`through`, tests).
pub fn fetch(world: &Path, dims: [&Path; 2], known: &mut [Known; 2], wants: &Wants) {
    for s in 0..2 {
        if wants.border[s] {
            known[s].border = Some(border(world, dims[s]));
        }
        if !wants.chunks[s].is_empty() {
            let list: Vec<Pos> = wants.chunks[s].iter().copied().collect();
            let mut got = read(dims[s], &list);
            // What failed is taken as empty here: there is no later for a way through.
            got.chunks.extend(got.failed.drain(..).map(|c| (c, Vec::new())));
            known[s].add(got);
        }
    }
}

/// Where portal `o` of the Nether (`nether`) or the Overworld leads, by what is known; what is not read yet.
pub fn leads(known: [&Known; 2], o: &Opening, nether: bool) -> (Leads, Wants) {
    let mut w = World::new(known, &[]);
    let l = w.leads(o, nether);
    (l, w.wants)
}

/// Where one stepping into the portal block `at` of `from` comes out in `to` (`into`: into the Nether): the block of the
/// portal the game takes there that is nearest the place, else the place, where it builds one. Reads what it needs; for
/// a thread of its own.
pub fn through(world: &Path, from: &Path, to: &Path, at: [i32; 3], into: bool) -> [i32; 3] {
    let (f, t) = (side(!into), side(into));
    let mut dims = [from; 2];
    dims[t] = to;
    let mut known: [Known; 2] = Default::default();
    let mut out = at;
    for _ in 0..4 {
        let mut wants = Wants::default();
        let o = known[f].within(Area::around(at, 0), &mut wants.chunks[f]).into_iter().find(|p| p.at.holds(at)).map_or(Opening { axis: Axis::X, lo: at, hi: at }, |p| p.at);
        let border = known[t].border.unwrap_or_else(|| {
            wants.border[t] = true;
            Border::WHOLE
        });
        let place = target_at(&o, [at[0] as f64 + 0.5, at[2] as f64 + 0.5], into, &border);
        let found = known[t].within(Area::around(place, REACH[t]), &mut wants.chunks[t]);
        out = match take(place, REACH[t], &border, found) {
            Take::Portal(q) => q.nearest(place),
            Take::Either(v) => v[0].nearest(place),
            Take::New => place,
        };
        if wants.none() {
            break;
        }
        fetch(world, dims, &mut known, &wants);
    }
    out
}

/// What a block is to one building a portal, by its name and state (a mod's block is taken as solid: a guess).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Room,
    Water,
    Lava,
    Solid,
}

/// Room for a portal: the game's own `#replaceable` blocks (26.3) without its liquids, the portal itself, and the small
/// flowers one picks by hand.
const ROOM: &[&str] = &[
    "air", "cave_air", "void_air", "light", "structure_void", "short_grass", "tall_grass", "fern", "large_fern", "dead_bush", "bush", "red_shrub", "short_dry_grass", "tall_dry_grass", "fire", "soul_fire", "snow", "vine",
    "glow_lichen", "resin_clump", "warped_roots", "nether_sprouts", "crimson_roots", "leaf_litter", "hanging_roots", "nether_portal", "dandelion", "golden_dandelion", "open_eyeblossom", "closed_eyeblossom", "poppy",
    "blue_orchid", "allium", "azure_bluet", "red_tulip", "orange_tulip", "white_tulip", "pink_tulip", "oxeye_daisy", "cornflower", "lily_of_the_valley", "torchflower",
];
const WATERY: &[&str] = &["water", "bubble_column", "seagrass", "tall_seagrass", "kelp", "kelp_plant"];

pub fn stuff(name: &str, state: &str) -> Stuff {
    let Some(path) = name.strip_prefix("minecraft:") else { return Stuff::Solid };
    if WATERY.contains(&path) || state.split(',').any(|p| p == "waterlogged=true") {
        Stuff::Water
    } else if path == "lava" {
        Stuff::Lava
    } else if ROOM.contains(&path) {
        Stuff::Room
    } else {
        Stuff::Solid
    }
}

/// A column of blocks as stuff: the height of its first, and each from there up.
type Column = (i32, Vec<Stuff>);

/// Columns of blocks read by (x, z).
type Columns = HashMap<(i32, i32), Column>;

/// Columns `cols` (x, z) of chunk `at` of the dimension in `dim`, those in it; and how long players were near it. None:
/// the chunk is not made, or cannot be read.
fn columns(dim: &Path, at: Pos, cols: &[(i32, i32)]) -> Option<(Columns, u64)> {
    let dir = dim.join("region");
    let path = dir.join(format!("r.{}.{}.mca", at.0 >> 5, at.1 >> 5));
    let slot = region::read_slots(&path).ok()?[(at.0 & 31) as usize + 32 * (at.1 & 31) as usize];
    let mut w = region::Window::sized(&path, Vec::new(), 64 << 10).ok()?;
    let raw = region::read_raw(&mut w, slot, &dir, at.0, at.1).ok()?;
    let bytes = region::unpack(&raw).ok()?;
    let tag = chunk::tree_3d(&bytes)?; // keeps the names inside `Properties`: `waterlogged`
    let mut kinds: Vec<Stuff> = Vec::new();
    let blocks = chunk::Blocks::with(&tag, &mut |n: &str, e: Option<&Tag>| {
        kinds.push(stuff(n, &e.map(chunk::state).unwrap_or_default()));
        (kinds.len() - 1).min(u16::MAX as usize) as u16
    })?;
    let inhabited = tag.get("Level").unwrap_or(&tag).get("InhabitedTime").and_then(Tag::int).unwrap_or(0).max(0) as u64;
    let (lo, hi) = (blocks.min_y(), blocks.max_y());
    let mut out = HashMap::new();
    for &(x, z) in cols.iter().filter(|(x, z)| (x >> 4, z >> 4) == at) {
        let (bx, bz) = (x.rem_euclid(16) as usize, z.rem_euclid(16) as usize);
        let col = (lo..=hi).map(|y| blocks.block(bx, y, bz).and_then(|k| kinds.get(k as usize).copied()).unwrap_or(Stuff::Room)).collect();
        out.insert((x, z), (lo, col));
    }
    Some((out, inhabited))
}

/// The stuff at height `y` of a column; above and below it, room.
fn at_y(c: &Column, y: i32) -> Stuff {
    usize::try_from(y - c.0).ok().and_then(|i| c.1.get(i).copied()).unwrap_or(Stuff::Room)
}

/// Where portal `o` would stand on a floor: the height one stands at in it (its opening's bottom), the nearest to its
/// own height within 16 blocks, the lower of two as near; whether lava is under it; whether players were near.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Floor {
    pub y: Option<i32>,
    pub lava: bool,
    pub visited: bool,
}

/// How far up and down a floor is looked for.
const FLOOR_REACH: i32 = 16;

/// The floor for portal `o` in `dim`, as the game itself looks for a place (`PortalForcer.canHostFrame`): a solid block
/// under each of the 4 of the frame's width, room for 4 over it, in its row and the rows before and behind it; where
/// there is no such place, in its own row. None: its chunk is not made, or cannot be read.
pub fn floor(dim: &Path, o: &Opening) -> Option<Floor> {
    let (a, c) = (o.axis.along(), o.axis.across());
    let cell = |i: i32, j: i32| {
        let mut b = o.lo;
        b[a] += i;
        b[c] += j;
        (b[0], b[2])
    };
    let cols: Vec<(i32, i32)> = (-1..=2).flat_map(|i| (-1..=1).map(move |j| (i, j))).map(|(i, j)| cell(i, j)).collect();
    let mut chunks: Vec<Pos> = cols.iter().map(|(x, z)| (x >> 4, z >> 4)).collect();
    chunks.sort();
    chunks.dedup();
    let (mut all, mut visited) = (HashMap::new(), false);
    for c in chunks {
        let (got, ticks) = columns(dim, c, &cols)?;
        all.extend(got);
        visited |= c == (o.lo[0] >> 4, o.lo[2] >> 4) && ticks > 0;
    }
    let y = o.lo[1];
    let fits = |f: i32, rows: &[i32]| (-1..=2).all(|i| rows.iter().all(|&j| all.get(&cell(i, j)).is_some_and(|col| at_y(col, f - 1) == Stuff::Solid && (f..f + 4).all(|h| at_y(col, h) == Stuff::Room))));
    let heights: Vec<i32> = (0..=FLOOR_REACH).flat_map(|d| [y - d, y + d]).collect();
    let found = heights.iter().copied().find(|&f| fits(f, &[-1, 0, 1])).or_else(|| heights.iter().copied().find(|&f| fits(f, &[0])));
    // Down from the opening's bottom, the first thing under the frame that is not room.
    let lava = (-1..=2).any(|i| all.get(&cell(i, 0)).is_some_and(|col| (y - 64..=y).rev().map(|h| at_y(col, h)).find(|s| *s != Stuff::Room) == Some(Stuff::Lava)));
    Some(Floor { y: found, lava, visited })
}

/// The height one stands at in column (`x`, `z`) of `dim`: on the highest solid block at or under `top` (None: from the
/// top of the land) with no solid block on it. None where the chunk is not made, or has none.
pub fn ground(dim: &Path, x: i32, z: i32, top: Option<i32>) -> Option<i32> {
    let (cols, _) = columns(dim, (x >> 4, z >> 4), &[(x, z)])?;
    let col = cols.get(&(x, z))?;
    let high = col.0 + col.1.len() as i32 - 1;
    (col.0 + 1..=top.map_or(high, |t| t.min(high))).rev().find(|&y| at_y(col, y - 1) == Stuff::Solid && at_y(col, y) != Stuff::Solid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file};

    fn x(at: [i32; 3]) -> Opening {
        Opening::small(at, Axis::X)
    }

    /// Where one is taken: the player's middle, not the portal's blocks. Out of the Nether along a portal from 8a + 2
    /// to 8b + 5 and across it from 8c to 8c + 7; into it ÷ 8, rounded down, below zero too.
    #[test]
    fn where_one_is_taken() {
        let w = Border::WHOLE;
        // A Nether portal 2 wide along x at x 10 … 11, z −3.
        assert_eq!(targets(&x([10, 70, -3]), false, &w), Targets { lo: [82, -24], hi: [93, -17], y: 70 });
        // Along z: z −5 … −4 at x 7.
        let along_z = Opening::small([7, 40, -5], Axis::Z);
        assert_eq!(targets(&along_z, false, &w), Targets { lo: [56, -38], hi: [63, -27], y: 40 });
        // A wide one, 21 blocks: 8 × 21 − 4 = 164 blocks along.
        let wide = Opening { axis: Axis::X, lo: [0, 64, 0], hi: [20, 66, 0] };
        let t = targets(&wide, false, &w);
        assert_eq!((t.lo[0], t.hi[0]), (2, 165));
        // Into the Nether: x 7 … 8 crosses 8 (two blocks there); x −2 … −1 is all in −1.
        assert_eq!(targets(&x([7, 64, 12]), true, &w), Targets { lo: [0, 1], hi: [1, 1], y: 64 });
        assert_eq!(targets(&x([-2, 64, -1]), true, &w), Targets { lo: [-1, -1], hi: [-1, -1], y: 64 });
        assert_eq!(targets(&x([-9, 64, -17]), true, &w).lo, [-2, -3]);
        // The middle of a portal: where to build its pair.
        assert_eq!(middle(&x([10, 70, -3]), false, &w), [88, 70, -20]);
        assert_eq!(middle(&x([7, 64, 12]), true, &w), [1, 64, 1]);
        // One stepping in at a block: kept inside the room, 0.3 from the frame.
        assert_eq!(target_at(&x([10, 70, -3]), [10.5, -2.5], false, &w), [84, 70, -20]);
        assert_eq!(target_at(&x([10, 70, -3]), [9.0, -2.5], false, &w), [82, 70, -20]);
    }

    /// The square: 16 or 128 blocks each way at any height; the nearest by x, y and z together; of two as near, the
    /// lower; of two as near and as low, either.
    #[test]
    fn the_portal_the_game_takes() {
        let w = Border::WHOLE;
        let to = [100, 64, -40];
        let one = |o: Opening| vec![Portal::new(o)];
        // Just inside the square each way, and just outside.
        assert_eq!(take(to, 16, &w, &one(x([116, 64, -24]))), Take::Portal(x([116, 64, -24])));
        assert_eq!(take(to, 16, &w, &one(x([117, 64, -40]))), Take::New, "17 blocks off: the game builds a new one");
        assert_eq!(take(to, 16, &w, &one(x([60, 64, -40]))), Take::New);
        // A portal far up is in the square too: height is no limit.
        assert_eq!(take(to, 16, &w, &one(x([100, 300, -40]))), Take::Portal(x([100, 300, -40])));
        // The nearest of all its blocks: a wide one reaching in counts by its nearest block.
        let wide = Opening { axis: Axis::X, lo: [80, 64, -40], hi: [99, 66, -40] };
        let ps = [Portal::new(wide), Portal::new(x([103, 64, -40]))];
        assert_eq!(take(to, 16, &w, &ps), Take::Portal(wide), "1 block off against 3");
        // Height counts: 5 across but 10 up loses to 7 across.
        let ps = [Portal::new(x([105, 74, -40])), Portal::new(x([92, 64, -40]))];
        assert_eq!(take(to, 128, &w, &ps), Take::Portal(x([92, 64, -40])));
        // As near (3 up, 3 down): the lower.
        let (up, down) = (x([100, 67, -40]), x([100, 59, -40]));
        assert_eq!(take(to, 128, &w, &[Portal::new(up), Portal::new(down)]), Take::Portal(down));
        // As near and as low (10 east, 10 west): either, as the game keeps them.
        let (a, b) = (x([110, 64, -40]), x([89, 64, -40]));
        assert_eq!(take(to, 128, &w, &[Portal::new(a), Portal::new(b)]), Take::Either(vec![b, a]));
    }

    /// A wide portal across a multiple of 8 leads to two places, both ways: each end has its own portal.
    #[test]
    fn a_wide_portal_leads_two_ways() {
        let w = Border::WHOLE;
        // Into the Nether: x 6 … 9 is 0 at its west end and 1 at its east; portals there at x −16 … −15 and 16 … 17.
        let o = Opening { axis: Axis::X, lo: [6, 64, 0], hi: [9, 66, 0] };
        let (west, east) = (x([-16, 64, 0]), x([16, 64, 0]));
        let ps = [Portal::new(west), Portal::new(east)];
        let t = targets(&o, true, &w);
        let l = ways(t, o.axis, 16, &w, &ps.iter().collect::<Vec<_>>());
        assert!(l.by_ends(), "{l:?}");
        assert_eq!((l.ways[0].take.clone(), l.ways[1].take.clone()), (Take::Portal(west), Take::Portal(east)));
        // Out of it: a portal over x 0 (x −1 … 0) leads to x −6 … 5; Overworld portals at x −101 … −100 and 100 … 101,
        // the east one a block higher.
        let o = x([-1, 70, 0]);
        let (west, east) = (x([-101, 70, 0]), x([100, 71, 0]));
        let ps = [Portal::new(west), Portal::new(east)];
        let t = targets(&o, false, &w);
        assert_eq!((t.lo[0], t.hi[0]), (-6, 5));
        let l = ways(t, o.axis, 128, &w, &ps.iter().collect::<Vec<_>>());
        assert!(l.by_ends(), "{l:?}");
        // From −6 … 0 the west one is nearer (at 0: 100 across against 100 and 1 up); from 1 on the east one.
        assert_eq!(l.ways[0], Way { take: Take::Portal(west), from: -6, till: 0 });
        assert_eq!(l.ways[1], Way { take: Take::Portal(east), from: 1, till: 5 });
        // A portal reaching only the west end: the rest builds a new one.
        let l = ways(t, o.axis, 128, &w, &[&Portal::new(x([-130, 70, 0]))]);
        assert_eq!(l.ways.len(), 2);
        assert_eq!((l.ways[0].take.clone(), l.ways[1].take.clone()), (Take::Portal(x([-130, 70, 0])), Take::New));
    }

    /// The border: the place is kept at its edge, a portal past it is not taken.
    #[test]
    fn the_world_border() {
        let b = Border::new([0.0, 0.0], 2000.0);
        assert_eq!((b.min, b.max), ([-1000.0; 2], [1000.0; 2]));
        // A Nether portal at x 200 leads to x 1602 …: kept at 999, the last block inside; z as it is.
        let t = targets(&x([200, 70, 10]), false, &b);
        assert_eq!(t, Targets { lo: [999, 80], hi: [999, 87], y: 70 });
        // From there a portal a block past the edge is not taken, one inside is.
        assert_eq!(take([999, 70, 80], 128, &b, &[Portal::new(x([1000, 70, 80]))]), Take::New);
        assert_eq!(take([999, 70, 80], 128, &b, &[Portal::new(x([990, 70, 80]))]), Take::Portal(x([990, 70, 80])));
        // One across the edge counts by its blocks inside: x 999 of 999 … 1000.
        assert_eq!(take([999, 70, 80], 0, &b, &[Portal::new(x([999, 70, 80]))]), Take::Portal(x([999, 70, 80])));
        // Below zero: the first block is the edge itself.
        assert_eq!(targets(&x([-300, 70, 10]), false, &b).lo, [-1000, 80]);
        assert!(b.holds(-1000, 0) && !b.holds(1000, 0) && b.holds(999, -1000));
        // A border off the middle; and the farthest any can be.
        assert_eq!(Border::new([100.5, 0.0], 51.0).min[0], 75.0);
        assert_eq!(Border::new([0.0, 0.0], 1e9), Border::WHOLE);
    }

    /// A chunk of stone and air as the game writes it since 1.18, with lit portal blocks: (block, along z) of the world.
    fn chunk_with((cx, cz): Pos, portal: &[([i32; 3], bool)], extra: &[(&'static str, i64)]) -> Vec<u8> {
        let name = |n: &'static str| V::C(vec![("Name", V::S(n))]);
        let gate = |axis: &'static str| V::C(vec![("Name", V::S(NAME)), ("Properties", V::C(vec![("axis", V::S(axis))]))]);
        let sections = (-4..20i32)
            .map(|sy| {
                let idx: Vec<u16> = (0..4096)
                    .map(|i| {
                        let (x, y, z) = (cx * 16 + i % 16, sy * 16 + i / 256, cz * 16 + (i / 16) % 16);
                        match portal.iter().find(|p| p.0 == [x, y, z]) {
                            Some((_, true)) => 3,
                            Some(_) => 2,
                            // Glow lichen under water on the stone at the chunk's middle: no floor there.
                            None if (x.rem_euclid(16), y, z.rem_euclid(16)) == (8, 40, 8) => 4,
                            None => u16::from(y < 40),
                        }
                    })
                    .collect();
                let lichen = V::C(vec![("Name", V::S("minecraft:glow_lichen")), ("Properties", V::C(vec![("down", V::S("true")), ("waterlogged", V::S("true"))]))]);
                let palette = V::List(10, vec![name("minecraft:air"), name("minecraft:stone"), gate("x"), gate("z"), lichen]);
                V::C(vec![("Y", V::B(sy as i8)), ("block_states", V::C(vec![("palette", palette), ("data", V::Longs(crate::world::chunk::tests::pack(&idx, 4, false)))]))])
            })
            .collect();
        let mut root = vec![("DataVersion", V::I(3953)), ("xPos", V::I(cx)), ("zPos", V::I(cz)), ("yPos", V::I(-4)), ("Status", V::S("minecraft:full")), ("sections", V::List(10, sections))];
        root.extend(extra.iter().map(|(k, v)| (*k, V::L(*v))));
        file(V::C(root))
    }

    /// Writes region files of `kind` ("region", "poi") into the dimension in `dim`: each chunk's NBT.
    fn files_of(dim: &Path, kind: &str, chunks: &[(Pos, Vec<u8>)]) {
        std::fs::create_dir_all(dim.join(kind)).unwrap();
        let regions: HashSet<(i32, i32)> = chunks.iter().map(|(at, _)| (at.0 >> 5, at.1 >> 5)).collect();
        for (rx, rz) in regions {
            let list: Vec<_> = chunks
                .iter()
                .filter(|(at, _)| (at.0 >> 5, at.1 >> 5) == (rx, rz))
                .map(|(at, nbt)| ((at.0 & 31) as usize + 32 * (at.1 & 31) as usize, 2, crate::world::region::tests::zlib(nbt), 1))
                .collect();
            std::fs::write(dim.join(kind).join(format!("r.{rx}.{rz}.mca")), crate::world::region::tests::region(&list)).unwrap();
        }
    }

    /// Lit portals in the dimension in `dim`: the chunks' blocks, without `poi/` records (the game makes them again).
    /// Lit portal blocks of a chunk: (block, along z).
    type Lit = (Pos, Vec<([i32; 3], bool)>);

    fn land(dim: &Path, chunks: &[Lit]) {
        let list: Vec<(Pos, Vec<u8>)> = chunks.iter().map(|(at, p)| (*at, chunk_with(*at, p, &[]))).collect();
        files_of(dim, "region", &list);
    }

    /// A chunk's `poi/` sections: (section y, valid, the portal blocks recorded).
    fn poi(sections: &[(i32, bool, Vec<[i32; 3]>)]) -> Vec<u8> {
        let names: Vec<String> = sections.iter().map(|s| s.0.to_string()).collect();
        let list = sections
            .iter()
            .zip(&names)
            .map(|((_, valid, at), name)| {
                let records = at.iter().map(|p| V::C(vec![("type", V::S(NAME)), ("pos", V::Ints(p.to_vec())), ("free_tickets", V::I(0))])).collect();
                (name.as_str(), V::C(vec![("Valid", V::B(i8::from(*valid))), ("Records", V::List(10, records))]))
            })
            .collect();
        file(V::C(vec![("DataVersion", V::I(4440)), ("Sections", V::C(list))]))
    }

    /// Reads all a plan wants, as the window's reader does, till nothing more is wanted.
    fn settle(world: &Path, dims: [&Path; 2], known: &mut [Known; 2], plan: &Plan) -> Verdict {
        for _ in 0..8 {
            let (v, wants) = judge([&known[0], &known[1]], plan, &[], true);
            if wants.none() {
                return v;
            }
            fetch(world, dims, known, &wants);
        }
        panic!("it never stops wanting");
    }

    /// Two portals in one chunk lead each to its own place, not to one between them; the game finds blocks by their
    /// records: one without a record in a valid section is not seen, in a section not valid or missing it is.
    #[test]
    fn portals_read_from_the_files() {
        let world = crate::testkit::temp("portals-read");
        let over = world.join("over");
        // Two portals in chunk (0, 0): x 1 … 2 at z 1 (along x), and along z at x 12, z 8 … 9; one more in chunk
        // (1, 0) reaching from x 15 (chunk 0) to 17 (chunk 1), y 70 … 72.
        let gate = |o: Opening, z: bool| o.blocks().into_iter().map(move |b| (b, z)).collect::<Vec<_>>();
        let (a, b, c) = (x([1, 64, 1]), Opening::small([12, 64, 8], Axis::Z), Opening { axis: Axis::X, lo: [15, 70, 3], hi: [17, 72, 3] });
        let mut first = gate(a, false);
        first.extend(gate(b, true));
        first.extend(gate(c, false).into_iter().filter(|(p, _)| p[0] < 16));
        land(&over, &[((0, 0), first), ((1, 0), gate(c, false).into_iter().filter(|(p, _)| p[0] >= 16).collect())]);
        let mut known = Known::default();
        known.add(read(&over, &[(0, 0), (1, 0), (5, 5), (-40, 3)]));
        let mut ats: Vec<Opening> = known.portals().iter().map(|p| p.at).collect();
        ats.sort();
        assert_eq!(ats, vec![a, c, b], "three portals, the one across the chunks whole");
        assert!(known.portals().iter().all(|p| p.found == Found::All));
        // Each leads on its own: a to x 0, z 0 of the Nether, b to x 1, z 1.
        let w = Border::WHOLE;
        assert_eq!(targets(&a, true, &w), Targets { lo: [0, 0], hi: [0, 0], y: 64 });
        assert_eq!(targets(&b, true, &w), Targets { lo: [1, 1], hi: [1, 1], y: 64 });
        // Records: in section 4 (y 64 … 79), valid, only a's lower blocks and c's; b's and a's top row have none.
        let rec: Vec<[i32; 3]> = [[1, 64, 1], [2, 64, 1], [1, 65, 1], [2, 65, 1]].into_iter().chain(c.blocks().into_iter().filter(|p| p[0] < 16)).collect();
        files_of(&over, "poi", &[((0, 0), poi(&[(4, true, rec)]))]);
        let mut known = Known::default();
        known.add(read(&over, &[(0, 0), (1, 0)]));
        let found = |o: Opening| known.portals().iter().find(|p| p.at == o).unwrap().found.clone();
        assert_eq!(found(a), Found::Some(vec![[1, 64, 1], [1, 65, 1], [2, 64, 1], [2, 65, 1]]), "its top row is not seen");
        assert!(known.portals().iter().find(|p| p.at == b).unwrap().unseen(), "no record at all: the game does not see it");
        // c's blocks in chunk 1 have no poi/ chunk there: made again from the blocks, seen.
        assert_eq!(found(c), Found::All);
        // The same section not valid: the game makes it again from the blocks, and sees them all.
        files_of(&over, "poi", &[((0, 0), poi(&[(4, false, Vec::new())]))]);
        let mut known = Known::default();
        known.add(read(&over, &[(0, 0), (1, 0)]));
        assert!(known.portals().iter().all(|p| p.found == Found::All));
        // An unseen portal is not taken: the game builds a new one by it.
        files_of(&over, "poi", &[((0, 0), poi(&[(4, true, Vec::new())]))]);
        let mut known = Known::default();
        known.add(read(&over, &[(0, 0), (1, 0)]));
        assert_eq!(take([2, 64, 1], 16, &w, known.portals().iter().filter(|p| p.at != c)), Take::New);
        let _ = std::fs::remove_dir_all(&world);
    }

    /// The blocks of portals by their chunks, for `land`.
    fn by_chunk(list: &[Opening]) -> Vec<Lit> {
        let mut m: HashMap<Pos, Vec<([i32; 3], bool)>> = HashMap::new();
        for o in list {
            for b in o.blocks() {
                m.entry((b[0] >> 4, b[2] >> 4)).or_default().push((b, o.axis == Axis::Z));
            }
        }
        m.into_iter().collect()
    }

    /// The story of the sketches (`orchestra/portals/sketch/make.py`): a new house's portal would lead to an old
    /// Nether portal whose way back goes to the old base: one way. Built where Modivi says, the pair meets; with the old
    /// Nether portal broken too, the old base's portal leads to the new one. Each number worked out by hand in the
    /// comments.
    #[test]
    fn a_plan_and_its_pair() {
        let world = crate::testkit::temp("portals-plan");
        let (over, nether) = (world.join("over"), world.join("nether"));
        let old = x([1170, 64, 300]); // the old base, in the Overworld
        let house = x([1212, 70, 350]); // the new house: no portal yet
        let d = x([147, 66, 40]); // an old Nether portal
        let f = Opening::small([162, 72, 30], Axis::Z); // and another one, farther
        land(&over, &by_chunk(&[old]));
        land(&nether, &by_chunk(&[d, f]));
        let dims = [over.as_path(), nether.as_path()];
        let mut known: [Known; 2] = Default::default();
        let plan = Plan { nether: false, place: house, built: false, own: None, gone: Vec::new() };
        let v = settle(&world, dims, &mut known, &plan);
        // The house leads to x 151, z 43 of the Nether (1212.3 / 8 … 1213.7 / 8, 350.075 / 8 … 350.925 / 8). d is 22
        // off there (3, 2 and 3 blocks), f 269: d.
        assert_eq!(v.there.to, Targets { lo: [151, 43], hi: [151, 43], y: 70 });
        assert_eq!(v.there.only(), Some(&Take::Portal(d)));
        // Back from d: x 1178 … 1189, z 320 … 327 of the Overworld. The old base is nearer than the house from all of
        // it (at the corner nearest the house, 1189 and 327: 1053 against 1074): one way.
        assert_eq!(v.back.len(), 1);
        assert_eq!(v.back[0].1.only(), Some(&Take::Portal(old)));
        assert!(!v.meets(&house));
        // The next step: build a portal where the middle of the house's leads.
        let new = x([151, 70, 43]);
        assert_eq!(v.fix, Some(Fix::Build(new)));
        // What else changes with the house's portal: f leads out to x 1296 … 1303, z 242 … 253; the old base is in
        // reach only up to x 1299 (128 from 1171), the rest builds a new portal. The house is nearer from all of it.
        let f_change = Change { nether: true, portal: f, was: vec![Take::Portal(old), Take::New], will: vec![Take::Portal(house)] };
        assert_eq!(v.changes, vec![f_change.clone()]);
        // Built: the house leads to it (0 off), and back from it (x 1210 … 1221, z 344 … 351) to the house.
        let plan = Plan { own: Some(new), ..plan };
        let v = settle(&world, dims, &mut known, &plan);
        assert!(v.meets(&house), "{v:?}");
        assert_eq!((v.fix, v.changes.clone()), (None, vec![f_change.clone()]));
        // The old base's portal still leads to d (x 146, z 37: d 14 off, the new one 97).
        let plan = Plan { gone: vec![(true, d)], ..plan };
        let v = settle(&world, dims, &mut known, &plan);
        assert!(v.meets(&house));
        // With d broken, it will lead to the new one.
        let old_change = Change { nether: false, portal: old, was: vec![Take::Portal(d)], will: vec![Take::Portal(new)] };
        assert_eq!(v.changes, vec![old_change, f_change]);
        let _ = std::fs::remove_dir_all(&world);
    }

    /// When a portal near the place takes part of the way back, building is not enough: the next step is to break it.
    #[test]
    fn breaking_a_portal_in_the_way() {
        let world = crate::testkit::temp("portals-break");
        let (over, nether) = (world.join("over"), world.join("nether"));
        // Home leads to x 100, z 100 of the Nether, where q stands; back from q to x 802 … 813, z 800 … 807, where
        // the far end is nearer r (x 810 … 811, z 806).
        let (home, q, r) = (x([800, 64, 800]), x([100, 64, 100]), x([810, 64, 806]));
        land(&over, &by_chunk(&[home, r]));
        land(&nether, &by_chunk(&[q]));
        let dims = [over.as_path(), nether.as_path()];
        let mut known: [Known; 2] = Default::default();
        let plan = Plan { nether: false, place: home, built: true, own: None, gone: Vec::new() };
        let v = settle(&world, dims, &mut known, &plan);
        assert_eq!(v.there.only(), Some(&Take::Portal(q)));
        let back: HashSet<Take> = v.back[0].1.ways.iter().map(|w| w.take.clone()).collect();
        assert_eq!(back, [Take::Portal(home), Take::Portal(r)].into());
        // A portal where home leads stands already (q): only breaking r helps.
        assert_eq!(v.fix, Some(Fix::Break(false, r)));
        let v = settle(&world, dims, &mut known, &Plan { gone: vec![(false, r)], ..plan });
        assert!(v.meets(&home));
        let _ = std::fs::remove_dir_all(&world);
    }

    /// The place moved: a portal to break stays while a square the game looks in has it (where the card ticks «Уберу»),
    /// on either side; the own portal while it is in the square there.
    #[test]
    fn what_stays_when_the_place_moves() {
        let w = Border::WHOLE;
        // Home at x 800 leads to x 100 of the Nether, where q stands; back from q to x 802 … 813 of the Overworld.
        let (home, q, r) = (x([800, 64, 800]), x([100, 64, 100]), x([810, 64, 806]));
        let back = Leads { to: targets(&q, false, &w), ways: vec![Way { take: Take::Portal(home), from: 802, till: 813 }] };
        let v = Verdict { there: Leads { to: targets(&home, true, &w), ways: vec![Way { take: Take::Portal(q), from: 100, till: 100 }] }, back: vec![(q, back)], ..Default::default() };
        // In the Nether 16 each way of x 100, z 100; in the Overworld 128 each way of x 802 … 813, z 800 … 807.
        let (near_q, far_q, far_r) = (x([115, 64, 90]), x([120, 64, 100]), x([1000, 64, 806]));
        let mut plan = Plan { nether: false, place: home, built: true, own: Some(x([110, 70, 110])), gone: vec![(true, q), (true, near_q), (true, far_q), (false, r), (false, far_r)] };
        plan.keep_near(&v);
        assert_eq!(plan.gone, vec![(true, q), (true, near_q), (false, r)]);
        assert_eq!(plan.own, Some(x([110, 70, 110])), "in the square there");
        plan.own = Some(x([140, 70, 100]));
        plan.keep_near(&v);
        assert_eq!(plan.own, None, "out of it");
        // Nothing taken there (the game builds a new one): no way back, nothing to break on the place's side.
        let new = Verdict { there: Leads { to: targets(&home, true, &w), ways: vec![Way { take: Take::New, from: 100, till: 100 }] }, ..Default::default() };
        plan.keep_near(&new);
        assert_eq!(plan.gone, vec![(true, q), (true, near_q)]);
    }

    /// Through a portal in 3D: one comes out at the portal the game takes, by its block nearest the place; with none,
    /// at the place.
    #[test]
    fn through_a_portal() {
        let world = crate::testkit::temp("portals-through");
        let (over, nether) = (world.join("over"), world.join("nether"));
        let o = Opening { axis: Axis::X, lo: [-82, 41, -161], hi: [-81, 43, -161] };
        land(&over, &by_chunk(&[o]));
        land(&nether, &[]);
        // Into the Nether at x −82: x −11, z −21 (−81.5 / 8, −160.5 / 8), and no portal there: the place.
        assert_eq!(through(&world, &over, &nether, [-82, 42, -161], true), [-11, 41, -21]);
        // A portal 16 off in x there is taken, by its nearest block.
        let n = Opening::small([5, 41, -20], Axis::Z);
        land(&nether, &by_chunk(&[n]));
        assert_eq!(through(&world, &over, &nether, [-82, 42, -161], true), [5, 41, -20]);
        // Back: x 5.5, z −19.5 of the Nether is x 44, z −156 here; the Overworld portal is 125 off in x: taken.
        assert_eq!(through(&world, &nether, &over, [5, 41, -20], false), [-81, 41, -161]);
        let _ = std::fs::remove_dir_all(&world);
    }

    /// The floor for a portal: the nearest height with solid under the frame's width and room over it.
    #[test]
    fn a_floor_for_a_portal() {
        assert_eq!((stuff("minecraft:air", ""), stuff("minecraft:short_grass", ""), stuff("minecraft:poppy", "")), (Stuff::Room, Stuff::Room, Stuff::Room));
        assert_eq!((stuff("minecraft:lava", "level=0"), stuff("minecraft:oak_slab", "type=bottom,waterlogged=true")), (Stuff::Lava, Stuff::Water));
        assert_eq!((stuff("minecraft:netherrack", ""), stuff("mymod:odd_grass", "")), (Stuff::Solid, Stuff::Solid));
        let world = crate::testkit::temp("portals-floor");
        // Stone below y 40, air above (`chunk_with`), players near it for a while.
        let dim = world.join("over");
        files_of(&dim, "region", &[((0, 0), chunk_with((0, 0), &[], &[("InhabitedTime", 1200)]))]);
        // Wanted at y 45: the floor is at 40 (on the stone at 39), 5 lower.
        assert_eq!(floor(&dim, &x([5, 45, 5])), Some(Floor { y: Some(40), lava: false, visited: true }));
        // Wanted at 70: 30 lower is too far.
        assert_eq!(floor(&dim, &x([5, 70, 5])).map(|f| f.y), Some(None));
        // The ground of a column: on the stone; under a cut at 20, a floor there needs room over it — none in stone.
        assert_eq!(ground(&dim, 3, 3, None), Some(40));
        assert_eq!(ground(&dim, 3, 3, Some(20)), None);
        // Lichen under water is water, read from its `Properties`: a portal over it is not on a floor there.
        assert_ne!(floor(&dim, &x([8, 40, 8])).and_then(|f| f.y), Some(40));
        // A chunk not made: nothing to tell.
        assert_eq!(floor(&dim, &x([100, 45, 5])), None);
        let _ = std::fs::remove_dir_all(&world);
    }
}
