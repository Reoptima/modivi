//! The tab: a tile for each whose advancements are shown, under them what is nearly done or the advancements of the mod
//! chosen, beside that the one chosen (`one_view.rs`); or the days (`days_view.rs`). With what the parts draw with: a page's
//! picture tiled and darkened, an advancement's badge.

use super::defs::{Def, Frame, Set};
use super::pics::{self, FRAME, IN, Pics};
use super::record::Record;
use super::{Page, State, days_view, one_view};
use crate::ui::{GREEN, Roomy, Tip, as_heading, chosen_fill, columns, contrast, hint, keyboard_focus, point, waiting};
use crate::world::Win;
use crate::world::stack::Stack;
use crate::world::thing_icons::Icons;
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Galley, Pos2, Rect, Sense, Stroke, StrokeKind, accesskit, epaint, pos2, vec2};
use std::sync::Arc;

pub(super) const NAME: f32 = 16.0;
pub(super) const TEXT: f32 = 14.0;
pub(super) const SMALL: f32 = 12.5;
pub(super) const TITLE: f32 = 22.0;
pub(super) const BIG: f32 = 34.0; // the text of the page's biggest numbers: as the first page's (`WARM`)

const GAP: f32 = 9.0;
/// A tile: how narrow, how wide, how high where there is room; in a low window.
const TILE: (f32, f32, f32, f32) = (150.0, 190.0, 112.0, 66.0);
/// The tile with the mods that found no room.
const MORE: f32 = 62.0;

/// What things are drawn with.
pub(super) struct Kit<'a> {
    pub set: &'a Set,
    pub icons: &'a Icons,
    pub pics: &'a Pics,
}

/// The words' colours: over a picture always light, for it is dark in both themes.
#[derive(Clone, Copy)]
pub(super) struct Ink {
    pub strong: Color32,
    pub weak: Color32,
    pub good: Color32,
}

impl Ink {
    pub fn plain(v: &egui::Visuals) -> Ink {
        Ink { strong: v.strong_text_color(), weak: v.weak_text_color(), good: *GREEN }
    }

    /// Over a page's picture; in the contrast mode there is none.
    pub fn over(v: &egui::Visuals) -> Ink {
        if contrast() { Ink::plain(v) } else { Ink { strong: Color32::WHITE, weak: Color32::from_rgb(205, 209, 214), good: Color32::from_rgb(127, 224, 165) } }
    }
}

/// How a page's picture is darkened.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Shade {
    Down,   // more to the bottom, where the words are
    Across, // more to the right
    Fade,   // it is gone past the middle
}

/// The panels' fill: a shade apart from the window's.
pub(in crate::world) fn panel_fill(v: &egui::Visuals) -> Color32 {
    if v.dark_mode { v.extreme_bg_color } else { v.panel_fill }
}

pub(in crate::world) fn edge(v: &egui::Visuals) -> Stroke {
    let c = v.widgets.inactive.bg_stroke.color;
    Stroke::new(1.0, if contrast() { c } else { c.gamma_multiply(0.45) })
}

/// Words in no more than so many rows, the rest cut with "…".
pub(super) fn words(p: &egui::Painter, text: &str, size: f32, color: Color32, width: f32, rows: usize) -> Arc<Galley> {
    lines(p, text, size, color, width, rows, Align::LEFT)
}

fn lines(p: &egui::Painter, text: &str, size: f32, color: Color32, width: f32, rows: usize, align: Align) -> Arc<Galley> {
    let mut job = epaint::text::LayoutJob::simple(text.to_string(), FontId::proportional(size), color, width.max(1.0));
    (job.wrap.max_rows, job.halign) = (rows, align);
    p.layout_job(job)
}

/// Words of two sizes standing on one line: «47» big and bright, « из 126» small and quiet.
pub(super) struct Pair {
    parts: Vec<(egui::Vec2, Arc<Galley>)>,
    pub size: egui::Vec2,
}

pub(super) fn pair(p: &egui::Painter, text: &str, bright: &str, (big, small): (f32, f32), ink: Ink) -> Pair {
    let k = text.find(bright).filter(|_| !bright.is_empty()).unwrap_or(text.len());
    let end = (k + bright.len()).min(text.len());
    let (mut x, mut parts, mut high) = (0.0, Vec::new(), 0.0f32);
    // Where the letters stand in a row: egui lines rows of two sizes up by their ends, not by this.
    let foot = |g: &Galley| g.rows.first().and_then(|r| r.glyphs.first().map(|c| r.pos.y + c.pos.y)).unwrap_or(0.0);
    for (part, size, color) in [(&text[..k], small, ink.weak), (&text[k..end], big, ink.strong), (&text[end..], small, ink.weak)] {
        if !part.is_empty() {
            let g = p.layout_no_wrap(part.to_string(), FontId::proportional(size), color);
            high = high.max(foot(&g));
            parts.push((vec2(x, foot(&g)), g));
            x += parts[parts.len() - 1].1.size().x;
        }
    }
    parts.iter_mut().for_each(|a| a.0.y = high - a.0.y);
    let tall = parts.iter().map(|a| a.0.y + a.1.size().y).fold(0.0, f32::max);
    Pair { parts, size: vec2(x, tall) }
}

impl Pair {
    pub fn paint(self, p: &egui::Painter, at: Pos2) {
        for (off, g) in self.parts {
            p.galley(at + off, g, Color32::WHITE);
        }
    }
}

pub(super) fn bar(p: &egui::Painter, r: Rect, part: f32, over: bool) {
    let v = p.ctx().global_style().visuals.clone();
    let round = r.height() / 2.0;
    let dark = over && !contrast() || v.dark_mode;
    p.rect_filled(r, round, if dark { Color32::from_white_alpha(36) } else { Color32::from_black_alpha(28) });
    if contrast() {
        p.rect_stroke(r, round, Stroke::new(1.0, v.weak_text_color()), StrokeKind::Outside);
    }
    if part > 0.0 {
        let done = r.with_max_x(r.left() + (r.width() * part.min(1.0)).max(r.height()));
        p.rect_filled(done, round, if dark { Color32::from_rgb(62, 193, 115) } else { *GREEN });
    }
}

impl Kit<'_> {
    /// A page's picture over `r`, tiled as the game tiles it and darkened; `outer`: what is around, for the round corners.
    pub fn backdrop(&self, p: &egui::Painter, r: Rect, round: CornerRadius, back: &str, outer: Color32, shade: Shade) {
        let v = p.ctx().global_style().visuals.clone();
        let fill = if shade == Shade::Fade { v.faint_bg_color } else { Color32::from_rgb(36, 39, 45) };
        if contrast() {
            p.rect_filled(r, round, v.faint_bg_color);
            return;
        }
        p.rect_filled(r, round, if shade == Shade::Fade && !v.dark_mode { Color32::from_rgb(44, 48, 55) } else { fill });
        let Some(tile) = (!back.is_empty()).then(|| self.pics.get(p.ctx(), &pics::Pic::Back(back.to_string())).ok()).flatten() else { return };
        // Each of its pixels as big as the others: two of the screen's at the usual size.
        let ppp = p.ctx().pixels_per_point();
        let side = tile.side as f32 * (32.0 * ppp / tile.side as f32).round().max(1.0) / ppp;
        let light = |at: Pos2| {
            let (x, y) = ((at.x - r.left()) / r.width(), (at.y - r.top()) / r.height());
            let (k, a) = match shade {
                Shade::Down => (0.62 - 0.36 * y, 1.0),
                Shade::Across => (0.58 - 0.26 * x - 0.06 * y, 1.0),
                Shade::Fade => (0.6, (1.0 - x / 0.62).clamp(0.0, 1.0)),
            };
            let c = (k * a * 255.0) as u8;
            Color32::from_rgba_premultiplied(c, c, c, (a * 255.0) as u8)
        };
        let mut mesh = egui::Mesh::with_texture(tile.texture);
        let mut y = r.top();
        while y < r.bottom() {
            let mut x = r.left();
            while x < r.right() {
                let one = Rect::from_min_size(pos2(x, y), vec2(side, side)).intersect(r);
                let uv = |at: Pos2| pos2(tile.uv.left() + (at.x - x) / side * tile.uv.width(), tile.uv.top() + (at.y - y) / side * tile.uv.height());
                let n = mesh.vertices.len() as u32;
                for at in [one.left_top(), one.right_top(), one.right_bottom(), one.left_bottom()] {
                    mesh.vertices.push(epaint::Vertex { pos: at, uv: uv(at), color: light(at) });
                }
                mesh.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
                x += side;
            }
            y += side;
        }
        p.add(mesh);
        corners(p, r, round, outer);
    }

    /// An advancement's badge, its middle at `at`: the game's frame with the thing in it. `k`: how bright the thing is.
    pub fn badge(&self, p: &egui::Painter, at: Pos2, points: f32, def: &Def, got: bool) {
        badge(p, self.pics, self.icons, (at, points), (def.frame, &def.icon, &def.title), got);
    }
}

pub(super) fn badge(p: &egui::Painter, pics: &Pics, icons: &Icons, (at, points): (Pos2, f32), (frame, icon, title): (Frame, &Stack, &str), got: bool) {
    let side = pics::sharp(p.ctx(), points);
    let r = pics::on_grid(p.ctx(), Rect::from_center_size(at, vec2(side, side)));
    if !pics.paint(p, r, &pics::frame(frame, got), 0.0, Color32::WHITE) {
        let fill = if got { Color32::from_rgb(176, 128, 24) } else { Color32::from_gray(150) };
        let round = match frame {
            Frame::Task => side * 0.08,
            Frame::Goal => side * 0.3,
            Frame::Challenge => side * 0.02,
        };
        p.rect_filled(r.shrink(side * 0.06), round, fill);
    }
    let one = side / FRAME as f32;
    let thing = Rect::from_min_size(r.min + vec2(one, one) * IN as f32, vec2(one, one) * 16.0);
    icons.tinted(p, thing, icon, title, if got { 1.0 } else { 0.55 });
}

/// Covers what a picture put outside its round corners.
fn corners(p: &egui::Painter, r: Rect, round: CornerRadius, outer: Color32) {
    let turn = std::f32::consts::FRAC_PI_2;
    for (at, k, n) in [(r.left_top(), round.nw, 2.0), (r.right_top(), round.ne, 3.0), (r.right_bottom(), round.se, 0.0), (r.left_bottom(), round.sw, 1.0)] {
        let k = k as f32;
        if k <= 0.0 {
            continue;
        }
        let from = pos2(if at.x > r.center().x { at.x - k } else { at.x + k }, if at.y > r.center().y { at.y - k } else { at.y + k });
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(at, outer);
        for i in 0..=8 {
            let a = (n + i as f32 / 8.0) * turn;
            mesh.colored_vertex(from + vec2(a.cos(), a.sin()) * k, outer);
        }
        (1..=8).for_each(|i| mesh.add_triangle(0, i, i + 1));
        p.add(mesh);
    }
}

pub(in crate::world) fn tab(ui: &mut egui::Ui, w: &mut Win) {
    let mut s = std::mem::take(&mut w.advancements);
    s.tell();
    page(ui, w, &mut s);
    w.advancements = s;
}

fn page(ui: &mut egui::Ui, w: &mut Win, s: &mut State) {
    let Some(set) = s.set.clone() else {
        if s.lost { point(ui, crate::ui::ORANGE, t!("advancements-lost")) } else { waiting(ui, &t!("advancements-reading")) }
        return;
    };
    if set.none || set.defs.is_empty() {
        point(ui, crate::ui::GRAY, if set.none { t!("advancements-old") } else { t!("advancements-empty") });
        return;
    }
    let Some(record) = s.record.clone() else { return waiting(ui, &t!("advancements-reading")) };
    let room = ui.available_rect_before_wrap();
    // A small window, or big letters: one under another, and all of it scrolls.
    if room.width() < 700.0 || room.height() < 330.0 {
        egui::ScrollArea::vertical().id_salt("advancements").auto_shrink(false).roomy(ui, |ui| {
            tiles(ui, w, s, &set, &record, false);
            ui.add_space(4.0);
            match s.page {
                Page::Days => framed(ui, |ui| days_view::days(ui, w, s, &set, &record)),
                Page::Left => {
                    framed(ui, |ui| left(ui, w, s, &set, &record));
                    ui.add_space(4.0);
                    if let Some(d) = s.def {
                        let top = ui.cursor().min;
                        framed_with(ui, 0.0, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            one_view::top(ui, w, s, &set, &record, d);
                            one_view::rest(ui, w, s, &set, &record, d);
                        });
                        if std::mem::take(&mut s.to_def) {
                            ui.scroll_to_rect(Rect::from_min_size(top, vec2(10.0, 200.0)), Some(Align::TOP));
                        }
                    }
                }
            }
        });
        return;
    }
    s.to_def = false;
    tiles(ui, w, s, &set, &record, room.height() >= 430.0);
    let body = ui.available_rect_before_wrap().with_min_y(ui.cursor().top() + 4.0);
    match s.page {
        Page::Days => boxed(ui, body, "days", 16.0, |ui| days_view::days(ui, w, s, &set, &record)),
        Page::Left => {
            let gap = 14.0;
            // Nothing to open yet: the words there take the whole place.
            let side = if s.def.is_some() { (body.width() * 0.4).clamp(260.0, 480.0) } else { body.width() };
            let key = ("left", s.source, s.who.clone());
            boxed(ui, body.with_max_x(body.left() + side), key, 16.0, |ui| left(ui, w, s, &set, &record));
            let right = body.with_min_x(body.left() + side + gap);
            if let Some(d) = s.def {
                // Its head stays at the top, what is under it scrolls.
                let v = ui.visuals().clone();
                ui.painter().rect_filled(right, 14.0, panel_fill(&v));
                let mut top = ui.new_child(egui::UiBuilder::new().max_rect(right.shrink(1.0)));
                one_view::top(&mut top, w, s, &set, &record, d);
                let under = right.with_min_y(top.min_rect().bottom());
                scrolled(ui, under, ("one", d, s.who.clone()), 0.0, |ui| one_view::rest(ui, w, s, &set, &record, d));
                ui.painter().rect_stroke(right, 14.0, edge(&v), StrokeKind::Inside);
            }
        }
    }
    ui.advance_cursor_after_rect(body);
}

/// A panel as high as what is in it.
fn framed(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    framed_with(ui, 14.0, add);
}

fn framed_with(ui: &mut egui::Ui, margin: f32, add: impl FnOnce(&mut egui::Ui)) {
    let v = ui.visuals();
    egui::Frame::new().fill(panel_fill(v)).stroke(edge(v)).corner_radius(14.0).inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// A panel in `r` whose insides scroll; `key`: what is in it, each kept where it was scrolled to.
fn boxed(ui: &mut egui::Ui, r: Rect, key: impl std::hash::Hash + std::fmt::Debug, margin: f32, add: impl FnOnce(&mut egui::Ui)) {
    let v = ui.visuals().clone();
    ui.painter().rect_filled(r, 14.0, panel_fill(&v));
    scrolled(ui, r, key, margin, add);
    ui.painter().rect_stroke(r, 14.0, edge(&v), StrokeKind::Inside);
}

fn scrolled(ui: &mut egui::Ui, r: Rect, key: impl std::hash::Hash + std::fmt::Debug, margin: f32, add: impl FnOnce(&mut egui::Ui)) {
    let id = egui::Id::unique(("advancements", key));
    let mut inner = ui.new_child(egui::UiBuilder::new().scope_id(id).max_rect(r.shrink(1.0)));
    inner.set_clip_rect(r.shrink(1.0).intersect(ui.clip_rect()));
    egui::ScrollArea::vertical().auto_shrink(false).roomy(&mut inner, |ui| {
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    });
}

/// How many of a source's are done, and how many there are.
fn counts(set: &Set, r: &Record, source: Option<usize>) -> (usize, usize) {
    match source {
        Some(s) => (r.done(&set.sources[s].defs), set.sources[s].defs.len()),
        None => (r.got.iter().filter(|g| g.at.is_some()).count(), set.defs.len()),
    }
}

/// The badges on a source's tile: its own; for all together, what was done last in three of them.
fn faces(set: &Set, r: &Record, source: Option<usize>) -> Vec<usize> {
    if let Some(s) = source {
        return vec![set.sources[s].face];
    }
    let mut last: Vec<(i64, usize)> = set.sources.iter().filter_map(|s| s.defs.iter().filter_map(|&d| Some((r.got[d].at?, d))).max()).collect();
    last.sort_by(|a, b| b.cmp(a));
    let mut out: Vec<usize> = last.into_iter().map(|l| l.1).collect();
    out.extend(set.sources.iter().map(|s| s.face).filter(|f| !out.contains(f)).collect::<Vec<_>>());
    out.truncate(3);
    out
}

/// The row of tiles. Those with no room for them are behind the last one, in a list.
fn tiles(ui: &mut egui::Ui, w: &Win, s: &mut State, set: &Set, r: &Record, tall: bool) {
    let wide = ui.available_width();
    let high = if tall { TILE.2 } else { TILE.3 };
    let all = set.sources.len() + 1;
    let fit = |room: f32| (((room + GAP) / (TILE.0 + GAP)) as usize).max(1);
    let (n, room) = if fit(wide) >= all { (all, wide) } else { (fit(wide - MORE - GAP).max(1), wide - MORE - GAP) };
    let each = ((room - GAP * (n - 1) as f32) / n as f32).min(TILE.1);
    // The one chosen is in sight always: in the last place, if its own is behind.
    let mut shown: Vec<Option<usize>> = std::iter::once(None).chain((0..set.sources.len()).map(Some)).take(n).collect();
    if !shown.contains(&s.source) && n > 1 {
        shown[n - 1] = s.source;
    }
    let (row, _) = ui.allocate_exact_size(vec2(wide, high), Sense::hover());
    let kit = Kit { set, icons: &w.things.icons, pics: &s.pics };
    let mut to = None;
    for (k, source) in shown.iter().enumerate() {
        let at = Rect::from_min_size(row.min + vec2((each + GAP) * k as f32, 0.0), vec2(each, high));
        if tile(ui, &kit, r, at, *source, s.source == *source, tall).clicked() {
            to = Some(*source);
        }
    }
    let behind: Vec<usize> = (0..set.sources.len()).filter(|k| !shown.contains(&Some(*k))).collect();
    if !behind.is_empty() {
        let at = Rect::from_min_size(row.min + vec2((each + GAP) * n as f32, 0.0), vec2(MORE, high));
        let resp = ui.interact(at, ui.scope_id().with("more"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let v = ui.visuals().clone();
        if resp.hovered() {
            ui.painter().rect_filled(at, 12.0, v.widgets.hovered.weak_bg_fill.gamma_multiply(0.5));
        }
        dashed(ui.painter(), at.shrink(0.5), 12.0, v.weak_text_color());
        let text = t!("advancements-more", n = behind.len());
        let g = lines(ui.painter(), &text, TEXT.min(13.0), v.text_color(), at.width() - 8.0, 3, Align::Center);
        ui.painter().galley(pos2(at.center().x, at.center().y - g.size().y / 2.0), g, v.text_color());
        resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Button, true, &text));
        egui::Popup::menu(&resp).align(egui::RectAlign::BOTTOM_END).show(|ui| {
            ui.set_width(320.0);
            egui::ScrollArea::vertical().max_height(360.0).roomy(ui, |ui| {
                for &k in &behind {
                    if row_of(ui, &kit, r, k).clicked() {
                        to = Some(Some(k));
                        ui.close();
                    }
                }
            });
        });
    }
    if let Some(to) = to {
        s.show(to);
        s.tell();
    }
}

/// A line of the list of mods.
fn row_of(ui: &mut egui::Ui, kit: &Kit, r: &Record, source: usize) -> egui::Response {
    let (at, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    if !ui.is_rect_visible(at) {
        return resp;
    }
    let v = ui.visuals().clone();
    if resp.hovered() || keyboard_focus(&resp) {
        ui.painter().rect_filled(at, 8.0, v.widgets.hovered.weak_bg_fill);
    }
    let (p, ink, s) = (ui.painter(), Ink::plain(&v), &kit.set.sources[source]);
    kit.badge(p, pos2(at.left() + 26.0, at.center().y), 34.0, &kit.set.defs[s.face], true);
    let (done, all) = counts(kit.set, r, Some(source));
    let of = t!("advancements-of", n = done, all = all);
    let g = pair(p, &of, &done.to_string(), (TEXT, TEXT), ink);
    let left = at.right() - 10.0 - g.size.x;
    let top = at.center().y - g.size.y / 2.0;
    g.paint(p, pos2(left, top));
    let g = words(p, &s.name, TEXT, ink.strong, left - at.left() - 62.0, 1);
    p.galley(pos2(at.left() + 52.0, at.center().y - g.size().y / 2.0), g, ink.strong);
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Button, true, format!("{}: {of}", s.name)));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One tile: whose, how many of them are done.
fn tile(ui: &mut egui::Ui, kit: &Kit, r: &Record, at: Rect, source: Option<usize>, chosen: bool, tall: bool) -> egui::Response {
    let resp = ui.interact(at, ui.scope_id().with(("tile", source)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let (v, set) = (ui.visuals().clone(), kit.set);
    let (p, ink) = (ui.painter(), Ink::over(&v));
    let name = source.map_or_else(|| t!("advancements-all"), |s| set.sources[s].name.clone());
    // All together: over the picture of the page about seeing the world, where the game has it.
    let section = source.map(|s| set.sources[s].section).or_else(|| set.sections.iter().position(|s| s.back.ends_with("/adventure"))).unwrap_or(0);
    kit.backdrop(p, at, CornerRadius::same(12), &set.sections[section].back, v.window_fill, Shade::Down);
    if resp.hovered() && !chosen {
        p.rect_filled(at, 12.0, Color32::from_white_alpha(12));
    }
    let line = if chosen { Stroke::new(2.0, Color32::from_rgb(62, 193, 115)) } else { edge(&v) };
    p.rect_stroke(at, 12.0, if chosen && contrast() { Stroke::new(3.0, *GREEN) } else { line }, StrokeKind::Inside);
    let (done, all) = counts(set, r, source);
    let of = t!("advancements-of", n = done, all = all);
    let part = done as f32 / all.max(1) as f32;
    let inner = at.shrink2(vec2(11.0, 10.0));
    let badges = faces(set, r, source);
    let side = pics::sharp(ui.ctx(), 34.0);
    let text = if tall {
        for (k, &d) in badges.iter().enumerate().take(((inner.width() + 4.0) / (side + 4.0)).max(1.0) as usize) {
            kit.badge(p, inner.min + vec2(side / 2.0 + (side + 4.0) * k as f32, side / 2.0), 34.0, &set.defs[d], true);
        }
        let g = pair(p, &of, &done.to_string(), (TEXT, TEXT), ink);
        let top = inner.bottom() - 8.0 - g.size.y;
        g.paint(p, pos2(inner.left(), top));
        let g = words(p, &name, TEXT, ink.strong, inner.width(), 1);
        p.galley(pos2(inner.left(), top - 1.0 - g.size().y), g, ink.strong);
        inner
    } else {
        kit.badge(p, pos2(inner.left() + side / 2.0, at.center().y), 34.0, &set.defs[badges[0]], true);
        let text = inner.with_min_x(inner.left() + side + 8.0);
        let g = words(p, &name, SMALL, ink.strong, text.width(), 1);
        p.galley(pos2(text.left(), at.top() + 9.0), g, ink.strong);
        pair(p, &of, &done.to_string(), (SMALL, SMALL), ink).paint(p, pos2(text.left(), at.top() + 26.0));
        text
    };
    bar(p, Rect::from_min_max(pos2(text.left(), inner.bottom() - 4.0), pos2(text.right(), inner.bottom())), part, true);
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Tab, true, format!("{name}: {of}")));
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_selected(chosen));
    resp
}

/// A dashed edge round a place still empty.
pub(super) fn dashed(p: &egui::Painter, r: Rect, round: f32, color: Color32) {
    let turn = std::f32::consts::FRAC_PI_2;
    let mut path = Vec::with_capacity(28);
    for (at, n) in [(r.left_top() + vec2(round, round), 2.0), (r.right_top() + vec2(-round, round), 3.0), (r.right_bottom() - vec2(round, round), 0.0), (r.left_bottom() + vec2(round, -round), 1.0)] {
        path.extend((0..=5).map(|i| {
            let a = (n + i as f32 / 5.0) * turn;
            at + vec2(a.cos(), a.sin()) * round
        }));
    }
    path.push(path[0]);
    p.extend(egui::Shape::dashed_line(&path, Stroke::new(1.0, color), 4.0, 3.0));
}

/// The left panel: what is nearly done, or all of the mod chosen; what else there is to say of them under it.
fn left(ui: &mut egui::Ui, w: &Win, s: &mut State, set: &Set, r: &Record) {
    let kit = Kit { set, icons: &w.things.icons, pics: &s.pics };
    let before = s.def;
    let to = match s.source {
        None => {
            as_heading(&ui.label(egui::RichText::new(t!("advancements-nearly")).size(NAME).strong()), 2);
            ui.add_space(4.0);
            if s.nearly.is_empty() {
                hint(ui, &t!("advancements-nearly-none"));
            }
            nearly(ui, &kit, r, &s.nearly, s.def)
        }
        Some(k) => {
            let (done, all) = counts(set, r, Some(k));
            ui.horizontal(|ui| {
                let of = t!("advancements-of", n = done, all = all);
                let g = words(ui.painter(), &of, TEXT, ui.visuals().weak_text_color(), 200.0, 1);
                let name = egui::Label::new(egui::RichText::new(&set.sources[k].name).size(NAME).strong()).truncate();
                let room = ui.available_width() - g.size().x - 16.0;
                as_heading(&ui.scope(|ui| (ui.set_max_width(room), ui.add(name)).1).inner, 2);
                ui.label(egui::RichText::new(of).weak());
            });
            ui.add_space(4.0);
            grid(ui, &kit, r, k, s.def)
        }
    };
    let of: Vec<usize> = s.source.map_or_else(|| (0..set.defs.len()).collect(), |k| set.sources[k].defs.clone());
    let hidden = of.iter().filter(|&&d| set.defs[d].hidden && r.got[d].at.is_none()).count();
    if hidden > 0 || r.unknown > 0 && s.source.is_none() {
        ui.add_space(8.0);
    }
    if hidden > 0 {
        hint(ui, &t!("advancements-hidden", n = hidden));
    }
    if r.unknown > 0 && s.source.is_none() {
        hint(ui, &t!("advancements-unknown", n = r.unknown));
    }
    if let Some(d) = to {
        s.pick(d);
        s.to_def = before != s.def;
    }
}

/// One of a list or a grid that is one stop for Tab: the arrows go from one to another, the one gone to is chosen.
pub(super) struct Cells {
    id: egui::Id,
    pub at: Vec<(usize, Rect)>, // the advancements and their places
    pub stop: Option<usize>,    // where Tab stops: the one chosen, else the first
}

impl Cells {
    pub fn new(id: egui::Id, at: Vec<(usize, Rect)>, chosen: Option<usize>) -> Cells {
        let stop = chosen.filter(|c| at.iter().any(|a| a.0 == *c)).or(at.first().map(|a| a.0));
        Cells { id, at, stop }
    }

    pub fn cell(&self, ui: &egui::Ui, def: usize, r: Rect) -> egui::Response {
        let resp = ui.interact(r, self.id.with(def), if self.stop == Some(def) { Sense::click() } else { Sense::CLICK });
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// Where the arrows go.
    pub fn arrows(&self, ui: &egui::Ui) -> Option<usize> {
        let (def, from) = self.at.iter().find(|a| Some(a.0) == self.stop)?;
        let id = self.id.with(def);
        if !ui.memory(|m| m.has_focus(id)) {
            return None;
        }
        let own = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, own));
        let key = |k| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
        let way = [(egui::Key::ArrowRight, vec2(1.0, 0.0)), (egui::Key::ArrowLeft, vec2(-1.0, 0.0)), (egui::Key::ArrowDown, vec2(0.0, 1.0)), (egui::Key::ArrowUp, vec2(0.0, -1.0))].into_iter().find(|w| key(w.0))?.1;
        let k = self.at.iter().position(|a| a.0 == *def)?;
        // Left and right go through them in order, over the rows' ends; up and down to the nearest in the next row.
        let to = if way.x != 0.0 {
            self.at.get(k.checked_add_signed(way.x as isize)?)?
        } else {
            let off = |r: &Rect| (r.center() - from.center()) * vec2(1.0, way.y);
            self.at.iter().filter(|a| off(&a.1).y > 1.0).min_by(|a, b| {
                let far = |r: &Rect| off(r).y * 1000.0 + off(r).x.abs();
                far(&a.1).total_cmp(&far(&b.1))
            })?
        };
        ui.memory_mut(|m| m.request_focus(self.id.with(to.0)));
        ui.scroll_to_rect(to.1, None);
        Some(to.0)
    }
}

/// Says one of them to a screen reader: its name, how it stands.
pub(super) fn said(resp: &egui::Response, name: String, chosen: bool) {
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::ListBoxOption, true, &name));
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_selected(chosen));
}

/// How one stands, in words: done, so much of it, not yet.
pub(super) fn state(set: &Set, r: &Record, d: usize) -> String {
    let (def, got) = (&set.defs[d], &r.got[d]);
    match got.at {
        Some(at) => one_view::done_words(at),
        None if def.needs.len() > 1 => t!("advancements-of", n = got.n, all = def.needs.len()),
        None => t!("advancements-not-yet"),
    }
}

/// What is nearly done, one under another.
fn nearly(ui: &mut egui::Ui, kit: &Kit, r: &Record, all: &[usize], chosen: Option<usize>) -> Option<usize> {
    const HIGH: f32 = 72.0;
    let wide = ui.available_width();
    let (place, _) = ui.allocate_exact_size(vec2(wide, all.len() as f32 * (HIGH + 4.0)), Sense::hover());
    let at = all.iter().enumerate().map(|(k, &d)| (d, Rect::from_min_size(place.min + vec2(0.0, k as f32 * (HIGH + 4.0)), vec2(wide, HIGH)))).collect();
    let cells = Cells::new(ui.scope_id().with("nearly"), at, chosen);
    let mut to = cells.arrows(ui);
    let v = ui.visuals().clone();
    for &(d, at) in &cells.at {
        if !ui.is_rect_visible(at) && cells.stop != Some(d) {
            continue;
        }
        let resp = cells.cell(ui, d, at);
        let (def, got) = (&kit.set.defs[d], &r.got[d]);
        let (p, ink) = (ui.painter(), Ink::plain(&v));
        light(p, &v, at, chosen == Some(d), resp.hovered());
        let badge = pics::sharp(ui.ctx(), 50.0);
        kit.badge(p, pos2(at.left() + 12.0 + badge / 2.0, at.center().y), 50.0, def, false);
        let (n, of) = (got.n as usize, def.needs.len());
        let g = pair(p, &format!("{n}/{of}"), &n.to_string(), (TITLE, TEXT), ink);
        let right = at.right() - 14.0;
        let from = pos2(right, at.center().y) - vec2(g.size.x, g.size.y / 2.0);
        g.paint(p, from);
        let (l, wide) = (at.left() + badge + 26.0, right - 78.0);
        let name = words(p, &def.title, NAME, ink.strong, wide - l, 1);
        let from = words(p, &kit.set.sources[def.source].name, SMALL, ink.weak, wide - l, 1);
        let top = at.center().y - (name.size().y + from.size().y + 10.0) / 2.0;
        let (a, b) = (name.size().y, from.size().y);
        p.galley(pos2(l, top), name, ink.strong);
        p.galley(pos2(l, top + a), from, ink.weak);
        bar(p, Rect::from_min_size(pos2(l, top + a + b + 5.0), vec2(wide - l, 5.0)), n as f32 / of.max(1) as f32, false);
        said(&resp, format!("{}, {}. {}", def.title, kit.set.sources[def.source].name, state(kit.set, r, d)), chosen == Some(d));
        if resp.tip(&def.about).clicked() {
            to = Some(d);
        }
    }
    to
}

/// The light behind one of a list: chosen, under the pointer.
fn light(p: &egui::Painter, v: &egui::Visuals, at: Rect, chosen: bool, hovered: bool) {
    if chosen {
        p.rect(at, 12.0, chosen_fill(v), Stroke::new(1.0, *GREEN), StrokeKind::Inside);
    } else if hovered {
        p.rect_filled(at, 12.0, v.widgets.hovered.weak_bg_fill.gamma_multiply(0.45));
    }
}

/// All of a mod's, page by page as the game has them: the done bright, the others quiet.
fn grid(ui: &mut egui::Ui, kit: &Kit, r: &Record, source: usize, chosen: Option<usize>) -> Option<usize> {
    const HIGH: f32 = 114.0;
    let (gap, head) = (8.0, 30.0);
    let wide = ui.available_width();
    let cols = columns(wide, gap, 98.0, 8);
    let each = (wide - gap * (cols - 1) as f32) / cols as f32;
    let set = kit.set;
    let defs: Vec<usize> = set.sources[source].defs.iter().copied().filter(|&d| !set.defs[d].hidden || r.got[d].at.is_some()).collect();
    let several = defs.iter().any(|&d| set.defs[d].section != set.defs[defs[0]].section);
    let (mut at, mut heads) = (Vec::new(), Vec::new());
    let (mut y, mut k, mut section) = (0.0, 0, None);
    for &d in &defs {
        let of = set.defs[d].section;
        if section != Some(of) {
            y += if k > 0 { HIGH + gap } else { 0.0 };
            if several {
                heads.push((of, y));
                y += head;
            }
            (k, section) = (0, Some(of));
        }
        if k == cols {
            (k, y) = (0, y + HIGH + gap);
        }
        at.push((d, Rect::from_min_size(pos2(k as f32 * (each + gap), y), vec2(each, HIGH))));
        k += 1;
    }
    let (place, _) = ui.allocate_exact_size(vec2(wide, if at.is_empty() { 0.0 } else { y + HIGH }), Sense::hover());
    at.iter_mut().for_each(|a| a.1 = a.1.translate(place.min.to_vec2()));
    let cells = Cells::new(ui.scope_id().with(("grid", source)), at, chosen);
    let mut to = cells.arrows(ui);
    let v = ui.visuals().clone();
    let ink = Ink::plain(&v);
    for (of, y) in heads {
        let r = Rect::from_min_size(place.min + vec2(0.0, y), vec2(wide, head));
        let g = words(ui.painter(), &set.sections[of].name, TEXT, ink.weak, wide, 1);
        ui.painter().galley(pos2(r.left() + 2.0, r.center().y - g.size().y / 2.0 + 2.0), g, ink.weak);
        let resp = ui.interact(r, ui.scope_id().with(("head", source, of)), Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Heading, true, &set.sections[of].name));
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_level(3));
    }
    for &(d, at) in &cells.at {
        if !ui.is_rect_visible(at) && cells.stop != Some(d) {
            continue;
        }
        let resp = cells.cell(ui, d, at);
        let (def, done) = (&set.defs[d], r.got[d].at.is_some());
        let p = ui.painter();
        if done || chosen == Some(d) {
            p.rect_filled(at, 12.0, cell_fill(&v));
        }
        if chosen != Some(d) && (!done || contrast()) {
            p.rect_stroke(at, 12.0, edge(&v), StrokeKind::Inside);
        }
        light(p, &v, at, chosen == Some(d), resp.hovered());
        let side = pics::sharp(ui.ctx(), 47.0);
        kit.badge(p, pos2(at.center().x, at.top() + 10.0 + side / 2.0), 47.0, def, done);
        let color = if done || chosen == Some(d) { ink.strong } else { ink.weak };
        let top = at.top() + 16.0 + side;
        let g = lines(p, &def.title, 13.0, color, at.width() - 8.0, ((at.bottom() - top) / 16.0).clamp(1.0, 3.0) as usize, Align::Center);
        p.galley(pos2(at.center().x, top), g, color);
        said(&resp, format!("{}. {}", def.title, state(set, r, d)), chosen == Some(d));
        let tip = [def.title.as_str(), &def.about, &state(set, r, d)].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
        if resp.tip(tip).clicked() {
            to = Some(d);
        }
    }
    to
}

/// A cell's fill on the panel.
pub(super) fn cell_fill(v: &egui::Visuals) -> Color32 {
    if v.dark_mode { v.window_fill } else { v.faint_bg_color }
}
