//! The 3D view's far land (`view3d` draws it around its square of blocks): only the land's top, as the map
//! already knows it — its tiles' colours and heights (`draw::Tile`, the levels up to `draw::HIGH`). Up to five rings,
//! each twice as far and twice as coarse as the one before (4, 8, 16, 32 and 64 blocks a cell), as Voxy has them: a
//! coarse cell is only ever seen far away, small. Nothing is read from the disk for them: the
//! map's summary has every region's coarsest tile, and finer ones come as the map's readers draw them, asked for by
//! the view (`map::read_far`), so the near rings gets sharper while one looks. The two farthest take the coarsest
//! tile's pixels together, 2 × 2 and 4 × 4 a cell.
//!
//! It is drawn as Voxy draws the far land: in cubes as big as the cells, each cell a column with a flat top at its
//! height rounded to whole cubes and straight walls down to the lower neighbour, the top cube of a wall in the cell's
//! colour and the rest rock (a cliff, not a curtain of snow). The cubes are faces of the blocks' own kind
//! (`solid::FACE`), tops of one height and colour joined, drawn by the same program scaled to the ring (`os::Scene3d`).
//! They are made in the background (`build`), of a copy of the tiles they need.

use super::draw::{Gap, Kept, Tile};
use super::solid::{LIGHT, face, join};
use std::collections::HashMap;

/// The rings: which tile level each is made of (blocks a pixel: `16 >> level`), how many blocks a cell (a pixel of that
/// level, or of the coarsest several together) and how many cells a side.
pub const RINGS: [(usize, i32, usize); 5] = [(2, 4, 384), (1, 8, 384), (0, 16, 384), (0, 32, 384), (0, 64, 384)];

/// How many rings each choice of how far the land shows has (`Looks::reach`, 1 to 3: near, middle, far): 768, 3072
/// and 12 288 blocks each way.
pub const CHOICES: [usize; 3] = [1, 3, 5];

/// How many rings choice `reach` (`Looks::reach`, from 1) shows.
pub fn count(reach: usize) -> usize {
    CHOICES[reach.clamp(1, CHOICES.len()) - 1]
}

/// How far `count` rings reach from the middle (blocks): half the last one's side.
pub fn edge(count: usize) -> i32 {
    half(count.clamp(1, RINGS.len()) - 1)
}

/// Half ring `k`'s side (blocks).
fn half(k: usize) -> i32 {
    let (_, cell, side) = RINGS[k];
    side as i32 / 2 * cell
}

/// A ring of the far land: `side` × `side` cells of `cell` blocks, cell (0, 0)'s corner at world block (`x0`, `z0`).
/// Each cell's height (the top block's, i16::MIN where no land is known) and colour; the colour's alpha says whether
/// the cell is drawn (255: land known, its middle outside `hole`, the part a nearer ring or the blocks show). `floor`:
/// where the walls at the edge of the known land go down to. `gaps`: each cell's air under its top (`draw::Gap`); empty
/// where there is none at all.
pub struct Ring {
    pub cell: i32,
    pub x0: i32,
    pub z0: i32,
    pub side: usize,
    pub heights: Vec<i16>,
    pub colors: Vec<[u8; 4]>,
    pub floor: i16,
    pub gaps: Vec<Option<Gap>>,
}

impl Ring {
    /// The world blocks the ring covers: west, north, east, south edges.
    pub fn span(&self) -> [i32; 4] {
        let wide = self.side as i32 * self.cell;
        [self.x0, self.z0, self.x0 + wide, self.z0 + wide]
    }
}

/// The tiles whose land is shown of blocks (`lod.rs`): the rings leave it out.
pub type Blocks = std::collections::HashSet<(i32, i32)>;

/// The ring of `side` cells of `cell` blocks, of tile level `level`, around world block (`x`, `z`), from the map's tiles
/// of this cut of the map (`cut`: its slice and depth): each region's tile of that level, else a coarser one stretched;
/// no tile, or one without heights: no land. A cell coarser than the tile's pixels takes all it covers together
/// (`together`). `hole` (world blocks, as `Ring::span`): what is not drawn.
pub fn ring(tiles: &HashMap<(i32, i32), Kept>, cut: (Option<i32>, Option<i32>), (x, z): (i32, i32), (level, cell, side): (usize, i32, usize), hole: [i32; 4], blocks: &Blocks) -> Ring {
    let half = side as i32 / 2 * cell;
    let (x0, z0) = ((x - half).div_euclid(cell) * cell, (z - half).div_euclid(cell) * cell);
    let (mut heights, mut colors) = (vec![i16::MIN; side * side], vec![[0u8; 4]; side * side]);
    let mut gaps: Vec<Option<Gap>> = Vec::new();
    // The tile a region shows at this level (or the nearest coarser) and its blocks a pixel, found once per region
    // along a row.
    type Found<'t> = Option<(&'t Tile, usize)>;
    let pick = |key: (i32, i32)| -> Found {
        let kept = tiles.get(&key).filter(|k| (k.slice, k.depth) == cut)?;
        (0..=level).rev().find_map(|k| kept.levels[k].as_deref().filter(|t| !t.heights.is_empty()).map(|t| (t, 16 >> k)))
    };
    for j in 0..side {
        let (top, bz) = (z0 + j as i32 * cell, z0 + j as i32 * cell + cell / 2);
        let mut last: Option<((i32, i32), Found)> = None;
        for i in 0..side {
            let (left, bx) = (x0 + i as i32 * cell, x0 + i as i32 * cell + cell / 2);
            let key = (bx.div_euclid(512), bz.div_euclid(512));
            let found = match last {
                Some((k, f)) if k == key => f,
                _ => {
                    let f = pick(key);
                    last = Some((key, f));
                    f
                }
            };
            let Some((tile, per)) = found else { continue };
            // The pixel at the cell's middle; a cell of several pixels (a region holds whole cells), all of them.
            let land = if cell as usize <= per {
                let at = (bz - key.1 * 512) as usize / per * tile.side + (bx - key.0 * 512) as usize / per;
                match (tile.heights.get(at), tile.px.get(at)) {
                    (Some(&h), Some(&c)) if h != i16::MIN && c.a() > 0 => Some((h, [c.r(), c.g(), c.b()], tile.gap(at))),
                    _ => None,
                }
            } else {
                together(tile, ((left - key.0 * 512) as usize / per, (top - key.1 * 512) as usize / per), cell as usize / per)
            };
            let Some((h, c, gap)) = land else { continue };
            let inside = bx > hole[0] && bx < hole[2] && bz > hole[1] && bz < hole[3] || blocks.contains(&(bx.div_euclid(super::lod::TILE), bz.div_euclid(super::lod::TILE)));
            heights[j * side + i] = h;
            colors[j * side + i] = [c[0], c[1], c[2], if inside { 0 } else { 255 }];
            if let Some(g) = gap {
                if gaps.is_empty() {
                    gaps = vec![None; side * side];
                }
                gaps[j * side + i] = Some(g);
            }
        }
    }
    let floor = heights.iter().copied().filter(|&h| h != i16::MIN).min().map_or(0, |h| h.saturating_sub(8));
    Ring { cell, x0, z0, side, heights, colors, floor, gaps }
}

/// A cell of `n` × `n` of a tile's pixels from pixel (`x`, `z`), as the map makes its smaller tiles (`draw::lower`,
/// `draw::shrink`): land where most of them have some, at the middle one of their heights (a peak on a small part does
/// not lift all the cell: it would stand up as a pillar), in their mean colour. Air under its top as `draw::shrink_gaps`
/// has it: told by the land as high as the top (within `chunk::GAP`), where most of that has air under — at the middle
/// heights of its undersides and of the land under it, that land's colour their mean. A cave under a valley beside a
/// hill does not make the hill's top float.
fn together(tile: &Tile, (x, z): (usize, usize), n: usize) -> Option<(i16, [u8; 3], Option<Gap>)> {
    let mut land: Vec<(i16, [u8; 3], Option<Gap>)> = Vec::with_capacity(n * n);
    for at in (z..(z + n).min(tile.side)).flat_map(|z| (x..(x + n).min(tile.side)).map(move |x| z * tile.side + x)) {
        if let (Some(&h), Some(&c)) = (tile.heights.get(at), tile.px.get(at))
            && h != i16::MIN
            && c.a() > 0
        {
            land.push((h, [c.r(), c.g(), c.b()], tile.gap(at)));
        }
    }
    if land.len() * 2 < n * n {
        return None;
    }
    let mean = |c: &mut dyn Iterator<Item = [u8; 3]>| {
        let (s, k) = c.fold(([0u32; 3], 0u32), |(s, k), c| ([s[0] + c[0] as u32, s[1] + c[1] as u32, s[2] + c[2] as u32], k + 1));
        s.map(|v| (v / k.max(1)) as u8)
    };
    let color = mean(&mut land.iter().map(|l| l.1));
    let m = land.len() / 2;
    let top = land.select_nth_unstable_by_key(m, |l| l.0).1.0;
    let high = land.iter().filter(|l| l.0 as i32 >= top as i32 - super::chunk::GAP);
    let (level, mut air) = (high.clone().count(), high.filter_map(|l| l.2).collect::<Vec<Gap>>());
    let gap = (!air.is_empty() && air.len() * 2 >= level).then(|| {
        let (m, color) = (air.len() / 2, mean(&mut air.iter().map(|g| g.color)));
        let under = air.select_nth_unstable_by_key(m, |g| g.under).1.under;
        Gap { under, ground: air.select_nth_unstable_by_key(m, |g| g.ground).1.ground, color }
    });
    Some((top, color, gap))
}

/// The far land around a square of blocks (`square`: its world blocks, as `Ring::span`): the first `count` rings of `RINGS`, each
/// with a hole where the one before it (or the square) is.
pub fn rings(tiles: &HashMap<(i32, i32), Kept>, cut: (Option<i32>, Option<i32>), square: [i32; 4], count: usize, blocks: &Blocks) -> Vec<Ring> {
    let middle = ((square[0] + square[2]) / 2, (square[1] + square[3]) / 2);
    let mut hole = square;
    let mut out = Vec::new();
    for &r in RINGS.iter().take(count) {
        let ring = ring(tiles, cut, middle, r, hole, blocks);
        hole = ring.span();
        out.push(ring);
    }
    out
}

/// The land's height under the camera: each ring's heights (`Ring::heights`), the finest that knows a place first.
/// About 0.3 MB a ring.
pub struct Ground {
    rings: Vec<(i32, i32, i32, usize, Vec<i16>)>, // corner x, z; blocks a cell; cells a side; heights
}

impl Ground {
    pub fn of(rings: &[Ring]) -> Ground {
        Ground { rings: rings.iter().map(|r| (r.x0, r.z0, r.cell, r.side, r.heights.clone())).collect() }
    }

    /// The land's top under world block (`x`, `z`) (the top block's height), as finely as it is known; None where
    /// nothing is known.
    pub fn top(&self, x: f32, z: f32) -> Option<i16> {
        self.rings.iter().find_map(|(x0, z0, cell, side, heights)| {
            let (i, j) = ((x as i32 - x0).div_euclid(*cell), (z as i32 - z0).div_euclid(*cell));
            let n = *side as i32;
            ((0..n).contains(&i) && (0..n).contains(&j)).then(|| heights[(j * n + i) as usize]).filter(|&h| h != i16::MIN)
        })
    }
}

/// The far land on its way to the graphics card: the cubes' faces of every ring (`solid::FACE` bytes each), where each
/// ring's are, and the ground under the camera.
pub struct Far {
    pub faces: Vec<u8>,
    pub parts: Vec<Part>,
    pub ground: Option<Ground>,
}

/// One ring's faces, by its pieces, in cubes of `cell` blocks across and `high` up, cube (0, 0, 0)'s corner at world block
/// (`x0`, -64, `z0`).
pub struct Part {
    pub cell: i32,
    pub high: i32,
    pub x0: i32,
    pub z0: i32,
    pub pieces: Vec<Piece>,
}

/// A square of a ring's cells, its faces apart, so that the card is spared those out of sight (half the ring and more,
/// looking along the land): from face `first`, `count` of them, all inside cells `from` to `to` (x, z; not that one; its
/// tops may reach past its square) and up to cube `top`.
#[derive(Debug, PartialEq)]
pub struct Piece {
    pub first: usize,
    pub count: usize,
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub top: i32,
}

/// How many pieces a ring's side is cut into, and how many cells a piece's side has at least. Each is drawn on its own; a
/// top joined across pieces is of the one where it begins, which reaches as far as it does.
const PIECES: usize = 4;
const PIECE_CELLS: usize = 64;


impl Far {
    pub fn bytes(&self) -> usize {
        self.faces.len()
    }
}

/// The far land around a square (`square`: its world blocks), of the map's tiles (a copy is enough: `Kept` is cheap
/// to copy) of one cut of the map.
pub fn build(tiles: &HashMap<(i32, i32), Kept>, cut: (Option<i32>, Option<i32>), square: [i32; 4], count: usize, blocks: &Blocks) -> Far {
    let rings = rings(tiles, cut, square, count, blocks);
    let mut faces = Vec::new();
    let mut parts = Vec::new();
    for r in &rings {
        // How tall its cubes are: the nearest ring's a block, so that its land and sea meet the blocks' at the square's
        // edge (a cube there is a column, 4 blocks across); the farther ones' as tall as they are wide, but 16 at most: a
        // cube of 64 would lift a hill by as much as 32 blocks, in steps a mountain's height.
        let high = if r.cell <= 4 { 1 } else { r.cell.min(16) };
        let pieces = cubes(r, high, cut.0.is_some(), &mut faces);
        parts.push(Part { cell: r.cell, high, x0: r.x0, z0: r.z0, pieces });
    }
    Far { faces, parts, ground: (!rings.is_empty()).then(|| Ground::of(&rings)) }
}

/// Rock: what a cliff's wall is under its top cube.
const ROCK: [u8; 3] = [112, 112, 118];

/// A ring's cubes as faces, piece by piece (`Piece`). Each drawn cell is a column of cubes from y −64 up to its land's
/// top, or two where the land floats (`floating`): the layer over the air and the land under it. Tops of one height and
/// colour are joined; a wall stands where the neighbour has air (at the edge of the known land: down to the ring's
/// floor), its top cube in the land's colour and the rest rock; a floating layer has an underside of rock.
fn cubes(r: &Ring, high: i32, roofed: bool, out: &mut Vec<u8>) -> Vec<Piece> {
    let n = r.side;
    // Heights in cubes (`high` blocks each) from y −64, rounded to whole cubes: a block's top edge (`up`), its bottom
    // edge (`down`).
    let up = |h: i16| ((h as i32 + 65) as f32 / high as f32).round().max(1.0) as i32;
    let down = |h: i16| ((h as i32 + 64) as f32 / high as f32).round().max(0.0) as i32;
    let float = floating(r);
    // Each cell's land: two runs of cubes [from, to), the upper one empty where the land does not float.
    let edge = [(0, up(r.floor)), (0, 0)];
    let runs: Vec<[(i32, i32); 2]> = (0..n * n)
        .map(|k| match (r.heights[k], float.get(k).copied().flatten()) {
            (i16::MIN, _) => edge,
            (h, Some(Gap { under, ground, .. })) => {
                // A layer thinner than a cube is still one cube: else a thin island would stand on a pillar.
                let t = up(h);
                let (u, g) = (down(under).min(t - 1), if ground == i16::MIN { 0 } else { up(ground) });
                if g < u { [(0, g), (u, t)] } else { [(0, t), (0, 0)] }
            }
            (h, None) => [(0, up(h)), (0, 0)],
        })
        .collect();
    let floats = |k: usize| runs[k][1].1 > runs[k][1].0;
    let drawn = |k: usize| r.colors[k][3] == 255;
    // In the hole the nearer land's own heights may be a little other than this ring knows: a wall towards it goes on
    // some blocks under them, so that no sky shows between.
    let more = if high == 1 { 6 } else { 1 };
    let around = |i: isize, j: isize| {
        if i < 0 || j < 0 || i >= n as isize || j >= n as isize {
            return edge;
        }
        let k = j as usize * n + i as usize;
        let [(a, b), (c, d)] = runs[k];
        if drawn(k) || r.heights[k] == i16::MIN {
            [(a, b), (c, d)]
        } else {
            [(a, (b - more).max(0)), (c + more, (d - more).max(c + more))]
        }
    };
    // Colours a little rounded, so that a sea or a snowfield joins into few faces.
    let color = |k: usize| r.colors[k].map(|c| c & 0xF8);
    let lit = |c: [u8; 4], side: usize| -> [u8; 4] { [(c[0] as f32 * LIGHT[side]) as u8, (c[1] as f32 * LIGHT[side]) as u8, (c[2] as f32 * LIGHT[side]) as u8, 255] };
    // Under the Nether's roof all is of its own stone.
    let rock = |c: [u8; 4]| -> [u8; 4] { if roofed { [0, 1, 2, 3].map(|x| if x == 3 { 255 } else { (c[x] as u16 * 3 / 4) as u8 }) } else { [0, 1, 2, 3].map(|x| if x == 3 { 255 } else { (c[x] as u16 * 2 + ROCK[x] as u16 * 3).div_ceil(5) as u8 }) } };
    let piece = n.div_ceil(PIECES).max(PIECE_CELLS).min(n.max(1));
    let per = n.div_ceil(piece);
    // The tops, joined over the whole ring, each to the piece where it begins: a face's haze is reckoned at its corners,
    // and cut at the pieces' edges the far sea's rim would come out a shade darker than it is.
    let mut mask = vec![0u64; n * n];
    for (k, m) in mask.iter_mut().enumerate().filter(|(k, _)| drawn(*k)) {
        let c = color(k);
        let top = if floats(k) { runs[k][1].1 } else { runs[k][0].1 };
        *m = 1 << 63 | (top as u64) << 32 | u32::from_be_bytes([c[0], c[1], c[2], 255]) as u64;
    }
    // Each piece's tops, how far they reach (x, z) and how high.
    let mut tops: Vec<(Vec<u8>, [usize; 2], i32)> = vec![Default::default(); per * per];
    join(&mut mask, n, (0, n), |_| true, |u, v, du, dv, key| {
        let (t, high) = (&mut tops[v / piece * per + u / piece], (key >> 32 & 0xFFFF) as i32);
        face(&mut t.0, [u as u16, high as u16 - 1, v as u16], [du as u16, dv as u16], 0, 0xF0, 0, (key as u32).to_be_bytes());
        (t.1, t.2) = ([t.1[0].max(u + du), t.1[1].max(v + dv)], t.2.max(high));
    });
    let mut pieces = Vec::new();
    for (v0, u0) in (0..n).step_by(piece).flat_map(|v| (0..n).step_by(piece).map(move |u| (v, u))) {
        let (u1, v1) = ((u0 + piece).min(n), (v0 + piece).min(n));
        let first = out.len() / super::solid::FACE;
        let (faces, reach, mut top) = std::mem::take(&mut tops[v0 / piece * per + u0 / piece]);
        out.extend_from_slice(&faces);
        for k in (v0..v1).flat_map(|j| (u0..u1).map(move |i| j * n + i)).filter(|&k| drawn(k)) {
            top = top.max(if floats(k) { runs[k][1].1 } else { runs[k][0].1 });
            let (i, j) = ((k % n) as isize, (k / n) as isize);
            let c = color(k);
            let mine = runs[k];
            // Under a floating layer: its underside, and the land under it (the sea under an island).
            let low = match float.get(k).copied().flatten() {
                Some(g) if floats(k) => [g.color[0] & 0xF8, g.color[1] & 0xF8, g.color[2] & 0xF8, 255],
                _ => c,
            };
            if floats(k) {
                face(out, [i as u16, mine[1].0 as u16, j as u16], [1, 1], 1, 0xF0, 0, lit(rock(c), 1));
                if mine[0].1 > 0 {
                    face(out, [i as u16, (mine[0].1 - 1) as u16, j as u16], [1, 1], 0, 0xF0, 0, low);
                }
            }
            for (side, di, dj) in [(2usize, 1isize, 0isize), (3, -1, 0), (4, 0, 1), (5, 0, -1)] {
                let theirs = around(i + di, j + dj);
                // The neighbour's air: over its land, and between its runs where it floats.
                let air = if theirs[1].1 > theirs[1].0 { [(theirs[0].1, theirs[1].0), (theirs[1].1, i32::MAX)] } else { [(theirs[0].1, i32::MAX), (0, 0)] };
                for (run, &(a, b)) in mine.iter().enumerate().filter(|(_, r)| r.1 > r.0) {
                    let cap = if run == 0 && floats(k) { low } else { c };
                    for &(x, y) in air.iter().filter(|a| a.1 > a.0) {
                        let (s, e) = (a.max(x), b.min(y));
                        if e <= s {
                            continue;
                        }
                        // The run's top cube in its colour, the rest of the wall rock.
                        let rock_to = if e == b { e - 1 } else { e };
                        if e == b {
                            face(out, [i as u16, (e - 1) as u16, j as u16], [1, 1], side as u8, 0xF0, 0, lit(cap, side));
                        }
                        // A face is at most 256 cubes tall: a deep cliff of the nearest ring takes a few.
                        for from in (s..rock_to).step_by(256) {
                            face(out, [i as u16, from as u16, j as u16], [1, (rock_to - from).min(256) as u16], side as u8, 0xF0, 0, lit(rock(cap), side));
                        }
                    }
                }
            }
        }
        let count = out.len() / super::solid::FACE - first;
        if count > 0 {
            pieces.push(Piece { first, count, from: [u0 as i32, v0 as i32], to: [u1.max(reach[0]) as i32, v1.max(reach[1]) as i32], top });
        }
    }
    pieces
}

/// Which cells' air under the top is seen: where it opens to a side (the land beside is lower than the layer's
/// underside: an island over the sea, an overhang) and every cell whose air joins that one's. Air shut in all round
/// (a cave under the land) is not: those columns stay whole.
fn floating(r: &Ring) -> Vec<Option<Gap>> {
    let n = r.side;
    if r.gaps.is_empty() {
        return Vec::new();
    }
    let has = |k: usize| r.gaps[k].is_some() && r.heights[k] != i16::MIN;
    let under = |k: usize| r.gaps[k].map_or(i16::MIN, |g| g.under);
    let ground = |k: usize| r.gaps[k].map_or(i16::MIN, |g| g.ground);
    let near = |k: usize| {
        let (i, j) = (k % n, k / n);
        [(i > 0).then(|| k - 1), (i + 1 < n).then(|| k + 1), (j > 0).then(|| k - n), (j + 1 < n).then(|| k + n)].into_iter().flatten()
    };
    let mut open = vec![false; n * n];
    let mut todo: Vec<usize> = (0..n * n).filter(|&k| has(k) && near(k).any(|o| !has(o) && r.heights[o] != i16::MIN && r.heights[o] < under(k))).collect();
    todo.iter().for_each(|&k| open[k] = true);
    while let Some(k) = todo.pop() {
        for o in near(k) {
            if has(o) && !open[o] && ground(k).max(ground(o)) + 1 < under(k).min(under(o)) {
                open[o] = true;
                todo.push(o);
            }
        }
    }
    let mut float: Vec<Option<Gap>> = (0..n * n).map(|k| r.gaps[k].filter(|_| open[k])).collect();
    // Cells that disagree with the cells around: floating among standing ones (three of four stand through its air), it
    // stands too — a thin slit under a mountain seen in one column; standing among floating ones, it floats with them —
    // its own air not seen. Else either would be a pillar among the others.
    for k in (0..n * n).filter(|&k| open[k]) {
        let u = under(k);
        if near(k).filter(|&o| !open[o] && r.heights[o] != i16::MIN && r.heights[o] >= u).count() >= 3 {
            float[k] = None;
        }
    }
    for k in (0..n * n).filter(|&k| !open[k] && r.heights[k] != i16::MIN) {
        let by: Vec<Gap> = near(k).filter(|&o| open[o]).filter_map(|o| r.gaps[o]).collect();
        if by.len() >= 3 {
            let (under, ground) = (by.iter().map(|g| g.under).min().unwrap_or(i16::MIN), by.iter().map(|g| g.ground).max().unwrap_or(i16::MIN));
            if under <= r.heights[k] && ground < under {
                float[k] = Some(Gap { under, ground, color: by[0].color });
            }
        }
    }
    float
}

/// The regions ring `k` covers around a square: the ones whose tiles of its level the view asks the map for.
pub fn regions(square: [i32; 4], k: usize) -> Vec<(i32, i32)> {
    let half = half(k);
    let (x, z) = ((square[0] + square[2]) / 2, (square[1] + square[3]) / 2);
    let (r0, r1) = ((x - half).div_euclid(512), (x + half).div_euclid(512));
    let (q0, q1) = ((z - half).div_euclid(512), (z + half).div_euclid(512));
    (q0..=q1).flat_map(|rz| (r0..=r1).map(move |rx| (rx, rz))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Color32;
    use std::sync::Arc;

    /// A region's tiles up to `level`: every pixel green at height `h`.
    fn kept(level: usize, h: i16) -> Kept {
        let mut k = Kept::default();
        for (l, tile) in k.levels.iter_mut().enumerate().take(level + 1) {
            let side = 32 << l;
            *tile = Some(Arc::new(Tile { side, px: vec![Color32::from_rgb(10, 200, 20); side * side], heights: vec![h; side * side], gaps: Vec::new() }));
        }
        k
    }

    /// A ring from the map's tiles: land where the tiles are (a coarser one stretched where the finer is missing), none
    /// elsewhere; squares drawn only with four known corners and out of the hole.
    /// A ring's cubes: tops joined where height and colour agree, a wall where a neighbour is lower (its top cube in
    /// the cell's colour, the rest rock), down to the floor at the edge of the known land.
    #[test]
    fn cubes_of_a_ring() {
        let (mut heights, mut colors) = (vec![i16::MIN; 16], vec![[0u8; 4]; 16]);
        // A 2 × 2 field at height 63 (a top at 64: 32 cubes of 4 over −64), one cell of it at 71 (34 cubes).
        for k in [5, 6, 9, 10] {
            (heights[k], colors[k]) = (63, [100, 200, 50, 255]);
        }
        heights[6] = 71;
        let r = Ring { cell: 4, x0: 0, z0: 0, side: 4, heights, colors, floor: 55, gaps: Vec::new() };
        let mut out = Vec::new();
        cubes(&r, 4, false, &mut out);
        // Each face: its side, corner, size and colour.
        type Seen = (usize, [u16; 3], [u16; 2], [u8; 4]);
        let faces: Vec<Seen> = out
            .chunks(super::super::solid::FACE)
            .map(|f| ((f[8] & 7) as usize, [0, 2, 4].map(|o| u16::from_ne_bytes([f[o], f[o + 1]])), [f[6] as u16 + 1, f[7] as u16 + 1], [f[12], f[13], f[14], f[15]]))
            .collect();
        let tops: Vec<_> = faces.iter().filter(|f| f.0 == 0).collect();
        assert_eq!(tops.len(), 3, "the three at 63 joined in two (a column and one), the high one apart: {tops:?}");
        assert!(tops.iter().any(|f| f.1 == [2, 33, 1]) && tops.iter().all(|f| f.3 == [96, 200, 48, 255]));
        // The high cell: walls west and south to its neighbours (two cubes: a cap and rock), and to the floor (30
        // cubes) north and east, where no land is known.
        let walls: Vec<_> = faces.iter().filter(|f| f.1[0] == 2 && f.1[2] == 1 && f.0 != 0).collect();
        assert!(walls.iter().any(|f| f.0 == 3 && f.1[1] == 33 && f.2 == [1, 1]), "the cap, west");
        assert!(walls.iter().any(|f| f.0 == 3 && f.1[1] == 32 && f.2 == [1, 1] && f.3[0] < 96), "rock under it");
        assert!(walls.iter().any(|f| f.0 == 5 && f.1[1] == 30 && f.2 == [1, 3]), "north, down to the floor");
    }

    /// A big ring is made in pieces, each one's faces inside its box, its tops joined as if it were not; a piece wholly in
    /// the hole has none.
    #[test]
    fn pieces_hold_their_faces() {
        const FACE: usize = super::super::solid::FACE;
        let n = 192;
        let mut colors = vec![[100, 200, 50, 255]; n * n];
        for k in (64..128).flat_map(|j| (64..128).map(move |i| j * n + i)) {
            colors[k][3] = 0; // the hole: the middle piece
        }
        let mut heights = vec![63i16; n * n];
        heights[5] = 90;
        let r = Ring { cell: 8, x0: 0, z0: 0, side: n, heights, colors, floor: 55, gaps: Vec::new() };
        let mut out = Vec::new();
        let pieces = cubes(&r, 8, false, &mut out);
        assert_eq!(pieces.len(), 8, "3 × 3 of 64 cells, but the hole");
        assert_eq!((pieces[0].from, pieces[0].to, pieces[0].top), ([0, 0], [192, 192], 19), "tops joined across the ring; the high cell's top: (90 + 65) / 8, rounded");
        assert_eq!((pieces[1].from, pieces[1].to), ([64, 0], [128, 64]), "its tops are of the first piece's");
        assert_eq!(pieces.iter().map(|p| p.count).sum::<usize>() * FACE, out.len());
        for p in &pieces {
            for f in out[p.first * FACE..(p.first + p.count) * FACE].chunks(FACE) {
                let at = [0, 2, 4].map(|o| u16::from_ne_bytes([f[o], f[o + 1]]) as i32);
                let (size, side) = ([f[6] as i32 + 1, f[7] as i32 + 1], f[8] & 7);
                let (wide, deep, tall) = if side < 2 { (size[0], size[1], 1) } else { (1, 1, size[1]) };
                assert!(at[0] >= p.from[0] && at[0] + wide <= p.to[0] && at[2] >= p.from[1] && at[2] + deep <= p.to[1], "{p:?}: {at:?}");
                assert!(at[1] + tall <= p.top, "{p:?}: {at:?} {size:?}");
            }
        }
    }

    /// The choices of how far: near, middle and far, of 1, 3 and 5 rings; what is not one is the nearest that is.
    #[test]
    fn choices_of_how_far() {
        assert_eq!([0, 1, 2, 3, 9].map(count), [1, 1, 3, 5, 5]);
        assert_eq!([1, 2, 3].map(|k| edge(count(k))), [768, 3072, 12288]);
        assert_eq!(regions([0, 0, 256, 256], 4).len(), 49 * 49, "24 576 blocks across");
    }

    /// The farthest rings' cells take the coarsest tile's pixels together: the middle height (a lone peak does not lift
    /// the cell), the mean colour, the air under the top where most have some; a cell mostly unknown has no land.
    #[test]
    fn coarse_cells_take_pixels_together() {
        let side = 32;
        let at = |x: usize, z: usize| z * side + x;
        let (mut px, mut heights) = (vec![Color32::from_rgb(10, 200, 20); side * side], vec![64i16; side * side]);
        heights[at(0, 0)] = 200;
        (px[at(1, 0)], px[at(2, 0)]) = (Color32::from_rgb(90, 200, 20), Color32::from_rgb(90, 200, 20));
        for x in 4..8 {
            for z in 0..3 {
                heights[at(x, z)] = i16::MIN; // 12 of 16 unknown
            }
        }
        let mut gaps: Vec<(u32, Gap)> = [8, 9, 10, 11, 40, 41, 42, 43].iter().enumerate().map(|(n, &k)| (k, Gap { under: if n < 5 { 100 } else { 120 }, ground: 40, color: [20, 40, 150] })).collect();
        // Cells of half hill (at 100), half valley: air under the valley (a cave), and under the hill (an overhang).
        for x in 12..20 {
            for z in 0..4 {
                heights[at(x, z)] = if z < 2 { 100 } else { 64 };
                if (z < 2) == (x >= 16) {
                    gaps.push((at(x, z) as u32, Gap { under: 80, ground: 30, color: [90, 90, 90] }));
                }
            }
        }
        gaps.sort_unstable_by_key(|g| g.0);
        let tile = Tile { side, px, heights, gaps };
        assert_eq!(together(&tile, (12, 0), 4).map(|t| (t.0, t.2)), Some((100, None)), "a cave under the valley: the hill's top does not float");
        assert_eq!(together(&tile, (16, 0), 4).map(|t| (t.0, t.2.map(|g| g.under))), Some((100, Some(80))), "the hill's own air: it does");
        assert_eq!(together(&tile, (0, 0), 4), Some((64, [20, 200, 20], None)));
        assert_eq!(together(&tile, (4, 0), 4), None);
        assert_eq!(together(&tile, (8, 0), 4), Some((64, [10, 200, 20], Some(Gap { under: 100, ground: 40, color: [20, 40, 150] }))), "half of it over air");
        assert_eq!(together(&tile, (8, 0), 2).and_then(|t| t.2).map(|g| g.under), Some(100));
        // In a ring of cells of 64 blocks: the cell of blocks 0 to 64 is pixels 0 to 4 of the region's coarsest tile.
        let mut k = Kept::default();
        k.levels[0] = Some(Arc::new(tile));
        let r = ring(&HashMap::from([((0, 0), k)]), (None, None), (0, 0), RINGS[4], [0; 4], &Blocks::new());
        assert_eq!((r.cell, r.x0, r.side), (64, -12288, 384));
        let mid = 192 * r.side + 192;
        assert_eq!((r.heights[mid], r.colors[mid]), (64, [20, 200, 20, 255]));
        assert_eq!(r.heights[mid + 1], i16::MIN);
        assert!(r.gaps[mid + 2].is_some() && r.gaps[mid].is_none());
    }

    /// A tile kept in a size it should not have: what is of it is shown, the rest is not known.
    #[test]
    fn a_tile_cut_short() {
        let mut k = kept(2, 70);
        let t = Arc::new(Tile { side: 128, px: vec![Color32::GREEN; 100], heights: vec![70; 300], gaps: Vec::new() });
        k.levels[2] = Some(t);
        let r = ring(&HashMap::from([((0, 0), k)]), (None, None), (256, 256), (2, 4, 128), [0; 4], &Blocks::new());
        assert!(r.heights.contains(&i16::MIN));
    }

    /// Land over air: an island over the sea hangs (an underside, the sea under it, walls only as high as the island),
    /// a cave shut in under the land does not (the column stays whole).
    #[test]
    fn islands_float_and_caves_stay_shut() {
        let ring = |heights: Vec<i16>, gaps: Vec<Option<Gap>>| Ring { cell: 4, x0: 0, z0: 0, side: 6, heights, colors: vec![[40, 80, 200, 255]; 36], floor: 50, gaps };
        let island = [14, 15, 20, 21];
        let mut heights = vec![62i16; 36];
        let sea = |under, ground| Some(Gap { under, ground, color: [20, 40, 150] });
        let mut gaps = vec![None; 36];
        for k in island {
            (heights[k], gaps[k]) = (300, sea(280, 62));
        }
        let faces = |r: &Ring| {
            let mut out = Vec::new();
            cubes(r, 4, false, &mut out);
            out.chunks(super::super::solid::FACE).map(|f| ((f[8] & 7) as usize, [0, 2, 4].map(|o| u16::from_ne_bytes([f[o], f[o + 1]])), f[7] as u16 + 1)).collect::<Vec<_>>()
        };
        let r = ring(heights.clone(), gaps.clone());
        assert_eq!(floating(&r).iter().filter(|f| f.is_some()).count(), 4);
        // One of them without air seen (its pixel mostly sea, say): it floats with the three beside it.
        let mut one = gaps.clone();
        one[15] = None;
        let mut more = heights.clone();
        (more[16], one[16]) = (300, sea(280, 62));
        assert_eq!(floating(&ring(more, one.clone()))[15], sea(280, 62));
        // One floating cell in a mountain, where the others stand through its air: it stands.
        let mut lone = vec![None; 36];
        lone[14] = sea(280, 62);
        let mut tall = vec![300i16; 36];
        tall[13] = 62; // the sea beside it: its air is open
        assert!(floating(&ring(tall, lone)).iter().all(|f| f.is_none()));
        let f = faces(&r);
        // Its cells' undersides at cube 86 ((280 + 64) / 4), the sea's top under it at cube 31.
        let at = |x: u16, z: u16| f.iter().filter(move |g| g.1[0] == x && g.1[2] == z).collect::<Vec<_>>();
        assert!(at(2, 2).iter().any(|g| g.0 == 1 && g.1[1] == 86) && at(2, 2).iter().any(|g| g.0 == 0 && g.1[1] == 31));
        assert!(island.iter().all(|&k| at(k as u16 % 6, k as u16 / 6).iter().filter(|g| g.0 >= 2).all(|g| g.1[1] >= 86)), "no wall under the island: {f:?}");
        // The same air shut in by higher land all round: a cave, the column whole.
        let cave = gaps.iter().map(|g| g.map(|_| Gap { under: 60, ground: 40, color: [90, 90, 90] })).collect();
        let r = ring(vec![100; 36], cave);
        assert!(floating(&r).iter().all(|f| f.is_none()));
        assert!(faces(&r).iter().all(|g| g.0 != 1), "no underside");
    }

    #[test]
    fn rings_from_the_maps_tiles() {
        let mut tiles = HashMap::new();
        tiles.insert((0, 0), kept(2, 70));
        tiles.insert((1, 0), kept(0, 90)); // only the coarsest tile here
        tiles.insert((0, 1), Kept { slice: Some(30), ..kept(2, 50) }); // another cut of the map: not used
        let hole = [200, 200, 300, 300];
        let r = ring(&tiles, (None, None), (512, 256), (2, 4, 256), hole, &Blocks::new());
        assert_eq!((r.cell, r.x0, r.z0, r.span()), (4, 0, -256, [0, -256, 1024, 768]));
        let at = |x: i32, z: i32| ((z - r.z0) / 4) as usize * r.side + ((x - r.x0) / 4) as usize;
        assert_eq!(r.heights[at(100, 100)], 70);
        assert_eq!(r.heights[at(700, 100)], 90, "the coarser tile, stretched");
        assert_eq!(r.heights[at(100, -100)], i16::MIN, "no region there");
        assert_eq!(r.heights[at(100, 600)], i16::MIN, "another cut of the map");
        assert_eq!(r.colors[at(100, 100)], [10, 200, 20, 255]);
        assert_eq!(r.colors[at(250, 250)][3], 0, "in the hole");
        assert_eq!((r.colors[at(100, 511)][3], r.colors[at(100, 515)][3]), (255, 0), "the last known row, the first unknown");
        assert_eq!(r.floor, 62, "8 under the lowest land");
        // The rings around a square: the second's hole is the first.
        let rs = rings(&tiles, (None, None), [0, 0, 256, 256], 3, &Blocks::new());
        assert_eq!((rs.len(), rs[0].cell, rs[1].cell, rs[2].cell), (3, 4, 8, 16));
        assert_eq!(rs[0].span(), [128 - 768, 128 - 768, 128 + 768, 128 + 768]);
        let s = rs[2].side;
        let mid = (((128 - rs[2].z0) / 16) as usize) * s + ((128 - rs[2].x0) / 16) as usize;
        assert_eq!((rs[2].heights[mid], rs[2].colors[mid][3]), (70, 0), "known, but under the nearer rings");
        // The regions the near ring asks for: 1536 blocks across, 4 regions each way here.
        assert_eq!(regions([0, 0, 256, 256], 0).len(), 16);
        // The ground under the camera: the land's top there, none where no land is known.
        let g = Ground::of(&rs);
        assert_eq!((g.top(100.0, 100.0), g.top(700.0, 100.0), g.top(-3000.0, -3000.0)), (Some(70), Some(90), None));
        // All of it as faces: each ring's part after the one before, the ground of the farthest.
        let f = build(&tiles, (None, None), [0, 0, 256, 256], 3, &Blocks::new());
        assert_eq!(build(&tiles, (None, None), [0, 0, 256, 256], 1, &Blocks::new()).parts.len(), 1, "near: one ring");
        let cells: Vec<i32> = f.parts.iter().map(|p| p.cell).collect();
        assert_eq!(cells, [4, 8, 16]);
        // Far: five rings, the cubes of the two farthest no taller than the third's.
        let all = build(&tiles, (None, None), [0, 0, 256, 256], count(3), &Blocks::new());
        assert_eq!(all.parts.iter().map(|p| (p.cell, p.high)).collect::<Vec<_>>(), [(4, 1), (8, 8), (16, 16), (32, 16), (64, 16)]);
        // (The farthest ring has none here: all the land known is under the nearer ones.) Each piece after the one before.
        let pieces: Vec<&Piece> = f.parts.iter().flat_map(|p| &p.pieces).collect();
        assert!(pieces.windows(2).all(|w| w[0].first + w[0].count == w[1].first) && pieces[0].first == 0);
        assert!(!f.parts[0].pieces.is_empty() && f.parts[2].pieces.is_empty());
        assert_eq!(f.bytes(), pieces.iter().map(|p| p.count).sum::<usize>() * super::super::solid::FACE);
        assert!(f.ground.is_some());
        // Land shown of blocks is left out, but known still.
        let some = rings(&tiles, (None, None), [0, 0, 256, 256], 1, &Blocks::from([(1, 0)]));
        let at = |x: i32, z: i32| ((z - some[0].z0) / 4) as usize * some[0].side + ((x - some[0].x0) / 4) as usize;
        assert_eq!((some[0].colors[at(300, 100)][3], some[0].heights[at(300, 100)], some[0].colors[at(100, 300)][3]), (0, 70, 255));
    }
}
