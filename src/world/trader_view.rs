//! The window of a trader over the map or the 3D view: what it offers by its levels, for how much to the player chosen — and as
//! if they cured it of being a zombie — and what it will offer at the levels to come (`foresee.rs`).

use super::census::Mob;
use super::foresee::{self, Sure};
use super::map::{self, plate};
use super::stack::Stack;
use super::things::{self, EMERALD, Spot};
use super::things_view::{self, told_where};
use super::trade::{Cured, LEVELS, Offer, Trader, Who, uuid};
use super::Win;
use crate::matching::Whose;
use crate::ui::icons::Icon;
use crate::ui::*;
use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, pos2, vec2};

/// A slot's side, and the picture in it.
const SLOT: f32 = 36.0;
const THING: f32 = 28.0;
/// The window, and one of its two columns, wide.
const WIDE: f32 = 800.0;
const COLUMN: f32 = 340.0;

/// What one looks at.
pub(super) struct Shown {
    pub spot: Spot,
    player: usize, // of `Layer::players`
    cured: bool,
    ahead: bool, // what is to come was asked to be shown
    focus: bool, // just opened: the keyboard goes there
}

pub(super) fn open(w: &mut Win, spot: &Spot) {
    let newest = w.layer.players.iter().enumerate().max_by_key(|p| p.1.seen).map_or(0, |p| p.0);
    w.trader = Some(Shown { spot: spot.clone(), player: newest, cured: false, ahead: !w.fair.on, focus: true });
    foresee::want(w);
}

/// Whether a mob trades.
pub(super) fn is_one(b: &super::mob::being::Being) -> bool {
    let path = b.id.rsplit(':').next().unwrap_or(&b.id);
    path == "wandering_trader" || b.trade.as_ref().is_some_and(|t| !matches!(t.1.as_str(), "" | "none" | "nitwit"))
}

/// Opens the window of the trader at a place of the dimension shown, once the traders are read.
pub(super) fn open_at(w: &mut Win, at: [f32; 3]) {
    things::want(w, false);
    w.foresee.at = Some(at);
}

/// Closes it, or the one over it: whether one was open.
pub(super) fn close(w: &mut Win) -> bool {
    w.foresee.shown.take().is_some() || w.trader.take().is_some()
}

/// Whether one is open.
pub(super) fn is_open(w: &Win) -> bool {
    w.trader.is_some() || w.foresee.shown.is_some()
}

/// The window over the view in `rect`; a click beside it closes it.
pub(super) fn over_view(ui: &mut egui::Ui, w: &mut Win, rect: Rect) {
    if let Some(at) = w.foresee.at {
        if things::traders_read(w) {
            w.foresee.at = None;
            if let Some(s) = things::trader_at(w, at) {
                open(w, &s);
            }
        } else {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        }
    }
    if w.foresee.shown.is_some() {
        next_view(ui, w, rect);
        return;
    }
    let Some(mut s) = w.trader.take() else { return };
    let Some(mob) = things::mob(w, &s.spot).cloned() else { return };
    let Some(t) = mob.trader.as_deref() else { return };
    ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(120));
    let behind = ui.interact(rect, egui::Id::unique("trader-behind"), Sense::CLICK | Sense::DRAG);
    let (mut shut, mut go) = (false, None);
    let wide = WIDE.min(rect.width() - 60.0);
    let ((), r) = plate(ui, "trader", |s| rect.center() - s / 2.0, |ui| {
        ui.set_width(wide);
        ui.spacing_mut().item_spacing.y = 4.0;
        (shut, go) = head(ui, w, &mob, t, &s);
        s.focus = false;
        let room = (rect.height() - 170.0).max(160.0);
        egui::ScrollArea::vertical().id_salt("trader-offers").max_height(room).roomy(ui, |ui| {
            ui.set_width(ui.available_width());
            levels(ui, w, t, &mut s);
        });
    });
    let clicked = behind.clicked() && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !r.contains(p));
    let spot = s.spot.clone();
    w.trader = Some(s);
    if shut || clicked || go.is_some() {
        close(w);
    }
    if go.is_some() {
        things_view::show_one(w, &spot, go);
    }
}

/// Who it is and where, how far it is on its way to the next level; closed, or to be shown (in 3D?).
fn head(ui: &mut egui::Ui, w: &Win, mob: &Mob, t: &Trader, s: &Shown) -> (bool, Option<bool>) {
    let names = w.things.names(&w.words);
    let (mut shut, mut go) = (false, None);
    let work = things::work_name(&names, t);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
        w.things.icons.paint(ui.painter(), r, &super::thing_icons::tool(things::work_of(t)), &work);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.set_max_width((ui.available_width() - 250.0).max(160.0));
            let name = mob.name.as_deref().map_or_else(|| work.clone(), |n| t!("world_things-named", name = n, kind = work.as_str()));
            ui.add(egui::Label::new(RichText::new(name).strong().size(18.0)).truncate());
            let mut more = Vec::new();
            if t.who == Who::Zombie {
                more.push(names.mob("minecraft:zombie_villager"));
            }
            if t.who != Who::Wandering {
                more.push(names.level(t.level));
                if !t.land.is_empty() {
                    // Its land by the game's name of it; the snowy one's is the snowy plains'.
                    let land = t.land.replace("minecraft:snow", "minecraft:snowy_plains");
                    more.push(super::biome_name(&w.words, &land));
                }
            }
            more.push(told_where(w, &s.spot));
            ui.add(egui::Label::new(RichText::new(more.join(" · ")).weak()).truncate());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| crate::ui::in_order(ui, |ui| {
            for (icon, text, solid) in [(Icon::Target, t!("world_things-to-map"), false), (Icon::Cube, t!("world_things-to-3d"), true)] {
                if ui.add(egui::Button::new((crate::ui::icons::atom(icon, 15.0), text)).min_size(vec2(0.0, 32.0))).clicked() {
                    go = Some(solid);
                }
            }
            let b = map::square(ui, Some(Icon::Close), "", &t!("common-close"));
            if s.focus {
                b.request_focus();
            }
            shut = b.clicked();
        }));
    });
    (shut, go)
}

/// The levels as a bar of five parts.
fn bar(ui: &mut egui::Ui, w: &Win, t: &Trader) {
    let names = w.things.names(&w.words);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let gap = 6.0;
    let each = (r.width() - gap * 4.0) / 5.0;
    let v = ui.visuals();
    for k in 0..5u8 {
        let part = Rect::from_min_size(pos2(r.left() + (each + gap) * k as f32, r.top()), vec2(each, 6.0));
        ui.painter().rect_filled(part, 3.0, v.widgets.inactive.weak_bg_fill);
        let done = if k + 1 < t.level {
            1.0
        } else if k + 1 == t.level {
            LEVELS.get(t.level as usize).map_or(1.0, |&next| ((t.xp - LEVELS[k as usize]) as f32 / (next - LEVELS[k as usize]) as f32).clamp(0.0, 1.0))
        } else {
            0.0
        };
        if done > 0.0 {
            ui.painter().rect_filled(part.with_max_x(part.left() + each * done), 3.0, ACCENT);
        }
        let on = k + 1 == t.level;
        let color = if on { v.strong_text_color() } else { v.weak_text_color() };
        let mut job = egui::text::LayoutJob::simple_singleline(names.level(k + 1), egui::FontId::proportional(13.5), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(each);
        let words = ui.painter().layout_job(job);
        ui.painter().galley(pos2(part.center().x - words.size().x / 2.0, part.bottom() + 3.0), words, color);
    }
    if let Some(next) = LEVELS.get(t.level as usize) {
        ui.label(RichText::new(t!("world_trader_view-xp", n = t.xp, next = *next)).weak());
    }
}

/// Whom the prices are for, and whether as after a cure.
fn choices(ui: &mut egui::Ui, w: &Win, t: &Trader, s: &mut Shown) {
    if w.layer.players.is_empty() || t.who == Who::Wandering {
        return;
    }
    let name = |k: usize| w.layer.players.get(k).map(|p| p.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| t!("world-player-unknown"));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t!("world_trader_view-for")).weak());
        if w.layer.players.len() > 1 {
            let list = egui::ComboBox::from_id_salt("trader-player").selected_text(name(s.player)).roomy(ui, |ui| {
                for k in 0..w.layer.players.len().min(50) {
                    ui.selectable_value(&mut s.player, k, name(k));
                }
            });
            name_for_reader(&list.response, || t!("world_trader_view-for"));
        } else {
            ui.label(name(0));
        }
        ui.add_space(14.0);
        tick(ui, &mut s.cured, t!("world_trader_view-cured")).tip(t!("world_trader_view-cured.tip"));
        if s.cured {
            ui.label(RichText::new(t!("world_trader_view-cured.note")).weak());
        }
    });
}

/// The offers, level by level; then those to come.
fn levels(ui: &mut egui::Ui, w: &Win, t: &Trader, s: &mut Shown) {
    let names = w.things.names(&w.words);
    if t.who != Who::Wandering {
        bar(ui, w, t);
    }
    choices(ui, w, t, s);
    let of = w.layer.players.get(s.player).and_then(|p| uuid(&p.uuid));
    let cured = s.cured && t.who != Who::Wandering;
    let money = |o: &Offer| Money {
        now: o.price(t.thinks(of, Cured::No)),
        cured: cured.then(|| (o.price(t.thinks(of, Cured::Now)), o.price(t.thinks(of, Cured::Kept)))),
        base: o.base(),
        demand: o.demand > 0,
    };
    let future = foresee::of(w, t);
    let all = t.offers.as_deref().unwrap_or_default();
    let parts = foresee::by_level(w, t, all);
    if parts.is_empty() && t.offers.is_none() {
        hint(ui, &t!("world_trader_view-none-yet"));
    }
    for (level, offers) in parts {
        title(ui, level.map_or_else(String::new, |l| names.level(l)), if level == Some(t.level) { t!("world_trader_view-now") } else { String::new() }, false);
        grid(ui, w, offers.iter().map(|o| (o, Some(money(o)))).collect(), false);
    }
    // Those to come: known by the world's seed, or only which there may be.
    if future.is_empty() {
        if t.who != Who::Wandering && t.level < 5 && foresee::ready(w) {
            hint(ui, &t!("world_trader_view-unknown"));
        }
        return;
    }
    if !s.ahead {
        ui.add_space(6.0);
        if ui.add(egui::Button::new((crate::ui::icons::atom(Icon::Eye, 16.0), t!("world_trader_view-ahead"))).min_size(vec2(0.0, 32.0))).tip(t!("world_trader_view-ahead.tip")).clicked() {
            s.ahead = true;
        }
        return;
    }
    let mut sure: Option<Sure> = None;
    let mut said = false;
    for f in &future {
        let at = LEVELS[f.level as usize - 1];
        let first = f.level <= t.level; // its own level, not chosen yet
        title(ui, names.level(f.level), if first { t!("world_trader_view-first") } else { t!("world_trader_view-opens", n = at) }, !first);
        match &f.offers {
            Some(o) => {
                grid(ui, w, o.iter().map(|o| (o, Some(money(o)))).collect(), true);
                if f.vague {
                    hint(ui, &t!("world_trader_view-vague"));
                }
                sure = Some(sure.map_or(f.sure, |s| s.min(f.sure)));
            }
            None => {
                // Why it is not known, once.
                if !std::mem::replace(&mut said, true) {
                    hint(ui, &if f.sure == Sure::Wrong { t!("world_trader_view-wrong") } else { t!("world_trader_view-cannot") });
                }
                possible(ui, w, f);
            }
        }
    }
    if let Some(sure) = sure {
        ui.add_space(4.0);
        hint(ui, &t!("world_trader_view-ahead-note", work = things::work_name(&names, t)));
        hint(
            ui,
            &match sure {
                Sure::Checked => t!("world_trader_view-checked"),
                _ => t!("world_trader_view-likely"),
            },
        );
    }
    hint(ui, &t!("world_trader_view-saved"));
}

/// A level's name and what is said of it, a lock before those to come.
fn title(ui: &mut egui::Ui, name: String, note: String, locked: bool) {
    if name.is_empty() && note.is_empty() {
        return;
    }
    ui.add_space(5.0);
    ui.horizontal(|ui| {
        if locked {
            let (r, _) = ui.allocate_exact_size(vec2(15.0, 18.0), Sense::hover());
            lock(ui.painter(), r, ui.visuals().weak_text_color());
        }
        let l = ui.label(RichText::new(name).strong());
        as_heading(&l, 3);
        ui.label(RichText::new(note).weak());
    });
}

fn lock(p: &egui::Painter, r: Rect, color: Color32) {
    let body = Rect::from_min_max(pos2(r.left() + 1.5, r.center().y - 1.0), pos2(r.right() - 1.5, r.bottom() - 1.0));
    p.rect_stroke(body, 2.0, Stroke::new(1.5, color), egui::StrokeKind::Inside);
    let (c, k) = (body.center().x, 3.6);
    let arc: Vec<egui::Pos2> = (0..=10).map(|n| std::f32::consts::PI * (1.0 + n as f32 / 10.0)).map(|a| pos2(c + a.cos() * k, body.top() - 1.5 + a.sin() * k)).collect();
    p.add(egui::Shape::line(arc, Stroke::new(1.5, color)));
}

/// What is asked for something.
struct Money {
    now: i64,
    cured: Option<(i64, i64)>, // at once, for good
    base: i64,
    demand: bool,
}

/// The offers in two columns (one where there is no room for two).
fn grid(ui: &mut egui::Ui, w: &Win, offers: Vec<(&Offer, Option<Money>)>, quiet: bool) {
    let two = ui.available_width() >= COLUMN * 2.0 + 20.0;
    let wide = if two { (ui.available_width() - 22.0) / 2.0 } else { ui.available_width() };
    for pair in offers.chunks(if two { 2 } else { 1 }) {
        ui.horizontal(|ui| {
            for (k, (o, m)) in pair.iter().enumerate() {
                if k > 0 {
                    ui.add_space(22.0 - ui.spacing().item_spacing.x);
                }
                offer(ui, w, o, m.as_ref(), wide, quiet);
            }
        });
    }
}

/// One offer: what is taken, what is given, its name, its price; all of it in words on coming to it.
fn offer(ui: &mut egui::Ui, w: &Win, o: &Offer, m: Option<&Money>, wide: f32, quiet: bool) {
    let names = w.things.names(&w.words);
    let (r, resp) = ui.allocate_exact_size(vec2(wide, SLOT + 4.0), Sense::click());
    let k = if quiet { 0.75 } else { 1.0 };
    let v = ui.visuals().clone();
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, v.widgets.hovered.weak_bg_fill);
    }
    if crate::ui::keyboard_focus(&resp) {
        ui.painter().rect_stroke(r, 6.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    let price = m.map_or(o.base(), |m| m.cured.map_or(m.now, |c| c.0));
    let mut x = r.left() + 2.0;
    let mut slot = |s: Option<&Stack>, n: i64| {
        let at = Rect::from_min_size(pos2(x, r.center().y - SLOT / 2.0), vec2(SLOT, SLOT));
        x += SLOT + 5.0;
        let Some(s) = s else { return };
        ui.painter().rect(at, 4.0, v.extreme_bg_color.gamma_multiply(k), Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
        w.things.icons.tinted(ui.painter(), Rect::from_center_size(at.center(), vec2(THING, THING)), s, &names.thing(s), k);
        if n > 1 {
            let text = n.to_string();
            for (d, c) in [(1.0, Color32::BLACK), (0.0, Color32::WHITE)] {
                ui.painter().text(at.right_bottom() - vec2(3.0, 1.0) + vec2(d, d), egui::Align2::RIGHT_BOTTOM, &text, egui::FontId::proportional(12.5), c);
            }
        }
    };
    slot(Some(&o.buy), price);
    slot(o.also.as_ref(), o.also.as_ref().map_or(1, |a| a.n));
    let arrow = Rect::from_min_size(pos2(r.left() + 2.0 + (SLOT + 5.0) * 2.0, r.center().y - 7.0), vec2(16.0, 14.0));
    crate::ui::icons::paint(ui.painter(), arrow, Icon::Next, v.weak_text_color());
    x = arrow.right() + 5.0;
    let mut slot = |s: &Stack, n: i64| {
        let at = Rect::from_min_size(pos2(x, r.center().y - SLOT / 2.0), vec2(SLOT, SLOT));
        x += SLOT + 7.0;
        ui.painter().rect(at, 4.0, v.extreme_bg_color.gamma_multiply(k), Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
        w.things.icons.tinted(ui.painter(), Rect::from_center_size(at.center(), vec2(THING, THING)), s, &names.thing(s), k);
        if n > 1 {
            let text = n.to_string();
            for (d, c) in [(1.0, Color32::BLACK), (0.0, Color32::WHITE)] {
                ui.painter().text(at.right_bottom() - vec2(3.0, 1.0) + vec2(d, d), egui::Align2::RIGHT_BOTTOM, &text, egui::FontId::proportional(12.5), c);
            }
        }
    };
    slot(&o.sell, o.sell.n);
    // The price: the one before, crossed out, then the one now.
    let was = m.map_or(price, |m| if m.cured.is_some() { m.now } else { m.base });
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    let strong = v.text_color().gamma_multiply(k);
    if o.gone() && !quiet {
        job.append(&t!("world_trader_view-gone"), 0.0, egui::TextFormat::simple(font.clone(), v.weak_text_color()));
    } else if was != price {
        job.append(&was.to_string(), 0.0, egui::TextFormat { strikethrough: Stroke::new(1.2, v.weak_text_color()), ..egui::TextFormat::simple(font.clone(), v.weak_text_color()) });
        let color = if price < was { *GREEN } else { *ORANGE };
        job.append(&price.to_string(), 6.0, egui::TextFormat::simple(font.clone(), color));
    } else {
        job.append(&price.to_string(), 0.0, egui::TextFormat::simple(font.clone(), strong));
    }
    let right = ui.painter().layout_job(job);
    // Its name; what it is enchanted with under it, smaller (a book is named by that).
    let room = (r.right() - 10.0 - right.size().x - x).max(30.0);
    let cut = |s: String, font: egui::FontId, color: Color32| {
        let mut job = egui::text::LayoutJob::simple_singleline(s, font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room);
        ui.painter().layout_job(job)
    };
    let (name, under) = named(&names, o);
    let name = cut(name, font, strong);
    match under {
        Some(u) => {
            let weak = v.weak_text_color();
            let u = cut(u, egui::FontId::proportional(13.5), weak);
            let top = r.center().y - (name.size().y + u.size().y) / 2.0;
            ui.painter().galley(pos2(x, top), name.clone(), strong);
            ui.painter().galley(pos2(x, top + name.size().y), u, weak);
        }
        None => {
            ui.painter().galley(pos2(x, r.center().y - name.size().y / 2.0), name, strong);
        }
    }
    ui.painter().galley(pos2(r.right() - 4.0 - right.size().x, r.center().y - right.size().y / 2.0), right, strong);
    let told = told(&names, o, m, quiet);
    let said = told.join(", ");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, &said));
    resp.tip_ui(|ui| {
        ui.set_max_width(300.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        for (k, l) in told.iter().enumerate() {
            ui.label(if k == 0 { RichText::new(l).strong() } else { RichText::new(l) });
        }
        for (l, weak) in names.lines(&o.sell) {
            ui.label(if weak { RichText::new(l).weak() } else { RichText::new(l) });
        }
    });
}

/// What a thing sold is called, and what it is enchanted with: a book is called by that.
fn named(names: &super::naming::Names, o: &Offer) -> (String, Option<String>) {
    if o.sell.id == EMERALD {
        return (t!("world_trader_view-buys", name = names.thing(&o.buy)), None);
    }
    let list: Vec<String> = o.sell.enchants.iter().map(|(id, n)| names.enchant(id, *n)).collect();
    match (o.sell.id.as_str(), list.is_empty()) {
        (_, true) => (names.thing(&o.sell), None),
        ("minecraft:enchanted_book", _) => (list.join(", "), None),
        _ => (names.thing(&o.sell), Some(list.join(", "))),
    }
}

/// The same in one line.
fn enchanted(names: &super::naming::Names, o: &Offer) -> String {
    match named(names, o) {
        (n, None) => n,
        _ => things::sold(names, &o.sell),
    }
}

/// An offer in words: what is given, what is taken, why the price is as it is.
fn told(names: &super::naming::Names, o: &Offer, m: Option<&Money>, quiet: bool) -> Vec<String> {
    let price = m.map_or(o.base(), |m| m.cured.map_or(m.now, |c| c.0));
    let many = |s: &Stack, n: i64| t!("world_map-3d-chest-many", name = names.thing(s), n = n);
    let mut out = vec![many(&Stack { n: 1, ..o.sell.clone() }, o.sell.n)];
    let mut takes = vec![many(&o.buy, price)];
    takes.extend(o.also.as_ref().map(|a| many(a, a.n)));
    out.push(t!("world_trader_view-takes", list = takes.join(" + ")));
    if let Some(m) = m {
        match m.cured {
            Some((now, kept)) if kept != now => out.push(t!("world_trader_view-kept", n = kept)),
            _ => {}
        }
        if m.demand {
            out.push(t!("world_trader_view-demand"));
        }
        if m.cured.is_none() && m.now != m.base && !m.demand {
            out.push(if m.now < m.base { t!("world_trader_view-likes") } else { t!("world_trader_view-dislikes") });
        }
    }
    if !quiet {
        out.push(if o.gone() { t!("world_trader_view-gone.tip") } else { t!("world_trader_view-left", n = (o.most - o.uses).max(0)) });
    }
    out
}

/// What there may be at a level, with how likely each is.
fn possible(ui: &mut egui::Ui, w: &Win, f: &foresee::Level) {
    let names = w.things.names(&w.words);
    hint(ui, &t!("world_trader_view-possible", n = f.amount));
    let n = f.may.len();
    ui.horizontal_wrapped(|ui| {
        for m in f.may.iter().take(24) {
            let s = if m.sell.id == EMERALD { &m.buy } else { &m.sell };
            let (r, resp) = ui.allocate_exact_size(vec2(SLOT, SLOT), Sense::hover());
            ui.painter().rect(r, 4.0, ui.visuals().extreme_bg_color, Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
            w.things.icons.tinted(ui.painter(), Rect::from_center_size(r.center(), vec2(THING, THING)), s, &names.thing(s), 0.8);
            let text = t!("world_trader_view-chance", name = names.thing(s), n = (100.0 * f.amount as f32 / n.max(1) as f32).min(100.0).round() as i64);
            crate::ui::name_for_reader(&resp, || text.clone());
            resp.tip(text);
        }
        if n > 24 {
            ui.label(RichText::new(t!("world_map-3d-more", n = n - 24)).weak());
        }
    });
}

// ---------- what is ahead ----------

/// A list of what the next villagers of a work get at a level.
pub(super) struct Next {
    of: foresee::Ahead,
    sure: Sure,
    words: String, // looked for: those lines stand out
    first: Option<usize>, // the first of them: the list begins by it
    pub near: Vec<Spot>,  // those who may be the next to come to the level
}

/// Opens the list, by what was looked for.
pub(super) fn open_next(w: &mut Win, work: &str, level: u8, words: &str) {
    let Some((of, sure)) = foresee::ahead_of(w, work, level) else { return };
    let q = crate::matching::Ask::new(words);
    let names = w.things.names(&w.words);
    let first = of.next.iter().position(|n| n.iter().any(|o| !q.is_empty() && super::find::fit(&q, &things::sold(&names, &o.sell), "", Whose::Any).is_some()));
    let near = things::candidates(w, work, level);
    w.foresee.shown = Some(Next { of, sure, words: words.to_string(), first, near });
}

/// What is ahead is known anew: the list too.
pub(super) fn again(w: &mut Win) {
    let Some(n) = w.foresee.shown.take() else { return };
    open_next(w, &n.of.work, n.of.level, &n.words);
    if let Some(n) = w.foresee.shown.as_mut() {
        n.first = None; // where it was scrolled to
    }
}

/// A line of the list; how many of those who may be the next are told.
const LINE: f32 = 32.0;
const NEAR: usize = 4;

fn next_view(ui: &mut egui::Ui, w: &mut Win, rect: Rect) {
    let Some(mut n) = w.foresee.shown.take() else { return };
    ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(120));
    let behind = ui.interact(rect, egui::Id::unique("next-behind"), Sense::CLICK | Sense::DRAG);
    let mut shut = false;
    let mut go = None;
    let wide = 620f32.min(rect.width() - 60.0);
    let ((), r) = plate(ui, "next", |s| rect.center() - s / 2.0, |ui| {
        ui.set_width(wide);
        let names = w.things.names(&w.words);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            let work = names.work(&n.of.work);
            w.things.icons.paint(ui.painter(), r, &super::thing_icons::tool(&n.of.work), &work);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(t!("world_trader_view-next")).strong().size(18.0));
                ui.label(RichText::new(t!("world_things-at-trader", work = work, level = names.level(n.of.level))).weak());
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                let b = map::square(ui, Some(Icon::Close), "", &t!("common-close"));
                if ui.memory(|m| m.focused().is_none()) {
                    b.request_focus();
                }
                shut = b.clicked();
            });
        });
        hint(ui, &if n.of.level == 1 { t!("world_trader_view-next.first") } else { t!("world_trader_view-next.more") });
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(14.0);
                ui.label(RichText::new(t!("world_trader_view-next.price")).weak());
            });
        });
        let q = crate::matching::Ask::new(&n.words);
        let told = n.near.len().min(NEAR) as f32;
        let room = (rect.height() - 260.0 - told * 30.0).clamp(120.0, 520.0);
        let mut scroll = egui::ScrollArea::vertical().id_salt("trader-next").max_height(room);
        if let Some(k) = n.first.take() {
            scroll = scroll.vertical_scroll_offset((k as f32 - 3.0).max(0.0) * LINE);
        }
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            scroll.show_rows(ui, LINE, n.of.next.len(), |ui, range| {
                ui.set_width(wide);
                for k in range {
                    next_line(ui, w, k, &n.of.next[k], &q);
                }
            });
        });
        ui.add_space(4.0);
        // Who may be the next: a click goes there.
        if n.near.is_empty() {
            hint(ui, &t!("world_trader_view-next.nobody"));
        } else {
            ui.label(RichText::new(t!("world_trader_view-next.near")).strong());
        }
        for s in n.near.iter().take(NEAR) {
            let Some(t) = things::mob(w, s).and_then(|m| m.trader.as_deref()) else { continue };
            let text = things::place(w, s);
            let goal = LEVELS[n.of.level as usize - 1];
            let right = if n.of.level == 1 { told_where(w, s) } else { t!("world_trader_view-next.xp", n = t.xp, goal = goal, at = told_where(w, s)) };
            let paint = |p: &egui::Painter, r: Rect| things_view::paint_place(p, w, r, s);
            if super::side::line(ui, &super::side::Line { paint: Some(&paint), text: &text, right: Some(&right), tip: Some(t!("world_trader_view-click")), ..Default::default() }).is_some() {
                go = Some(s.clone());
            }
        }
        ui.add_space(4.0);
        hint(ui, &if n.sure == Sure::Checked { t!("world_trader_view-checked") } else { t!("world_trader_view-likely") });
    });
    let clicked = behind.clicked() && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !r.contains(p));
    if let Some(s) = go {
        things_view::show_one(w, &s, None);
        open(w, &s);
    } else if !shut && !clicked {
        w.foresee.shown = Some(n);
    }
}

/// What one of the next gets: its number, its offers, the price of the dearest to look for — as it is, and after a cure.
fn next_line(ui: &mut egui::Ui, w: &Win, k: usize, offers: &[Offer], q: &crate::matching::Ask) {
    let names = w.things.names(&w.words);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), LINE), Sense::hover());
    let v = ui.visuals().clone();
    // What one looks at in it: what the words find, else what is enchanted, else what is sold.
    let found = |o: &&Offer| !q.is_empty() && super::find::fit(q, &things::sold(&names, &o.sell), "", Whose::Any).is_some();
    let of = offers.iter().find(found).or_else(|| offers.iter().find(|o| !o.sell.enchants.is_empty())).or_else(|| offers.iter().find(|o| o.sell.id != EMERALD)).or(offers.first());
    let lit = offers.iter().any(|o| found(&o));
    if lit {
        ui.painter().rect_filled(r, 6.0, chosen_fill(&v));
    }
    let font = egui::TextStyle::Body.resolve(ui.style());
    let text = |s: String, c: Color32| ui.painter().layout_no_wrap(s, font.clone(), c);
    let number = text((k + 1).to_string(), v.weak_text_color());
    ui.painter().galley(pos2(r.left() + 34.0 - number.size().x, r.center().y - number.size().y / 2.0), number, v.weak_text_color());
    let mut x = r.left() + 46.0;
    for o in offers {
        let s = if o.sell.id == EMERALD { &o.buy } else { &o.sell };
        w.things.icons.tinted(ui.painter(), Rect::from_center_size(pos2(x + 11.0, r.center().y), vec2(22.0, 22.0)), s, &names.thing(s), if o.sell.id == EMERALD { 0.5 } else { 1.0 });
        x += 27.0;
    }
    let mut said = vec![(k + 1).to_string()];
    said.extend(offers.iter().map(|o| if o.sell.id == EMERALD { t!("world_trader_view-buys", name = names.thing(&o.buy)) } else { t!("world_trader_view-sells", name = enchanted(&names, o), n = o.base()) }));
    if let Some(o) = of {
        let mut right = r.right() - 12.0;
        if o.buy.id == EMERALD && o.by > 0.0 {
            let t = Trader::default();
            let after = text(o.price(t.thinks(None, Cured::Now)).to_string(), *GREEN);
            right -= after.size().x;
            ui.painter().galley(pos2(right, r.center().y - after.size().y / 2.0), after, *GREEN);
            let was = text(o.base().to_string(), v.text_color());
            right = r.right() - 12.0 - 60.0 - was.size().x;
            ui.painter().galley(pos2(right, r.center().y - was.size().y / 2.0), was, v.text_color());
        }
        let name = if o.sell.id == EMERALD { t!("world_trader_view-buys", name = names.thing(&o.buy)) } else { enchanted(&names, o) };
        let color = if lit { v.strong_text_color() } else if o.sell.id == EMERALD { v.weak_text_color() } else { v.text_color() };
        let mut job = egui::text::LayoutJob::simple_singleline(name, font.clone(), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width((right - 12.0 - x).max(40.0));
        let g = ui.painter().layout_job(job);
        ui.painter().galley(pos2(x + 6.0, r.center().y - g.size().y / 2.0), g, color);
    }
    let tip = said[1..].join("\n");
    let said = said.join(", ");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, &said));
    resp.tip(tip);
}
