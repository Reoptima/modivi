//! The far land up close: around the 3D view's square, tiles of 256 × 256 blocks of the world's own blocks, in cells of 2 or 4
//! blocks, each with its block's picture — trees stand with their leaves, houses with their walls, overhangs over the air
//! under them, as Voxy and Distant Horizons show the far land (the rings farther out are heights and colours alone:
//! `far.rs`). A tile is made of its chunks and those around it, in the background; what the sky's light does not reach is not
//! drawn. The faces go to the graphics card and are not kept here.

use super::chunk::{self, Names};
use super::draw::{Colors, Look, Tint};
use super::solid::{self, FAR_WATER, LIGHT, Square, face, join};
use super::textures::{Biome, Pictures, Shape};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// A tile's side in blocks, and in chunks.
pub const TILE: i32 = 256;
const CHUNKS: usize = (TILE / 16) as usize;

/// A tile: where (in tiles), and its cells' size as a power of two (0: a block, 1: 2 blocks, 2: 4 blocks).
pub type Key = (i32, i32, u8);

/// A tile made: its faces (`solid::FACE` each, in its cells), the world's height of its lowest cell, how many cells high.
/// `pictures`: the library's that came since they were last given, and the number of the first.
pub struct Tile {
    pub key: Key,
    pub faces: Vec<u8>,
    pub low: i32,
    pub high: usize,
    pub pictures: Option<(Vec<Vec<u8>>, usize)>,
}

/// What a block is here: nothing (a plant, a torch), a whole block, leaves, water, or a cover (a layer of snow, a carpet:
/// seen on what is under it).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Nothing,
    Whole,
    Leaves,
    Water,
    Cover,
}

/// How a block looks from afar: its top's, sides' and bottom's pictures (0: none, its colour), whether the biome colours them.
#[derive(Clone, Debug, PartialEq)]
struct Stuff {
    is: Is,
    layers: [u16; 3],
    tinted: [bool; 3],
    tint: Option<Tint>,
    color: [u8; 3],
}

/// The blocks met in all tiles and their pictures, for as long as the view is open.
pub struct Library {
    inner: Mutex<Inner>,
}

struct Inner {
    pictures: Pictures,
    of: HashMap<String, u16>, // a block with its state -> its stuff
    pairs: HashMap<(u16, u16), u16>, // a block under a cover
    list: Vec<Stuff>,
    given: usize, // the pictures given to the card so far
}

/// How dark water is from afar, of its picture's and biome's colours: the square's is seen through to its bottom.
const DEPTH: f32 = 0.52;

/// No cave is taller than this (blocks), as far as it is shut by the dark.
const TALL: i32 = 24;

/// What one sees where a cave goes on out of the sky's light.
const NIGHT: [u8; 3] = [26, 27, 32];

/// A cell of a tile: dark air, air the sky's light reaches, deep under the land, a chunk not there; from here on, stuff. In
/// the two high bits of stuff, how many quarters of the cell are empty over it: its top is where the land's really is.
const DARK: u16 = 0;
const AIR: u16 = 1;
const DEEP: u16 = 2;
const MISSING: u16 = 3;
const STUFF: u16 = 4;
const NUMBER: u16 = 0x3FFF;
/// No more kinds of stuff are told apart (there is room for a little more in a cell's number).
const KINDS: usize = 16_000;
/// No more of a world's height is shown (blocks), as of the square (`solid.rs`): its upper part.
const HIGH: i32 = 1024;

impl Inner {
    /// The number of a kind of stuff: past `KINDS`, of the one most like it.
    fn number(&mut self, s: Stuff) -> u16 {
        let at = self.list.iter().position(|o| *o == s).unwrap_or_else(|| {
            if self.list.len() < KINDS {
                self.list.push(s);
                return self.list.len() - 1;
            }
            let far = |o: &Stuff| (o.is != s.is) as i32 * 1_000_000 + (0..3).map(|k| (o.color[k] as i32 - s.color[k] as i32).pow(2)).sum::<i32>();
            self.list.iter().enumerate().min_by_key(|(_, o)| far(o)).map_or(0, |(k, _)| k)
        });
        at as u16
    }
}

impl Library {
    pub fn new(colors: &Colors) -> Library {
        let (game, mods) = colors.jars();
        Library { inner: Mutex::new(Inner { pictures: Pictures::new(game, mods), of: HashMap::new(), pairs: HashMap::new(), list: Vec::new(), given: 0 }) }
    }

    /// The stuff of the names met since the last time (`of`: a name's number -> its stuff).
    fn learn(&self, names: &Names, of: &mut Vec<u16>, colors: &Colors) {
        if of.len() == names.list.len() {
            return;
        }
        let Ok(mut l) = self.inner.lock() else { return };
        for key in &names.list[of.len()..] {
            let n = match l.of.get(key) {
                Some(n) => *n,
                None => {
                    let s = stuff(key, colors, &mut l.pictures);
                    let n = l.number(s);
                    l.of.insert(key.clone(), n);
                    n
                }
            };
            of.push(n);
        }
    }

    /// A block with a cover on it: its top is the cover's.
    fn pair(&self, under: u16, cover: u16) -> u16 {
        let Ok(mut l) = self.inner.lock() else { return under };
        if let Some(n) = l.pairs.get(&(under, cover)) {
            return *n;
        }
        let (Some(a), Some(c)) = (l.list.get(under as usize).cloned(), l.list.get(cover as usize).cloned()) else { return under };
        // The cover's colours with the block's sides: one tint for both, the side's where they differ.
        let s = Stuff { layers: [c.layers[0], a.layers[1], a.layers[2]], tinted: [c.tinted[0], a.tinted[1], a.tinted[2]], tint: a.tint.or(c.tint), color: if c.layers[0] == 0 { c.color } else { a.color }, ..a };
        let n = l.number(s);
        l.pairs.insert((under, cover), n);
        n
    }

    fn list(&self) -> Vec<Stuff> {
        self.inner.lock().map(|l| l.list.clone()).unwrap_or_default()
    }

    /// The pictures the card has not; the game's files let go.
    fn give(&self) -> Option<(Vec<Vec<u8>>, usize)> {
        let mut l = self.inner.lock().ok()?;
        l.pictures.rest();
        let n = l.pictures.count();
        if n == l.given {
            return None;
        }
        let from = std::mem::replace(&mut l.given, n);
        Some((l.pictures.levels_from(from), from))
    }

    fn biome(&self, id: &str) -> Biome {
        self.inner.lock().map(|mut l| l.pictures.biome(id)).unwrap_or_default()
    }
}

/// How the block `key` ("minecraft:oak_log[axis=x]") looks from afar.
fn stuff(key: &str, colors: &Colors, pictures: &mut Pictures) -> Stuff {
    let (name, state) = key.strip_suffix(']').and_then(|k| k.split_once('[')).unwrap_or((key, ""));
    let none = Stuff { is: Is::Nothing, layers: [0; 3], tinted: [false; 3], tint: None, color: [0; 3] };
    let (color, wet) = match colors.look(name) {
        Look::Air => return none,
        Look::Water(c) => ([c.r(), c.g(), c.b()], true),
        Look::Solid(c) => ([c.r(), c.g(), c.b()], false),
    };
    let block = pictures.block(if wet { "minecraft:water" } else { name }, if wet { "" } else { state });
    if wet {
        let layer = match block.shape {
            Shape::Cube { sides, .. } => sides[0].unwrap_or(0),
            _ => 0,
        };
        return Stuff { is: Is::Water, layers: [layer; 3], tinted: [true; 3], tint: Some(Tint::Water), color };
    }
    match block.shape {
        Shape::Cube { sides, tinted, bounds, .. } => {
            let side = |k: usize| sides[k].unwrap_or(0);
            let is = if bounds[1] - bounds[0] < 6 {
                Is::Cover
            } else if name.contains("leaves") {
                Is::Leaves
            } else {
                Is::Whole
            };
            Stuff { is, layers: [side(0), side(2).max(side(4)), side(1)], tinted: [tinted[0], tinted[2] || tinted[4], tinted[1]], tint: block.tint, color }
        }
        // A model: as much of a block as it fills; the pictures of its biggest faces.
        Shape::Model(faces) => {
            let fills = block.part.as_ref().map_or(1.0, |p| p.solid.iter().map(|[a, b]| (0..3).map(|k| (b[k].min(1.0) - a[k].max(0.0)).max(0.0)).product::<f32>()).sum::<f32>());
            let top = block.part.as_ref().map_or(1.0, |p| p.solid.iter().map(|s| s[1][1]).fold(0.0, f32::max));
            let is = match () {
                _ if fills >= 0.4 => Is::Whole,
                _ if top > 0.0 && top <= 0.3 && fills > 0.02 => Is::Cover,
                _ => return none,
            };
            let mut best = [(0.0f32, 0u16, false); 3];
            for f in &faces {
                let at = [0, 1, 2, 3].map(|i| f.quad.at(i));
                let uv = [0, 1, 2, 3].map(|i| f.quad.uv(i));
                let wide = |k: usize| uv.iter().map(|u| u[k]).fold(0.0, f32::max) - uv.iter().map(|u| u[k]).fold(16.0, f32::min);
                // A piece of a picture would be repeated with its neighbours.
                if wide(0) < 11.0 || wide(1) < 11.0 {
                    continue;
                }
                let area = (0..3).map(|k| at.iter().map(|p| p[k]).fold(f32::MIN, f32::max) - at.iter().map(|p| p[k]).fold(f32::MAX, f32::min)).filter(|d| *d > 0.5).product::<f32>();
                let k = match f.light {
                    0 => 0,
                    1 => 2,
                    _ => 1,
                };
                if area > best[k].0 {
                    best[k] = (area, f.layer, f.tinted);
                }
            }
            let any = best.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default();
            let of = best.map(|b| if b.0 > 0.0 { b } else { any });
            Stuff { is, layers: of.map(|b| b.1), tinted: of.map(|b| b.2), tint: block.tint, color }
        }
        Shape::Plain => Stuff { is: if name.contains("leaves") { Is::Leaves } else { Is::Whole }, color, ..none },
        Shape::Plant(_) | Shape::Skip => none,
    }
}

/// A chunk in cells: from cell height `y0` up, column by column, `h` of each; under it all is deep, over it the sky's air.
/// Its biomes, a quarter each way.
struct Cells {
    y0: i32,
    h: usize,
    data: Vec<u16>,
    biomes: [u16; 4],
}

/// A chunk's blocks in cells of `1 << v` blocks.
fn cells(tag: &super::nbt::Tag, b: &chunk::Blocks, of: &[u16], list: &[Stuff], v: u8, lib: &Library, biome: &mut dyn FnMut(&str) -> u16) -> Option<Cells> {
    let c = 1usize << v;
    let n = 16 / c;
    let sky = sky_light(tag);
    let is = |id: u16| of.get(id as usize).map_or(Is::Nothing, |s| list[*s as usize].is);
    // From the highest block down to a little under where the sky's light still comes.
    let top = b.sections.iter().filter(|s| (0..4096).any(|i| is(s.at(i)) != Is::Nothing)).map(|s| s.y).max()?;
    let deepest = top - HIGH / 16 + 1;
    let lit = sky.iter().filter(|(y, l)| *y <= top && l.iter().any(|b| *b != 0)).map(|s| s.0).min().unwrap_or(top);
    let low = if sky.is_empty() { b.sections.iter().map(|s| s.y).min().unwrap_or(top) } else { (lit - 1).max(b.sections.iter().map(|s| s.y).min().unwrap_or(lit)) };
    // Under a floating island it is dark, but that is no cave: down to the land under such air, too.
    let mut low = low;
    let floor = b.sections.iter().map(|s| s.y).min().unwrap_or(low);
    for q in 0..16 {
        let (x, z) = (q % 4 * 4 + 2, q / 4 * 4 + 2);
        let mut air = 0;
        for y in (floor * 16..(top + 1) * 16).rev() {
            if b.block(x, y, z).is_none_or(|id| matches!(is(id), Is::Nothing | Is::Cover)) {
                air += 1;
            } else {
                if air > TALL {
                    low = low.min((y.div_euclid(16) - 1).max(floor));
                }
                air = 0;
            }
        }
    }
    let low = low.max(deepest);
    let (y0, h) = (low * 16 / c as i32, ((top - low + 1) * 16) as usize / c + 1);
    let mut data = vec![DEEP; n * n * h];
    // Whether the sky's light comes down to a column from the section over this one: a section that keeps none has that.
    let mut open = [true; 256];
    for sy in (low..=top).rev() {
        let section = b.sections.iter().find(|s| s.y == sy);
        let light = sky.iter().find(|s| s.0 == sy).map(|s| s.1);
        let half = |x: usize, y: usize, z: usize| light.map(|l| l[(y * 256 + z * 16 + x) / 2] >> (4 * (x % 2)) & 15 != 0);
        for cy in (0..n).rev() {
            let y = ((sy - low) * 16) as usize / c + cy;
            for cz in 0..n {
                for cx in 0..n {
                    // How much of each of its layers there is, and what is on the highest of them.
                    let (mut layers, mut leaves, mut best, mut cover) = ([0usize; 4], 0, None, None);
                    if let Some(s) = section {
                        for (dy, layer) in layers.iter_mut().enumerate().take(c) {
                            for d in 0..c * c {
                                let (dx, dz) = (d % c, d / c);
                                let id = s.at((cy * c + dy) * 256 + (cz * c + dz) * 16 + cx * c + dx);
                                let Some(&st) = of.get(id as usize) else { continue };
                                match list[st as usize].is {
                                    Is::Nothing => continue,
                                    Is::Cover => {
                                        cover = Some((dy, st));
                                        continue;
                                    }
                                    Is::Leaves => leaves += 1,
                                    Is::Whole | Is::Water => {}
                                }
                                *layer += 1;
                                if best.is_none_or(|(y, _)| dy > y) {
                                    best = Some((dy, st));
                                }
                            }
                        }
                    }
                    let k = (cz * n + cx) * h + y;
                    let (all, whole) = (c * c * c, layers.iter().sum::<usize>());
                    // A quarter of it is enough: a wall or a floor a block thick is kept.
                    data[k] = match best.filter(|_| whole * 4 >= all) {
                        Some((_, st)) => {
                            let high = if leaves * 2 > whole { c } else { layers.iter().rposition(|l| *l * 4 >= c * c).map_or(1, |l| l + 1) };
                            let st = match cover {
                                Some((dy, cov)) if dy >= high => lib.pair(st, cov),
                                _ => st,
                            };
                            let empty = ((c - high) * 4 / c) as u16;
                            (STUFF + st) | (empty << 14)
                        }
                        None => match cover {
                            Some((_, cov)) => STUFF + cov,
                            None => {
                                let lit = (0..8).any(|q| {
                                    let pick = |bit: usize| if q >> bit & 1 == 1 { c - 1 } else { 0 };
                                    half(cx * c + pick(0), cy * c + pick(1), cz * c + pick(2)).unwrap_or(open[cz * n + cx])
                                });
                                if lit { AIR } else { DARK }
                            }
                        },
                    };
                }
            }
        }
        for col in 0..n * n {
            if let Some(l) = half(col % n * c + c / 2, 0, col / n * c + c / 2) {
                open[col] = l;
            } else if sky.is_empty() {
                // No light kept at all: down to the column's highest block.
                let y = ((sy - low) * 16) as usize / c;
                open[col] &= (0..n).all(|cy| data[col * h + y + cy] < STUFF);
            }
        }
    }
    // Over the highest section, the sky.
    for col in 0..n * n {
        data[col * h + h - 1] = AIR;
    }
    let mut biomes = [0; 4];
    for (q, b) in biomes.iter_mut().enumerate() {
        let (x, z) = (4 + q % 2 * 8, 4 + q / 2 * 8);
        let col = (z / c * n + x / c) * h;
        let y = (0..h).rev().find(|&y| data[col + y] >= STUFF).map_or(64, |y| (y0 + y as i32) * c as i32);
        if let Some(id) = chunk::biome(tag, x, y, z) {
            *b = biome(&id);
        }
    }
    Some(Cells { y0, h, data, biomes })
}

/// The sky's light the chunk keeps: each section's height and its 4096 halves of a byte.
fn sky_light<'a>(tag: &super::nbt::Tag<'a>) -> Vec<(i32, &'a [u8])> {
    use super::nbt::Tag;
    let l = tag.get("Level").unwrap_or(tag);
    let list = l.any(&["sections", "Sections"]).map_or(&[][..], Tag::items);
    list.iter()
        .filter_map(|s| match s.get("SkyLight") {
            Some(Tag::Bytes(b)) if b.len() == 2048 => Some((s.get("Y").and_then(Tag::int).filter(|y| (-128..128).contains(y))? as i32, *b)),
            _ => None,
        })
        .collect()
}

/// Makes a tile of a dimension's land; None where none of its chunks are there.
pub fn build(dim: &Path, key: Key, colors: &Colors, lib: &Library) -> Option<Tile> {
    let (tx, tz, v) = key;
    let n = (TILE >> v) as usize; // cells a side
    let per = 16 >> v; // cells a chunk
    // Its chunks and those around it: what is beside a cell at its edge is known.
    let wide = CHUNKS + 2;
    let sq = Square { x0: tx * CHUNKS as i32 - 1, z0: tz * CHUNKS as i32 - 1, n: wide as i32 };
    let mut names = Names::default();
    let (mut of, mut list) = (Vec::new(), Vec::new());
    let mut chunks: Vec<Option<Cells>> = (0..wide * wide).map(|_| None).collect();
    let (mut biomes, mut ids) = (vec![Biome::default()], HashMap::<String, u16>::new());
    solid::each_chunk(dim, sq, &mut names, |(px, pz), tag, b, names| {
        let had = of.len();
        lib.learn(names, &mut of, colors);
        if of.len() != had || list.is_empty() {
            list = lib.list();
        }
        let mut biome = |id: &str| {
            *ids.entry(id.to_string()).or_insert_with_key(|id| {
                biomes.push(lib.biome(id));
                (biomes.len() - 1) as u16
            })
        };
        chunks[pz * wide + px] = cells(tag, b, &of, &list, v, lib, &mut biome);
    });
    let inside = |k: usize| (1..=CHUNKS).contains(&(k % wide)) && (1..=CHUNKS).contains(&(k / wide));
    if !chunks.iter().enumerate().any(|(k, c)| inside(k) && c.is_some()) {
        return None;
    }
    let list = lib.list();
    let y0 = chunks.iter().flatten().map(|c| c.y0).min()?;
    let top = chunks.iter().flatten().map(|c| c.y0 + c.h as i32).max()?;
    let y0 = y0.max(top - (HIGH >> v) - 1);
    let h = (top - y0) as usize + 1;
    // The cells of the tile with one more each way.
    let w = n + 2;
    let at = |x: usize, y: usize, z: usize| (z * w + x) * h + y;
    let mut grid = vec![MISSING; w * w * h];
    let mut biome_at = vec![0u16; w * w];
    for z in 0..w {
        for x in 0..w {
            let (gx, gz) = (x + per - 1, z + per - 1); // from the north-west corner of the chunks around
            let Some(c) = &chunks[gz / per * wide + gx / per] else { continue };
            let (lx, lz) = (gx % per, gz % per);
            biome_at[z * w + x] = c.biomes[lz * 2 / per * 2 + lx * 2 / per];
            // Its lowest cells may be under what is shown.
            let from = (c.y0 - y0).max(0) as usize;
            let cut = ((y0 - c.y0).max(0) as usize).min(c.h);
            let col = &mut grid[at(x, 0, z)..at(x, 0, z) + h];
            let data = &c.data[(lz * per + lx) * c.h + cut..(lz * per + lx + 1) * c.h];
            col[..from].fill(DEEP);
            col[from..from + data.len()].copy_from_slice(data);
            col[from + data.len()..].fill(AIR);
        }
    }
    drop(chunks);
    let number = |g: u16| g & NUMBER;
    let high = |g: u16| if g < STUFF { 16 } else { 16 - (g >> 14) * 4 };
    let cover = |g: u16| number(g) >= STUFF && list[(number(g) - STUFF) as usize].is == Is::Cover;
    let open = |g: u16| g == AIR || cover(g);
    let solid = |g: u16| number(g) >= STUFF && !cover(g);
    // Where the sky's light ends, the dark is drawn: else one would see through the land there.
    let shows = |g: u16| solid(g) || g == DARK || g == DEEP;
    // Dark air higher than a cave (under a floating island) is not shut: one sees past it as in the game.
    let tall = (TALL >> v) as usize;
    for col in grid.chunks_exact_mut(h) {
        let mut y = 0;
        while y < h {
            let from = y;
            while y < h && col[y] == DARK {
                y += 1;
            }
            if y - from > tall {
                col[from..y].fill(AIR);
            }
            y += 1;
        }
    }
    // A cell under another is whole.
    for col in 0..w * w {
        for y in 0..h - 1 {
            if solid(grid[col * h + y]) && solid(grid[col * h + y + 1]) {
                grid[col * h + y] &= NUMBER;
            }
        }
    }
    // A face's look: its picture and colour, the part of its cell it is on (bottom and top, sixteenths).
    let look = |g: u16, side: usize, col: usize, part: [u16; 2]| -> u64 {
        if g < STUFF {
            let [r, gr, b] = NIGHT;
            return 1 << 63 | 15 << 55 | u32::from_be_bytes([r, gr, b, 255]) as u64;
        }
        let s = &list[(number(g) - STUFF) as usize];
        let k = match side {
            0 => 0,
            1 => 2,
            _ => 1,
        };
        let layer = s.layers[k];
        let rgb = match (layer, s.tint.filter(|_| s.tinted[k])) {
            (0, _) => s.color,
            (_, Some(t)) => biomes[biome_at[col] as usize].of(t).map(|c| c & 0xF8),
            _ => [255; 3],
        };
        // Water far away is as dark as the depth under it.
        let k = LIGHT[side] * if s.is == Is::Water { DEPTH } else { 1.0 };
        let c = rgb.map(|v| (v as f32 * k) as u8);
        1 << 63 | ((part[1] - 1) as u64) << 55 | (part[0] as u64) << 51 | (layer as u64) << 32 | u32::from_be_bytes([c[0], c[1], c[2], if s.is == Is::Water { FAR_WATER } else { 255 }]) as u64
    };
    let mut out = Vec::new();
    let mut mask = vec![0u64; (n * n).max(n * h)]; // a slice's faces
    let put = |out: &mut Vec<u8>, p: [usize; 3], size: [usize; 2], side: usize, key: u64| {
        let bounds = (key >> 51 & 15) as u8 | ((key >> 55 & 15) as u8) << 4;
        face(out, p.map(|v| v as u16), size.map(|v| v as u16), side as u8, bounds, (key >> 32 & 0x7FFF) as u16, (key as u32).to_be_bytes());
    };
    // Tops and undersides, height by height.
    for (side, up) in [(0usize, 1isize), (1, -1)] {
        for y in 0..h {
            let other = y as isize + up;
            if other < 0 || other >= h as isize {
                continue;
            }
            let mut any = false;
            for z in 0..n {
                for x in 0..n {
                    let (a, b) = (grid[at(x + 1, y, z + 1)], grid[at(x + 1, other as usize, z + 1)]);
                    if shows(a) && open(b) {
                        let (col, part) = ((z + 1) * w + x + 1, if side == 0 { [0, high(a)] } else { [0, 16] });
                        // Under a cover, its picture.
                        let covered = (side == 0 && cover(b) && solid(a) && high(a) == 16).then(|| lib.pair(number(a) - STUFF, number(b) - STUFF) as usize);
                        mask[z * n + x] = match covered {
                            Some(p) if p >= list.len() => paired(lib, p, &biomes, biome_at[col]),
                            Some(p) => look(STUFF + p as u16, side, col, part),
                            None => look(a, side, col, part),
                        };
                        any = true;
                    }
                }
            }
            if any {
                join(&mut mask, n, (0, n), |_| true, |u, t, du, dt, key| put(&mut out, [u, y, t], [du, dt], side, key));
            }
        }
    }
    // Walls, slice by slice: east, west, south, north.
    for (side, dx, dz) in [(2usize, 1isize, 0isize), (3, -1, 0), (4, 0, 1), (5, 0, -1)] {
        for slice in 0..n {
            let mut any = false;
            for along in 0..n {
                let (x, z) = if dx != 0 { (slice + 1, along + 1) } else { (along + 1, slice + 1) };
                let (a, b) = (at(x, 0, z), at((x as isize + dx) as usize, 0, (z as isize + dz) as usize));
                // At the tile's edge the neighbour's land is made of other cells: a little wall goes on under its top.
                let edge = slice == if dx + dz > 0 { n - 1 } else { 0 };
                let mut skirt = 0usize;
                for y in (0..h).rev() {
                    let (g, o) = (grid[a + y], grid[b + y]);
                    let lit = y + 1 < h && open(grid[a + y + 1]);
                    skirt = if edge && solid(g) && lit { 2 } else { skirt };
                    if solid(g) {
                        // Whole, or over the neighbour's lower top.
                        let from = if open(o) || skirt > 0 {
                            Some(0)
                        } else if solid(o) && high(o) < high(g) {
                            Some(high(o))
                        } else {
                            None
                        };
                        if let Some(from) = from {
                            mask[y * n + along] = look(g, side, z * w + x, [from, high(g)]);
                            any = true;
                        }
                    }
                    if !solid(g) && shows(g) && open(o) {
                        mask[y * n + along] = look(g, side, z * w + x, [0, 16]);
                        any = true;
                    }
                    skirt = if solid(g) { skirt.saturating_sub(1) } else { 0 };
                }
            }
            if any {
                // A face that is not its cell's whole height is not joined up and down.
                join(&mut mask, n, (0, h), |key| key >> 51 & 0xFF == 0xF0, |u, y, du, dy, key| {
                    let p = if dx != 0 { [slice, y, u] } else { [u, y, slice] };
                    put(&mut out, p, [du, dy], side, key);
                });
            }
        }
    }
    Some(Tile { key, faces: out, low: y0 << v, high: h, pictures: lib.give() })
}

/// The top of a block under a cover met just now: its look.
fn paired(lib: &Library, n: usize, biomes: &[Biome], biome: u16) -> u64 {
    let Some(s) = lib.inner.lock().ok().and_then(|l| l.list.get(n).cloned()) else { return 0 };
    let rgb = match (s.layers[0], s.tint.filter(|_| s.tinted[0])) {
        (0, _) => s.color,
        (_, Some(t)) => biomes[biome as usize].of(t).map(|c| c & 0xF8),
        _ => [255; 3],
    };
    1 << 63 | 15 << 55 | (s.layers[0] as u64) << 32 | u32::from_be_bytes([rgb[0], rgb[1], rgb[2], 255]) as u64
}

/// The tiles wanted around a square of blocks (`span`: west, north, east, south), the nearest first: of 2 blocks a cell as far
/// as `near` from its middle, of 4 as far as `far`; not those wholly under the square.
pub fn wanted(span: [i32; 4], near: i32, far: i32) -> Vec<Key> {
    let (cx, cz) = ((span[0] + span[2]) / 2, (span[1] + span[3]) / 2);
    let tiles = |r: i32| ((cx - r).div_euclid(TILE)..=(cx + r - 1).div_euclid(TILE), (cz - r).div_euclid(TILE)..=(cz + r - 1).div_euclid(TILE));
    let (xs, zs) = tiles(far);
    let (nx, nz) = tiles(near);
    let mut out: Vec<Key> = Vec::new();
    for tz in zs {
        for tx in xs.clone() {
            let (x, z) = (tx * TILE, tz * TILE);
            if x >= span[0] && z >= span[1] && x + TILE <= span[2] && z + TILE <= span[3] {
                continue;
            }
            let v = if near > 0 && nx.contains(&tx) && nz.contains(&tz) { 1 } else { 2 };
            out.push((tx, tz, v));
        }
    }
    out.sort_by_key(|k| {
        let (dx, dz) = ((k.0 * TILE + TILE / 2 - cx) as i64, (k.1 * TILE + TILE / 2 - cz) as i64);
        dx * dx + dz * dz
    });
    out
}

/// With a place looked at from near (`at`, through a spyglass): the tiles round it finer, in cells of `v`, those out of reach
/// too.
pub fn focused(want: &mut Vec<Key>, span: [i32; 4], at: (i32, i32), v: u8) {
    const ROUND: i32 = 112;
    let tiles = |c: i32| (c - ROUND).div_euclid(TILE)..=(c + ROUND).div_euclid(TILE);
    let mut first = Vec::new();
    for tz in tiles(at.1) {
        for tx in tiles(at.0) {
            let (x, z) = (tx * TILE, tz * TILE);
            if x >= span[0] && z >= span[1] && x + TILE <= span[2] && z + TILE <= span[3] {
                continue;
            }
            let was = want.iter().position(|k| (k.0, k.1) == (tx, tz)).map(|i| want.remove(i));
            first.push((tx, tz, was.map_or(v, |k| k.2.min(v))));
        }
    }
    // What is looked at first.
    first.sort_by_key(|k| (k.0 * TILE + TILE / 2 - at.0).abs().max((k.1 * TILE + TILE / 2 - at.1).abs()));
    first.append(want);
    *want = first;
}

/// A library kept for the view.
pub type Shared = Arc<Library>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::solid::FACE;

    type Seen = (usize, [u16; 3], [u16; 2]);

    fn seen(t: &Tile) -> Vec<Seen> {
        t.faces.chunks(FACE).map(|f| ((f[8] & 7) as usize, [0, 2, 4].map(|o| u16::from_ne_bytes([f[o], f[o + 1]])), [f[6] as u16 + 1, f[7] as u16 + 1])).collect()
    }

    /// Flat land with a pillar: one top as big as the tile's chunks are, the pillar's walls; a tile with no chunks is none.
    #[test]
    fn land_in_cells() {
        // Stone up to 5, a pillar of 8 × 8 up to 13 in chunk (0, 0).
        let dir = crate::world::solid::tests::stone_dim("lod-land", &[(0, 0), (1, 0), (0, 1), (1, 1)], &|cx, cz, [x, y, z]| y <= 5 || (y < 14 && (cx, cz) == (0, 0) && (4..12).contains(&x) && (4..12).contains(&z)));
        let colors = Colors::new(None, Vec::new(), &dir);
        let lib = Library::new(&colors);
        let t = build(&dir, (0, 0, 1), &colors, &lib).unwrap();
        let f = seen(&t);
        let tops: Vec<&Seen> = f.iter().filter(|f| f.0 == 0).collect();
        let area: u32 = tops.iter().map(|f| f.2[0] as u32 * f.2[1] as u32).sum();
        assert_eq!(area, 16 * 16, "four chunks of 8 × 8 cells: {tops:?}");
        assert!(tops.iter().any(|f| f.2 == [4, 4]), "the pillar's top: {tops:?}");
        // The pillar's walls: 4 cells wide, from the land's top up to its own.
        assert!(f.iter().any(|f| f.0 == 2 && f.2[0] == 4 && f.2[1] >= 4), "{f:?}");
        assert!(build(&dir, (5, 5, 1), &colors, &lib).is_none());
        // In cells of 4 blocks the same land has a quarter of the tops.
        let t = build(&dir, (0, 0, 2), &colors, &lib).unwrap();
        assert_eq!(seen(&t).iter().filter(|f| f.0 == 0).map(|f| f.2[0] as u32 * f.2[1] as u32).sum::<u32>(), 8 * 8);
    }

    /// A world as tall as its numbers go, with light at heights there are none: the upper part of it, in no more memory than
    /// another; past `KINDS` a kind of stuff is the one most like it.
    #[test]
    fn tall_and_broken() {
        use crate::world::nbt::write::{V, file};
        use crate::world::region::tests::{region, zlib};
        let section = |y: i8| V::C(vec![("Y", V::B(y)), ("block_states", V::C(vec![("palette", V::List(10, vec![V::C(vec![("Name", V::S("minecraft:stone"))])]))])), ("SkyLight", V::Bytes(vec![0xFF; 2048]))]);
        let lost = |y: i32| V::C(vec![("Y", V::I(y)), ("SkyLight", V::Bytes(vec![0xFF; 2048]))]);
        let chunk = |cx: i32, list: Vec<V>| zlib(&file(V::C(vec![("xPos", V::I(cx)), ("zPos", V::I(0)), ("sections", V::List(10, list))])));
        let dir = crate::testkit::temp("lod-tall");
        std::fs::create_dir_all(dir.join("region")).unwrap();
        let list = vec![(0usize, 2u8, chunk(0, vec![lost(i32::MIN), section(-128), section(127), lost(i32::MAX)]), 1u32), (1, 2, chunk(1, vec![section(-128)]), 1)];
        std::fs::write(dir.join("region/r.0.0.mca"), region(&list)).unwrap();
        let colors = Colors::new(None, Vec::new(), &dir);
        let lib = Library::new(&colors);
        for v in [1, 2] {
            let t = build(&dir, (0, 0, v), &colors, &lib).unwrap();
            assert!(t.high as i32 * (1 << v) <= HIGH + 16 && t.low + t.high as i32 * (1 << v) > 127 * 16, "{v}: {} {}", t.low, t.high);
            assert!(seen(&t).iter().any(|f| f.0 == 0), "its top is there");
        }
        let mut l = lib.inner.lock().unwrap();
        let of = |k: usize| Stuff { is: Is::Whole, layers: [0; 3], tinted: [false; 3], tint: None, color: [(k >> 16) as u8, (k >> 8) as u8, k as u8] };
        l.list = (0..KINDS - 2).map(|k| of(k * 7)).collect();
        let all: Vec<u16> = (KINDS - 2..KINDS + 8).map(|k| l.number(of(k * 7))).collect();
        assert!(l.list.len() == KINDS && all.iter().all(|n| (*n as usize) < KINDS), "{all:?}");
        assert!((STUFF as usize) + KINDS <= NUMBER as usize);
    }

    #[test]
    fn tiles_wanted() {
        let w = wanted([0, 0, 256, 256], 384, 896);
        assert!(!w.contains(&(0, 0, 1)) && !w.contains(&(0, 0, 2)), "under the square");
        assert!(w.contains(&(1, 0, 1)) && w.contains(&(-1, -1, 1)) && w.contains(&(3, 0, 2)) && !w.contains(&(9, 0, 2)));
        assert_eq!(w.iter().filter(|k| k.2 == 1).count(), 8);
        assert!(w[0].2 == 1, "the nearest first");
        let mut f = w.clone();
        focused(&mut f, [0, 0, 256, 256], (700, 100), 0);
        assert_eq!((f[0], f.len(), f.contains(&(2, 0, 2))), ((2, 0, 0), w.len(), false), "finer there, first");
        focused(&mut f, [0, 0, 256, 256], (9000, 100), 1);
        assert_eq!((f[0], f.len()), ((35, 0, 1), w.len() + 4), "out of reach too");
    }
}
