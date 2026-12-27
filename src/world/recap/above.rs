//! The map as the background: the land round a place from above in its own colours, without signs; in fair play under its fog.

use super::card::PIXELS;
use crate::world::draw::{self, Colors, Dim, Kept, Paint, Scene};
use crate::world::fair;
use eframe::egui::Color32;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Blocks a pixel of the picture: two pixels a block, as big as the map shows it from near.
const BLOCKS: f64 = 0.5;
/// Where the place is in the picture: right of the title, over the row of achievements.
const STANDS: (f64, f64) = (0.62, 0.38);

pub struct Ask {
    pub dim: Dim,
    pub at: (f64, f64),
    pub cut: (Option<i32>, Option<i32>),
    pub sight: Option<u32>, // fair play's, in chunks
    pub threads: usize,
    pub stop: Arc<AtomicBool>,
}

impl Ask {
    /// The picture, RGB.
    pub fn make(self, colors: &Colors) -> Vec<u8> {
        let [w, h] = PIXELS.map(|v| v as usize);
        let from = (self.at.0 - w as f64 * BLOCKS * STANDS.0, self.at.1 - h as f64 * BLOCKS * STANDS.1);
        // The regions in the picture; in fair play as far round it as players see: the fog there is of what is beside.
        let around = self.sight.map_or(0.0, |s| (s + 8) as f64 * 16.0);
        let span = |from: f64, side: usize| ((from - around) / 512.0).floor() as i32..=((from + side as f64 * BLOCKS + around) / 512.0).floor() as i32;
        let (xs, zs) = (span(from.0, w), span(from.1, h));
        let level = draw::level_for(BLOCKS);
        let here = |k: &(i32, i32)| {
            let (x, z) = (k.0 as f64 * 512.0, k.1 as f64 * 512.0);
            x < from.0 + w as f64 * BLOCKS && x + 512.0 > from.0 && z < from.1 + h as f64 * BLOCKS && z + 512.0 > from.1
        };
        let regions: Vec<((i32, i32), usize)> = self.dim.regions.iter().filter(|r| xs.contains(&r.0) && zs.contains(&r.1)).map(|r| (*r, if here(r) { level } else { 0 })).collect();
        let (mut tiles, mut areas) = (HashMap::new(), HashMap::new());
        for d in draw::draw_all(&self.dim.dir, &regions, self.cut, colors, true, self.threads, &self.stop) {
            let mut kept = Kept { slice: self.cut.0, depth: self.cut.1, ..Kept::default() };
            d.tiles.into_iter().enumerate().for_each(|(n, t)| kept.levels[n] = Some(t));
            tiles.insert(d.key, kept);
            areas.extend(d.area.map(|a| (d.key, a)));
        }
        let near = self.sight.map(|sight| {
            let been = areas.iter().map(|(k, a)| (*k, fair::been(a))).collect();
            fair::make(&been, &regions.iter().map(|r| r.0).collect::<Vec<_>>(), sight)
        });
        let present: HashSet<(i32, i32)> = regions.iter().map(|r| r.0).collect();
        let scene = Scene {
            tiles: &tiles,
            areas: &areas,
            present: &present,
            outline: &HashMap::new(),
            codes: None,
            paint: Paint::Blocks,
            back: Color32::from_rgb(24, 28, 40),
            today: 0,
            biomes: &[],
            recent: 0,
            lit_biome: None,
            after: false,
            fog: near.as_ref(),
        };
        let img = draw::compose(&scene, from.0, from.1, BLOCKS, level, w, h);
        img.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect()
    }
}
