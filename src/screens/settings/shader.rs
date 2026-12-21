//! A shader pack's settings on screen.

use super::{Shader, row_box};
use crate::game::shaders::{self, Pack};
use crate::matching::{Query, fold};
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, Button, RichText, vec2};

/// Search may point through nested screens. Malformed cyclic links cannot loop forever.
pub(super) fn route(pack: &Pack, key: &str) -> Option<Vec<String>> {
    let mut queue = std::collections::VecDeque::from([Vec::<String>::new()]);
    let mut seen = std::collections::HashSet::new();
    while let Some(path) = queue.pop_front() {
        let here = path.last().map_or("", String::as_str);
        if !seen.insert(here.to_owned()) { continue; }
        for item in pack.items(here) {
            match item {
                shaders::Item::Opt(k) if k == key => return Some(path),
                shaders::Item::Screen(n) => {
                    let mut next = path.clone();
                    next.push(n);
                    queue.push_back(next);
                }
                _ => {}
            }
        }
    }
    None
}

/// Whether the words find an option, by its name on the screen or its own.
pub(super) fn hit(p: &Pack, o: &shaders::Opt, q: &Query) -> bool {
    q.fits(&fold(&format!("{} {}", p.name_of(&o.name), o.name)))
}

/// A shader pack's settings as Iris shows them: parts inside parts (with the way back on top), a set of
/// settings to pick, and switches, sliders and choices in the pack's columns.
pub(super) fn shader_view(ui: &mut egui::Ui, s: &mut Shader, screen: &mut Vec<String>, q: &Query, enabled: bool, picked: Option<&str>) {
    let p = &s.pack;
    if let Some(why) = &s.error { hint(ui, why); return; }
    ui.horizontal_wrapped(|ui| {
        icons::show(ui, Icon::Folder, 16.0, ui.visuals().weak_text_color());
        ui.label(super::all::file_name(&s.file));
        if s.missing { hint(ui, &t!("settings-shader-new")); }
    });
    if p.options.is_empty() {
        hint(ui, &t!("settings-shader-none"));
        return;
    }
    // The way back up, once inside a part.
    if q.is_empty() && !screen.is_empty() {
        let mut cut = None;
        ui.horizontal_wrapped(|ui| {
            if ui.add(Button::selectable(screen.is_empty(), t!("settings-shader-main"))).clicked() {
                cut = Some(0);
            }
            for (k, name) in screen.iter().enumerate() {
                icons::show(ui, Icon::Next, 12.0, ui.visuals().weak_text_color());
                if ui.add(Button::selectable(k + 1 == screen.len(), p.screen_name(name))).clicked() {
                    cut = Some(k + 1);
                }
            }
        });
        if let Some(n) = cut {
            screen.truncate(n);
        }
        ui.add_space(8.0);
    }
    let now = ui.input(|i| i.time);
    let key = egui::Id::unique((screen.as_slice(), q.words())).value();
    let since = since(ui.ctx(), egui::Id::unique("tune-screen"), key);
    let secs = anim(0.22);
    let t = if secs > 0.0 { ease((now - since) as f32 / secs) } else { 1.0 };
    if t < 1.0 {
        ui.multiply_opacity(t);
        ui.add_space((1.0 - t) * 10.0);
        ui.ctx().request_repaint();
    }
    let here = screen.last().cloned().unwrap_or_default();
    let (items, cols) = if q.is_empty() {
        (p.items(&here).into_iter().filter(|i| !matches!(i, shaders::Item::Screen(s) if !p.screens.contains_key(s))).collect::<Vec<_>>(), p.columns(&here))
    } else {
        (p.on_screens().into_iter().filter(|o| hit(p, o, q)).map(|o| shaders::Item::Opt(o.name.clone())).collect(), 2)
    };
    if items.is_empty() {
        hint(ui, &t!("settings-nothing-found"));
        return;
    }
    let (mut open, mut set) = (None, Vec::new());
    let cols = cols.clamp(1, (ui.available_width() / 315.0).max(1.0) as usize);
    for chunk in items.chunks(cols) {
        ui.columns(cols, |cs| {
            for (c, item) in cs.iter_mut().zip(chunk) {
                let lit = matches!(item, shaders::Item::Opt(k) if picked == Some(k.as_str()));
                let resp = c.scope(|ui| shader_cell(ui, s, item, enabled, &mut open, &mut set)).response;
                if lit {
                    c.painter().rect_stroke(resp.rect, 10.0, egui::Stroke::new(1.5, *GREEN), egui::StrokeKind::Inside);
                    if !c.data(|d| d.get_temp::<bool>(super::picked_shown()).unwrap_or(false)) {
                        resp.scroll_to_me(Some(egui::Align::Center));
                        c.data_mut(|d| d.insert_temp(super::picked_shown(), true));
                    }
                }
            }
        });
        ui.add_space(4.0);
    }
    s.values.extend(set);
    if let Some(name) = open && !screen.contains(&name) {
        screen.push(name);
    }
}

/// A shader setting's value in words: "вкл." for true, the pack's name for a value it names.
pub(super) fn shader_value(p: &Pack, name: &str, x: &str) -> String {
    match x {
        "true" => t!("settings-on"),
        "false" => t!("settings-off"),
        x => p.value_name(name, x),
    }
}

fn shader_cell(ui: &mut egui::Ui, s: &Shader, item: &shaders::Item, enabled: bool, open: &mut Option<String>, set: &mut Vec<(String, String)>) {
    let p = &s.pack;
    // The columns of a pack's screen share one scope: each cell is told apart by what it shows.
    let cell = |ui: &mut egui::Ui, salt: &str, changed: bool, add: &mut dyn FnMut(&mut egui::Ui)| {
        row_box(ui, ("cell", salt), changed, false, egui::Margin { left: 14, right: 10, top: 6, bottom: 6 }, |ui| {
            ui.set_min_height(28.0);
            add(ui);
        });
    };
    match item {
        shaders::Item::Empty => {}
        shaders::Item::Screen(name) => {
            let b = Button::new((RichText::new(p.screen_name(name)).strong(), egui::Atom::grow(), icons::atom(Icon::Next, 14.0))).min_size(vec2(ui.available_width(), 40.0)).corner_radius(10.0);
            let mut b = ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand);
            if let Some(about) = p.screen_about(name) {
                b = b.tip(about);
            }
            if b.clicked() {
                *open = Some(name.clone());
            }
        }
        shaders::Item::Profile => cell(ui, "", false, &mut |ui| {
            let now = p.profile_of(&s.values);
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    ui.add(egui::Label::new(RichText::new(t!("settings-shader-profile")).strong()).truncate()).tip(t!("settings-shader-profile.tip"));
                },
                |ui| {
                    let text = now.map_or_else(|| t!("settings-shader-own"), |n| p.profile_name(n));
                    ui.add_enabled_ui(enabled, |ui| {
                        let list = egui::ComboBox::from_id_salt("profile").selected_text(text).show_ui(ui, |ui| {
                            for (n, _) in &p.profiles {
                                if ui.selectable_label(now == Some(n.as_str()), p.profile_name(n)).clicked() {
                                    set.extend(p.profile(n));
                                }
                            }
                        });
                        name_for_reader(&list.response, || t!("settings-shader-profile"));
                    });
                },
            );
        }),
        shaders::Item::Opt(name) => {
            let Some(o) = p.opt(name) else { return };
            let v = s.values.get(name).cloned().unwrap_or_else(|| o.default.clone());
            let changed = s.before.get(name) != Some(&v);
            let about = p.about(name);
            let shown = |x: &str| shader_value(p, name, x);
            let tip = |ui: &mut egui::Ui| {
                ui.set_max_width(380.0);
                ui.label(RichText::new(p.name_of(name)).strong());
                if let Some(a) = &about {
                    ui.add(egui::Label::new(a.as_str()).wrap());
                }
                ui.label(RichText::new(t!("settings-tip-default", value = shown(&o.default))).weak());
                ui.label(RichText::new(t!("settings-key-tip", key = name)).small().weak());
            };
            let title = p.name_of(name);
            cell(ui, name, changed, &mut |ui| {
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(RichText::new(&title).strong()).wrap().selectable(false)).on_hover_ui(tip);
                            ui.small(format!("{} · {}", name, t!("settings-tip-default", value = shown(&o.default))));
                            if let Some(a) = &about { ui.small(a); }
                        });
                    },
                    |ui| {
                        ui.name_inputs(title.as_str(), |ui| ui.add_enabled_ui(enabled, |ui| {
                            if o.switch() {
                                if switch(ui, v == "true", enabled, &title).clicked() {
                                    set.push((name.clone(), (v != "true").to_string()));
                                }
                            } else if p.sliders.contains(name) && o.values.len() > 1 {
                                let mut k = o.values.iter().position(|x| *x == v).unwrap_or(0);
                                ui.label(p.value_name(name, &v));
                                ui.spacing_mut().slider_width = 110.0;
                                if ui.add(egui::Slider::new(&mut k, 0..=o.values.len() - 1).show_value(false)).changed() {
                                    set.push((name.clone(), o.values[k].clone()));
                                }
                            } else {
                                egui::ComboBox::from_id_salt(name).selected_text(p.value_name(name, &v)).show_ui(ui, |ui| {
                                    for x in &o.values {
                                        if ui.selectable_label(*x == v, p.value_name(name, x)).clicked() {
                                            set.push((name.clone(), x.clone()));
                                        }
                                    }
                                });
                            }
                        }));
                    },
                );
            });
        }
    }
}
