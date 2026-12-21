//! A mob one rides as the window shows it (what it is like: `mob/ride.rs`): its numbers with bars on the card beside the
//! list, and the line under its kind in the list that puts the fast, the high-jumping or the roomy first.

use super::Win;
use super::mob::ride::{self, Kind, Order, Stat, Stats};
use super::things::{self, Lot, Of, Spot};
use crate::ui::{GREEN, Tip, hint};
use eframe::egui::{self, Rect, Sense, WidgetInfo, accesskit, pos2, vec2};
use std::collections::HashMap;

/// What a place's mob is like, if one rides it.
pub(super) fn stats(w: &Win, s: &Spot) -> Option<Stats> {
    let m = things::mob(w, s)?;
    w.things.census.ride(s.key, m).map(|r| r.stats())
}

/// The kind of a lot of mobs one rides.
pub(super) fn kind(l: &Lot) -> Option<Kind> {
    (l.of == Of::Mob).then(|| l.key.strip_prefix("mobs ")).flatten().and_then(ride::kind)
}

/// The places of each lot of mobs one rides in the order chosen for it (`orders`, by the lot's key); the nearest first
/// where they are alike.
pub(super) fn sort(w: &Win, lots: &mut [Lot], orders: &HashMap<String, Order>) {
    for l in lots {
        let Some(&o) = orders.get(&l.key).filter(|&&o| o != Order::Near) else { continue };
        let mut keyed: Vec<((f32, f32), Spot)> = std::mem::take(&mut l.spots).into_iter().map(|s| (stats(w, &s).and_then(|st| o.key(&st)).unwrap_or((f32::MIN, f32::MIN)), s)).collect();
        keyed.sort_by(|a, b| b.0.0.total_cmp(&a.0.0).then(b.0.1.total_cmp(&a.0.1)));
        l.spots = keyed.into_iter().map(|k| k.1).collect();
    }
}

/// The words at the right of a place: its speed, its jump or its bag, as they are put first.
pub(super) fn right(st: &Stats, o: Order) -> Option<String> {
    match o {
        Order::Fast => st.speed.map(|s| ride::speed_text(s.value)),
        Order::High => st.jump.map(|s| ride::jump_text(s.value)),
        Order::Roomy => st.bag.map(|s| ride::bag_text(s.value)),
        Order::Near => None,
    }
}

fn word(o: Order) -> String {
    match o {
        Order::Near => t!("world_things-ride-near"),
        Order::Fast => t!("world_things-ride-fast"),
        Order::High => t!("world_things-ride-high"),
        Order::Roomy => t!("world_things-ride-roomy"),
    }
}

/// The line's words for a screen reader and the list's keys: «Сначала: быстрые».
pub(super) fn order_name(o: Order) -> String {
    t!("world_things-ride-order", way = word(o))
}

/// The line «Сначала: ближние · быстрые · прыгучие» (`rect` the line, the words from `left`), the way chosen green and
/// the one under the pointer underlined. A click takes the way clicked; on «Сначала:», the next one.
pub(super) fn order_line(ui: &egui::Ui, rect: Rect, left: f32, kind: Kind, now: Order, resp: &egui::Response) -> Option<Order> {
    let v = ui.visuals();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let p = ui.painter();
    let mut x = left;
    let mut put = |text: String, color: egui::Color32, gap: f32| {
        let g = p.layout_no_wrap(text, font.clone(), color);
        let r = Rect::from_min_size(pos2(x + gap, rect.center().y - g.size().y / 2.0), g.size());
        p.galley(r.min, g, color);
        x = r.right();
        r
    };
    put(t!("world_things-ride-first"), v.weak_text_color(), 0.0);
    let hover = resp.hover_pos();
    let mut clicked = None;
    for (k, &o) in Order::ways(kind).iter().enumerate() {
        if k > 0 {
            put(" · ".to_string(), v.weak_text_color(), 0.0);
        }
        let r = put(word(o), if o == now { *GREEN } else { v.text_color() }, if k == 0 { 6.0 } else { 0.0 });
        let on = hover.is_some_and(|h| h.x >= r.left() - 4.0 && h.x <= r.right() + 4.0);
        if on && o != now {
            p.hline(r.x_range(), r.bottom(), egui::Stroke::new(1.0, v.text_color()));
        }
        if on && resp.clicked() {
            clicked = Some(o);
        }
    }
    resp.widget_info(|| WidgetInfo::labeled(accesskit::Role::Button, true, order_name(now)));
    resp.clicked().then(|| clicked.unwrap_or(now.next(kind)))
}

/// A line of the card: its name, its tip, the number and how it is said, and the best as the line under the bars says it.
struct Line {
    name: String,
    tip: Option<String>,
    stat: Stat,
    text: String,
    unit: fn(f32) -> String,
    best: fn(f32) -> String,
}

/// On the card: speed, jump, health, bag, each with a bar from the worst its kind can have to the best, and what the best
/// is under them.
pub(super) fn card(ui: &mut egui::Ui, w: &Win, spot: &Spot) {
    let Some(st) = stats(w, spot) else { return };
    let llama = things::mob(w, spot).and_then(|m| ride::kind(w.things.census.name(m.id))) == Some(Kind::Llama);
    let health = |v: f32| (v as u32).to_string();
    let mut lines: Vec<Line> = Vec::new();
    if let Some(s) = st.speed {
        let text = match st.run {
            Some(r) => t!("world_things-ride-speed-run", speed = ride::speed_text(s.value), run = ride::speed_text(r)),
            None => ride::speed_text(s.value),
        };
        lines.push(Line { name: t!("world_things-ride-speed-label"), tip: None, stat: s, text, unit: ride::speed_text, best: ride::speed_text });
    }
    if let Some(s) = st.jump {
        let best = |v| t!("world_things-ride-line-jump", jump = ride::jump_text(v));
        lines.push(Line { name: t!("world_things-ride-jump-label"), tip: Some(t!("world_things-ride-jump-label.tip")), stat: s, text: ride::jump_text(s.value), unit: ride::jump_text, best });
    }
    if let Some(s) = st.health {
        let best = |v: f32| t!("world_things-ride-line-health", n = v as u32);
        lines.push(Line { name: t!("world_things-ride-health-label"), tip: None, stat: s, text: health(s.value), unit: health, best });
    }
    if let Some(s) = st.bag {
        let best = |v| t!("world_things-ride-line-bag", bag = ride::bag_text(v));
        lines.push(Line { name: t!("world_things-ride-bag-label"), tip: None, stat: s, text: ride::bag_text(s.value), unit: ride::bag_text, best });
    }
    let font = egui::TextStyle::Body.resolve(ui.style());
    let label = lines.iter().map(|l| ui.painter().layout_no_wrap(l.name.clone(), font.clone(), egui::Color32::WHITE).size().x).fold(0.0, f32::max) + 12.0;
    ui.add_space(2.0);
    for l in &lines {
        bar(ui, (&l.name, label), l.tip.as_deref(), &l.stat, &l.text, l.unit);
    }
    if llama {
        hint(ui, &t!("world_things-ride-llama"));
    }
    let best: Vec<String> = lines.iter().filter_map(|l| l.stat.scale.map(|(_, hi)| (l.best)(hi))).collect();
    if !best.is_empty() {
        hint(ui, &t!("world_things-ride-best", best = best.join(", ")));
    }
}

/// One line of the card: the name (`label` wide), the bar if it has one, the number; a meter for a screen reader.
fn bar(ui: &mut egui::Ui, (name, label): (&str, f32), tip: Option<&str>, s: &Stat, text: &str, unit: fn(f32) -> String) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let v = ui.visuals().clone();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let p = ui.painter();
    let g = p.layout_no_wrap(name.to_string(), font.clone(), v.weak_text_color());
    p.galley(pos2(rect.left(), rect.center().y - g.size().y / 2.0), g, v.weak_text_color());
    let mut x = rect.left() + label;
    if let Some(share) = s.share() {
        let track = Rect::from_min_size(pos2(x, rect.center().y - 3.0), vec2(96.0, 6.0));
        p.rect_filled(track, 3.0, v.widgets.inactive.bg_fill);
        p.rect_filled(Rect::from_min_max(track.min, pos2(track.left() + track.width() * share.max(0.05), track.bottom())), 3.0, *GREEN);
        x = track.right() + 10.0;
    }
    let g = p.layout_no_wrap(text.to_string(), font, v.text_color());
    p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, v.text_color());
    let said = match s.scale {
        Some((_, hi)) => t!("world_things-ride-meter", what = name, value = text, best = unit(hi)),
        None => t!("world_things-ride-value", what = name, value = text),
    };
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        n.set_role(if s.scale.is_some() { accesskit::Role::Meter } else { accesskit::Role::Label });
        n.set_label(said.clone());
        if let Some((lo, hi)) = s.scale {
            n.set_numeric_value(s.value as f64);
            n.set_min_numeric_value(lo as f64);
            n.set_max_numeric_value(hi.max(s.value) as f64);
        }
    });
    if let Some(t) = tip {
        resp.tip(t);
    }
}
