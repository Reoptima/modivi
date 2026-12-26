//! «История»: day by day what was done, the last first. The big ones (challenges, goals, where a page begins) each on a card
//! over their page's picture, the rest as badges. The days come from the game itself: it writes when each was done.

use super::defs::{Frame, Set};
use super::pics;
use super::record::{Day, Record};
use super::view::{BIG, Cells, Ink, Kit, NAME, SMALL, Shade, TEXT, edge, said, words};
use super::{Page, State};
use crate::ui::{GREEN, Tip, columns, hint};
use crate::world::Win;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, accesskit, pos2, vec2};

/// A card, a badge, the space between them.
const CARD: (f32, f32) = (236.0, 74.0);
const BADGE: f32 = 34.0;
const GAP: f32 = 10.0;
/// What is over a day's badges, what is under them.
const HEAD: f32 = 30.0;
const UNDER: f32 = 20.0;
/// No more cards a day than this: the rest are badges.
const CARDS: usize = 6;

/// A day laid out: where it begins, its cards and badges, how high it is.
struct Laid {
    top: f32,
    high: f32,
}

pub(super) fn days(ui: &mut egui::Ui, w: &Win, s: &mut State, set: &Set, r: &Record) {
    if s.days.is_empty() {
        hint(ui, &t!("advancements-days-none"));
        return;
    }
    let kit = Kit { set, icons: &w.things.icons, pics: &s.pics };
    let wide = ui.available_width();
    // Room for the day's number at the left, less of it in a narrow window.
    let side = if wide < 560.0 { 74.0 } else { 104.0 };
    let line = side + 14.0;
    let (from, room) = (line + 20.0, wide - line - 20.0);
    let small = pics::sharp(ui.ctx(), BADGE);
    let cols = columns(room, GAP, CARD.0, 6).max(1);
    let card = if cols == 1 { room.min(440.0) } else { CARD.0.max(((room - GAP * (cols - 1) as f32) / cols as f32).min(260.0)) };
    let origin = ui.cursor().min;
    let (mut y, mut laid, mut at) = (0.0, Vec::new(), Vec::new());
    for day in &s.days {
        let (big, rest) = split(set, day);
        let mut x = 0.0;
        let mut top = y + HEAD;
        for (k, &d) in big.iter().enumerate() {
            if k > 0 && x + card > room + 1.0 {
                (x, top) = (0.0, top + CARD.1 + GAP);
            }
            at.push((d, Rect::from_min_size(origin + vec2(from + x, top), vec2(card, CARD.1))));
            x += card + GAP;
        }
        // The badges go on beside the cards while there is room, their middles on one line; then in rows of their own.
        let mut row = CARD.1;
        for &d in &rest {
            if x + small > room {
                (x, top, row) = (0.0, top + row + if row > small { GAP } else { 6.0 }, small);
            }
            at.push((d, Rect::from_min_size(origin + vec2(from + x, top + (row - small) / 2.0), vec2(small, small))));
            x += small + 7.0;
        }
        let high = top + row + UNDER - y;
        laid.push(Laid { top: y, high });
        y += high;
    }
    let (place, _) = ui.allocate_exact_size(vec2(wide, y - UNDER), Sense::hover());
    let shift = place.min - origin;
    at.iter_mut().for_each(|a| a.1 = a.1.translate(shift));
    let v = ui.visuals().clone();
    let ink = Ink::plain(&v);
    ui.painter().vline(place.left() + line, place.y_range(), Stroke::new(2.0, edge(&v).color));
    for (day, l) in s.days.iter().zip(&laid) {
        let r = Rect::from_min_size(place.min + vec2(0.0, l.top), vec2(wide, l.high));
        if ui.is_rect_visible(r) {
            head(ui, day, r, side, from, ink);
        }
    }
    let cells = Cells::new(ui.scope_id().with("days"), at, s.def);
    let mut to = cells.arrows(ui);
    let mut open = false;
    for &(d, r_) in &cells.at {
        if !ui.is_rect_visible(r_) && cells.stop != Some(d) {
            continue;
        }
        let resp = cells.cell(ui, d, r_);
        let (def, p) = (&set.defs[d], ui.painter());
        let whose = &set.sources[def.source].name;
        if r_.height() > small + 1.0 {
            kit.backdrop(p, r_, CornerRadius::same(12), &set.sections[def.section].back, super::view::panel_fill(&v), Shade::Fade);
            let line = if resp.hovered() { Stroke::new(1.0, *GREEN) } else { edge(&v) };
            p.rect_stroke(r_, 12.0, line, StrokeKind::Inside);
            let badge = pics::sharp(ui.ctx(), 50.0);
            kit.badge(p, pos2(r_.left() + 12.0 + badge / 2.0, r_.center().y), 50.0, def, true);
            let ink = Ink::over(&v);
            let left = r_.left() + badge + 24.0;
            let name = words(p, &def.title, 15.5, ink.strong, r_.right() - 10.0 - left, 2);
            let from = words(p, whose, SMALL, ink.weak, r_.right() - 10.0 - left, 1);
            let top = r_.center().y - (name.size().y + from.size().y) / 2.0;
            let h = name.size().y;
            p.galley(pos2(left, top), name, ink.strong);
            p.galley(pos2(left, top + h), from, ink.weak);
        } else {
            if resp.hovered() {
                p.rect_filled(r_.expand(2.0), 6.0, v.widgets.hovered.weak_bg_fill);
            }
            kit.badge(p, r_.center(), BADGE, def, true);
        }
        said(&resp, format!("{}, {whose}. {}", def.title, super::view::state(set, r, d)), s.def == Some(d));
        let tip = [def.title.as_str(), whose, &def.about].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
        if resp.tip(tip).clicked() {
            (to, open) = (Some(d), true);
        }
    }
    if let Some(d) = to {
        s.pick(d);
    }
    if open {
        (s.page, s.to_def) = (Page::Left, true);
    }
}

/// A day's advancements: those told of on cards, and the rest. Where none is of the big ones, its first is.
fn split(set: &Set, day: &Day) -> (Vec<usize>, Vec<usize>) {
    let rank = |d: &usize| match set.defs[*d].frame {
        Frame::Challenge => 0,
        Frame::Goal => 1,
        Frame::Task if set.defs[*d].first => 2,
        Frame::Task => 3,
    };
    let mut big: Vec<usize> = day.defs.iter().copied().filter(|d| rank(d) < 3).collect();
    big.sort_by_key(rank);
    big.truncate(CARDS);
    if big.is_empty() {
        big.extend(day.defs.last());
    }
    let rest = day.defs.iter().copied().filter(|d| !big.contains(d)).collect();
    (big, rest)
}

/// The day: its number and month at the left of the line, how many were done and the day of the week at its right.
fn head(ui: &egui::Ui, day: &Day, r: Rect, side: f32, from: f32, ink: Ink) {
    let p = ui.painter();
    let [year, month, n, ..] = crate::time::civil(day.day * 86_400);
    let this = crate::time::civil(crate::time::now() as i64)[0] == year;
    let number = words(p, &n.to_string(), BIG, ink.strong, side, 1);
    let name = t!("advancements-month", month = month);
    let name = if this { name } else { t!("advancements-month-year", month = name, year = year.to_string()) };
    let name = words(p, &name, TEXT, ink.weak, side, 2);
    let right = r.left() + side;
    let put = |at: Pos2, g: std::sync::Arc<egui::Galley>| p.galley(at, g, ink.strong);
    let mid = r.top() + 12.0; // the line the heading stands on
    let top = mid - number.size().y / 2.0 + 4.0;
    let under = top + number.size().y - 4.0;
    put(pos2(right - number.size().x, top), number);
    put(pos2(right - name.size().x, under), name);
    p.rect_filled(Rect::from_center_size(pos2(right + 14.0, mid), vec2(12.0, 12.0)), 3.0, Color32::from_rgb(62, 193, 115));
    let count = t!("advancements-day", n = day.defs.len());
    let week = t!("advancements-weekday", day = (day.day + 3).rem_euclid(7) + 1); // 1 January 1970 was a Thursday
    let g = words(p, &count, NAME, ink.strong, r.width(), 1);
    let x = r.left() + from + g.size().x + 10.0;
    put(pos2(r.left() + from, mid - g.size().y / 2.0), g);
    let g = words(p, &week, TEXT, ink.weak, r.width(), 1);
    put(pos2(x, mid - g.size().y / 2.0), g);
    let resp = ui.interact(Rect::from_min_size(r.min, vec2(r.width(), HEAD - 4.0)), ui.scope_id().with(("day", day.day)), Sense::hover());
    let said = format!("{}, {week}. {count}", super::one_view::date(day.day * 86_400));
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Heading, true, &said));
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_level(2));
}
