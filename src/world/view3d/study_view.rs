//! «Изучить» over the 3D view (`study.rs` counts): the ruler's two points and the line between them, the frame with a
//! handle on each side, and the card at the right — the ruler's numbers, or the frame's size and its tabs «Блоки»,
//! «Вещи», «Руда», «Ферма». A point is set by a click on a block (in flight, where the cross is) or Enter; the right
//! button and the signs work as always. With «Руда» only the ore is shown inside the frame (`os::View3d::clip`).

use super::study::{self, Found, Frame};
use super::{Win, on_screen};
use crate::ui::{Roomy, Tip};
use crate::ui::icons::Icon;
use crate::world::{item_name, map};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// A handle's and a point's size (points); the frame's line.
const HANDLE: f32 = 9.0;
const LINE: f32 = 2.0;
/// The card's width.
const WIDE: f32 = 330.0;
/// An icon in a list (points).
const ICON: f32 = 20.0;

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Blocks,
    Things,
    Ore,
    Farm,
}

/// What the card's inside is made of: the frame, the ore, the box, the card's scene.
type Made = (Frame, Option<String>, [i32; 3], (usize, usize));

/// What «Изучить» has: on or off, the ruler or the frame, their points, what the frame holds.
#[derive(Default)]
pub(in crate::world) struct Study {
    pub(super) on: bool,
    ruler: bool,                   // the ruler is shown, not the frame
    points: [Option<[i32; 3]>; 2], // the ruler's
    corner: Option<[i32; 3]>,      // the frame's first corner, till the second
    frame: Option<Frame>,
    edge: bool, // the frame was made smaller: there are no blocks of the land past the square
    dim: Option<PathBuf>, // of which dimension the points and the frame are
    tab: Tab,
    sides: bool, // «Стороны» open
    found: Option<(Found, Option<egui::TextureHandle>)>,
    busy: bool,
    pub(in crate::world) ask: Option<study::Ask>,
    ore: Option<String>,  // the one ore shown alone
    item: Option<String>, // the thing whose containers are lit
    said: String,         // what a screen reader is told
    pulled: f32,          // how far a handle is pulled, blocks, not yet a whole one
    copied: Option<f64>,  // when something was copied
    made: Option<Made>, // what the card's inside is made of: the frame, the ore, the box, the card's scene
    shown: HashSet<[i32; 3]>, // the ore blocks shown alone in the frame (the world's blocks): pointing stops at them only
    deepened: bool,           // closed while the square is made deep for it: made anew without
}

impl Study {
    /// The points and the frame are of one dimension: in another (the plate of dimensions, 3D opened again elsewhere)
    /// they go, with all that was read of them.
    fn follow(&mut self, dim: &Path) {
        if self.dim.as_deref() == Some(dim) {
            return;
        }
        self.dim = Some(dim.to_path_buf());
        (self.points, self.corner, self.frame, self.edge, self.found) = ([None, None], None, None, false, None);
        (self.ore, self.item, self.made, self.pulled, self.said) = (None, None, None, 0.0, String::new());
    }
}

/// Follows the dimension the map and the view show.
fn follow(w: &mut Win) {
    if let Some(m) = w.map.as_ref() {
        w.solid.study.follow(&m.dim.dir);
    }
}

/// Switched on or off.
pub(in crate::world) fn toggle(w: &mut Win) {
    if !close(w) {
        w.solid.study.on = true;
        // The card lies where the panels do.
        (w.solid.panel, w.panel) = (false, false);
    }
}

/// Its square among the view's buttons, ringed while it is on: whether it was clicked. Named «Изучить» for a screen
/// reader, what it does said after, pressed while on.
pub(super) fn square(ui: &mut egui::Ui, on: bool) -> bool {
    let tip = t!("study_view-name.tip");
    let b = map::square(ui, Some(Icon::Ruler), "", &tip);
    crate::ui::name_for_reader(&b, || t!("study_view-name"));
    b.ctx.accesskit_node_builder(b.id, |n| n.set_description(tip.as_str()));
    super::plates::ringed(ui, &b, on);
    b.clicked()
}

/// Esc: off, if it is on.
pub(super) fn close(w: &mut Win) -> bool {
    let s = &mut w.solid.study;
    s.ore = None;
    let was = std::mem::replace(&mut s.on, false);
    s.deepened |= was;
    was
}

/// Whether the square is to be made anew, lighter: «Изучить» was closed and the square is still deep (`deep`) only for
/// it. Asked till it is made so.
pub(super) fn lighter(s: &mut Study, deep: bool) -> bool {
    s.deepened &= deep && !s.on;
    s.deepened
}

/// The line at the bottom while it is on: what a click does now.
pub(super) fn hint(w: &Win) -> String {
    let s = &w.solid.study;
    let flying = w.solid.open.as_ref().is_some_and(|o| o.fly.is_some());
    let step = if s.ruler {
        if s.points[0].is_some() && s.points[1].is_none() { "second" } else { "first" }
    } else if s.corner.is_some() {
        "second"
    } else {
        "first"
    };
    t!("study_view-hint", what = if s.ruler { "ruler" } else { "frame" }, step = step, mode = if flying { "fly" } else { "orbit" })
}

/// The box of the land shown, in the world's blocks, and the world's bottom there while the box's lies a little under
/// the land (`solid::UNDER`) rather than at the world's: so only till it is made anew deep for «Изучить».
fn room(w: &Win) -> Option<(Frame, Option<i32>)> {
    let o = w.solid.open.as_ref()?;
    let s = o.shape.as_ref()?;
    let lo = s.origin.map(|v| v as i32);
    Some((Frame { lo, hi: [0, 1, 2].map(|k| lo[k] + s.size[k] as i32 - 1) }, (!o.what.deep && !o.what.roofed).then_some(s.bottom)))
}

/// A frame kept on the blocks of the box, and whether it was cut. Not at a bottom that is about to go deeper, but no
/// deeper than the world goes.
fn fit(f: Frame, room: Option<(Frame, Option<i32>)>) -> (Frame, bool) {
    let Some((mut r, shallow)) = room else { return (f, false) };
    if let Some(bottom) = shallow {
        r.lo[1] = r.lo[1].min(f.lo[1]).max(bottom);
    }
    f.within(r)
}

/// A point set by a click or Enter on block `at`.
pub(super) fn place(w: &mut Win, at: [i32; 3]) {
    follow(w);
    let room = room(w);
    let s = &mut w.solid.study;
    let xyz = |p: [i32; 3]| t!("study_view-said-point", x = p[0], y = p[1], z = p[2]);
    if s.ruler {
        // A third point starts a new ruler.
        s.points = match s.points {
            [Some(a), None] => [Some(a), Some(at)],
            _ => [Some(at), None],
        };
        s.said = xyz(at);
        return;
    }
    match s.corner.take() {
        None if s.frame.is_some() => {} // a click past the handles keeps the frame
        None => {
            s.corner = Some(at);
            s.said = xyz(at);
        }
        Some(c) => {
            let (f, edge) = fit(Frame::of(c, at), room);
            set_frame(s, f, edge);
        }
    }
}

fn set_frame(s: &mut Study, f: Frame, edge: bool) {
    let [x, y, z] = f.size();
    s.said = t!("study_view-said-frame", x = x, y = y, z = z);
    s.frame = Some(f);
    s.edge = edge;
    s.item = None;
}

/// The frame read, if it still is that frame; else it is read anew.
pub(in crate::world) fn arrived(w: &mut Win, ctx: &egui::Context, mut found: Found) {
    let s = &mut w.solid.study;
    s.busy = false;
    if s.frame != Some(found.frame) || s.dim.as_ref() != Some(&found.dim) {
        return;
    }
    let texture = found.image.take().map(|i| ctx.load_texture("world-study", i, egui::TextureOptions::LINEAR));
    // A tab with nothing to show any more: back to the blocks.
    let keep = match s.tab {
        Tab::Blocks => true,
        Tab::Things => !found.holders.is_empty(),
        Tab::Ore => !found.ores.is_empty(),
        Tab::Farm => true,
    };
    if !keep {
        s.tab = Tab::Blocks;
    }
    s.ore = s.ore.take().filter(|id| found.ores.iter().any(|o| &o.id == id));
    s.found = Some((found, texture));
}

/// The frame to read, when it is new and nothing is being read.
fn ask(w: &mut Win) {
    let dim = w.map.as_ref().map(|m| m.dim.dir.clone());
    let s = &mut w.solid.study;
    let (Some(frame), Some(dim)) = (s.frame, dim) else { return };
    if s.busy || s.found.as_ref().is_some_and(|f| f.0.frame == frame) {
        return;
    }
    s.busy = true;
    s.ask = Some(study::Ask { dim, frame });
}

/// The frame whose blocks are hidden but the ore: with «Руда», once the ore is read.
fn ore_view(s: &Study) -> Option<Frame> {
    s.frame.filter(|_| s.on && !s.ruler && s.tab == Tab::Ore && s.found.as_ref().is_some_and(|(f, _)| f.frame == s.frame.unwrap_or(f.frame)))
}

/// What pointing goes through: the blocks hidden in the frame (not the ore shown), in the world's blocks. One cannot
/// point at what one does not see.
pub(super) fn hidden(s: &Study) -> Option<impl Fn([i32; 3]) -> bool + '_> {
    let f = ore_view(s)?;
    Some(move |b: [i32; 3]| f.has(b) && !s.shown.contains(&b))
}

/// The blocks the card hides in the frame and shows apart (`os::View3d::clip`): in the box's blocks, from its lowest
/// corner to past its highest.
pub(super) fn clip(w: &Win, origin: [f32; 3]) -> Option<[[f32; 3]; 2]> {
    let f = ore_view(&w.solid.study)?;
    Some([[0, 1, 2].map(|k| f.lo[k] as f32 - origin[k]), [0, 1, 2].map(|k| (f.hi[k] + 1) as f32 - origin[k])])
}

/// The frame's inside to make anew for the card (`Room::inside`): the frame and the ore blocks shown in it, in the box's
/// blocks. None while what was made last is still right (the same frame, ore, box and card).
pub(super) fn inside_wanted(w: &mut Win, origin: [f32; 3], card: (usize, usize)) -> Option<(Frame, Vec<[i32; 3]>)> {
    clip(w, origin)?;
    let o = origin.map(|v| v as i32);
    let s = &mut w.solid.study;
    let (found, _) = s.found.as_ref()?;
    let key = (found.frame, s.ore.clone(), o, card);
    if s.made.as_ref() == Some(&key) {
        return None;
    }
    s.made = Some(key);
    let one = s.ore.as_ref().map(|id| found.ores.iter().position(|o| &o.id == id).map_or(u16::MAX, |k| k as u16));
    s.shown = found.ore_at.iter().filter(|(_, k)| one.is_none_or(|o| o == *k)).map(|(p, _)| *p).collect();
    let cells = s.shown.iter().map(|p| [0, 1, 2].map(|k| p[k] - o[k])).collect();
    Some((Frame { lo: [0, 1, 2].map(|k| found.frame.lo[k] - o[k]), hi: [0, 1, 2].map(|k| found.frame.hi[k] - o[k]) }, cells))
}

/// Over the view: the points, the ruler's line, the frame and its handles.
pub(super) fn over_view(ui: &mut egui::Ui, w: &mut Win, rect: Rect, matrix: Option<[f32; 16]>) {
    follow(w);
    if !w.solid.study.on {
        return;
    }
    ask(w);
    let (Some(matrix), Some(origin)) = (matrix, w.solid.open.as_ref().and_then(|o| o.shape.as_ref()).map(|s| s.origin)) else { return };
    let painter = ui.painter().with_clip_rect(rect);
    let at = |v: [f32; 3]| on_screen(&matrix, origin, rect, v).map(|c| c.0);
    let middle = |p: [i32; 3]| p.map(|v| v as f32 + 0.5);
    let s = &w.solid.study;
    if s.ruler {
        let ends = s.points.map(|p| p.and_then(|p| at(middle(p))));
        if let [Some(a), Some(b)] = ends {
            line(&painter, a, b, Color32::WHITE);
            if let [Some(p), Some(q)] = s.points {
                let (whole, tenth) = crate::ui::tenths(study::apart(p, q).2);
                label(&painter, a + (b - a) / 2.0, &t!("study_view-straight-short", whole = whole, tenth = tenth));
            }
        }
        for (k, (e, c)) in ends.iter().zip([crate::ui::ACCENT, *crate::ui::ORANGE]).enumerate() {
            if let Some(e) = e {
                dot(&painter, *e, c);
                label(&painter, *e + vec2(0.0, 18.0), &(k + 1).to_string());
            }
        }
        return;
    }
    if let Some(c) = s.corner {
        edges(&painter, &at, Frame { lo: c, hi: c }, crate::ui::ACCENT);
    }
    let Some(f) = s.frame else { return };
    let lit = s.item.clone();
    edges(&painter, &at, f, crate::ui::ACCENT);
    // The containers holding the thing chosen: framed, with how many over them.
    if let (Some(item), Some((found, _))) = (lit, s.found.as_ref()) {
        for h in found.holders.iter() {
            let Some(n) = h.items.iter().find(|i| i.0 == item).map(|i| i.1) else { continue };
            edges(&painter, &at, Frame { lo: h.at, hi: h.at }, Color32::from_rgb(0xF5, 0xC2, 0x4B));
            if let Some(p) = at([h.at[0] as f32 + 0.5, h.at[1] as f32 + 1.3, h.at[2] as f32 + 0.5]) {
                label(&painter, p, &n.to_string());
            }
        }
    }
    handles(ui, w, rect, &matrix, origin);
}

/// The frame's twelve edges, dark under light.
fn edges(painter: &egui::Painter, at: &dyn Fn([f32; 3]) -> Option<Pos2>, f: Frame, color: Color32) {
    let (lo, hi) = (f.lo.map(|v| v as f32), f.hi.map(|v| v as f32 + 1.0));
    let corner = |i: usize| at([if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }]);
    for (i, j) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
        if let (Some(a), Some(b)) = (corner(i), corner(j)) {
            line(painter, a, b, color);
        }
    }
}

fn line(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
    painter.line_segment([a, b], Stroke::new(LINE + 2.0, Color32::from_black_alpha(150)));
    painter.line_segment([a, b], Stroke::new(LINE, color));
}

fn dot(painter: &egui::Painter, p: Pos2, color: Color32) {
    painter.circle(p, HANDLE / 2.0 + 1.0, color, Stroke::new(2.0, Color32::from_black_alpha(170)));
}

/// Words on a dark ground over the land.
fn label(painter: &egui::Painter, p: Pos2, text: &str) {
    let galley = painter.layout_no_wrap(text.to_string(), egui::FontId::proportional(13.0), Color32::WHITE);
    let r = Rect::from_center_size(p, galley.size() + vec2(10.0, 4.0));
    painter.rect_filled(r, 4.0, Color32::from_black_alpha(190));
    painter.galley(r.center() - galley.size() / 2.0, galley, Color32::WHITE);
}

/// A handle in the middle of each side: pulled, the side moves along its axis, by whole blocks, within the box.
fn handles(ui: &mut egui::Ui, w: &mut Win, rect: Rect, matrix: &[f32; 16], origin: [f32; 3]) {
    let Some(f) = w.solid.study.frame else { return };
    let room = room(w);
    let painter = ui.painter().with_clip_rect(rect);
    let mid = [0, 1, 2].map(|k| (f.lo[k] as f32 + f.hi[k] as f32 + 1.0) / 2.0);
    for side in 0..6 {
        let (axis, high) = (side / 2, side % 2 == 1);
        let mut c = mid;
        c[axis] = if high { f.hi[axis] as f32 + 1.0 } else { f.lo[axis] as f32 };
        let mut one = c;
        one[axis] += 1.0;
        let (Some((p, _)), Some((q, _))) = (on_screen(matrix, origin, rect, c), on_screen(matrix, origin, rect, one)) else { continue };
        if !rect.contains(p) {
            continue;
        }
        let id = egui::Id::unique(("world-study-handle", side));
        let r = ui.interact(Rect::from_center_size(p, vec2(HANDLE * 2.2, HANDLE * 2.2)), id, Sense::drag());
        let name = [t!("study_view-west"), t!("study_view-east"), t!("study_view-bottom"), t!("study_view-top"), t!("study_view-north"), t!("study_view-south")][[2, 3, 0, 1, 4, 5][side]].clone();
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t!("study_view-handle", side = name.clone())));
        let hot = r.hovered() || r.dragged();
        painter.circle(p, if hot { HANDLE * 0.75 } else { HANDLE / 2.0 + 1.0 }, Color32::WHITE, Stroke::new(2.5, crate::ui::ACCENT));
        if hot {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if r.dragged() {
            let along = q - p;
            let len = along.length_sq().max(1.0);
            let s = &mut w.solid.study;
            s.pulled += r.drag_delta().dot(along) / len;
            let step = s.pulled.trunc() as i32;
            if step != 0 {
                s.pulled -= step as f32;
                let mut g = f;
                if high {
                    g.hi[axis] = (g.hi[axis] + step).max(g.lo[axis]);
                } else {
                    g.lo[axis] = (g.lo[axis] + step).min(g.hi[axis]);
                }
                let (g, edge) = fit(g, room);
                set_frame(s, g, edge);
            }
        }
        if r.drag_stopped() {
            w.solid.study.pulled = 0.0;
        }
    }
}

/// The card at the right of the view, under its plates there: right of `right`, over `bottom`.
pub(super) fn card(ui: &mut egui::Ui, w: &mut Win, area: Rect, right: f32, bottom: f32) {
    follow(w);
    if !w.solid.study.on {
        return;
    }
    let top = area.top() + map::plate_size(ui, "dims").y + 8.0;
    let room = (bottom - top - 16.0).max(160.0);
    let now = ui.input(|i| i.time);
    map::plate(
        ui,
        "3d-study",
        |s| pos2(right - s.x, top),
        |ui| {
            ui.set_width(WIDE);
            egui::ScrollArea::vertical().id_salt("world-study").max_height(room).roomy(ui, |ui| inside(ui, w, now));
        },
    );
}

fn inside(ui: &mut egui::Ui, w: &mut Win, now: f64) {
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        crate::ui::icons::show(ui, Icon::Ruler, 18.0, ui.visuals().text_color());
        ui.label(RichText::new(t!("study_view-name")).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t!("study_view-done")).tip(t!("study_view-done.tip")).clicked() {
                close(w);
            }
        });
    });
    let s = &mut w.solid.study;
    ui.horizontal(|ui| {
        for (ruler, name) in [(true, t!("study_view-ruler")), (false, t!("study_view-frame"))] {
            if crate::ui::chip(ui, s.ruler == ruler, &name).clicked() {
                s.ruler = ruler;
            }
        }
    });
    // Told to a screen reader as it changes; the card already shows it to the eyes.
    if crate::ui::reader(ui) {
        let said = ui.label(RichText::new(&s.said).weak());
        said.ctx.accesskit_node_builder(said.id, |n| n.set_live(egui::accesskit::Live::Polite));
    }
    if s.ruler {
        // Over the block, as one stands on it.
        if let (Some(b), Some(o)) = (ruler(ui, s, &ctx, now), w.solid.open.as_mut()) {
            super::moves::go_to(o, [b[0] as f32 + 0.5, b[1] as f32 + 1.0, b[2] as f32 + 0.5], now);
            ctx.request_repaint();
        }
    } else {
        frame(ui, w, &ctx, now);
    }
    ui.add_space(4.0);
    ui.label(RichText::new(t!("study_view-saved")).weak().small());
}

/// The ruler's part of the card; the second point when the view is to go there.
fn ruler(ui: &mut egui::Ui, s: &mut Study, ctx: &egui::Context, now: f64) -> Option<[i32; 3]> {
    let [a, b] = s.points;
    for (k, p) in [a, b].iter().enumerate() {
        if let Some(p) = p {
            ui.label(t!("study_view-point", n = k + 1, x = p[0], y = p[1], z = p[2]));
        }
    }
    let (Some(a), Some(b)) = (a, b) else {
        crate::ui::hint(ui, &t!("study_view-ruler-hint"));
        return None;
    };
    let mut go = None;
    let (d, with_ends, straight) = study::apart(a, b);
    egui::Grid::new("world-study-ruler").num_columns(3).spacing(vec2(14.0, 2.0)).show(ui, |ui| {
        ui.label("");
        ui.label(RichText::new(t!("study_view-diff")).weak());
        ui.label(RichText::new(t!("study_view-with-ends")).weak());
        ui.end_row();
        for (k, name) in [t!("study_view-along-x"), t!("study_view-along-y"), t!("study_view-along-z")].into_iter().enumerate() {
            ui.label(name);
            ui.label(format!("{:+}", d[k]));
            ui.label(with_ends[k].to_string());
            ui.end_row();
        }
    });
    let (whole, tenth) = crate::ui::tenths(straight);
    ui.label(t!("study_view-straight", whole = whole, tenth = tenth));
    ui.horizontal_wrapped(|ui| {
        if ui.button(t!("study_view-copy-points")).tip(t!("study_view-copy-points.tip")).clicked() {
            ctx.copy_text(format!("{} {} {}\n{} {} {}", a[0], a[1], a[2], b[0], b[1], b[2]));
            s.copied = Some(now);
        }
        if ui.button(t!("study_view-go-second")).tip(t!("study_view-go-second.tip")).clicked() {
            go = Some(b);
        }
        if ui.button(t!("study_view-reset")).clicked() {
            s.points = [None, None];
        }
    });
    copied(ui, s, now);
    go
}

fn copied(ui: &mut egui::Ui, s: &Study, now: f64) {
    if let Some(at) = s.copied.filter(|at| now - at < 2.0) {
        ui.label(RichText::new(t!("study_view-copied")).color(*crate::ui::GREEN));
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((2.0 - (now - at)).max(0.05)));
    }
}

fn frame(ui: &mut egui::Ui, w: &mut Win, ctx: &egui::Context, now: f64) {
    let room = room(w);
    let mobs = mobs(w);
    let (words, s) = (&w.words, &mut w.solid.study);
    let Some(f) = s.frame else {
        crate::ui::hint(ui, &if s.corner.is_some() { t!("study_view-frame-second") } else { t!("study_view-frame-hint") });
        return;
    };
    let [x, y, z] = f.size();
    ui.horizontal(|ui| {
        ui.label(t!("study_view-size", x = x, y = y, z = z, cells = f.cells()));
    });
    ui.horizontal(|ui| {
        if crate::ui::chip(ui, s.sides, &t!("study_view-sides")).tip(t!("study_view-sides.tip")).clicked() {
            s.sides = !s.sides;
        }
        if ui.button(t!("study_view-new")).tip(t!("study_view-new.tip")).clicked() {
            (s.frame, s.corner, s.found, s.ore, s.item, s.edge) = (None, None, None, None, None, false);
        }
    });
    if s.sides {
        sides(ui, s, f, room);
    }
    if s.edge {
        ui.label(RichText::new(t!("study_view-edge")).color(*crate::ui::ORANGE));
    }
    let Some((found, texture)) = s.found.as_ref().filter(|(found, _)| found.frame == f) else {
        ui.horizontal(|ui| {
            crate::ui::spinner(ui);
            ui.label(t!("study_view-reading"));
        });
        return;
    };
    let total: u64 = found.things.iter().map(|t| t.1).sum();
    let ore: u64 = found.ores.iter().map(|o| o.n).sum();
    let farm = !mobs.is_empty() || !found.crops.is_empty();
    let mut tab = s.tab;
    ui.horizontal_wrapped(|ui| {
        let tabs = [
            (Tab::Blocks, t!("study_view-tab-blocks", n = crate::ui::grouped(total as usize)), true),
            (Tab::Things, t!("study_view-tab-things", n = crate::ui::grouped(found.held.iter().map(|t| t.1).sum::<u64>() as usize)), !found.holders.is_empty()),
            (Tab::Ore, t!("study_view-tab-ore", n = crate::ui::grouped(ore as usize)), ore > 0),
            (Tab::Farm, t!("study_view-tab-farm"), farm),
        ];
        // A tab with nothing to show is not there: the blocks are shown instead.
        if !tabs.iter().any(|(t, _, shown)| *t == tab && *shown) {
            tab = Tab::Blocks;
        }
        for (t, name, shown) in tabs {
            if shown && crate::ui::chip(ui, tab == t, &name).clicked() {
                tab = t;
            }
        }
    });
    let names = Naming { words, own: &found.names };
    let look = Icons { found, texture: texture.as_ref() };
    match tab {
        Tab::Blocks => blocks(ui, found, &names, &look),
        Tab::Things => things(ui, &mut s.item, found, &names, &look),
        Tab::Ore => ores(ui, &mut s.ore, found, &names, &look),
        Tab::Farm => farm_tab(ui, &mobs, found, &names, &look),
    }
    s.tab = tab;
    if tab != Tab::Farm && ui.button(t!("study_view-copy-list")).tip(t!("study_view-copy-list.tip")).clicked() {
        ctx.copy_text(as_text(tab, found, &names));
        s.copied = Some(now);
    }
    copied(ui, s, now);
}

/// The frame's sides as numbers of the world, each with «−» and «+»: all the handles do, by the keyboard.
fn sides(ui: &mut egui::Ui, s: &mut Study, f: Frame, room: Option<(Frame, Option<i32>)>) {
    let mut g = f;
    egui::Grid::new("world-study-sides").num_columns(2).spacing(vec2(10.0, 2.0)).show(ui, |ui| {
        let rows = [(t!("study_view-west"), 0, false), (t!("study_view-east"), 0, true), (t!("study_view-bottom"), 1, false), (t!("study_view-top"), 1, true), (t!("study_view-north"), 2, false), (t!("study_view-south"), 2, true)];
        for (name, axis, high) in rows {
            ui.label(name.clone());
            let v = if high { &mut g.hi[axis] } else { &mut g.lo[axis] };
            ui.horizontal(|ui| {
                if crate::ui::small_button(ui, "−").tip(t!("study_view-less", side = name.clone())).clicked() {
                    *v -= 1;
                }
                ui.add(egui::DragValue::new(v).speed(0.2)).widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, name.clone()));
                if crate::ui::small_button(ui, "+").tip(t!("study_view-more", side = name.clone())).clicked() {
                    *v += 1;
                }
            });
            ui.end_row();
        }
    });
    if g != f {
        // A side does not pass the other.
        for k in 0..3 {
            if g.lo[k] > g.hi[k] {
                if g.lo[k] != f.lo[k] { g.lo[k] = g.hi[k] } else { g.hi[k] = g.lo[k] }
            }
        }
        let (g, edge) = fit(g, room);
        set_frame(s, g, edge);
    }
}

/// The names of things: mods' own, the game's.
struct Naming<'a> {
    words: &'a HashMap<String, String>,
    own: &'a HashMap<String, String>,
}

impl Naming<'_> {
    fn of(&self, id: &str) -> String {
        self.own.get(id).cloned().unwrap_or_else(|| item_name(self.words, id))
    }

    fn mob(&self, id: &str) -> String {
        let none = HashMap::new();
        crate::world::naming::Names { things: &none, own: &none, game: self.words }.mob(id)
    }
}

/// The things' pictures.
struct Icons<'a> {
    found: &'a Found,
    texture: Option<&'a egui::TextureHandle>,
}

impl Icons<'_> {
    fn show(&self, ui: &mut egui::Ui, id: &str, name: &str) {
        let (r, _) = ui.allocate_exact_size(vec2(ICON, ICON), Sense::hover());
        match (self.found.icons.get(id), self.texture) {
            (Some(&k), Some(t)) => {
                let [w, h] = t.size().map(|v| v as f32);
                let side = crate::world::item_icon::SIDE as f32;
                let min = pos2((k % study::ROW) as f32 * side / w, (k / study::ROW) as f32 * side / h);
                ui.painter().image(t.id(), r, Rect::from_min_size(min, vec2(side / w, side / h)), Color32::WHITE);
            }
            _ => {
                ui.painter().circle_filled(r.center(), ICON * 0.4, crate::ui::letter_color(name));
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, crate::ui::first_letter(name), egui::FontId::proportional(11.0), Color32::WHITE);
            }
        }
    }
}

/// A row of a list: its picture, its name, how many, and words after; picked or not where it can be. Read as one line.
fn row(ui: &mut egui::Ui, look: &Icons, (id, name): (&str, &str), n: u64, after: &str, picked: Option<bool>) -> egui::Response {
    let read = read_as(name, n, after);
    // The name gives way to the numbers: it is cut, they are not.
    let r = ui
        .scope(|ui| {
            egui::Sides::new().shrink_left().truncate().show(
                ui,
                |ui| {
                    look.show(ui, id, name);
                    ui.add(egui::Label::new(name).truncate()).on_hover_text(name);
                },
                |ui| {
                    ui.add_space(8.0); // clear of the card's scroll bar
                    if !after.is_empty() {
                        ui.label(RichText::new(after).weak());
                    }
                    ui.label(crate::ui::grouped(n as usize));
                },
            );
        })
        .response;
    match picked {
        Some(on) => {
            let r = ui.interact(r.rect, egui::Id::unique(("world-study-row", id)), Sense::click());
            if on || r.hovered() {
                ui.painter().rect_filled(r.rect.expand(1.0), 4.0, crate::ui::soft(crate::ui::ACCENT, if on { 0.22 } else { 0.1 }));
            }
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, on, read.clone()));
            r
        }
        None => {
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, read.clone()));
            r
        }
    }
}

/// A row as a line: for a screen reader and for the list one copies.
fn read_as(name: &str, n: u64, after: &str) -> String {
    if after.is_empty() { t!("study_view-row-read", name = name, n = n) } else { t!("study_view-row-read-more", name = name, n = n, more = after) }
}

/// Stacks of a count: «2 стопки и 22»; nothing for less than a stack, and for what does not stack.
fn stacked(id: &str, n: u64) -> String {
    let (stacks, rest) = study::stacks(id, n);
    if stacks == 0 || crate::world::stack::most(id) == 1 {
        return String::new();
    }
    t!("study_view-stacks", stacks = stacks, rest = rest)
}

/// A tab's list as lines of text, for «Скопировать списком»: made only when it is copied.
fn as_text(tab: Tab, found: &Found, names: &Naming) -> String {
    let lines = |list: &[(String, u64)]| list.iter().map(|(id, n)| read_as(&names.of(id), *n, &stacked(id, *n)) + "\n").collect::<String>();
    match tab {
        Tab::Blocks => lines(&found.things) + &total(found),
        Tab::Things => lines(&found.held),
        Tab::Ore => found.ores.iter().map(|o| read_as(&names.of(&o.id), o.n, &ore_most(o)) + "\n").collect(),
        Tab::Farm => String::new(),
    }
}

/// The blocks' count, the slots they take and the shulker boxes those fill.
fn total(found: &Found) -> String {
    let total: u64 = found.things.iter().map(|t| t.1).sum();
    let (slots, boxes) = study::room_for(&found.things);
    t!("study_view-total", n = total, slots = slots, boxes = boxes, fits = (slots <= study::INVENTORY) as u8)
}

/// Four blocks of height, from `y`.
fn ore_range(y: i32) -> String {
    t!("study_view-ore-range", from = y, to = y + 3)
}

/// Where most of an ore is.
fn ore_most(o: &study::Ore) -> String {
    o.most().map(|y| t!("study_view-ore-most", at = ore_range(y))).unwrap_or_default()
}

/// The blocks one needs, with the place they take.
fn blocks(ui: &mut egui::Ui, found: &Found, names: &Naming, look: &Icons) {
    ui.vertical(|ui| {
        for (id, n) in &found.things {
            let name = names.of(id);
            let after = stacked(id, *n);
            row(ui, look, (id, &name), *n, &after, None);
        }
    });
    crate::ui::hint(ui, &total(found));
    crate::ui::hint(ui, &t!("study_view-blocks-note"));
}

/// What the containers hold; a click on a thing lights those with it.
fn things(ui: &mut egui::Ui, item: &mut Option<String>, found: &Found, names: &Naming, look: &Icons) {
    ui.label(t!("study_view-holders", n = found.holders.len()));
    ui.vertical(|ui| {
        for (id, n) in &found.held {
            let name = names.of(id);
            let after = stacked(id, *n);
            let on = item.as_deref() == Some(id.as_str());
            if row(ui, look, (id, &name), *n, &after, Some(on)).clicked() {
                *item = if on { None } else { Some(id.clone()) };
            }
        }
    });
    crate::ui::hint(ui, &t!("study_view-things-note"));
}

/// The ore, how much and at which height; a click leaves one alone in the frame.
fn ores(ui: &mut egui::Ui, chosen: &mut Option<String>, found: &Found, names: &Naming, look: &Icons) {
    ui.vertical(|ui| {
        for o in &found.ores {
            let name = names.of(&o.id);
            let after = ore_most(o);
            let on = chosen.as_ref() == Some(&o.id);
            // Where most of it is goes under the name: beside it, it would leave no room for the name.
            let r = row(ui, look, (&o.id, &name), o.n, "", Some(on));
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, on, read_as(&name, o.n, &after)));
            if r.clicked() {
                *chosen = if on { None } else { Some(o.id.clone()) };
            }
            if !after.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(ICON + ui.spacing().item_spacing.x);
                    ui.label(RichText::new(&after).weak().small());
                });
            }
        }
    });
    // The ore chosen by height: a bar for each four blocks. None chosen: each row says where most of it is.
    if let Some(o) = chosen.as_ref().and_then(|id| found.ores.iter().find(|o| &o.id == id)) {
        ui.label(RichText::new(t!("study_view-ore-by-height", name = names.of(&o.id))).strong());
        let most = o.heights.iter().map(|h| h.1).max().unwrap_or(1).max(1);
        for (y, n) in &o.heights {
            ui.horizontal(|ui| {
                ui.add_sized(vec2(84.0, 16.0), egui::Label::new(RichText::new(ore_range(*y)).weak()));
                let (r, resp) = ui.allocate_exact_size(vec2(150.0 * *n as f32 / most as f32 + 2.0, 10.0), Sense::hover());
                ui.painter().rect_filled(r, 2.0, Color32::from_rgb(0xE8, 0xB4, 0x8C));
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, t!("study_view-row-read", name = ore_range(*y), n = *n)));
                ui.label(n.to_string());
            });
        }
        if o.deep > 0 {
            ui.label(RichText::new(t!("study_view-ore-deep", n = o.deep)).weak());
        }
    }
    if chosen.is_some() && ui.button(t!("study_view-ore-all")).clicked() {
        *chosen = None;
    }
    crate::ui::hint(ui, &t!("study_view-ore-note"));
}

/// The animals and the crops.
fn farm_tab(ui: &mut egui::Ui, mobs: &[(String, u64, u64)], found: &Found, names: &Naming, look: &Icons) {
    if !mobs.is_empty() {
        ui.label(RichText::new(t!("study_view-mobs")).strong());
        for (id, n, young) in mobs {
            let name = names.mob(id);
            let after = if *young > 0 { t!("study_view-young", n = *young) } else { String::new() };
            row(ui, look, (&format!("{id}_spawn_egg"), &name), *n, &after, None);
        }
    }
    if !found.crops.is_empty() {
        ui.label(RichText::new(t!("study_view-crops")).strong());
        for c in &found.crops {
            let name = names.of(&c.id);
            row(ui, look, (&c.id, &name), c.n, &t!("study_view-ripe", n = c.ripe), None);
        }
        crate::ui::hint(ui, &t!("study_view-farm-note"));
    }
}

/// The mobs in the frame by kind, as the 3D view has them: how many, how many of them young. Not armor stands, frames
/// or things lying there.
fn mobs(w: &Win) -> Vec<(String, u64, u64)> {
    let (Some(f), Some(s)) = (w.solid.study.frame, w.solid.open.as_ref().and_then(|o| o.shape.as_ref())) else { return Vec::new() };
    let mut by: Vec<(String, u64, u64)> = Vec::new();
    for t in &s.things {
        let b = &t.being;
        if b.health.is_none() || b.id.ends_with("armor_stand") || !f.has(b.at.map(|v| v.floor() as i32)) {
            continue;
        }
        let at = by.iter().position(|m| m.0 == b.id).unwrap_or_else(|| {
            by.push((b.id.clone(), 0, 0));
            by.len() - 1
        });
        by[at].1 += 1;
        by[at].2 += b.baby as u64;
    }
    by.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    by
}

#[cfg(test)]
mod tests {
    use super::*;

    /// While the box is not made deep yet, a frame may go lower than its floor (the land under it comes), but not
    /// under the world's bottom; once deep, it keeps to the box.
    #[test]
    fn a_frame_no_deeper_than_the_world() {
        let box_ = Frame { lo: [0, 40, 0], hi: [63, 120, 63] };
        let (f, cut) = fit(Frame { lo: [4, -200, 4], hi: [8, 70, 8] }, Some((box_, Some(-64))));
        assert_eq!((f.lo[1], cut), (-64, true), "the world's bottom, not lower");
        let (f, _) = fit(Frame { lo: [4, 10, 4], hi: [8, 70, 8] }, Some((box_, Some(-64))));
        assert_eq!(f.lo[1], 10, "under the box's floor, over the world's bottom: as asked");
        let (f, _) = fit(Frame { lo: [4, 10, 4], hi: [8, 70, 8] }, Some((box_, None)));
        assert_eq!(f.lo[1], 40, "a deep box: its own floor");
    }

    /// The points and the frame stay while the view shows their dimension; in another they go, with what was read and
    /// chosen in it.
    #[test]
    fn another_dimension() {
        let mut s = Study { dim: Some(PathBuf::from("world")), points: [Some([1, 2, 3]), None], corner: Some([0; 3]), ..Default::default() };
        (s.frame, s.ore, s.item) = (Some(Frame { lo: [0; 3], hi: [4; 3] }), Some("minecraft:iron_ore".into()), Some("minecraft:stone".into()));
        s.follow(Path::new("world"));
        assert!(s.frame.is_some() && s.points[0].is_some() && s.ore.is_some());
        s.follow(Path::new("world/DIM-1"));
        assert!(s.frame.is_none() && s.corner.is_none() && s.points == [None, None] && s.found.is_none());
        assert!(s.ore.is_none() && s.item.is_none() && s.made.is_none() && !s.edge);
        assert_eq!(s.dim.as_deref(), Some(Path::new("world/DIM-1")));
    }
}
