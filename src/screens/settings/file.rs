//! A mod's files on screen: each part folded under its name, a row for each setting, the file as text in colours.

use super::{File, Node, picked_shown, row_box, why};
use super::navigation::Nav;
use crate::game::config::{self, Broken, Format, Hints, Part, Val, Words};
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, Button, RichText, vec2};

#[allow(clippy::too_many_arguments)]
/// `lit`: the key of the setting the search (Ctrl+K) picked in this file.
pub(super) fn file_view(ui: &mut egui::Ui, f: &mut File, words: &Words, nav: &mut Nav, raw: &mut Option<usize>, enabled: bool, lit: Option<&str>) {
    let fi = nav.file;
    let as_text = *raw == Some(fi);
    ui.horizontal_wrapped(|ui| {
        icons::show(ui, Icon::Folder, 16.0, ui.visuals().weak_text_color());
        ui.add(egui::Label::new(RichText::new(&f.rel).weak()).wrap());
    });
    if let Some(why) = &f.error { hint(ui, why); return; }
    if f.gone { hint(ui, &t!("settings-file-gone")); return; }
    if f.locked { hint(ui, &t!("settings-locked")); return; }
    ui.horizontal_wrapped(|ui| {
        for k in 1..=nav.group.len() {
            if let Some(n) = f.tree.part(&nav.group[..k]) {
                if k > 1 { icons::show(ui, Icon::Next, 12.0, ui.visuals().weak_text_color()); }
                ui.label(RichText::new(&n.title).strong().size(16.0));
            }
        }
        if ui.add_enabled(!as_text || f.entries.is_ok() || !f.dirty(), Button::selectable(!as_text, (icons::atom(Icon::List, 14.0), t!("settings-as-list")))).clicked() {
            *raw = None;
        }
        if ui.add_enabled(f.invalid.is_none(), Button::selectable(as_text, (icons::atom(Icon::TextSize, 14.0), t!("settings-as-text")))).tip(t!("settings-as-text.tip")).clicked() {
            nav.text_line = f.line_of(lit);
            *raw = Some(fi);
        }
    });
    if let Some(about) = &f.about { hint(ui, about); }
    if as_text {
        text_view(ui, f, words, enabled, nav.text_line.take());
        return;
    }
    match &f.entries {
        Err(b) => {
            if broken_card(ui, f, b, enabled && !f.dirty(), nav) { nav.text_line = Some(b.line); *raw = Some(fi); }
        }
        Ok(_) if f.loose => hint(ui, &t!("settings-not-sure")),
        Ok(_) if f.tree.rows.is_empty() && f.tree.kids.is_empty() => hint(ui, &t!("settings-only-lists")),
        Ok(_) => {
            let mut change = None;
            let n = f.tree.part(&nav.group).unwrap_or(&f.tree);
            let mut invalid = f.invalid.clone();
            node_view(ui, f, n, enabled, lit, &mut change, &mut invalid);
            f.invalid = invalid;
            if let (Some((i, v)), Ok(es)) = (change, &f.entries) {
                if let Some(text) = config::edit(f.format, &f.text, &es[i], &v) {
                    f.invalid = None;
                    f.text = text;
                    f.reparse(words);
                } else {
                    f.rejected = true;
                }
            }
            if f.rejected { hint(ui, &t!("settings-rejected")); }
            if !nav.hide_tip {
                ui.horizontal_top(|ui| {
                    if icon_button(ui, Icon::Close).tip(t!("common-cancel")).clicked() { nav.hide_tip = true; }
                    hint(ui, &t!("settings-tip-text"));
                });
            }
        }
    }
}

/// The file as text to mend by hand, in colours, its broken line lit in red, and whether it reads.
impl File {
    pub(super) fn line_of(&self, key: Option<&str>) -> Option<usize> {
        let entries = match &self.entries {
            Err(b) => return Some(b.line),
            Ok(entries) => entries,
        };
        let i = self.bad_value.or_else(|| self.rows.iter().position(|r| Some(r.key.as_str()) == key))?;
        Some(1 + self.text[..entries.get(i)?.span.0].bytes().filter(|b| *b == b'\n').count())
    }
}

fn text_view(ui: &mut egui::Ui, f: &mut File, words: &Words, enabled: bool, jump: Option<usize>) {
    let format = f.format;
    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| {
        let mut job = colored(ui, text.as_str(), format);
        job.wrap.max_width = wrap;
        ui.ctx().fonts_mut(|fonts| fonts.layout_job(job))
    };
    let edit = egui::TextEdit::multiline(&mut f.text).code_editor().desired_rows(18).desired_width(f32::INFINITY).layouter(&mut layouter);
    let out = ui.add_enabled_ui(enabled, |ui| edit.show(ui)).inner;
    crate::ui::name_for_reader(&out.response, || f.rel.clone()); // the file it is, for a screen reader
    if out.response.changed() {
        f.rows.clear(); // a comment or the source of a hint may have changed too
        f.reparse(words);
    }
    if let Some(line) = jump {
        let start: usize = f.text.split_inclusive('\n').take(line.saturating_sub(1)).map(str::chars).map(Iterator::count).sum();
        let cursor = egui::text::CCursor::new(start);
        let pos = out.galley.pos_from_cursor(cursor).translate(out.galley_pos.to_vec2());
        ui.scroll_to_rect(pos, Some(egui::Align::Center));
        let mut state = out.state;
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cursor)));
        state.store(ui.ctx(), out.response.id);
        out.response.request_focus();
    }
    // The broken line lit in red, so it is found at a glance.
    if let Some(bad) = f.line_of(None) {
        let mut line = 1;
        for row in &out.galley.rows {
            if line == bad {
                let r = row.rect().translate(out.galley_pos.to_vec2());
                let band = egui::Rect::from_x_y_ranges(out.response.rect.x_range(), r.y_range());
                ui.painter().rect_filled(band, 4.0, RED.gamma_multiply(0.18));
                break;
            }
            if row.ends_with_newline {
                line += 1;
            }
        }
    }
    match &f.entries {
        Ok(_) if f.loose => hint(ui, &t!("settings-not-sure")),
        Ok(_) if f.bad_value.is_some() => hint(ui, &t!("settings-invalid")),
        Ok(_) => {
            ui.label(RichText::new(t!("settings-text-ok")).color(GREEN));
        }
        Err(b) => {
            ui.label(RichText::new(t!("settings-text-bad", line = b.line, why = why(b.what))).color(RED));
        }
    }
}

/// A broken file: what is wrong on which line, and its ways out (the good copy back, made anew by the mod, mended
/// by hand). True when "mend by hand" is pressed.
fn broken_card(ui: &mut egui::Ui, f: &File, b: &Broken, enabled: bool, nav: &mut Nav) -> bool {
    let mut mend = false;
    egui::Frame::new()
        .fill(RED.gamma_multiply(0.14))
        .stroke(egui::Stroke::new(1.0, RED.gamma_multiply(0.55)))
        .corner_radius(12.0)
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Alert, 20.0, RED);
                ui.label(RichText::new(t!("settings-broken-title")).size(18.0).strong().color(RED));
            });
            ui.add(egui::Label::new(t!("settings-broken-text", line = b.line, why = why(b.what))).wrap());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if f.good.is_some()
                    && primary(ui, enabled, &t!("settings-back-good"), ACCENT).tip(t!("settings-back-good.tip")).clicked()
                {
                    nav.repair = Some((nav.file, true));
                }
                if ui.add_enabled(enabled, Button::new(t!("settings-reset"))).tip(t!("settings-reset.tip")).clicked() {
                    nav.repair = Some((nav.file, false));
                }
                mend = ui.button(t!("settings-mend")).clicked();
            });
        });
    mend
}

// ---------- a settings file as text, in colours ----------

/// Builds the coloured text once and keeps it while it is shown unchanged.
#[derive(Default)]
struct Colorer;

impl egui::cache::ComputerMut<(&egui::FontId, &str, Format, bool, egui::Color32), egui::text::LayoutJob> for Colorer {
    fn compute(&mut self, (font, text, format, dark, plain): (&egui::FontId, &str, Format, bool, egui::Color32)) -> egui::text::LayoutJob {
        let rgb = |d: (u8, u8, u8), l: (u8, u8, u8)| {
            let (r, g, b) = if dark { d } else { l };
            egui::Color32::from_rgb(r, g, b)
        };
        let mut job = egui::text::LayoutJob::default();
        for (range, part) in config::parts(text, format) {
            let color = match part {
                Part::Plain => plain,
                Part::Key | Part::Head => rgb((125, 175, 245), (30, 95, 190)),
                Part::Text => rgb((215, 165, 105), (165, 85, 20)),
                Part::Num => rgb((185, 150, 240), (120, 60, 190)),
                Part::Word => rgb((95, 200, 190), (0, 130, 130)),
                Part::Note => rgb((115, 125, 115), (125, 135, 125)),
                Part::Mark => plain.gamma_multiply(0.75),
            };
            let italics = part == Part::Note;
            job.append(&text[range], 0.0, egui::TextFormat { font_id: font.clone(), color, italics, ..Default::default() });
        }
        job
    }
}

/// A settings file as text, coloured by its parts: names, values, numbers, notes.
fn colored(ui: &egui::Ui, text: &str, format: Format) -> egui::text::LayoutJob {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let (dark, plain) = (ui.visuals().dark_mode, ui.visuals().text_color());
    ui.ctx().memory_mut(|m| m.caches.cache::<egui::cache::FrameCache<egui::text::LayoutJob, Colorer>>().get((&font, text, format, dark, plain)).clone())
}

/// The selected group. Expand through a search hit even if it is beyond the first page.
fn node_view(ui: &mut egui::Ui, f: &File, node: &Node, enabled: bool, lit: Option<&str>, change: &mut Option<(usize, Val)>, invalid: &mut Option<(Vec<String>, String)>) {
    let rows = &node.rows;
    let more_id = ui.scope_id().with(("more", &node.key));
    let limit = ui.ctx().data(|d| d.get_temp::<usize>(more_id)).unwrap_or(150);
    let limit = limit.max(lit.and_then(|key| rows.iter().position(|&i| f.rows[i].key == key)).map_or(0, |k| k + 1));
    for &i in rows.iter().take(limit) {
        ui.push_id(&f.rows[i].key, |ui| setting(ui, f, i, enabled, lit, change, invalid));
    }
    if rows.len() > limit && ui.button(t!("settings-more", n = rows.len() - limit)).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(more_id, limit + 150));
    }
}

/// One setting: its name and what it does on the left, its switch, slider or choice on the right. The one the search
/// picked (`lit`, its key) is edged in green and scrolled to, once.
fn setting(ui: &mut egui::Ui, f: &File, i: usize, enabled: bool, lit: Option<&str>, change: &mut Option<(usize, Val)>, invalid: &mut Option<(Vec<String>, String)>) {
    let Ok(es) = &f.entries else { return };
    let (e, r) = (&es[i], &f.rows[i]);
    let wrong = invalid.as_ref().is_some_and(|(key, _)| key == &e.path);
    let enabled = enabled && (invalid.is_none() || wrong);
    let picked = lit == Some(r.key.as_str());
    let changed = f.before.get(&e.path) != Some(&e.val);
    let default = r.hints.default.as_deref().and_then(|d| default_of(&e.val, d));
    let tip = |ui: &mut egui::Ui| {
        ui.set_max_width(380.0);
        ui.label(RichText::new(&r.name).strong());
        if let Some(a) = &r.about {
            ui.add(egui::Label::new(a.as_str()).wrap());
        }
        if let Some((lo, hi)) = r.hints.range {
            ui.label(RichText::new(t!("settings-tip-range", from = plain_number(lo), to = plain_number(hi))).weak());
        }
        if let Some(d) = &default {
            ui.label(RichText::new(t!("settings-tip-default", value = text_of(d))).weak());
        }
        ui.label(RichText::new(t!("settings-key-tip", key = &r.key)).small().weak());
    };
    let mut annotations = vec![r.key.clone()];
    if wrong || f.bad_value == Some(i) { annotations.push(t!("settings-invalid")); }
    if let Some(a) = &r.about {
        let source = if r.described { t!("settings-source-mod") } else { t!("settings-source-file") };
        annotations.push(format!("{source} · {a}"));
    }
    if let Some((lo, hi)) = r.hints.range { annotations.push(t!("settings-tip-range", from = plain_number(lo), to = plain_number(hi))); }
    if let Some(d) = &default { annotations.push(t!("settings-tip-default", value = text_of(d))); }
    let details = ui.scope_id().with("details");
    let open = ui.data(|d| d.get_temp::<bool>(details)).unwrap_or(false);
    if open { annotations.push(if r.translated { t!("settings-source-mod") } else { t!("settings-source-key") }); }
    let row = setting_row(ui, changed || wrong, picked, &r.name, Some(&annotations.join("\n")), &tip, |ui| {
        let gap = ui.spacing().item_spacing.x;
        let field = matches!(e.val, Val::Num(_)) && r.hints.allowed.is_empty() && r.hints.range.is_some();
        // What the field and «?» leave to the control.
        let room = ui.available_width() - 32.0 - gap - if field { FIELD + 8.0 + gap } else { 0.0 };
        in_order(ui, |ui| {
            // Every control named by its setting, for a screen reader: a slider or a box alone says nothing.
            if let Some(v) = ui.name_inputs(r.name.as_str(), |ui| control(ui, room, &e.val, &r.hints, enabled, &r.name)) {
                *change = Some((i, v));
            }
            if let (Val::Num(n), true) = (&e.val, field) {
                let mut input = if wrong { invalid.as_ref().unwrap().1.clone() } else { n.clone() };
                let edit = egui::TextEdit::singleline(&mut input).desired_width(FIELD);
                let edit = ui.add_enabled(enabled, edit);
                name_for_reader(&edit, || r.name.clone());
                if wrong { edit.ctx.accesskit_node_builder(edit.id, |n| n.set_description(t!("settings-invalid"))); }
                if edit.changed() {
                    let v = Val::Num(input.trim().to_string());
                    if super::fits_value(&e.val, &v, &r.hints) {
                        *change = Some((i, v));
                    } else {
                        *invalid = Some((e.path.clone(), input));
                    }
                }
            }
            let help = icon_button(ui, Icon::Help).tip(t!("settings-source"));
            name_for_reader(&help, || format!("{} · {}", t!("settings-source"), r.name));
            help.ctx.accesskit_node_builder(help.id, |n| n.set_expanded(open));
            if help.clicked() {
                ui.data_mut(|d| d.insert_temp(details, !open));
            }
        });
        if let Some(d) = default.clone().filter(|d| wrong || !same(d, &e.val)) {
            let b = ui.add_enabled(enabled, Button::new((icons::atom(Icon::Refresh, 13.0), RichText::new(t!("settings-default")).small())).frame(false));
            if b.tip(t!("settings-default.tip", value = text_of(&d))).clicked() {
                *change = Some((i, d));
            }
        }
    });
    if picked && !ui.data(|d| d.get_temp::<bool>(picked_shown()).unwrap_or(false)) {
        row.scroll_to_me(Some(egui::Align::Center));
        ui.data_mut(|d| d.insert_temp(picked_shown(), true));
    }
}

/// 32.0 -> "32", 0.25 -> "0.25".
fn plain_number(x: f64) -> String {
    let s = format!("{x}");
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

fn setting_row(ui: &mut egui::Ui, changed: bool, picked: bool, name: &str, about: Option<&str>, tip: &dyn Fn(&mut egui::Ui), control: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    // Each row is drawn inside its own `push_id`, so one salt is enough here.
    let row = row_box(ui, "row", changed, picked, egui::Margin { left: 16, right: 12, top: 8, bottom: 8 }, |ui| {
        let right = (ui.available_width() * 0.48).clamp(154.0, 355.0);
        ui.horizontal_top(|ui| {
            let left = (ui.available_width() - right - 8.0).max(80.0);
            let words = ui.allocate_ui_with_layout(vec2(left, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(left);
                ui.add(egui::Label::new(RichText::new(name).strong()).wrap().selectable(false));
                if let Some(a) = about {
                    ui.add(egui::Label::new(RichText::new(a).small().weak()).wrap().selectable(false));
                }
            });
            // In the middle of the words, a switch level with the button beside it.
            let tall = words.response.rect.height().max(ui.spacing().interact_size.y);
            words.response.on_hover_ui(tip);
            ui.allocate_ui_with_layout(vec2(right, 0.0), egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true), |ui| {
                ui.set_row_height(tall);
                control(ui);
            });
        });
    });
    ui.add_space(3.0);
    row
}

/// How wide the field for a number is, beside its slider.
const FIELD: f32 = 62.0;

/// `room`: how wide it may be at most.
fn control(ui: &mut egui::Ui, room: f32, val: &Val, h: &Hints, enabled: bool, name: &str) -> Option<Val> {
    let mut out = None;
    ui.spacing_mut().slider_width = (room - 75.0).clamp(55.0, 150.0);
    ui.add_enabled_ui(enabled, |ui| match val {
        Val::Bool(b) => {
            if switch(ui, *b, enabled, name).clicked() {
                out = Some(Val::Bool(!b));
            }
        }
        Val::Text(s) | Val::Num(s) if !h.allowed.is_empty() => {
            egui::ComboBox::from_id_salt("pick").selected_text(s.as_str()).width(room.min(190.0)).roomy(ui, |ui| {
                for a in &h.allowed {
                    if ui.selectable_label(a == s, a).clicked() {
                        out = Some(if matches!(val, Val::Num(_)) { Val::Num(a.clone()) } else { Val::Text(a.clone()) });
                    }
                }
            });
        }
        Val::Num(n) => out = number(ui, n, h.range).map(Val::Num),
        Val::Text(s) => {
            let mut t = s.clone();
            if ui.add(egui::TextEdit::singleline(&mut t).desired_width((room - 8.0).min(230.0))).changed() {
                out = Some(Val::Text(t));
            }
        }
    });
    out
}

/// A number: a slider within its range, or a field to drag or type in. Whole numbers stay whole, and numbers
/// with a fraction keep one (TOML tells 1 from 1.0, and a mod may reset a value of the wrong kind).
fn number(ui: &mut egui::Ui, n: &str, range: Option<(f64, f64)>) -> Option<String> {
    let Ok(v) = n.parse::<f64>() else {
        ui.label(n);
        return None;
    };
    let whole = !n.contains(['.', 'e', 'E']);
    let places = n.split_once('.').map_or(0, |(_, f)| f.len()).max(2);
    match range {
        Some((lo, hi)) if whole && lo.fract() == 0.0 && hi.fract() == 0.0 && hi > lo => {
            let mut k = v as i64;
            let (lo, hi) = (lo as i64, hi as i64);
            let changed = if hi.saturating_sub(lo) <= 1000 { ui.add(egui::Slider::new(&mut k, lo..=hi).show_value(false)).changed() } else { ui.add(egui::DragValue::new(&mut k).range(lo..=hi)).changed() };
            changed.then(|| k.to_string())
        }
        Some((lo, hi)) if hi > lo => {
            let mut x = v;
            let changed = if hi - lo <= 10_000.0 {
                ui.add(egui::Slider::new(&mut x, lo..=hi).show_value(false).max_decimals(places)).changed()
            } else {
                ui.add(egui::DragValue::new(&mut x).range(lo..=hi).speed(0.05).max_decimals(places)).changed()
            };
            changed.then(|| if whole { (x.round() as i64).to_string() } else { decimal(x, places) })
        }
        _ if whole => {
            let mut k = v as i64;
            ui.add(egui::DragValue::new(&mut k)).changed().then(|| k.to_string())
        }
        _ => {
            let mut x = v;
            ui.add(egui::DragValue::new(&mut x).speed(0.01).max_decimals(places)).changed().then(|| decimal(x, places))
        }
    }
}

/// 0.6500 -> "0.65", 2 -> "2.0".
fn decimal(x: f64, places: usize) -> String {
    let s = format!("{x:.places$}");
    let s = s.trim_end_matches('0');
    if s.ends_with('.') { format!("{s}0") } else { s.to_string() }
}

/// The default a comment names, as a value of the setting's kind.
fn default_of(v: &Val, d: &str) -> Option<Val> {
    match v {
        Val::Bool(_) => match d.to_ascii_lowercase().as_str() {
            "true" => Some(Val::Bool(true)),
            "false" => Some(Val::Bool(false)),
            _ => None,
        },
        Val::Num(n) => {
            d.parse::<f64>().ok()?;
            let whole_now = !n.contains(['.', 'e', 'E']);
            Some(Val::Num(if !whole_now && !d.contains(['.', 'e', 'E']) { format!("{d}.0") } else { d.to_string() }))
        }
        Val::Text(_) => Some(Val::Text(d.to_string())),
    }
}

fn same(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Num(x), Val::Num(y)) => x.parse::<f64>().ok() == y.parse::<f64>().ok(),
        _ => a == b,
    }
}

pub(super) fn text_of(v: &Val) -> String {
    match v {
        Val::Bool(b) => if *b { t!("settings-on") } else { t!("settings-off") },
        Val::Num(s) | Val::Text(s) => s.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_keep_their_kind() {
        assert_eq!(decimal(0.6500001, 2), "0.65");
        assert_eq!(decimal(2.0, 2), "2.0");
        assert_eq!(default_of(&Val::Num("0.5".into()), "1"), Some(Val::Num("1.0".into())));
        assert_eq!(default_of(&Val::Num("16".into()), "8"), Some(Val::Num("8".into())));
        assert_eq!(default_of(&Val::Bool(false), "TRUE"), Some(Val::Bool(true)));
        assert_eq!(default_of(&Val::Num("3".into()), "many"), None);
        assert!(same(&Val::Num("1.0".into()), &Val::Num("1".into())));
    }
}
