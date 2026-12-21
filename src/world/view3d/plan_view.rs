//! «Где строить портал» in the 3D view: what the map shows of it (`world/portal_view.rs`, `Sight`), among the blocks —
//! the square where the game looks for a portal as see-through walls in stripes, the point it looks around as a thin
//! column, the portals to be built as frames of obsidian round a purple opening (`os/ghost.rs`), and words over the
//! portals: where the game leads, what will be broken, what is new. With «Дорога через Незер»: the road between the
//! places' Nether portals, a light-blue strip at their floors (faint where the rock hides it), and the places' signs.
//! The card is the map's; clicks are `signs.rs`'.

use super::{Win, on_screen};
use crate::os::Ghost;
use crate::world::portal::{Axis, Opening};
use crate::world::portal_view;
use crate::world::put_view::{self, Put};
use crate::world::route_view;
use eframe::egui::{self, Color32, Rect, vec2};

const WALL: [f32; 4] = [0.75, 0.45, 1.0, 0.24];
const COLUMN: [f32; 4] = [1.0, 1.0, 1.0, 0.55];
const OBSIDIAN: [f32; 4] = [0.10, 0.06, 0.18, 0.7];
const OPENING: [f32; 4] = [0.62, 0.30, 0.98, 0.45];
/// The road (`route_view::ROAD`), nearly solid.
const ROAD: [f32; 4] = [90.0 / 255.0, 200.0 / 255.0, 250.0 / 255.0, 0.85];
/// How thick the road's strip is, and how high over the portals' floors it goes: one walks through it.
const STRIP: f32 = 0.32;
const OVER: f32 = 1.0;
/// The road's pieces: half a block along it, at most so many (a longer road in longer pieces).
const PIECE: f64 = 0.5;
const PIECES: usize = 1024;

/// The boxes the card draws among the blocks, in the view's blocks; none when the planner is closed.
pub(super) fn ghosts(w: &Win) -> Vec<Ghost> {
    if !portal_view::planning(w) {
        return Vec::new();
    }
    let Some(s) = w.solid.open.as_ref().and_then(|o| o.shape.as_ref()) else { return Vec::new() };
    let Some(sight) = portal_view::sight(w) else { return Vec::new() };
    let (o, size) = (s.origin, s.size);
    let (y0, y1) = (0.0, size[1] as f32);
    let mut out = Vec::new();
    for q in &sight.squares {
        let a = q.to.square(q.reach);
        out.push(Ghost { lo: [a.lo[0] as f32 - o[0], y0, a.lo[1] as f32 - o[2]], hi: [a.hi[0] as f32 + 1.0 - o[0], y1, a.hi[1] as f32 + 1.0 - o[2]], color: WALL, walls: true, through: false });
        let m = portal_view::middle_of(&q.to);
        let (x, z) = (m[0] as f32 - o[0], m[1] as f32 - o[2]);
        out.push(Ghost { lo: [x - 0.12, y0, z - 0.12], hi: [x + 0.12, y1, z + 0.12], color: COLUMN, walls: false, through: false });
    }
    let frames = sight.owns.iter().copied().chain(sight.places.iter().filter(|p| !p.1).map(|p| p.0));
    for f in frames {
        frame(&mut out, &f, o);
    }
    // The road in the Nether (in the Overworld it is only to compare: the map's dashed line).
    if let Some(l) = sight.road.as_ref().filter(|l| !l.compare) {
        road(&mut out, [l.from[0], l.heights[0], l.from[1]], [l.to[0], l.heights[1], l.to[1]], o);
    }
    out
}

/// The road from `a` to `b` (where one stands in the portals: x, the floor, z): a thin strip over the floors, in pieces
/// half a block long, so it stays thin on a slant.
fn road(out: &mut Vec<Ghost>, a: [f64; 3], b: [f64; 3], o: [f32; 3]) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let n = ((d[0].abs().max(d[2].abs()) / PIECE).ceil() as usize).clamp(1, PIECES);
    let at = |t: f64| -> [f32; 3] { std::array::from_fn(|k| (a[k] + d[k] * t) as f32 - o[k] + if k == 1 { OVER } else { 0.0 }) };
    for i in 0..n {
        let (p, q) = (at(i as f64 / n as f64), at((i + 1) as f64 / n as f64));
        let lo = std::array::from_fn(|k| p[k].min(q[k]) - STRIP / 2.0);
        let hi = std::array::from_fn(|k| p[k].max(q[k]) + STRIP / 2.0);
        out.push(Ghost { lo, hi, color: ROAD, walls: false, through: true });
    }
}

/// A portal to be built: its frame of obsidian (4 × 5 for a 2 × 3 opening), its opening.
fn frame(out: &mut Vec<Ghost>, f: &Opening, o: [f32; 3]) {
    let a = f.axis.along();
    let c = if f.axis == Axis::X { 2 } else { 0 };
    let corner = |lo: [i32; 3], hi: [i32; 3]| {
        let mut l = [0.0; 3];
        let mut h = [0.0; 3];
        for k in 0..3 {
            (l[k], h[k]) = (lo[k] as f32 - o[k], hi[k] as f32 + 1.0 - o[k]);
        }
        (l, h)
    };
    let (mut lo, mut hi) = (f.lo, f.hi);
    lo[a] -= 1;
    hi[a] += 1;
    lo[1] -= 1;
    hi[1] += 1;
    let (l, h) = corner(lo, hi);
    let (il, ih) = corner(f.lo, f.hi);
    let mut part = |from: [f32; 3], to: [f32; 3], color| out.push(Ghost { lo: from, hi: to, color, walls: false, through: false });
    // Bottom and top rows, then the sides between them.
    let set = |mut v: [f32; 3], k: usize, x: f32| {
        v[k] = x;
        v
    };
    part(l, set(h, 1, il[1]), OBSIDIAN);
    part(set(l, 1, ih[1]), h, OBSIDIAN);
    part(set(l, 1, il[1]), set(set(h, 1, ih[1]), a, il[a]), OBSIDIAN);
    part(set(set(l, 1, il[1]), a, ih[a]), set(h, 1, ih[1]), OBSIDIAN);
    // A little thinner than a block across: the frame's faces stay over it.
    let mut inner = (il, ih);
    inner.0[c] += 0.3;
    inner.1[c] -= 0.3;
    part(inner.0, inner.1, OPENING);
}

/// Words over the portals in sight: where the game leads, what will be broken, the new ones; the road's places, their
/// signs, and the road's words at its middle.
pub(super) fn over_view(ui: &egui::Ui, w: &Win, rect: Rect, matrix: Option<[f32; 16]>) {
    if !portal_view::planning(w) {
        return;
    }
    let (Some(matrix), Some(origin)) = (matrix, w.solid.open.as_ref().and_then(|o| o.shape.as_ref()).map(|s| s.origin)) else { return };
    let painter = ui.painter().with_clip_rect(rect);
    // «Поставь …»: what a click puts, over the block pointed at, on a dashed stem: a point's sign, else a portal's diamond.
    if let Some(put) = put_view::putting(w).filter(|_| put_view::puts_here(w))
        && let Some(at) = w.solid.open.as_ref().and_then(|o| o.point.as_ref()).map(|p| p.at)
    {
        let top = [at[0] as f32 + 0.5, at[1] as f32 + 1.0, at[2] as f32 + 0.5];
        if let (Some((a, _)), Some((b, _))) = (on_screen(&matrix, origin, rect, top), on_screen(&matrix, origin, rect, [top[0], top[1] + 2.5, top[2]])) {
            painter.line_segment([a, b], egui::Stroke::new(4.0, Color32::from_black_alpha(190)));
            painter.extend(egui::Shape::dashed_line(&[a, b], egui::Stroke::new(2.0, Color32::WHITE), 5.0, 4.0));
            match put {
                Put::Point(k) => route_view::badge(&painter, b, k + 1, false),
                _ => crate::world::layers::gem(&painter, b, 7.0, portal_view::COLOR),
            }
            route_view::dashed_ring(&painter, b, 15.0);
        }
    }
    let Some(sight) = portal_view::sight(w) else { return };
    let over = |o: &Opening| {
        let mut p: [f32; 3] = std::array::from_fn(|k| (o.lo[k] + o.hi[k] + 1) as f32 / 2.0);
        p[1] = o.hi[1] as f32 + 2.6;
        on_screen(&matrix, origin, rect, p).map(|c| c.0)
    };
    let plate = |at: egui::Pos2, text: String| {
        let galley = painter.layout_no_wrap(text, egui::FontId::proportional(13.0), Color32::WHITE);
        let r = Rect::from_center_size(at, galley.size() + vec2(10.0, 4.0));
        painter.rect_filled(r, 4.0, Color32::from_black_alpha(190));
        painter.galley(r.center() - galley.size() / 2.0, galley, Color32::WHITE);
        r
    };
    let mut words: Vec<(Opening, String)> = Vec::new();
    for (o, _) in &sight.taken {
        words.push((*o, t!("world_portal-taken")));
    }
    for o in &sight.gone {
        words.push((*o, t!("world_portal-mine")));
    }
    for &(o, built) in &sight.places {
        words.push((o, if built { t!("world_portal-mine-place") } else { t!("world_portal-mine-new") }));
    }
    for o in &sight.owns {
        words.push((*o, t!("world_portal-mine-new")));
    }
    // The road's places: a sign and a word over each, above the rest.
    let signs: Vec<Opening> = sight.badges.iter().map(|b| b.1).collect();
    for (o, text) in words.into_iter().filter(|(o, _)| !signs.contains(o)) {
        if let Some(p) = over(&o) {
            plate(p, text);
        }
    }
    for &(k, o, chosen) in &sight.badges {
        if let Some(p) = over(&o) {
            let r = plate(p + vec2(14.0, 0.0), t!("world_portal-route-end", n = k + 1));
            route_view::badge(&painter, r.left_center() - vec2(14.0, 0.0), k + 1, chosen);
        }
    }
    if let Some(l) = sight.road.as_ref().filter(|l| !l.compare) {
        let mid = [((l.from[0] + l.to[0]) / 2.0) as f32, ((l.heights[0] + l.heights[1]) / 2.0) as f32 + 3.0, ((l.from[1] + l.to[1]) / 2.0) as f32];
        if let Some((p, _)) = on_screen(&matrix, origin, rect, mid) {
            plate(p, l.words.clone());
        }
    }
}
