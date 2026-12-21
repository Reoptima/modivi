//! What finding tells of things, traders and mobs: the card beside its list, the badges of the lot lit on the map (those that
//! would cover each other as one, with how many), the plate that goes from one place to the next, and going there — on the map
//! and in 3D, looking right at it.

use super::find::{self, spot_at};
use super::layers::{self, Sign};
use super::map::{self, plate, to_screen};
use super::stack::Stack;
use super::things::{self, Is, Lot, Of, Spot};
use super::trade::Trader;
use super::{Tab, View, Win, trader_view, view3d};
use crate::ui::icons::Icon;
use crate::ui::*;
use crate::world::census::What;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, pos2, vec2};
use std::collections::HashMap;
use std::sync::Arc;

/// A badge's radius, and how near two are one.
const BADGE: f32 = 14.0;
const CELL: f32 = 38.0;
/// How wide the card is.
const CARD: f32 = 318.0;
/// How long one is on a line before what is in its place is read (seconds).
const REST: f64 = 0.15;
/// How near the map comes to a place (points a block).
const NEAR: f64 = 4.0;

/// The colours of the rings: of things, of traders, of mobs.
const THING: Color32 = Color32::from_rgb(0xE8, 0xC1, 0x5A);
pub(super) const TRADER: Color32 = Color32::from_rgb(0x4C, 0xB4, 0x64);
pub(super) const MOB: Color32 = Color32::from_rgb(0x86, 0xB6, 0xF0);
const FILL: Color32 = Color32::from_rgb(0x3B, 0x42, 0x4C);

pub(super) fn ring(s: &Spot) -> Color32 {
    match s.what {
        Is::Holder(_) => THING,
        Is::Trader => TRADER,
        Is::Mob => MOB,
    }
}

/// What stands for a place, small: the chest's picture, the player's sign.
pub(super) fn paint_place(p: &egui::Painter, w: &Win, r: Rect, s: &Spot) {
    match (things::face(w, s), s.what) {
        (Some(f), _) => w.things.icons.paint(p, r, &f, &things::place(w, s)),
        (None, Is::Holder(What::Player)) => {
            let name = things::holder(w, s).map(|h| w.things.census.name(h.id).to_string()).and_then(|id| w.layer.players.iter().find(|p| p.uuid == id).map(|p| p.name.clone())).unwrap_or_default();
            layers::paint_sign(p, r.center(), Sign::player(&name));
        }
        _ => crate::ui::icons::paint(p, r, Icon::Cube, *GREEN),
    }
}

// ---------- going there ----------

/// Goes to a place: in the view shown, on the map or in 3D.
pub(super) fn go(w: &mut Win, s: &Spot) {
    if w.solid.open.is_some() { to_solid(w, s) } else { to_map(w, s) }
}

/// The map at it, near.
pub(super) fn to_map(w: &mut Win, s: &Spot) {
    let dim = w.things.dim(s.dim).to_string();
    let (x, z) = middle(s);
    if w.solid.open.is_some() {
        view3d::leave(w);
    }
    let k = w.dims.as_ref().and_then(|d| d.iter().position(|d| d.id == dim));
    // At what height it is seen: fair play has no cuts under the land.
    if !w.fair.on {
        w.things.level = w.dims.as_ref().and_then(|d| d.get(k?)).map(|d| Level { dir: d.dir.clone(), dim: d.id.clone(), at: s.at });
    }
    let Some(map) = w.map.as_mut() else { return };
    map.picked = None;
    let view = View { x, z, scale: map.target().scale.max(NEAR) };
    if map.dim.id == dim {
        map.go_to(view, map::FLY);
    } else if let Some(k) = k {
        w.go = Some((k, Some(view)));
    }
}

/// Where the map is to be cut to show a place: asked of the land there, in the background.
pub(super) struct Level {
    dir: std::path::PathBuf,
    dim: String,
    at: [f32; 3],
}

pub(crate) struct Cut {
    pub(super) dim: String,
    pub(super) at: [f32; 3],
    pub(super) slice: Option<i32>,
}

impl Level {
    pub(super) fn find(self) -> Cut {
        let [x, y, z] = self.at.map(|v| v.floor() as i32);
        let under = self.dim == super::marks::NETHER || super::draw::underground(&self.dir, x, y, z);
        Cut { slice: under.then_some(y + 1), dim: self.dim, at: self.at }
    }
}

/// It is known: the map is cut there, if it is still what one looks at. What it was before comes back once nothing is lit.
pub(super) fn cut(w: &mut Win, c: Cut) {
    let now = find::lit_lot(&w.find).and_then(|(l, at)| l.spots.get(at)).is_some_and(|s| s.at == c.at);
    let Some(map) = w.map.as_mut().filter(|m| m.dim.id == c.dim && now && !w.fair.on) else { return };
    if map.slice != c.slice {
        // Moved by hand since: that is what comes back.
        let was = w.find.before.filter(|b| b.1 == map.slice).map_or(map.slice, |b| b.0);
        w.find.before = Some((was, c.slice));
        map.slice = c.slice;
        (map.dirty, map.requeue) = (true, true);
    }
}

/// Fair play came on: what was found without it goes out of sight.
pub(super) fn fair_on(w: &mut Win) {
    if find::lit_lot(&w.find).is_some() {
        find::put_out(&mut w.find);
    }
    find::fair_on(w); // the spawners, a kind of structure, a biome
    (w.find.before, w.things.index) = (None, None);
    (w.trader, w.foresee.shown, w.foresee.at) = (None, None, None);
    view3d::shut_found(w);
}

/// The 3D view looking right at it.
pub(super) fn to_solid(w: &mut Win, s: &Spot) {
    let dim = w.things.dim(s.dim).to_string();
    let (x, z) = middle(s);
    let k = w.dims.as_ref().and_then(|d| d.iter().position(|d| d.id == dim));
    let Some(map) = w.map.as_mut() else { return };
    map.picked = None;
    let at = match s.what {
        Is::Holder(What::Block | What::Frame) => s.at.map(|v| v.floor() + 0.5),
        _ => [s.at[0], s.at[1] + 0.9, s.at[2]],
    };
    w.solid.aim = Some((dim.clone(), at));
    if map.dim.id != dim {
        w.panel = false;
        if let Some(k) = k {
            let view = View { x, z, scale: map.target().scale };
            w.go = Some((k, Some(view)));
        }
        if w.solid.open.is_none() {
            w.solid.wanted = true; // opened once that dimension is shown
        }
    } else if w.solid.open.is_none() {
        view3d::open(w, Some(((x.floor() as i32) >> 4, (z.floor() as i32) >> 4)));
    }
}

fn middle(s: &Spot) -> (f64, f64) {
    let add = if matches!(s.what, Is::Holder(What::Block)) { 0.5 } else { 0.0 };
    (s.at[0] as f64 + add, s.at[2] as f64 + add)
}

/// A place that may not be of the lot lit is shown: lit by itself then.
pub(super) fn show_one(w: &mut Win, s: &Spot, solid: Option<bool>) {
    if find::lit_lot(&w.find).and_then(|(l, at)| l.spots.get(at)) != Some(s) {
        let lot = things::alone(w, s);
        find::light_lot(w, lot, 0);
    }
    match solid {
        Some(true) => to_solid(w, s),
        Some(false) => to_map(w, s),
        None => {}
    }
}

/// Whether there is something to open there.
pub(super) fn opens(s: &Spot) -> bool {
    matches!(s.what, Is::Trader | Is::Holder(What::Block | What::Player | What::Ender))
}

/// A place of the lot lit was clicked: it is the one gone to, and opens.
pub(super) fn chosen(w: &mut Win, k: usize) {
    let Some(lot) = find::lit_lot(&w.find).map(|l| l.0.clone()) else { return };
    w.find.set_at(k);
    if let Some(s) = lot.spots.get(k).filter(|s| opens(s)) {
        open(w, s, Some(&lot));
    }
}

/// The window of what is there: a container's or a player's, the lot's things ringed; a trader's.
pub(super) fn open(w: &mut Win, s: &Spot, lot: Option<&Lot>) {
    let marked: Vec<Stack> = lot.map_or_else(Vec::new, |l| l.kinds.iter().filter_map(|&k| w.things.census.kinds.get(k as usize).cloned()).collect());
    match look(w, s) {
        Some((at, dim)) => view3d::look_marked(w, at, dim, marked),
        None if s.what == Is::Trader => trader_view::open(w, s),
        None => {}
    }
}

fn look(w: &Win, s: &Spot) -> Option<(view3d::At, std::path::PathBuf)> {
    let dim = w.dims.as_ref()?.iter().find(|d| d.id == w.things.dim(s.dim))?.dir.clone();
    let h = things::holder(w, s)?;
    match h.what {
        What::Block => Some((view3d::At::Block(h.block()), dim)),
        What::Player | What::Ender => Some((view3d::At::Player(w.things.census.name(h.id).to_string()), dim)),
        _ => None,
    }
}

// ---------- the card beside the list ----------

fn card_id() -> egui::Id {
    egui::Id::unique("world-find-card")
}

/// Whether the pointer is over the card shown the frame before (or on its way to it, right beside it).
pub(super) fn over_card(ui: &egui::Ui) -> bool {
    let r = ui.ctx().data(|d| d.get_temp::<(Rect, u64)>(card_id()));
    r.is_some_and(|(r, f)| f + 1 >= ui.ctx().cumulative_frame_nr() && ui.input(|i| i.pointer.latest_pos()).is_some_and(|p| Rect::from_min_max(r.min - vec2(16.0, 0.0), r.max).contains(p)))
}

/// Whether it is being clicked, or one of its buttons has the keyboard: the list stays.
pub(super) fn on_card(ui: &egui::Ui) -> bool {
    let pressed = ui.input(|i| i.pointer.any_down() || i.pointer.any_released());
    let keys = ui.ctx().data(|d| d.get_temp::<Arc<Vec<egui::Id>>>(card_id().with("keys")));
    (pressed && over_card(ui)) || keys.is_some_and(|k| ui.memory(|m| m.focused().is_some_and(|f| k.contains(&f))))
}

/// What the line pointed at tells of, beside the list (`list`): the thing with all that is told of it, the place, what else is
/// there with it ringed; buttons that go there.
pub(super) fn card(ui: &mut egui::Ui, w: &mut Win, list: Rect, area: Rect) {
    let Some((lot, at, since)) = find::over(&w.find) else { return };
    let at = at.unwrap_or(0);
    let Some(spot) = lot.spots.get(at).cloned() else { return };
    // Beside it where there is room; else nothing: the list is what is read there.
    let left = list.right() + 8.0;
    if left + CARD > area.right() {
        return;
    }
    let now = ui.input(|i| i.time);
    if now - since >= REST {
        if let Some((what, dim)) = look(w, &spot) {
            view3d::peek(w, what, dim);
        }
    } else {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(REST - (now - since)));
    }
    let mut act = None;
    let mut keys = Vec::new();
    // A lot may have thousands of places: it is copied only once something is to be done with it.
    let Some((lot, ..)) = find::over(&w.find) else { return };
    let ((), r) = plate(
        ui,
        "find-card",
        |_| pos2(left, area.top()),
        |ui| {
            ui.set_width(CARD);
            ui.spacing_mut().item_spacing.y = 4.0;
            about(ui, w, lot, &spot);
            let words = view3d::peeked(w).zip(look(w, &spot)).filter(|(p, (a, _))| p.is(a)).map(|(p, _)| p);
            if let Some(p) = words {
                let marked: Vec<Stack> = lot.kinds.iter().filter_map(|&k| w.things.census.kinds.get(k as usize).cloned()).collect();
                view3d::peek_ui(ui, p, &w.words, &marked);
            }
            if let Some(t) = things::mob(w, &spot).and_then(|m| m.trader.as_deref()) {
                offers(ui, w, t);
            }
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                let mut button = |ui: &mut egui::Ui, icon: Icon, text: String, what: Act| {
                    let r = ui.add(egui::Button::new((crate::ui::icons::atom(icon, 15.0), text)).min_size(vec2(0.0, 30.0)));
                    keys.push(r.id);
                    if r.clicked() {
                        act = Some(what);
                    }
                };
                button(ui, Icon::Target, t!("world_things-to-map"), Act::Map);
                button(ui, Icon::Cube, t!("world_things-to-3d"), Act::Solid);
                if opens(&spot) {
                    button(ui, Icon::Books, if spot.what == Is::Trader { t!("world_things-goods") } else { t!("world_things-open") }, Act::Open);
                }
            });
        },
    );
    let frame = ui.ctx().cumulative_frame_nr();
    ui.ctx().data_mut(|d| {
        d.insert_temp(card_id(), (r, frame));
        d.insert_temp(card_id().with("keys"), Arc::new(keys));
    });
    let Some(act) = act else { return };
    let lot = lot.clone();
    match act {
        Act::Map => {
            view3d::leave(w);
            find::light_lot(w, lot, at);
        }
        Act::Solid => {
            find::light_lot(w, lot, at);
            to_solid(w, &spot);
        }
        Act::Open => {
            find::light_lot(w, lot.clone(), at);
            open(w, &spot, Some(&lot));
        }
    }
}

enum Act {
    Map,
    Solid,
    Open,
}

/// The thing: its picture, its name, what is told of it, how many there are; the place.
fn about(ui: &mut egui::Ui, w: &Win, lot: &Lot, spot: &Spot) {
    let names = w.things.names(&w.words);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        w.things.icons.paint(ui.painter(), r, &lot.face, &lot.name);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.set_max_width(CARD - 52.0);
            ui.add(egui::Label::new(RichText::new(&lot.name).strong().size(16.0)).wrap());
            let all = match lot.of {
                Of::Thing => Some(t!("world_things-count", n = lot.n, places = lot.spots.len())),
                Of::Sells | Of::Buys | Of::Work => Some(t!("world_things-traders", n = lot.n)),
                _ => None,
            };
            if let Some(a) = all {
                ui.label(RichText::new(a).weak());
            }
        });
    });
    // One kind of thing: all that is told of it.
    if let ([k], Of::Thing) = (&lot.kinds[..], lot.of)
        && let Some(s) = w.things.census.kinds.get(*k as usize)
    {
        for (l, weak) in names.lines(s) {
            let l = RichText::new(l);
            ui.add(egui::Label::new(if weak { l.weak() } else { l }).wrap());
        }
    }
    ui.separator();
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
        paint_place(ui.painter(), w, r, spot);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.set_max_width(CARD - 40.0);
            let place = things::place(w, spot);
            let text = if lot.of == Of::Thing { t!("world_things-place-n", place = place, n = spot.n) } else { place };
            ui.add(egui::Label::new(text).wrap());
            ui.add(egui::Label::new(RichText::new(told_where(w, spot)).weak()).wrap());
        });
    });
    if spot.deep {
        hint(ui, &t!("world_things-deep"));
    }
    if let Some(u) = things::unopened(w, spot) {
        view3d::chest_loot::differ(ui, w, u, &names);
    }
    if let Some(m) = things::mob(w, spot).filter(|m| m.trader.is_none()) {
        let mut told = Vec::new();
        if m.tame {
            told.push(t!("world_map-3d-thing-tame"));
        }
        if m.baby {
            told.push(t!("world_map-3d-thing-baby"));
        }
        if !told.is_empty() {
            ui.label(RichText::new(told.join(", ")).weak());
        }
        super::ride_view::card(ui, w, spot);
    }
}

/// Where it lies: the block, the dimension if it is another, the structure it is in.
pub(super) fn whereabouts(w: &Win, s: &Spot) -> String {
    let mut out = vec![spot_at(s)];
    let dim = w.things.dim(s.dim);
    match w.map.as_ref().filter(|m| m.dim.id == dim) {
        None => out.insert(0, super::dim_name(dim)),
        Some(m) => {
            let inside = matches!(s.what, Is::Holder(What::Block | What::Frame | What::Stand)).then(|| things::structure(m, s.at)).flatten();
            out.extend(inside.and_then(|k| find::label(w, k)).map(str::to_string));
        }
    }
    out.join(" · ")
}

/// The same, with how far it is from the player.
pub(super) fn told_where(w: &Win, s: &Spot) -> String {
    let far = things::away(w, s).map(|n| t!("world_find-away", n = n));
    far.into_iter().chain([whereabouts(w, s)]).collect::<Vec<_>>().join(" · ")
}

/// A trader's first offers, small.
fn offers(ui: &mut egui::Ui, w: &Win, t: &Trader) {
    let names = w.things.names(&w.words);
    let Some(all) = &t.offers else {
        ui.add(egui::Label::new(RichText::new(t!("world_trader_view-none-yet")).weak()).wrap());
        return;
    };
    const SHOWN: usize = 6;
    for o in all.iter().take(SHOWN) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let one = |ui: &mut egui::Ui, s: &Stack, n: i64| {
                let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                w.things.icons.paint(ui.painter(), r, s, &names.thing(s));
                if n > 1 {
                    ui.label(n.to_string());
                }
            };
            one(ui, &o.buy, o.price(0));
            if let Some(a) = &o.also {
                one(ui, a, a.n);
            }
            crate::ui::icons::show(ui, Icon::Next, 12.0, ui.visuals().weak_text_color());
            one(ui, &o.sell, o.sell.n);
            ui.add(egui::Label::new(things::sold(&names, &o.sell)).truncate());
        });
    }
    if all.len() > SHOWN {
        ui.label(RichText::new(t!("world_map-3d-more", n = all.len() - SHOWN)).weak());
    }
}

// ---------- on the map ----------

/// A badge drawn, and what a click on it does.
#[derive(Clone)]
enum Hit {
    Zoom(View),
    Spot(Spot),
}

type Hits = Vec<(Pos2, f32, Hit)>;

/// What a click at `at` on a badge of the map does: whether there was one.
pub(super) fn clicked(ctx: &egui::Context, w: &mut Win, at: Pos2) -> bool {
    let Some(hits) = ctx.data(|d| d.get_temp::<Arc<Hits>>(egui::Id::unique("world-thing-hits"))) else { return false };
    let Some((_, _, hit)) = hits.iter().rev().find(|(p, r, _)| p.distance(at) <= r + 2.0) else { return false };
    match hit.clone() {
        Hit::Zoom(v) => {
            if let Some(m) = w.map.as_mut() {
                m.go_to(v, map::FLY);
            }
        }
        Hit::Spot(s) => {
            let lot = find::lit_lot(&w.find).map(|l| l.0.clone());
            if let Some(n) = lot.as_ref().and_then(|l| l.spots.iter().position(|o| *o == s)) {
                w.find.set_at(n);
            }
            if opens(&s) {
                open(w, &s, lot.as_ref());
            } else if lot.is_none() {
                let lot = things::alone(w, &s);
                find::light_lot(w, lot, 0);
            }
        }
    }
    true
}

/// A place to draw.
struct One {
    spot: Spot,
    chosen: bool,
    faded: bool,
}

/// The lot lit over the map, all else quieter; the traders, if their layer is on. Those that would cover each other are one
/// badge with how many. What the pointer is over.
pub(super) fn draw(painter: &egui::Painter, w: &Win, rect: Rect, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>) {
    let mut hits: Hits = Vec::new();
    if let Some(map) = w.map.as_ref().filter(|_| w.tab == Tab::Map) {
        let lit = find::lit_lot(&w.find);
        if lit.is_some() {
            painter.rect_filled(rect, 12.0, Color32::from_black_alpha(if map.slice.is_some() { 60 } else { 105 })); // caves are dark already
        }
        let room = rect.expand(BADGE);
        let here = |s: &Spot| w.things.dim(s.dim) == map.dim.id && room.contains(place_of(map, rect, s));
        let mut ones: Vec<One> = Vec::new();
        if let Some((l, at)) = lit {
            ones.extend(l.spots.iter().enumerate().filter(|(_, s)| here(s)).map(|(k, s)| One { spot: s.clone(), chosen: k == at, faded: false }));
        } else {
            if w.layers.traders {
                let on = &w.layers.work;
                ones.extend(things::all_traders(w).into_iter().filter(|(s, _)| here(s)).map(|(s, work)| One { spot: s, chosen: false, faded: on.as_ref().is_some_and(|o| *o != work) }));
            }
            if w.layers.pets {
                ones.extend(things::all_pets(w).into_iter().filter(here).map(|s| One { spot: s, chosen: false, faded: false }));
            }
        }
        badges_of(painter, w, map, rect, hover, &ones, lit.map(|l| l.0), &mut hits, hovered);
    }
    painter.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("world-thing-hits"), Arc::new(hits)));
}

fn place_of(map: &super::Map, rect: Rect, s: &Spot) -> Pos2 {
    let (x, z) = middle(s);
    to_screen(map.view, rect, x, z)
}

#[allow(clippy::too_many_arguments)] // what is drawn, on what, and what comes of it
fn badges_of(painter: &egui::Painter, w: &Win, map: &super::Map, rect: Rect, hover: Option<Pos2>, ones: &[One], lit: Option<&Lot>, hits: &mut Hits, hovered: &mut Option<(Sign, String)>) {
    // Together by the cell of the screen they are in (of the world's: they do not jump while the map moves), the one chosen and
    // those that stand out apart from the rest.
    let cell = CELL as f64 / map.view.scale;
    let mut groups: HashMap<(i64, i64, bool), Vec<usize>> = HashMap::new();
    for (k, o) in ones.iter().enumerate().filter(|(_, o)| !o.chosen) {
        let (x, z) = middle(&o.spot);
        groups.entry(((x / cell).floor() as i64, (z / cell).floor() as i64, o.faded)).or_default().push(k);
    }
    let mut order: Vec<((i64, i64, bool), Vec<usize>)> = groups.into_iter().collect();
    order.sort_by_key(|(k, _)| (!k.2, k.0, k.1));
    let chosen = ones.iter().position(|o| o.chosen);
    let all = order.into_iter().map(|g| g.1).chain(chosen.map(|c| vec![c]));
    for g in all {
        let first = &ones[g[0]];
        let n = g.len() as f32;
        let at = g.iter().map(|&k| place_of(map, rect, &ones[k].spot).to_vec2()).fold(egui::Vec2::ZERO, |a, b| a + b) / n;
        let at = at.to_pos2();
        let over = hover.is_some_and(|h| h.distance(at) <= BADGE + 2.0);
        let k = if first.faded { 0.4 } else { 1.0 };
        let r = if first.faded { BADGE * 0.72 } else { BADGE } * if over { 1.12 } else { 1.0 } * if first.chosen { 1.2 } else { 1.0 };
        let face = lit.map(|l| l.face.clone()).filter(|_| !matches!(first.spot.what, Is::Trader) || lit.is_some_and(|l| l.of != Of::Work)).or_else(|| things::face(w, &first.spot));
        painter.circle_filled(at, r + 1.0, Color32::from_black_alpha((190.0 * k) as u8));
        painter.circle(at, r, FILL.gamma_multiply(k), Stroke::new(2.0, ring(&first.spot).gamma_multiply(k)));
        if let Some(f) = &face {
            w.things.icons.tinted(painter, Rect::from_center_size(at, vec2(r * 1.35, r * 1.35)), f, "", k);
        }
        if first.chosen {
            // White inside a dark line, as all that is chosen on the map.
            painter.circle_stroke(at, r + 3.5, Stroke::new(5.0, Color32::from_black_alpha(205)));
            painter.circle_stroke(at, r + 3.5, Stroke::new(2.5, Color32::WHITE));
        }
        // How many there are here: of things, the things; of the rest, the places.
        let count: u64 = match lit.map(|l| l.of) {
            Some(Of::Thing) => g.iter().map(|&k| ones[k].spot.n as u64).sum(),
            _ => g.len() as u64,
        };
        if count > 1 && !first.faded {
            let text = if count > 9999 { "9999+".to_string() } else { count.to_string() };
            let words = painter.layout_no_wrap(text, egui::FontId::proportional(12.5), Color32::WHITE);
            let plate = Rect::from_min_size(at + vec2(r * 0.35, r * 0.35), words.size() + vec2(8.0, 0.0));
            painter.rect(plate, 7.0, FILL, Stroke::new(1.0, ring(&first.spot)), egui::StrokeKind::Inside);
            painter.galley(plate.min + vec2(4.0, 0.0), words, Color32::WHITE);
        }
        let hit = if g.len() > 1 { Hit::Zoom(layers::nearer(map.view, rect, g.iter().map(|&k| middle(&ones[k].spot)))) } else { Hit::Spot(first.spot.clone()) };
        hits.push((at, r, hit));
        if over && hovered.is_none() {
            let mut lines = vec![things::place(w, &first.spot)];
            if g.len() > 1 {
                lines = vec![t!("world_things-here", n = g.len())];
                let mut kinds: Vec<(String, usize)> = Vec::new();
                for &k in &g {
                    let name = things::place(w, &ones[k].spot);
                    match kinds.iter_mut().find(|x| x.0 == name) {
                        Some(x) => x.1 += 1,
                        None => kinds.push((name, 1)),
                    }
                }
                kinds.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                lines.extend(kinds.iter().take(6).map(|(name, n)| t!("world_layers-group-kind", name = name.as_str(), n = *n)));
                lines.push(t!("world_layers-group-zoom"));
            } else {
                lines.push(told_where(w, &first.spot));
                if opens(&first.spot) {
                    lines.push(t!("world_things-click"));
                }
            }
            *hovered = Some((Sign::Ring(ring(&first.spot)), lines.join("\n")));
        }
    }
}

// ---------- the plate of the lot lit ----------

/// How wide it is when the nearest place's button is in words.
const WIDE: f32 = 760.0;
/// And when its buttons are under the words.
pub(super) const TIGHT: f32 = 600.0;

pub(super) enum Bar {
    To(usize),
    Off,
}

/// The lot lit: what it is and where this one of it is, the one before and the next, opening it, the other view, putting it
/// out.
pub(super) fn bar(ui: &mut egui::Ui, w: &mut Win, room: f32, place: impl FnOnce(egui::Vec2) -> Pos2) -> Option<Bar> {
    let (lot, at) = find::lit_lot(&w.find)?;
    let spot = lot.spots.get(at)?.clone();
    let n = lot.spots.len();
    let solid = w.solid.open.is_some();
    let (mut act, mut other, mut look) = (None, false, false);
    let room = room.max(260.0);
    let tight = room < TIGHT;
    // The words take what the buttons leave (as they were the frame before).
    let key = egui::Id::unique("lit-lot-rest");
    let rest = ui.ctx().data(|d| d.get_temp::<f32>(key)).unwrap_or(420.0);
    // The words no narrower than they were for this lot, as wide as the widest of the nearest places' from the start: the
    // buttons after them stay put from place to place.
    let lit = egui::Id::unique(("lit-lot", lot.key.as_str()));
    let count = match lot.of {
        Of::Thing => t!("world_things-lit", name = lot.name.as_str(), n = lot.n),
        _ => lot.name.clone(),
    };
    let under = |s: &Spot| {
        let place = things::place(w, s);
        let place = if lot.of == Of::Thing { t!("world_things-place-n", place = place, n = s.n) } else { place };
        format!("{} · {place}", told_where(w, s))
    };
    let words = |ui: &mut egui::Ui| {
        let (r, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
        w.things.icons.paint(ui.painter(), r, &lot.face, &lot.name);
        let block = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let most = if tight { (room - 110.0).max(150.0) } else { (room - rest).clamp(150.0, 440.0) };
            ui.set_max_width(most);
            let places = |ui: &egui::Ui| find::widest_text(ui, lot.spots.iter().take(find::SEEN).map(under).chain([count.clone()]), most);
            find::widest(ui, egui::Id::unique("lit-lot-words"), lit, places, |ui| {
                ui.add(egui::Label::new(RichText::new(&count).strong()).truncate());
                ui.add(egui::Label::new(RichText::new(under(&spot)).weak()).truncate());
            });
        });
        block.response.rect.width()
    };
    let mut buttons = |ui: &mut egui::Ui| {
        if n > 1 {
            let text = t!("world_find-nearest", what = "place");
            let nearest = if room > WIDE {
                ui.add(egui::Button::new(text).min_size(vec2(0.0, 30.0))).tip(t!("world_find-nearest.tip", player = find::from_player(w)))
            } else {
                map::square(ui, Some(Icon::Target), "", &text)
            };
            if nearest.clicked() {
                act = things::nearest(w, &lot.spots).map(Bar::To);
            }
            // The same arrows and count as every plate of finding has.
            match find::arrows(ui, at, n, find::from_player(w)) {
                Some(find::Way::Back) => act = Some(Bar::To((at + n - 1) % n)),
                Some(find::Way::Next) => act = Some(Bar::To((at + 1) % n)),
                _ => {}
            }
        }
        // At every place of a lot some of whose places open, waiting where this one does not: the buttons after it stay
        // put from place to place.
        if lot.spots.iter().any(opens) {
            let text = if spot.what == Is::Trader { t!("world_things-goods") } else { t!("world_things-open") };
            look = ui.add_enabled(opens(&spot), egui::Button::new(text).min_size(vec2(0.0, 30.0))).clicked();
        }
        let text = if solid { t!("world_things-to-map") } else { t!("world_things-to-3d") };
        other = ui.add(egui::Button::new(text).min_size(vec2(0.0, 30.0))).clicked();
        let off = egui::Button::new(crate::ui::icons::atom(Icon::Close, 16.0)).min_size(vec2(30.0, 30.0));
        let off = ui.add(off).tip(t!("world_find-off"));
        crate::ui::name_for_reader(&off, || t!("world_find-off"));
        if off.clicked() {
            act = Some(Bar::Off);
        }
    };
    let (told, r) = plate(
        ui,
        "lit-lot",
        place,
        |ui| {
            ui.set_max_width(room);
            if tight {
                ui.horizontal(words);
                ui.horizontal(|ui| buttons(ui));
                return None;
            }
            ui.horizontal(|ui| {
                let told = words(ui);
                buttons(ui);
                Some(told)
            })
            .inner
        },
    );
    if let Some(now) = told.map(|t| r.width() - t).filter(|now| (now - rest).abs() > 1.0) {
        ui.ctx().data_mut(|d| d.insert_temp(key, now));
        ui.ctx().request_repaint();
    }
    if look {
        let lot = lot.clone();
        open(w, &spot, Some(&lot));
    }
    if other {
        if solid { to_map(w, &spot) } else { to_solid(w, &spot) }
    }
    act
}

/// A work to choose the traders by: its picture, its name, how many there are.
pub(super) fn work_chip(ui: &mut egui::Ui, w: &Win, work: &str, n: usize, on: bool) -> egui::Response {
    let names = w.things.names(&w.words);
    let name = if work == "minecraft:wandering_trader" { names.mob(work) } else { names.work(work) };
    let v = ui.visuals().clone();
    let font = egui::FontId::proportional(14.5);
    let color = if on { v.strong_text_color() } else { v.text_color() };
    let words = ui.painter().layout_no_wrap(name.clone(), font.clone(), color);
    let count = ui.painter().layout_no_wrap(n.to_string(), font, v.weak_text_color());
    let size = vec2(8.0 + 20.0 + 5.0 + words.size().x + 6.0 + count.size().x + 10.0, 30.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, format!("{name}, {n}")));
    let fill = if on { chosen_fill(&v) } else if resp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.widgets.inactive.weak_bg_fill };
    let edge = if on { Stroke::new(1.5, *ACCENT_TEXT) } else { v.widgets.inactive.bg_stroke };
    ui.painter().rect(r, 15.0, fill, edge, egui::StrokeKind::Inside);
    if crate::ui::keyboard_focus(&resp) {
        ui.painter().rect_stroke(r, 15.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    w.things.icons.paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 18.0, r.center().y), vec2(20.0, 20.0)), &super::thing_icons::tool(work), &name);
    let x = r.left() + 33.0;
    ui.painter().galley(pos2(x, r.center().y - words.size().y / 2.0), words.clone(), color);
    ui.painter().galley(pos2(x + words.size().x + 6.0, r.center().y - count.size().y / 2.0), count, v.weak_text_color());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A trader in a list: its level, what it sells.
pub(super) fn trader_line(w: &Win, s: &Spot) -> String {
    let names = w.things.names(&w.words);
    let Some(t) = things::mob(w, s).and_then(|m| m.trader.as_deref()) else { return String::new() };
    let sells: Vec<String> = t.offers.iter().flatten().filter(|o| o.sell.id != things::EMERALD).take(2).map(|o| names.thing(&o.sell)).collect();
    if t.who == super::trade::Who::Wandering { sells.join(", ") } else { [vec![names.level(t.level)], sells].concat().join(", ") }
}

/// A sign of a place in the 3D view: its ring and its picture.
pub(super) fn sign_3d(p: &egui::Painter, w: &Win, (at, r, k): (Pos2, f32, f32), s: &Spot, lot: &Lot, chosen: bool) {
    p.circle_filled(at, r + 0.8, Color32::from_black_alpha((190.0 * k) as u8));
    p.circle(at, r, FILL.gamma_multiply(k), Stroke::new(1.8, ring(s).gamma_multiply(k)));
    w.things.icons.tinted(p, Rect::from_center_size(at, vec2(r * 1.35, r * 1.35)), &lot.face, &lot.name, k);
    if chosen {
        p.circle_stroke(at, r + 3.0, Stroke::new(2.5, Color32::WHITE));
    }
}
