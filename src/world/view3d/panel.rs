//! «Вид в 3D»: the panel of how the land looks — the sky over it, what is shown, how much the computer does for it. What one
//! plays with is at hand; what one sets once is folded under its name. A level of quality changes only what it names.
//! «Изучить» and «Рентген» are the row's at the bottom (`plates`), not here: one place for each.

use super::sky::{self, Hour};
use super::{Looks, SIDES, Weather, Win};
use crate::ui::{self, Tip};
use crate::world::{far, marks};
use eframe::egui::{self, Color32, Key, Rect, RichText, Sense, Stroke, pos2, vec2};

/// How wide it is: the weather's four in a row.
pub(in crate::world) const WIDE: f32 = 322.0;

/// The name of the panel and of its button.
pub(in crate::world) fn name() -> String {
    t!("world_map-3d-looks")
}

pub(in crate::world) fn is_open(w: &Win) -> bool {
    w.solid.panel && super::ready(w)
}

/// Opens or closes it; the layers' panel lies in the same place.
pub(in crate::world) fn toggle(w: &mut Win) {
    w.solid.panel = !w.solid.panel;
    w.panel &= !w.solid.panel;
}

pub(in crate::world) fn close(w: &mut Win) -> bool {
    std::mem::take(&mut w.solid.panel)
}

/// How much of the land is shown and how finely: what a level of quality is.
type Quality = (i32, usize, usize);

const LEVELS: [Quality; 3] = [(SIDES[0], 1, 0), (SIDES[1], 3, 1), (SIDES[1], 3, 2)];

fn quality(l: &Looks) -> Quality {
    (l.side, l.reach, l.fine)
}

pub(in crate::world) fn show(ui: &mut egui::Ui, w: &mut Win) {
    ui.spacing_mut().item_spacing.y = 4.0;
    let before = w.solid.looks;
    // The Nether and the End have no day and no weather.
    let under_sky = w.map.as_ref().is_none_or(|m| m.dim.id != marks::NETHER && m.dim.id != marks::END);
    let nether = w.map.as_ref().is_some_and(|m| m.dim.id == marks::NETHER);
    let world = w.layer.time;
    let cannot = w.solid.open.as_ref().and_then(|o| o.gpu.lock().ok()?.scene.as_ref().map(crate::os::Scene3d::plain_only)).unwrap_or(false);
    // What the land shown takes: in «Участок и дальность», where it is chosen.
    let far = w.solid.tiles.card.lock().map_or(0, |c| c.lods.as_ref().map_or(0, crate::os::Lods::bytes));
    let cost = w.solid.open.as_ref().and_then(|o| o.shape.as_ref()).filter(|s| s.faces > 0).map(|s| {
        let size = ui::size_text((s.bytes + s.pictures + far) as u64);
        t!("world_map-3d-cost", chunks = s.chunks, faces = s.faces + s.water, pictures = s.layers, size = size, ms = s.took.as_millis() as u64)
    });
    let l = &mut w.solid.looks;
    if under_sky {
        ui::caption(ui, &t!("world_map-3d-sky"));
        hours(ui, l, world);
        ui.add_space(6.0);
    }
    beauty(ui, l, under_sky);
    if l.fancy && cannot {
        ui::hint(ui, &t!("world_map-3d-fancy-none"));
    }
    ui.add_space(4.0);
    ui.separator();
    ui::caption(ui, &t!("world_map-3d-show"));
    ui::tick(ui, &mut l.things, t!("world_map-3d-things")).tip(t!("world_map-3d-things.tip"));
    if nether {
        ui::tick(ui, &mut l.roof, t!("world_map-3d-roof")).tip(t!("world_map-3d-roof.tip"));
    }
    // The beautiful look is made of the light: it is on with it.
    if l.fancy {
        let r = ui.add_enabled_ui(false, |ui| ui::tick(ui, &mut true, t!("world_map-3d-light"))).inner;
        r.on_disabled_hover_text(t!("world_map-3d-light-fancy"));
    } else {
        ui::tick(ui, &mut l.light, t!("world_map-3d-light")).tip(t!("world_map-3d-light.tip"));
    }
    ui::tick(ui, &mut l.moving, t!("world_map-3d-moving")).tip(t!("world_map-3d-moving.tip"));
    ui.add_space(4.0);
    ui.separator();
    levels(ui, l, cost);
    let now = *l;
    if now != before {
        changed(ui, w, before, now);
    }
}

/// What the choice changes besides what the next frame shows.
fn changed(ui: &egui::Ui, w: &mut Win, before: Looks, now: Looks) {
    w.solid.chosen = Some(now.kept());
    if now.fine != before.fine {
        w.solid.tiles.clear(); // made anew as fine as chosen
        w.solid.tiles.changed = true;
    }
    if now.reach != before.reach
        && let Some(o) = w.solid.open.as_mut()
    {
        (o.far_seen, o.far_at) = (u64::MAX, f64::MIN);
    }
    ui.ctx().request_repaint();
}

/// The time of day: the day as a strip with the sun and the moon on it, and its times by name.
fn hours(ui: &mut egui::Ui, l: &mut Looks, world: Option<u16>) {
    let shown = l.hour.ticks(world).map(|t| t as u16);
    if let Some(t) = strip(ui, shown, if l.fancy { l.weather.falls()[0] } else { 0.0 }) {
        l.hour = Hour::At(t);
    }
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        let times = [(Hour::At(450), t!("world_map-3d-hour-dawn")), (Hour::At(5000), t!("world_map-3d-hour-noon")), (Hour::At(11600), t!("world_map-3d-hour-dusk")), (Hour::At(18000), t!("world_map-3d-hour-night"))];
        // The world's own time is not always known (a world with no `level.dat`).
        let own = world.map(|_| (Hour::World, t!("world_map-3d-hour-world")));
        for (h, name) in [(Hour::Plain, t!("world_map-3d-hour-plain"))].into_iter().chain(own).chain(times) {
            if ui::chip(ui, l.hour == h, &name).tip(t!("world_map-3d-hour.tip")).clicked() {
                l.hour = h;
            }
        }
    });
}

/// The strip's height, and the part of it over the land.
const TALL: f32 = 46.0;
const SKY: f32 = 0.74;

/// The whole day as a strip, from midnight to midnight: the sky's colours at each time, the sun (or the moon) where it is at
/// the time shown. Pulled, clicked, or moved with the arrows (a quarter of an hour) and the page keys (an hour): the time.
fn strip(ui: &mut egui::Ui, shown: Option<u16>, grey: f32) -> Option<u16> {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), TALL), Sense::click_and_drag());
    let ticks_at = |x: f32| (((x * 24000.0) as i32 + 18000).rem_euclid(24000) / 10 * 10) as u16;
    let part = |t: u16| ((t as f32 + 6000.0) % 24000.0) / 24000.0;
    let mut new = None;
    if resp.has_focus() {
        // The arrows are its own then, not the focus's.
        let own = egui::EventFilter { horizontal_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, own));
        let by = ui.input(|i| {
            let k = |key| i.key_pressed(key) as i32;
            250 * (k(Key::ArrowRight) - k(Key::ArrowLeft)) + 1000 * (k(Key::PageUp) - k(Key::PageDown))
        });
        if by != 0 {
            new = Some((shown.unwrap_or(5000) as i32 + by).rem_euclid(24000) as u16);
        }
    }
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
        new = Some(ticks_at(((p.x - rect.left()) / rect.width()).clamp(0.0, 0.9999)));
    }
    let shown = new.or(shown);
    let p = ui.painter_at(rect.expand(3.0));
    let land = rect.top() + rect.height() * SKY;
    let dim = if shown.is_some() { 1.0 } else { 0.55 };
    let color = |c: [f32; 3], k: f32| Color32::from_rgb((c[0] * k * 255.0) as u8, (c[1] * k * 255.0) as u8, (c[2] * k * 255.0) as u8).gamma_multiply(dim);
    const STEPS: usize = 48;
    let mut mesh = egui::Mesh::default();
    for k in 0..=STEPS {
        let x = k as f32 / STEPS as f32;
        let ([top, back], day) = sky::at(Some(ticks_at(x.min(0.9999)) as f32), super::DAY.map(super::part), 0.5, grey);
        let px = rect.left() + x * rect.width();
        let ground = [0.30, 0.46, 0.20].map(|v: f32| v * day.light);
        for (y, c) in [(rect.top(), color(top, 1.0)), (land, color(back, 1.0)), (land, color([0, 1, 2].map(|n| ground[n] * day.tone[n]), 1.0)), (rect.bottom(), color([0, 1, 2].map(|n| ground[n] * day.tone[n]), 0.75))] {
            mesh.colored_vertex(pos2(px, y), c);
        }
        if k > 0 {
            let (a, b) = ((k as u32 - 1) * 4, k as u32 * 4);
            for n in [0, 2] {
                mesh.add_triangle(a + n, b + n, b + n + 1);
                mesh.add_triangle(a + n, b + n + 1, a + n + 1);
            }
        }
    }
    p.add(egui::Shape::mesh(mesh));
    // Where the sun goes, and at night the moon.
    let height = |t: f32| {
        let h = sky::sun(t)[1];
        land - h.abs() * (rect.height() * SKY - 11.0) - 2.0
    };
    let arc: Vec<egui::Pos2> = (0..=STEPS).map(|k| k as f32 / STEPS as f32).map(|x| pos2(rect.left() + x * rect.width(), height(ticks_at(x.min(0.9999)) as f32))).collect();
    p.add(egui::Shape::line(arc, Stroke::new(1.0, Color32::from_white_alpha(70))));
    p.rect_stroke(rect, 0.0, Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
    if let Some(t) = shown {
        let at = pos2((rect.left() + part(t) * rect.width()).clamp(rect.left() + 8.0, rect.right() - 8.0), height(t as f32));
        let day = sky::sun(t as f32)[1] > 0.0;
        p.vline(at.x, rect.y_range(), Stroke::new(2.0, Color32::from_black_alpha(90)));
        p.vline(at.x, rect.y_range(), Stroke::new(1.0, Color32::WHITE));
        let big = if resp.hovered() || resp.dragged() { 9.0 } else { 8.0 };
        // Square, as the game's; a dark edge under a light one: seen on any sky.
        let face = Rect::from_center_size(at, vec2(big * 2.0, big * 2.0));
        p.rect_filled(face.expand(2.5), 3.0, Color32::from_black_alpha(150));
        p.rect_filled(face.expand(1.0), 2.0, Color32::WHITE);
        p.rect_filled(face, 2.0, if day { Color32::from_rgb(0xFF, 0xD9, 0x57) } else { Color32::from_rgb(0xC9, 0xD2, 0xE8) });
        let words = sky::clock(t);
        let font = egui::FontId::proportional(13.0);
        let g = ui.painter().layout_no_wrap(words.clone(), font, Color32::WHITE);
        // Beside the sun, on its free side.
        let right = at.x + big + 8.0 + g.size().x < rect.right();
        let x = if right { at.x + big + 8.0 } else { at.x - big - 8.0 - g.size().x };
        let place = Rect::from_min_size(pos2(x, rect.bottom() - g.size().y - 4.0), g.size());
        p.rect_filled(place.expand2(vec2(4.0, 1.0)), 4.0, Color32::from_black_alpha(150));
        p.galley(place.min, g, Color32::WHITE);
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_value(words));
    }
    if resp.has_focus() {
        p.rect_stroke(rect.expand(1.0), 2.0, Stroke::new(2.0, ui::ACCENT), egui::StrokeKind::Outside);
    }
    if new.is_some() {
        resp.mark_changed();
    }
    resp.widget_info(|| egui::WidgetInfo::slider(true, part(shown.unwrap_or(5000)) as f64 * 24.0, t!("world_map-3d-hour")));
    resp.on_hover_cursor(egui::CursorIcon::ResizeHorizontal).tip(t!("world_map-3d-hour-strip"));
    new
}

/// The beautiful look, and its weather. What it is, on hovering (four lines in the panel were more than the switch).
fn beauty(ui: &mut egui::Ui, l: &mut Looks, under_sky: bool) {
    let (name, about) = (t!("world_map-3d-fancy"), t!("world_map-3d-fancy.tip"));
    let was = l.fancy;
    ui.horizontal(|ui| {
        let flip = ui::switch(ui, l.fancy, true, &name);
        flip.ctx.accesskit_node_builder(flip.id, |n| n.set_description(about.as_str()));
        let flip = flip.tip(&about).clicked();
        let words = ui.add(egui::Label::new(RichText::new(name.as_str()).strong()).sense(Sense::CLICK)).on_hover_cursor(egui::CursorIcon::PointingHand);
        if flip || words.tip(&about).clicked() {
            l.fancy = !l.fancy;
        }
    });
    if l.fancy && !was {
        l.moving = true; // water and leaves that stand still are half of it
    }
    if l.fancy && under_sky {
        ui.horizontal_wrapped(|ui| {
            for (k, name) in Weather::ALL.into_iter().zip([t!("world_map-3d-weather-clear"), t!("world_map-3d-weather-cloudy"), t!("world_map-3d-weather-rain"), t!("world_map-3d-weather-snow")]) {
                if ui::chip(ui, l.weather == k, &name).clicked() {
                    l.weather = k;
                }
            }
        });
    }
}

/// How much the computer does: three levels, and what they are made of, folded with what the land shown takes (`cost`).
fn levels(ui: &mut egui::Ui, l: &mut Looks, cost: Option<String>) {
    ui.horizontal(|ui| {
        ui::caption(ui, &t!("world_map-3d-quality"));
        if !LEVELS.contains(&quality(l)) {
            ui.label(RichText::new(t!("world_map-3d-own")).weak());
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (level, name, tip) in [(LEVELS[0], t!("world_map-3d-saving"), t!("world_map-3d-saving.tip")), (LEVELS[1], t!("world_map-3d-usual"), t!("world_map-3d-usual.tip")), (LEVELS[2], t!("world_map-3d-full"), t!("world_map-3d-full.tip"))] {
            if ui::chip(ui, quality(l) == level, &name).tip(tip).clicked() {
                (l.side, l.reach, l.fine) = level;
            }
        }
    });
    egui::CollapsingHeader::new(t!("world_map-3d-parts")).id_salt("3d-parts").show(ui, |ui| {
        ui.label(RichText::new(t!("world_map-3d-size")).weak());
        ui.horizontal_wrapped(|ui| {
            for n in SIDES {
                if ui::chip(ui, l.side == n, &t!("world_map-3d-side", n = n)).tip(t!("world_map-3d-side.tip", n = n)).clicked() {
                    l.side = n;
                }
            }
        });
        ui.label(RichText::new(t!("world_map-3d-reach")).weak());
        ui.horizontal_wrapped(|ui| {
            for (n, name) in [(1, t!("world_map-3d-reach-near")), (2, t!("world_map-3d-reach-middle")), (3, t!("world_map-3d-reach-far"))] {
                // As far as it goes on this card: without reversed depth three rings at most (`super::rings`).
                if ui::chip(ui, l.reach == n, &name).tip(t!("world_map-3d-reach.tip", n = far::edge(super::rings(n)))).clicked() {
                    l.reach = n;
                }
            }
        });
        ui.label(RichText::new(t!("world_map-3d-fine")).weak());
        ui.horizontal_wrapped(|ui| {
            for (n, name) in [(0, t!("world_map-3d-fine-plain")), (1, t!("world_map-3d-fine-blocks")), (2, t!("world_map-3d-fine-all"))] {
                if ui::chip(ui, l.fine == n, &name).tip(t!("world_map-3d-fine.tip", n = super::lods::REACH[n].1)).clicked() {
                    l.fine = n;
                }
            }
        });
        if let Some(cost) = cost {
            ui::hint(ui, &cost);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level of quality is as it starts; it says nothing of the sky.
    #[test]
    fn levels_of_quality() {
        assert_eq!(quality(&Looks::USUAL), LEVELS[1]);
        let mut l = Looks { hour: Hour::At(11600), fancy: true, weather: Weather::Rain, things: false, ..Looks::USUAL };
        let sky = (l.hour, l.fancy, l.weather, l.things);
        (l.side, l.reach, l.fine) = LEVELS[0];
        assert_eq!((l.hour, l.fancy, l.weather, l.things), sky);
    }
}
