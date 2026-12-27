//! Where the picture of a world may be taken: the player's home, the place where most time was spent, the place they left
//! the game at; without a home, the world's spawn. Two that would show the same are one.

use super::super::cut::Area;
use super::super::draw::{self, Colors, Dim, Kept};
use super::super::marks::{self, Layer, Player};
use super::super::view3d::still::Land;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Chunks between two places shown apart.
const APART: i32 = 7;
/// The least time (ticks) that makes a place one where somebody stayed: ten minutes.
const STAYED: u32 = 12_000;
/// Regions read here at most, for those the map has not read yet.
const MOST: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Home,
    Start, // the world's spawn, where there is no home
    Loved,
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub kind: Kind,
    pub dim: usize,
    pub at: [f32; 3], // the height NaN: the land's top there
}

/// How long players were near each chunk, in ticks.
pub type Stays = HashMap<(i32, i32), u32>;

/// Of one region.
pub fn stays(key: (i32, i32), a: &Area, to: &mut Stays) {
    to.extend((0..1024).filter(|&i| a.inhabited[i] >= STAYED).map(|i| ((key.0 * 32 + (i % 32) as i32, key.1 * 32 + (i / 32) as i32), a.inhabited[i])));
}

/// A dimension, and what the map knows of it.
pub struct Seen {
    pub dim: Dim,
    pub cut: (Option<i32>, Option<i32>),
    pub kept: Option<(PathBuf, u64)>, // the map's summary of it and its key (`cache.rs`)
    pub known: Vec<(i32, i32)>,       // regions whose times are in `stays`
    pub stays: Stays,
}

pub struct Ask {
    pub world: PathBuf,
    pub who: String,
    pub player: Option<Player>,
    pub spawn: Option<(String, [i32; 3])>,
    pub dims: Vec<Seen>,
    pub land: Land,
    pub threads: usize,
    pub stop: Arc<AtomicBool>,
}

impl Ask {
    pub fn of(layer: &Layer, who: &str) -> (Option<Player>, Option<(String, [i32; 3])>) {
        let player = layer.players.iter().find(|p| p.uuid.eq_ignore_ascii_case(who)).cloned();
        let spawn = layer.marks.iter().find(|m| m.kind == marks::Kind::Spawn).map(|m| (m.dim.clone(), [m.x, m.y, m.z]));
        (player, spawn)
    }

    pub fn make(mut self, colors: &Colors) -> Vec<Place> {
        let number = |dims: &[Seen], id: &str| dims.iter().position(|d| d.dim.id == id);
        let home = marks::saved(&self.world, &self.who, marks::respawn).flatten().and_then(|(d, at)| Some((number(&self.dims, &d)?, at, Kind::Home)));
        let start = || self.spawn.as_ref().and_then(|(d, at)| Some((number(&self.dims, d)?, *at, Kind::Start)));
        let mut out: Vec<Place> = home.or_else(start).map(|(dim, [x, y, z], kind)| Place { kind, dim, at: [x as f32 + 0.5, if kind == Kind::Home { y as f32 } else { f32::NAN }, z as f32 + 0.5] }).into_iter().collect();
        let mut best: Option<(u64, Place)> = None;
        for k in 0..self.dims.len() {
            self.read(k, colors);
            if self.stop.load(Ordering::Relaxed) {
                return Vec::new();
            }
            if let Some((time, (cx, cz))) = loved(&self.dims[k].stays, &out.iter().filter(|p| p.dim == k).map(chunk).collect::<Vec<_>>())
                && best.is_none_or(|b| time > b.0)
            {
                best = Some((time, Place { kind: Kind::Loved, dim: k, at: [cx as f32 * 16.0 + 8.0, f32::NAN, cz as f32 * 16.0 + 8.0] }));
            }
        }
        out.extend(best.map(|b| b.1));
        if let Some(p) = &self.player
            && p.pos.iter().all(|v| v.is_finite())
            && let Some(dim) = number(&self.dims, &p.dim)
        {
            let last = Place { kind: Kind::Last, dim, at: p.pos.map(|v| v as f32) };
            if !out.iter().any(|o| o.dim == dim && near(chunk(o), chunk(&last))) {
                out.push(last);
            }
        }
        out
    }

    /// The times of a dimension the map has not told of yet: from its summary, the rest from the regions nearest to the home,
    /// or the spawn.
    fn read(&mut self, k: usize, colors: &Colors) {
        let from = self.player.as_ref().filter(|p| p.dim == self.dims[k].dim.id).map_or((0.0, 0.0), |p| (p.pos[0] / 512.0, p.pos[2] / 512.0));
        let d = &mut self.dims[k];
        let mut tiles: HashMap<(i32, i32), Kept> = HashMap::new();
        if d.known.len() < d.dim.regions.len()
            && let Some((all, _)) = d.kept.as_ref().and_then(|(path, key)| super::super::cache::load(path, *key, d.cut.0, &d.dim.dir, |_| 0, |_| 0))
        {
            let known: std::collections::HashSet<_> = d.known.iter().copied().collect();
            for e in all.into_iter().filter(|e| !known.contains(&e.key)) {
                stays(e.key, &e.area, &mut d.stays);
                d.known.push(e.key);
                let mut kept = Kept { slice: d.cut.0, depth: d.cut.1, ..Kept::default() };
                kept.levels[0] = Some(Arc::new(e.tile));
                tiles.insert(e.key, kept);
            }
        }
        let known: std::collections::HashSet<(i32, i32)> = d.known.iter().copied().collect();
        let mut left: Vec<((i32, i32), usize)> = d.dim.regions.iter().filter(|r| !known.contains(r)).map(|r| (*r, 0)).collect();
        let far = |r: &(i32, i32)| (r.0 as f64 + 0.5 - from.0).hypot(r.1 as f64 + 0.5 - from.1);
        left.sort_by(|a, b| far(&a.0).total_cmp(&far(&b.0)));
        left.truncate(MOST);
        for r in draw::draw_all(&d.dim.dir, &left, d.cut, colors, true, self.threads, &self.stop) {
            if let Some(a) = &r.area {
                stays(r.key, a, &mut d.stays);
            }
            let mut kept = Kept { slice: d.cut.0, depth: d.cut.1, ..Kept::default() };
            r.tiles.into_iter().enumerate().for_each(|(n, t)| kept.levels[n] = Some(t));
            tiles.insert(r.key, kept);
        }
        if let Ok(mut land) = self.land.lock() {
            let here = land.entry(d.dim.id.clone()).or_default();
            for (key, kept) in tiles {
                here.entry(key).or_insert(kept);
            }
        }
    }
}

fn chunk(p: &Place) -> (i32, i32) {
    (p.at[0].floor() as i32 >> 4, p.at[2].floor() as i32 >> 4)
}

fn near(a: (i32, i32), b: (i32, i32)) -> bool {
    (a.0 - b.0).abs().max((a.1 - b.1).abs()) < APART
}

/// The middle of the 3 × 3 chunks where most time was spent, apart from the places there are; and how much.
fn loved(stays: &Stays, but: &[(i32, i32)]) -> Option<(u64, (i32, i32))> {
    let sum = |c: (i32, i32)| (-1..=1).flat_map(|x| (-1..=1).map(move |z| (c.0 + x, c.1 + z))).filter_map(|c| stays.get(&c)).map(|t| *t as u64).sum::<u64>();
    stays.keys().filter(|c| !but.iter().any(|b| near(**c, *b))).map(|&c| (sum(c), c)).max()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The place loved is where the time was spent, not one chunk that happens to have a little more, and not home again.
    #[test]
    fn the_place_loved() {
        let mut s = Stays::new();
        for (c, t) in [((0, 0), 90_000), ((1, 0), 80_000), ((20, 20), 30_000), ((21, 20), 30_000), ((20, 21), 30_000), ((40, 0), 50_000)] {
            s.insert(c, t);
        }
        assert_eq!(loved(&s, &[]).map(|l| l.1), Some((1, 0)));
        let there = loved(&s, &[(0, 0)]).unwrap();
        assert!([(20, 20), (21, 20), (20, 21), (21, 21)].contains(&there.1), "{there:?}");
        assert_eq!(there.0, 90_000);
        assert_eq!(loved(&s, &[(0, 0), (20, 20), (40, 2)]), None);
        assert_eq!(loved(&Stays::new(), &[]), None);
    }
}
