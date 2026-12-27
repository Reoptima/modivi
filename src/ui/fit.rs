//! Windows over the page never taller than the screen. egui keeps a window in the middle, so one that was taller (big
//! text: 200 % leaves 813×418 points) had its title over the top edge and its buttons under the bottom one, where the
//! mouse does not reach. Now the part of a window that can be smaller gives way (`giving_way`), and a window that is
//! still too tall scrolls under its title (`under_title`).

use super::{Roomy, fade_below};
use eframe::egui::{self, Id, LayerId, Ui};

/// What stays free over and under a window.
const EDGE: f32 = 24.0;

/// The least a part that gives way is left: a line or two of a list.
const LEAST: f32 = 84.0;

fn key(layer: LayerId, what: &str) -> Id {
    Id::unique(("window-fit", layer, what))
}

/// The part of a window that gives way to the rest of it (a list, a picture): `add` is told how tall it may be, `most`
/// at the most, so that the whole window fits the screen. The rest is as tall as it was the pass before (`drawn`).
pub fn giving_way<R>(ui: &mut Ui, most: f32, add: impl FnOnce(&mut Ui, f32) -> R) -> R {
    let layer = ui.layer_id();
    let rest = ui.data(|d| d.get_temp::<f32>(key(layer, "rest"))).unwrap_or(0.0);
    let room = (ui.ctx().content_rect().height() - EDGE - rest).min(most).max(LEAST);
    let part = ui.scope(|ui| {
        ui.set_max_height(room); // a window has the height it had the pass before: the part could not grow back
        add(ui, room)
    });
    ui.data_mut(|d| d.insert_temp(key(layer, "part"), part.response.rect.height()));
    part.inner
}

/// What a window draws under its title. When all of it was taller than the screen the pass before, it scrolls.
pub fn under_title(ui: &mut Ui, margin: f32, body: impl FnOnce(&mut Ui)) {
    let layer = ui.layer_id();
    if ui.data(|d| d.get_temp::<f32>(key(layer, "over"))).is_none() {
        return body(ui);
    }
    let title = ui.cursor().top() - ui.min_rect().top();
    let room = (ui.ctx().content_rect().height() - EDGE - title - 2.0 * margin).max(LEAST);
    let out = ui
        .scope(|ui| {
            ui.set_max_height(room); // as in `giving_way`; in a part of its own, for it goes back to its top
            egui::ScrollArea::vertical().id_salt("window").max_height(room).roomy(ui, body)
        })
        .inner;
    fade_below(ui, &out);
    ui.data_mut(|d| d.insert_temp(key(layer, "over"), out.content_size.y - out.inner_rect.height()));
}

/// Notes how tall the window in `layer` came out, and has it drawn anew when what is about its giving part, or whether
/// it scrolls, is not as it was taken to be.
pub fn drawn(ctx: &egui::Context, layer: LayerId, tall: f32) {
    let (rest, part, over) = (key(layer, "rest"), key(layer, "part"), key(layer, "over"));
    let hidden = ctx.data(|d| d.get_temp::<f32>(over));
    let whole = tall + hidden.unwrap_or(0.0);
    let given = ctx.data_mut(|d| d.remove_temp::<f32>(part)).unwrap_or(0.0);
    let least = whole - given + given.min(LEAST); // the part gives way first
    // Whole again only with room to spare: scrolled, a window comes out a few points shorter, and one on the border went
    // from one to the other at every frame.
    let screen = ctx.content_rect().height();
    let scrolls = least > if hidden.is_some() { screen - EDGE } else { screen + 0.5 };
    let known = ctx.data(|d| d.get_temp::<f32>(rest)).is_some_and(|r| (r - (whole - given)).abs() < 0.5);
    ctx.data_mut(|d| {
        d.insert_temp(rest, whole - given);
        match hidden {
            None if scrolls => _ = d.insert_temp(over, 0.0_f32), // else a f64, which is not found
            Some(_) if !scrolls => d.remove::<f32>(over),
            _ => {}
        }
    });
    if !known || scrolls != hidden.is_some() {
        ctx.request_discard("the height of a window");
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::super::dialog;
    use super::*;
    use eframe::egui::{Pos2, RawInput, Rect, vec2};

    /// Where the window's words are, and its area, once settled.
    fn shown(ctx: &egui::Context, size: egui::Vec2, body: &mut dyn FnMut(&mut Ui)) -> (Rect, Option<Rect>, Rect) {
        ctx.enable_accesskit();
        let mut tree = None;
        for _ in 0..6 {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| _ = dialog(ui.ctx(), "fits", 560.0, None, "Title", &mut *body));
            out.textures_delta.clear();
            tree = out.platform_output.accesskit_update;
        }
        let at = |name: &str| {
            let n = crate::testkit::place(tree.as_ref().unwrap(), name)?;
            Some(Rect::from_min_max(egui::pos2(n.x0 as f32, n.y0 as f32), egui::pos2(n.x1 as f32, n.y1 as f32)))
        };
        let area = ctx.memory(|m| m.top_modal_layer().and_then(|l| m.area_rect(l.id))).unwrap();
        (at("Title").unwrap(), at("Done"), area)
    }

    /// In a window lower than a dialog its title stays in sight: what is under it scrolls, and a list that can be
    /// smaller leaves room for the button under it. With room again, the window is as it was.
    #[test]
    fn a_window_is_never_taller_than_the_screen() {
        let ctx = egui::Context::default();
        let (low, tall) = (vec2(813.0, 418.0), vec2(1280.0, 1200.0));
        let mut words = |ui: &mut Ui| {
            for k in 0..30 { ui.label(format!("line {k}")); }
            _ = ui.button("Done");
        };
        for size in [low, tall, low] {
            let (title, done, area) = shown(&ctx, size, &mut words);
            assert!(title.top() >= 0.0 && area.top() >= 0.0 && area.bottom() <= size.y, "{size:?}: {title:?} in {area:?}");
            assert!(size == low || done.unwrap().bottom() <= size.y && area.height() > 600.0, "{done:?} in {area:?}");
            assert!(size == tall || area.height() > low.y - EDGE - 2.0, "all the room there is: {area:?}");
        }
        let ctx = egui::Context::default();
        let mut list = |ui: &mut Ui| {
            giving_way(ui, 420.0, |ui, room| egui::ScrollArea::vertical().max_height(room).roomy(ui, |ui| for k in 0..30 { ui.label(format!("line {k}")); }));
            ui.label("under it");
            _ = ui.button("Done");
        };
        for size in [low, tall, low] {
            let (title, done, area) = shown(&ctx, size, &mut list);
            assert!(title.top() >= 0.0 && done.is_some_and(|d| d.bottom() <= size.y), "{size:?}: {title:?}, {done:?} in {area:?}");
            assert!(size == low || area.height() > 480.0, "the list is whole again: {area:?}");
        }
    }
}
