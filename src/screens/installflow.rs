//! Confirmation belongs to the catalog, including when the check was inconclusive.
use super::*;

impl Question {
    /// Several mods, not one from its page: named by the title as it is.
    fn set(&self) -> bool {
        !matches!(self.whose, For::One(_))
    }

    pub(super) fn risk(&self) -> bool {
        self.skipped || !self.unread.is_empty() || self.troubles().any(|(issue, on)| !on || issue.fix.is_none())
    }

    /// The problems; what the player only has to know (`Level::Info`) is no reason to stop.
    fn troubles(&self) -> impl Iterator<Item = &(Issue, bool)> {
        self.issues.iter().filter(|(issue, _)| issue.level != Level::Info)
    }

    /// Whether a mod is among what goes in: only a mod says what it needs, so without one nothing was checked.
    fn mods(&self) -> bool {
        self.fixes.iter().any(|f| matches!(f, Fix::Install { kind: Kind::Mod, .. })) || self.files.iter().any(|f| f.file.ends_with(".jar"))
    }

    fn action(&self) -> String {
        let troubles: Vec<_> = self.troubles().collect();
        let any = troubles.iter().any(|(_, on)| *on);
        if self.skipped || troubles.is_empty() && self.unread.is_empty() { return t!("catalog-install"); }
        if let [(issue, on)] = troubles.as_slice()
            && matches!(issue.fix, Some((_, Fix::Update { .. }))) && self.unread.is_empty() {
            return if *on { t!("installflow-update") } else { t!("installflow-without") };
        }
        match (self.risk(), any) {
            (false, _) => t!("installflow-ask-mend"),
            (true, true) => t!("installflow-ask-mend-some"),
            _ => t!("installflow-ask-anyway"),
        }
    }
}

fn card(ui: &egui::Ui, color: Color32, amount: f32) -> egui::Frame {
    let bg = ui.visuals().faint_bg_color;
    egui::Frame::new().fill(mix(bg, color, amount * 0.12)).corner_radius(10).inner_margin(12)
        .stroke(egui::Stroke::new(1.0, mix(bg, color, amount * 0.52)))
}

fn project(ui: &mut egui::Ui, title: &str, image: &str, info: &str, dependency: bool) {
    card(ui, *BLUE, 0.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            icon(ui, image, title, 44.0);
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(title);
                    let what = if dependency { t!("installflow-dependency") } else { t!("installflow-new") };
                    ui.label(RichText::new(what).small().color(BLUE));
                });
                if !info.is_empty() { ui.add(egui::Label::new(RichText::new(info).weak().small()).wrap()); }
            });
        });
    });
}

fn repair(ui: &mut egui::Ui, issue: &Issue, on: &mut bool, r: &Report, id: egui::Id) {
    let Some((label, fix)) = &issue.fix else {
        point(ui, RED, RichText::new(&issue.text).color(RED));
        return;
    };
    let update = match fix {
        Fix::Update { old, new, .. } => r.items.iter().find(|it| &it.path == old).map(|it| (it, new)),
        _ => None,
    };
    let strength = ui.ctx().animate_bool_with_time(id.with("selected"), *on, anim(0.18));
    let pulse = kicked(ui.ctx(), id, play(0.38)).map_or(0.0, |k| (k * std::f32::consts::PI).sin());
    let response = card(ui, *GREEN, strength).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            if let Some((it, _)) = update { icon(ui, icon_of(it), it.name(), 38.0); }
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    let b = tick(ui, on, label.as_str());
                    b.ctx.accesskit_node_builder(b.id, |n| n.set_description(issue.text.clone()));
                    if b.changed() && b.hovered() && ui.input(|i| i.pointer.any_released()) { kick(ui.ctx(), id); }
                    if let Some((it, new)) = update {
                        let old = version_of(it);
                        let text = if *on { format!("{old} → {}", new.version) } else { t!("installflow-stays", version = old) };
                        ui.label(RichText::new(text).strong().color(if *on { *GREEN } else { *ORANGE }));
                    }
                });
                ui.add(egui::Label::new(RichText::new(&issue.text).weak().small()).wrap());
            });
        });
    }).response;
    if pulse > 0.0 {
        ui.painter().rect_stroke(response.rect, 10, egui::Stroke::new(1.5, soft(*GREEN, pulse)), egui::StrokeKind::Inside);
    }
}

fn reason(ui: &mut egui::Ui, q: &Question, id: egui::Id) {
    let risk = q.risk();
    let amount = ui.ctx().animate_bool_with_time(id.with("risk"), risk, anim(0.18));
    let color = mix(*GREEN, if q.skipped || !q.unread.is_empty() { *ORANGE } else { *RED }, amount);
    let label = if q.skipped { t!("installflow-skipped") }
        else if !q.unread.is_empty() { t!("installflow-ask-unread", errors = q.unread.join("\n")) }
        else if risk && !q.set() { t!("installflow-ask-title", name = &q.title) }
        else if risk { t!("installflow-risk") }
        else if q.troubles().next().is_none() { t!("installflow-checked") }
        else { t!("installflow-selected") };
    card(ui, color, 1.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(19.0, 19.0), Sense::hover());
            let k = ui.ctx().animate_bool_with_time(id.with("mark"), !risk, anim(0.26));
            if risk {
                icons::paint(ui.painter(), rect, Icon::Alert, color);
            } else {
                let m = rect.shrink(3.0);
                along(ui.painter(), &[m.left_center(), m.center_bottom(), m.right_top()], k, egui::Stroke::new(2.0, color));
            }
            ui.vertical(|ui| {
                let status = ui.add(egui::Label::new(RichText::new(label).strong()).wrap());
                status.ctx.accesskit_node_builder(status.id, |n| n.set_live(egui::accesskit::Live::Polite));
                if !q.skipped && q.unread.is_empty() {
                    hint(ui, &if risk { t!("installflow-ask-why") } else { t!("installflow-limit") });
                }
            });
        });
    });
}

pub(super) fn show(ctx: &egui::Context, q: &mut Question, r: &Report, (hits, names): (&[Hit], &HashMap<String, String>), running: bool, serial: u64) -> Option<bool> {
    let key = "catalog-question";
    let id = egui::Id::unique((key, serial));
    let title = if q.set() { q.title.clone() } else { t!("installflow-title", name = &q.title) };
    let mut answer = None;
    let age = (ctx.input(|i| i.time) - since(ctx, egui::Id::unique(key).with("entry"), serial)) as f32;
    let duration = anim(RISE);
    let lift = if age < duration {
        ctx.request_repaint();
        10.0 * (1.0 - ease(age / duration))
    } else { 0.0 };
    let area = modal_area(ctx, key, &title).anchor(egui::Align2::CENTER_CENTER, vec2(0.0, lift));
    let modal = egui::Modal::new(id).area(area)
        .frame(egui::Frame::popup(&ctx.global_style()).inner_margin(20).corner_radius(13)).show(ctx, |ui| {
            let screen = ctx.content_rect();
            ui.set_width((screen.width() - 64.0).clamp(210.0, 658.0));
            egui::Sides::new().shrink_left().show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(&title).strong().size(22.0)).truncate()).on_hover_text(&title);
            }, |ui| {
                let b = icon_button(ui, Icon::Close).tip(t!("common-close"));
                name_for_reader(&b, || t!("common-close"));
                if b.clicked() { answer = Some(false); }
            });
            hint(ui, &r.profile.label());
            ui.add_space(8.0);
            let max = (screen.height() - 228.0).max(90.0);
            egui::ScrollArea::vertical().id_salt(id).max_height(max).roomy(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 9.0;
                if q.files.is_empty() && !q.set() {
                    let hit = hits.iter().find(|h| q.fixes.iter().any(|f| matches!(f, Fix::Install { project, .. } if &h.id == project)));
                    project(ui, &q.title, hit.map_or("", |h| h.icon.as_str()), "Modrinth", false);
                }
                for file in &q.files {
                    let main = q.fixes.iter().any(|f| matches!(f, Fix::Install { project, .. } if project == &file.project));
                    let hit = hits.iter().find(|h| h.id == file.project);
                    let name = if main && !q.set() { &q.title } else { names.get(&file.project).or(hit.map(|h| &h.title)).unwrap_or(&file.file) };
                    let info = if name == &file.file { file.version.clone() } else { format!("{} · {}", file.version, file.file) };
                    project(ui, name, hit.map_or("", |h| h.icon.as_str()), &info, !main);
                }
                for (i, (issue, on)) in q.issues.iter_mut().enumerate() {
                    if issue.level == Level::Info {
                        card(ui, *ORANGE, 1.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            point(ui, ORANGE, RichText::new(&issue.text));
                        });
                    } else {
                        ui.push_id(id.with(i), |ui| repair(ui, issue, on, r, id.with(i)));
                    }
                }
                if q.skipped || !q.unread.is_empty() || q.mods() { reason(ui, q, id); }
                hint(ui, &if running { t!("windows-close-game") } else { t!("windows-back-anytime") });
            });
            ui.add_space(9.0);
            ui.separator();
            ui.add_space(5.0);
            let ok = q.action();
            let cancel = t!("installflow-ask-not");
            let width = ui.available_width();
            let pad = (width - [&ok, &cancel].iter().map(|s| ui.painter().layout_no_wrap(s.to_string(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x).sum::<f32>() - 84.0).max(0.0);
            ui.horizontal_wrapped(|ui| {
                ui.add_space(pad);
                if ui.button(cancel).clicked() { answer = Some(false); }
                let risk = q.risk();
                let button = egui::Button::new((icons::atom(if risk { Icon::Alert } else { Icon::Down }, 16.0), RichText::new(ok).color(Color32::WHITE).strong()));
                if ui.add(filled(button, if risk { *RED } else { ACCENT })).clicked() { answer = Some(true); }
            });
        });
    if modal.should_close() { Some(false) } else { answer }
}
