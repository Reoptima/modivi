//! Feedback for the history list. The row key is the backup path, not its position.
use crate::ui::*;
use eframe::egui::{self, RichText, vec2};

pub(super) fn mode(manage: bool) -> String {
    if manage { t!("historyflow-back") } else { t!("historyflow-manage") }
}

pub(super) fn title() -> String { t!("historyflow-title") }
pub(super) fn danger() -> String { t!("historyflow-danger") }
pub(super) fn later(when: &str) -> String { t!("historyflow-later", when = when) }
pub(super) fn order() -> String { t!("historyflow-order") }

pub(super) fn detail(when: &str, versions: Option<&(String, String)>) -> String {
    match versions {
        Some((from, to)) => format!("{when} · {}", t!("historyflow-change", from = from, to = to)),
        None => when.to_owned(),
    }
}

pub(super) fn transition(ui: &mut egui::Ui, from: &str, to: &str, manage: bool) {
    let label = |ui: &mut egui::Ui, word: &str| {
        ui.add_sized(vec2(76.0, 30.0), egui::Label::new(RichText::new(word).strong()).truncate()).tip(word);
    };
    if !manage {
        label(ui, from);
        icons::show(ui, Icon::Right, 15.0, ui.visuals().weak_text_color());
    }
    label(ui, to);
}

pub(super) fn move_row(ui: &egui::Ui, id: egui::Id, first: egui::layers::ShapeIdx, y: f32, index: usize) {
    let ctx = ui.ctx();
    let key = id.with("row-y");
    let secs = anim(0.24);
    let now = ctx.input(|i| i.time);
    let (old, shift, at, duration) = ctx.data(|d| d.get_temp::<(f32, f32, f64, f32)>(key))
        .unwrap_or((y, 8.0, now + 0.06 + 0.035 * index.min(6) as f64, 0.185));
    let (shift, at, duration) = if (old - y).abs() > 0.5 {
        ((old - y).clamp(-120.0, 120.0), now, secs)
    } else { (shift, at, duration) };
    ctx.data_mut(|d| d.insert_temp(key, (y, shift, at, duration)));
    if secs > 0.0 && duration > 0.0 && now < at + duration as f64 {
        let dy = shift * (1.0 - ease(((now - at) as f32 / duration).clamp(0.0, 1.0)));
        ctx.graphics_mut(|g| {
            let list = g.entry(ui.layer_id());
            list.transform_range(first, list.next_idx(), egui::emath::TSTransform::from_translation(vec2(0.0, dy)));
        });
        ctx.request_repaint();
    }
}

pub(super) fn notice(ui: &mut egui::Ui, heading: &str, text: &str, warning: bool) {
    let id = ui.scope_id().with("history-notice");
    if changed(ui.ctx(), id, &text.to_owned()).is_some() { kick(ui.ctx(), id); }
    let k = kicked(ui.ctx(), id, anim(0.18)).map_or(1.0, ease);
    let color = glide(ui.ctx(), id.with("color"), if warning { *ORANGE } else { *BLUE }, 0.18);
    tinted(ui, color, |ui| {
        ui.horizontal_top(|ui| {
            icons::show(ui, if warning { Icon::Alert } else { Icon::Undo }, 19.0, color);
            ui.scope(|ui| {
                ui.set_opacity(0.65 + k * 0.35);
                ui.vertical(|ui| {
                    if !warning { ui.strong(heading); }
                    // Many mods, many lines: they scroll, so the list and the buttons stay in the window.
                    let room = 5.0 * ui.text_style_height(&egui::TextStyle::Body);
                    egui::ScrollArea::vertical().id_salt("notice").max_height(room).roomy(ui, |ui| ui.add(egui::Label::new(text).wrap()));
                });
            });
        });
    });
}
