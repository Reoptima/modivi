//! The first steps on the first page: the card for a first start with mods (or what to do before it) and the card
//! for a game with a loader and no mods yet, both leading into «Подобрать моды» (`quiz_view.rs`); and the problem
//! "the launcher will start another game" in the report. The launcher's file is `starter.rs`.

use super::starter::{Wrong, launcher_open, wrong};
use crate::apply::Fix;
use crate::game::model::{Issue, Kind, Level, Profile, Report, loader_name};
use crate::ui::*;
use crate::App;
use eframe::egui::{self, Align, Button, Color32, Layout, RichText, vec2};
use std::fs;
use std::time::SystemTime;

/// What this module keeps in the window (`App::starter`).
#[derive(Default)]
pub struct Starter {
    fresh: bool,             // no launcher_profiles.json: the launcher has never been opened here
    seen: Option<(u64, Option<SystemTime>, String)>, // the file and the game `wrong` was worked out for
    wrong: Option<Wrong>,
    open: Option<bool>,    // the launcher is open (None: cannot tell)
    said: Option<String>, // the problem put into the report for it
    versions: Option<Option<SystemTime>>, // when `versions/` last changed, as last looked at (None: not yet)
}

/// A card on the first page: an icon in a tinted square (as on the tiles of «Ещё»), a title, more words under it;
/// on the right a column `side` wide for the buttons; more under all of it, as wide as the card. The column goes
/// under the words when the window is too narrow for both.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut egui::Ui, icon: Icon, color: impl Into<Color32>, title: &str, text: &str, side: f32, right: impl FnOnce(&mut egui::Ui), below: impl FnOnce(&mut egui::Ui)) {
    let color = color.into();
    let frame = egui::Frame::new().fill(color.gamma_multiply(0.07)).stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.3))).corner_radius(16.0);
    frame.inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let gap = 16.0;
        let narrow = ui.available_width() < side + gap + 300.0;
        let words = if narrow { ui.available_width() } else { ui.available_width() - side - gap };
        let head = |ui: &mut egui::Ui| {
            ui.allocate_ui_with_layout(vec2(words, 0.0), Layout::left_to_right(Align::Min), |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 11.0, color.gamma_multiply(0.2));
                crate::ui::icons::paint(ui.painter(), r.shrink(10.0), icon, color);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.set_max_width(words - 52.0);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.add(egui::Label::new(RichText::new(title).strong().size(18.0)).wrap());
                    ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
                });
            });
        };
        if narrow {
            head(ui);
            ui.add_space(6.0);
            ui.allocate_ui_with_layout(vec2(side.min(ui.available_width()), 0.0), Layout::top_down(Align::Center), right);
        } else {
            ui.horizontal_top(|ui| {
                head(ui);
                // The buttons' column at the card's right edge, under the headline's «Играть».
                ui.add_space((ui.available_width() - side).max(gap));
                ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Center), right);
            });
        }
        below(ui);
    });
    ui.add_space(2.0);
}

/// What a first start with mods gives, a line each with a tick: the reasons to press the button.
fn gains(ui: &mut egui::Ui, lines: &[String]) {
    ui.add_space(8.0);
    let one = |ui: &mut egui::Ui, l: &str| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            crate::ui::icons::show(ui, Icon::Check, 16.0, GREEN);
            ui.label(l);
        });
    };
    // A row of them is wider than it looks in other languages: one under another below this width.
    if ui.available_width() > 900.0 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            for l in lines {
                one(ui, l);
            }
        });
    } else {
        for l in lines {
            one(ui, l);
        }
    }
}

/// Which card for the first steps the first page shows, if any.
#[derive(Clone, Copy, PartialEq)]
pub enum Steps {
    Fresh, // the launcher has never been opened here
    Start, // no mod loader at all: a first start with mods
    Set,   // a loader, but no mods yet
}

impl App {
    /// Looks again, every few seconds, whether the launcher has been opened here at all, and whether what it will
    /// start may have changed: its file, the game shown, or the launcher opened or closed (looked at only while
    /// there is something to say). Then the report's problem is worked out anew.
    pub(crate) fn starter_probe(&mut self) {
        let root = crate::game::prefs::main_root();
        // A loader put in meanwhile by its own installer (NeoForge's, Forge's, Fabric's) adds a version folder.
        let changed = fs::metadata(root.join("versions")).and_then(|m| m.modified()).ok();
        match self.starter.versions {
            None => self.starter.versions = Some(changed),
            Some(seen) if seen != changed && !self.busy() => {
                self.starter.versions = Some(changed);
                self.starter_versions();
            }
            _ => {}
        }
        let meta = fs::metadata(root.join("launcher_profiles.json")).ok();
        self.starter.fresh = meta.is_none() && !root.join("launcher_profiles_microsoft_store.json").exists();
        let id = self.profile().filter(|p| p.official()).map(|p| format!("{}/{}", p.id, p.install)).unwrap_or_default();
        let key = (meta.as_ref().map_or(0, |m| m.len()), meta.and_then(|m| m.modified().ok()), id);
        let open = if self.starter.wrong.is_some() { launcher_open() } else { None };
        if self.starter.seen.as_ref() != Some(&key) || open != self.starter.open {
            if self.profile().is_some_and(|p| p.unconfirmed) {
                if self.busy() {
                    return; // reconsider the new launch time after the current scan
                }
                self.starter_versions();
            }
            self.starter.seen = Some(key);
            if let Some(mut r) = self.report.take() {
                self.starter_mark(&mut r);
                self.report = Some(r);
            }
        }
    }

    /// The official launcher's versions, read again after `versions/` changed. A game with a loader stays shown; one
    /// without (nothing to check mods against) gives way to the one the launcher would start now, so someone back
    /// from NeoForge's installer finds that game checked, with the starting set offered.
    fn starter_versions(&mut self) {
        let (mut list, last) = crate::game::scan::profiles(&crate::game::prefs::main_root());
        let ids = |l: &[Profile]| l.iter().map(|p| p.id.clone()).collect::<Vec<_>>();
        let shown = self.profiles.get(self.sel).cloned().unwrap_or_default();
        if !shown.unconfirmed && ids(&list) == ids(&self.profiles) {
            return;
        }
        let sel = if let Some(k) = list.iter().position(|x| x.id == shown.id && !shown.loader.is_empty() && !shown.unconfirmed) {
            list[k].unconfirmed = false;
            k
        } else {
            last
        };
        let moved = list.get(sel) != Some(&shown);
        (self.profiles, self.sel) = (list, sel);
        if moved && self.game.is_none() {
            self.reset_upgrade();
            self.catalog.game_changed();
            self.report = None;
            self.page.news.clear(); // another game version has other versions of the mods
            self.run(Vec::new());
        }
    }

    /// Puts "the launcher will start another game" into report `r` as its first problem, worked out from the
    /// launcher's file as it is now, so it counts, colours the headline and goes with «Исправить всё». The button
    /// is there only while the launcher is closed; with it open, the words say how to pick it in the launcher.
    pub(crate) fn starter_mark(&mut self, r: &mut Report) {
        r.problem_rows.take();
        if let Some(old) = self.starter.said.take() {
            r.issues.retain(|i| i.text != old);
        }
        let w = wrong(&r.profile.launcher_home(&crate::game::prefs::main_root()), &r.profile, &self.profiles);
        self.starter.open = if w.is_some() { launcher_open() } else { None };
        self.starter.wrong = w.clone();
        let Some(w) = w else { return };
        let mut text = match (&w.want, w.plain) {
            (Some(want), true) => t!("starter-wrong-plain", now = &w.now, want = want),
            (Some(want), false) => t!("starter-wrong-other", now = &w.now, want = want),
            (None, true) => t!("starter-wrong-plain-none", now = &w.now, game = r.profile.label()),
            (None, false) => t!("starter-wrong-other-none", now = &w.now, game = r.profile.label()),
        };
        // Only a closed launcher's file is changed: an open one would write its own list over it.
        let fix = if self.starter.open == Some(false) {
            let label = match &w.want {
                Some(want) => t!("starter-wrong-pick", want = want),
                None => t!("starter-wrong-add"),
            };
            Some((label, Fix::Pick { version: w.version.clone() }))
        } else {
            let how = match &w.want {
                Some(want) => t!("starter-wrong-by-hand", want = want),
                None => t!("starter-wrong-close"),
            };
            text = format!("{text}
{how}");
            None
        };
        r.issues.insert(0, Issue { cause: None, level: Level::Warn, text: text.clone(), fix, link: None, site: None, off: false });
        self.starter.said = Some(text);
    }

    /// The card for the first steps the first page shows now, if any. While it shows, its button is the page's one
    /// green button (see `App::home`).
    pub(crate) fn starter_steps(&self) -> Option<Steps> {
        let plain = self.game.is_none() && !self.profiles.iter().any(|p| !p.loader.is_empty());
        if plain && self.starter.fresh {
            Some(Steps::Fresh)
        } else if plain {
            Some(Steps::Start)
        } else if self.report.as_ref().is_some_and(|r| !r.profile.loader.is_empty() && !r.items.iter().any(|i| i.kind == Kind::Mod)) {
            Some(Steps::Set)
        } else {
            None
        }
    }

    /// This module's cards on the first page, under the headline: the first start with mods (or what to do before
    /// it), and a game with a loader and no mods yet. Their buttons open «Подобрать моды»: at the loader for a first
    /// start, at what one wants for a game with a loader.
    pub(crate) fn starter_cards(&mut self, ui: &mut egui::Ui) {
        let go = match self.starter_steps() {
            Some(Steps::Fresh) => {
                fresh_card(ui, self.play.launcher.as_ref());
                None
            }
            Some(Steps::Start) => {
                let top = ui.cursor().top();
                let go = start_card(ui, self.queue.busy_with(&self.root));
                // Location of the starter card in the normal home view.
                let r = ui.min_rect();
                self.spots.insert("starter", egui::Rect::from_min_max(egui::pos2(r.left(), top + 14.0), egui::pos2(r.right(), ui.cursor().top() - 4.0)));
                go.then_some(false)
            }
            Some(Steps::Set) => {
                let Some(loader) = self.report.as_ref().map(|r| r.profile.loader.clone()) else { return };
                match set_card(ui, &loader, self.queue.busy_with(&self.root)) {
                    Some(true) => Some(true),
                    Some(false) => {
                        self.tab = crate::Tab::Catalog;
                        None
                    }
                    None => None,
                }
            }
            None => None,
        };
        if let Some(wishes) = go {
            self.open_quiz(wishes);
        }
    }
}

/// How wide the column of a card's buttons is.
const SIDE: f32 = 230.0;

/// A card's big green button.
fn big(icon: Icon, text: String) -> Button<'static> {
    green_button(icon, 15.0, RichText::new(text).size(16.5)).min_size(vec2(SIDE, 44.0)).corner_radius(12.0)
}

/// The launcher has never been opened here: open it first. `launcher`: how, if it is installed.
fn fresh_card(ui: &mut egui::Ui, launcher: Option<&(std::path::PathBuf, Vec<String>)>) {
    ui.add_space(14.0);
    let text = if launcher.is_some() { t!("starter-first.text") } else { format!("{} {}", t!("starter-first.text"), t!("starter-first.get")) };
    card(
        ui,
        Icon::Play,
        BLUE,
        &t!("starter-first"),
        &text,
        SIDE,
        |ui| {
            if let Some((exe, args)) = launcher
                && ui.add(big(Icon::Play, t!("starter-first.open"))).clicked()
            {
                let _ = std::process::Command::new(exe).args(args).spawn();
            }
        },
        |_| {},
    );
}

/// No mod loader at all: a first start with mods. True when its button is pressed.
fn start_card(ui: &mut egui::Ui, busy: bool) -> bool {
    ui.add_space(14.0);
    let mut go = false;
    card(
        ui,
        Icon::Cube,
        GREEN,
        &t!("starter-start"),
        &t!("starter-start.text"),
        SIDE,
        |ui| go = ui.add_enabled(!busy, big(Icon::Choose, t!("starter-start.button"))).tip(t!("starter-start.tip")).clicked(),
        |ui| gains(ui, &[t!("starter-gain-fast"), t!("starter-gain-safe"), t!("starter-gain-undo")]),
    );
    go
}

/// A loader, but no mods yet: «Подобрать моды» (true), or the catalog (false), if a button is pressed.
fn set_card(ui: &mut egui::Ui, loader: &str, busy: bool) -> Option<bool> {
    ui.add_space(14.0);
    let mut go = None;
    card(
        ui,
        Icon::Cube,
        GREEN,
        &t!("starter-set"),
        &t!("starter-set.text", loader = loader_name(loader)),
        SIDE,
        |ui| {
            if ui.add_enabled(!busy, big(Icon::Choose, t!("starter-set.button"))).clicked() {
                go = Some(true);
            }
            let link = Button::new((crate::ui::icons::atom(Icon::Search, 14.0), RichText::new(t!("starter-set.find")).small())).frame(false);
            if ui.add(link).clicked() {
                go = Some(false);
            }
        },
        |_| {},
    );
    go
}
