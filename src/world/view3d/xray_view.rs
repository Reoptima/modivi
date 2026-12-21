//! «Рентген» in 3D: the square made again without its natural ground and the grass on it (`solid::Extent::xray`,
//! `tags.rs`), its caves as thin glass, water and lava pale, all as bright as by day: ore and what is buried are seen.
//! No question first, as «Изучить»: it is the world's own blocks, seen from nearer. None in fair play: players did not
//! see that. A button among the view's and in its panel, the X key, and a plate over the view while it is on, to switch
//! it off.

use super::Win;
use crate::ui::icons::Icon;
use crate::world::map;
use eframe::egui::{self, Rect, pos2, vec2};

/// Whether x-ray may be on: not in fair play.
fn can(w: &Win) -> bool {
    !w.fair.on
}

/// Whether the land is to be made without its ground.
pub(super) fn on(w: &Win) -> bool {
    w.solid.xray && can(w)
}

pub(super) fn toggle(ctx: &egui::Context, w: &mut Win) {
    if can(w) {
        w.solid.xray = !w.solid.xray;
        ctx.request_repaint();
    }
}

/// What a button says on hovering: what it does, or why there is none.
fn tip(w: &Win) -> String {
    if can(w) { t!("xray_view-button.tip") } else { t!("xray_view-fair") }
}

/// What its buttons show: whether it may be on, whether it is, what they say on hovering.
pub(super) struct State {
    can: bool,
    on: bool,
    tip: String,
}

pub(super) fn state(w: &Win) -> State {
    State { can: can(w), on: on(w), tip: tip(w) }
}

/// Its square among the view's buttons, ringed while it is on: whether it was clicked. Named «Рентген» for a screen
/// reader, what it does said after, pressed while on.
pub(super) fn square(ui: &mut egui::Ui, s: &State) -> bool {
    let b = ui.add_enabled_ui(s.can, |ui| map::square(ui, Some(Icon::XRay), "", &s.tip)).inner;
    crate::ui::name_for_reader(&b, || t!("xray_view-button"));
    b.ctx.accesskit_node_builder(b.id, |n| n.set_description(s.tip.as_str()));
    super::plates::ringed(ui, &b, s.on);
    b.clicked()
}

/// The X key, where nothing else has the keyboard (as the view's other keys).
pub(super) fn keys(ctx: &egui::Context, w: &mut Win, resp: &egui::Response) {
    let ours = ctx.memory(|m| m.focused().is_none_or(|f| f == resp.id));
    if ours && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::X)) {
        toggle(ctx, w);
    }
}

/// Over the view while it is on, at the top in the middle: what is hidden, and the button that brings it back.
pub(super) fn plate(ui: &mut egui::Ui, w: &mut Win, area: Rect) {
    if !on(w) {
        return;
    }
    let top = area.top() + map::plate_size(ui, "dims").y + 8.0;
    let mut off = false;
    map::plate(
        ui,
        "3d-xray",
        |s| pos2(area.center().x - s.x / 2.0, top),
        |ui| {
            ui.horizontal(|ui| {
                crate::ui::icons::show(ui, Icon::XRay, 18.0, crate::ui::ACCENT);
                ui.label(t!("xray_view-on"));
                off = ui.add(egui::Button::new(t!("xray_view-off")).min_size(vec2(0.0, 28.0))).clicked();
            });
        },
    );
    if off {
        toggle(ui.ctx(), w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its square says whether x-ray is on.
    #[test]
    fn square_says_so() {
        crate::i18n::set("ru");
        for on in [true, false] {
            let nodes = super::super::plates::tests::told(|ui| {
                square(ui, &State { can: true, on, tip: t!("xray_view-button.tip") });
            });
            let x = nodes.iter().find(|n| n.label() == Some(t!("xray_view-button").as_str())).expect("named");
            let pressed = if on { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False };
            assert_eq!(x.toggled(), Some(pressed));
        }
    }
}
