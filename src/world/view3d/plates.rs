//! What is over the 3D view: all the map has over it, in the same places — the layers, finding, the dimensions, the lists,
//! the height cut, the buttons — and what 3D adds to them: how one moves, how the land is shown (in the layers' panel). What
//! one points at is told by `hud.rs`.

use super::moves::{self, Held, Step};
use super::{Fly, Win};
use crate::ui::Tip;
use crate::ui::icons::Icon;
use crate::world::{find, map, marks};
use eframe::egui::{self, Color32, Rect, RichText, pos2, vec2};

/// The plates over the view; whether it is to close.
pub(super) fn over_view(ui: &mut egui::Ui, w: &mut Win, rect: Rect, now: f64) -> bool {
    let area = rect.shrink(map::EDGE);
    if w.bare {
        map::bare_back(ui, w, area);
        return false;
    }
    crate::world::recap::own::frame(ui, w, rect);
    map::top_left(ui, w, area);
    let at = map::top_right(ui, w, area);
    let low = area.bottom() - map::plate_size(ui, "3d-buttons").y - 6.0;
    let strip = map::height(ui, w, area, &at, low);
    // The row of buttons in two when, as one, it would leave the line at the bottom less than half the width.
    let wide = ui.ctx().data(|d| d.get_temp::<f32>(egui::Id::unique("world-3d-row"))).unwrap_or(0.0);
    let (buttons, close) = buttons(ui, w, area, wide + 22.0 > area.width() / 2.0);
    let line = status(ui, w, area, buttons);
    super::study_view::card(ui, w, area, strip.left() - 8.0, buttons.top() - 8.0);
    super::xray_view::plate(ui, w, area);
    crate::world::portal_view::plan_card(ui, w, area, strip.left() - 8.0, buttons.top() - 8.0);
    find::over_view(ui, w, area, line.top() - 8.0, buttons, strip);
    super::hud::over_view(ui, w, area, now);
    let ray = if super::xray_view::on(w) { map::plate_size(ui, "3d-xray").y + 8.0 } else { 0.0 };
    crate::world::recap::own::plate(ui, w, area, ray);
    close
}

/// Esc closes what is open over the view, one at a time: whether there was something.
pub(super) fn close_one(ctx: &egui::Context, w: &mut Win) -> bool {
    super::chest::close(ctx, w)
}

/// The row at the bottom right: «Кнопки движения», how one moves (turning round a point or flying), going to the player
/// and to the north, the tools, back to the map. While «Кнопки движения» is on, over it a button for each thing the
/// mouse and the keys do: moving, turning and tilting as W A S D and Q E R F stand on the keys, up and down, nearer (or
/// faster), looking nearer, through blocks. `narrow`: the row in two, all at the right.
fn buttons(ui: &mut egui::Ui, w: &mut Win, area: Rect, narrow: bool) -> (Rect, bool) {
    let now = ui.input(|i| i.time);
    let ctx = ui.ctx().clone();
    let here = w.map.as_ref().is_some_and(|m| w.layer.marks.iter().any(|p| p.kind == marks::Kind::Player && p.dim == m.dim.id));
    let (studying, mut study) = (w.solid.study.on, false);
    let (xray, mut ray) = (super::xray_view::state(w), false);
    let (plan_state, mut plan) = (crate::world::portal_view::plan_state(w), false);
    let (pad, mut moves) = (map::moves_shown(ui, w), false);
    let Some(o) = w.solid.open.as_mut() else { return (Rect::NOTHING, false) };
    let (flying, among, yaw) = (o.fly.is_some(), o.fly.is_some_and(|f| f.body.is_some()), o.cam.yaw);
    let (mut held, mut step) = (Held::default(), Step::default());
    let (mut fly, mut through) = (flying, !among);
    let (mut player, mut north, mut surface, mut close, mut zoom, mut shoot) = (false, false, false, false, false, false);
    let kept = o.zoom.kept;
    let (widths, plate) = map::plate(
        ui,
        "3d-buttons",
        |s| area.right_bottom() - s,
        |ui| {
            let mut rows = map::Rows::new(ui, "3d-buttons", narrow);
            let mut zoomed = 0.0;
            if pad {
                // Held by the mouse, or a step by the keyboard.
                let mut push = |b: egui::Response, hold: &mut dyn FnMut(&mut Held), one: &mut dyn FnMut(&mut Step)| {
                    if b.is_pointer_button_down_on() {
                        hold(&mut held);
                    } else if b.clicked() {
                        one(&mut step);
                    }
                };
                for top in [true, false] {
                    rows.row(ui, 0, |ui| {
                        // Moving (true) or turning and tilting, as the keys stand: Q W E and R over A S D and F.
                        let keys = if top {
                            [(Icon::TurnLeft, false, -1.0, 0.0, t!("world_map-3d-left")), (Icon::Up, true, 0.0, 1.0, t!("world_map-3d-move-ahead")), (Icon::TurnRight, false, 1.0, 0.0, t!("world_map-3d-right")), (Icon::TiltUp, false, 0.0, 1.0, t!("world_map-3d-up"))]
                        } else {
                            [(Icon::Left, true, -1.0, 0.0, t!("world_map-3d-move-left")), (Icon::Down, true, 0.0, -1.0, t!("world_map-3d-move-back")), (Icon::Right, true, 1.0, 0.0, t!("world_map-3d-move-right")), (Icon::TiltDown, false, 0.0, -1.0, t!("world_map-3d-down"))]
                        };
                        for (icon, go, a, b, tip) in keys {
                            let r = map::square(ui, Some(icon), "", &tip);
                            if go {
                                push(r, &mut |h| (h.go[0], h.go[1]) = (h.go[0] + a, h.go[1] + b), &mut |s| (s.right, s.ahead) = (s.right + a, s.ahead + b));
                            } else {
                                push(r, &mut |h| (h.turn, h.tilt) = (h.turn + a, h.tilt + b), &mut |s| (s.turn, s.tilt) = (s.turn + a, s.tilt + b));
                            }
                        }
                        map::gap(ui);
                        if flying {
                            let (icon, up, tip) = if top { (Icon::Rise, 1.0, t!("world_map-3d-rise")) } else { (Icon::Sink, -1.0, t!("world_map-3d-sink")) };
                            push(map::square(ui, Some(icon), "", &tip), &mut |h| h.go[2] += up, &mut |s| s.up += up);
                            if top {
                                surface = map::square(ui, Some(Icon::Land), "", &t!("world_map-3d-surface")).clicked();
                            } else {
                                map::hole(ui);
                            }
                            map::gap(ui);
                        }
                        let (sign, by, tip) = match (top, flying) {
                            (true, true) => ("+", 1.0, t!("world_map-3d-faster")),
                            (false, true) => ("–", -1.0, t!("world_map-3d-slower")),
                            (true, false) => ("+", 1.0, t!("world_map-nearer")),
                            (false, false) => ("–", -1.0, t!("world_map-farther")),
                        };
                        if map::square(ui, None, sign, &tip).clicked() {
                            zoomed += by;
                        }
                        if top {
                            zoom = zoom_square(ui, kept);
                        }
                        if top && flying {
                            map::gap(ui);
                            crate::ui::tick(ui, &mut through, t!("world_map-3d-through")).tip(t!("world_map-3d-through.tip"));
                        }
                    });
                }
            }
            let mut ways = |ui: &mut egui::Ui| {
                moves = map::moves_square(ui, pad);
                for (on, name, tip) in [(false, t!("world_map-3d-orbit"), t!("world_map-3d-orbit.tip")), (true, t!("world_map-3d-fly"), t!("world_map-3d-fly.tip"))] {
                    if crate::ui::chip(ui, fly == on, &name).tip(tip).clicked() {
                        fly = on;
                    }
                }
            };
            let mut rest = |ui: &mut egui::Ui| {
                let tip = if here { t!("world_map-to-player") } else { t!("world_map-to-player.none") };
                player = ui.add_enabled_ui(here, |ui| map::square(ui, Some(Icon::Target), "", &tip)).inner.clicked();
                north = compass(ui, yaw).clicked();
                map::gap(ui);
                study = super::study_view::square(ui, studying);
                ray = super::xray_view::square(ui, &xray);
                plan = crate::world::portal_view::plan_square(ui, plan_state);
                shoot = map::square(ui, Some(Icon::Picture), "", &t!("world_map-3d-shoot")).clicked();
                map::gap(ui);
                close = map::square(ui, None, &t!("world_map-3d"), &t!("world_map-3d.back")).clicked();
            };
            if narrow {
                rows.row(ui, 1, &mut ways);
                rows.row(ui, 2, &mut rest);
            } else {
                rows.row(ui, 1, |ui| {
                    ways(ui);
                    map::gap(ui);
                    rest(ui);
                });
            }
            step.zoom += zoomed;
            (rows.widths(ui), ui.spacing().item_spacing.x)
        },
    );
    // How wide the row would be as one, whichever it is now: whether it is to be two does not change by itself.
    let (widths, spacing) = widths;
    let main = &widths[widths.len().saturating_sub(if narrow { 2 } else { 1 })..];
    let wide = main.iter().sum::<f32>() + (main.len() as f32 - 1.0) * (map::GROUP + spacing);
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("world-3d-row"), wide));
    if held.go != [0.0; 3] || held.turn != 0.0 || held.tilt != 0.0 || step != Step::default() {
        ctx.request_repaint(); // they count from the next frame
    }
    o.pressed = moves::Pressed { held, step };
    if !o.closing {
        if fly != flying {
            moves::set_flying(&ctx, o, fly);
        } else if flying && through == among {
            moves::through(o);
        }
        if zoom {
            o.zoom.kept = !kept;
            ctx.request_repaint();
        }
        if north {
            moves::to_north(o, now);
        }
        if surface {
            moves::to_surface(o, now);
        }
        if fly != flying || north || surface || through == among {
            ctx.request_repaint();
        }
    }
    if moves {
        map::set_moves(w, !pad);
    }
    if shoot || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F2)) {
        w.solid.shoot = true;
        ctx.request_repaint();
    }
    if study {
        super::study_view::toggle(w);
        if w.solid.study.on {
            crate::world::portal_view::close(w); // one card at a time
        }
        ctx.request_repaint();
    }
    if ray {
        super::xray_view::toggle(&ctx, w);
    }
    if plan {
        crate::world::portal_view::plan_toggle(&ctx, w);
        ctx.request_repaint();
    }
    if player {
        map::to_player(w);
        ctx.request_repaint();
    }
    (plate, close)
}

/// A square that switches something on and off: ringed while on, and pressed or not for a screen reader.
pub(super) fn ringed(ui: &egui::Ui, b: &egui::Response, on: bool) {
    use egui::accesskit::Toggled;
    b.ctx.accesskit_node_builder(b.id, |n| n.set_toggled(if on { Toggled::True } else { Toggled::False }));
    if on {
        map::ring(ui, b);
    }
}

/// Looking nearer: C held, or this pressed (`kept`). Whether it was clicked.
fn zoom_square(ui: &mut egui::Ui, kept: bool) -> bool {
    let b = map::square(ui, None, "×", &t!("world_map-3d-zoom"));
    ringed(ui, &b, kept);
    b.clicked()
}

/// A button with a needle that points north as the camera is turned (`yaw`).
fn compass(ui: &mut egui::Ui, yaw: f32) -> egui::Response {
    let b = map::square(ui, None, "", &t!("world_map-3d-north"));
    let (sin, cos) = yaw.sin_cos();
    let at = |x: f32, y: f32| b.rect.center() + vec2(x * cos - y * sin, x * sin + y * cos);
    let half = |tip: f32, color: Color32| egui::Shape::convex_polygon(vec![at(0.0, tip), at(4.0, 0.0), at(-4.0, 0.0)], color, egui::Stroke::NONE);
    let rest = ui.visuals().weak_text_color();
    ui.painter().extend([half(10.0, rest), half(-10.0, Color32::from_rgb(0xE0, 0x4B, 0x3F))]);
    b
}

/// The line at the bottom: «?», how to move (while hints are shown) or how the view is made, where one is (turning round
/// a point: where it looks), which way one looks and, flying, how fast.
fn status(ui: &mut egui::Ui, w: &mut Win, area: Rect, buttons: Rect) -> Rect {
    let live = w.live.open.then(|| if w.server.is_some() { t!("world_map-3d-live.server") } else { t!("world_map-3d-live") });
    let hints = w.hint_shown;
    let Some(o) = w.solid.open.as_ref() else { return area };
    // What is told whatever the «?»: the view is not there, and why; else how to move, only with hints.
    let (text, hint) = match (&o.shape, o.gpu.lock().map(|g| g.failed).unwrap_or(false)) {
        (_, true) => (t!("world_map-3d-unsupported"), false),
        (None, _) => (t!("world_map-3d-making"), false),
        (Some(s), _) if s.faces == 0 && o.far.is_none_or(|f| f.0 == 0) && !w.solid.tiles.any() => (t!("world_map-3d-empty"), false),
        _ => match o.fly {
            Some(Fly { body: Some(_), soars: false, .. }) => (t!("world_map-3d-walk-hint"), true),
            Some(f) => (t!("world_map-3d-fly-hint", mode = if f.body.is_some() { "soars" } else { "through" }), true),
            None => (t!("world_map-3d-hint"), true),
        },
    };
    let text = if w.solid.study.on && o.shape.is_some() { super::study_view::hint(w) } else { text };
    let text = if o.shape.is_some()
        && let Some(hint) = crate::world::put_view::click_hint(w, true)
    {
        hint
    } else {
        text
    };
    let told = !hint || hints;
    let at = if o.fly.is_some() { o.cam.eye() } else { o.cam.at }.map(|v| v.floor() as i32);
    let way = ["north", "west", "south", "east"][(o.cam.yaw / std::f32::consts::FRAC_PI_2).round().rem_euclid(4.0) as usize % 4];
    let place = match o.fly {
        // Walking is as fast as the game's: no speed to tell.
        Some(f) if f.body.is_none() || f.soars => t!("world_map-3d-place-fly", x = at[0], y = at[1], z = at[2], way = way, speed = f.speed.round() as u64),
        _ => t!("world_map-3d-place", x = at[0], y = at[1], z = at[2], way = way),
    };
    let room = (buttons.left() - 8.0 - area.left() - 14.0).max(160.0);
    let mut flip = false;
    let line = map::plate(
        ui,
        "3d-line",
        |s| pos2(area.left(), area.bottom() - s.y),
        |ui| {
            ui.set_max_width(room);
            // «?» beside the first line when there are more, in the middle of one.
            if told || live.is_some() {
                ui.horizontal_top(|ui| {
                    flip = map::hints_square(ui, hints);
                    ui.vertical(|ui| {
                        if told {
                            ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
                        }
                        ui.label(place);
                        if let Some(live) = live {
                            ui.label(RichText::new(live).color(*crate::ui::GREEN));
                        }
                    });
                });
            } else {
                ui.horizontal(|ui| {
                    flip = map::hints_square(ui, hints);
                    ui.label(place);
                });
            }
        },
    )
    .1;
    if flip {
        map::set_hints(w, !hints);
    }
    line
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use egui::accesskit::{Node, Toggled};

    /// What a screen reader is told of the squares drawn by `f`.
    pub(in crate::world) fn told(f: impl FnOnce(&mut egui::Ui)) -> Vec<Node> {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut f = Some(f);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            if let Some(f) = f.take() {
                f(ui);
            }
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.take().expect("AccessKit is on").nodes.into_iter().map(|(_, n)| n).collect()
    }

    /// The squares that switch something say whether it is on: «Изучить» by its short name, what it does said after;
    /// looking nearer.
    #[test]
    fn switches_say_so() {
        crate::i18n::set("ru");
        for on in [true, false] {
            let nodes = told(|ui| {
                super::super::study_view::square(ui, on);
                zoom_square(ui, !on);
            });
            let node = |name: String| nodes.iter().find(|n| n.label() == Some(name.as_str())).cloned().unwrap_or_else(|| panic!("«{name}»"));
            let (study, zoom) = (node(t!("study_view-name")), node(t!("world_map-3d-zoom")));
            let pressed = |on: bool| Some(if on { Toggled::True } else { Toggled::False });
            assert_eq!((study.toggled(), study.description()), (pressed(on), Some(t!("study_view-name.tip").as_str())));
            assert_eq!(zoom.toggled(), pressed(!on));
        }
    }
}
