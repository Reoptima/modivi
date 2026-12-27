//! The layer «Где могут появиться монстры» beside the map and the 3D view (`spawn.rs` finds it): its switch, its legend
//! with how many cells of each kind are drawn, and in words what it cannot know: when the light was saved, the chunks
//! the game has not lit, a peaceful world, an old one, the Nether's and the End's own rules.

use super::draw::Colors;
use super::layers::{Sign, legend_row as legend, switch};
use super::map::{to_block, to_screen};
use super::solid::{self, Square};
use super::spawn::{self, Dim, Facts};
use super::textures::Pictures;
use super::Win;
use crate::ui::Tip;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The kinds' colours, the fill and the border, as the 3D view draws them (`os/areas.rs`): a muted red always, the dusk's
/// blue only at night.
pub(super) const ALWAYS: Color32 = Color32::from_rgb(217, 46, 36);
pub(super) const ALWAYS_EDGE: Color32 = Color32::from_rgb(128, 13, 10);
pub(super) const NIGHT: Color32 = Color32::from_rgb(51, 69, 204);
pub(super) const NIGHT_EDGE: Color32 = Color32::from_rgb(20, 28, 107);

/// What is known of the layer where it is shown: the world's facts, the chunks without light, how many of each kind.
struct Seen {
    facts: Option<Facts>,
    unlit: usize,
    counts: Option<[usize; 2]>,
}

/// Of the 3D view, once its square is made with the layer; else of the map near enough.
fn seen(w: &Win) -> Seen {
    if super::view3d::ready(w) {
        let s = w.solid.open.as_ref().filter(|o| o.what.spawn).and_then(|o| o.shape.as_ref());
        return Seen { facts: s.and_then(|s| s.facts.clone()), unlit: s.map_or(0, |s| s.areas.unlit), counts: s.and_then(|s| s.counts).map(|c| c.2) };
    }
    let t = &w.spawn_tops;
    let near = w.map.as_ref().is_some_and(|m| m.view.scale >= CLOSE);
    Seen { facts: t.facts.clone(), unlit: if near { t.unlit } else { 0 }, counts: (near && t.facts.is_some()).then_some(t.counts) }
}

/// The layer's rows in the layers' panel: its switch; when it is on, its kinds with how many, and the words.
pub(super) fn layer_row(ui: &mut egui::Ui, w: &mut Win) {
    let dim = Dim::of(w.map.as_ref().map_or("", |m| m.dim.id.as_str()));
    switch(ui, &mut w.layers.spawn, Sign::Spawn(spawn::ALWAYS), &t!("spawn_view-layer"), None, None).tip(t!("spawn_view-layer.tip"));
    if !w.layers.spawn {
        return;
    }
    // Who has the world open now, and saves it: the game, or its server.
    let open = match w.server {
        Some(_) => w.live.open.then(|| t!("spawn_view-game-open.server")),
        None => w.live.game.then(|| t!("spawn_view-game-open")),
    };
    // Where the layer is not drawn: the map too far, or fair play's cut.
    let hidden = w.map.as_ref().filter(|_| !super::view3d::ready(w)).map_or(0, |m| if fair_cut(w, m) { 2 } else if m.view.scale < CLOSE { 1 } else { 0 });
    let s = seen(w);
    let count = |k: usize| s.counts.map(|c| c[k]);
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        ui.vertical(|ui| {
            match dim {
                Dim::Over | Dim::Other => {
                    legend(ui, Sign::Spawn(spawn::ALWAYS), &t!("spawn_view-always"), count(0));
                    switch(ui, &mut w.layers.spawn_night, Sign::Spawn(spawn::NIGHT), &t!("spawn_view-night"), count(1), None).tip(t!("spawn_view-night.tip"));
                }
                Dim::Nether => legend(ui, Sign::Spawn(spawn::ALWAYS), &t!("spawn_view-nether"), count(0)),
                Dim::End => legend(ui, Sign::Spawn(spawn::ALWAYS), &t!("spawn_view-end"), count(0)),
            }
            words(ui, dim, &s, open, hidden);
        });
    });
}

/// What the layer cannot know, and what the world is like.
fn words(ui: &mut egui::Ui, dim: Dim, s: &Seen, open: Option<String>, hidden: u8) {
    let weak = |r: egui::RichText| r.weak();
    let line = |ui: &mut egui::Ui, text: String| {
        crate::ui::term::text(ui, &text, weak);
    };
    match hidden {
        1 => line(ui, t!("spawn_view-closer")),
        2 => line(ui, t!("spawn_view-fair-cut")),
        _ => {}
    }
    match dim {
        Dim::Nether => line(ui, t!("spawn_view-nether-words")),
        Dim::Other => line(ui, t!("spawn_view-unknown-dim")),
        _ => {}
    }
    if let Some(f) = &s.facts {
        if f.peaceful {
            line(ui, t!("spawn_view-peaceful"));
        } else if f.off {
            line(ui, t!("spawn_view-off"));
        }
        if f.old() {
            line(ui, t!("spawn_view-old"));
        }
        if let Some(at) = f.saved {
            let ago = crate::time::now().saturating_sub(at) / 60;
            line(ui, match ago {
                0..60 => t!("spawn_view-saved-minutes", n = ago),
                60..2880 => t!("spawn_view-saved-hours", n = ago / 60),
                _ => t!("spawn_view-saved-days", n = ago / 1440),
            });
        }
    }
    if let Some(text) = open {
        line(ui, text);
    }
    if s.unlit > 0 {
        line(ui, t!("spawn_view-unlit", n = s.unlit));
    }
    line(ui, t!("spawn_view-why"));
}

/// A kind's sign: a little square of the floor as the layer draws it.
pub(super) fn sign(p: &egui::Painter, at: Pos2, kind: u16) {
    let (fill, edge) = if kind == spawn::ALWAYS { (ALWAYS, ALWAYS_EDGE) } else { (NIGHT, NIGHT_EDGE) };
    p.rect(Rect::from_center_size(at, vec2(13.0, 13.0)), 2.0, fill, Stroke::new(2.0, edge), egui::StrokeKind::Inside);
}

/// The words for a cell's kind under the pointer: «монстры: всегда»; none where there are none.
pub(super) fn told(dim: Dim, kind: u16) -> Option<String> {
    match (dim, kind) {
        (_, 0) => None,
        (Dim::Nether, _) => Some(t!("spawn_view-here-nether")),
        (Dim::End, _) => Some(t!("spawn_view-here-end")),
        (_, spawn::NIGHT) => Some(t!("spawn_view-here-night")),
        _ => Some(t!("spawn_view-here-always")),
    }
}

// ---------- on the map up close ----------

/// From how many points a block the map shows the layer: smaller, its cells are only noise.
pub(super) const CLOSE: f64 = 8.0;

/// No more chunks are kept: the map has been far and wide (256 bytes each).
const MOST: usize = 20_000;

/// What the map knows of the layer, of a dimension at a cut: each chunk read, the kind at each column's floor (None: the
/// game has not lit it); the chunks asked for; the world's facts; what is in sight; what to read next.
#[derive(Default)]
pub(super) struct Tops {
    key: Option<(PathBuf, Option<i32>, Option<i32>)>, // the dimension, its cut and how deep the map looks under it
    chunks: HashMap<(i32, i32), Option<[u8; 256]>>,
    asked: HashSet<(i32, i32)>,
    busy: bool,
    facts: Option<Facts>,
    counts: [usize; 2],
    unlit: usize,
    pub(super) ask: Option<Ask>,
}

/// To read in the background: the chunks of a square not known yet.
pub(super) struct Ask {
    key: (PathBuf, Option<i32>, Option<i32>),
    world: PathBuf,
    dim_id: String,
    square: Square,
    known: HashSet<(i32, i32)>,
}

/// Read.
pub(crate) struct Made {
    key: (PathBuf, Option<i32>, Option<i32>),
    chunks: Vec<solid::SpawnTop>,
    facts: Facts,
}

impl Ask {
    pub(super) fn make(self, colors: &Colors) -> Made {
        let facts = Facts::read(&self.world);
        let rules = spawn::Rules::of(&facts, &self.dim_id);
        let (game, mods) = colors.jars();
        let mut pictures = Pictures::new(game, mods);
        let known = self.known;
        let chunks = solid::spawn_tops(&self.key.0, self.square, (self.key.1, self.key.2), &rules, (colors, &mut pictures), &|c| known.contains(&c));
        Made { key: self.key, chunks, facts }
    }
}

/// The chunks in sight, from the map's corner to corner.
fn in_sight(v: super::View, rect: Rect) -> (i32, i32, i32, i32) {
    let (x0, z0) = to_block(v, rect, rect.left_top());
    let (x1, z1) = to_block(v, rect, rect.right_bottom());
    ((x0.floor() as i32) >> 4, (z0.floor() as i32) >> 4, (x1.floor() as i32) >> 4, (z1.floor() as i32) >> 4)
}

/// The chunks in sight not asked for yet are read: one ask at a time.
fn want(w: &mut Win, rect: Rect) {
    let Some(map) = w.map.as_ref() else { return };
    let key = (map.dim.dir.clone(), map.slice, map.depth);
    let t = &mut w.spawn_tops;
    if t.key.as_ref() != Some(&key) || t.chunks.len() > MOST {
        *t = Tops { key: Some(key.clone()), ..Default::default() };
    }
    if t.busy {
        return;
    }
    let (cx0, cz0, cx1, cz1) = in_sight(map.view, rect);
    if (cz0..=cz1).all(|z| (cx0..=cx1).all(|x| t.asked.contains(&(x, z)))) {
        return;
    }
    let n = (cx1 - cx0).max(cz1 - cz0) + 1;
    t.asked.extend((cz0..cz0 + n).flat_map(|z| (cx0..cx0 + n).map(move |x| (x, z))));
    t.busy = true;
    t.ask = Some(Ask { key, world: w.dir.clone(), dim_id: map.dim.id.clone(), square: Square { x0: cx0, z0: cz0, n }, known: t.chunks.keys().copied().collect() });
}

/// Read: kept, if the map still shows that dimension at that cut.
pub(super) fn arrived(w: &mut Win, made: Made) {
    let t = &mut w.spawn_tops;
    if t.key.as_ref() == Some(&made.key) {
        t.busy = false;
        t.chunks.extend(made.chunks);
        t.facts = Some(made.facts);
    }
}

/// The game wrote these chunks of the map's dimension: read again when seen.
pub(super) fn written(t: &mut Tops, chunks: &[(i32, i32)]) {
    for c in chunks {
        t.chunks.remove(c);
        t.asked.remove(c);
    }
}

/// Fair play with a cut the player chose (the Nether's own is fair play's): it would show caves players have not seen.
fn fair_cut(w: &Win, m: &super::Map) -> bool {
    w.fair.on && m.slice.is_some() && Dim::of(&m.dim.id) != Dim::Nether
}

/// The layer on the map near enough (`CLOSE`), where the 3D view is not over it: a cell a block, filled as in 3D, with a
/// border where the next one is of another kind. In fair play not under a cut of one's own (`fair_cut`), not in the fog.
pub(super) fn draw(p: &egui::Painter, w: &mut Win, rect: Rect) {
    let Some(map) = w.map.as_ref() else { return };
    if !w.layers.spawn || map.view.scale < CLOSE || super::view3d::ready(w) || fair_cut(w, map) {
        return;
    }
    want(w, rect);
    let Some(map) = w.map.as_ref() else { return };
    let (t, v, night) = (&mut w.spawn_tops, map.view, w.layers.spawn_night);
    let fog = w.fair.on.then(|| map.fair.near.as_ref().unwrap_or(&super::fair::UNKNOWN));
    let (cx0, cz0, cx1, cz1) = in_sight(v, rect);
    let shown = |k: u8| if k as u16 == spawn::NIGHT && !night { 0 } else { k };
    let chunks = &t.chunks;
    // A block's kind as drawn; None where it is not known (no border there).
    let kind = |x: i32, z: i32| match chunks.get(&(x >> 4, z >> 4)) {
        Some(Some(k)) if !fog.is_some_and(|f| f.fogged((x >> 4, z >> 4))) => Some(shown(k[((z & 15) * 16 + (x & 15)) as usize])),
        _ => None,
    };
    let at = |x: i32, z: i32| to_screen(v, rect, x as f64, z as f64);
    let fill = |k: u8| if k as u16 == spawn::ALWAYS { ALWAYS.gamma_multiply(0.42) } else { NIGHT.gamma_multiply(0.4) };
    let edge = |k: u8| if k as u16 == spawn::ALWAYS { ALWAYS_EDGE } else { NIGHT_EDGE };
    let band = (v.scale as f32 * 0.12).max(1.0);
    let (mut mesh, mut counts, mut unlit) = (egui::Mesh::default(), [0; 2], 0);
    for cz in cz0..=cz1 {
        for cx in cx0..=cx1 {
            if fog.is_some_and(|f| f.fogged((cx, cz))) {
                continue;
            }
            let Some(found) = chunks.get(&(cx, cz)) else { continue };
            let Some(found) = found else {
                unlit += 1;
                continue;
            };
            for &k in found.iter().filter(|&&k| k != 0) {
                counts[(k as u16 == spawn::NIGHT) as usize] += 1;
            }
            for z in cz * 16..cz * 16 + 16 {
                // Along a row the same kind is one rectangle.
                let mut x = cx * 16;
                while x < cx * 16 + 16 {
                    let k = kind(x, z).unwrap_or(0);
                    let mut end = x + 1;
                    while end < cx * 16 + 16 && kind(end, z) == Some(k) {
                        end += 1;
                    }
                    if k != 0 {
                        mesh.add_colored_rect(Rect::from_min_max(at(x, z), at(end, z + 1)), fill(k));
                    }
                    x = end;
                }
                for x in cx * 16..cx * 16 + 16 {
                    let k = kind(x, z).unwrap_or(0);
                    if k == 0 {
                        continue;
                    }
                    let r = Rect::from_min_max(at(x, z), at(x + 1, z + 1));
                    for (dx, dz, side) in [(-1, 0, Rect::from_min_max(r.min, pos2(r.min.x + band, r.max.y))), (1, 0, Rect::from_min_max(pos2(r.max.x - band, r.min.y), r.max)), (0, -1, Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + band))), (0, 1, Rect::from_min_max(pos2(r.min.x, r.max.y - band), r.max))] {
                        if kind(x + dx, z + dz).is_some_and(|n| n != k) {
                            mesh.add_colored_rect(side, edge(k));
                        }
                    }
                }
            }
        }
    }
    (t.counts, t.unlit) = (counts, unlit);
    p.add(egui::Shape::mesh(mesh));
}
