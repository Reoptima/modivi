//! «Какую установку показать»: the window to pick the game Modivi shows and changes — the official launcher's versions,
//! its installations with a game folder of their own and the games of other launchers, each with when it was played and
//! its work in the queue. Opened from the game's name on
//! the first page and above «Играть» on every page. A window, not a drop-down: its rows have two or three lines and
//! there may be many of them (Microsoft's and NN/g's advice for such lists).

use crate::App;
use crate::game::model::Kind;
use crate::launcher::others;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, Align, Button, Color32, Layout, RichText, vec2};
use std::collections::HashMap;
use std::path::Path;

/// Above this many games the window has a search.
const FIND_FROM: usize = 6;

/// The window's state.
#[derive(Default)]
pub struct Picker {
    pub open: bool,
    find: String,
    played: HashMap<String, u64>, // the official launcher's versions: when each was started last (seconds since 1970)
    focused: Option<bool>,        // whether Modivi's window had the focus last frame (None: the first frame)
}

/// When the official launcher's versions were played, and the installations as they are now, read off the window's
/// thread.
pub struct Played(pub HashMap<String, u64>, pub Vec<crate::launcher::others::Instance>);

/// One game of the list.
struct Row {
    pick: (Option<usize>, usize), // another launcher's game, else the official launcher's version
    group: String,
    name: String,
    about: String,
    played: u64,
    work: Option<(String, Option<f32>)>,
    shown: bool,
    letter: Option<String>, // another launcher's game: the first letter of its name; the official's: a cube
    folder: bool,           // the official launcher's installation with a game folder of its own: a folder
}

impl App {
    /// Opens the window; when the versions were played comes a moment later.
    pub(crate) fn open_games(&mut self) {
        (self.picker.open, self.picker.find) = (true, String::new());
        self.games_look();
    }

    /// The installations and when each was played, read again off the window's thread.
    fn games_look(&mut self) {
        let root = crate::game::prefs::main_root();
        self.spawn(move || crate::Msg::Games(Played(crate::launcher::starter::played(&root), crate::launcher::games(&root))));
    }

    /// Each frame: Modivi's window come back to (from a launcher, say), the installations are read again.
    pub(crate) fn games_frame(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.focused);
        if self.picker.focused == Some(false) && focused {
            self.games_look();
        }
        self.picker.focused = Some(focused);
    }

    pub(crate) fn games_came(&mut self, p: Played) {
        self.picker.played = p.0;
        self.games_listed(p.1);
    }

    /// The installations as read now: kept if nothing changed; else taken, the one shown staying shown. Missing from
    /// the list while its folder is still there, it stays as it was read before: a launcher's list read short (Modrinth
    /// App's base busy, a launcher_profiles.json half written) gives no word of it. Only a game gone from the disk is let
    /// go, for the official launcher's again.
    pub(crate) fn games_listed(&mut self, list: Vec<crate::launcher::others::Instance>) {
        let key = |g: &crate::launcher::others::Instance| (g.dir.clone(), g.name.clone(), g.profile.id.clone(), g.profile.mc.clone(), g.profile.loader_ver.clone());
        if list.len() == self.games.len() && list.iter().zip(&self.games).all(|(a, b)| key(a) == key(b)) {
            return;
        }
        let shown = self.game.map(|k| self.games[k].clone());
        self.games = list;
        if let Some(old) = shown {
            match self.games.iter().position(|g| g.dir == old.dir) {
                Some(k) => self.game = Some(k),
                None if old.dir.is_dir() => {
                    self.games.push(old);
                    self.game = Some(self.games.len() - 1);
                }
                None => self.switch_game(None), // gone from the disk
            }
        }
    }

    /// The game's name as a button that opens the window (above «Играть», on every page): a plain name when there is
    /// only one game.
    pub(crate) fn game_button(&mut self, ui: &mut egui::Ui) {
        let name = self.game_name();
        if self.profiles.len() + self.games.len() < 2 {
            ui.add(egui::Label::new(RichText::new(name).small().weak()).truncate());
            return;
        }
        let b = ui.add(Button::new((RichText::new(name).small(), icons::atom(Icon::Down, 11.0))).small()).tip(t!("games-pick"));
        if b.clicked() {
            self.open_games();
        }
    }

    /// The window, while open.
    pub(crate) fn games_window(&mut self, ctx: &egui::Context) {
        if !self.picker.open {
            return;
        }
        let rows = self.game_rows();
        let (total, versions) = (rows.len(), self.profiles.len());
        // The official launcher's heading says how its games differ, when it has more than one.
        let several = versions + rows.iter().filter(|r| r.folder).count() > 1;
        let (mut pick, mut close, mut again, mut open, mut remove) = (None, false, false, None, None);
        let find = &mut self.picker.find;
        let closed = dialog(ctx, "games", 600.0, Some((Icon::Cube, *GREEN)), &t!("games-title"), |ui| {
            ui.set_max_width(600.0);
            ui.add(egui::Label::new(RichText::new(t!("games-about")).weak()).wrap());
            ui.add_space(8.0);
            if total > FIND_FROM {
                crate::ui::find_box::show(ui, find, egui::Id::unique("games-find"), &t!("games-find"), ui.available_width());
                ui.add_space(4.0);
            }
            let words = find.to_lowercase();
            let fits = |r: &&Row| words.is_empty() || r.name.to_lowercase().contains(&words) || r.about.to_lowercase().contains(&words);
            let shown: Vec<&Row> = rows.iter().filter(fits).collect();
            let max = ctx.content_rect().height() * 0.55;
            egui::ScrollArea::vertical().max_height(max).auto_shrink([false, true]).roomy(ui, |ui| {
                let mut group = "";
                for r in &shown {
                    if r.group != group {
                        group = &r.group;
                        ui.add_space(6.0);
                        let h = ui.label(RichText::new(group).strong());
                        as_heading(&h, 3);
                        if (r.pick.0.is_none() || r.folder) && several {
                            ui.add(egui::Label::new(RichText::new(t!("games-shared")).small().weak()).wrap());
                        }
                    }
                    match row(ui, r) {
                        Some(Act::Show) => pick = Some(r.pick),
                        Some(Act::Open) => open = r.pick.0,
                        Some(Act::Remove) => remove = r.pick.0,
                        None => {}
                    }
                }
            });
            if shown.len() < total {
                ui.label(RichText::new(t!("games-shown-n", n = shown.len(), total = total)).weak());
            }
            ui.add_space(10.0);
            ui.add(egui::Label::new(RichText::new(t!("games-missing")).small().weak()).wrap());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                again = ui.add(Button::new((icons::atom(Icon::Refresh, 14.0), t!("games-again")))).clicked();
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| close = ui.button(t!("common-close")).clicked());
            });
        });
        if closed || close || pick.is_some() || remove.is_some() {
            self.picker.open = false;
        }
        if let Some(g) = open.and_then(|k| self.games.get(k)) {
            crate::os::open(&g.dir);
        }
        if let Some(k) = remove {
            self.ask_remove(k, crate::screens::dialogs::Asker::Games);
        }
        if again {
            self.games_again();
        }
        if let Some(p) = pick {
            self.pick_game(p);
        }
    }

    /// The games as the window lists them: the official launcher's versions, then each launcher's games, the ones played
    /// last first.
    fn game_rows(&self) -> Vec<Row> {
        let mods = self.report.as_ref().filter(|r| !r.profile.plain()).map(|r| r.items.iter().filter(|it| it.kind == Kind::Mod).count());
        let main = crate::game::prefs::main_root();
        let work = |root: &Path, id: &str| {
            self.queue.work_of(root, id).map(|(part, n)| match part {
                Some(p) => (t!("games-working", pct = (p * 100.0).round() as u64, n = n), Some(p)),
                None => (t!("games-waiting", n = n), None),
            })
        };
        // What it is, how many mods (the one shown, if it has a loader for them), when played: put together by the
        // text, in its language's order.
        let about = |what: String, shown: bool, played: u64| {
            let played = if played > 0 { t!("games-played", ago = ago(crate::time::now().saturating_sub(played))) } else { t!("games-never") };
            match (what.is_empty(), mods.filter(|_| shown).map(|n| t!("games-mods", n = n))) {
                (true, None) => played,
                (true, Some(mods)) => t!("games-about-mods", mods = mods, played = played),
                (false, None) => t!("games-about-what", what = what, played = played),
                (false, Some(mods)) => t!("games-about-all", what = what, mods = mods, played = played),
            }
        };
        let official = t!("games-official");
        let mut rows: Vec<Row> = self
            .profiles
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (shown, played) = (self.game.is_none() && i == self.sel && !p.unconfirmed, self.picker.played.get(&p.id).copied().unwrap_or(0));
                // The version's name says its game and loader already.
                Row { pick: (None, i), group: official.clone(), name: p.label(), about: about(String::new(), shown, played), played, work: work(&main, &p.id), shown, letter: None, folder: false }
            })
            .collect();
        rows.extend(self.games.iter().enumerate().map(|(k, g)| {
            let shown = self.game == Some(k);
            // The official launcher's installation with a folder of its own: under the launcher, with a folder.
            let folder = g.profile.official();
            let letter = g.name.chars().next().filter(|_| !folder).map(|c| c.to_uppercase().to_string());
            let (group, what) = if folder { (official.clone(), t!("games-own", what = g.profile.label())) } else { (others::title(&g.profile.launcher).to_string(), g.profile.label()) };
            Row { pick: (Some(k), self.sel), group, name: g.name.clone(), about: about(what, shown, g.played), played: g.played, work: work(&g.dir, &g.profile.id), shown, letter, folder }
        }));
        // Each group in place, its games played last first (never played last).
        let first: Vec<String> = rows.iter().map(|r| r.group.clone()).fold(Vec::new(), |mut v, g| {
            if !v.contains(&g) {
                v.push(g);
            }
            v
        });
        rows.sort_by_key(|r| (first.iter().position(|g| *g == r.group), std::cmp::Reverse(r.played)));
        rows
    }

    /// «Убрать установку»: an installation with a game folder of its own taken away, asked first. It runs in the official
    /// launcher's folder (its history keeps it, «Вернуть» brings it back): out of the launcher's list, its whole game
    /// folder into Modivi's copies. `from`: Games, when its window is closed while it asks: «Отмена» opens it again.
    pub(crate) fn ask_remove(&mut self, k: usize, from: crate::screens::dialogs::Asker) {
        let Some(g) = self.games.get(k).filter(|g| g.profile.official() && !g.profile.install.is_empty()) else { return };
        let main = crate::game::prefs::main_root();
        let p = self.profiles.get(self.sel).cloned().unwrap_or_default();
        let name = p.label();
        let fix = crate::apply::Fix::Unmake { key: g.profile.install.clone(), dir: g.dir.clone() };
        self.ask.open = Some(crate::screens::dialogs::Confirm {
            title: t!("games-remove-title", name = &g.name),
            ok: t!("games-remove-ok"),
            notes: vec![t!("games-remove-launcher", name = &g.name), t!("games-remove-path", path = g.dir.display().to_string()), t!("games-remove-folder"), t!("games-remove-forever")],
            fixes: vec![fix],
            game: Some(crate::queue::Game { root: main, p, at: None, name }),
            played: crate::screens::beside::played(&g.dir),
            from,
            ..Default::default()
        });
    }

    /// Other launchers' games read again (they may have come, gone or moved to another version); the one shown stays.
    pub(crate) fn games_again(&mut self) {
        let dir = self.game.map(|k| self.games[k].dir.clone());
        self.games = crate::launcher::games(&crate::game::prefs::main_root());
        if let Some(dir) = dir {
            match self.games.iter().position(|g| g.dir == dir) {
                Some(k) => self.game = Some(k),
                None => return self.switch_game(None), // its launcher has it no more
            }
        }
        self.run(Vec::new());
    }
}

/// Whose game `p` is, as a heading says it: the official launcher's (also an installation of it with a folder of its own)
/// or another launcher's.
pub(crate) fn whose(p: &crate::game::model::Profile) -> String {
    if p.official() { t!("games-official") } else { others::title(&p.launcher).to_string() }
}

/// What was pressed on a game's row.
enum Act {
    Show,   // the row: show this game
    Open,   // its game folder, in the system's file window
    Remove, // «Убрать установку»
}

/// One game: its mark, name, what it is and when played, its work; on the right «Показать», or «показана». An
/// installation with a folder of its own has two buttons beside: its folder, and «Убрать установку».
fn row(ui: &mut egui::Ui, r: &Row) -> Option<Act> {
    if !r.folder {
        return card(ui, r).then_some(Act::Show);
    }
    let mut act = None;
    ui.horizontal(|ui| {
        // Two icon buttons of 32 points beside: the row keeps the same width whatever its words.
        let w = ui.available_width() - 2.0 * (32.0 + ui.spacing().item_spacing.x);
        ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(w);
            if card(ui, r) {
                act = Some(Act::Show);
            }
        });
        for (icon, tip, what) in [(Icon::Folder, t!("games-open-folder", game = &r.name), Act::Open), (Icon::Trash, t!("games-remove", game = &r.name), Act::Remove)] {
            let b = icon_button(ui, icon).tip(tip.as_str());
            name_for_reader(&b, || tip.clone());
            if b.clicked() {
                act = Some(what);
            }
        }
    });
    act
}

/// The row itself; true when picked.
fn card(ui: &mut egui::Ui, r: &Row) -> bool {
    let fill = if r.shown { GREEN.gamma_multiply(0.16) } else { ui.visuals().faint_bg_color };
    let framed = egui::Frame::new().fill(fill).corner_radius(10.0).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(vec2(36.0, 36.0), egui::Sense::hover());
            ui.painter().rect_filled(mark, 8.0, Color32::from_rgb(70, 110, 90));
            match &r.letter {
                Some(l) => {
                    ui.painter().text(mark.center(), egui::Align2::CENTER_CENTER, l, egui::TextStyle::Heading.resolve(ui.style()), Color32::WHITE);
                }
                None => icons::paint(ui.painter(), mark.shrink(8.0), if r.folder { Icon::Folder } else { Icon::Cube }, Color32::WHITE),
            }
            ui.vertical(|ui| {
                ui.add(egui::Label::new(RichText::new(&r.name).strong()).truncate());
                ui.add(egui::Label::new(RichText::new(&r.about).small().weak()).truncate());
                if let Some((words, part)) = &r.work {
                    ui.horizontal(|ui| {
                        icons::show(ui, if part.is_some() { Icon::Down } else { Icon::Clock }, 13.0, *BLUE);
                        ui.label(RichText::new(words).small().color(*BLUE));
                        if let Some(p) = part {
                            crate::screens::queue::bar(ui, 110.0, *p, ACCENT, words);
                        }
                    });
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if r.shown {
                    icons::show(ui, Icon::Check, 16.0, *GREEN);
                    ui.label(RichText::new(t!("games-shown")).color(*GREEN));
                } else {
                    // Looks like a button; the row is the one button (one stop for Tab and a screen reader).
                    let stroke = ui.visuals().widgets.inactive.bg_stroke;
                    egui::Frame::new().stroke(stroke).corner_radius(6.0).inner_margin(egui::Margin::symmetric(12, 5)).show(ui, |ui| ui.label(t!("games-show")));
                }
            });
        });
    });
    // Its own id: under the frame's, which is only hovered, egui takes the keyboard's focus off it with every frame.
    let whole = ui.interact(framed.response.rect, framed.response.id.with("row"), egui::Sense::click());
    if whole.hovered() || whole.has_focus() {
        ui.painter().rect_stroke(whole.rect, 10.0, ui.visuals().widgets.hovered.bg_stroke, egui::StrokeKind::Inside);
    }
    whole.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, if r.shown { t!("games-shown-named", game = &r.name) } else { t!("games-show-named", game = &r.name) }));
    whole.ctx.accesskit_node_builder(whole.id, |n| n.set_description(r.work.as_ref().map_or_else(|| r.about.clone(), |w| t!("games-about-work", about = &r.about, work = &w.0))));
    ui.add_space(4.0);
    whole.clicked() && !r.shown
}

#[cfg(test)]
mod tests {
    use crate::testkit::{Window, fabric_game, game_folder, read_in_order};
    use crate::game::model::Profile;

    /// The window is gone through with the keyboard: the focus stays on a game's row until Tab takes it further.
    #[test]
    fn the_games_are_reached_with_the_keyboard() {
        crate::i18n::set("ru");
        let root = game_folder("games-keyboard");
        let ctx = eframe::egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.play.probed = f64::MAX;
        app.profiles = vec![fabric_game(), Profile { id: "other".into(), ..fabric_game() }];
        app.picker.open = true;
        let mut w = Window::new(&ctx, 900.0, 560.0);
        w.settle(&mut app);
        assert!(ctx.memory(|m| m.focused()).is_some(), "the first row");
        read_in_order(&mut w, &mut app, &t!("common-close"));
        let _ = std::fs::remove_dir_all(root);
    }
}
