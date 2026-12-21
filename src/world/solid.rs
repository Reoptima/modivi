//! A piece of the world in 3D (`view3d` draws it): the faces of the blocks of a square of chunks, from
//! the world's bottom to its highest block, read from the region files, as a mesh. Only land that was saved: a chunk not
//! there is a hole. A face is made where the air (or water, or something seen through) of its neighbour shows it, caves
//! and all; those the sky's air reaches (under overhangs and into the mouths of caves too) are apart from those deep
//! under the land, which are drawn only when one looks from under it. From outside the square is cut out like a model in
//! a box: its sides are walls down to a little under the lowest land (a cave the wall cuts is a dark patch).
//!
//! Each block is a cube with the pictures its model gives its sides (`textures.rs`: from the game's jar and the mods'),
//! or its model's own faces where it is not a whole block (`model.rs`), coloured by the biome of its column where the
//! game colours it; a block whose picture is not found keeps the map's colour. Plants are two crossed pictures. Leaves
//! and glass have holes: what is behind them is drawn, and the sky's air reaches through them. Water's faces come after
//! the land's, to be drawn see-through over it.
//!
//! Neighbouring faces that look the same (one picture, one colour, one side) are joined into one rectangle with the
//! picture repeated over it: flat land, walls and water take a few big faces instead of thousands.
//!
//! The chunks are read twice, so no copy of all of them is kept: once for the heights the box needs, once into it.

use super::chunk::{self, Names};
use super::draw::{Colors, Look};
use super::region;
use super::model::Quad;
use super::room::{self, Room, What};
use super::spawn::{self, Role};
use super::textures::{Biome, Block, Moving, Pictures, Shape};
use std::collections::HashMap;
use std::path::Path;

/// The kinds of blocks in a square (`Kinds`): air and water are seen through, and so are plants.
const AIR: u16 = 0;
const WATER: u16 = 1;

/// How many kinds of blocks a square may have: a village full of a mod's furniture, each in its states, has more
/// than 256. Past this, a block takes the kind of the nearest colour.
const KINDS: usize = 4096;

/// How far under the lowest floor the box's walls go: they show that much of what is under the land.
const UNDER: i32 = 12;

/// No more faces of models are made of a square (64 MB): a mod's may have hundreds each.
const MODELS: usize = 4 << 20;

/// The height of a square with nothing in it.
const VOID: i32 = 64;

/// A cave the box's wall cuts.
const SHUT: [u8; 3] = [34, 34, 40];

/// How bright each side is, as the game shades them (top, bottom, east, west, south, north): no light to work out.
/// Plants are lit as from above, a little less.
pub(super) const LIGHT: [f32; 6] = [1.0, 0.5, 0.62, 0.62, 0.8, 0.8];
const PLANT_LIGHT: f32 = 0.9;

/// A face one sees through by its picture (stained glass, ice, a portal): among water's, with this in place of alpha (the
/// card takes the picture's own: `os::Scene3d`).
const SHEER: u8 = 254;
/// No box is taller than this (blocks).
const HIGH: i32 = 1024;
/// The alpha of leaves, that sway in the wind: whole all the same.
const SWAYS: u8 = 253;

/// The far land's water: nothing is seen through it.
pub(super) const FAR_WATER: u8 = 250;

/// How much of water's colour covers what is under it.
pub(super) const WATER_ALPHA: u8 = 150;

/// X-ray's water and lava (`Extent::xray`): pale, what is in them and behind them seen; and the hidden ground's
/// faces where it meets the air (caves, the land's top), as thin dark glass, in this colour: seen against the sky.
const PALE: [u8; 3] = [70, 120, 40];
const GLASS: [u8; 3] = [60, 70, 85];

/// Which of x, y, z (0, 1, 2) a face of each side spans: along its picture's width, then its height. Sides 6 and 7 are
/// a plant's two crossed pictures. The card makes each face's corners and the places on its picture from its side
/// (`os::Scene3d`'s vertex shader has the same table, and the corners counter-clockwise as seen from outside).
pub const UV_AXES: [[usize; 2]; 8] = [[0, 2], [0, 2], [2, 1], [2, 1], [0, 1], [0, 1], [0, 1], [0, 1]];

/// Bytes of one face in `Mesh::faces`: its lowest corner (x, y, z as u16, blocks from the box's corner), its size along
/// `UV_AXES` less one (u8 each: a face is at most 256 blocks a side), its side and its picture's quarter turns
/// clockwise (u8: `side | turns << 3`, sides in `LIGHT`'s order, 6 and 7 a plant's pictures), the block's bottom and
/// top in sixteenths (u8: `bottom | (top - 1) << 4`; a layer of snow 0 and 2), its picture's number (u16, 0 is plain
/// white), red, green, blue and alpha (u8: the side's light and the biome's colour in it). The picture repeats over a
/// big face, once a block. With `SMALL` in the side's byte it is a face of a block's model instead: its block, and in
/// place of its size the number of its shape in `Mesh::quads` (u16).
pub const FACE: usize = 16;

/// In a face's side byte: a face of a model (`quads`), not a block's side.
pub const SMALL: u8 = 32;

/// The faces of a square, ready for the graphics card.
#[derive(Default)]
pub struct Mesh {
    pub faces: Vec<u8>, // `FACE` bytes each, in the order of `counts`
    pub counts: [usize; 6], // the land's, plants' (seen from both sides: the back ones are not hidden) and water's; then those of what is deep under the land
    pub quads: Vec<Quad>, // the shapes of models' faces (`SMALL`)
    pub pictures: Vec<Vec<u8>>, // the pictures' levels (`textures::Pictures::levels`)
    pub layers: usize,          // how many pictures
    pub size: [u32; 3],         // the box in blocks: east, up, south
    pub low: i32,               // the world's height of the box's floor
    pub bottom: i32,            // the world's bottom there (the lowest of its chunks' sections)
    pub middle: f32,            // the land's mean height in the box: the camera looks there
    pub chunks: usize,          // chunks read
    pub room: Room,             // its blocks: to point at, to walk on, to cut
    pub moving: Vec<Moving>,    // the pictures that move
    pub gates: Vec<([i32; 3], Gate)>, // the portals' blocks, in the world
    pub lights: Vec<u8>,        // the box's light, a column's cells one after another, while the mesh is made
    pub things: super::mob::place::Things, // what lives and lies there
    pub cells: Vec<u8>,         // the box's light and what closes its cells, for the beautiful look (`os::fancy`)
    pub areas: std::sync::Arc<spawn::Areas>, // where monsters can appear (`Extent::spawn`)
}

/// A kind of portal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gate {
    Nether,
    End,
    Gateway,
}

/// No more portals' blocks are kept.
const GATES: usize = 4096;

impl Mesh {
    /// Faces of the land and plants.
    pub fn faces(&self) -> usize {
        self.counts.iter().sum::<usize>() - self.water_faces()
    }

    pub fn water_faces(&self) -> usize {
        self.counts[2] + self.counts[5]
    }

    /// What the faces take on the graphics card.
    pub fn bytes(&self) -> usize {
        self.faces.len() + self.quads.len() * size_of::<Quad>()
    }

    /// What its pictures take there.
    pub fn picture_bytes(&self) -> usize {
        self.pictures.iter().map(Vec::len).sum()
    }
}

/// A square of chunks: its north-west chunk and its side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Square {
    pub x0: i32,
    pub z0: i32,
    pub n: i32,
}

impl Square {
    /// The square of side `n` with chunk `at` in its middle.
    pub fn around(at: (i32, i32), n: i32) -> Square {
        Square { x0: at.0 - n / 2, z0: at.1 - n / 2, n }
    }
}

/// A kind of block in a square: its colour on the map, its look in 3D, and whether two of it side by side hide the
/// faces between them though it has holes (glass does; leaves do not, as in the game).
#[derive(Clone, PartialEq)]
struct Kind {
    color: [u8; 3],
    look: Block,
    joins: bool,
}

impl Kind {
    /// As the room has it (`room::Kind`): its number `k`, the shapes of those smaller than a block put in `shapes`.
    fn room(&self, k: u16, kinds: &Kinds, shapes: &mut Vec<super::textures::Part>) -> room::Kind {
        let what = match (k, &self.look.part) {
            (AIR, _) => What::Air,
            (WATER, _) => What::Water,
            (_, None) => What::Whole,
            (_, Some(p)) => What::Part(shapes.iter().position(|s| s == p).unwrap_or_else(|| {
                shapes.push(p.clone());
                shapes.len() - 1
            }) as u16),
        };
        let n = k as usize;
        let hides = k != WATER && !kinds.clear[n] && !kinds.holes[n] && (!kinds.low(k) || kinds.bounds[n][0] == 0);
        let (layer, turns, tinted) = match &self.look.shape {
            Shape::Cube { sides, turns, tinted, .. } => (sides[0].unwrap_or(0), turns[0], tinted[0]),
            Shape::Model(f) => f.iter().find(|f| f.edge == Some(0)).map_or((0, 0, false), |f| (f.layer, 0, f.tinted)),
            _ => (0, 0, false),
        };
        room::Kind { what, hides, layer, turns, color: self.color, tint: self.look.tint.filter(|_| tinted && layer != 0) }
    }
}

/// The kinds met: a name's kind (blocks in a state that look the same are one kind, at most `KINDS`), and of each kind
/// whether it is seen through (air, water, plants), whether it has holes, and its bottom and top (sixteenths: a low
/// block's are not 0 and 16).
struct Kinds {
    of: Vec<u16>, // a name's number in `Names` ("minecraft:oak_log[axis=x]") -> its kind
    roles: Vec<Role>, // and what it is to a monster's spawning: by name, as blocks that look alike may not be alike there
    list: Vec<Kind>,
    clear: Vec<bool>,
    holes: Vec<bool>,
    bounds: Vec<[u8; 2]>,
    pale: Vec<bool>, // x-ray's water and lava
}

impl Kinds {
    fn new(pictures: &mut Pictures) -> Kinds {
        let air = Kind { color: [0; 3], look: Block::default(), joins: true };
        let water = Kind { color: [0x3F, 0x76, 0xE4], look: pictures.block("minecraft:water", ""), joins: true };
        Kinds { of: Vec::new(), roles: Vec::new(), list: vec![air, water], clear: vec![true, true], holes: vec![false, false], bounds: vec![[0, 16]; 2], pale: vec![false; 2] }
    }

    /// The kinds of names met since the last time.
    fn learn(&mut self, names: &Names, colors: &Colors, pictures: &mut Pictures) {
        while self.of.len() < names.list.len() {
            let key = &names.list[self.of.len()];
            let (name, state) = key.strip_suffix(']').and_then(|k| k.split_once('[')).unwrap_or((key, ""));
            let kind = match colors.look(name) {
                Look::Air => {
                    self.roles.push(spawn::role(name, state, spawn::Form::Air));
                    AIR
                }
                Look::Water(c) => {
                    self.roles.push(spawn::role(name, state, spawn::Form::Water));
                    if self.of.iter().all(|&k| k != WATER) {
                        self.list[WATER as usize].color = [c.r(), c.g(), c.b()];
                    }
                    WATER
                }
                Look::Solid(c) => {
                    let look = pictures.block(name, state);
                    self.roles.push(spawn::role(name, state, spawn::Form::of(&look)));
                    match look.shape {
                        Shape::Skip => AIR,
                        _ => self.kind_of(Kind { color: [c.r(), c.g(), c.b()], look, joins: !name.contains("leaves") }),
                    }
                }
            };
            self.of.push(kind);
        }
    }

    /// Blocks that look the same are one kind; past 256 kinds a block takes the kind of the nearest colour.
    fn kind_of(&mut self, k: Kind) -> u16 {
        if let Some(i) = self.list.iter().skip(2).position(|x| *x == k) {
            return i as u16 + 2;
        }
        if self.list.len() < KINDS {
            let clear = matches!(k.look.shape, Shape::Plant(_));
            self.clear.push(clear);
            self.holes.push(k.look.holes && !clear);
            self.bounds.push(if let Shape::Cube { bounds, .. } = k.look.shape { bounds } else { [0, 16] });
            self.pale.push(false);
            self.list.push(k);
            return (self.list.len() - 1) as u16;
        }
        let far = |x: &Kind| (0..3).map(|i| (x.color[i] as i32 - k.color[i] as i32).pow(2)).sum::<i32>();
        (2..KINDS).min_by_key(|&i| far(&self.list[i])).unwrap_or(2) as u16
    }

    fn get(&self, id: u16) -> u16 {
        self.of.get(id as usize).copied().unwrap_or(AIR)
    }

    /// Lower than a block, or starting over its floor: a layer of snow, a slab.
    fn low(&self, k: u16) -> bool {
        self.bounds[k as usize] != [0, 16]
    }
}

/// Every chunk of the square there is, read in turn: its place in the square (in chunks
/// from its north-west corner), its NBT, its blocks, the names met so far. How many were read.
pub(super) fn each_chunk(dim: &Path, sq: Square, names: &mut Names, mut f: impl FnMut((usize, usize), &crate::world::nbt::Tag, &chunk::Blocks, &Names)) -> usize {
    let mut read = 0;
    each_raw(&dim.join("region"), sq, |(cx, cz), bytes| {
        let Some(tag) = chunk::tree_3d(bytes) else { return };
        // Each block with its state: a log lying east is another block than one standing.
        let Some(b) = chunk::Blocks::with(&tag, &mut |n, e| match e.map(chunk::state).filter(|s| !s.is_empty()) {
            Some(s) => names.id(&format!("{n}[{s}]")),
            None => names.id(n),
        }) else { return };
        read += 1;
        f(((cx - sq.x0) as usize, (cz - sq.z0) as usize), &tag, &b, names);
    });
    read
}

/// The same, of the files in `dir`, as they are: each chunk's place and its NBT's bytes.
pub(super) fn each_raw(dir: &Path, sq: Square, f: impl FnMut((i32, i32), &[u8])) {
    each_raw_while(dir, sq, &|| true, f);
}

/// The same while `go` says so: a reading no longer wanted ends at the next chunk.
pub(super) fn each_raw_while(dir: &Path, sq: Square, go: &dyn Fn() -> bool, mut f: impl FnMut((i32, i32), &[u8])) {
    let (mut buf, mut bytes) = (Vec::new(), Vec::new());
    for rz in sq.z0 >> 5..=(sq.z0 + sq.n - 1) >> 5 {
        for rx in sq.x0 >> 5..=(sq.x0 + sq.n - 1) >> 5 {
            let path = dir.join(format!("r.{rx}.{rz}.mca"));
            // A few chunks of the file: a quarter of a megabyte at a time is enough.
            let (Ok(slots), Ok(mut w)) = (region::read_slots(&path), region::Window::sized(&path, std::mem::take(&mut buf), 256 << 10)) else { continue };
            let mut here: Vec<(usize, i32, i32)> = Vec::new();
            for cz in (rz * 32).max(sq.z0)..(rz * 32 + 32).min(sq.z0 + sq.n) {
                for cx in (rx * 32).max(sq.x0)..(rx * 32 + 32).min(sq.x0 + sq.n) {
                    let i = (cx & 31) as usize + 32 * (cz & 31) as usize;
                    if slots[i].here() {
                        here.push((i, cx, cz));
                    }
                }
            }
            here.sort_by_key(|&(i, ..)| slots[i].offset); // along the file
            for (i, cx, cz) in here {
                if !go() {
                    return;
                }
                // While the game writes, a chunk may be caught half written, or its place taken by another just now: once
                // more then, by the header as it is by now.
                let mut got = region::read_raw(&mut w, slots[i], dir, cx, cz).is_ok_and(|raw| region::unpack_into(&raw, &mut bytes).is_ok()) && is_at(&bytes, cx, cz);
                if !got {
                    std::thread::sleep(std::time::Duration::from_millis(30));
                    got = region::read_slots(&path).is_ok_and(|s| again(&path, s[i], dir, (cx, cz), &mut bytes));
                }
                if got {
                    f((cx, cz), &bytes);
                }
            }
            buf = w.into_buf();
        }
    }
}

/// Whether these are the bytes of the chunk that is looked for (the game keeps its place in it).
fn is_at(b: &[u8], cx: i32, cz: i32) -> bool {
    let t = crate::world::nbt::read_some(b, |n| matches!(n, b"" | b"xPos" | b"zPos" | b"Level"));
    let Some(t) = t else { return false };
    let l = t.get("Level").unwrap_or(&t);
    let at = |k: &str, v: i32| l.get(k).and_then(crate::world::nbt::Tag::int).is_none_or(|p| p == v as i64);
    at("xPos", cx) && at("zPos", cz)
}

/// A chunk read from its file opened anew.
fn again(path: &Path, slot: region::Slot, dir: &Path, (cx, cz): (i32, i32), bytes: &mut Vec<u8>) -> bool {
    let Ok(mut w) = region::Window::sized(path, Vec::new(), 64 << 10) else { return false };
    region::read_raw(&mut w, slot, dir, cx, cz).is_ok_and(|raw| region::unpack_into(&raw, bytes).is_ok()) && is_at(bytes, cx, cz)
}

/// What is at one block of the world, read anew from its chunk: its name ("minecraft:chest"), its state
/// ("facing=north,type=single"), and for a container what it holds (`chunk::items`) or that the game has not filled it
/// yet (a chest of a structure, `LootTable`: filled when first opened).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pointed {
    pub at: [i32; 3],
    pub name: String,
    pub state: String,
    pub items: Vec<(String, i64)>,
    pub holds: bool,
    pub loot: bool,
    pub texts: Vec<String>,    // what a sign says
    pub mob: Option<String>,   // a spawner's
    pub owner: Option<String>, // whose head it is
    pub vault: Option<crate::world::vault::Vault>, // a trial chambers' vault: who opened it
}

/// The block at world block `at` of a dimension's folder: its chunk read whole (its block entities too).
pub fn pointed(dim: &Path, at: [i32; 3]) -> Option<Pointed> {
    at_block(dim, at, |tag, name, state| {
        let mut p = Pointed { at, name: name.to_string(), state: state.to_string(), ..Default::default() };
        if let Some(e) = chunk::entity_at(tag, at) {
            p.items = chunk::items(e);
            p.loot = e.get("LootTable").is_some();
            p.holds = crate::world::stack::holds(e);
            let sides = [e.get("front_text"), e.get("back_text")].into_iter().flatten().filter_map(|t| t.get("messages"));
            let older = ["Text1", "Text2", "Text3", "Text4"].into_iter().filter_map(|k| e.get(k));
            let lines = sides.flat_map(crate::world::nbt::Tag::items).chain(older).map(crate::world::stack::words);
            p.texts = lines.map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).take(8).collect();
            let spawns = e.get("SpawnData").or_else(|| e.get("spawn_data"));
            p.mob = spawns.and_then(|s| s.get("entity").unwrap_or(s).get("id")?.text()).map(|m| m.into_owned());
            p.owner = e.get("profile").and_then(|o| o.get("name").and_then(crate::world::nbt::Tag::text).or_else(|| o.text())).map(|n| n.into_owned());
            p.vault = crate::world::vault::read(e, state);
        }
        p
    })
}

/// The bytes of a dimension's chunk (`cx`, `cz`), as saved; none where it is not.
pub fn chunk_of(dim: &Path, cx: i32, cz: i32) -> Option<Vec<u8>> {
    let dir = dim.join("region");
    let path = dir.join(format!("r.{}.{}.mca", cx >> 5, cz >> 5));
    let slot = *region::read_slots(&path).ok()?.get(((cz & 31) * 32 + (cx & 31)) as usize)?;
    let mut w = region::Window::open(&path, Vec::new()).ok()?;
    region::unpack(&region::read_raw(&mut w, slot, &dir, cx, cz).ok()?).ok()
}

/// Something of the chunk of world block `at`, with that block's name and state.
pub fn at_block<T>(dim: &Path, at: [i32; 3], f: impl FnOnce(&crate::world::nbt::Tag, &str, &str) -> T) -> Option<T> {
    let bytes = chunk_of(dim, at[0] >> 4, at[2] >> 4)?;
    let tag = crate::world::nbt::read(&bytes)?;
    let mut names = Names::default();
    let b = chunk::Blocks::with(&tag, &mut |n, e| match e.map(chunk::state).filter(|s| !s.is_empty()) {
        Some(s) => names.id(&format!("{n}[{s}]")),
        None => names.id(n),
    })?;
    let key = names.list.get(b.block((at[0] & 15) as usize, at[1], (at[2] & 15) as usize)? as usize)?;
    let (name, state) = key.strip_suffix(']').and_then(|k| k.split_once('[')).unwrap_or((key, ""));
    Some(f(&tag, name, state))
}

/// A set of cells, a bit each.
#[derive(Default)]
struct Bits(Vec<u64>);

impl Bits {
    fn new(n: usize) -> Bits {
        Bits(vec![0; n.div_ceil(64)])
    }

    fn get(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 != 0
    }

    fn set(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }

    fn unset(&mut self, i: usize) {
        self.0[i / 64] &= !(1 << (i % 64));
    }
}

/// What of a square is made: whether it lies under a roof (`roofed`: the Nether) and the map's height cut there (it says
/// where the land is), whether what is deep under the land is made too (`deep`: one flies or cuts the land; looking from
/// over it that is never seen), with the box's walls down to the world's bottom (`walls`: a cut shows them), and whether
/// the light the game saved lies on it (`light`), for the beautiful look too (`soft`), where monsters can appear
/// (`spawn`), whether its natural ground is left out (`xray`), and under a roof, whether the roof itself is made (`roof`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extent {
    pub slice: Option<i32>,
    pub depth: Option<i32>,
    pub roofed: bool,
    pub deep: bool,
    pub walls: bool,
    pub light: bool,
    pub soft: bool,   // what the beautiful look needs too
    pub things: bool, // what lives and lies there (`Ask::make` adds it)
    pub spawn: bool,  // where monsters can appear (by the rules `build` is given)
    pub xray: bool,   // natural ground and the grass on it left out (`tags.rs`), water and lava pale: what is in the land is seen
    pub roof: bool,   // the roof's bedrock and what is on it are made too (`lid`); without them one looks down into the caves
}

/// The square's faces: from a little under its lowest land, or the world's bottom (`deep`), to its highest block. `pictures`: where the blocks' pictures come from; what was read of them goes into the mesh.
///
/// Under a roof (`roofed`: the Nether) the roof's top and the square's own sides are not drawn (but where the view cuts it:
/// `walls`): from above one looks through the roof into the caves, and inside, flying, all is as in the game. There `slice`
/// and `depth` cut nothing: they give only where the camera looks and the biomes there. The roof itself, and what is on
/// it, is left out unless `roof` asks for it: as if it were not there, to the eye and to the camera.
pub fn build(dim: &Path, sq: Square, what: Extent, colors: &Colors, pictures: &mut Pictures, rules: Option<&spawn::Rules>) -> Mesh {
    let Extent { slice, depth, roofed, deep, walls, light, .. } = what;
    let rules = rules.filter(|_| what.spawn);
    let find = if roofed { (slice, depth) } else { (None, None) };
    let mut names = Names::default();
    let mut kinds = Kinds::new(pictures);
    let w = 16 * sq.n as usize;
    // Each column's biome where its land is seen, numbered; the first is "not known": coloured as plains.
    let (mut biome_at, mut biomes, mut ids) = (vec![0u8; w * w], vec![Biome::default()], HashMap::<String, u8>::new());
    // The heights the box needs: from the world's bottom up to the highest block; its walls, from a little under the
    // lowest floor (under water too).
    let (mut low, mut top, mut bottom) = (i32::MAX, i32::MIN, i32::MAX);
    let (mut sum, mut columns) = (0i64, 0i64);
    let chunks = each_chunk(dim, sq, &mut names, |(px, pz), tag, b, names| {
        kinds.learn(names, colors, pictures);
        let k = &kinds;
        let wet = |id: u16| k.get(id) == WATER;
        // The top: the highest block, a plant too (under a roof: the roof). The floors: plants are not floors.
        for h in chunk::columns(b, None, None, &|id| k.get(id) == AIR, &wet, 1, None).iter().filter(|h| h.found) {
            top = top.max(h.y as i32);
        }
        let hits = chunk::columns(b, find.0, find.1, &|id| k.get(id) != WATER && k.clear[k.get(id) as usize], &wet, 1, None);
        for h in hits.iter().filter(|h| h.found) {
            low = low.min(h.y as i32 - h.depth as i32);
            (sum, columns) = (sum + h.y as i64, columns + 1);
        }
        // The game keeps a biome for each 4 × 4 columns (and 4 blocks of height): one is read for each, where the
        // land of one of its columns is seen.
        for group in 0..16 {
            let (gx, gz) = (group % 4 * 4, group / 4 * 4);
            let Some((x, z, y)) = (0..16).map(|c| (gx + c % 4, gz + c / 4)).find_map(|(x, z)| hits[z * 16 + x].found.then(|| (x, z, hits[z * 16 + x].y as i32))) else { continue };
            let Some(name) = chunk::biome(tag, x, y, z) else { continue };
            let id = *ids.entry(name.into_owned()).or_insert_with_key(|name| {
                if biomes.len() < 256 {
                    biomes.push(pictures.biome(name));
                }
                (biomes.len() - 1).min(255) as u8
            });
            for c in 0..16 {
                biome_at[(pz * 16 + gz + c / 4) * w + px * 16 + gx + c % 4] = id;
            }
        }
        bottom = bottom.min(b.min_y());
    });
    if columns == 0 {
        // Nothing there (the End's void, land never made): an empty box. One flies over it all the same.
        (low, top, bottom, sum, columns) = (VOID, top.max(VOID + 15), bottom.min(VOID), VOID as i64, 1);
    }
    // X-ray: natural ground (and the grass on it) is air; water and lava are pale, and lava is seen through.
    let ground = what.xray.then(|| super::tags::Tags::read(&super::tags::jars_of(colors, &names.list), &colors.tags));
    let mut ghost: Vec<bool> = Vec::new(); // of each name known: left out
    kinds.pale[WATER as usize] = what.xray;
    let floor = if roofed || deep { bottom } else { (low - UNDER).max(bottom) };
    // With the layer of monsters, a cell more: the feet's cells over the highest blocks (flat land, the highest roof).
    // Not under a roof: its top is bedrock, where none appear, and the box's top there must stay the roof's.
    let top = top.max(floor) + (rules.is_some() && !roofed) as i32;
    // Every cell of the box is in memory while it is made: of a world taller than the game's own, its upper part.
    let floor = floor.max(top - HIGH + 1);
    let (d, h) = (w, (top - floor + 1) as usize);
    let at = |x: usize, y: usize, z: usize| (z * w + x) * h + y; // a column's cells one after another
    let mut cells = vec![AIR; w * d * h];
    let mut read = vec![false; sq.n as usize * sq.n as usize]; // the chunks read: the others' cells are not known
    let mut lights = if light || rules.is_some() { vec![0xF0u8; cells.len()] } else { Vec::new() }; // the sky's (high half) and blocks' light
    // Where monsters can appear: the feet's cells, by kind. A chunk's column of roles while it is read.
    let (mut always, mut night) = if rules.is_some() { (Bits::new(cells.len()), Bits::new(cells.len())) } else { Default::default() };
    let mut roles = if rules.is_some() { vec![Role::AIR; 256 * h] } else { Vec::new() };
    let mut unlit = 0;
    let mut gates = Vec::new();
    let mut gate_of: Vec<Option<Gate>> = Vec::new(); // of each name known
    let mut hid = if what.xray { Bits::new(cells.len()) } else { Bits::default() }; // x-ray's cells left out
    // The Nether's roof left out: how much bedrock each row of the box has (by its name: without pictures blocks of one
    // colour are one kind), counted where a section's palette has it.
    let (mut rock, mut named) = (None::<u16>, 0);
    let mut rocks = if roofed && !what.roof { vec![0u32; h] } else { Vec::new() };
    each_chunk(dim, sq, &mut names, |(px, pz), tag, b, names| {
        read[pz * sq.n as usize + px] = true;
        kinds.learn(names, colors, pictures);
        gate_of.extend(names.list[gate_of.len()..].iter().map(|n| super::view3d::gate_of(n.split('[').next().unwrap_or(n))));
        let any = gate_of.iter().any(Option::is_some);
        if !rocks.is_empty() && rock.is_none() {
            rock = names.list[named..].iter().position(|n| n == "minecraft:bedrock").map(|i| (named + i) as u16);
            named = names.list.len();
        }
        if let Some(t) = &ground {
            while ghost.len() < names.list.len() {
                let name = names.list[ghost.len()].split('[').next().unwrap_or("");
                let k = kinds.get(ghost.len() as u16) as usize;
                if name == "minecraft:lava" && k > WATER as usize {
                    (kinds.pale[k], kinds.holes[k]) = (true, true);
                }
                ghost.push(t.ground(name));
            }
        }
        if !lights.is_empty() {
            chunk::light(tag, roofed, (floor, top), |x, y, z, l| lights[at(px * 16 + x, (y - floor) as usize, pz * 16 + z)] = l);
        }
        // The game's light is trusted only where it lit the chunk.
        let lit = rules.filter(|_| chunk::lit(tag));
        unlit += (rules.is_some() && lit.is_none()) as usize;
        if lit.is_some() {
            roles.fill(Role::AIR);
        }
        for s in &b.sections {
            let (from, to) = ((s.y * 16).max(floor), (s.y * 16 + 15).min(top));
            let rock = rock.filter(|&r| s.may_have(r)).unwrap_or(u16::MAX);
            for y in from..=to {
                let row = (y - s.y * 16) as usize * 256;
                for z in 0..16 {
                    for x in 0..16 {
                        let id = s.at(row + z * 16 + x);
                        if id == rock {
                            rocks[(y - floor) as usize] += 1;
                        }
                        let k = if ghost.get(id as usize).copied().unwrap_or(false) {
                            hid.set(at(px * 16 + x, (y - floor) as usize, pz * 16 + z));
                            AIR
                        } else {
                            kinds.get(id)
                        };
                        if any
                            && gates.len() < GATES
                            && let Some(g) = gate_of.get(id as usize).copied().flatten()
                        {
                            gates.push(([(sq.x0 + px as i32) * 16 + x as i32, y, (sq.z0 + pz as i32) * 16 + z as i32], g));
                        }
                        if k != AIR {
                            cells[at(px * 16 + x, (y - floor) as usize, pz * 16 + z)] = k;
                        }
                        if lit.is_some() {
                            roles[(z * 16 + x) * h + (y - floor) as usize] = kinds.roles[id as usize];
                        }
                    }
                }
            }
        }
        if let Some(rules) = lit {
            let barren = chunk::biome_cells(tag, spawn::barren);
            let corner = [(sq.x0 + px as i32) * 16, floor, (sq.z0 + pz as i32) * 16];
            for (col, r) in roles.chunks_exact(h).enumerate() {
                let (x, z) = (col % 16, col / 16);
                let i0 = at(px * 16 + x, 0, pz * 16 + z);
                for y in 1..h {
                    if r[y - 1].floor == spawn::Floor::No {
                        continue;
                    }
                    let up = |k: usize| r.get(y + k).copied().unwrap_or(Role::AIR);
                    let wy = floor + y as i32;
                    let dry = spawn::in_cells(&barren, x, wy, z);
                    match rules.spot([r[y - 1], r[y], up(1), up(2)], lights[i0 + y], dry, [corner[0] + x as i32, wy, corner[2] + z as i32]) {
                        spawn::ALWAYS => always.set(i0 + y),
                        spawn::NIGHT => night.set(i0 + y),
                        _ => {}
                    }
                }
            }
        }
    });
    drop(roles);
    // The roof left out, with what is on it (the game's own mushrooms grow there; anything over the caves would hang in
    // the air): its rows are as past the box (not air one sees through), so nothing is drawn towards them.
    let lid = lid(&rocks, read.iter().filter(|r| **r).count() * 256);
    if let Some(rows) = lid.clone() {
        (0..w * d).for_each(|col| cells[col * h + rows.start()..=col * h + rows.end()].fill(AIR));
    }
    // Every cave's air shows what is around it, through leaves and glass too — of the chunks read: the place of one not
    // read (not made yet) is not air one sees through.
    let pass: Vec<bool> = kinds.clear.iter().zip(&kinds.holes).map(|(c, h)| *c || *h).collect();
    let mut open = Bits::new(cells.len());
    let known = |i: usize| read[(i / h / w / 16) * sq.n as usize + (i / h % w) / 16];
    cells.iter().enumerate().filter(|(i, k)| pass[**k as usize] && known(*i)).for_each(|(i, _)| open.set(i));
    if let Some(rows) = lid.clone() {
        (0..w * d).flat_map(|col| rows.clone().map(move |y| col * h + y)).for_each(|i| open.unset(i));
    }
    // What the sky's air reaches: the land as one sees it from over it (past a slab or a layer of snow too, which do not
    // fill their cells). Under a roof all is as one.
    let sky = (!roofed).then(|| sky(&cells, (w, d, h), &|i| open.get(i) || kinds.low(cells[i])));
    let skirt = if walls { 0 } else if roofed { usize::MAX } else { (low - UNDER - floor).max(0) as usize };
    let mut mesh = faces(&cells, (&open, sky.as_ref(), what.xray.then_some(&hid)), (w, d, h), (skirt, deep), &kinds, (&biome_at, &biomes), light.then_some(&lights[..]), &|l| pictures.sheer(l));
    if rules.is_some() {
        // Not on the roof left out: there is nothing to stand on.
        mesh.areas = std::sync::Arc::new(spawn::Areas { cells: areas(&always, &night, sky.as_ref(), (w, d, h), &|i| known(i) && !lid.as_ref().is_some_and(|r| r.contains(&(i % h).saturating_sub(1))), &|i| kinds.low(cells[i]).then(|| kinds.bounds[cells[i] as usize]).filter(|b| b[0] == 0).map_or(0, |b| b[1])), unlit });
    }
    drop((open, sky, always, night, hid));
    // What the beautiful look is lit by: each cell's light, and whether it is whole.
    if what.soft && light {
        mesh.cells = lights.iter().zip(&cells).map(|(l, k)| {
            let whole = !kinds.clear[*k as usize] && !kinds.holes[*k as usize] && !kinds.low(*k) && kinds.list[*k as usize].look.part.is_none();
            let step = |n: u8| n.div_ceil(2).min(7);
            (whole as u8) << 6 | step(l >> 4) << 3 | step(l & 15)
        }).collect();
    }
    mesh.lights = if light { lights } else { Vec::new() };
    let mut shapes = Vec::new();
    let kinds = kinds.list.iter().enumerate().map(|(k, kind)| kind.room(k as u16, &kinds, &mut shapes)).collect();
    mesh.room = Room::new(&cells, [w, h, d], kinds, shapes, (biome_at, biomes));
    mesh.moving = pictures.moving();
    mesh.gates = gates;
    (mesh.pictures, mesh.layers) = (pictures.levels(), pictures.count());
    (mesh.size, mesh.low, mesh.middle, mesh.chunks) = ([w as u32, h as u32, d as u32], floor, (sum / columns) as f32 - floor as f32 + 1.0, chunks);
    mesh.bottom = bottom;
    mesh
}

/// The roof's rows of the box and all over it, by how much bedrock each row has (`rocks`): the roof is from the highest
/// row where it is in at least half of the `columns` read, down while any of it is there; in the game's Nether y 123–127.
/// None where that reaches the box's floor: there it is the world's own bottom, not a roof.
fn lid(rocks: &[u32], columns: usize) -> Option<std::ops::RangeInclusive<usize>> {
    let top = (0..rocks.len()).rev().find(|&y| columns > 0 && rocks[y] as usize * 2 >= columns)?;
    let low = (0..top).rev().take_while(|&y| rocks[y] > 0).last().unwrap_or(top);
    (low > 0).then_some(low..=rocks.len() - 1)
}

/// The cells the sky reaches (of those `clear` lets it through): straight down each column to its first block, then
/// from there sideways, down and up again, under overhangs and into the mouths of caves.
fn sky(cells: &[u16], (w, d, h): (usize, usize, usize), clear: &dyn Fn(usize) -> bool) -> Bits {
    let mut open = Bits::new(cells.len());
    for col in 0..w * d {
        for y in (0..h).rev() {
            if !clear(col * h + y) {
                break;
            }
            open.set(col * h + y);
        }
    }
    let mut stack: Vec<u32> = Vec::new();
    let reach = |i: usize, open: &mut Bits, stack: &mut Vec<u32>| {
        if clear(i) && !open.get(i) {
            open.set(i);
            stack.push(i as u32);
        }
    };
    for z in 0..d {
        for x in 0..w {
            let col = (z * w + x) * h;
            for y in (0..h).rev() {
                if !open.get(col + y) {
                    break;
                }
                for j in around(col + y, (w, d, h)).into_iter().flatten().filter(|&j| j / h != col / h) {
                    reach(j, &mut open, &mut stack);
                }
            }
        }
    }
    while let Some(i) = stack.pop() {
        for j in around(i as usize, (w, d, h)).into_iter().flatten() {
            reach(j, &mut open, &mut stack);
        }
    }
    open
}

/// A chunk read for the map's layer of monsters: the kind at each column's floor (`z * 16 + x`); None where the game has
/// not lit it.
pub type SpawnTop = ((i32, i32), Option<[u8; 256]>);

/// Where monsters can appear on the land as the map sees it from over it, or under its cut (`cut`): each chunk of the
/// square read but those `skip` leaves out.
pub fn spawn_tops(dim: &Path, sq: Square, (cut, depth): (Option<i32>, Option<i32>), rules: &spawn::Rules, (colors, pictures): (&Colors, &mut Pictures), skip: &dyn Fn((i32, i32)) -> bool) -> Vec<SpawnTop> {
    let (mut names, mut kinds, mut out) = (Names::default(), Kinds::new(pictures), Vec::new());
    let dark = rules.dim == spawn::Dim::Nether; // no sky over it
    each_chunk(dim, sq, &mut names, |(px, pz), tag, b, names| {
        let at = (sq.x0 + px as i32, sq.z0 + pz as i32);
        if skip(at) {
            return;
        }
        if !chunk::lit(tag) {
            out.push((at, None));
            return;
        }
        kinds.learn(names, colors, pictures);
        let (lo, hi) = (b.min_y(), b.max_y());
        let h = (hi - lo + 1) as usize;
        let mut lights = vec![0xF0u8; 256 * h];
        chunk::light(tag, dark, (lo, hi), |x, y, z, l| lights[(z * 16 + x) * h + (y - lo) as usize] = l);
        let barren = chunk::biome_cells(tag, spawn::barren);
        let role = |x: usize, y: i32, z: usize| if (lo..=hi).contains(&y) { b.block(x, y, z).map_or(Role::AIR, |id| kinds.roles[id as usize]) } else { Role::AIR };
        let mut found = [0u8; 256];
        for (i, kind) in found.iter_mut().enumerate() {
            let (x, z) = (i % 16, i / 16);
            let mut y = cut.map_or(hi, |c| c.min(hi));
            // A cut through a block shows the block: no floor there.
            if cut.is_some() && role(x, y, z).body != spawn::Body::Free {
                continue;
            }
            // No deeper than the map looks under its cut (fair play's Nether, `fair::depth`): what it keeps dark.
            let bottom = cut.zip(depth).map_or(lo, |(c, d)| (c - d).max(lo));
            while y >= bottom && role(x, y, z).body == spawn::Body::Free {
                y -= 1;
            }
            if y < bottom {
                continue;
            }
            let feet = y + 1;
            let light = if feet <= hi { lights[i * h + (feet - lo) as usize] } else { 0xF0 };
            let roles = [role(x, y, z), role(x, feet, z), role(x, feet + 1, z), role(x, feet + 2, z)];
            *kind = rules.spot(roles, light, spawn::in_cells(&barren, x, feet, z), [at.0 * 16 + x as i32, feet, at.1 * 16 + z as i32]) as u8;
        }
        out.push((at, Some(found)));
    });
    out
}

/// The cells where monsters can appear (`always`, `night`: their feet's cells), as the layer draws them, in the cells' order:
/// with the sides where the next column (a block up or down too) is of another kind, the lift of a layer of snow at the
/// feet (`lift`, sixteenths), and whether the sky's air reaches them (`sky`; under a roof none is deep). The place of a
/// chunk not read (`known`) and past the box is as the same kind: no border there.
fn areas(always: &Bits, night: &Bits, sky: Option<&Bits>, (w, d, h): (usize, usize, usize), known: &dyn Fn(usize) -> bool, lift: &dyn Fn(usize) -> u8) -> Vec<[u16; 4]> {
    // No more are kept: a box of 32 × 32 chunks of caves stays under ~8 MB.
    const MOST: usize = 1 << 20;
    let kind = |i: usize| if always.get(i) { spawn::ALWAYS } else if night.get(i) { spawn::NIGHT } else { 0 };
    let mut out = Vec::new();
    for (word, (a, n)) in always.0.iter().zip(&night.0).enumerate() {
        let mut bits = a | n;
        while bits != 0 && out.len() < MOST {
            let i = word * 64 + bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let (y, col) = (i % h, i / h);
            let k = kind(i);
            let mut code = k | (lift(i).min(15) as u16) << spawn::LIFT;
            for (side, edge) in [(3, spawn::WEST), (2, spawn::EAST), (5, spawn::NORTH), (4, spawn::SOUTH)] {
                let Some(j) = step(i, side, (w, d, h)).filter(|&j| known(j)) else { continue };
                let joined = [j.checked_sub(1).filter(|_| y > 0), Some(j), (y + 1 < h).then_some(j + 1)].into_iter().flatten().any(|j| kind(j) == k);
                if !joined {
                    code |= edge;
                }
            }
            if sky.is_some_and(|s| !s.get(i)) {
                code |= spawn::DEEP;
            }
            out.push([(col % w) as u16, y as u16, (col / w) as u16, code]);
        }
    }
    out
}

/// The six neighbours of cell `i` in `LIGHT`'s order; None past the box.
fn around(i: usize, dims: (usize, usize, usize)) -> [Option<usize>; 6] {
    std::array::from_fn(|side| step(i, side, dims))
}

/// The neighbour of cell `i` on `side`; None past the box.
fn step(i: usize, side: usize, (w, d, h): (usize, usize, usize)) -> Option<usize> {
    let (y, col) = (i % h, i / h);
    match side {
        0 => (y + 1 < h).then(|| i + 1),
        1 => (y > 0).then(|| i - 1),
        2 => (col % w + 1 < w).then(|| i + h),
        3 => (col % w > 0).then(|| i - h),
        4 => (col / w + 1 < d).then(|| i + w * h),
        _ => (col / w > 0).then(|| i - w * h),
    }
}

/// The mesh: one pass along the cells finds every face (and plant), each side's faces are put by their slice, and each
/// slice's are joined into rectangles that look the same.
///
/// A block shows a side where the cell beside it is open (`open`: air, water, a plant) or a block with holes (but its
/// own kind that joins); water shows a side where it meets open air. Past the box: the sky over it, walls at its sides
/// down to `skirt`, the world's bottom under it; a chunk not read is as past the box. `sky`: the cells the sky reaches:
/// what is seen from them is the land, the rest is deep under it, made only where `whole` (None, under a roof: all is one,
/// without walls). `hid`: x-ray's cells left out, thin glass where they meet the air. `lights`: each cell's light; `sheer`:
/// whether one sees through a picture.
#[allow(clippy::too_many_arguments)] // one call, each its own thing
fn faces(cells: &[u16], (open, sky, hid): (&Bits, Option<&Bits>, Option<&Bits>), (w, d, h): (usize, usize, usize), (skirt, whole): (usize, bool), kinds: &Kinds, (biome_at, biomes): (&[u8], &[Biome]), lights: Option<&[u8]>, sheer: &dyn Fn(u16) -> bool) -> Mesh {
    let roofed = sky.is_none();
    let lit = |i: usize| open.get(i) && kinds.clear[cells[i] as usize];
    let under = |i: usize| sky.is_some_and(|s| !s.get(i));
    // Past the box, or the place of a chunk not read.
    let outside = |next: Option<usize>| next.is_none_or(|j| cells[j] == AIR && !open.get(j));
    // Whether the box's own side there is drawn: from outside it looks like a model cut out.
    let wall = |i: usize, side: usize| (side == 0 && !roofed) || (side > 1 && i % h >= skirt);
    // A kind's colour by the biome of cell `i`'s column (white where the game does not colour it).
    let tint = |kind: &Kind, i: usize| kind.look.tint.map_or([255; 3], |t| biomes[biome_at[i / h] as usize].of(t));
    // The light of cell `j`.
    let in_light = |j: Option<usize>| match (lights, j) {
        (Some(l), Some(j)) => light_code(l[j]),
        _ => 0,
    };
    // What closed cell `i` (or water) shows on `side`: its picture, its colour and whether it is water, packed (0:
    // nothing).
    let show = |i: usize, side: usize| -> u64 {
        let k = cells[i];
        let kind = &kinds.list[k as usize];
        let next = step(i, side, (w, d, h));
        let [bottom, top] = kinds.bounds[k as usize];
        let out = outside(next);
        let deep;
        let (layer, rgb, alpha, quarter) = if lit(i) {
            let seen = if out { wall(i, side) } else { next.is_some_and(|j| lit(j) && cells[j] != WATER) };
            if !seen {
                return 0;
            }
            deep = !out && under(i);
            // Deep water is darker and hides its floor, as the map draws the sea (`draw::draw`): a few steps of it, so
            // that the faces still join. X-ray's is pale all through.
            let pale = kinds.pale[k as usize];
            let deep = if pale { 0 } else { (1..=12).take_while(|&d| i % h >= d && cells[i - d] == WATER).count() as u8 / 3 * 3 };
            let dark = |c: [u8; 3]| c.map(|v| (v as f32 * (1.0 - deep as f32 * 0.04)) as u8);
            let alpha = if pale { PALE[0] } else { WATER_ALPHA + deep * 8 };
            match kind.look.shape {
                Shape::Cube { sides, turns, .. } if sides[side].is_some() => (sides[side].unwrap_or(0), dark(tint(kind, i)), alpha, turns[side]),
                _ => (0, dark(kind.color), alpha, 0),
            }
        } else {
            // A low block beside covers a face only where it lies flat on it: snow on a block hides its top.
            let flat = |j: usize| match side {
                0 => kinds.bounds[cells[j] as usize][0] == 0,
                1 => kinds.bounds[cells[j] as usize][1] == 16,
                _ => false,
            };
            // The box's own sides close it, and the world's bottom under it.
            let seen = match next {
                Some(j) if !out => lit(j) || (kinds.holes[cells[j] as usize] && !(cells[j] == k && kind.joins)) || (kinds.low(cells[j]) && !flat(j)),
                _ => side == 1 || wall(i, side),
            };
            // A low block's own top (and a raised one's bottom) lies inside its cell: nothing beside it hides it.
            if !(seen || (side == 0 && top < 16) || (side == 1 && bottom > 0)) {
                return 0;
            }
            deep = match next {
                Some(j) if !out => under(j) && under(i),
                _ => side == 1 && !roofed,
            };
            match &kind.look.shape {
                Shape::Cube { sides, tinted, turns, .. } => match sides[side] {
                    Some(l) => (l, if tinted[side] { tint(kind, i) } else { [255; 3] }, 255, turns[side]),
                    None => (0, kind.color, 255, 0),
                },
                _ => (0, kind.color, 255, 0),
            }
        };
        let alpha = if alpha == 255 && layer != 0 && sheer(layer) { SHEER } else { alpha };
        let alpha = if kinds.pale[k as usize] && k != WATER { PALE[1] } else { alpha }; // x-ray's lava
        // Water's own faces go apart: only they (and other see-through ones) are drawn over what is behind. A key joins
        // only faces that look the same: picture, colour, light, turn and height.
        let from = if out || (side == 0 && top < 16) { next.filter(|_| !out).map(|j| brighter(lights, i, j)) } else { next };
        let rgb = rgb.map(|v| (v as f32 * LIGHT[side]) as u8);
        let code = in_light(if lit(i) { Some(i) } else { from });
        let alpha = if alpha == 255 && !kind.joins { SWAYS } else { alpha };
        let (b, t) = if kinds.clear[k as usize] { (0, 16) } else { (bottom, top) };
        key(deep, [b, t], quarter, layer, [rgb[0], rgb[1], rgb[2], alpha]) | (code as u64 & 15) << 44 | (code as u64 >> 4) << 60
    };
    let key_shut = |side: usize| {
        let [r, g, b] = SHUT.map(|v| (v as f32 * LIGHT[side]) as u8);
        key(false, [0, 16], 0, 0, [r, g, b, 255])
    };
    // The shapes of models' faces, each once: their numbers, by kind and face (None past what a number holds).
    let mut quads: Vec<Quad> = Vec::new();
    let mut numbers: HashMap<Quad, u16> = HashMap::new();
    let shapes: Vec<Vec<Option<u16>>> = kinds.list.iter().map(|k| match &k.look.shape {
        Shape::Model(faces) => faces.iter().map(|f| {
            if let Some(&n) = numbers.get(&f.quad) {
                return Some(n);
            }
            let n = u16::try_from(quads.len()).ok()?;
            quads.push(f.quad);
            numbers.insert(f.quad, n);
            Some(n)
        }).collect(),
        _ => Vec::new(),
    }).collect();
    let dims = [w, h, d];
    let across = |side: usize| 3 - UV_AXES[side][0] - UV_AXES[side][1]; // the axis a side's slices go along
    let first: Vec<usize> = (0..=6).scan(0, |n, side| {
        let at = *n;
        *n += if side < 6 { dims[across(side)] } else { 0 };
        Some(at)
    }).collect();
    // The faces found: where in their slice, and the number of their look (a few thousand looks, millions of faces).
    let mut found: Vec<Vec<(u16, u16, u32)>> = vec![Vec::new(); first[6]];
    let (mut looks, mut numbered): (Vec<u64>, HashMap<u64, u32>) = (Vec::new(), HashMap::new());
    let mut last = (0u64, 0u32);
    let mut look = |key: u64| {
        if last.0 != key {
            let n = *numbered.entry(key).or_insert_with(|| {
                looks.push(key);
                looks.len() as u32 - 1
            });
            last = (key, n);
        }
        last.1
    };
    let mut lists: [Vec<u8>; 6] = Default::default(); // as `Mesh::counts`
    let mut models = 0; // the faces of models made
    // Flying, a cave that goes on past the box is shut by the dark: one would see the sky through the land there. A cave's air
    // is between whole blocks, no taller than that (under a floating island it is not shut).
    const TALL: usize = 24;
    let stone = |i: usize| !kinds.clear[cells[i] as usize] && !kinds.holes[cells[i] as usize];
    let cave = |i: usize| {
        let (y, col) = (i % h, i / h * h);
        let up = (y..h).find(|&y| stone(col + y));
        let down = (0..y).rev().find(|&y| stone(col + y) || cells[col + y] == WATER);
        up.is_some_and(|u| u - down.unwrap_or(0) <= TALL && u + 2 < h && stone(col + u + 1) && stone(col + u + 2))
    };
    for (i, &k) in cells.iter().enumerate() {
        let (y, col) = (i % h, i / h);
        let p = [col % w, y, col / w];
        if whole && !roofed && lit(i) && k != WATER && (p[0] == 0 || p[2] == 0 || p[0] == w - 1 || p[2] == d - 1) && cave(i) {
            for side in (2..6).filter(|&s| step(i, s, (w, d, h)).is_none()) {
                let [ua, va] = UV_AXES[side];
                // Seen from inside: the side across.
                let [r, g, b] = SHUT;
                found[first[side ^ 1] + p[across(side)]].push((p[ua] as u16, p[va] as u16, look(key(false, [0, 16], 0, 0, [r, g, b, 255]))));
            }
        }
        if lit(i) && k != WATER {
            // X-ray's ground left out shows where it meets the air, as one sees it without x-ray, but as thin glass.
            if let Some(hid) = hid.filter(|b| b.get(i)) {
                for side in 0..6 {
                    if step(i, side, (w, d, h)).is_some_and(|j| lit(j) && cells[j] != WATER && !hid.get(j)) {
                        let ([ua, va], c) = (UV_AXES[side], GLASS.map(|v| (v as f32 * LIGHT[side]) as u8));
                        found[first[side] + p[across(side)]].push((p[ua] as u16, p[va] as u16, look(key(false, [0, 16], 0, 0, [c[0], c[1], c[2], PALE[2]]))));
                    }
                }
            }
            // Open air shows nothing (but a cave the box's wall cuts, a dark patch there); a plant its crossed pictures.
            let kind = &kinds.list[k as usize];
            if let Shape::Plant(layer) = kind.look.shape
                && (whole || !under(i))
            {
                let c = tint(kind, i).map(|v| (v as f32 * PLANT_LIGHT) as u8);
                let code = in_light(Some(i));
                // One on another plant sways whole, not from its foot.
                let on_one = y > 0 && matches!(kinds.list[cells[i - 1] as usize].look.shape, Shape::Plant(_));
                for side in [6, 7] {
                    face(&mut lists[1 + 3 * under(i) as usize], p.map(|v| v as u16), [1, 1], side | (code >> 4) << 6, on_one as u8, layer | (code as u16 & 15) << 12, [c[0], c[1], c[2], 255]);
                }
            }
            if under(i) && y >= skirt {
                for side in (2..6).filter(|&s| outside(step(i, s, (w, d, h)))) {
                    let [ua, va] = UV_AXES[side];
                    found[first[side] + p[across(side)]].push((p[ua] as u16, p[va] as u16, look(key_shut(side))));
                }
            }
            continue;
        }
        if k == AIR {
            continue; // a chunk not read
        }
        // A model's faces (a stair, a fence, a door), but where the block's own side lies against a whole block.
        let kind = &kinds.list[k as usize];
        if let Shape::Model(faces) = &kind.look.shape {
            let shut = |j: usize| !kinds.clear[cells[j] as usize] && !kinds.holes[cells[j] as usize] && !kinds.low(cells[j]);
            let deep = under(i) && around(i, (w, d, h)).into_iter().flatten().all(under);
            if deep && !whole {
                continue;
            }
            // A block smaller than its cell has the light of the brightest beside it (a stair's own cell has little).
            let own = around(i, (w, d, h)).into_iter().flatten().fold(i, |a, j| brighter(lights, a, j));
            if models >= MODELS {
                continue;
            }
            models += faces.len();
            for (f, shape) in faces.iter().zip(&shapes[k as usize]) {
                let Some(n) = *shape else { continue };
                if f.edge.is_some_and(|e| step(i, e as usize, (w, d, h)).map_or(roofed, shut)) {
                    continue;
                }
                let c = if f.layer == 0 { kind.color } else if f.tinted { tint(kind, i) } else { [255; 3] };
                let from = f.edge.and_then(|e| step(i, e as usize, (w, d, h))).filter(|j| !outside(Some(*j))).unwrap_or(own);
                let c = c.map(|v| (v as f32 * LIGHT[f.light as usize]) as u8);
                let code = in_light(Some(from));
                let size = [(n & 255) + 1, (n >> 8) + 1];
                let (list, alpha) = if f.layer != 0 && sheer(f.layer) { (2, SHEER) } else { (0, 255) };
                face(&mut lists[list + 3 * deep as usize], p.map(|v| v as u16), size, f.light | SMALL | (code >> 4) << 6, 0, f.layer | (code as u16 & 15) << 12, [c[0], c[1], c[2], alpha]);
            }
            continue;
        }
        for side in 0..6 {
            let key = show(i, side);
            if key != 0 && (whole || key >> 59 & 1 == 0) {
                let [ua, va] = UV_AXES[side];
                found[first[side] + p[across(side)]].push((p[ua] as u16, p[va] as u16, look(key)));
            }
        }
    }
    for side in 0..6 {
        let ([ua, va], na) = (UV_AXES[side], across(side));
        let nu = dims[ua];
        let mut mask = vec![0u64; nu * dims[va]];
        for s in 0..dims[na] {
            let list = std::mem::take(&mut found[first[side] + s]);
            let Some(rows) = list.iter().map(|f| f.1).min().zip(list.iter().map(|f| f.1).max()) else { continue };
            for &(u, v, n) in &list {
                mask[v as usize * nu + u as usize] = looks[n as usize];
            }
            // A low block's walls are not stacked into one: there is a gap between them.
            let stacks = |key: u64| side < 2 || key >> 51 & 0xFF == 0xF0;
            join(&mut mask, nu, (rows.0 as usize, rows.1 as usize + 1), stacks, |u, v, du, dv, key| {
                let mut p = [0u16; 3];
                (p[na], p[ua], p[va]) = (s as u16, u as u16, v as u16);
                let list = &mut lists[(key >> 48 & 1) as usize * 2 + (key >> 59 & 1) as usize * 3];
                let shape = (side as u8 | ((key >> 49 & 3) as u8) << 3 | ((key >> 60 & 3) as u8) << 6, (key >> 51 & 0xFF) as u8);
                face(list, p, [du as u16, dv as u16], shape.0, shape.1, (key >> 32) as u16, (key as u32).to_be_bytes());
            });
        }
    }
    let counts = [0, 1, 2, 3, 4, 5].map(|k| lists[k].len() / FACE);
    let mut faces = Vec::with_capacity(lists.iter().map(Vec::len).sum());
    for l in &mut lists {
        faces.extend_from_slice(&std::mem::take(l));
    }
    Mesh { faces, counts, quads, ..Default::default() }
}

/// Of cells `i` and `j` the one with more light.
fn brighter(lights: Option<&[u8]>, i: usize, j: usize) -> usize {
    let of = |k: usize| lights.map_or(0, |l| (l[k] >> 4).max(l[k] & 15));
    if of(j) > of(i) { j } else { i }
}

/// A light of the sky (the high half) and of blocks (the low) as a face keeps it: in eight steps each, so that faces still
/// join, the sky's from full down — a face that says nothing (the far land's) is in the sky's full light. What it does to a
/// colour is the graphics card's (`os::scene`): by the time of day.
pub fn light_code(light: u8) -> u8 {
    let step = |n: u8| n.div_ceil(2).min(7);
    (7 - step(light >> 4)) << 3 | step(light & 15)
}

/// What a face looks like, packed, so that the same are joined: whether it is deep under the land, the block's bottom
/// and top, its picture's turns, its picture, its colour (see-through: water's).
pub(super) fn key(deep: bool, [bottom, top]: [u8; 2], quarter: u8, layer: u16, [r, g, b, a]: [u8; 4]) -> u64 {
    1 << 63
        | (deep as u64) << 59
        | (top as u64 - 1) << 55
        | (bottom as u64) << 51
        | (quarter as u64 & 3) << 49
        | ((a < 255 && a != SWAYS) as u64) << 48
        | (layer as u64) << 32
        | u32::from_be_bytes([r, g, b, a]) as u64
}

/// Joins the faces of rows `rows` of one slice (`mask`, `nu` wide, 0: no face) into rectangles of the same look, as
/// wide as they go and then as tall (but where `stacks` says a look's faces are not joined row on row), at most 256
/// blocks a side: `emit` gets each one's corner, size and look. The mask is left empty.
pub(super) fn join(mask: &mut [u64], nu: usize, rows: (usize, usize), stacks: impl Fn(u64) -> bool, mut emit: impl FnMut(usize, usize, usize, usize, u64)) {
    const MOST: usize = 256;
    for v in rows.0..rows.1 {
        let mut u = 0;
        while u < nu {
            let key = mask[v * nu + u];
            if key == 0 {
                u += 1;
                continue;
            }
            let mut du = 1;
            while u + du < nu && du < MOST && mask[v * nu + u + du] == key {
                du += 1;
            }
            let mut dv = 1;
            while stacks(key) && v + dv < rows.1 && dv < MOST && mask[(v + dv) * nu + u..(v + dv) * nu + u + du].iter().all(|&m| m == key) {
                dv += 1;
            }
            for row in v..v + dv {
                mask[row * nu + u..row * nu + u + du].fill(0);
            }
            emit(u, v, du, dv, key);
            u += du;
        }
    }
}

/// One face (`FACE` bytes). `side`: the side and the picture's quarter turns (`side | turns << 3`); `bounds`: the
/// block's bottom and top less one (`bottom | (top - 1) << 4`, sixteenths).
pub(super) fn face(out: &mut Vec<u8>, at: [u16; 3], size: [u16; 2], side: u8, bounds: u8, layer: u16, color: [u8; 4]) {
    for v in at {
        out.extend_from_slice(&v.to_ne_bytes());
    }
    out.extend_from_slice(&[(size[0] - 1) as u8, (size[1] - 1) as u8, side, bounds]);
    out.extend_from_slice(&layer.to_ne_bytes());
    out.extend_from_slice(&color);
}

/// Where the camera is: turned around the point it looks at (`yaw`, from the south, east is to the right), how high it
/// looks from (`pitch`, from the side to straight down) and how far (`dist`, in blocks). Angles in radians. `at`: that
/// point, in the world's blocks — not the box's, so that the camera stays put when a new box takes the old one's place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub at: [f32; 3],
}

impl Cam {
    /// From the south-east and above, looking at `at`, a box of `size` in sight.
    pub fn start(size: [u32; 3], at: [f32; 3]) -> Cam {
        Cam { yaw: 0.6, pitch: 0.75, dist: size[0].max(size[2]) as f32 * 1.15, at }
    }

    /// No lower than a little over the side, no higher than straight down; near enough to see blocks, not so far
    /// the box is a dot (with the far land around it, as far as 3072 blocks).
    pub fn kept(self, size: [u32; 3]) -> Cam {
        let side = size[0].max(size[2]) as f32;
        Cam { pitch: self.pitch.clamp(0.1, 1.55), dist: self.dist.clamp(12.0, (side * 4.0).max(3072.0)), ..self }
    }

    /// The way from `self` to `to`, at `t` from 0 to 1.
    pub fn mix(self, to: Cam, t: f32) -> Cam {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Cam { yaw: m(self.yaw, to.yaw), pitch: m(self.pitch, to.pitch), dist: m(self.dist, to.dist), at: [0, 1, 2].map(|k| m(self.at[k], to.at[k])) }
    }

    /// Where the camera is, in the world's blocks.
    pub fn eye(&self) -> [f32; 3] {
        let (sy, cy, sp, cp) = (self.yaw.sin(), self.yaw.cos(), self.pitch.sin(), self.pitch.cos());
        [self.at[0] + self.dist * cp * sy, self.at[1] + self.dist * sp, self.at[2] + self.dist * cp * cy]
    }

    /// The way through point `p` of the view (−1..1 across, −1..1 up; `aspect`: the view's width by its height) from
    /// the camera's eye: where it starts and which way it goes (of length 1), in the world's blocks. `zoom`: how many times
    /// nearer all looks.
    pub fn ray(&self, p: [f32; 2], aspect: f32, zoom: f32) -> ([f32; 3], [f32; 3]) {
        let eye = self.eye();
        let f = norm(sub(self.at, eye));
        let s = norm(cross(f, [0.0, 1.0, 0.0]));
        let u = cross(s, f);
        let k = (50f32.to_radians() / 2.0).tan() / zoom;
        let (x, y) = (p[0] * k * aspect, p[1] * k);
        (eye, norm([f[0] + s[0] * x + u[0] * y, f[1] + s[1] * x + u[1] * y, f[2] + s[2] * x + u[2] * y]))
    }

    /// To the right and up, as one sees it.
    pub fn sight(&self) -> [[f32; 3]; 2] {
        let f = norm(sub(self.at, self.eye()));
        let s = norm(cross(f, [0.0, 1.0, 0.0]));
        [s, cross(s, f)]
    }

    /// Ahead and to the right on the ground, as the camera is turned: (x, z) of a step each way.
    pub fn ground_axes(&self) -> ([f32; 2], [f32; 2]) {
        let (sy, cy) = (self.yaw.sin(), self.yaw.cos());
        ([-sy, -cy], [cy, -sy])
    }

    /// The matrix (OpenGL's order, column after column) that takes the box's points to the screen: a perspective of
    /// 50 degrees looking at `at`. `origin`: the box's corner in the world (its points are from there); `size`: the
    /// box; `aspect`: the view's width by its height; `reach`: how far from `at` the scene goes (the far land), 0 for
    /// the box alone; `near`: what is nearer than that to the eye is not drawn; `zoom`: how many times nearer all looks.
    /// Its depth as OpenGL has it, from −1 at the near plane to 1 at the far one; reversed where the card can
    /// (`os::depth_reversed`): from 1 at the near plane falling to 0 at no end.
    pub fn matrix(&self, origin: [f32; 3], size: [u32; 3], aspect: f32, reach: f32, near: f32, zoom: f32) -> [f32; 16] {
        let target = sub(self.at, origin);
        let eye = sub(self.eye(), origin);
        let f = norm(sub(target, eye));
        let s = norm(cross(f, [0.0, 1.0, 0.0]));
        let u = cross(s, f);
        let view = [s[0], u[0], -f[0], 0.0, s[1], u[1], -f[1], 0.0, s[2], u[2], -f[2], 0.0, -dot(s, eye), -dot(u, eye), dot(f, eye), 1.0];
        // All of the box from wherever it looks, and the far land as far as it goes.
        let mid = [size[0] as f32 / 2.0, size[1] as f32 / 2.0, size[2] as f32 / 2.0];
        let off = sub(target, mid);
        let radius = ((size[0] as f32).hypot(size[2] as f32).hypot(size[1] as f32) / 2.0 + dot(off, off).sqrt()).max(reach);
        let (near, far) = ((self.dist - radius * 1.5).max(self.dist * 0.02).max(near), self.dist + radius * 2.0 + 16.0);
        let k = zoom / (50f32.to_radians() / 2.0).tan();
        let (zz, zw) = if crate::os::depth_reversed() { (0.0, near) } else { ((far + near) / (near - far), 2.0 * far * near / (near - far)) };
        let proj = [k / aspect.max(0.01), 0.0, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, 0.0, zz, -1.0, 0.0, 0.0, zw, 0.0];
        let mut m = [0.0; 16];
        for c in 0..4 {
            for r in 0..4 {
                m[c * 4 + r] = (0..4).map(|k| proj[k * 4 + r] * view[c * 4 + k]).sum();
            }
        }
        m
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::world::chunk::tests::pack;
    use crate::world::nbt::write::{V, file};
    use crate::world::region::tests::{region, zlib};

    /// A block of a made-up chunk: x, y, z, its name.
    pub(in crate::world) type Block = (usize, usize, usize, &'static str);

    /// A chunk with one section (y 0 to 15) of these blocks; the rest of it air.
    fn chunk(cx: i32, cz: i32, blocks: &[Block]) -> Vec<u8> {
        let mut palette: Vec<&'static str> = vec!["minecraft:air"];
        let mut idx = vec![0u16; 4096];
        for &(x, y, z, name) in blocks {
            let k = palette.iter().position(|&p| p == name).unwrap_or_else(|| {
                palette.push(name);
                palette.len() - 1
            });
            idx[y * 256 + z * 16 + x] = k as u16;
        }
        // A name may carry its state: "minecraft:snow[layers=1]".
        let entries = palette
            .iter()
            .map(|&n| match n.strip_suffix(']').and_then(|n| n.split_once('[')) {
                Some((name, state)) => V::C(vec![("Name", V::S(name)), ("Properties", V::C(state.split(',').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k, V::S(v))).collect()))]),
                None => V::C(vec![("Name", V::S(n))]),
            })
            .collect();
        let section = V::C(vec![("Y", V::B(0)), ("block_states", V::C(vec![("palette", V::List(10, entries)), ("data", V::Longs(pack(&idx, 4, false)))]))]);
        file(V::C(vec![("DataVersion", V::I(3953)), ("xPos", V::I(cx)), ("zPos", V::I(cz)), ("Status", V::S("minecraft:full")), ("isLightOn", V::B(1)), ("sections", V::List(10, vec![section]))]))
    }

    /// A made-up dimension of region r.0.0 with these chunks (cx, cz, its blocks).
    pub(in crate::world) fn dim(name: &str, chunks: &[(i32, i32, Vec<Block>)]) -> std::path::PathBuf {
        let dir = crate::testkit::temp(name);
        std::fs::create_dir_all(dir.join("region")).unwrap();
        let list: Vec<(usize, u8, Vec<u8>, u32)> = chunks.iter().map(|(cx, cz, b)| ((cx + cz * 32) as usize, 2, zlib(&chunk(*cx, *cz, b)), 1)).collect();
        std::fs::write(dir.join("region").join("r.0.0.mca"), region(&list)).unwrap();
        dir
    }

    /// The same, of stone where `stone` says so (a block's place in its chunk).
    pub(in crate::world) fn stone_dim(name: &str, chunks: &[(i32, i32)], stone: &dyn Fn(i32, i32, [usize; 3]) -> bool) -> std::path::PathBuf {
        let all: Vec<[usize; 3]> = (0..4096).map(|i| [i % 16, i / 256, i / 16 % 16]).collect();
        let of = |cx: i32, cz: i32| all.iter().filter(|b| stone(cx, cz, **b)).map(|&[x, y, z]| (x, y, z, "minecraft:stone")).collect();
        dim(name, &chunks.iter().map(|&(cx, cz)| (cx, cz, of(cx, cz))).collect::<Vec<_>>())
    }

    fn colors(dir: &Path) -> Colors {
        Colors::new(None, Vec::new(), dir)
    }

    const ALL: Extent = Extent { slice: None, depth: None, roofed: false, deep: true, walls: false, light: false, soft: false, things: false, spawn: false, xray: false, roof: false };

    /// The square's mesh with no jar to take pictures from: every block in its colour.
    fn plain(dir: &Path, sq: Square) -> Mesh {
        build(dir, sq, ALL, &colors(dir), &mut Pictures::new(None, &HashMap::new()), None)
    }

    /// A face of the mesh: the single faces it covers (each as its block and side, `LIGHT`'s order; none for a
    /// plant's picture or a model's face), its lowest corner (a plant's block), its picture's turns, its block's bottom
    /// and top, its picture, colour, and which of the mesh's lists it is in (`Mesh::counts`: 2 is water's, 3 and on
    /// deep under the land).
    struct Face {
        units: Vec<([u16; 3], usize)>,
        low: [i32; 3],
        turns: u8,
        bounds: [u8; 2],
        layer: u16,
        color: [u8; 4],
        list: usize,
        shape: Option<u16>, // a model's face: the number of its shape
    }

    fn list(m: &Mesh) -> Vec<Face> {
        m.faces
            .chunks(FACE)
            .enumerate()
            .map(|(k, r)| {
                let at = [0, 2, 4].map(|o| u16::from_ne_bytes([r[o], r[o + 1]]));
                let (size, side) = ([r[6] as u16 + 1, r[7] as u16 + 1], (r[8] & 7) as usize);
                let mut units = Vec::new();
                let shape = (r[8] & SMALL != 0).then(|| u16::from_le_bytes([r[6], r[7]]));
                if side < 6 && shape.is_none() {
                    let [ua, va] = UV_AXES[side];
                    for a in 0..size[0] {
                        for b in 0..size[1] {
                            let mut p = at;
                            (p[ua], p[va]) = (at[ua] + a, at[va] + b);
                            units.push((p, side));
                        }
                    }
                }
                let list = (0..6).find(|&l| k < m.counts[..=l].iter().sum()).unwrap();
                let (turns, bounds) = (r[8] >> 3 & 3, [r[9] & 15, (r[9] >> 4) + 1]);
                Face { units, low: at.map(|v| v as i32), turns, bounds, layer: u16::from_ne_bytes([r[10], r[11]]), color: [r[12], r[13], r[14], r[15]], list, shape }
            })
            .collect()
    }

    /// Every single face of the mesh seen from over the land, with whether it is water's; those deep under it.
    fn units(m: &Mesh) -> Vec<([u16; 3], usize, bool)> {
        list(m).iter().filter(|f| f.list < 3).flat_map(|f| f.units.iter().map(move |&(p, s)| (p, s, f.list == 2))).collect()
    }

    fn deep(m: &Mesh) -> Vec<([u16; 3], usize, bool)> {
        list(m).iter().filter(|f| f.list >= 3).flat_map(|f| f.units.iter().map(move |&(p, s)| (p, s, f.list == 5))).collect()
    }

    /// Stone from y 0 up to `top` under every column, and these blocks.
    fn ground(top: usize, extra: &[Block]) -> Vec<Block> {
        let mut b: Vec<Block> = (0..256).flat_map(|i| (0..=top).map(move |y| (i % 16, y, i / 16, "minecraft:stone"))).collect();
        b.extend_from_slice(extra);
        b
    }

    /// Under a roof (the Nether): a cave between a floor and a roof, with a pillar hanging from the roof. The box
    /// is whole, from the floor up to the roof, whatever the cut; the cave's floor, the roof's underside and the
    /// pillar's sides and bottom are drawn, the roof's top and the box's own sides are not.
    #[test]
    fn under_a_roof_whole_and_seen_from_its_caves() {
        let mut b: Vec<Block> = (0..256).flat_map(|i| (0..=3).chain(10..=12).map(move |y| (i % 16, y, i / 16, "minecraft:stone"))).collect();
        b.extend([(8, 9, 8, "minecraft:stone"), (8, 8, 8, "minecraft:stone")]);
        let dir = dim("solid-roofed", &[(0, 0, b)]);
        let m = build(&dir, Square { x0: 0, z0: 0, n: 1 }, Extent { slice: Some(6), depth: Some(32), roofed: true, ..Extent::default() }, &colors(&dir), &mut Pictures::new(None, &HashMap::new()), None);
        assert_eq!((m.low, m.size[1]), (0, 13), "from the floor of the world up to the roof, not cut at 6");
        let all = units(&m);
        assert!(all.contains(&([4, 3, 4], 0, false)), "the cave's floor");
        assert!(all.contains(&([4, 10, 4], 1, false)), "the roof's underside");
        assert!(all.contains(&([8, 8, 8], 1, false)) && all.contains(&([8, 8, 8], 2, false)), "the pillar's bottom and sides");
        assert!(!all.iter().any(|u| u.0[1] == 12 && u.1 == 0), "no roof's top");
        assert!(!all.iter().any(|u| u.0[0] == 15 && u.1 == 2), "no box side");
        // Beside a chunk not read (here: a square of 2 × 2 with one chunk): nothing towards it, no wall of rock.
        let m = build(&dir, Square { x0: 0, z0: 0, n: 2 }, Extent { slice: Some(6), depth: Some(32), roofed: true, ..Extent::default() }, &colors(&dir), &mut Pictures::new(None, &HashMap::new()), None);
        assert!(!units(&m).iter().any(|u| u.0[0] == 15 && u.1 == 2), "no wall towards the chunk not read");
    }

    /// The Nether's roof of bedrock (full at y 12, every other column at 11, every fourth at 10) over a cave that reaches
    /// it, a block on it: left out with it, nothing of their rows is drawn nor stood on, the cave is; asked for, all is as
    /// before. The world's floor of bedrock is no roof.
    #[test]
    fn the_nether_roof_left_out() {
        let cave = |x: usize, y: usize, z: usize| (4..12).contains(&x) && (4..12).contains(&z) && (4..=11).contains(&y);
        let block = |x: usize, y: usize, z: usize| match y {
            0 | 12 => Some("minecraft:bedrock"),
            10 if (x + z).is_multiple_of(4) => Some("minecraft:bedrock"),
            11 if (x + z).is_multiple_of(2) => Some("minecraft:bedrock"),
            _ if cave(x, y, z) => None,
            _ => Some("minecraft:netherrack"),
        };
        let mut b: Vec<Block> = (0..256).flat_map(|i| (0..=12).filter_map(move |y| block(i % 16, y, i / 16).map(|n| (i % 16, y, i / 16, n)))).collect();
        b.push((1, 13, 1, "minecraft:netherrack"));
        let dir = dim("solid-nether-roof", &[(0, 0, b)]);
        let make = |roof: bool| build(&dir, Square { x0: 0, z0: 0, n: 1 }, Extent { slice: Some(6), depth: Some(32), roofed: true, roof, ..Extent::default() }, &colors(&dir), &mut Pictures::new(None, &HashMap::new()), None);
        let m = make(false);
        let all = units(&m);
        assert_eq!((m.low, m.size[1]), (0, 14));
        assert!(!all.iter().any(|u| u.0[1] >= 10), "nothing of the roof's rows, nor of what is on it");
        assert!(!all.iter().any(|u| u.0[1] == 9 && u.1 == 0), "no top of the rock under it");
        assert!(all.contains(&([6, 3, 6], 0, false)) && all.iter().any(|u| u.0 == [3, 6, 6]), "the cave's floor and walls");
        assert!(!m.room.hard([7, 12, 6]) && !m.room.hard([6, 10, 6]) && !m.room.hard([1, 13, 1]) && m.room.hard([6, 0, 6]) && m.room.hard([6, 9, 1]), "only the roof is gone");
        let m = make(true);
        let all = units(&m);
        assert!(all.contains(&([7, 12, 6], 1, false)) && all.iter().any(|u| u.0 == [1, 13, 1]) && m.room.hard([7, 12, 6]), "the roof asked for");
        // Bedrock only at the world's floor: no roof.
        assert_eq!(lid(&[256, 50, 0, 0, 3, 200, 256, 0, 1], 256), Some(4..=8), "the highest row of half or more, those under it with any, all over it");
        assert_eq!(lid(&[256, 50, 0, 0, 0], 256), None);
    }

    /// Where monsters can appear as the map sees the land from over it: on stone in the open (at night: no light saved
    /// is the sky's full light), not on glass; under a cut through the rock nothing, in a cave under the cut its floor.
    #[test]
    fn spawn_tops_seen_from_over_the_land() {
        let mut b = ground(3, &[(2, 4, 2, "minecraft:glass")]);
        b.retain(|&(x, y, z, _)| !(x == 9 && z == 9 && (1..=2).contains(&y))); // a little cave under (9, 9)
        let dir = dim("solid-spawn-tops", &[(0, 0, b)]);
        let rules = spawn::Rules::of(&spawn::Facts { version: 4000, ..Default::default() }, "minecraft:overworld");
        let tops = |cut| {
            let found = spawn_tops(&dir, Square { x0: 0, z0: 0, n: 1 }, cut, &rules, (&colors(&dir), &mut Pictures::new(None, &HashMap::new())), &|_| false);
            assert_eq!(found.len(), 1);
            found[0].1.expect("the chunk is lit")
        };
        let open = tops((None, None));
        assert_eq!(open[0], spawn::NIGHT as u8, "on stone under the sky: at night");
        assert_eq!(open[2 * 16 + 2], 0, "not on glass");
        let cut = tops((Some(2), None));
        assert_eq!(cut[0], 0, "the cut goes through rock");
        assert_eq!(cut[9 * 16 + 9], spawn::NIGHT as u8, "the cave's floor under the cut (its light not saved: full)");
        // Looked at no deeper than the map does (fair play's Nether): a floor under that is not found.
        assert_eq!(tops((Some(2), Some(1)))[9 * 16 + 9], 0, "the cave's floor two under the cut, the map looking one down");
        assert_eq!(tops((Some(2), Some(3)))[9 * 16 + 9], spawn::NIGHT as u8);
        assert!(tops((None, None)).len() == 256 && spawn_tops(&dir, Square { x0: 0, z0: 0, n: 1 }, (None, None), &rules, (&colors(&dir), &mut Pictures::new(None, &HashMap::new())), &|_| true).is_empty(), "a chunk known is not read again");
    }

    /// The layer of monsters in 3D: over flat stone with nothing on it (the highest blocks of the square) the feet's cells
    /// are in the box (a cell more than the blocks), at night as under the sky. Without the layer the box is as it was.
    #[test]
    fn spawn_over_the_highest_blocks() {
        let dir = dim("solid-spawn-flat", &[(0, 0, ground(3, &[]))]);
        let rules = spawn::Rules::of(&spawn::Facts { version: 4000, ..Default::default() }, "minecraft:overworld");
        let with = Extent { spawn: true, ..ALL };
        let m = build(&dir, Square { x0: 0, z0: 0, n: 1 }, with, &colors(&dir), &mut Pictures::new(None, &HashMap::new()), Some(&rules));
        assert_eq!((m.size, m.low), ([16, 5, 16], 0), "up to the cell over the stone");
        assert_eq!(m.areas.at([0, 4, 0]), spawn::NIGHT, "on the stone");
        assert_eq!(m.areas.at([9, 4, 9]), spawn::NIGHT);
        assert_eq!(m.areas.count(None, true), [0, 256]);
        assert_eq!(plain(&dir, Square { x0: 0, z0: 0, n: 1 }).size, [16, 4, 16], "no layer: up to the stone");
    }

    /// Two stone blocks side by side on a floor: the face between them is not drawn, the box's walls are, its bottom
    /// only from under the land, and the sky over everything. Faces that look the same are joined.
    #[test]
    fn hidden_faces_are_left_out() {
        let dir = dim("solid-hidden", &[(0, 0, ground(13, &[(4, 14, 4, "minecraft:stone"), (5, 14, 4, "minecraft:stone")]))]);
        let m = plain(&dir, Square { x0: 0, z0: 0, n: 1 });
        assert_eq!(m.chunks, 1);
        // The box: from the world's bottom up to the two blocks (y 14).
        assert_eq!((m.size, m.low), ([16, 15, 16], 0));
        let faces = units(&m);
        assert!(faces.iter().all(|f| !f.2) && m.water_faces() == 0);
        // The floor's tops but under the two blocks: 254; the two blocks: tops 2, sides 6 (not between them); the
        // walls, from 12 under the lowest floor (y 13): 13 rows of 16 on 4 sides.
        assert_eq!(faces.len(), 254 + 2 + 6 + 13 * 16 * 4);
        assert!(!faces.contains(&([4, 14, 4], 2, false)) && !faces.contains(&([5, 14, 4], 3, false)), "between the two blocks");
        assert!(faces.contains(&([4, 14, 4], 3, false)) && faces.contains(&([5, 14, 4], 2, false)));
        assert!(!faces.contains(&([4, 13, 4], 0, false)) && faces.contains(&([6, 13, 4], 0, false)), "under a block, by it");
        assert!(faces.iter().all(|f| f.1 != 1) && deep(&m).len() == 256 && deep(&m).iter().all(|f| f.1 == 1 && f.0[1] == 0), "the world's bottom, from under it");
        // Joined: the floor's top in 4 rectangles around the two blocks, their tops in 1, their sides in 4, the walls
        // in 4; the bottom in 1.
        assert_eq!((m.faces(), m.counts), (4 + 1 + 4 + 4 + 1, [13, 0, 0, 1, 0, 0]));
        assert_eq!(m.bytes(), m.faces() * FACE);
        // Only as seen from over the land: the same faces, the box no deeper than its walls, nothing deep.
        let over = build(&dir, Square { x0: 0, z0: 0, n: 1 }, Extent::default(), &colors(&dir), &mut Pictures::new(None, &HashMap::new()), None);
        assert_eq!((over.low, over.size, units(&over).len(), over.counts), (1, [16, 14, 16], faces.len(), [13, 0, 0, 0, 0, 0]));
        let wall = list(&m).into_iter().find(|f| f.units.len() == 13 * 16).unwrap();
        assert_eq!(wall.layer, 0, "no pictures: plain white with the block's colour");
    }

    /// X-ray: the stone is left out, the ore in it shows all its sides; of the stone only its faces on the air are drawn,
    /// as thin glass (the land's top, a cave's floor and roof); water is paler than water, and lava is pale and seen
    /// through, the ore behind it drawn.
    #[test]
    fn xray_leaves_the_ground_out() {
        let blocks = ground(6, &[(4, 3, 4, "minecraft:diamond_ore"), (9, 7, 9, "minecraft:water"), (2, 7, 2, "minecraft:lava"), (2, 5, 2, "minecraft:iron_ore")]);
        let gone = [(4, 3, 4), (2, 5, 2), (6, 2, 6)]; // the ores' places, and a cave
        let blocks: Vec<Block> = blocks.into_iter().filter(|b| !gone.contains(&(b.0, b.1, b.2)) || b.3 != "minecraft:stone").collect();
        let dir = dim("solid-xray", &[(0, 0, blocks)]);
        let m = build(&dir, Square { x0: 0, z0: 0, n: 1 }, Extent { xray: true, ..ALL }, &colors(&dir), &mut Pictures::new(None, &HashMap::new()), None);
        let all = list(&m);
        let at = |p: [u16; 3]| all.iter().filter(|f| f.units.iter().any(|u| u.0 == p)).count();
        assert_eq!(at([4, 3, 4]), 6, "the ore, all round");
        assert_eq!(at([2, 5, 2]), 6, "the ore under the lava too");
        assert_eq!(at([8, 3, 8]) + at([8, 0, 8]), 0, "no stone in the stone");
        let glass = |p: [u16; 3], side: usize| all.iter().filter(|f| f.units.contains(&(p, side))).map(|f| (f.color[3], f.list)).collect::<Vec<_>>();
        let pale = vec![(PALE[2], 2)];
        assert_eq!((glass([0, 6, 0], 0), glass([6, 1, 6], 0), glass([6, 3, 6], 1)), (pale.clone(), pale.clone(), pale), "the land's top, the cave's floor and roof");
        assert_eq!(glass([9, 6, 9], 0), vec![], "not under water");
        let water = all.iter().find(|f| f.units.contains(&([9, 7, 9], 0))).unwrap();
        let lava = all.iter().find(|f| f.units.contains(&([2, 7, 2], 0))).unwrap();
        assert_eq!((water.color[3], water.list, lava.color[3], lava.list), (PALE[0], 2, PALE[1], 2), "pale, among water's");
        assert_eq!(m.room.ray([4.5, 7.5, 4.5], [0.0, -1.0, 0.0], 60.0).map(|hit| hit.0), Some([4, 3, 4]), "pointed at through the ground");
        // Without x-ray, the ore is shut in the stone.
        assert_eq!(list(&plain(&dir, Square { x0: 0, z0: 0, n: 1 })).iter().filter(|f| f.units.iter().any(|u| u.0 == [4, 3, 4])).count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A square with no land (the End's void; land never made): a whole mesh all the same, with no faces, to be drawn as any other.
    #[test]
    fn nothing_there() {
        let dir = dim("solid-nothing", &[(0, 0, Vec::new())]);
        for (x0, deep, roofed) in [(0, false, false), (0, true, false), (40, true, false), (40, false, true)] {
            let m = build(&dir, Square { x0, z0: 0, n: 2 }, Extent { deep, roofed, light: true, soft: true, ..Extent::default() }, &colors(&dir), &mut Pictures::new(None, &HashMap::new()), None);
            assert_eq!((m.faces.len(), m.counts, m.size[0], m.size[2]), (0, [0; 6], 32, 32));
            assert!(m.layers > 0 && m.pictures.iter().all(|l| !l.is_empty()) && m.size[1] > 0 && m.middle.is_finite(), "{} {:?}", m.layers, m.size);
            assert_eq!(m.cells.len(), (m.size[0] * m.size[1] * m.size[2]) as usize);
            assert!(m.room.ray([4.0, 4.0, 4.0], [0.0, -1.0, 0.0], 60.0).is_none() && m.room.top(4, 4).is_none());
        }
    }

    /// A pool on stone: its water is a mesh of its own, the faces of the stone under it are drawn (seen through it),
    /// and where water meets the box's wall it is closed off with water too. A cave shut in under the stone is apart:
    /// seen from under the land; where the box's wall cuts one, a dark patch closes it.
    #[test]
    fn water_apart_and_caves_deep() {
        // A hollow at y 1, shut in by the stone over it; another at the east wall.
        let mut blocks = ground(3, &[]);
        blocks.retain(|b| !(b.1 == 1 && (6..9).contains(&b.0) && (6..9).contains(&b.2)) && (b.0, b.1, b.2) != (15, 1, 3));
        // The pool: two blocks of water at the west edge.
        for x in 0..2 {
            blocks.retain(|b| (b.0, b.1, b.2) != (x, 3, 0));
            blocks.push((x, 3, 0, "minecraft:water"));
        }
        let dir = dim("solid-water", &[(0, 0, blocks)]);
        let m = plain(&dir, Square { x0: 0, z0: 0, n: 1 });
        let (faces, deep) = (units(&m), deep(&m));
        let water: Vec<_> = faces.iter().filter(|f| f.2).collect();
        // Water: the tops of both, and the walls it meets: the west of the first, the north of both; joined into 3.
        assert_eq!((water.len(), m.water_faces()), (2 + 1 + 2, 3));
        assert!(water.iter().any(|f| f.0 == [0, 3, 0] && f.1 == 0));
        assert!(water.iter().any(|f| f.0 == [0, 3, 0] && f.1 == 3));
        // Under the water the stone's top is drawn; the hollow's faces only deep: its floor, its roof, its walls.
        assert!(faces.contains(&([0, 2, 0], 0, false)) && faces.contains(&([1, 2, 0], 0, false)));
        assert!(!faces.iter().any(|f| (6..9).contains(&f.0[0]) && (6..9).contains(&f.0[2]) && f.0[1] <= 2 && !f.2));
        assert!(deep.contains(&([7, 0, 7], 0, false)) && deep.contains(&([7, 2, 7], 1, false)) && deep.contains(&([5, 1, 7], 2, false)));
        // The cave at the wall: shut with a dark patch from outside, its own faces deep.
        let patch = list(&m).into_iter().find(|f| f.units.contains(&([15, 1, 3], 2))).unwrap();
        let shut = SHUT.map(|v| (v as f32 * LIGHT[2]) as u8);
        assert!(patch.list == 0 && patch.color[..3] == shut && deep.contains(&([14, 1, 3], 2, false)));
        // Only water's are see-through.
        assert!(list(&m).iter().all(|f| (f.color[3] < 255) == (f.list % 3 == 2)));
    }

    /// The square's edges are walls: a block on the edge shows its side to the outside, the same block inside does
    /// not; a chunk not there is a hole whose neighbours show their sides to it.
    #[test]
    fn edges_closed_and_holes_open() {
        // A 2×2 square of flat stone.
        let dir = dim("solid-edges", &[(0, 0, ground(0, &[])), (1, 0, ground(0, &[])), (0, 1, ground(0, &[])), (1, 1, ground(0, &[]))]);
        let all = plain(&dir, Square { x0: 0, z0: 0, n: 2 });
        let faces = units(&all);
        // Every top; walls only along the square's edges (4 sides of 32), none between the chunks; joined: 1 top, 4 walls (and the bottom, deep).
        assert_eq!((faces.len(), all.faces()), (32 * 32 + 4 * 32, 6));
        assert!(faces.contains(&([0, 0, 5], 3, false)) && faces.contains(&([31, 0, 5], 2, false)));
        assert!(!faces.contains(&([15, 0, 5], 2, false)) && !faces.contains(&([16, 0, 5], 3, false)));
        // Without the two southern chunks (never made): the northern ones show their south.
        let north = dim("solid-edges-half", &[(0, 0, ground(0, &[])), (1, 0, ground(0, &[]))]);
        let half = plain(&north, Square { x0: 0, z0: 0, n: 2 });
        assert_eq!((half.chunks, units(&half).len()), (2, 32 * 16 + 32 + 16 * 2 + 32));
        assert!(units(&half).contains(&([3, 0, 15], 4, false)));
        // A square with no chunks saved: no faces (`nothing_there`).
        let none = plain(&dir, Square { x0: 10, z0: 10, n: 2 });
        assert_eq!((none.chunks, none.faces.len()), (0, 0));
    }

    /// The height cut: the mesh is the same (the card cuts it), the box's walls go down to the world's bottom, and what the
    /// cut goes through is made by the room.
    #[test]
    fn a_cut_square() {
        let mut blocks = ground(13, &[]);
        blocks.retain(|b| !((8..10).contains(&b.0) && b.2 == 8 && (5..9).contains(&b.1)));
        let dir = dim("solid-cut", &[(0, 0, blocks)]);
        let mut m = build(&dir, Square { x0: 0, z0: 0, n: 1 }, Extent { walls: true, ..ALL }, &colors(&dir), &mut Pictures::new(None, &HashMap::new()), None);
        assert!(units(&m).contains(&([0, 0, 5], 3, false)), "the wall down to the bottom");
        m.room.cut = Some(7);
        let (faces, land) = m.room.caps();
        let area: usize = faces.chunks(FACE).map(|r| (r[6] as usize + 1) * (r[7] as usize + 1)).sum();
        assert_eq!((faces.len() / FACE, area), (land, 254), "the rock at the cut, but over the cave it opens");
    }

    /// Light as the game saved it, in a face's few steps: the sky's full light is nothing said.
    #[test]
    fn light_on_faces() {
        assert_eq!([0xF0, 0xD0, 0x00, 0x0E, 0x21].map(light_code), [0, 0, 7 << 3, 7 << 3 | 7, 6 << 3 | 1]);
        let lights = [0x10u8, 0x0C];
        assert_eq!((brighter(Some(&lights), 0, 1), brighter(None, 0, 1)), (1, 0));
    }

    /// With the game's jar: blocks get their pictures, plants    /// With the game's jar: blocks get their pictures, plants are crossed pictures (a tall one's upper half its own),
    /// a torch has its model's faces, what is under leaves is drawn, and grass and leaves take the biome's colour (no biomes in
    /// these chunks: as in plains).
    #[test]
    fn pictures_plants_and_leaves() {
        let jar = crate::world::textures::tests::jar(&crate::testkit::temp("solid-jar"));
        let extra = [(2, 4, 2, "minecraft:short_grass"), (5, 4, 5, "minecraft:oak_leaves"), (8, 4, 8, "minecraft:tall_grass[half=lower]"), (8, 5, 8, "minecraft:tall_grass[half=upper]"), (11, 4, 11, "minecraft:torch")];
        let dir = dim("solid-pictures", &[(0, 0, ground(3, &extra))]);
        let mut pictures = Pictures::new(Some(&jar), &HashMap::new());
        let m = build(&dir, Square { x0: 0, z0: 0, n: 1 }, ALL, &Colors::new(Some(jar.clone()), Vec::new(), &dir), &mut pictures, None);
        let faces = list(&m);
        // Plants: 2 crossed pictures for the grass, 2 for each half of the tall grass, the upper half's another
        // picture; all of them in the plants' part of the mesh.
        let plants: Vec<&Face> = faces.iter().filter(|f| f.list == 1).collect();
        assert_eq!(plants.len(), 6);
        assert!(faces.iter().all(|f| (f.units.is_empty() && f.shape.is_none()) == (f.list == 1)));
        let half = |y: i32| plants.iter().filter(|f| f.low == [8, y, 8]).map(|f| f.layer).collect::<Vec<_>>();
        assert!(half(4).len() == 2 && half(5).len() == 2 && half(4)[0] != half(5)[0] && half(4)[0] != 0);
        let grass = plants.iter().find(|f| f.low == [2, 4, 2]).unwrap();
        let c = crate::world::draw::GRASS.map(|v| (v as f32 * PLANT_LIGHT) as u8);
        assert_eq!(grass.color, [c[0], c[1], c[2], 255]);
        // Leaves: every side but the one on the stone, coloured as leaves; the stone's top is drawn under them, under
        // the plants and the torch.
        let all = units(&m);
        assert!([0, 2, 3, 4, 5].iter().all(|&s| all.contains(&([5, 4, 5], s, false))) && !all.contains(&([5, 4, 5], 1, false)));
        let top = faces.iter().find(|f| f.units.contains(&([5, 4, 5], 0))).unwrap();
        let f = crate::world::draw::FOLIAGE;
        assert!(top.layer != 0 && top.color == [f[0], f[1], f[2], SWAYS]);
        assert!(all.contains(&([5, 3, 5], 0, false)) && all.contains(&([2, 3, 2], 0, false)) && all.contains(&([11, 3, 11], 0, false)));
        assert_eq!(faces.iter().filter(|f| f.low == [11, 4, 11] && f.shape.is_some()).count(), 1, "the torch's top, all this jar's torch has");
        // The stone: its picture, not coloured; the pictures go with the mesh, five levels.
        let stone = faces.iter().find(|f| f.units.contains(&([0, 3, 0], 0))).unwrap();
        assert!(stone.layer != 0 && stone.color == [255, 255, 255, 255]);
        assert_eq!((m.layers, m.pictures.len()), (pictures.count(), crate::world::textures::LEVELS));
    }

    /// More than 256 kinds of blocks in a square (a village full of a mod's furniture): each keeps its own look, none
    /// takes another's of a near colour.
    #[test]
    fn many_kinds_keep_their_looks() {
        let mut kinds = Kinds::new(&mut Pictures::new(None, &HashMap::new()));
        let ids: Vec<u16> = (0..600u32).map(|n| kinds.kind_of(Kind { color: [(n % 256) as u8, (n / 256) as u8, 7], look: crate::world::textures::Block::default(), joins: true })).collect();
        let distinct: std::collections::HashSet<u16> = ids.iter().copied().collect();
        assert_eq!((distinct.len(), ids[599]), (600, 601));
    }

    /// A stair: its model's faces apart from the joined ones (marked `SMALL`, each with the number of its shape), its
    /// bottom left out on the stone it stands on, and the stone's top still drawn under it (the stair has gaps).
    #[test]
    fn stairs_by_their_model() {
        let jar = crate::world::textures::tests::jar(&crate::testkit::temp("solid-boxes-jar"));
        let extra = [(5, 4, 5, "minecraft:oak_stairs[facing=east,half=bottom]")];
        let dir = dim("solid-boxes", &[(0, 0, ground(3, &extra))]);
        let mut pictures = Pictures::new(Some(&jar), &HashMap::new());
        let m = build(&dir, Square { x0: 0, z0: 0, n: 1 }, ALL, &Colors::new(Some(jar.clone()), Vec::new(), &dir), &mut pictures, None);
        let faces = list(&m);
        let small: Vec<&Face> = faces.iter().filter(|f| f.shape.is_some()).collect();
        assert!(!small.is_empty() && small.iter().all(|f| f.low == [5, 4, 5] && f.list == 0 && f.layer != 0));
        // The slab's five sides but its bottom, the step's five sides; ten shapes but the same ones once.
        assert_eq!((small.len(), m.quads.len()), (10, 11));
        // The step's top: x 8..16, z 0..16, at y 16.
        let corners = |f: &Face| {
            let mut c = [0, 1, 2, 3].map(|i| m.quads[f.shape.unwrap() as usize].at(i).map(|v| v as i32));
            c.sort();
            c
        };
        assert!(small.iter().any(|f| corners(f) == [[8, 16, 0], [8, 16, 16], [16, 16, 0], [16, 16, 16]]));
        assert!(units(&m).contains(&([5, 3, 5], 0, false)), "the stone's top under the stair");
        // One walks onto it, not into a whole block: its slab, its step.
        let body = room::Body { feet: [5.1, 6.0, 5.2], ..Default::default() };
        let stood = (0..60).fold(body, |b, _| b.walk(&m.room, 1.0 / 60.0, false));
        assert!(stood.stands && (stood.feet[1] - 4.5).abs() < 1e-3, "on the slab of the stair: {stood:?}");
    }

    /// Blocks in their states: a log lying along x shows its ends east and west, a furnace its front where it faces; a
    /// layer of snow is low, hides the top of the block under it and keeps its own top; slabs at their halves.
    #[test]
    fn states_turn_and_lower_blocks() {
        let jar = crate::world::textures::tests::jar(&crate::testkit::temp("solid-states-jar"));
        let extra = [(2, 4, 2, "minecraft:snow[layers=1]"), (3, 4, 2, "minecraft:snow[layers=1]"), (5, 4, 5, "minecraft:oak_log[axis=x]"), (8, 4, 8, "minecraft:furnace[facing=east,lit=false]"), (11, 4, 11, "minecraft:oak_slab[type=top,waterlogged=false]")];
        let dir = dim("solid-states", &[(0, 0, ground(3, &extra))]);
        let mut pictures = Pictures::new(Some(&jar), &HashMap::new());
        let m = build(&dir, Square { x0: 0, z0: 0, n: 1 }, ALL, &Colors::new(Some(jar.clone()), Vec::new(), &dir), &mut pictures, None);
        let faces = list(&m);
        let at = |p: [u16; 3], side: usize| faces.iter().find(|f| f.units.contains(&(p, side)));
        // Snow: its top at 2 sixteenths (the two layers side by side joined into one), its open walls; the stone's top
        // under it is hidden, the stone's beside it is not.
        let snow = at([2, 4, 2], 0).unwrap();
        assert!(snow.bounds == [0, 2] && snow.units.len() == 2);
        assert!(at([2, 4, 2], 3).is_some_and(|f| f.bounds == [0, 2]) && at([2, 4, 2], 1).is_none());
        assert!(at([2, 3, 2], 0).is_none() && at([4, 3, 2], 0).is_some());
        // The log: ends east and west (one picture), bark on top (another), turned a quarter.
        let (end, top) = (at([5, 4, 5], 2).unwrap(), at([5, 4, 5], 0).unwrap());
        assert!(at([5, 4, 5], 3).unwrap().layer == end.layer && top.layer != end.layer && top.turns % 2 == 1);
        // The furnace's front east, its sides elsewhere.
        let (front, side) = (at([8, 4, 8], 2).unwrap(), at([8, 4, 8], 5).unwrap());
        assert!(front.layer != side.layer && front.turns == 0);
        // The upper slab: from 8 to 16; its bottom is drawn (it hangs over air), and so is the stone's top under it.
        assert!(at([11, 4, 11], 1).is_some_and(|f| f.bounds == [8, 16]) && at([11, 3, 11], 0).is_some());
    }

    /// One block read from its chunk: its name and state; a chest's things summed, most first; a chest the game has not
    /// filled yet.
    #[test]
    fn a_block_and_what_it_holds() {
        use crate::world::chunk::tests::chunk_118;
        use crate::world::nbt::write::V;
        let dir = std::env::temp_dir().join(format!("modivi-pointed-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("region")).unwrap();
        let item = |id: &'static str, n: i32| V::C(vec![("id", V::S(id)), ("count", V::I(n))]);
        let chest = V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(3)), ("y", V::I(64)), ("z", V::I(4)), ("Items", V::List(10, vec![item("minecraft:stick", 1), item("minecraft:diamond", 3), item("minecraft:diamond", 2)]))]);
        let loot = V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(5)), ("y", V::I(64)), ("z", V::I(5)), ("LootTable", V::S("minecraft:chests/simple_dungeon"))]);
        let c = chunk_118(1, "minecraft:full", true, vec![("block_entities", V::List(10, vec![chest, loot]))]);
        std::fs::write(dir.join("region/r.0.0.mca"), region::tests::region(&[(0, 2, region::tests::zlib(&c), 1)])).unwrap();
        let grass = pointed(&dir, [3, 63, 4]).unwrap();
        assert_eq!((grass.name.as_str(), grass.state.as_str(), grass.holds), ("minecraft:grass_block", "snowy=false", false));
        let p = pointed(&dir, [3, 64, 4]).unwrap();
        assert_eq!((p.holds, p.loot, p.items), (true, false, vec![("minecraft:diamond".to_string(), 5), ("minecraft:stick".to_string(), 1)]));
        let p = pointed(&dir, [5, 64, 5]).unwrap();
        assert_eq!((p.holds, p.loot, p.items.len()), (true, true, 0));
        assert!(pointed(&dir, [600, 64, 5]).is_none(), "no region there");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The camera looks at its point: that point lands in the middle of the view, wherever the box is.
    #[test]
    fn camera_looks_at_the_middle() {
        let size = [128, 60, 128];
        // The box from (1000, 50, -2000) in the world; the camera looks at its middle, and then at a point off it.
        let origin = [1000.0, 50.0, -2000.0];
        for (cam, p) in [(Cam::start(size, [1064.0, 80.0, -1936.0]), [64.0, 30.0, 64.0, 1.0]), (Cam { yaw: 2.0, pitch: 1.2, dist: 40.0, at: [1100.0, 60.0, -1990.0] }, [100.0, 10.0, 10.0, 1.0])] {
            let m = cam.matrix(origin, size, 1.6, 0.0, 0.5, 1.0);
            let clip: Vec<f32> = (0..4).map(|r| (0..4).map(|k| m[k * 4 + r] * p[k]).sum()).collect();
            assert!(clip[3] > 0.0 && (clip[0] / clip[3]).abs() < 1e-4 && (clip[1] / clip[3]).abs() < 1e-4, "{clip:?}");
            assert!((-1.0..1.0).contains(&(clip[2] / clip[3])), "between near and far");
        }
        let kept = Cam { yaw: 0.0, pitch: 3.0, dist: 1.0, at: [0.0; 3] }.kept(size);
        assert_eq!((kept.pitch, kept.dist), (1.55, 12.0));
        // Ahead of a camera from the south is north (−z), to its right east (+x).
        assert_eq!(Cam { yaw: 0.0, ..kept }.ground_axes(), ([-0.0, -1.0], [1.0, -0.0]));
    }
}
