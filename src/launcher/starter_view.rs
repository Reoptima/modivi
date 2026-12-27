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
                ui.add_space((ui.available_width() - side).max(0.0)); // `words` leaves the gap already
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
        self.starter.fresh = never_opened(&root);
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
            self.page.forget_news(); // another game version has other versions of the mods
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

    /// No game here at all: neither the official launcher's nor another's.
    pub(crate) fn no_game(&self) -> bool {
        self.profile().is_none() && self.report.as_ref().is_some_and(|r| r.profile.mc.is_empty())
    }

    /// On a page that needs to know the game: what to do first when there is none. False when there is one.
    pub(crate) fn no_game_card(&self, ui: &mut egui::Ui) -> bool {
        if self.no_game() {
            let card = if self.starter.fresh { fresh_card } else { none_card };
            card(ui, self.play.launcher.as_ref());
        }
        self.no_game()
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

/// Whether the official launcher has never been opened in this folder: it has no list of installations.
fn never_opened(root: &std::path::Path) -> bool {
    !root.join("launcher_profiles.json").exists() && !root.join("launcher_profiles_microsoft_store.json").exists()
}

impl Starter {
    /// Known before the first frame: the tour is drawn over the first page before `starter_probe` looks.
    pub(crate) fn load(root: &std::path::Path) -> Self {
        Starter { fresh: never_opened(root), ..Default::default() }
    }
}

/// The launcher has been opened, but no game has been run from it yet: choose one there.
fn none_card(ui: &mut egui::Ui, launcher: Option<&(std::path::PathBuf, Vec<String>)>) {
    launcher_card(ui, &t!("pages-state-missing"), &t!("pages-state-missing-text"), launcher);
}

/// The launcher has never been opened here: open it first. `launcher`: how, if it is installed.
fn fresh_card(ui: &mut egui::Ui, launcher: Option<&(std::path::PathBuf, Vec<String>)>) {
    ui.add_space(14.0);
    let text = if launcher.is_some() { t!("starter-first.text") } else { format!("{} {}", t!("starter-first.text"), t!("starter-first.get")) };
    launcher_card(ui, &t!("starter-first"), &text, launcher);
}

/// What to do in the launcher, with the button that opens it.
fn launcher_card(ui: &mut egui::Ui, title: &str, text: &str, launcher: Option<&(std::path::PathBuf, Vec<String>)>) {
    card(
        ui,
        Icon::Play,
        BLUE,
        title,
        text,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tab;
    use crate::testkit::{Window, node};

    /// No game at all: every page that needs one says what to do first, with the button to do it, and no page names a
    /// game that is not there. A launcher opened once, with nothing run from it, is told apart.
    #[test]
    fn no_game_says_what_to_do() {
        crate::i18n::set("ru");
        for opened in [false, true] {
            let root = crate::testkit::game_folder(if opened { "no-game-opened" } else { "no-game" });
            if opened {
                fs::write(root.join("launcher_profiles.json"), r#"{"profiles":{}}"#).unwrap();
            }
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            app.report = Some(Report::default());
            app.play.probed = f64::MAX; // the look every few seconds is at the main folder, not at the test's
            assert!(app.no_game() && app.starter.fresh != opened, "known before the first frame");
            let mut w = Window::new(&ctx, 1000.0, 800.0);
            let title = if opened { t!("pages-state-missing") } else { t!("starter-first") };
            for tab in [Tab::Catalog, Tab::Upgrade, Tab::Mods, Tab::Share] {
                app.tab = tab;
                let t = w.settle(&mut app);
                assert!(node(&t, &title).is_some() || matches!(tab, Tab::Mods | Tab::Share), "{opened}");
                let half = t.nodes.iter().filter_map(|(_, n)| n.label().or(n.value())).find(|l| l.contains("\u{a0}— без модов") || l.contains(" — без модов"));
                assert_eq!(half, None, "a version of nothing");
            }
            app.open_options(crate::game::options::Screen::Speed);
            assert!(node(&w.settle(&mut app), &title).is_some(), "speed, {opened}");
            if !opened {
                app.open_quiz(false);
                assert!(node(&w.settle(&mut app), &title).is_some(), "picking mods");
            }
            let _ = fs::remove_dir_all(root);
        }
    }

    /// The card stops at the page's edge, its button too: it stood a few points past it.
    #[test]
    fn the_card_ends_with_the_page() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("no-game-edge");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report::default());
        (app.play.probed, app.play.launcher) = (f64::MAX, Some(("x".into(), Vec::new())));
        app.tab = Tab::Catalog;
        let t = Window::new(&ctx, 900.0, 560.0).settle(&mut app);
        let b = node(&t, &t!("starter-first.open")).unwrap().bounds().unwrap();
        assert!((b.x1 - (872.0 - 19.0)).abs() < 1.0, "{b:?}"); // the card's own margin and line
        let _ = fs::remove_dir_all(root);
    }

    /// A game without a loader or mods is not left without a next step either: mods for speed come through «Подобрать
    /// моды», a move to another version is made in the launcher, and empty lists of settings say why they are empty.
    #[test]
    fn a_plain_game_has_a_next_step() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("plain-steps");
        fs::write(root.join("launcher_profiles.json"), r#"{"profiles":{}}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let plain = Profile { id: "26.3".into(), mc: "26.3".into(), no_loader: true, ..Default::default() };
        (app.profiles, app.sel) = (vec![plain.clone()], 0);
        app.report = Some(Report { profile: plain, ..Default::default() });
        let mut w = Window::new(&ctx, 1000.0, 800.0);

        app.open_options(crate::game::options::Screen::Speed);
        let t = w.settle(&mut app);
        assert!(node(&t, &t!("speed-no-loader")).is_some() && node(&t, &t!("quiz-title")).is_some());

        app.sub_page(Tab::Upgrade);
        app.upgrade.versions = Some(Ok(vec![("26.4".into(), true)])); // the network is not asked
        app.upgrade.ready = Some(("26.4".into(), Default::default(), None));
        let t = w.settle(&mut app);
        assert!(node(&t, &t!("upgrade-ok-none")).is_some() && node(&t, &t!("upgrade-go-plain", version = "26.4")).is_some());

        app.open_tune(crate::screens::settings::Target::All);
        assert!(node(&w.settle(&mut app), &t!("settings-all-empty")).is_some());
        let _ = fs::remove_dir_all(root);
    }
}
