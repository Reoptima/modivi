//! A second snapshot is never a new baseline without a decision. Only edits to known,
//! independently replaceable scalar values can be replayed over a fresh file.
use super::*;
use file::text_of;

impl File {
    pub(super) fn extra_text(&self) -> bool {
        let Ok(es) = &self.entries else { return true };
        if self.loose || es.len() != self.baseline.len() { return true; }
        let (mut old, mut new) = (0, 0);
        for (e, (key, (a, b))) in es.iter().zip(&self.baseline) {
            if e.path != *key || old > *a || new > e.span.0 || self.saved[old..*a] != self.text[new..e.span.0] { return true; }
            if self.before.get(key) == Some(&e.val) && self.saved[*a..*b] != self.text[e.span.0..e.span.1] { return true; }
            (old, new) = (*b, e.span.1);
        }
        self.saved[old..] != self.text[new..]
    }

    pub(super) fn merge(&self, fresh: &File) -> Option<String> {
        if !fresh.valid() || fresh.loose || self.extra_text() || self.invalid.is_some() || self.bad_value.is_some()
            || self.format != fresh.format { return None; }
        let mut text = fresh.saved.clone();
        let changes = self.entries.as_ref().ok()?;
        let current = fresh.entries.as_ref().ok()?;
        if self.before.len() != changes.len() || fresh.before.len() != current.len() { return None; }
        let mut edits = Vec::new();
        for e in changes.iter().filter(|e| self.before.get(&e.path) != Some(&e.val)) {
            let (i, dest) = current.iter().enumerate().find(|(_, d)| d.path == e.path)?;
            if !fits_value(&dest.val, &e.val, &fresh.rows[i].hints) { return None; }
            edits.push((dest, &e.val));
        }
        // Right to left, so every span remains valid. Refuse a large or ambiguous replay.
        if edits.is_empty() || edits.len() > 128 { return None; }
        edits.sort_by_key(|(e, _)| std::cmp::Reverse(e.span.0));
        for (dest, value) in &edits {
            text = config::edit(fresh.format, &text, dest, value)?;
        }
        let read = config::parse(fresh.format, &text).ok()?;
        if read.len() != current.len() || !current.iter().zip(read).all(|(old, new)| {
            let wanted = edits.iter().find(|(d, _)| d.path == old.path).map_or(&old.val, |(_, v)| *v);
            old.path == new.path && new.val == *wanted
        }) { return None; }
        Some(text)
    }

    pub(super) fn problem(&self) -> Option<String> {
        if self.stale { return Some(t!("settings-external")); }
        if self.gone { return Some(t!("settings-file-gone")); }
        if let Some(e) = &self.error { return Some(e.clone()); }
        if self.locked { return Some(t!("settings-locked")); }
        if let Some((key, _)) = &self.invalid {
            return Some(format!("{} · {}", key.join("."), t!("settings-invalid")));
        }
        if let Some(i) = self.bad_value {
            return Some(format!("{} · {}", self.rows[i].key, t!("settings-invalid")));
        }
        if self.dirty() && let Err(b) = &self.entries {
            return Some(t!("settings-text-bad", line = b.line, why = why(b.what)));
        }
        None
    }
}

impl Shader {
    pub(super) fn merge(&self, fresh: &Shader) -> Option<HashMap<String, String>> {
        if fresh.error.is_some() || self.pack != fresh.pack || fresh.missing && !self.missing { return None; }
        let mut values = fresh.before.clone();
        for (k, v) in self.values.iter().filter(|(k, v)| self.before.get(*k) != Some(*v)) {
            let o = fresh.pack.opt(k)?;
            if !(o.values.contains(v) || o.switch() && matches!(v.as_str(), "true" | "false") || *v == o.default) { return None; }
            values.insert(k.clone(), v.clone());
        }
        Some(values)
    }
}

fn versions(ui: &mut egui::Ui, name: &str, old: &str, disk: &str, draft: &str) {
    ui.separator();
    ui.label(RichText::new(name).strong());
    for (label, value) in [(t!("settings-initial"), old), (t!("settings-on-disk"), disk), (t!("settings-draft"), draft)] {
        ui.add(egui::Label::new(format!("{label} · {value}")).selectable(true).wrap());
    }
}

fn snapshot(ui: &mut egui::Ui, name: &str, value: &str) {
    egui::CollapsingHeader::new(name).default_open(false).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(value).monospace()).wrap().selectable(true));
    });
}

impl Tune {
    pub(super) fn problem_bar(&mut self, ui: &mut egui::Ui) {
        let (i, message, stale) = match &self.state {
            Some(Loaded::Mod(files, _)) => {
                let Some((i, f, message)) = files.iter().enumerate()
                    .filter(|(i, f)| f.dirty() || self.nav.file == *i)
                    .filter_map(|(i, f)| f.problem().map(|msg| (i, f, msg)))
                    .min_by_key(|(_, f, _)| !f.dirty()) else { return };
                (i, format!("{} · {message}", all::file_name(&f.path)), f.stale)
            }
            Some(Loaded::Shader(s)) if s.external.is_some() => (0, t!("settings-external"), true),
            Some(Loaded::Shader(s)) if s.error.is_some() => (0, s.error.clone().unwrap_or_default(), false),
            _ => return,
        };
        ui.horizontal_wrapped(|ui| {
            icons::show(ui, Icon::Alert, 17.0, ORANGE);
            if stale && ui.button(t!("settings-compare")).clicked() { self.nav.conflict = Some(i); }
            let retry = stale || match &self.state {
                Some(Loaded::Mod(files, _)) => !files[i].readable(),
                _ => true,
            };
            if retry && ui.add_enabled(!self.nav.reload, Button::new((icons::atom(Icon::Refresh, 14.0), t!("ui-retry")))).clicked() {
                self.nav.retry = true;
            }
            if let Some(Loaded::Mod(files, _)) = &self.state
                && ui.button(all::file_name(&files[i].path)).clicked() {
                self.filter.clear();
                self.nav.file = i;
                let f = &files[i];
                let key = f.invalid.as_ref().map(|(k, _)| k.clone()).or_else(|| {
                    f.bad_value.and_then(|k| f.entries.as_ref().ok()?.get(k).map(|e| e.path.clone()))
                });
                if let Some(mut key) = key {
                    self.pick = Some((f.path.clone(), key.join(".")));
                    ui.data_mut(|d| d.remove::<bool>(picked_shown()));
                    key.pop();
                    self.nav.group = key;
                    self.raw = None;
                } else {
                    self.raw = (f.entries.is_err() && f.dirty()).then_some(i);
                    self.nav.text_line = f.line_of(None);
                }
            }
            ui.add(egui::Label::new(RichText::new(&message).color(ORANGE)).wrap());
        });
    }

    pub(super) fn questions(&mut self, ctx: &egui::Context, can: bool, fixes: &mut Vec<Fix>) {
        if self.nav.discard {
            let mut done = false;
            let close = dialog(ctx, "tune-discard", 440.0, Some((Icon::Undo, *ORANGE)), &t!("settings-undo-ask"), |ui| {
                ui.label(t!("settings-undo-ask.text"));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    done = primary(ui, true, &t!("settings-undo"), ACCENT).clicked();
                    let stay = ui.button(t!("settings-undo-ask.stay"));
                    crate::ui::focus_first(ui, &stay);
                    if stay.clicked() { self.nav.discard = false; }
                });
            });
            if done { self.undo(); }
            self.nav.discard &= !done && !close;
        } else if let Some(i) = self.nav.conflict {
            self.conflict_window(ctx, i);
        } else if let Some((i, good)) = self.nav.repair
            && let Some(Loaded::Mod(files, _)) = &self.state && let Some(f) = files.get(i) {
            let title = if good { t!("settings-back-good") } else { t!("settings-reset") };
            let mut done = false;
            let close = dialog(ctx, "tune-repair", 540.0, Some((Icon::Alert, *ORANGE)), &title, |ui| {
                ui.label(&f.rel);
                ui.label(if good { t!("settings-old-copy") } else { t!("settings-reset.tip") });
                if let Some(copy) = f.good.as_ref().filter(|_| good) {
                    egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(175.0).roomy(ui, |ui| { snapshot(ui, &t!("settings-back-good"), copy); });
                }
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    done = primary(ui, can && !f.dirty() && !f.stale && f.readable(), &title, ACCENT).clicked();
                    let cancel = ui.button(t!("common-cancel"));
                    crate::ui::focus_first(ui, &cancel);
                    if cancel.clicked() { self.nav.repair = None; }
                });
            });
            if done {
                let said = vec![crate::game::changes::Said { name: self.name(), ..Default::default() }];
                let mut fix = Fix::edit(&f.path, &f.saved, f.good.clone().unwrap_or_default()).saying(said);
                if !good && let Fix::Write { mode, .. } = &mut fix { *mode = crate::apply::WriteMode::Reset; }
                fixes.push(fix);
            }
            if close || done { self.nav.repair = None; }
        }
    }

    fn conflict_window(&mut self, ctx: &egui::Context, i: usize) {
        let (mut disk, mut mine, mut cancel) = (false, false, false);
        let mut merge = false;
        let close = dialog(ctx, "tune-conflict", 610.0, Some((Icon::Alert, *ORANGE)), &t!("settings-compare"), |ui| {
            crate::ui::giving_way(ui, 380.0, |ui, room| {
                egui::ScrollArea::vertical().max_height(room).roomy(ui, |ui| {
                    match &self.state {
                        Some(Loaded::Mod(files, _)) => {
                            let f = &files[i];
                            let Some(new) = f.external.as_ref() else { return };
                            ui.label(&f.rel);
                            if let Some(msg) = new.problem() { hint(ui, &msg); }
                            merge = f.merge(new).is_some();
                            for e in f.entries.iter().flatten().filter(|e| f.before.get(&e.path) != Some(&e.val)) {
                                let get = |file: &File| file.before.get(&e.path).map_or_else(|| "—".into(), text_of);
                                versions(ui, &e.path.join("."), &get(f), &get(new), &text_of(&e.val));
                            }
                            snapshot(ui, &t!("settings-initial"), &f.saved);
                            if new.readable() { snapshot(ui, &t!("settings-on-disk"), &new.saved); }
                            snapshot(ui, &t!("settings-draft"), &f.text);
                        }
                        Some(Loaded::Shader(s)) => {
                            let Some(new) = s.external.as_ref() else { return };
                            if let Some(msg) = &new.error { hint(ui, msg); }
                            merge = s.merge(new).is_some();
                            for (k, v) in s.values.iter().filter(|(k, v)| s.before.get(*k) != Some(*v)) {
                                versions(ui, k, &s.before[k], new.before.get(k).map_or("—", String::as_str), v);
                            }
                        }
                        _ => {}
                    }
                });
            });
            if !merge { hint(ui, &t!("settings-no-merge")); }
            ui.horizontal_wrapped(|ui| {
                mine = primary(ui, merge, &t!("settings-keep-mine"), ACCENT).clicked();
                disk = ui.button(t!("settings-take-disk")).clicked();
                let back = ui.button(t!("common-cancel"));
                crate::ui::focus_first(ui, &back);
                cancel = back.clicked();
            });
        });
        if disk || mine {
            match &mut self.state {
                Some(Loaded::Mod(files, words)) => {
                    let f = &mut files[i];
                    if let Some(mut fresh) = f.external.take() {
                        if mine {
                            let Some(text) = f.merge(&fresh) else { f.external = Some(fresh); return };
                            fresh.text = text;
                            fresh.reparse(words);
                        }
                        *f = *fresh;
                    }
                }
                Some(Loaded::Shader(s)) => {
                    if let Some(mut fresh) = s.external.take() {
                        if mine {
                            let Some(values) = s.merge(&fresh) else { s.external = Some(fresh); return };
                            fresh.values = values;
                        }
                        *s = fresh;
                    }
                }
                _ => {}
            }
        }
        if disk || mine || cancel || close { self.nav.conflict = None; }
    }
}
