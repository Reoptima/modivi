// The timeline uses the log's local clock. A missing time is not a midnight event.
use crate::apply::Fix;
use crate::game::crash::{self, Group};
use crate::net;
use crate::ui::*;
use crate::game::model::{Item, Report};
use eframe::egui::{self, RichText, Stroke, vec2};

pub(super) fn timeline(ui: &mut egui::Ui, g: &Group) {
    let mut times: Vec<_> = g.crashes.iter().map(|c| c.time.as_str()).filter(|s| crate::time::secs_of(s).is_some()).collect();
    times.sort_unstable();
    let Some(&first) = times.first() else { return };
    let calm = g.changed.as_ref().map(|c| c.calm.as_str()).filter(|s| *s < first && crate::time::secs_of(s).is_some());
    let slots = ((ui.available_width() / 130.0) as usize).clamp(2, 5);
    let skip = times.len().saturating_sub(slots - usize::from(calm.is_some()));
    let points: Vec<_> = calm.into_iter().map(|s| (s, true)).chain(times[skip..].iter().map(|&s| (s, false))).collect();
    if points.len() < 2 {
        return;
    }
    let day = first.get(..10);
    let same = points.iter().all(|(time, _)| time.get(..10) == day);
    let id = ui.scope_id().with(("timeline", &g.newest().key));
    let pass = ui.ctx().cumulative_pass_nr();
    let last = ui.ctx().data_mut(|d| {
        let old = d.get_temp::<u64>(id);
        d.insert_temp(id, pass);
        old
    });
    if last.is_none_or(|p| p + 1 < pass) || changed(ui.ctx(), id, &(g.newest().unix, g.crashes.len())).is_some() {
        kick(ui.ctx(), id);
    }
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), egui::Sense::hover());
    let t = kicked(ui.ctx(), id, anim(0.51)).map_or(1.0, ease);
    let step = band.width() / points.len() as f32;
    let at = |i: usize| egui::pos2(band.left() + step * (i as f32 + 0.5), band.center().y);
    let end = points.len() - 1;
    let edge = ui.visuals().widgets.inactive.bg_stroke.color;
    ui.painter().line_segment([at(0), at(end)], Stroke::new(1.0, edge));
    ui.painter().line_segment([at(0), at(0).lerp(at(end), t)], Stroke::new(2.0, edge));
    let painter = ui.painter().clone();
    ui.columns(points.len(), |cols| {
        for (i, (time, good)) in points.iter().enumerate() {
            let tint = if *good { *GREEN } else { *RED };
            let k = (t * points.len() as f32 - i as f32).clamp(0.0, 1.0);
            let marker = egui::Rect::from_center_size(at(i), vec2(14.0, 14.0));
            painter.rect_filled(marker, 4.0, mix(edge, tint, k));
            let text = if same { time.get(11..16).unwrap_or(time).to_string() } else { crash::when(time) };
            let what = if *good { t!("crashflow-calm") } else { t!("crashflow-failed") };
            cols[i].vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(egui::Label::new(RichText::new(text).strong()).wrap());
                ui.add(egui::Label::new(RichText::new(what).small().weak()).wrap());
            });
        }
    });
    if skip > 0 {
        hint(ui, &t!("crashflow-more"));
    }
    ui.add_space(4.0);
}

pub(super) fn warning(ui: &mut egui::Ui) {
    tinted(ui, ORANGE, |ui| point(ui, ORANGE, t!("crashflow-uncertain")));
}

pub(super) fn tracker(ui: &mut egui::Ui) {
    ui.add_space(5.0);
    section(ui, Icon::Out, &t!("crashflow-authors"));
}

pub(super) fn result(ui: &mut egui::Ui, k: &net::Known) {
    let words = if k.found >= 2 { t!("crashflow-both") } else { t!("crashflow-one") };
    ui.add(egui::Label::new(RichText::new(format!("{} · {words}", k.repo)).small().weak()).wrap());
}

pub(super) fn ask(r: &Report, it: &Item) -> (crate::screens::dialogs::Confirm, Vec<crate::world::mods::World>) {
    let fixes = vec![Fix::Toggle { kind: it.kind, path: it.path.clone(), on: false }];
    let (_, warn, worlds) = crate::warnings(r, &fixes);
    (crate::screens::dialogs::Confirm {
        title: t!("crashflow-ask", name = it.name()),
        ok: t!("crashflow-off"),
        notes: vec![t!("crashflow-keep")],
        danger: !warn.is_empty(),
        warn,
        faces: vec![(String::new(), face_of(&crate::game::model::Look::of(it, version_of(it).to_string())))],
        fixes,
        ..Default::default()
    }, worlds)
}

pub(super) fn status(ui: &mut egui::Ui, it: &Item) {
    let text = if it.enabled { t!("crashflow-try") } else { t!("crashflow-back") };
    let id = ui.scope_id().with(("state", &it.local.id));
    if changed(ui.ctx(), id, &it.enabled).is_some() {
        kick(ui.ctx(), id);
    }
    let glow = kicked(ui.ctx(), id, anim(0.38)).map_or(0.0, |v| 1.0 - ease(v));
    let color = if it.enabled { *BLUE } else { *GREEN };
    let out = ui.add(egui::Label::new(RichText::new(text).strong().size(17.0)).wrap());
    as_heading(&out, 3);
    if glow > 0.0 {
        let line = out.rect.expand(3.0);
        ui.painter().rect_stroke(line, 5.0, Stroke::new(2.0, color.gamma_multiply(glow)), egui::StrokeKind::Outside);
    }
}

pub(super) fn trial(ui: &mut egui::Ui, it: &Item) -> bool {
    let (icon, label) = if it.enabled { (Icon::Bolt, t!("crashflow-test")) } else { (Icon::Undo, t!("crashflow-enable")) };
    let b = ui.add(green_button(icon, 15.0, &label));
    name_for_reader(&b, || t!("crashflow-action", action = &label, name = it.name()));
    b.clicked()
}
