//! The window «Итоги мира»: the picture as it will be saved, beside it the lists of what is on it, under it the backgrounds,
//! at the foot what is done with it.

use super::numbers;
use super::places::Kind;
use super::{Back, MOST, Page, Recap, SMALL, Said, What, card, own};
use crate::game::prefs;
use crate::ui::icons::{self, Icon};
use crate::ui::{Roomy, as_heading, chip, green_button, keyboard_focus, name_for_reader, spinner, tick_box, waiting};
use crate::world::advancements::feats;
use crate::world::stack::Stack;
use crate::world::{Win, advancements};
use eframe::egui::{self, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind, accesskit, pos2, vec2};
use std::sync::Arc;
use std::time::Duration;

const GAP: f32 = 16.0;
/// The lists' width at least and at most.
const SIDE: (f32, f32) = (300.0, 460.0);
/// The picture is not made narrower for the window's height: then the window scrolls.
const LEAST: f32 = 480.0;
const MARGIN: f32 = 18.0;
/// How long a place stays on the graphics card once its picture is drawn: for another side or hour, which are often wanted
/// one after another. After that it is made anew.
const REST: Duration = Duration::from_secs(8);

/// How high the window's parts were in the frame before, for the picture to take what is left.
#[derive(Default)]
pub struct Sizes {
    head: f32,
    backs: f32,
    foot: f32,
    right: f32, // how wide the buttons at the foot's right end are
}

/// Draws the window, if it is open; closes it.
pub(in crate::world) fn show(ctx: &egui::Context, w: &mut Win) {
    let Some(mut r) = w.recap.take() else { return };
    if r.own.is_some() || !window(ctx, w, &mut r) {
        w.recap = Some(r);
    }
}

fn window(ctx: &egui::Context, w: &mut Win, r: &mut Recap) -> bool {
    let screen = ctx.content_rect();
    let most = vec2((screen.width() - 56.0).max(400.0), (screen.height() - 48.0).max(300.0)) - egui::Vec2::splat(MARGIN * 2.0);
    let v = ctx.global_style().visuals.clone();
    let frame = egui::Frame::new().fill(v.window_fill).stroke(v.window_stroke).shadow(v.window_shadow).corner_radius(16.0).inner_margin(MARGIN);
    // The picture as big as the window lets it be, the lists beside it; in a narrow window under it.
    let room = most.y - r.look.head - r.look.foot - GAP * 2.0;
    let beside = most.x >= SIDE.0 + GAP + 400.0;
    let wide = if beside { (most.x - SIDE.0 - GAP).min(((room - r.look.backs - GAP) * 16.0 / 9.0).max(LEAST)).floor() } else { most.x };
    let side = (most.x - wide - GAP).clamp(SIDE.0, SIDE.1);
    let total = if beside { wide + GAP + side } else { most.x };
    let title = t!("recap-title");
    let was = (r.look.head, r.look.backs, r.look.foot);
    let mut close = false;
    let resp = egui::Modal::new(egui::Id::unique("recap")).area(crate::ui::modal_area(ctx, "recap", &title)).frame(frame).show(ctx, |ui| {
        ui.set_width(total);
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        close = head(ui, w, r, &title);
        r.look.head = ui.cursor().top() - top;
        ui.add_space(GAP);
        egui::ScrollArea::vertical().id_salt("recap-body").auto_shrink([false, true]).max_height(room.max(120.0)).roomy(ui, |ui| {
            let high = (wide * 9.0 / 16.0).round();
            if beside {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    preview(ui, r, vec2(wide, high));
                    lists(ui, w, r, vec2(side, high));
                });
            } else {
                preview(ui, r, vec2(wide, high));
                ui.add_space(GAP);
                lists(ui, w, r, vec2(total, 320.0));
            }
            ui.add_space(GAP);
            let top = ui.cursor().top();
            backs(ui, w, r, total);
            r.look.backs = ui.cursor().top() - top;
        });
        ui.add_space(GAP);
        let top = ui.cursor().top();
        foot(ui, r);
        r.look.foot = ui.cursor().top() - top;
    });
    let now = (r.look.head, r.look.backs, r.look.foot);
    if [was.0 - now.0, was.1 - now.1, was.2 - now.2].iter().any(|d| d.abs() > 0.5) {
        ctx.request_discard("the picture takes the room left");
    }
    close || resp.should_close()
}

fn head(ui: &mut egui::Ui, w: &Win, r: &Recap, title: &str) -> bool {
    let mut close = false;
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            w.things.icons.paint(ui.painter(), rect, &Stack { id: "minecraft:grass_block".into(), n: 1, ..Stack::default() }, title);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                as_heading(&ui.label(RichText::new(title).size(22.0).strong()), 1);
                let whose = r.whose.as_ref().map(|p| if p.name.is_empty() { t!("world-player-unknown") } else { p.name.clone() });
                let about = whose.map_or_else(|| r.world.clone(), |p| t!("recap-whose", world = r.world.clone(), player = p));
                ui.add(egui::Label::new(RichText::new(about).weak()).wrap());
            });
        },
        |ui| close = ui.button(t!("common-close")).clicked(),
    );
    close
}

/// The picture, as it will be saved.
fn preview(ui: &mut egui::Ui, r: &mut Recap, size: egui::Vec2) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let sharp = ui.pixels_per_point();
    r.size = [rect.width(), rect.height()].map(|v| (v * sharp).round() as usize);
    if r.size[0] > card::PIXELS[0] as usize {
        r.size = card::PIXELS.map(|v| v as usize);
    }
    let p = ui.painter().clone();
    match &r.shown {
        Some(t) => egui::Image::from_texture((t.id(), rect.size())).corner_radius(14.0).paint_at(ui, rect),
        None => _ = p.rect_filled(rect, 14.0, Color32::from_rgb(24, 28, 40)),
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Image, true, t!("recap-picture", what = told(r))));
    // The card's part of the work, while the window is painted.
    if r.desk.lock().is_ok_and(|d| !d.idle()) {
        let (desk, repaint) = (r.desk.clone(), ui.ctx().clone());
        let draw = eframe::egui_glow::CallbackFn::new(move |_, painter| {
            if let Ok(mut d) = desk.lock() {
                d.work(painter.gl(), painter.intermediate_fbo());
                repaint.request_repaint();
            }
        });
        p.add(egui::PaintCallback { rect, callback: Arc::new(draw) });
        ui.ctx().request_repaint();
    } else if let Some(left) = r.desk.lock().ok().and_then(|mut d| d.rest(REST)) {
        ui.ctx().request_repaint_after(left); // to take the place off the card
    }
    let drawing = r.chosen().is_some_and(|b| b.look != b.has);
    let text = if r.looking && r.chosen.is_none() { t!("recap-looking") } else if drawing { t!("recap-drawing") } else { return };
    let g = p.layout_no_wrap(text.clone(), FontId::proportional(15.0), Color32::WHITE);
    let mark = ui.spacing().interact_size.y + ui.spacing().item_spacing.x;
    let plate = Rect::from_center_size(pos2(rect.center().x, rect.top() + rect.height() * 0.46), vec2((g.size().x + mark).ceil() + 32.0, 44.0));
    p.rect_filled(plate, 12.0, Color32::from_black_alpha(190));
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(plate.shrink2(vec2(16.0, 10.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    inner.visuals_mut().override_text_color = Some(Color32::WHITE);
    spinner(&mut inner);
    let l = inner.label(RichText::new(text).size(15.0));
    l.ctx.accesskit_node_builder(l.id, |n| n.set_live(accesskit::Live::Polite));
}

/// All that is written on the picture, for a screen reader.
fn told(r: &Recap) -> String {
    let s = r.sheet();
    let mut all = vec![s.name, s.about];
    all.extend(s.done.map(|d| format!("{} {}", d.0, d.1)));
    all.extend(s.feats.iter().map(|f| f.title.clone()));
    all.extend(s.numbers.iter().map(|n| format!("{} {}", n.0, n.1)));
    sentences(&all)
}

/// What is said one after another for a screen reader: a full stop between, where a part has no end of its own.
pub fn sentences(all: &[impl AsRef<str>]) -> String {
    let mut out = String::new();
    for t in all.iter().map(AsRef::as_ref).filter(|t| !t.is_empty()) {
        if !out.is_empty() {
            out += if out.ends_with(['.', '!', '?', '…', '。', '！', '？']) { " " } else { ". " };
        }
        out += t;
    }
    out
}

// ---------- what is on it ----------

/// The lists of numbers and achievements with their ticks.
fn lists(ui: &mut egui::Ui, w: &Win, r: &mut Recap, size: egui::Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let v = ui.visuals().clone();
    ui.painter().rect(rect, 14.0, advancements::panel_fill(&v), advancements::edge(&v), StrokeKind::Inside);
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(14.0)).layout(egui::Layout::top_down(egui::Align::Min)));
    let ui = &mut ui;
    ui.horizontal_wrapped(|ui| {
        for (page, text) in [(Page::Numbers, t!("recap-numbers")), (Page::Feats, t!("world-tab-advancements"))] {
            if chip(ui, r.page == page, &text).clicked() {
                r.page = page;
            }
        }
    });
    ui.add_space(8.0);
    let (n, most, none) = match r.page {
        Page::Numbers => (r.on().len(), numbers::MOST, r.numbers.as_ref().is_some_and(Vec::is_empty).then(|| t!("recap-numbers-none"))),
        Page::Feats => (r.marked.iter().filter(|m| **m).count(), MOST, r.feats.is_empty().then(|| t!("recap-feats-none"))),
    };
    if let Some(none) = none {
        ui.add(egui::Label::new(RichText::new(none).weak()).wrap());
        return;
    }
    let l = ui.add(egui::Label::new(RichText::new(if n < most { t!("recap-picked", n = n, most = most) } else { t!("recap-picked-all", most = most) }).weak()).wrap());
    l.ctx.accesskit_node_builder(l.id, |n| n.set_live(accesskit::Live::Polite));
    ui.add_space(6.0);
    let more = n < most;
    let id = match r.page {
        Page::Numbers => "recap-numbers",
        Page::Feats => "recap-feats",
    };
    egui::ScrollArea::vertical().id_salt(id).auto_shrink(false).roomy(ui, |ui| match r.page {
        Page::Numbers => number_rows(ui, w, r, more),
        Page::Feats => feat_rows(ui, w, r, more),
    });
}

/// A row with a tick: its place, and how it is written. `can`: it may be ticked.
fn row(ui: &mut egui::Ui, high: f32, on: bool, can: bool, name: impl Fn() -> String) -> (Rect, bool, Color32) {
    let live = on || can;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), high), if live { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::selected(accesskit::Role::CheckBox, live, on, name()));
    let v = ui.visuals();
    let ink = if live { v.strong_text_color() } else { v.weak_text_color() };
    if ui.is_rect_visible(rect) {
        let lit = live && (resp.hovered() || keyboard_focus(&resp));
        if lit {
            ui.painter().rect_filled(rect, 8.0, v.widgets.hovered.weak_bg_fill);
        }
        let at = pos2(rect.left() + 16.0, rect.center().y);
        if live {
            tick_box(ui, at, on, lit);
        } else {
            ui.scope(|ui| {
                ui.set_opacity(0.45);
                tick_box(ui, at, on, false);
            });
        }
    }
    let clicked = resp.clicked();
    if live {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    (rect.with_min_x(rect.left() + 38.0).with_max_x(rect.right() - 8.0), clicked, ink)
}

fn number_rows(ui: &mut egui::Ui, w: &Win, r: &mut Recap, more: bool) {
    let Some(all) = r.numbers.clone() else { return waiting(ui, &t!("world-reading")) };
    let shown = r.on();
    ui.spacing_mut().item_spacing.y = 1.0;
    for n in all {
        let on = shown.iter().any(|s| s.what == n.what);
        let (name, value) = (n.name(), n.value());
        let wide = ui.available_width() - 46.0;
        let b = ui.painter().layout_no_wrap(value.clone(), FontId::proportional(15.5), Color32::PLACEHOLDER);
        let a = ui.painter().layout(name.clone(), FontId::proportional(15.5), Color32::PLACEHOLDER, wide - b.size().x - 10.0);
        let (at, clicked, ink) = row(ui, (a.size().y + 14.0).max(34.0), on, more, || format!("{name}: {value}"));
        ui.painter().galley(pos2(at.left(), at.center().y - a.size().y / 2.0), a, ink);
        ui.painter().galley(pos2(at.right() - b.size().x, at.center().y - b.size().y / 2.0), b, ink);
        if clicked {
            if on {
                r.kept.retain(|k| *k != n.what);
            } else {
                r.kept.push(n.what);
            }
            prefs::save_setting(&w.game, prefs::RECAP_NUMBERS, numbers::keep(&r.kept));
        }
    }
}

fn feat_rows(ui: &mut egui::Ui, w: &Win, r: &mut Recap, more: bool) {
    const BADGE: f32 = 36.0;
    ui.spacing_mut().item_spacing.y = 1.0;
    for (f, on) in r.feats.iter().zip(&mut r.marked) {
        let wide = ui.available_width() - 46.0 - BADGE - 10.0;
        let day = f.day();
        let about = if f.from.is_empty() || day.is_empty() { format!("{day}{}", f.from) } else { t!("recap-feat-from", day = day, mod = f.from.clone()) };
        let a = ui.painter().layout(f.title.clone(), FontId::proportional(15.5), Color32::PLACEHOLDER, wide);
        let b = ui.painter().layout(about.clone(), FontId::proportional(13.0), Color32::PLACEHOLDER, wide);
        let high = a.size().y + b.size().y;
        let (at, clicked, ink) = row(ui, (high + 12.0).max(46.0), *on, more, || sentences(&[&f.title, &about]));
        if clicked {
            *on = !*on;
        }
        if !ui.is_rect_visible(at) {
            continue;
        }
        let spot = pos2(at.left() + BADGE / 2.0, at.center().y);
        feats::badge(ui.painter(), &w.things.icons, &w.advancements, spot, BADGE, f);
        let (left, top) = (at.left() + BADGE + 10.0, at.center().y - high / 2.0);
        let under = top + a.size().y;
        ui.painter().galley(pos2(left, top), a, ink);
        ui.painter().galley(pos2(left, under), b, ui.visuals().weak_text_color());
    }
}

// ---------- the backgrounds ----------

fn backs(ui: &mut egui::Ui, w: &mut Win, r: &mut Recap, total: f32) {
    as_heading(&ui.label(RichText::new(t!("recap-back")).size(17.0)), 2);
    ui.add_space(8.0);
    const APART: f32 = 14.0;
    let row = if total >= 780.0 { 6 } else { 3 };
    let wide = ((total - APART * (row as f32 - 1.0)) / row as f32).floor();
    let words: Vec<_> = r.backs.iter().map(|b| words(ui, r, b, wide)).collect();
    let picture = (wide * 0.46).clamp(64.0, 108.0).round();
    let high = picture + 8.0 + words.iter().map(|t| t.0.size().y + t.1.size().y).fold(0.0, f32::max);
    let mut clicked = None;
    let mut all = r.backs.iter().zip(words).peekable();
    while all.peek().is_some() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = APART;
            for (b, (name, about)) in all.by_ref().take(row) {
                let (rect, resp) = ui.allocate_exact_size(vec2(wide, high), Sense::click());
                let (on, own) = (r.chosen == Some(b.what), matches!(b.what, What::Own | What::Shot));
                let said = sentences(&[name.text(), about.text()]);
                let can = own || b.px.is_some();
                resp.widget_info(|| if own && b.px.is_none() { egui::WidgetInfo::labeled(accesskit::Role::Button, can, said.clone()) } else { egui::WidgetInfo::selected(accesskit::Role::RadioButton, can, on, said.clone()) });
                tile(ui, r, b, Rect::from_min_size(rect.min, vec2(wide, picture)), on, resp.hovered() || keyboard_focus(&resp));
                let v = ui.visuals();
                let at = pos2(rect.left(), rect.top() + picture + 8.0);
                let under = at + vec2(0.0, name.size().y);
                ui.painter().galley(at, name, v.strong_text_color());
                ui.painter().galley(under, about, v.weak_text_color());
                if resp.clicked() && can {
                    clicked = Some((b.what, b.px.is_some() && !on));
                }
                resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        });
        if all.peek().is_some() {
            ui.add_space(10.0);
        }
    }
    if let Some(why) = r.bad.as_ref().map(|e| t!("recap-shot-bad", error = e.clone())).or_else(|| r.flat.then(|| t!("recap-no-3d"))) {
        ui.add_space(8.0);
        let l = ui.add(egui::Label::new(RichText::new(why).color(ui.visuals().warn_fg_color)).wrap());
        l.ctx.accesskit_node_builder(l.id, |n| n.set_live(accesskit::Live::Polite));
    }
    if clicked.is_some() {
        r.bad = None; // the screenshot that did not open is not wanted any more
    }
    match clicked {
        // One taken before is shown again; a click on the one shown takes another.
        Some((what, true)) | Some((what @ (What::Place(_) | What::Map), _)) => r.chosen = Some(what),
        Some((What::Own, false)) => own::start(w, r),
        Some((What::Shot, false)) => r.pick = !r.picking,
        None => {}
    }
}

/// What a background is called, and what it is.
fn words(ui: &egui::Ui, r: &Recap, b: &Back, wide: f32) -> (Arc<egui::Galley>, Arc<egui::Galley>) {
    let you = if r.whose.as_ref().is_some_and(|p| p.you) { "yes" } else { "no" };
    let alone = if r.whose.as_ref().is_some_and(|p| p.you && p.alone) { "yes" } else { "no" };
    let place = |p: &str, a: &str| (t!("recap-place", place = p), t!("recap-place-about", place = a, you = you));
    let (name, about) = match b.what {
        What::Place(Kind::Home) => place("home", "home"),
        What::Place(Kind::Start) => place("start", "start"),
        What::Place(Kind::Loved) => (t!("recap-place", place = "loved"), t!("recap-loved-about", alone = alone)),
        What::Place(Kind::Last) => place("last", "last"),
        What::Map => place("map", if r.backs.iter().any(|b| b.what == What::Place(Kind::Home)) { "map-home" } else { "map" }),
        What::Own => (t!("recap-own"), t!("recap-own-about")),
        What::Shot => (t!("recap-shot"), t!("recap-shot-about")),
    };
    let lay = |t: String, size: f32| ui.painter().layout(t, FontId::proportional(size), Color32::PLACEHOLDER, wide);
    (lay(name, 15.5), lay(about, 13.5))
}

fn tile(ui: &egui::Ui, r: &Recap, b: &Back, rect: Rect, on: bool, lit: bool) {
    let (p, v) = (ui.painter(), ui.visuals());
    if let (Some(t), true) = (&r.strip, b.px.is_some()) {
        // Its cell of the strip, cut to the tile's shape; half a pixel in, not to take of the one beside.
        let [w, h] = SMALL.map(|v| v as f32);
        let high = (w * rect.height() / rect.width()).min(h);
        let cell = Rect::from_center_size(pos2(b.what.slot() as f32 * w + w / 2.0, h / 2.0), vec2(w - 1.0, high - 1.0));
        let uv = Rect::from_min_max(pos2(cell.left() / (w * 6.0), cell.top() / h), pos2(cell.right() / (w * 6.0), cell.bottom() / h));
        egui::Image::from_texture((t.id(), rect.size())).uv(uv).corner_radius(12.0).paint_at(ui, rect);
    } else if matches!(b.what, What::Own | What::Shot) {
        if lit {
            p.rect_filled(rect, 12.0, v.widgets.hovered.weak_bg_fill);
        }
        let mut path = Vec::new();
        egui::epaint::tessellator::path::rounded_rectangle(&mut path, egui::epaint::RoundedRect::new(rect.shrink(0.5), egui::CornerRadius::same(12)));
        path.extend(path.first().copied());
        p.extend(egui::Shape::dashed_line(&path, Stroke::new(1.0, v.weak_text_color()), 4.0, 4.0));
        if b.what == What::Own {
            p.text(rect.center(), egui::Align2::CENTER_CENTER, "3D", FontId::proportional(22.0), v.text_color());
        } else {
            icons::paint(p, Rect::from_center_size(rect.center(), vec2(30.0, 30.0)), Icon::Picture, v.text_color());
        }
        return;
    } else {
        p.rect_filled(rect, 12.0, v.widgets.inactive.weak_bg_fill);
    }
    let edge = if on { Stroke::new(3.0, *crate::ui::GREEN) } else if lit { Stroke::new(2.0, v.widgets.hovered.fg_stroke.color) } else { advancements::edge(v) };
    p.rect_stroke(rect, 12.0, edge, StrokeKind::Inside);
}

// ---------- at the foot ----------

fn foot(ui: &mut egui::Ui, r: &mut Recap) {
    let before = r.look.right;
    let right = std::cell::Cell::new(None);
    let can = r.press.is_some() && r.out.is_none() && r.print.is_some() && !(r.looking && r.chosen.is_none());
    let room = ui.available_width();
    let place = r.chosen().filter(|b| matches!(b.what, What::Place(_)) && b.left == 0).map(|b| b.what);
    let (mut other, mut hour) = (false, None);
    let said = r.said.is_some();
    let tall = ui.spacing().interact_size.y;
    r.look.right = crate::ui::sides_of(
        ui,
        before,
        tall,
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if let Some(b) = place.and_then(|p| r.back(p)) {
                let now = b.look.and_then(|l| l.1);
                if b.sides(now).len() > 1 {
                    other = ui.button(t!("recap-other")).clicked();
                }
                let hours = b.hours();
                if let Some(now) = now.filter(|_| hours.len() > 1) {
                    let name = t!("recap-hour", hour = now.id());
                    let list = egui::ComboBox::from_id_salt("recap-hour").selected_text(name.clone()).roomy(ui, |ui| {
                        for h in hours {
                            if ui.selectable_label(h == now, t!("recap-hour", hour = h.id())).clicked() {
                                hour = Some(h);
                            }
                        }
                    });
                    name_for_reader(&list.response, || t!("recap-hour-is", hour = name));
                }
            }
            if said && ui.available_width() > 240.0 {
                done(ui, r);
            }
        },
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let copy = ui.add_enabled(can, egui::Button::new((icons::atom(Icon::Copy, 16.0), t!("recap-copy"))));
            let save = ui.add_enabled(can, green_button(Icon::Down, 16.0, t!("recap-save")));
            right.set(copy.clicked().then_some(true).or(save.clicked().then_some(false)));
        },
    );
    if (before - r.look.right).abs() > 0.5 {
        ui.ctx().request_discard("the foot's buttons measured");
    }
    if said && room < before + 560.0 {
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| done(ui, r));
    }
    if let Some(copy) = right.get() {
        (r.out, r.said) = (Some(copy), None);
        ui.ctx().request_repaint();
    }
    if let Some(b) = place.and_then(|p| r.back_mut(p)) {
        if other {
            b.other_side();
        }
        if let Some(h) = hour {
            b.at_hour(h);
        }
    }
}

/// What came of copying or saving it.
fn done(ui: &mut egui::Ui, r: &Recap) {
    let (text, path) = match &r.said {
        Some(Said::Copied) => (t!("recap-copied"), None),
        Some(Said::Saved(p)) => (t!("recap-saved", file = crate::game::changes::name(p)), Some(p)),
        Some(Said::Failed(e)) => (t!("recap-save-failed", error = e.clone()), None),
        None => return,
    };
    let bad = matches!(r.said, Some(Said::Failed(_)));
    let show = path.is_some().then(|| t!("recap-show"));
    // The words take what the button leaves.
    let button = show.as_ref().map_or(0.0, |s| ui.painter().layout_no_wrap(s.clone(), FontId::proportional(15.0), Color32::WHITE).size().x + 50.0);
    ui.scope(|ui| {
        ui.set_max_width((ui.available_width() - button).max(120.0));
        let color = if bad { ui.visuals().warn_fg_color } else { ui.visuals().text_color() };
        let l = ui.add(egui::Label::new(RichText::new(text).size(14.0).color(color)).wrap());
        l.ctx.accesskit_node_builder(l.id, |n| n.set_live(accesskit::Live::Polite));
    });
    if let (Some(show), Some(path)) = (show, path)
        && ui.button(show).clicked()
    {
        crate::os::reveal(path);
    }
}
