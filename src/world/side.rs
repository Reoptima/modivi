//! The world window's side of the map (`world/mod.rs`): the players, the marks, the structures, what is worth keeping
//! and the players' traces, each a list that folds. A section's title, with its icon and how many are in it; under it one
//! thing a row: its sign as on the map, its name, how many at the right, the whole row to click; the players as cards.
//! The card of the chunk clicked: `world/card.rs`.

use super::layers::{self, Sign, sign};
use super::view3d;
use super::{View, Win, dim_name, find, finds_text, mark_text, minutes_text, things, things_view};
use crate::ui::icons::Icon;
use crate::ui::*;
use crate::world::chunk;
use crate::world::marks::{self, Kind, Mark};
use eframe::egui::{self, Color32, Rect, RichText, Sense, pos2, vec2};

/// How high a row is, and a section's title.
const ROW: f32 = 30.0;
const TITLE: f32 = 38.0;
/// The room of a fold's arrow, and of a sign, at the left of a row.
const ARROW: f32 = 18.0;
const SIGN: f32 = 26.0;

/// Draws a picture.
type Paint<'a> = &'a dyn Fn(&egui::Painter, Rect);

/// What a row says and how it stands.
#[derive(Default)]
pub(super) struct Line<'a> {
    pub depth: usize,           // how far in
    pub fold: Option<bool>,     // it opens and closes: whether it is open
    pub sign: Option<Sign>,
    pub paint: Option<Paint<'a>>, // or a picture in its place
    pub text: &'a str,
    pub strong: bool,
    pub count: Option<usize>,   // at the right
    pub right: Option<&'a str>, // or words there
    pub on: bool,               // it is the one shown
    pub tip: Option<String>,
}

/// What of a row was clicked.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Hit {
    Fold,
    Row,
}

/// A row of a list: its arrow, its sign, its words, how many. A stop of Tab: Enter does what a click does, the arrow keys to
/// the right and left open and close it.
pub(super) fn line(ui: &mut egui::Ui, l: &Line) -> Option<Hit> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let said = l.count.map(|n| n.to_string()).or(l.right.map(str::to_string)).map_or(l.text.to_string(), |n| format!("{}, {n}", l.text));
    match l.fold {
        Some(open) => resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, &said)),
        None => resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, l.on, &said)),
    }
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let v = ui.visuals().clone();
        let p = ui.painter();
        if l.on {
            p.rect_filled(rect, 6.0, chosen_fill(&v));
        } else if resp.hovered() || resp.has_focus() {
            p.rect_filled(rect, 6.0, v.widgets.hovered.weak_bg_fill);
        }
        let x = rect.left() + 4.0 + l.depth as f32 * 14.0;
        if let Some(open) = l.fold {
            let color = if resp.hovered() { v.strong_text_color() } else { v.weak_text_color() };
            fold_arrow(p, Rect::from_center_size(pos2(x + ARROW / 2.0 - 1.0, rect.center().y), vec2(9.0, 9.0)), open, color);
        }
        let mut left = x + ARROW;
        if let Some(s) = l.sign {
            layers::paint_sign(p, pos2(left + SIGN / 2.0 - 3.0, rect.center().y), s);
            left += SIGN;
        }
        if let Some(paint) = l.paint {
            paint(p, Rect::from_center_size(pos2(left + SIGN / 2.0 - 3.0, rect.center().y), vec2(20.0, 20.0)));
            left += SIGN;
        }
        let font = egui::TextStyle::Body.resolve(ui.style());
        let number = l.count.map(|n| n.to_string()).or(l.right.map(str::to_string)).map(|s| p.layout_no_wrap(s, font.clone(), v.weak_text_color()));
        let room = rect.right() - left - 8.0 - number.as_ref().map_or(0.0, |g| g.size().x + 12.0);
        let color = if l.on { *GREEN } else if l.strong { v.strong_text_color() } else { v.text_color() };
        let mut job = egui::text::LayoutJob::simple_singleline(l.text.to_string(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(40.0));
        let words = p.layout_job(job);
        p.galley(pos2(left, rect.center().y - words.size().y / 2.0), words, color);
        if let Some(g) = number {
            p.galley(pos2(rect.right() - 8.0 - g.size().x, rect.center().y - g.size().y / 2.0), g, v.weak_text_color());
        }
    }
    let on_arrow = l.fold.is_some() && resp.interact_pointer_pos().is_some_and(|p| p.x < rect.left() + 4.0 + l.depth as f32 * 14.0 + ARROW);
    let turned = resp.has_focus()
        && l.fold.is_some_and(|open| ui.input(|i| i.key_pressed(if open { egui::Key::ArrowLeft } else { egui::Key::ArrowRight })));
    let clicked = resp.clicked();
    if let Some(t) = &l.tip {
        resp.tip(t);
    }
    if turned || (clicked && on_arrow) {
        return Some(Hit::Fold);
    }
    clicked.then_some(Hit::Row)
}

/// A thin line between parts of a list.
pub(super) fn apart(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, ui.visuals().widgets.noninteractive.bg_stroke);
}

/// A section beside the map that folds: a click on its title opens or closes it (remembered while Modivi runs). Its icon, its
/// name, how many are in it.
fn fold(ui: &mut egui::Ui, key: &str, icon: Icon, title: &str, count: Option<usize>, open: bool, body: impl FnOnce(&mut egui::Ui)) {
    let id = ui.make_persistent_id(key);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), TITLE), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, state.is_open(), title));
    as_heading(&resp, 3);
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        state.toggle(ui);
    }
    let v = ui.visuals().clone();
    let p = ui.painter();
    if resp.hovered() || resp.has_focus() {
        p.rect_filled(rect, 8.0, v.widgets.hovered.weak_bg_fill);
    }
    let at = pos2(rect.left() + 20.0, rect.center().y);
    p.circle_filled(at, 14.0, crate::ui::soft(*GREEN, 0.16));
    crate::ui::icons::paint(p, Rect::from_center_size(at, vec2(18.0, 18.0)), icon, *GREEN);
    let name = p.layout_no_wrap(title.to_string(), egui::FontId::proportional(16.0), v.strong_text_color());
    p.galley(pos2(rect.left() + 42.0, rect.center().y - name.size().y / 2.0), name, v.strong_text_color());
    fold_arrow(p, Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(10.0, 10.0)), state.is_open(), v.weak_text_color());
    if let Some(n) = count {
        let g = p.layout_no_wrap(n.to_string(), egui::TextStyle::Body.resolve(ui.style()), v.weak_text_color());
        p.galley(pos2(rect.right() - 28.0 - g.size().x, rect.center().y - g.size().y / 2.0), g, v.weak_text_color());
    }
    state.show_body_unindented(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        body(ui);
        ui.add_space(6.0);
    });
}

/// The side of the map: only what is in the world, each a list that folds (the controls are over the map).
pub(super) fn map_side(ui: &mut egui::Ui, w: &mut Win) {
    match &w.dims {
        None => {
            crate::ui::spinner(ui);
        }
        Some(d) if d.is_empty() => hint(ui, &t!("world_side-no-land")),
        Some(_) => lists(ui, w),
    }
}

/// Whether the dimension shown has structures «Постройки» lists (`find::structures_list`).
pub(super) fn structures_shown(w: &Win) -> bool {
    w.map.as_ref().is_some_and(|map| map.areas.values().flat_map(|a| a.starts.iter()).any(|(_, bb)| layers::shows(w, map, bb)))
}

/// The lists beside the map, each folding: players, marks, structures, what is worth keeping, the players' traces.
fn lists(ui: &mut egui::Ui, w: &mut Win) {
    // The players: where each is, a click shows them.
    let players = w.layer.players.clone();
    if !players.is_empty() {
        fold(ui, "world-players", Icon::Friends, &t!("world_side-players"), Some(players.len()), true, |ui| players_list(ui, w, &players));
    }
    traders_list(ui, w);
    mobs_list(ui, w);
    let Some(map) = w.map.as_mut() else { return };
    let here: Vec<Mark> = w.layer.marks.iter().filter(|m| m.dim == map.dim.id && m.kind != Kind::Player).cloned().collect();
    if !here.is_empty() {
        fold(ui, "world-marks", Icon::Pin, &t!("world_side-marks"), Some(here.len()), false, |ui| {
            for m in &here {
                let text = format!("{} · {} {}", mark_text(m), m.x, m.z);
                let row = Line { sign: Some(layers::mark_sign(m)), text: &text, tip: Some(t!("world_side-player-go")), ..Default::default() };
                if line(ui, &row).is_some() {
                    map.go_to(View { x: m.x as f64, z: m.z as f64, scale: map.target().scale.max(1.0) }, super::map::FLY);
                }
            }
        });
    }
    // Only when it has something to list: the kinds are of the structures shown (in fair play those players came near,
    // `find::kinds_of`); spawners are not among them. Else a section opens on nothing.
    if structures_shown(w) {
        let kinds = find::kinds_known(w);
        fold(ui, "world-structures", Icon::Home, &t!("world_side-structures"), (kinds > 0).then_some(kinds), false, |ui| find::structures_list(ui, w));
    }
    if w.map.is_none() {
        return;
    }
    // What is worth keeping, as the world is read (in fair play where players came near); the chests players opened
    // apart: kept, but not "worth keeping".
    let counts = layers::finds_by_kind(w);
    let opened = (chunk::OPENED.trailing_zeros()) as usize;
    let plain = |ui: &mut egui::Ui, bit: u8, text: &str, n: usize| {
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            sign(ui, Sign::Finds(bit));
            ui.label(text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                ui.label(RichText::new(n.to_string()).weak());
            });
        });
    };
    if counts.iter().enumerate().any(|(k, &c)| c > 0 && k != opened) && !layers::hides_finds(w) {
        let all = counts.iter().enumerate().filter(|(k, _)| *k != opened).map(|c| c.1).sum();
        fold(ui, "world-finds", Icon::Cube, &t!("world-finds"), Some(all), false, |ui| {
            hint(ui, &t!("world-finds.text"));
            for (k, &c) in counts.iter().enumerate().filter(|(k, c)| **c > 0 && *k != opened) {
                plain(ui, 1 << k, &finds_text(1 << k).join(""), c);
            }
        });
    }
    if counts[opened] > 0 {
        fold(ui, "world-traces", Icon::Clock, &t!("world_side-traces"), Some(counts[opened]), false, |ui| {
            hint(ui, &t!("world_side-opened-line.text"));
            plain(ui, chunk::OPENED, &finds_text(chunk::OPENED).join(""), counts[opened]);
        });
    }
}

/// The traders of the dimension shown by their work — a chip each, on the map too while it is chosen — and those of the work
/// chosen, each a line: a click goes there and opens what they offer.
fn traders_list(ui: &mut egui::Ui, w: &mut Win) {
    things::want(w, false);
    things::prepare(w);
    let Some(here) = w.map.as_ref().map(|m| m.dim.id.clone()) else { return };
    let all: Vec<(things::Spot, String)> = things::all_traders(w).into_iter().filter(|(s, _)| w.things.dim(s.dim) == here).map(|(s, c)| (s, c.into())).collect();
    if all.is_empty() {
        return;
    }
    fold(ui, "world-traders", Icon::Gem, &t!("world_things-group-traders"), Some(all.len()), false, |ui| {
        let mut works: Vec<(String, usize)> = Vec::new();
        for (_, work) in &all {
            match works.iter_mut().find(|x| x.0 == *work) {
                Some(x) => x.1 += 1,
                None => works.push((work.clone(), 1)),
            }
        }
        works.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for (work, n) in &works {
                let on = w.layers.work.as_ref() == Some(work);
                if things_view::work_chip(ui, w, work, *n, on).clicked() {
                    chosen = Some(if on { None } else { Some(work.clone()) });
                }
            }
        });
        if let Some(c) = chosen {
            w.layers.traders |= c.is_some();
            w.layers.work = c;
        }
        let Some(work) = w.layers.work.clone().filter(|c| works.iter().any(|x| x.0 == *c)) else {
            hint(ui, &t!("world_side-traders-chips"));
            return;
        };
        ui.add_space(2.0);
        let spots: Vec<things::Spot> = things::near_first(w, all.into_iter().filter(|x| x.1 == work).map(|x| x.0).collect());
        const SHOWN: usize = 60;
        let mut go = None;
        for s in spots.iter().take(SHOWN) {
            let text = things_view::trader_line(w, s);
            let at = find::spot_far(w, s);
            let paint = |p: &egui::Painter, r: Rect| things_view::paint_place(p, w, r, s);
            if line(ui, &Line { paint: Some(&paint), text: &text, right: Some(&at), tip: Some(t!("world_trader_view-click")), ..Default::default() }).is_some() {
                go = Some(s.clone());
            }
        }
        if spots.len() > SHOWN {
            hint(ui, &t!("world_map-3d-more", n = spots.len() - SHOWN));
        }
        if let Some(s) = go {
            things_view::show_one(w, &s, None);
            super::trader_view::open(w, &s);
        }
    });
}

/// The mobs by their kinds, those with a name and pets first: a click lights all of a kind.
fn mobs_list(ui: &mut egui::Ui, w: &mut Win) {
    let Some(n) = things::herd(w).filter(|n| *n > 0) else { return };
    fold(ui, "world-mobs", Icon::Paw, &t!("world_things-group-mobs"), Some(n), false, |ui| {
        hint(ui, &t!("world_find-structures-tip"));
        let shown = find::lit_lot(&w.find).map(|l| l.0.key.clone());
        let mut light = None;
        const SHOWN: usize = 200;
        let lots = things::herd_lines(w);
        for (l, k) in lots.iter().take(SHOWN) {
            let paint = |p: &egui::Painter, r: Rect| w.things.icons.paint(p, r, &l.face, &l.name);
            let count = (l.of != things::Of::Named || l.n > 1).then_some(l.n as usize);
            let on = shown.as_ref() == Some(&l.key);
            if line(ui, &Line { paint: Some(&paint), text: &l.name, count, on, ..Default::default() }).is_some() {
                light = Some((on, *k));
            }
        }
        if lots.len() > SHOWN {
            hint(ui, &t!("world_map-3d-more", n = lots.len() - SHOWN));
        }
        match light {
            Some((true, _)) => find::put_out(&mut w.find),
            Some((false, k)) => {
                if let Some(l) = things::herd_lot(w, k) {
                    find::light_lot(w, l, 0);
                }
            }
            None => {}
        }
    });
}

/// The players, a card each: who, where and when; showing them on the map, what they carry, what their files tell. Of a
/// server's hundreds those seen last; the search finds the others by name.
fn players_list(ui: &mut egui::Ui, w: &mut Win, players: &[marks::Player]) {
    const SHOWN: usize = 60;
    let ids: Vec<String> = w.dims.as_ref().map_or_else(Vec::new, |d| d.iter().map(|d| d.id.clone()).collect());
    for p in players.iter().take(SHOWN) {
        let name = if p.name.is_empty() { t!("world-player-unknown") } else { p.name.clone() };
        let v = ui.visuals().clone();
        egui::Frame::new().fill(v.faint_bg_color).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(10.0).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                if let Sign::Player(color) = Sign::player(&p.name) {
                    ui.painter().circle(r.center(), 16.0, color, egui::Stroke::new(2.0, Color32::WHITE));
                    let dark = color.r() as u32 * 3 + color.g() as u32 * 6 + color.b() as u32 > 1400;
                    let on = if dark { Color32::BLACK } else { Color32::WHITE };
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, first_letter(&name), egui::FontId::proportional(16.0), on);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(egui::Label::new(RichText::new(&name).strong().size(16.0)).truncate());
                    let place = t!("world_side-player-place", place = dim_name(&p.dim), x = p.pos[0].floor() as i64, z = p.pos[2].floor() as i64);
                    ui.add(egui::Label::new(RichText::new(place).weak()).truncate());
                    ui.add(egui::Label::new(RichText::new(t!("world_side-player-seen", when = ago(crate::time::now().saturating_sub(p.seen)))).weak()).truncate());
                });
            });
            let open = w.player.as_ref().is_some_and(|(u, _)| *u == p.uuid);
            ui.horizontal(|ui| {
                let button = |ui: &mut egui::Ui, icon: Icon, text: &str| ui.add(egui::Button::new((crate::ui::icons::atom(icon, 15.0), text.to_string())).min_size(vec2(0.0, 28.0)));
                if button(ui, Icon::Books, &t!("world_side-player-things")).tip(t!("world_side-player-things.tip")).clicked() {
                    view3d::look_into(w, view3d::At::Player(p.uuid.clone()), false, false);
                }
                let more = egui::Button::new(if open { t!("world_side-player-less") } else { t!("world_side-more") });
                if ui.add(more.min_size(vec2(0.0, 28.0))).clicked() {
                    w.player = if open { None } else { Some((p.uuid.clone(), marks::details(&w.dir, p))) };
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if super::map::square(ui, Some(Icon::Target), "", &t!("world_side-player-go")).clicked() {
                        show_player(w, p, &ids);
                    }
                });
            });
            if let Some((_, d)) = w.player.as_ref().filter(|(u, _)| *u == p.uuid) {
                player_card(ui, d);
            }
        });
        ui.add_space(4.0);
    }
    if players.len() > SHOWN {
        hint(ui, &t!("world_map-3d-more", n = players.len() - SHOWN));
    }
}

/// The map goes to a player: in this dimension at once, in another once it is shown.
fn show_player(w: &mut Win, p: &marks::Player, dims: &[String]) {
    let Some(map) = w.map.as_mut() else { return };
    if p.dim == map.dim.id {
        map.go_to(View { x: p.pos[0], z: p.pos[2], scale: map.target().scale.max(1.0) }, super::map::FLY);
    } else if let Some(k) = dims.iter().position(|d| *d == p.dim) {
        w.go = Some((k, Some(View { x: p.pos[0], z: p.pos[2], scale: map.view.scale.max(1.0) })));
    }
}

/// What a player's files tell: their game mode, time in the world, ways gone, blocks mined, fights, experience: each with its
/// picture.
fn player_card(ui: &mut egui::Ui, d: &marks::Details) {
    let mut lines: Vec<(Icon, String)> = Vec::new();
    if let Some(m) = d.mode {
        lines.push((Icon::Heart, t!("world_side-player-mode", mode = m)));
    }
    if d.played > 0 {
        lines.push((Icon::Clock, t!("world_side-player-played", time = minutes_text(d.played))));
    }
    if d.went > 0 {
        lines.push((Icon::Map, t!("world_side-player-went", km = format!("{:.1}", d.went as f64 / 100_000.0))));
    }
    if d.mined > 0 {
        lines.push((Icon::Cube, t!("world_side-player-mined", n = d.mined, diamonds = d.diamonds)));
    }
    if d.kills > 0 || d.deaths > 0 {
        lines.push((Icon::Bolt, t!("world_side-player-fights", kills = d.kills, deaths = d.deaths)));
    }
    lines.push((Icon::Star, t!("world_side-player-level", n = d.level)));
    ui.add_space(4.0);
    for (icon, text) in lines {
        ui.horizontal_top(|ui| {
            crate::ui::icons::show(ui, icon, 16.0, GREEN);
            ui.add(egui::Label::new(text).wrap());
        });
    }
}
