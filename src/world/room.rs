//! The blocks of a square made into 3D (`solid.rs`), kept while it is shown: to point at, to walk and fly among, and to
//! show what a height cut goes through. Each column is runs of the same block, from its bottom up: a few MB a square.

use super::model::Span;
use super::solid::{FACE, LIGHT, face, join, key};
use super::textures::{Biome, Part};
use crate::world::draw::Tint;

/// What a kind of block is to one who walks and points: nothing (air), water, a whole block, or smaller (its boxes'
/// number in `Room::shapes`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum What {
    #[default]
    Air,
    Water,
    Whole,
    Part(u16),
}

/// A kind of block here: what it is, whether it hides a block under it (whole and not seen through, or low and lying on
/// it), and how its top looks where a height cut opens it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kind {
    pub what: What,
    pub hides: bool,
    pub layer: u16,
    pub turns: u8,
    pub color: [u8; 3],
    pub tint: Option<Tint>,
}

#[derive(Default)]
pub struct Room {
    size: [usize; 3],       // east, up, south
    starts: Vec<u32>,       // where each column's runs begin, and where the last ends
    runs: Vec<(u16, u16)>,  // of each: the height it goes up to (not with it), its kind
    kinds: Vec<Kind>,
    shapes: Vec<Part>,
    biome_at: Vec<u8>, // of each column
    biomes: Vec<Biome>,
    /// The height cut, in the box's blocks: what is over it is not there.
    pub cut: Option<i32>,
}

impl Room {
    /// Of a box's cells (a column's one after another), `size` of it, its kinds and the boxes of those smaller than a block.
    pub fn new(cells: &[u16], size: [usize; 3], kinds: Vec<Kind>, shapes: Vec<Part>, (biome_at, biomes): (Vec<u8>, Vec<Biome>)) -> Room {
        let (mut starts, mut runs) = (Vec::with_capacity(size[0] * size[2] + 1), Vec::new());
        for col in cells.chunks_exact(size[1].max(1)) {
            starts.push(runs.len() as u32);
            let mut from = 0;
            for y in 1..=col.len() {
                if y == col.len() || col[y] != col[from] {
                    runs.push((y as u16, col[from]));
                    from = y;
                }
            }
        }
        starts.push(runs.len() as u32);
        runs.shrink_to_fit();
        Room { size, starts, runs, kinds, shapes, biome_at, biomes, cut: None }
    }

    fn column(&self, x: i32, z: i32) -> Option<&[(u16, u16)]> {
        let [w, _, d] = self.size;
        if !(0..w as i32).contains(&x) || !(0..d as i32).contains(&z) {
            return None;
        }
        let c = z as usize * w + x as usize;
        Some(&self.runs[self.starts[c] as usize..self.starts[c + 1] as usize])
    }

    /// The kind of block at height `y` of a column, cut or not.
    fn in_column(&self, runs: &[(u16, u16)], y: i32) -> Kind {
        if y < 0 {
            return Kind::default();
        }
        let at = runs.partition_point(|r| r.0 as i32 <= y);
        runs.get(at).and_then(|r| self.kinds.get(r.1 as usize)).copied().unwrap_or_default()
    }

    /// The block at (x, y, z) of the box: none over the cut.
    fn kind(&self, [x, y, z]: [i32; 3]) -> What {
        if self.cut.is_some_and(|c| y > c) {
            return What::Air;
        }
        self.column(x, z).map_or(What::Air, |runs| self.in_column(runs, y).what)
    }

    fn part(&self, n: u16) -> Option<&Part> {
        self.shapes.get(n as usize)
    }

    /// Over the box's columns (not beside it).
    pub fn over(&self, x: f32, z: f32) -> bool {
        (0.0..self.size[0] as f32).contains(&x) && (0.0..self.size[2] as f32).contains(&z)
    }

    /// The highest block one stands on in column (`x`, `z`) of the box (its height in the box), if any.
    pub fn top(&self, x: i32, z: i32) -> Option<i32> {
        let runs = self.column(x, z)?;
        let cut = self.cut.unwrap_or(i32::MAX);
        let stands = |k: u16| match self.kinds.get(k as usize).map(|k| k.what) {
            Some(What::Whole) => true,
            Some(What::Part(n)) => self.part(n).is_some_and(|p| !p.solid.is_empty()),
            _ => false,
        };
        // From the top down: each run lies over the end of the one before it.
        (0..runs.len()).rev().find_map(|i| {
            let from = if i == 0 { 0 } else { runs[i - 1].0 as i32 };
            let top = (runs[i].0 as i32 - 1).min(cut);
            (top >= from && stands(runs[i].1)).then_some(top)
        })
    }

    /// The highest block of column (`x`, `z`) that hides the sky: leaves and glass do not.
    pub fn roof(&self, x: i32, z: i32) -> Option<i32> {
        let runs = self.column(x, z)?;
        let hides = |k: u16| self.kinds.get(k as usize).is_some_and(|k| k.hides && k.what == What::Whole);
        (0..runs.len()).rev().find(|&i| hides(runs[i].1)).map(|i| runs[i].0 as i32 - 1)
    }

    /// The colour of the water the point is in, if it is.
    pub fn water(&self, p: [f32; 3]) -> Option<[u8; 3]> {
        let at = p.map(|v| v.floor() as i32);
        let wet = |at: [i32; 3]| self.kind(at) == What::Water;
        // Its top is a little under the block's.
        if !wet(at) || (p[1].fract() > 0.88 && !wet([at[0], at[1] + 1, at[2]])) {
            return None;
        }
        let c = at[2] as usize * self.size[0] + at[0] as usize;
        Some(self.biome_at.get(c).and_then(|b| self.biomes.get(*b as usize)).map_or([0x3F, 0x76, 0xE4], |b| b.water))
    }

    /// The floor of the cave at block `at`, or of the first one over it where that is in rock: the height one stands at.
    pub fn floor(&self, [x, y, z]: [i32; 3]) -> Option<i32> {
        let free = |y: i32| !self.hard([x, y, z]) && !self.hard([x, y + 1, z]);
        let top = self.size[1] as i32;
        let mut y = (y.clamp(0, top)..top).find(|&k| free(k) || (k == y && !self.hard([x, k, z])))?;
        while y > 0 && !self.hard([x, y - 1, z]) {
            y -= 1;
        }
        Some(y)
    }

    /// Whether the block there is one the eyes do not go into.
    pub fn hard(&self, at: [i32; 3]) -> bool {
        self.kind(at) == What::Whole
    }

    pub fn wet(&self, at: [i32; 3]) -> bool {
        self.kind(at) == What::Water
    }

    /// Whether the block there is a whole one seen through: leaves, glass.
    pub fn sheer(&self, [x, y, z]: [i32; 3]) -> bool {
        self.column(x, z).map(|runs| self.in_column(runs, y)).is_some_and(|k| k.what == What::Whole && !k.hides)
    }

    /// The boxes one walks into that touch the box from `lo` to `hi`: whole blocks and the parts of others. Under the
    /// box's floor all is solid (the world's bottom), beside the box nothing is.
    fn walls(&self, lo: [f32; 3], hi: [f32; 3]) -> Vec<Span> {
        let (a, b) = (lo.map(|v| v.floor() as i32), hi.map(|v| v.floor() as i32));
        let mut out = Vec::new();
        for x in a[0].max(0)..=b[0].min(self.size[0] as i32 - 1) {
            for z in a[2].max(0)..=b[2].min(self.size[2] as i32 - 1) {
                // From a block lower: a fence is higher than its block.
                for y in a[1] - 1..=b[1] {
                    let p = [x as f32, y as f32, z as f32];
                    let put = |s: &Span| [0, 1].map(|k| [0, 1, 2].map(|a| s[k][a] + p[a]));
                    match self.kind([x, y, z]) {
                        _ if y < 0 => out.push(put(&WHOLE)),
                        What::Whole => out.push(put(&WHOLE)),
                        What::Part(n) => out.extend(self.part(n).into_iter().flat_map(|p| p.solid.iter().map(put))),
                        _ => {}
                    }
                }
            }
        }
        out
    }

    /// The first block one can point at along a ray from `from` (the box's blocks) towards `dir`, no farther than
    /// `reach`: the block, and the side of it the ray came in by (`UV_AXES`' sides: 0 up, 1 down, 2 east, 3 west, 4
    /// south, 5 north). Block by block (Amanatides and Woo): a few hundred steps at most. Past the boxes of a block that
    /// is not whole it goes on.
    pub fn ray(&self, from: [f32; 3], dir: [f32; 3], reach: f32) -> Option<([i32; 3], usize)> {
        self.ray_past(from, dir, reach, &|_| false)
    }

    /// The same, going through the blocks `past` says (hidden: one does not point at them).
    pub fn ray_past(&self, from: [f32; 3], dir: [f32; 3], reach: f32, past: &dyn Fn([i32; 3]) -> bool) -> Option<([i32; 3], usize)> {
        self.hit_past(from, dir, reach, past).map(|(b, face, _)| (b, face))
    }

    /// Contact distance, in the same units as the ray against entity boxes.
    /// A block's centre can lie behind an entity that its front face hides.
    pub fn hit_past(&self, from: [f32; 3], dir: [f32; 3], reach: f32, past: &dyn Fn([i32; 3]) -> bool) -> Option<([i32; 3], usize, f32)> {
        self.hit(from, dir, reach, past, false)
    }

    /// What one sees that way: water too stops the ray.
    pub fn seen(&self, from: [f32; 3], dir: [f32; 3], reach: f32) -> Option<([i32; 3], usize, f32)> {
        self.hit(from, dir, reach, &|_| false, true)
    }

    fn hit(&self, from: [f32; 3], dir: [f32; 3], reach: f32, past: &dyn Fn([i32; 3]) -> bool, water: bool) -> Option<([i32; 3], usize, f32)> {
        let mut b = from.map(|v| v.floor() as i32);
        let step = dir.map(|v| if v > 0.0 { 1 } else { -1 });
        let delta = dir.map(|v| if v == 0.0 { f32::INFINITY } else { 1.0 / v.abs() });
        // Along an axis the ray does not go, never (0 × ∞ is no number).
        let mut next: [f32; 3] = std::array::from_fn(|k| match dir[k] {
            0.0 => f32::INFINITY,
            d if d > 0.0 => (b[k] as f32 + 1.0 - from[k]) * delta[k],
            _ => (from[k] - b[k] as f32) * delta[k],
        });
        // The side a ray comes in by, going the lower way or the higher: going down it comes in by the top.
        const IN: [[usize; 2]; 3] = [[2, 3], [0, 1], [4, 5]];
        loop {
            let k = (0..3).min_by(|&a, &c| next[a].total_cmp(&next[c])).unwrap_or(0);
            if next[k].is_nan() || next[k] > reach {
                return None;
            }
            let distance = next[k];
            b[k] += step[k];
            next[k] += delta[k];
            if past(b) {
                continue;
            }
            match self.kind(b) {
                What::Whole => return Some((b, IN[k][(step[k] > 0) as usize], distance)),
                What::Water if water => return Some((b, IN[k][(step[k] > 0) as usize], distance)),
                What::Part(n) => {
                    let here = [0, 1, 2].map(|a| from[a] - b[a] as f32);
                    let hits = self.part(n).into_iter().flat_map(|p| &p.aim).filter_map(|s| enters(s, here, dir));
                    if let Some((at, k)) = hits.min_by(|a, b| a.0.total_cmp(&b.0)) && at <= reach {
                        return Some((b, IN[k][(step[k] > 0) as usize], at));
                    }
                }
                _ => {}
            }
        }
    }

    /// What the cut goes through, as faces looking up (`solid::FACE` bytes each): the land's, then water's, and how many
    /// are the land's. Only where the block over it hid its top: elsewhere the top is there already.
    pub fn caps(&self) -> (Vec<u8>, usize) {
        let Some(y) = self.cut.filter(|y| (0..self.size[1] as i32).contains(y)) else { return (Vec::new(), 0) };
        let [w, _, d] = self.size;
        let mut mask = vec![0u64; w * d];
        for (c, m) in mask.iter_mut().enumerate() {
            let Some(runs) = self.column((c % w) as i32, (c / w) as i32) else { continue };
            let (k, over) = (self.in_column(runs, y), self.in_column(runs, y + 1));
            let rgb = k.tint.map_or(if k.layer == 0 { k.color } else { [255; 3] }, |t| self.biomes.get(self.biome_at[c] as usize).map_or([255; 3], |b| b.of(t)));
            let a = match k.what {
                What::Whole if over.hides => 255,
                What::Water if over.what == What::Water => super::solid::WATER_ALPHA + 60,
                _ => continue,
            };
            let rgb = rgb.map(|v| (v as f32 * LIGHT[0]) as u8);
            *m = key(false, [0, 16], k.turns, k.layer, [rgb[0], rgb[1], rgb[2], a]);
        }
        let (mut land, mut water) = (Vec::new(), Vec::new());
        join(&mut mask, w, (0, d), |_| true, |u, v, du, dv, key| {
            let list = if key >> 48 & 1 != 0 { &mut water } else { &mut land };
            face(list, [u as u16, y as u16, v as u16], [du as u16, dv as u16], ((key >> 49 & 3) as u8) << 3, 0xF0, (key >> 32) as u16, (key as u32).to_be_bytes());
        });
        let n = land.len() / FACE;
        land.append(&mut water);
        (land, n)
    }

    /// The kind of block at (x, y, z) of the box, cut or not.
    fn kind_at(&self, [x, y, z]: [i32; 3]) -> Kind {
        self.column(x, z).map_or(Kind::default(), |runs| self.in_column(runs, y))
    }

    /// A face's colour as the land's are: its picture's, or the block's own where it has none, tinted by the biome, lit
    /// as its side.
    fn color_of(&self, k: Kind, [x, _, z]: [i32; 3], side: usize) -> [u8; 4] {
        let c = z as usize * self.size[0] + x as usize;
        let rgb = k.tint.map_or(if k.layer == 0 { k.color } else { [255; 3] }, |t| self.biomes.get(self.biome_at[c] as usize).map_or([255; 3], |b| b.of(t)));
        let rgb = rgb.map(|v| (v as f32 * LIGHT[side]) as u8);
        [rgb[0], rgb[1], rgb[2], 255]
    }

    /// The frame's inside (blocks `lo` to `hi` of the box) when only some of its blocks are shown (`kept`): its walls,
    /// the faces of the whole blocks just past each of its sides looking in, and each kept block's faces but those against
    /// another kept one. `solid::FACE` bytes each; the card hides all else inside the frame.
    pub fn inside(&self, lo: [i32; 3], hi: [i32; 3], kept: &[[i32; 3]]) -> Vec<u8> {
        let mut out = Vec::new();
        let set: std::collections::HashSet<[i32; 3]> = kept.iter().copied().collect();
        // Each side: the axis it is across, where its wall's blocks are, the side of theirs that looks in.
        for (side, across, outer) in [(0, 1, lo[1] - 1), (1, 1, hi[1] + 1), (2, 0, lo[0] - 1), (3, 0, hi[0] + 1), (4, 2, lo[2] - 1), (5, 2, hi[2] + 1)] {
            let [a, b] = super::solid::UV_AXES[side];
            let (nu, nv) = ((hi[a] - lo[a] + 1) as usize, (hi[b] - lo[b] + 1) as usize);
            let mut mask = vec![0u64; nu * nv];
            for (i, m) in mask.iter_mut().enumerate() {
                let mut at = [0; 3];
                (at[a], at[b], at[across]) = (lo[a] + (i % nu) as i32, lo[b] + (i / nu) as i32, outer);
                let mut inner = at;
                inner[across] = if side % 2 == 0 { lo[across] } else { hi[across] };
                let k = self.kind_at(at);
                if k.what != What::Whole || set.contains(&inner) || at.iter().any(|&v| v < 0) {
                    continue;
                }
                let turns = if across == 1 { k.turns } else { 0 };
                *m = key(false, [0, 16], turns, k.layer, self.color_of(k, at, side));
            }
            join(&mut mask, nu, (0, nv), |_| true, |u, v, du, dv, key| {
                let mut at = [0u16; 3];
                (at[a], at[b], at[across]) = ((lo[a] + u as i32) as u16, (lo[b] + v as i32) as u16, outer as u16);
                face(&mut out, at, [du as u16, dv as u16], side as u8 | ((key >> 49 & 3) as u8) << 3, 0xF0, (key >> 32) as u16, (key as u32).to_be_bytes());
            });
        }
        // The side's way out of a block, in `LIGHT`'s order.
        const OUT: [[i32; 3]; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
        for &p in kept {
            let k = self.kind_at(p);
            if k.what == What::Air || p.iter().any(|&v| v < 0) {
                continue;
            }
            for (side, d) in OUT.iter().enumerate() {
                if !set.contains(&[p[0] + d[0], p[1] + d[1], p[2] + d[2]]) {
                    let turns = if side < 2 { k.turns } else { 0 };
                    face(&mut out, p.map(|v| v as u16), [1, 1], side as u8 | turns << 3, 0xF0, k.layer, self.color_of(k, p, side));
                }
            }
        }
        out
    }
}

/// A whole block.
const WHOLE: Span = [[0.0; 3], [1.0; 3]];

/// How far along a ray it enters a box, and along which axis; None where it misses it.
fn enters(s: &Span, from: [f32; 3], dir: [f32; 3]) -> Option<(f32, usize)> {
    let (mut enter, mut leave) = ((0.0f32, 1), f32::INFINITY);
    for k in 0..3 {
        if dir[k] == 0.0 {
            if from[k] < s[0][k] || from[k] > s[1][k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((s[0][k] - from[k]) / dir[k], (s[1][k] - from[k]) / dir[k]);
        if a.min(b) > enter.0 {
            enter = (a.min(b), k);
        }
        leave = leave.min(a.max(b));
    }
    (enter.0 <= leave).then_some(enter)
}

/// A body walking in a box (`Room`): its feet's middle (the box's blocks), its speed (blocks a second), and whether
/// it stands on something. As in the game: 0.6 blocks wide, 1.8 high, the eyes at 1.62, falling 32 blocks a second
/// faster each second, no faster than 78.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Body {
    pub feet: [f32; 3],
    pub speed: [f32; 3],
    pub stands: bool,
}

pub const EYES: f32 = 1.62;

impl Body {
    const HALF: f32 = 0.3;
    const HIGH: f32 = 1.8;
    /// How high a step it takes without a jump: a slab, a stair, not a whole block.
    const STEP: f32 = 0.6;
    /// Nearer than this it touches: what is this deep in it does not stop it.
    const NEAR: f32 = 1e-3;

    fn span(feet: [f32; 3]) -> Span {
        [[feet[0] - Self::HALF, feet[1], feet[2] - Self::HALF], [feet[0] + Self::HALF, feet[1] + Self::HIGH, feet[2] + Self::HALF]]
    }

    /// `dt` seconds on: falling, moved by its speed, stopped by the boxes of blocks one way at a time (so it slides along
    /// a wall), up onto what is no higher than a step. Beside the box it does not fall: nothing is known there. It neither
    /// falls nor steps up while it `soars` (as in the game's creative mode): it goes as it is moved, between the blocks.
    pub fn walk(mut self, room: &Room, dt: f32, soars: bool) -> Body {
        if soars {
        } else if room.over(self.feet[0], self.feet[2]) {
            self.speed[1] = (self.speed[1] - 32.0 * dt).max(-78.0);
        } else {
            self.speed[1] = self.speed[1].max(0.0);
        }
        let want = self.speed.map(|v| v * dt);
        let here = Self::span(self.feet);
        let around = [0, 1].map(|k| [0, 1, 2].map(|a| here[k][a] + if k == 0 { want[a].min(0.0) - 0.1 } else { want[a].max(0.0) + 0.1 + if a == 1 { Self::STEP } else { 0.0 } }));
        let walls = room.walls(around[0], around[1]);
        let mut go = Self::go(here, want, &walls);
        let stands = want[1] < 0.0 && go[1] > want[1];
        // Stopped aside while standing: up a step, along, and down again, if that goes farther.
        let far = |g: [f32; 3]| g[0] * g[0] + g[2] * g[2];
        if (stands || self.stands) && !soars && (go[0] != want[0] || go[2] != want[2]) {
            let up = Self::go(here, [0.0, Self::STEP, 0.0], &walls)[1];
            let moved = |g: [f32; 3]| [0, 1].map(|k| [0, 1, 2].map(|a| here[k][a] + g[a]));
            let along = Self::go(moved([0.0, up, 0.0]), [want[0], 0.0, want[2]], &walls);
            let down = Self::go(moved([along[0], up, along[2]]), [0.0, -up, 0.0], &walls)[1];
            let stepped = [along[0], up + down, along[2]];
            if far(stepped) > far(go) + 1e-6 {
                go = stepped;
            }
        }
        for k in 0..3 {
            self.feet[k] += go[k];
            if go[k] != want[k] {
                self.speed[k] = 0.0;
            }
        }
        self.stands = stands;
        self
    }

    /// How far of `want` a box goes between walls: up or down first, then along the longer way, then the other.
    fn go(mut at: Span, want: [f32; 3], walls: &[Span]) -> [f32; 3] {
        let mut go = [0.0; 3];
        for k in if want[0].abs() < want[2].abs() { [1, 2, 0] } else { [1, 0, 2] } {
            let mut by = want[k];
            let (a, b) = ((k + 1) % 3, (k + 2) % 3);
            for w in walls {
                let beside = [a, b].iter().all(|&n| w[0][n] < at[1][n] - Self::NEAR && w[1][n] > at[0][n] + Self::NEAR);
                if !beside {
                    continue;
                }
                let (ahead, behind) = (w[0][k] - at[1][k], w[1][k] - at[0][k]);
                if by > 0.0 && ahead > -Self::NEAR {
                    by = by.min(ahead.max(0.0));
                } else if by < 0.0 && behind < Self::NEAR {
                    by = by.max(behind.min(0.0));
                }
            }
            go[k] = by;
            at[0][k] += by;
            at[1][k] += by;
        }
        go
    }

    /// Up out of the blocks it is in (it flew into them), to the first place where it fits.
    pub fn freed(mut self, room: &Room) -> Body {
        let top = room.size[1] as f32;
        while self.feet[1] < top {
            let here = Self::span(self.feet);
            let inside = |w: &Span| (0..3).all(|k| w[0][k] < here[1][k] - Self::NEAR && w[1][k] > here[0][k] + Self::NEAR);
            let Some(high) = room.walls(here[0], here[1]).iter().filter(|w| inside(w)).map(|w| w[1][1]).min_by(f32::total_cmp) else { break };
            self.feet[1] = high;
        }
        self
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    const WET: u16 = 20;

    /// A room of kinds: 0 air, 1 whole, from 2 on those of `shapes`, `WET` water.
    pub fn room(cells: &[u16], size: [usize; 3], shapes: Vec<Part>) -> Room {
        let whole = Kind { what: What::Whole, hides: true, color: [100; 3], ..Default::default() };
        let mut kinds = vec![Kind::default(), whole];
        kinds.extend((0..18).map(|n| Kind { what: What::Part(n), ..Default::default() }));
        kinds.push(Kind { what: What::Water, color: [0, 0, 200], ..Default::default() });
        Room::new(cells, size, kinds, shapes, (vec![0; size[0] * size[2]], vec![Biome::default()]))
    }

    /// A box with a floor at height 2 and one block on it: a ray from above meets them by their tops, a body falls
    /// onto the floor and stops at the block.
    #[test]
    fn rays_and_walking() {
        let (w, h, d) = (8usize, 8usize, 8usize);
        let mut cells = vec![0u16; w * h * d];
        for c in 0..w * d {
            cells[c * h + 2] = 1;
        }
        cells[(4 * w + 5) * h + 3] = 1;
        let f = room(&cells, [w, h, d], Vec::new());
        assert_eq!(f.ray([2.5, 7.5, 2.5], [0.0, -1.0, 0.0], 20.0), Some(([2, 2, 2], 0)));
        assert_eq!(f.ray([0.5, 3.5, 4.5], [1.0, 0.0, 0.0], 20.0), Some(([5, 3, 4], 3)), "the block's west side");
        assert_eq!(f.ray([0.5, 7.5, 0.5], [0.0, 1.0, 0.0], 20.0), None);
        // From a whole coordinate along the axes, a way of no length: it ends.
        assert_eq!(f.ray([2.0, 7.0, 2.0], [0.0, 0.0, -1.0], 20.0), None);
        assert_eq!(f.ray([2.0, 7.0, 2.0], [0.0, -1.0, 0.0], 20.0), Some(([2, 2, 2], 0)));
        assert_eq!(f.ray([2.0, 7.0, 2.0], [0.0, 0.0, 0.0], 20.0), None);
        assert_eq!(f.ray([2.0, 7.0, 2.0], [f32::NAN, 0.0, 0.0], 20.0), None);
        // Through a block hidden (the ore view of «Изучить»): to what is under it, or nothing.
        assert_eq!(f.ray_past([2.5, 7.5, 2.5], [0.0, -1.0, 0.0], 20.0, &|b| b == [2, 2, 2]), f.ray([2.5, 2.5, 2.5], [0.0, -1.0, 0.0], 20.0));
        assert_ne!(f.ray_past([2.5, 7.5, 2.5], [0.0, -1.0, 0.0], 20.0, &|b| b == [2, 2, 2]), Some(([2, 2, 2], 0)));
        // Dropped from 7: on the floor's top (3) after a while; walking east it stops at the block's west side.
        let mut body = Body { feet: [2.5, 7.0, 4.5], ..Default::default() };
        for _ in 0..120 {
            body = body.walk(&f, 1.0 / 60.0, false);
        }
        assert!(body.stands && (body.feet[1] - 3.0).abs() < 1e-3, "{body:?}");
        body.speed[0] = 4.0;
        for _ in 0..120 {
            body.speed[0] = 4.0;
            body = body.walk(&f, 1.0 / 60.0, false);
        }
        assert!((body.feet[0] - 4.7).abs() < 0.01, "against the block: {body:?}");
        // Soaring, as in the creative mode: it does not fall, it is stopped by blocks, and lands on the floor going down.
        let mut up = Body { feet: [2.5, 5.0, 4.5], ..Default::default() };
        for _ in 0..60 {
            up.speed = [4.0, 0.0, 0.0];
            up = up.walk(&f, 1.0 / 60.0, true);
        }
        assert!(!up.stands && up.feet[1] == 5.0 && up.feet[0] > 6.0, "over the block: {up:?}");
        for _ in 0..60 {
            up.speed = [0.0, -4.0, 0.0];
            up = up.walk(&f, 1.0 / 60.0, true);
        }
        assert!(up.stands && (up.feet[1] - 3.0).abs() < 1e-3, "{up:?}");
        // The height cut takes the block over it away.
        let mut cut = room(&cells, [w, h, d], Vec::new());
        assert_eq!((cut.top(5, 4), cut.top(0, 0)), (Some(3), Some(2)));
        cut.cut = Some(2);
        assert_eq!((cut.top(5, 4), cut.ray([0.5, 3.5, 4.5], [1.0, 0.0, 0.0], 20.0)), (Some(2), None));
        // Flown into the floor, then walking: up out of it.
        assert_eq!(Body { feet: [2.5, 2.4, 4.5], ..Default::default() }.freed(&f).feet, [2.5, 3.0, 4.5]);
    }

    /// Walking over what is not a whole block: a carpet and a slab are stepped onto, a plant and a vine are walked
    /// through and pointed at only where they are, a fence is not jumped over.
    #[test]
    fn walking_by_the_shapes_of_blocks() {
        let (w, h, d) = (24usize, 6usize, 3usize);
        let mut cells = vec![0u16; w * h * d];
        for c in 0..w * d {
            cells[c * h] = 1;
        }
        let span = |lo: [f32; 3], hi: [f32; 3]| Part { solid: vec![[lo, hi]], aim: vec![[lo, hi]] };
        let shapes = vec![
            span([0.0; 3], [1.0, 1.0 / 16.0, 1.0]),                                      // a carpet
            span([0.0; 3], [1.0, 0.5, 1.0]),                                             // a slab
            Part { solid: Vec::new(), aim: vec![[[0.15, 0.0, 0.15], [0.85, 0.8, 0.85]]] }, // a plant
            Part { solid: Vec::new(), aim: vec![[[0.0, 0.0, 0.0], [0.06, 1.0, 1.0]]] },    // a vine
            span([0.375, 0.0, 0.0], [0.625, 1.5, 1.0]),                                  // a fence
        ];
        for (x, shape) in [(4, 0), (6, 1), (9, 2), (11, 3), (15, 4)] {
            for z in 0..d {
                cells[(z * w + x) * h + 1] = 2 + shape;
            }
        }
        let f = room(&cells, [w, h, d], shapes);
        let (mut body, mut high) = (Body { feet: [1.5, 1.0, 1.5], ..Default::default() }, [0.0f32; 24]);
        for _ in 0..400 {
            body.speed[0] = 4.3;
            body = body.walk(&f, 1.0 / 60.0, false);
            let x = body.feet[0] as usize;
            high[x] = high[x].max(body.feet[1]);
        }
        assert!((high[4] - 1.0625).abs() < 1e-3 && (high[6] - 1.5).abs() < 1e-3, "onto the carpet and the slab: {high:?}");
        assert!((high[9] - 1.0).abs() < 1e-3 && (high[11] - 1.0).abs() < 1e-3, "through the plant and the vine: {high:?}");
        assert!((body.feet[0] - 15.075).abs() < 0.01, "stopped by the fence: {body:?}");
        // A jump does not take it over the fence (one and a half high).
        for _ in 0..240 {
            body.speed[0] = 4.3;
            if body.stands {
                body.speed[1] = 9.0;
            }
            body = body.walk(&f, 1.0 / 60.0, false);
        }
        assert!(body.feet[0] < 15.1, "{body:?}");
        // At x=6 the ray enters the cell after 1 block, but only
        // reaches the slab after 1.5. The full cell starts at 2 on the Y axis.
        let hit = |reach| f.hit_past([6.5, 3.0, 1.5], [0., -1., 0.], reach, &|_| false);
        assert!(hit(1.25).is_none());
        assert_eq!(hit(1.5), Some(([6, 1, 1], 0, 1.5)));
        // Pointed at where they are: over the carpet one points at the floor under it only by its side.
        assert_eq!(f.ray([4.5, 1.6, 1.5], [1.0, 0.0, 0.0], 30.0), Some(([9, 1, 1], 3)), "over the carpet and the slab, at the plant");
        assert_eq!(f.ray([10.5, 1.5, 1.5], [1.0, 0.0, 0.0], 30.0), Some(([11, 1, 1], 3)), "the vine by its wall");
        assert_eq!(f.ray([9.5, 3.0, 1.9], [0.0, -1.0, 0.0], 30.0), Some(([9, 0, 1], 0)), "past the plant, the floor");
    }


    /// The floor of a cave, from the air in it and from the rock under it.
    #[test]
    fn a_caves_floor() {
        // Rock to 3, a cave to 8, rock to 12, a cave to 14, rock.
        let h = 16;
        let cells: Vec<u16> = (0..h).map(|y| u16::from(!((3..8).contains(&y) || (12..14).contains(&y)))).collect();
        let f = room(&cells, [1, h, 1], Vec::new());
        assert_eq!([0, 5, 7, 9, 13].map(|y| f.floor([0, y, 0])), [Some(3), Some(3), Some(3), Some(12), Some(12)]);
    }

    /// What a cut goes through: rock under rock has its top made at the cut (joined where it looks the same), rock
    /// under air has one already; the sea is cut as water.
    #[test]
    fn caps_of_a_cut() {
        let (w, h, d) = (4usize, 6usize, 4usize);
        // Rock up to 3 everywhere but a pit of water to 3 at one column and air from 1 at another.
        let mut cells = vec![0u16; w * h * d];
        for c in 0..w * d {
            for y in 0..4 {
                cells[c * h + y] = if c == 5 { if y == 0 { 1 } else { WET } } else if c == 10 && y > 0 { 0 } else { 1 };
            }
        }
        let mut f = room(&cells, [w, h, d], Vec::new());
        assert_eq!(f.caps().0.len(), 0, "no cut");
        f.cut = Some(1);
        let (faces, land) = f.caps();
        let area = |r: &[u8]| (r[6] as usize + 1) * (r[7] as usize + 1);
        let all: Vec<&[u8]> = faces.chunks(FACE).collect();
        assert_eq!(all[..land].iter().map(|r| area(r)).sum::<usize>(), 14);
        assert!(all.len() == land + 1 && all[land][15] < 255 && area(all[land]) == 1, "the pit's water");
        assert!(all.iter().all(|r| u16::from_ne_bytes([r[2], r[3]]) == 1 && r[8] & 7 == 0));
        // At the land's own top nothing is made: its top is there.
        f.cut = Some(3);
        assert_eq!(f.caps().0.len(), 0);
    }
}
