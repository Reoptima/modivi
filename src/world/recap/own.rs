//! A background the player finds themselves: the picture's window steps aside for the world's 3D map, over it a frame shows
//! what will be on the picture, and a plate takes the view or goes back without one.

use super::jobs::Job;
use super::places::Kind;
use super::{Recap, What};
use crate::ui::icons::Icon;
use crate::ui::{Tip, green_button, in_order};
use crate::world::{Tab, View, Win, map, view3d};
use eframe::egui::{self, Color32, Rect, pos2, vec2};

/// The player is in the 3D map for it.
pub struct Own {
    to: (usize, [f32; 3]), // the dimension and the place it opens at
    opened: bool,
    taken: bool, // the view is being drawn as a picture
    leave: bool,
}

/// Goes to the 3D map: to the place shown, else home.
pub fn start(w: &mut Win, r: &mut Recap) {
    let place = |what: What| r.back(what).and_then(|b| b.place);
    let to = r.chosen.and_then(place).or_else(|| place(What::Place(Kind::Home))).or_else(|| place(What::Map));
    let Some(to) = to else { return };
    r.own = Some(Own { to, opened: false, taken: false, leave: false });
    if let Ok(mut desk) = r.desk.lock() {
        desk.rest(std::time::Duration::ZERO); // the 3D map has its own
    }
    view3d::leave(w);
    show_map(w, Tab::Map);
}

fn show_map(w: &mut Win, tab: Tab) {
    w.tab = tab;
    if let Some(m) = w.map.as_mut() {
        (m.dirty, m.requeue) = (true, true);
    }
}

/// Before the world's window is drawn: opens the 3D map once its dimension is there; the picture's window comes back when
/// the player left it.
pub fn tick(w: &mut Win) {
    let Some(mut own) = w.recap.as_mut().and_then(|r| r.own.take()) else { return };
    if own.leave || own.opened && w.solid.open.is_none() || w.tab != Tab::Map {
        view3d::leave(w);
        show_map(w, Tab::Advancements);
        return;
    }
    if !own.opened {
        let (dim, [x, _, z]) = own.to;
        if w.dim != dim {
            w.go = Some((dim, Some(View { x: x as f64, z: z as f64, scale: 1.0 })));
        } else {
            view3d::open(w, Some((x.floor() as i32 >> 4, z.floor() as i32 >> 4)));
            own.opened = w.solid.open.is_some();
        }
    }
    if let Some(r) = w.recap.as_mut() {
        r.own = Some(own);
    }
}

/// The view taken, once the card has drawn it.
pub fn taken(w: &mut Win, r: &mut Recap) -> Option<Job> {
    let own = r.own.as_mut().filter(|o| o.taken)?;
    let (raw, wide, high) = view3d::shot(w)?;
    (own.taken, own.leave) = (false, true);
    Some(Job::Own(raw, wide, high))
}

/// Over the 3D map `rect`, under its plates: what of it will be on the picture.
pub fn frame(ui: &egui::Ui, w: &Win, rect: Rect) {
    if w.recap.as_ref().is_none_or(|r| r.own.is_none()) {
        return;
    }
    let size = if rect.width() < rect.height() * 16.0 / 9.0 { vec2(rect.width(), rect.width() * 9.0 / 16.0) } else { vec2(rect.height() * 16.0 / 9.0, rect.height()) };
    let r = Rect::from_center_size(rect.center(), size).shrink(1.0);
    let p = ui.painter();
    let out = Color32::from_black_alpha(130);
    for side in [rect.with_max_x(r.left()), rect.with_min_x(r.right()), rect.with_max_y(r.top()), rect.with_min_y(r.bottom())] {
        if side.width() > 2.0 && side.height() > 2.0 {
            p.rect_filled(side, 0.0, out);
        }
    }
    p.rect_stroke(r, 0.0, egui::Stroke::new(3.0, Color32::from_black_alpha(150)), egui::StrokeKind::Inside);
    p.rect_stroke(r.shrink(1.0), 0.0, egui::Stroke::new(1.0, Color32::WHITE), egui::StrokeKind::Inside);
}

/// What to do here and its buttons, in the middle of the top of `area`, `down` under what the map has there. In a low view
/// the buttons alone, at the left: the middle is taken by «Кнопки движения». What to do is their tip there.
pub fn plate(ui: &mut egui::Ui, w: &mut Win, area: Rect, down: f32) {
    let Some(own) = w.recap.as_mut().and_then(|r| r.own.as_mut()) else { return };
    let wide = (area.width() - 40.0).min(420.0);
    let (ready, mut shoot) = (w.solid.open.is_some(), false);
    let top = area.top() + map::plate_size(ui, "dims").y + 8.0 + down;
    let low = area.height() < map::LOW;
    map::plate(
        ui,
        "recap-own",
        |s| pos2(if low { area.left() } else { area.center().x - s.x / 2.0 }, top),
        |ui| {
            ui.set_max_width(wide);
            // Centred, it would be as wide as it may.
            ui.with_layout(egui::Layout::top_down(if low { egui::Align::Min } else { egui::Align::Center }), |ui| {
                if !low {
                    ui.add(egui::Label::new(t!("recap-own-hint")).wrap());
                    ui.add_space(4.0);
                }
                in_order(ui, |ui| {
                    let take = ui.add_enabled(ready && !own.taken, green_button(Icon::Picture, 16.0, t!("recap-own-take")));
                    let take = if low { take.tip(t!("recap-own-hint")) } else { take };
                    if take.clicked() {
                        (own.taken, shoot) = (true, true);
                    }
                    if ui.button(t!("recap-own-leave")).clicked() {
                        own.leave = true;
                    }
                });
            });
        },
    );
    if shoot {
        view3d::shoot(w);
    }
}
