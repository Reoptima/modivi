//! Every settings file, by mod; for a server («Свой сервер») its own files first.

use super::{Target, lit, target_of};
use crate::matching::{Query, fold};
use crate::game::model::{Item, Kind, Report};
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, RichText};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A file's name as the list shows it ("server.properties", "config/paper-global.yml" of a server's own files).
pub(super) fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Every settings file, by mod, the broken ones first; and the shader packs. A server's own files (`own`:
/// server.properties and the like) come after the broken ones, before its mods'. Returns what was clicked.
pub(super) fn all_view(ui: &mut egui::Ui, r: &Report, own: &[PathBuf], q: &Query) -> Option<Target> {
    let mut open = None;
    let top = ui.cursor().top();
    let fits = |text: &str| q.fits(&fold(text));
    let broken: Vec<&crate::game::model::Config> = r.configs.iter().filter(|c| c.broken.is_some()).collect();
    if !broken.is_empty() {
        caption(ui, &t!("settings-all-broken"));
        for c in broken {
            let name = c.owner.map_or(c.rel.as_str(), |i| r.items[i].name());
            if fits(name) || fits(&c.rel) {
                let it = c.owner.map(|i| &r.items[i]);
                if link_row(ui, it, name, &c.rel, true) {
                    open = Some(match c.owner {
                        Some(i) => target_of(r, &r.items[i].path)?,
                        None => Target::Mod { name: c.rel.clone(), jar: None, files: vec![c.path.clone()] },
                    });
                }
            }
        }
        ui.add_space(10.0);
    }
    let own: Vec<&PathBuf> = own.iter().filter(|p| fits(&file_name(p))).collect();
    if !own.is_empty() {
        caption(ui, &t!("settings-all-server"));
        for p in own {
            let name = file_name(p);
            if link_row(ui, None, &name, "", false) {
                open = Some(Target::Mod { name, jar: None, files: vec![p.clone()] });
            }
        }
        ui.add_space(10.0);
    }
    let mut mods: BTreeMap<String, (usize, usize, bool)> = BTreeMap::new(); // name -> (item, files, broken)
    for c in &r.configs {
        if let Some(i) = c.owner {
            let e = mods.entry(r.items[i].name().to_lowercase()).or_insert((i, 0, false));
            e.1 += 1;
            e.2 |= c.broken.is_some();
        }
    }
    let mods: Vec<&(usize, usize, bool)> = mods.values().filter(|(i, _, _)| fits(r.items[*i].name()) || !q.is_empty() && r.configs.iter().any(|c| c.owner == Some(*i) && fits(&c.rel))).collect();
    if !mods.is_empty() {
        caption(ui, &t!("settings-all-mods"));
        for &&(i, n, bad) in &mods {
            let it = &r.items[i];
            let file = (!q.is_empty()).then(|| r.configs.iter().find(|c| c.owner == Some(i) && fits(&c.rel))).flatten();
            let sub = file.map_or_else(|| t!("settings-all-files", n = n), |c| c.rel.clone());
            if link_row(ui, Some(it), it.name(), &sub, bad) {
                open = target_of(r, &it.path);
            }
        }
        ui.add_space(10.0);
    }
    let shaders: Vec<&Item> = r.items.iter().filter(|it| it.kind == Kind::Shader && (fits(it.name()) || fits(&it.file))).collect();
    if !shaders.is_empty() {
        caption(ui, &t!("settings-all-shaders"));
        for it in shaders {
            if link_row(ui, Some(it), it.name(), &it.file, false) {
                open = target_of(r, &it.path);
            }
        }
        ui.add_space(10.0);
    }
    let other: Vec<&crate::game::model::Config> = r.configs.iter().filter(|c| c.owner.is_none() && fits(&c.rel)).collect();
    if !other.is_empty() {
        caption(ui, &t!("settings-all-other"));
        hint(ui, &t!("settings-all-other.text"));
        for c in other {
            if link_row(ui, None, &c.rel, "", c.broken.is_some()) {
                open = Some(Target::Mod { name: c.rel.clone(), jar: None, files: vec![c.path.clone()] });
            }
        }
    }
    if ui.cursor().top() == top {
        hint(ui, &if q.is_empty() { t!("settings-all-empty") } else { t!("settings-nothing-found") });
    }
    open
}

/// A row to click: the mod's picture (or a folder), a name, a grey line, and a red mark if it is broken.
fn link_row(ui: &mut egui::Ui, it: Option<&Item>, name: &str, sub: &str, broken: bool) -> bool {
    let resp = ui
        .scope_builder(egui::UiBuilder::new().id_salt(("link", name, sub)).sense(egui::Sense::click()), |ui| {
            let hot = lit(ui);
            let v = ui.visuals();
            let fill = mix(v.faint_bg_color, v.widgets.hovered.weak_bg_fill, hot);
            egui::Frame::new().fill(fill).corner_radius(10.0).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        match it {
                            Some(it) => {
                                icon(ui, icon_of(it), it.name(), 30.0);
                            }
                            None => {
                                icons::show(ui, Icon::Folder, 22.0, ui.visuals().weak_text_color());
                            }
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.add(egui::Label::new(RichText::new(name).strong()).truncate().selectable(false));
                            if !sub.is_empty() {
                                ui.add(egui::Label::new(RichText::new(sub).small().weak()).truncate().selectable(false));
                            }
                        });
                    },
                    |ui| {
                        icons::show(ui, Icon::Next, 14.0, ui.visuals().weak_text_color());
                        if broken {
                            pill(ui, &t!("settings-all-broken-pill"), RED.gamma_multiply(0.25), RED);
                        }
                    },
                );
            });
        })
        .response;
    // A reader hears a button by the mod's (or file's) name, then the grey line and whether it is broken.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, name));
    let about = if broken { format!("{sub} {}", t!("settings-all-broken-pill")) } else { sub.to_string() };
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(about.trim()));
    ui.add_space(3.0);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}
