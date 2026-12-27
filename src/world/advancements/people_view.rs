//! Whose advancements are shown: the players of the world, in a menu at the right of the tabs; beside it, what is still to
//! do or the days. A world of one player has no menu.

use super::one_view::{date, head, person_name};
use super::view::{Ink, Kit, NAME, SMALL, words};
use super::{Page, Person, State, feats};
use crate::ui::icons::Icon;
use crate::ui::{Roomy, Tip, chip, chosen_fill, fold_arrow, green_button, keyboard_focus};
use crate::world::{Win, minutes_text};
use eframe::egui::{self, accesskit, Rect, Sense, pos2, vec2};

/// The tab's own buttons, at the right end of the tabs' row (`row`) or, where they do not fit there, under it.
pub(in crate::world) fn controls(ui: &mut egui::Ui, w: &mut Win, row: bool) {
    let mut s = std::mem::take(&mut w.advancements);
    if feats::ready(&s) {
        let (left, wraps) = (ui.available_width(), ui.layout().main_wrap);
        if row && (s.wide > 0.0 || wraps) {
            s.under = wraps || left < s.wide + 12.0;
        }
        if row && !s.under {
            ui.add_space((left - s.wide).max(0.0));
            buttons(ui, w, &mut s);
        } else if !row && s.under {
            ui.add_space(2.0);
            ui.horizontal(|ui| buttons(ui, w, &mut s));
        }
    }
    w.advancements = s;
    if std::mem::take(&mut w.advancements.recap) {
        crate::world::recap::open(w);
    }
}

fn buttons(ui: &mut egui::Ui, w: &Win, s: &mut State) {
    let from = ui.cursor().left();
    if s.set.as_ref().is_some_and(|x| !x.defs.is_empty()) {
        if s.people.len() > 1 {
            menu(ui, w, s);
        }
        for (page, text) in [(Page::Left, t!("advancements-page-left")), (Page::Days, t!("advancements-page-days"))] {
            if chip(ui, s.page == page, &text).clicked() {
                s.page = page;
            }
        }
    }
    let resp = ui.add(green_button(Icon::Picture, 16.0, t!("advancements-recap"))).tip(t!("advancements-recap.tip"));
    let end = resp.rect.right();
    s.recap = resp.clicked();
    if (s.wide - (end - from)).abs() > 0.5 {
        s.wide = end - from;
        ui.ctx().request_discard("the tab's buttons measured");
    }
}

/// The button with the player shown, and the menu of all.
fn menu(ui: &mut egui::Ui, w: &Win, s: &mut State) {
    let Some(set) = s.set.clone() else { return };
    let Some(who) = s.person().cloned() else { return };
    let v = ui.visuals().clone();
    let name = person_name(&who);
    let g = words(ui.painter(), &name, 14.5, v.text_color(), 150.0, 1);
    let (r, resp) = ui.allocate_exact_size(vec2(10.0 + 20.0 + 8.0 + g.size().x + 24.0, 34.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let look = ui.style().interact(&resp);
    ui.painter().rect(r, 16.0, look.weak_bg_fill, v.widgets.inactive.bg_stroke, egui::StrokeKind::Inside);
    let kit = Kit { set: &set, icons: &w.things.icons, pics: &s.pics };
    head(&kit, ui.painter(), Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), vec2(20.0, 20.0)), &who);
    let at = pos2(r.left() + 38.0, r.center().y - g.size().y / 2.0);
    ui.painter().galley(at, g, v.text_color());
    fold_arrow(ui.painter(), Rect::from_center_size(pos2(r.right() - 14.0, r.center().y + 0.5), vec2(8.0, 5.0)), true, v.text_color());
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Button, true, t!("advancements-player", name = name.clone())));
    let mut to = None;
    egui::Popup::menu(&resp).align(egui::RectAlign::BOTTOM_END).gap(4.0).show(|ui| {
        ui.set_width(310.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        egui::ScrollArea::vertical().max_height((ui.ctx().content_rect().height() * 0.6).max(200.0)).roomy(ui, |ui| {
            for p in &s.people {
                if player(ui, &kit, p, p.uuid == s.who).clicked() {
                    to = Some(p.uuid.clone());
                    ui.close();
                }
            }
        });
    });
    if let Some(uuid) = to {
        s.choose(&uuid);
    }
}

/// A line of the menu: the face, the name, when they last played and how long in all, how many are done.
fn player(ui: &mut egui::Ui, kit: &Kit, who: &Person, chosen: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    let done = who.count.as_ref().map(|c| c.done);
    // Told out of sight too: a screen reader goes through all of a server's hundreds.
    resp.widget_info(|| {
        let (name, about) = (person_name(who), about(who));
        let said = match done {
            Some(n) => format!("{name}. {about}. {}", t!("advancements-day", n = n)),
            None => format!("{name}. {about}"),
        };
        egui::WidgetInfo::selected(accesskit::Role::RadioButton, true, chosen, said)
    });
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let v = ui.visuals().clone();
    let (p, ink) = (ui.painter(), Ink::plain(&v));
    if chosen {
        p.rect_filled(r, 10.0, chosen_fill(&v));
    } else if resp.hovered() || keyboard_focus(&resp) {
        p.rect_filled(r, 10.0, v.widgets.hovered.weak_bg_fill);
    }
    head(kit, p, Rect::from_center_size(pos2(r.left() + 26.0, r.center().y), vec2(34.0, 34.0)), who);
    let g = words(p, &done.map_or_else(String::new, |n| n.to_string()), 18.0, ink.strong, 80.0, 1);
    let right = r.right() - 12.0 - g.size().x;
    p.galley(pos2(right, r.center().y - g.size().y / 2.0), g, ink.strong);
    let (left, name, about) = (r.left() + 54.0, person_name(who), about(who));
    let a = words(p, &name, NAME, ink.strong, right - left - 10.0, 1);
    let b = words(p, &about, SMALL, ink.weak, right - left - 10.0, 1);
    let top = r.center().y - (a.size().y + b.size().y) / 2.0;
    let h = a.size().y;
    p.galley(pos2(left, top), a, ink.strong);
    p.galley(pos2(left, top + h), b, ink.weak);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// "это ты · 142 ч", "28 ноября · 23 ч".
fn about(who: &Person) -> String {
    let now = crate::time::now();
    let local = |at: u64| at as i64 + crate::os::local_offset(at);
    let seen = match who.seen {
        _ if who.you => t!("advancements-you"),
        0 => String::new(),
        at if local(at).div_euclid(86_400) == local(now).div_euclid(86_400) => t!("world-legend-today"),
        at => date(local(at)),
    };
    let played = who.played.filter(|t| *t > 0).map(minutes_text).unwrap_or_default();
    match (seen.is_empty(), played.is_empty()) {
        (false, false) => t!("advancements-seen", seen = seen, played = played),
        _ => seen + &played,
    }
}
