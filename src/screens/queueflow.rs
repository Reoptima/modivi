//! Downloaded bytes, complete transfers and successful operations are different measures.
use super::*;

pub(super) fn totals(t: &Task) -> (u64, u64) {
    let got = t.at_hand().map(|f| if f.size == 0 { f.got } else { f.got.min(f.size) }).fold(0_u64, u64::saturating_add);
    let size = if t.at_hand().any(|f| f.size == 0) { 0 } else { t.at_hand().map(|f| f.size).fold(0_u64, u64::saturating_add) };
    (got, size)
}

pub(super) fn retry_label(t: &Task) -> Option<String> {
    let fixes = t.retry_fixes();
    if fixes.is_empty() { return None; }
    // A single install may fetch several dependencies. Only an exact file action
    // can be named after its failed download.
    let file = match fixes.as_slice() {
        [Fix::Get { new, .. } | Fix::Update { new, .. }] => Some(&new.file),
        [Fix::Rollback(req)] => Some(&req.new.file),
        [Fix::CopyWorld { world } | Fix::WorldBack { world, .. }] => Some(world),
        _ => None,
    };
    if let Some(file) = file.filter(|file| !file.is_empty()) {
        let title = t.files.iter().find(|f| &f.file == file && !f.name.is_empty()).map_or(file.as_str(), |f| &f.name);
        if title.chars().count() <= 40 { return Some(t!("queueflow-again", name = name(title))); }
    }
    Some(t!("queueflow-count", n = fixes.len()))
}

pub(super) fn file_error(file: &queue::File) -> String {
    format!("{} — {}", file.name, file.why.as_ref().map_or("", |(why, _)| why))
}

pub(super) fn fold() -> String { t!("queueflow-fold") }

impl Sort {
    /// Its sign while it goes.
    pub(super) fn icon(self) -> Icon {
        match self {
            Self::File => Icon::Down,
            Self::Copy => Icon::Copy,
            Self::Back => Icon::Undo,
        }
    }
}

/// A bar `value` full, from 0 to 1; `label` names it for a screen reader.
pub(crate) fn progress(ui: &mut egui::Ui, id: egui::Id, value: f32, color: Color32, label: &str, paused: bool) {
    let value = value.clamp(0.0, 1.0);
    let (rect, b) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), egui::Sense::hover());
    b.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::accesskit::Role::ProgressIndicator, true, label);
        info.value = Some((value as f64 * 100.0).floor());
        info
    });
    let part = shown_part_at(ui.ctx(), id, value, if paused { 0.0 } else { anim(0.36) }, 0.0);
    ui.painter().rect_filled(rect, 4.0, ui.visuals().extreme_bg_color);
    if part > 0.0 {
        let mut fill = rect;
        fill.set_width(rect.width() * part);
        ui.painter().rect_filled(fill, 4.0, color);
    }
}

pub(super) fn transfers(app: &App, ui: &mut egui::Ui, t: &Task, paused: bool, epoch: f64) -> Option<Act> {
    use crate::apply::Help;
    let mut act = None;
    let id = egui::Id::unique(("transfers", t.id, epoch.to_bits()));
    let (got, size) = totals(t);
    let (whole, total) = (t.at_hand().filter(|f| f.whole()).count(), t.at_hand().count());
    let bad = t.at_hand().any(|f| f.why.is_some()) || t.failed() > 0;
    let color = if paused { *GRAY } else if bad { *ORANGE } else if whole == total { *GREEN } else { *BLUE };
    let panel = egui::Frame::new().corner_radius(10).inner_margin(13);
    panel.fill(ui.visuals().panel_fill).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let bytes = if size > 0 { t!("queue-line-mb", got = size_fine(got, size), size = size_fine(size, size)) }
            else { t!("queueflow-unknown", got = size_text(got)) };
        let count = match t.at_hand().next().map(|f| f.sort) {
            Some(Sort::Copy) => t!("queueflow-copies", done = whole, total = total),
            Some(Sort::Back) => t!("queueflow-backs", done = whole, total = total),
            _ => t!("queueflow-files", done = whole, total = total),
        };
        egui::Sides::new().shrink_left().show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(&bytes).strong().size(21.0)).wrap());
        }, |ui| { ui.label(RichText::new(count).weak()); });
        if size > 0 { progress(ui, id.with("total"), got as f32 / size as f32, color, &bytes, paused); }
    });
    ui.add_space(4.0);
    for f in t.at_hand() {
        let row = id.with((f.sort as u8, &f.file));
        let title = match f.sort {
            Sort::File => name(if f.name.is_empty() { &f.file } else { &f.name }).to_string(),
            Sort::Copy => t!("main-task-copy-world", name = &f.name),
            Sort::Back => t!("main-task-world-back", name = &f.name),
        };
        let title = title.as_str();
        let state = (f.why.is_some(), f.whole());
        if changed(ui.ctx(), row, &state).is_some() && (state.0 || state.1) { kick(ui.ctx(), row); }
        let pulse = kicked(ui.ctx(), row, anim(0.38)).map_or(0.0, |k| 1.0 - ease(k));
        let (mark, hue, status) = if let Some((why, _)) = &f.why {
            (Icon::Alert, *ORANGE, why.clone())
        } else if f.whole() {
            let status = match f.sort {
                Sort::File => t!("queueflow-received"),
                Sort::Copy => t!("queueflow-checked"),
                Sort::Back => t!("queueflow-put-back"),
            };
            (Icon::Check, *GREEN, status)
        } else if f.sort != Sort::File && f.got == 0 {
            (Icon::Clock, *GRAY, t!("queueflow-waits", size = size_text(f.size))) // the worlds go one after another
        } else {
            let status = if f.size > 0 { t!("queue-line-mb", got = size_fine(f.got, f.size), size = size_fine(f.size, f.size)) } else { size_text(f.got) };
            (if paused { Icon::Pause } else { f.sort.icon() }, if paused { *GRAY } else { *BLUE }, status)
        };
        let bg = ui.visuals().faint_bg_color;
        panel.fill(mix(bg, hue, pulse * 0.16)).stroke(egui::Stroke::new(1.0, mix(bg, hue, pulse))).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let project = t.fixes.iter().find_map(|fix| match fix {
                    Fix::Get { new, .. } | Fix::Update { new, .. } if new.file == f.file => Some(&new.project),
                    Fix::Rollback(req) if req.new.file == f.file => Some(&req.new.project),
                    _ => None,
                });
                let picture = project.and_then(|project| app.catalog.hits.iter().find(|h| &h.id == project).map(|h| h.icon.as_str())
                    .or_else(|| app.report.as_ref()?.items.iter().find(|it| it.current.as_ref().is_some_and(|v| &v.project == project)).map(icon_of)));
                if let Some(url) = picture.filter(|url| !url.is_empty()) {
                    icon(ui, url, title, 38.0);
                } else {
                    icons::show(ui, mark, 23.0, hue);
                }
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    let caption = |ui: &mut egui::Ui| {
                        ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                        if f.sort == Sort::File && title != f.file && !f.file.is_empty() {
                            ui.add(egui::Label::new(RichText::new(&f.file).weak().small()).wrap());
                        }
                    };
                    let detail = |ui: &mut egui::Ui| {
                        let color = if paused && !state.0 && !state.1 { ui.visuals().weak_text_color() } else { hue };
                        let b = ui.add(egui::Label::new(RichText::new(&status).small().color(color)).wrap());
                        if state.0 || state.1 { b.ctx.accesskit_node_builder(b.id, |n| n.set_live(egui::accesskit::Live::Polite)); }
                    };
                    if ui.available_width() >= 430.0 && status.chars().count() <= 26 && title.chars().count() <= 35 {
                        egui::Sides::new().shrink_left().show(ui, caption, detail);
                    } else {
                        caption(ui);
                        detail(ui);
                    }
                    if f.size > 0 { progress(ui, row.with("bytes"), f.got as f32 / f.size as f32, hue, title, paused); }
                    if matches!(f.why, Some((_, Help::Space))) && ui.button(space_text()).clicked() { act = Some(Act::Space); }
                });
            });
        });
        ui.add_space(3.0);
    }
    let result = id.with("finished");
    if changed(ui.ctx(), result, &t.state).is_some() && t.state == State::Done { kick(ui.ctx(), result); }
    if t.state == State::Done {
        let pulse = kicked(ui.ctx(), result, anim(0.38)).map_or(0.0, |k| 1.0 - ease(k));
        let ok = t.done.iter().filter(|(_, ok)| *ok).count();
        let status = if t.journal_failed { t!("queue-journal-error") } else {
            t!("queueflow-result", done = t.previous_ok + ok, total = t.previous_ok + t.fixes.len())
        };
        let color = if bad || ok != t.fixes.len() { *ORANGE } else { *GREEN };
        panel.fill(mix(ui.visuals().faint_bg_color, color, 0.1 + pulse * 0.18)).stroke(egui::Stroke::new(1.0, soft(color, 0.45))).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.strong(status);
            if !t.retry_fixes().is_empty() { hint(ui, &t!("queueflow-only")); }
        });
    }
    act
}
