//! The look at the changes before saving: each one as it was and as it becomes, each to be put back alone.

use super::file::text_of;
use super::shader::shader_value;
use super::{Change, Loaded, Tune, WAIT};
use crate::apply::Fix;
use crate::game::changes::Said;
use crate::game::config;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, Button, RichText, vec2};

impl Tune {
    /// Each setting with another value than on disk, in the file's order.
    pub(super) fn list(&self) -> Vec<Change> {
        let mut out = Vec::new();
        match &self.state {
            Some(Loaded::Mod(files, _)) => {
                let many = files.iter().filter(|f| f.dirty()).count() > 1;
                for (fi, f) in files.iter().enumerate().filter(|(_, f)| f.dirty()) {
                    let Ok(es) = &f.entries else { continue };
                    let place = many.then(|| f.rel.clone());
                    let start = out.len();
                    for (e, r) in es.iter().zip(&f.rows) {
                        let was = f.before.get(&e.path);
                        if was != Some(&e.val) {
                            out.push(Change { file: fi, key: e.path.clone(), name: r.name.clone(), place: place.clone(), was: was.map(text_of), now: Some(text_of(&e.val)) });
                        }
                    }
                    let current: std::collections::HashSet<_> = es.iter().map(|e| &e.path).collect();
                    let mut gone: Vec<_> = f.before.iter().filter(|(k, _)| !current.contains(*k)).collect();
                    gone.sort_by(|a, b| a.0.cmp(b.0));
                    for (k, v) in gone {
                        let name = config::readable(k.last().map_or("", |s| s.as_str()));
                        out.push(Change { file: fi, key: k.clone(), name, place: place.clone(), was: Some(text_of(v)), now: None });
                    }
                    if out.len() == start || f.extra_text() {
                        // Preserve raw differences even if a value was changed as well.
                        out.push(Change { file: fi, key: Vec::new(), name: f.rel.clone(), place: None, was: Some(f.saved.clone()), now: Some(f.text.clone()) });
                    }
                }
            }
            Some(Loaded::Shader(s)) => {
                for o in &s.pack.options {
                    let (Some(was), Some(now)) = (s.before.get(&o.name), s.values.get(&o.name)) else { continue };
                    if was != now {
                        let shown = |x: &str| shader_value(&s.pack, &o.name, x);
                        out.push(Change { file: 0, key: vec![o.name.clone()], name: s.pack.name_of(&o.name), place: None, was: Some(shown(was)), now: Some(shown(now)) });
                    }
                }
            }
            None => {}
        }
        out
    }

    /// What saving file `file` changes, for «Что менял Modivi»: each setting by the name it has here, with its value
    /// before and after; only the mod (or pack) when its text changed but no setting did.
    pub(super) fn said(&self, list: &[Change], file: usize) -> Vec<Said> {
        let name = self.name();
        let value = |v: &Option<String>| v.as_deref().map(clip).unwrap_or_default();
        let mut out: Vec<Said> = list.iter().filter(|c| c.file == file && !c.key.is_empty())
            .map(|c| Said { name: name.clone(), setting: c.name.clone(), from: value(&c.was), to: value(&c.now), why: String::new() })
            .collect();
        if out.is_empty() {
            out.push(Said { name, ..Default::default() });
        }
        out
    }

    /// The mod or the shader pack shown.
    pub(super) fn name(&self) -> String {
        match &self.target {
            super::Target::Mod { name, .. } | super::Target::Shader { name, .. } => name.clone(),
            super::Target::All => String::new(),
        }
    }

    /// One setting back as on disk, the others left as they are.
    pub(super) fn put_back(&mut self, c: &Change) {
        match &mut self.state {
            Some(Loaded::Mod(files, words)) => {
                let Some(f) = files.get_mut(c.file) else { return };
                let (Ok(es), Some(was)) = (&f.entries, f.before.get(&c.key)) else { return };
                let Some(e) = es.iter().find(|e| e.path == c.key) else { return };
                if let Some(text) = config::edit(f.format, &f.text, e, was) {
                    f.text = text;
                    f.reparse(words);
                }
            }
            Some(Loaded::Shader(s)) => {
                if let Some(was) = c.key.first().and_then(|k| s.before.get(k)) {
                    s.values.insert(c.key[0].clone(), was.clone());
                }
            }
            None => {}
        }
    }
}

impl Tune {
    /// The look before saving. The editor stays open until a fresh read after the queue.
    pub(super) fn check_window(&mut self, ctx: &egui::Context, can: bool, now: f64, fixes: &mut Vec<Fix>) {
        let Some(since) = self.checking else { return };
        let list = self.list();
        let files = match &self.state {
            Some(Loaded::Mod(files, _)) => files.iter().filter(|f| f.dirty()).count(),
            _ => 1,
        };
        let loose = matches!(&self.state, Some(Loaded::Mod(files, _)) if files.iter().any(|f| f.dirty() && f.loose));
        let left = (WAIT - (now - since)).max(0.0);
        let (title, save, why, back_text, back_tip) = (t!("settings-check"), t!("settings-save"), t!("settings-check-wait"), t!("settings-check-back"), t!("settings-check-back.tip"));
        let mut ask = WaitAsk {
            id: "tune-check",
            icon: (Icon::Sliders, *GREEN),
            title: &title,
            go: (Icon::Check, &save, ACCENT),
            can,
            left,
            wait: WAIT,
            why: &why,
            back: (&back_text, Some(&back_tip)),
            skip: None, // not a deleting: what is saved stays to be read
        };
        let mut back = None;
        let answer = wait_ask(ctx, &mut ask, |ui| {
            let height = (ctx.content_rect().height() - 150.0).clamp(95.0, 550.0);
            egui::ScrollArea::vertical().max_height(height).auto_shrink([false, true]).roomy(ui, |ui| {
                ui.label(RichText::new(t!("settings-files-changed", n = files)).strong());
                if files > 1 { hint(ui, &t!("settings-files-tip")); }
                if loose { ui.colored_label(*ORANGE, t!("settings-not-sure")); }
                check_view(ui, &list, &mut back);
            });
        });
        let (go, mut stop) = (answer == Some(true), answer == Some(false));
        if let Some(k) = back {
            self.put_back(&list[k]);
            if !self.dirty() {
                stop = true; // nothing left to save
            }
        }
        // The main request can still be cancelled, partially selected, paused or fail.
        // Leave only after the selected writes have completed and a re-read confirms them.
        if go {
            let selected = self.save();
            if self.close_after { self.nav.offered = Some(selected.clone()); }
            fixes.extend(selected);
        }
        if go || stop {
            self.checking = None;
            self.close_after = false;
        }
        if stop { self.cancel_intent(); }
    }
}

/// A value as the history keeps it: one line, not too long (a list of a hundred blocks is «…»).
fn clip(v: &str) -> String {
    let line = v.lines().next().unwrap_or_default();
    if line.chars().count() > 40 || line.len() < v.trim_end().len() { format!("{}…", line.chars().take(40).collect::<String>().trim_end()) } else { line.to_string() }
}

/// What the look before saving shows: each change (was, then becomes) with a button to keep it as it was, and a
/// warning. "Сохранить" opens only after a few seconds: a value moved by a slip of the hand is seen.
fn check_view(ui: &mut egui::Ui, list: &[Change], back: &mut Option<usize>) {
    ui.add(egui::Label::new(t!("settings-check.text")).wrap());
    ui.add_space(6.0);
    for (k, c) in list.iter().enumerate() {
        if ui.push_id((c.file, &c.key), |ui| change_line(ui, c)).inner {
            *back = Some(k);
        }
    }
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(ORANGE.gamma_multiply(0.13))
        .stroke(egui::Stroke::new(1.0, ORANGE.gamma_multiply(0.5)))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                icons::show(ui, Icon::Alert, 18.0, ORANGE);
                ui.add(egui::Label::new(t!("settings-check-warn")).wrap());
            });
        });
    ui.add_space(2.0);
}

/// One change in the look before saving. True when "Вернуть" is pressed.
fn change_line(ui: &mut egui::Ui, c: &Change) -> bool {
    let mut back = false;
    let weak = ui.visuals().weak_text_color();
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(10.0).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if c.key.is_empty() {
            ui.add(egui::Label::new(RichText::new(t!("settings-check-text-only", file = &c.name)).strong()).wrap());
            let old = c.was.as_deref().unwrap_or_default();
            let new = c.now.as_deref().unwrap_or_default();
            let n = old.lines().zip(new.lines()).take_while(|(a, b)| a == b).count();
            for (label, text) in [(t!("settings-initial"), old), (t!("settings-draft"), new)] {
                let value = text.lines().nth(n).unwrap_or("—");
                ui.add(egui::Label::new(format!("{label} · {} · {}", n + 1, short(value, 100))).wrap());
                egui::CollapsingHeader::new(label).show(ui, |ui| { ui.add(egui::Label::new(text).wrap().selectable(true)); });
            }
            return;
        }
        // Words on the left (two or three lines), "Вернуть" at the top right: `Sides` would centre one line only.
        let can_back = c.was.is_some() && c.now.is_some();
        let right = if can_back { 140.0 } else { 0.0 };
        ui.horizontal_top(|ui| {
            let left = (ui.available_width() - right).max(80.0);
            ui.allocate_ui_with_layout(vec2(left, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(left);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.spacing_mut().interact_size.y = 0.0; // a row of words, not as tall as a button
                ui.add(egui::Label::new(RichText::new(&c.name).strong()).truncate()).tip(t!("settings-key-tip", key = c.key.join(".")));
                if let Some(p) = &c.place {
                    ui.add(egui::Label::new(RichText::new(p).small().weak()).truncate());
                }
                ui.horizontal_wrapped(|ui| match (&c.was, &c.now) {
                    (Some(was), Some(now)) => {
                        ui.add(egui::Label::new(RichText::new(was).color(weak).strikethrough()).wrap());
                        icons::show(ui, Icon::Next, 11.0, weak);
                        ui.add(egui::Label::new(RichText::new(now).strong().color(GREEN)).wrap());
                    }
                    (None, Some(now)) => {
                        ui.label(RichText::new(t!("settings-check-new", value = now.as_str())).color(GREEN));
                    }
                    (Some(was), None) => {
                        ui.label(RichText::new(t!("settings-check-gone", value = was.as_str())).color(ORANGE));
                    }
                    (None, None) => {}
                });
            });
            if let (Some(was), true) = (&c.was, can_back) {
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    let b = Button::new((icons::atom(Icon::Refresh, 13.0), t!("settings-check-keep"))).min_size(vec2(0.0, 30.0));
                    let button = ui.add(b).tip(t!("settings-check-keep.tip", value = short(was, 40)));
                    name_for_reader(&button, || format!("{} · {}", t!("settings-check-keep"), c.name));
                    back = button.clicked();
                });
            }
        });
    });
    back
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::config::{Val, Words};
    use crate::screens::settings::{Target, read_file};

    /// The look before saving lists each change as was and becomes; "Вернуть" puts back that one only, and
    /// with all put back there is nothing to save.
    #[test]
    fn changes_listed_and_put_back_one_by_one() {
        let root = crate::testkit::temp("check");
        std::fs::create_dir_all(root.join("config")).unwrap();
        let path = root.join("config/demo.json");
        std::fs::write(&path, "{\n  // мой туман\n  \"fog\": true,\n  \"size\": 16\n}\n").unwrap();
        let words = Words::default();
        let mut f = read_file(&root, &path, &words);
        let es = f.entries.clone().unwrap();
        f.text = config::edit(f.format, &f.text, &es[0], &Val::Bool(false)).unwrap();
        f.reparse(&words);
        let es = f.entries.clone().unwrap();
        f.text = config::edit(f.format, &f.text, &es[1], &Val::Num("20".into())).unwrap();
        f.reparse(&words);
        let mut tune = Tune::new(Target::All, None);
        tune.state = Some(Loaded::Mod(vec![f], words));
        let list = tune.list();
        assert_eq!(list.len(), 2);
        assert_eq!((list[1].name.as_str(), list[1].was.as_deref(), list[1].now.as_deref()), ("Size", Some("16"), Some("20")));
        assert!(list.iter().all(|c| c.place.is_none()), "one file: no file names");

        tune.put_back(&list[1]);
        let list = tune.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].key, ["fog"]);
        let Some(Loaded::Mod(files, _)) = &tune.state else { unreachable!() };
        assert!(files[0].text.contains("\"size\": 16") && files[0].text.contains("\"fog\": false"));

        tune.put_back(&list[0]);
        assert!(!tune.dirty() && tune.list().is_empty() && tune.save().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }
}
