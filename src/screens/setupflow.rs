//! The sections and a preview of the releases offered. Only Apply asks for a new scan.
use crate::ui::*;
use eframe::egui::{self, Button, RichText, Stroke, vec2};

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub(super) enum Part {
    #[default]
    Mods,
    Look,
    Safety,
    Game,
}

pub(super) fn tabs(ui: &mut egui::Ui, part: &mut Part) {
    let items = [
        (Part::Mods, Icon::Cube, t!("pages-tab-mods")),
        (Part::Look, Icon::Contrast, t!("setupflow-look")),
        (Part::Safety, Icon::Clock, t!("setupflow-safety")),
        (Part::Game, Icon::Gear, t!("setupflow-game")),
    ];
    let frame = egui::Frame::new().fill(ui.visuals().extreme_bg_color).inner_margin(4).corner_radius(12.0);
    frame.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.spacing_mut().button_padding = vec2(12.0, 6.0);
            let slot = ui.painter().add(egui::Shape::Noop);
            let mut buttons = Vec::new();
            let mut pick = None;
            for (i, (value, icon, text)) in items.iter().enumerate() {
                let icon = *icon;
                let color = if part == value { *GREEN } else { ui.visuals().text_color() };
                let b = Button::new((egui::Atom::paint(vec2(17.0, 17.0), move |ui, args| icons::paint(ui.painter(), args.rect, icon, color)), text.as_str()))
                    .frame_when_inactive(false).min_size(vec2(0.0, 35.0));
                let resp = ui.add(b);
                if resp.clicked() {
                    pick = Some(i);
                }
                if resp.has_focus() && ui.memory(|m| m.top_modal_layer().is_none()) {
                    if ui.input_mut(|k| k.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)) {
                        pick = Some((i + 1) % items.len());
                    } else if ui.input_mut(|k| k.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)) {
                        pick = Some((i + items.len() - 1) % items.len());
                    }
                }
                buttons.push(resp);
            }
            if let Some(i) = pick {
                *part = items[i].0;
                if keyboard_used(ui.ctx()) {
                    buttons[i].request_focus();
                }
            }
            for (resp, (value, _, label)) in buttons.iter().zip(&items) {
                let here = part == value;
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Tab, resp.enabled(), label));
                ui.ctx().accesskit_node_builder(resp.id, |n| n.set_selected(here));
                if !here { continue; }
                let r = resp.rect;
                let origin = buttons[0].rect.min;
                let id = ui.scope_id().with("settings-tabs");
                let x = slide(ui.ctx(), id.with("x"), egui::Rangef::new(r.left() - origin.x, r.right() - origin.x), 0.24);
                let y = ui.ctx().animate_value_with_time(id.with("y"), r.top() - origin.y, anim(0.24));
                let shown = egui::Rect::from_min_size(origin + vec2(x.min, y), vec2(x.span(), r.height()));
                let fill = ui.visuals().widgets.inactive.weak_bg_fill;
                ui.painter().set(slot, egui::epaint::RectShape::new(shown, 8.0, fill, Stroke::new(1.0, *GREEN), egui::StrokeKind::Inside));
            }
        });
    });
    ui.add_space(8.0);
}

pub(super) const CHANNELS: [&str; 3] = ["release", "beta", "alpha"];

/// The early test versions (alpha) are taken only after a word on what they are: picked, the chip waits for
/// «Применить» under that word. Release and beta go at once (`setup.rs`); nothing waits then and nothing is shown.
pub(super) fn preview(ui: &mut egui::Ui, saved: &str, draft: &mut Option<&'static str>) -> Option<&'static str> {
    if draft.is_none_or(|d| d == saved) {
        *draft = None;
        return None;
    }
    let mut apply = None;
    ui.add_space(6.0);
    tinted(ui, ORANGE, |ui| point(ui, ORANGE, t!("setupflow-early")));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t!("setupflow-pending")).weak().small());
        let free = !egui::Popup::is_any_open(ui.ctx()) && ui.memory(|m| m.top_modal_layer().is_none()) && !ui.ctx().text_edit_focused();
        let escape = free && ui.input_mut(|k| k.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if !escape && ui.add(green_button(Icon::Check, 15.0, t!("setupflow-apply"))).clicked() {
            apply = draft.take();
        }
        if ui.button(t!("common-cancel")).clicked() || escape {
            *draft = None;
        }
    });
    apply
}
