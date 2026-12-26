//! Where on the players' land the biomes still to be visited are: the nearest chunk of each, over the regions the map has
//! read; the other dimensions a biome may be in are read here, in the background, once such a biome is told of. In fair play
//! only the land out of the fog.

use crate::world::cut::{Area, HERE, Pos};
use crate::world::draw::{self, Colors};
use crate::world::fair;
use crate::world::marks::{END, NETHER, OVERWORLD};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Which dimension a biome is of, by the game's tags, and whether it is under the ground: the map does not show those.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Home {
    pub dim: Option<&'static str>, // none: no tag says
    pub under: bool,
}

/// The biomes' nearest chunks, by their numbers on the map (`Area::biome`).
pub type Nearest = HashMap<u8, Pos>;

/// The nearest chunk of each biome to block `from`, of those `shows` lets be told of.
pub fn nearest<'a>(areas: impl Iterator<Item = (&'a (i32, i32), &'a Box<Area>)>, from: (f64, f64), shows: impl Fn(Pos) -> bool) -> Nearest {
    let mut out = [(f64::INFINITY, (0, 0)); 256];
    for (&(rx, rz), a) in areas {
        for i in (0..1024).filter(|&i| a.biome[i] > 0 && a.state[i] & HERE != 0) {
            let at = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
            let (far, best) = (far(at, from), &mut out[a.biome[i] as usize]);
            if far < best.0 && shows(at) {
                *best = (far, at);
            }
        }
    }
    (0..=u8::MAX).zip(out).filter(|(_, best)| best.0.is_finite()).map(|(b, best)| (b, best.1)).collect()
}

/// A chunk's middle.
pub fn middle((cx, cz): Pos) -> (f64, f64) {
    (cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0)
}

fn far(at: Pos, from: (f64, f64)) -> f64 {
    let (x, z) = middle(at);
    (x - from.0).powi(2) + (z - from.1).powi(2)
}

/// The biomes' places as they are known now.
#[derive(Default)]
pub struct Lands {
    /// Of the dimension the map shows, and what they were told by: the dimension, the regions read, the fog, the player.
    pub here: Nearest,
    pub told_by: Option<(String, u64, u32, (i64, i64))>,
    pub at: f64, // when
    /// Of the others: whose place they are the nearest to (empty: the world's middle), and none while being read.
    pub there: HashMap<String, (String, Option<Nearest>)>,
    pub stop: Stop,
}

/// Dropped with the world's window, or as fair play is switched: what is being read stops, and its answer is of no use.
#[derive(Default)]
pub struct Stop(pub Arc<AtomicBool>);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// A dimension to read, in the background.
pub struct Ask {
    pub dim: String,
    pub dir: PathBuf,
    pub regions: Vec<(i32, i32)>,
    pub cut: (Option<i32>, Option<i32>),
    pub kept: Option<(PathBuf, u64)>, // the map's own summary of it, and its key (`cache.rs`)
    pub from: (f64, f64),
    pub sight: Option<u32>, // in fair play, how far the player sees
    pub threads: usize,
    pub stop: Arc<AtomicBool>,
}

impl Ask {
    pub fn make(self, colors: &Colors) -> (String, Nearest) {
        let biome = |b: &str| colors.biomes.lock().map_or(0, |mut l| l.id(b)).checked_add(1).filter(|&k| k < 256).map_or(0, |k| k as u8);
        let structure = |s: &str| colors.structures.lock().map_or(0, |mut l| l.id(s));
        let kept = self.kept.as_ref().and_then(|(path, key)| crate::world::cache::load(path, *key, self.cut.0, &self.dir, biome, structure));
        let mut areas: HashMap<(i32, i32), Box<Area>> = kept.map_or_else(HashMap::new, |k| k.0.into_iter().map(|e| (e.key, e.area)).collect());
        let left: Vec<(i32, i32)> = self.regions.iter().copied().filter(|k| !areas.contains_key(k)).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let read = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..self.threads.clamp(1, left.len().max(1)) {
                s.spawn(|| {
                    crate::os::give_way(true);
                    while let Some(&key) = left.get(next.fetch_add(1, Ordering::Relaxed)).filter(|_| !self.stop.load(Ordering::Relaxed)) {
                        if let (Some(a), Ok(mut read)) = (draw::draw(&self.dir, key, self.cut, 0, colors, true).area, read.lock()) {
                            read.push((key, a));
                        }
                    }
                });
            }
        });
        areas.extend(read.into_inner().unwrap_or_default());
        let fog = self.sight.map(|sight| {
            let been = areas.iter().map(|(k, a)| (*k, fair::been(a))).collect();
            fair::make(&been, &areas.keys().copied().collect::<Vec<_>>(), sight)
        });
        (self.dim, nearest(areas.iter(), self.from, |at| fog.as_ref().is_none_or(|f| !f.fogged(at))))
    }
}

/// The dimensions a biome may be in: by its tags, else the game's first and those of mods.
pub fn dims<'a>(home: Home, all: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    all.filter(|d| match home.dim {
        Some(h) => *d == h,
        None => *d == OVERWORLD || ![NETHER, END].contains(d),
    })
    .collect()
}
