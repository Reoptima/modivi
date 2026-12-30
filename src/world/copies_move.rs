//! A newer game changes a world for good. Playing without a mod loses its things from the world.
//! Copy the worlds before the change so undo can bring them back. A failed copy stops the change.

use super::copies::{self, Save};
use super::copies_view::when;
use super::mods::{BLOCKS, World};
use crate::apply::Fix;
use crate::game::changes::{Batch, batch};
use crate::queue::Sort;
use crate::screens::dialogs::Confirm;
use crate::screens::home::{blocks, landscape};
use crate::ui::icons::{self, Icon};
use crate::ui::{ACCENT, BLUE, GREEN, ORANGE, ago, dialog, point, primary, size_text, tick, waiting};
use eframe::egui::{self, Color32, RichText, vec2};

/// How many worlds are shown before «Показать ещё».
const SHOWN: usize = 5;

enum Reason {
    Move { from: String, to: String },
    Removal { worlds: usize },
    RestoreMods { mods: usize },
}

/// The worlds in a question before a change or its undo.
pub(crate) struct Worlds {
    id: u64, // the question's: worlds read for an older one are dropped
    reason: Reason,
    back: bool, // it is undone
    read: Option<Vec<Row>>, // none: not read yet
    pub(crate) free: Option<u64>,
    all: bool, // all are shown, however many
}

struct Row {
    save: Save,
    on: bool,
}

impl Row {
    /// How much room it takes: its copy, or the world out of it.
    fn need(&self, back: bool) -> Option<u64> {
        if back { Some(self.save.copy.as_ref()?.inside.as_ref()?.unpacked) } else { self.save.here.size.as_ref().ok().copied() }
    }
}

/// The worlds of a question as they came from the disk.
pub struct Came {
    id: u64,
    saves: Vec<Save>,
    free: Option<u64>,
}

impl Worlds {
    pub(crate) fn removal(&self) -> bool {
        !matches!(self.reason, Reason::Move { .. })
    }

    /// What is done with the worlds ticked.
    pub(crate) fn fixes(self) -> Vec<Fix> {
        let fix = |s: Save| if self.back { Some(Fix::WorldBack { copy: s.copy?.path, world: s.world.name }) } else { Some(Fix::CopyWorld { world: s.world.name }) };
        self.read.into_iter().flatten().filter(|r| r.on).filter_map(|r| fix(r.save)).collect()
    }

    fn need(&self) -> u64 {
        self.read.iter().flatten().filter(|r| r.on).filter_map(|r| r.need(self.back)).sum()
    }

    /// How much room is lacking for the worlds ticked.
    fn lack(&self) -> Option<u64> {
        copies::lack(self.free, self.need())
    }

    /// There is no room for the worlds ticked: «yes» cannot be said.
    pub(crate) fn short(&self) -> bool {
        self.lack().is_some()
    }

    /// They are read: before that, it is not known what «yes» would copy.
    pub(crate) fn known(&self) -> bool {
        self.read.is_some()
    }
}

pub(crate) fn frame(color: Color32, strong: bool) -> egui::Frame {
    let line = egui::Stroke::new(1.0, color.gamma_multiply(if strong { 0.55 } else { 0.3 }));
    egui::Frame::new().fill(color.gamma_multiply(0.1)).stroke(line).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 12))
}

/// A world's own picture, or the one drawn for it, as on the first page.
pub(crate) fn face(ui: &mut egui::Ui, w: &World, side: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(side, side), egui::Sense::hover());
    if w.picture.len() == BLOCKS * BLOCKS { blocks(ui.painter(), r, &w.picture) } else { landscape(ui.painter(), r, &w.name) }
}

/// The box of worlds in the question. `warn`: what is to be known of some of them.
pub(crate) fn worlds_box(ui: &mut egui::Ui, w: &mut Worlds, warn: &[String]) {
    let gone = w.read.as_ref().is_some_and(Vec::is_empty);
    if gone && (w.back || warn.is_empty()) {
        return; // nothing to say of the worlds
    }
    let short = w.short();
    let color: Color32 = if short || !warn.is_empty() { *ORANGE } else { *BLUE };
    frame(color, color == *ORANGE).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Map, 20.0, color);
            let title = match (&w.reason, w.back) {
                (_, true) => t!("copies_move-back-title"),
                (Reason::Removal { worlds: 1 }, _) => t!("copies_move-one"),
                _ => t!("copies_move-title"),
            };
            ui.label(RichText::new(title).strong().color(color));
        });
        let about = match (&w.reason, w.back) {
            (Reason::Move { to, .. }, true) => t!("copies_move-back-about", mc = to),
            (Reason::Move { from, to }, false) => t!("copies_move-about", mc = to, from = from),
            (Reason::Removal { worlds }, _) => t!("copies_move-mod-about", n = *worlds),
            (Reason::RestoreMods { mods }, _) => t!("copies_move-mod-back", n = *mods),
        };
        ui.add(egui::Label::new(about).wrap());
        for line in warn {
            ui.add(egui::Label::new(line).wrap());
        }
        ui.add_space(2.0);
        let (back, all) = (w.back, w.all);
        let Some(rows) = &mut w.read else {
            return waiting(ui, &t!("copies_move-reading"));
        };
        let n = rows.len();
        if n > SHOWN {
            ui.horizontal(|ui| {
                for (label, on) in [(t!("windows-tick-all"), true), (t!("windows-untick-all"), false)] {
                    if crate::ui::small_button(ui, label).clicked() {
                        rows.iter_mut().filter(|r| r.need(back).is_some()).for_each(|r| r.on = on);
                    }
                }
            });
        }
        for r in rows.iter_mut().take(if all { n } else { SHOWN }) {
            row(ui, r, back);
        }
        if n > SHOWN && !all && crate::ui::small_button(ui, t!("copies_move-more", n = n - SHOWN)).clicked() {
            w.all = true;
        }
        let need = w.need();
        if let Some(free) = w.free.filter(|_| need > 0) {
            ui.separator();
            ui.horizontal(|ui| {
                icons::show(ui, if short { Icon::Alert } else { Icon::Disk }, 16.0, color);
                let (need, free) = (size_text(need), size_text(free));
                let line = RichText::new(if back {
                    t!("copies_view-ask-room", need = need, free = free)
                } else if w.removal() && w.read.iter().flatten().filter(|r| r.on).count() == 1 {
                    t!("copies_move-one-room", need = need, free = free)
                } else {
                    t!("copies_move-room", need = need, free = free)
                });
                ui.add(egui::Label::new(if short { line.color(color) } else { line.weak() }).wrap());
            });
        }
    });
    ui.add_space(4.0);
    if w.back && w.read.iter().flatten().any(|r| r.on) {
        point(ui, *ORANGE, if w.removal() { t!("copies_move-mod-lost") } else { t!("copies_move-back-lost") });
        point(ui, *GREEN, t!("copies_move-back-kept"));
        ui.add_space(4.0);
    }
}

fn row(ui: &mut egui::Ui, r: &mut Row, back: bool) {
    let (need, s) = (r.need(back), &r.save);
    let now = crate::time::now();
    ui.horizontal(|ui| {
        ui.set_min_height(40.0);
        let right = match (&s.copy, need) {
            (Some(c), _) if back => t!("copies_move-of", when = when(c.time, c.time).2),
            (_, Some(size)) => size_text(size),
            _ => String::new(),
        };
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                let t = ui.add_enabled_ui(need.is_some(), |ui| tick(ui, &mut r.on, "")).inner;
                t.ctx.accesskit_node_builder(t.id, |n| n.set_label(s.world.shown()));
                face(ui, &s.world, 36.0);
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add_space(1.0);
                    ui.add(egui::Label::new(RichText::new(s.world.shown()).strong()).truncate());
                    let played = if back {
                        let (days, time, day) = when(s.here.time, now as i64 + crate::os::local_offset(now));
                        t!("copies_view-ask-played", days = days, time = time, when = day)
                    } else {
                        t!("pages-home-played", when = ago(now.saturating_sub(s.world.played)))
                    };
                    let small = |ui: &mut egui::Ui, text: String, color: Color32| ui.add(egui::Label::new(RichText::new(text).small().color(color)).wrap());
                    let weak = ui.visuals().weak_text_color();
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        small(ui, played, weak);
                        if let Some(c) = s.copy.as_ref().filter(|_| !back) {
                            icons::show(ui, Icon::Check, 12.0, *GREEN);
                            let made = now as i64 + crate::os::local_offset(now) - c.time;
                            small(ui, t!("copies_move-there", when = ago(made.max(0) as u64)), *GREEN);
                        }
                    });
                    if let Err(e) = &s.here.size && !back {
                        small(ui, t!("copies_view-make-cannot", error = crate::fault::told(e)), *ORANGE);
                    }
                });
            },
            |ui| {
                ui.label(RichText::new(right).weak());
            },
        );
    });
}

/// By the buttons of the question, when there is no room for the worlds ticked. True: «Место на диске» was pressed.
pub(crate) fn short_line(ui: &mut egui::Ui, w: &Worlds) -> bool {
    let Some(lack) = w.lack() else { return false };
    let mut space = false;
    ui.horizontal_wrapped(|ui| {
        icons::show(ui, Icon::Alert, 18.0, *ORANGE);
        let lack = size_text(lack);
        ui.label(RichText::new(if w.back { t!("copies_move-back-short", lack = lack) } else { t!("copies_move-short", lack = lack) }).color(*ORANGE));
        space = crate::ui::small_button(ui, (icons::atom(Icon::Disk, 14.0), t!("world-tab-space"))).clicked();
    });
    space
}

/// A change stopped by a failed copy. Only a move has a target version.
pub(crate) struct NotMoved {
    task: u64,
    mc: Option<String>,
    mods: usize,
    world: World,
    why: String,
    ready: Vec<String>, // the worlds whose copies are made
}

/// Said when several entries are undone at once: worlds come back from their copies only with a move undone alone.
pub(crate) fn alone(chosen: &[&Batch]) -> Option<String> {
    if chosen.len() > 1 && chosen.iter().any(|b| !b.removal.is_empty()) {
        return Some(t!("copies_move-mod-alone"));
    }
    let moved = chosen.iter().filter_map(|b| b.moved.as_ref()).find(|m| !m.copies.is_empty()).filter(|_| chosen.len() > 1)?;
    Some(t!("copies_move-back-alone", mc = &moved.to))
}

/// One of the worlds copied before that change was played since.
pub(crate) fn played_since(root: &std::path::Path, b: &Batch) -> bool {
    b.removal.iter().any(|(name, _)| crate::time::mtime(&root.join("saves").join(name).join("level.dat")) > b.time)
}

impl crate::App {
    /// The worlds of the game shown for the question before it moves to version `mc`; none when it has none. They are
    /// read in the background: how big each is takes a walk through its files.
    pub(crate) fn worlds_to_copy(&mut self, mc: &str) -> Option<Worlds> {
        let r = self.report.as_ref().filter(|r| !r.worlds.is_empty())?;
        let (from, root) = (r.profile.mc.clone(), self.root.clone());
        let id = self.read_worlds(move || copies::before_move(&root));
        Some(Worlds { id, reason: Reason::Move { from, to: mc.to_string() }, back: false, read: None, free: None, all: false })
    }

    /// Only worlds that would lose something need a copy.
    pub(crate) fn removal_worlds(&mut self, worlds: Vec<World>) -> Option<Worlds> {
        if worlds.is_empty() { return None; }
        let (root, reason) = (self.root.clone(), Reason::Removal { worlds: worlds.len() });
        let id = self.read_worlds(move || copies::before_change(&root, worlds));
        Some(Worlds { id, reason, back: false, read: None, free: None, all: false })
    }

    fn read_worlds(&mut self, read: impl FnOnce() -> Vec<Save> + Send + 'static) -> u64 {
        self.ask.seq += 1;
        let (id, root) = (self.ask.seq, self.root.clone());
        self.spawn(move || crate::Msg::MoveWorlds(Came { id, saves: read(), free: crate::os::free_space(&root) }));
        id
    }

    pub(crate) fn move_worlds_came(&mut self, came: Came) {
        let Some(w) = self.ask.open.as_mut().and_then(|c| c.worlds.as_mut()).filter(|w| w.id == came.id) else { return };
        // A world whose copy holds it as it is now needs no other one.
        let back = w.back;
        let row = |save: Save| Row { on: back || save.copy.is_none() && save.here.size.is_ok(), save };
        (w.read, w.free) = (Some(came.saves.into_iter().map(row).collect()), came.free);
    }

    /// The worlds the undo asked about cannot put back, as their copies are deleted.
    pub(crate) fn move_lost_came(&mut self, id: u64, worlds: Vec<String>) {
        let Some(c) = self.ask.open.as_mut().filter(|c| c.worlds.as_ref().is_some_and(|w| w.id == id)) else { return };
        let removal = c.worlds.as_ref().is_some_and(Worlds::removal);
        c.warn.extend(worlds.into_iter().map(|w| if removal { t!("copies_move-mod-gone", world = w) } else { t!("copies_move-back-gone", world = w) }));
    }

    /// Asks about an undo (`fixes`) in the folder of the game shown (`game`: where it goes; none: the one shown) that
    /// takes the game back to the version before a move, offering the worlds too. False: it does not.
    pub(crate) fn moved_back(&mut self, game: Option<&crate::queue::Game>, fixes: &[Fix]) -> bool {
        if game.is_none_or(|g| g.at.is_none()) && let Some(b) = fixes.iter().find_map(|f| if let Fix::Restore(p) = f { batch(p) } else { None }) {
            let root = game.map_or_else(|| self.root.clone(), |g| g.root.clone());
            if self.beside_back(&root, &b, fixes) {
                return true;
            }
        }
        // Not by the version: the move itself changed the one shown.
        if game.is_some_and(|g| g.at.is_some() || g.root != self.root) {
            return false;
        }
        // A toast can undo a removal directly until a world has been played again.
        let saved = |f: &Fix| {
            let Fix::Restore(p) = f else { return None };
            batch(p).filter(|b| b.moved.is_some() || played_since(&self.root, b) || !self.undo_losses(&[b]).0.is_empty())
        };
        let Some(b) = fixes.iter().find_map(saved) else { return false };
        if b.moved.is_some() {
            self.undo_move_question(&b, fixes.to_vec());
        } else {
            self.undo_question(b, None);
            if let Some(c) = &mut self.ask.open { c.fixes = fixes.to_vec(); }
        }
        true
    }

    /// Offer played worlds from their recorded copies and explain any missing ones.
    pub(crate) fn undo_worlds(&mut self, b: &Batch) -> Worlds {
        let reason = match &b.moved {
            Some(m) => Reason::Move { from: m.from.clone(), to: m.to.clone() },
            None => Reason::RestoreMods {
                mods: b.steps.iter().filter(|s| s.dir == crate::Kind::Mod.dir() && s.old.is_some() && s.new.is_none()).count(),
            },
        };
        let (root, of) = (self.root.clone(), b.clone());
        let id = self.read_worlds(move || copies::after_move(&root, &of));
        let (root, of) = (self.root.clone(), b.clone());
        self.spawn(move || crate::Msg::MoveLost(id, crate::world::copies_all::lost(&root, &of)));
        Worlds { id, reason, back: true, read: None, free: None, all: true }
    }

    /// The same for one entry of «Что менял Modivi».
    pub(crate) fn undo_move_question(&mut self, b: &Batch, fixes: Vec<Fix>) {
        let Some(m) = &b.moved else { return };
        let now = crate::time::now();
        let wall = |t: u64| t as i64 + crate::os::local_offset(t);
        let (days, time, day) = when(wall(b.time), wall(now));
        self.ask.open = Some(Confirm {
            title: t!("copies_move-undo", mc = &m.to),
            ok: t!("windows-undo"),
            notes: vec![t!("copies_move-undo-as", days = days, time = time, when = day)],
            warn: self.undo_warnings(&[b]),
            files: b.steps.iter().map(crate::screens::history::step_text).collect(),
            fixes,
            worlds: Some(self.undo_worlds(b)),
            ..Default::default()
        });
    }

    /// A failed copy gets its own window instead of a toast.
    pub(crate) fn move_not_started(&mut self, id: u64) -> bool {
        let Some(t) = self.queue.get(id) else { return false };
        let mc = t.fixes.iter().find_map(|f| if let Fix::Loader { mc, .. } = f { Some(mc.clone()) } else { None });
        let mods = t.fixes.iter().filter(|f| match f {
            Fix::Backup(path) => path.parent().is_some_and(|p| p.ends_with(crate::Kind::Mod.dir())),
            Fix::Toggle { kind: crate::Kind::Mod, on: false, .. } | Fix::Restore(_) => true,
            _ => false,
        }).count();
        if mc.is_none() && mods == 0 {
            return false;
        }
        let Some(world) = t.done.iter().find_map(|(f, ok)| if let Fix::CopyWorld { world } = f && !ok { Some(world.clone()) } else { None }) else { return false };
        let copies = || t.files.iter().filter(|f| f.sort == Sort::Copy);
        let file = copies().find(|f| f.file == world);
        let why = file.and_then(|f| f.why.as_ref());
        if mc.is_none() && why.is_none() { return false; } // stopped, or the journal failed before copying
        let why = why.map_or("", |w| w.0.as_str());
        let mut first = why.chars();
        let not = NotMoved {
            task: id,
            mc,
            mods,
            why: first.next().map_or(String::new(), |c| c.to_uppercase().chain(first).collect()), // it is its own sentence here
            ready: copies().filter(|f| f.whole()).map(|f| t!("common-quote", text = &f.name)).collect(),
            world: World { title: file.map(|f| f.name.clone()).unwrap_or_default(), name: world, ..Default::default() },
        };
        self.ask.not_moved = Some(NotMoved { world: self.report.iter().flat_map(|r| &r.worlds).find(|w| w.name == not.world.name).cloned().unwrap_or(not.world), ..not });
        true
    }

    /// «Переход не начат», until it is answered: tried again (the copies made stay), or left.
    pub(crate) fn not_moved_window(&mut self, ctx: &egui::Context) {
        let Some(n) = &self.ask.not_moved else { return };
        let id = n.task;
        match self.queue.tasks.iter().find(|t| t.id == id) {
            Some(t) if t.state == crate::queue::State::Done => {}
            Some(_) => return, // its game is still being read again
            None => return self.ask.not_moved = None,
        }
        let mut again = None;
        let title = match &n.mc {
            Some(mc) => t!("copies_move-not", mc = mc),
            None => t!("copies_move-mod-not", n = n.mods),
        };
        let closed = dialog(ctx, "not-moved", 600.0, Some((Icon::Alert, *ORANGE)), &title, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                face(ui, &n.world, 40.0);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(egui::Label::new(RichText::new(t!("copies_move-not-copied", world = n.world.shown())).strong()).wrap());
                    ui.add(egui::Label::new(RichText::new(&n.why).weak()).wrap());
                });
            });
            ui.add_space(8.0);
            point(ui, *GREEN, t!("copies_move-not-changed"));
            if !n.ready.is_empty() {
                point(ui, *GREEN, t!("copies_move-not-ready", n = n.ready.len(), names = n.ready.join(&t!("common-list-sep"))));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if primary(ui, true, &t!("copies_move-not-again"), ACCENT).clicked() {
                    again = Some(true);
                }
                let leave = ui.button(if n.mc.is_some() { t!("copies_move-not-leave") } else { t!("copies_move-mod-leave") });
                if n.mc.is_none() { crate::ui::focus_first(ui, &leave); }
                if leave.clicked() {
                    again = Some(false);
                }
            });
        });
        let Some(again) = again.or(closed.then_some(false)) else { return };
        self.ask.not_moved = None;
        if again {
            self.queue.retry(id);
            self.queue_forget();
            self.next_task();
        } else {
            self.queue.drop_ended(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::App;
    use crate::game::changes::{self, Move};
    use crate::game::model::Report;
    use crate::queue::{Event, State};
    use crate::testkit::{Window, fabric_game, game_folder, node, world};
    use eframe::egui::accesskit::TreeUpdate;
    use std::path::Path;

    /// A game with these worlds, its queue on pause: what is asked for waits there.
    fn app(root: &Path, worlds: Vec<World>) -> (App, Window) {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.to_path_buf());
        let p = fabric_game();
        (app.profiles, app.sel) = (vec![p.clone()], 0);
        app.report = Some(Report { profile: p, worlds, online: Some(String::new()), ..Default::default() });
        app.queue.pause();
        (app, Window::new(&ctx, 1100.0, 1000.0))
    }

    fn read(app: &App) -> bool {
        app.ask.open.as_ref().and_then(|c| c.worlds.as_ref()).is_some_and(Worlds::known)
    }

    /// Frames until the worlds of the question are read.
    fn wait(app: &mut App, win: &mut Window) -> TreeUpdate {
        for _ in 0..6000 {
            win.draw(app);
            if read(app) {
                return win.settle(app);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the worlds were not read");
    }

    fn off(t: &TreeUpdate, name: &str) -> bool {
        node(t, name).unwrap_or_else(|| panic!("no «{name}»")).is_disabled()
    }

    /// Whether the question has a tick for this world, and its state (the page behind names the worlds too).
    fn tick_of(t: &TreeUpdate, world: &str) -> Option<bool> {
        use eframe::egui::accesskit::{Role, Toggled};
        t.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(world)).map(|(_, n)| n.toggled() == Some(Toggled::True))
    }

    fn with_mods(root: &Path) -> (App, Window) {
        let now = crate::time::now();
        let mut worlds = ["Island", "Lake", "Other"].map(|w| world(root, w, "26.3", now - 60, 100));
        worlds[0].mods = vec!["mill".into(), "boats".into()];
        worlds[1].mods = vec!["boats".into()];
        let (mut app, win) = app(root, worlds.to_vec());
        std::fs::create_dir_all(root.join("mods")).unwrap();
        for id in ["mill", "boats", "light", "sound"] {
            let path = root.join("mods").join(format!("{id}.jar"));
            std::fs::write(&path, id).unwrap();
            app.report.as_mut().unwrap().items.push(crate::testkit::fabric_mod(path.to_str().unwrap(), id, "1", &[], &[]));
        }
        (app, win)
    }

    #[test]
    fn only_worlds_of_the_leaving_mods() {
        let _offline = crate::testkit::answers(|_, _| None);
        let root = game_folder("removal-asked");
        let (mut app, mut win) = with_mods(&root);
        let remove = |id: &str| Fix::Backup(root.join("mods").join(format!("{id}.jar")));
        app.request(vec![remove("light"), remove("sound")]);
        assert!(app.ask.open.take().unwrap().worlds.is_none());
        app.request(vec![remove("mill")]);
        let t = wait(&mut app, &mut win);
        assert!(node(&t, &t!("copies_move-one")).is_some());
        assert_eq!(["Island", "Lake", "Other"].map(|w| tick_of(&t, w)), [Some(true), None, None]);
        app.ask.open = None;
        copies::keep(&root, &Default::default(), "Island", &()).unwrap();
        app.request(vec![remove("mill"), remove("boats")]);
        let t = wait(&mut app, &mut win);
        assert_eq!(["Island", "Lake", "Other"].map(|w| tick_of(&t, w)), [Some(false), Some(true), None]);
        let ws = app.ask.open.as_mut().unwrap().worlds.as_mut().unwrap();
        assert_eq!(ws.read.as_ref().unwrap().len(), 2);
        ws.free = Some(0);
        assert!(off(&win.settle(&mut app), &t!("main-remove-files.ok")));
        app.ask.open = None;
        let disable = |id: &str| Fix::Toggle { kind: crate::Kind::Mod, path: root.join("mods").join(format!("{id}.jar")), on: false };
        app.request(vec![disable("mill"), disable("boats")]);
        let t = wait(&mut app, &mut win);
        assert_eq!(tick_of(&t, "Lake"), Some(true));
        app.ask.open.as_mut().unwrap().worlds.as_mut().unwrap().read.as_mut().unwrap().iter_mut().for_each(|r| r.on = false);
        win.press(&mut app, &t!("main-off-files.ok"));
        assert_eq!(app.queue.tasks[0].fixes, [disable("mill"), disable("boats")]);
    }

    #[test]
    fn removing_and_restoring_with_worlds() {
        use crate::apply::{Job, Shared, run};
        let _offline = crate::testkit::answers(|_, _| None);
        let root = game_folder("removal-undo");
        let (mut app, mut win) = with_mods(&root);
        let jar = root.join("mods/boats.jar");
        for w in ["Island", "Other"] {
            copies::keep(&root, &Default::default(), w, &()).unwrap();
        }
        app.request(vec![Fix::Backup(jar.clone())]);
        wait(&mut app, &mut win);
        win.press(&mut app, &t!("main-remove-files.ok"));
        let task = &app.queue.tasks[0];
        let job = Job { root: root.clone(), p: fabric_game(), stamp: "remove".into(), what: changes::What::Change, fixes: task.fixes.clone() };
        assert_eq!(job.fixes, [Fix::Backup(jar.clone()), Fix::CopyWorld { world: "Lake".into() }]);
        let logged = std::sync::Mutex::new(Vec::new());
        let ran = run(&job, &Shared::default(), &|f, r| {
            r.unwrap();
            if crate::report_success(f, &job.fixes) { logged.lock().unwrap().push(f.clone()); }
        });
        assert_eq!(logged.into_inner().unwrap(), [Fix::Backup(jar.clone())]);
        assert!(crate::report_success(&job.fixes[1], &job.fixes[1..]));
        assert!(ran.changed && !jar.exists());
        let dir = changes::backup_dir(&root).join("remove");
        assert!(batch(&dir).unwrap().removal.is_empty(), "older journal");
        copies::record_removal(&root, &dir, task.removal.clone(), &job.fixes);
        let b = batch(&dir).unwrap();
        assert_eq!(b.removal.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["Island", "Lake"]);
        assert!(copies::after_move(&root, &b).is_empty());
        app.queue.remove(task.id);
        app.queue.pause();
        let restore = Fix::Restore(dir);
        app.undo_in(None, vec![restore.clone()]);
        assert!(app.ask.open.is_none());
        assert_eq!(app.queue.tasks[0].fixes, std::slice::from_ref(&restore));
        app.queue.remove(app.queue.tasks[0].id);
        app.queue.pause();
        world(&root, "Lake", "26.3", b.time + 60, 200);
        app.undo_in(None, vec![restore]);
        assert!(app.ask.open.is_some());
        let t = wait(&mut app, &mut win);
        assert!(node(&t, &t!("copies_move-mod-back", n = 1)).is_some());
        assert_eq!(["Island", "Lake", "Other"].map(|w| tick_of(&t, w)), [None, Some(true), None]);
        win.press(&mut app, &t!("windows-undo"));
        let undo = Job { stamp: "undo".into(), what: changes::What::Undo, fixes: app.queue.tasks[0].fixes.clone(), ..job };
        assert!(matches!(&undo.fixes[..], [Fix::Restore(_), Fix::WorldBack { world, .. }] if world == "Lake"));
        let ran = run(&undo, &Shared::default(), &|f, r| {
            r.unwrap();
            if matches!(f, Fix::Restore(_)) {
                assert!(jar.is_file());
                assert_eq!(std::fs::metadata(root.join("saves/Lake/region/r.0.0.mca")).unwrap().len(), 200);
            }
        });
        assert_eq!(ran.failed, 0);
        assert_eq!(std::fs::metadata(root.join("saves/Lake/region/r.0.0.mca")).unwrap().len(), 100);
    }

    #[test]
    fn failed_copy_keeps_the_mod() {
        use crate::apply::{Job, Shared, run};
        let _offline = crate::testkit::answers(|_, _| None);
        let root = game_folder("removal-failed");
        let (mut app, mut win) = with_mods(&root);
        let jar = root.join("mods/mill.jar");
        app.request(vec![Fix::Backup(jar.clone())]);
        wait(&mut app, &mut win);
        win.press(&mut app, &t!("main-remove-files.ok"));
        let task = &mut app.queue.tasks[0];
        task.state = State::Runs;
        let id = task.id;
        let job = Job { root: root.clone(), p: fabric_game(), stamp: "failed".into(), what: changes::What::Change, fixes: task.fixes.clone() };
        std::fs::write(root.join("backups"), b"blocked").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let shared = Shared::default().watched(app.queue.watcher(id, move |e| tx.send(e).unwrap(), || false));
        let ran = run(&job, &shared, &|_, _| {});
        assert_eq!(ran.held, [Fix::Backup(jar.clone())]);
        assert!(!ran.changed && jar.is_file());
        for e in rx.try_iter() { app.queue.on(e); }
        for f in job.fixes.into_iter().rev() { app.queue.on(Event::Tried(id, Box::new(f), false)); }
        app.queue.on(Event::Applied(id, crate::queue::Applied { failed: ran.failed, ..Default::default() }));
        app.task_applied(id, None, ran.failed, Vec::new(), 0);
        app.queue.on(Event::Checked(id));
        let t = win.settle(&mut app);
        assert!(!app.ask.not_moved.as_ref().unwrap().why.is_empty());
        for text in [t!("copies_move-mod-not", n = 1), t!("copies_move-not-copied", world = "Island"), t!("copies_move-mod-leave")] {
            assert!(node(&t, &text).is_some(), "{text}");
        }
    }

    /// The question before a move: the worlds with ticks, one with a fresh copy without; none of them is waited for once
    /// there is no room, and «yes» can be said again when the big one is not ticked.
    #[test]
    fn asked_before_a_move() {
        let root = game_folder("move-asked");
        let now = crate::time::now();
        let worlds = (0..7).map(|i| world(&root, &format!("w{i}"), "26.3", now - 100 * i, 1000 + i as usize)).collect();
        copies::keep(&root, &Default::default(), "w1", &()).unwrap();
        let (mut app, mut win) = app(&root, worlds);
        let worlds = app.worlds_to_copy("26.4");
        app.ask.open = Some(Confirm { title: "?".into(), ok: "да".into(), fixes: vec![Fix::Backup("a".into())], worlds, ..Default::default() });
        let early = read(&app);
        assert!(off(&win.draw(&mut app), "да") || early || read(&app), "not before it is known what is copied");
        let t = wait(&mut app, &mut win);
        assert!(!off(&t, "да") && node(&t, &t!("copies_move-title")).is_some());
        assert_eq!(["w0", "w1", "w4", "w5"].map(|w| tick_of(&t, w)), [Some(true), Some(false), Some(true), None], "the first five");
        win.press(&mut app, &t!("copies_move-more", n = 2));
        assert_eq!(tick_of(&win.settle(&mut app), "w6"), Some(true));
        let ws = app.ask.open.as_mut().unwrap().worlds.as_mut().unwrap();
        ws.free = Some(ws.need() - 1);
        assert_eq!(ws.lack(), Some(1));
        let t = win.settle(&mut app);
        assert!(off(&t, "да") && node(&t, &t!("copies_move-short", lack = size_text(1))).is_some());
        app.ask.open.as_mut().unwrap().worlds.as_mut().unwrap().read.as_mut().unwrap()[6].on = false;
        assert!(!off(&win.settle(&mut app), "да"));
        win.press(&mut app, "да");
        let copied: Vec<_> = app.queue.tasks[0].fixes.iter().filter_map(|f| if let Fix::CopyWorld { world } = f { Some(world.as_str()) } else { None }).collect();
        assert_eq!(copied, ["w0", "w2", "w3", "w4", "w5"], "not the one with a copy, not the one unticked");
        // An answer for a question closed since goes nowhere.
        app.move_worlds_came(Came { id: 0, saves: Vec::new(), free: None });
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An undo of what brought a mod whose things are in worlds since, or a newer version of one: these worlds are named
    /// and copied first; alone or among several.
    #[test]
    fn an_undo_that_takes_things_out_of_worlds() {
        let _offline = crate::testkit::answers(|_, _| None);
        let root = game_folder("undo-loses");
        let (mut app, mut win) = with_mods(&root);
        let step = |old: Option<&str>, new: &str| changes::Undo { dir: "mods".into(), old: old.map(Into::into), new: Some(new.into()), ..Default::default() };
        for (stamp, steps) in [("came", vec![step(None, "mill.jar")]), ("updated", vec![step(Some("boats-0.9.jar"), "boats.jar")]), ("plain", vec![step(None, "light.jar")])] {
            changes::write_journal(&root, stamp, &steps);
        }
        let undo = |stamp: &str| Fix::Restore(changes::backup_dir(&root).join(stamp));
        let has = |t: &TreeUpdate, text: &str| t.nodes.iter().any(|(_, n)| [n.label(), n.value()].iter().flatten().any(|x| x.contains(text)));
        // Nothing in the worlds, or a newer version nobody played with: undone as before.
        for stamp in ["plain", "updated"] {
            app.undo_in(None, vec![undo(stamp)]);
            assert!(app.ask.open.is_none(), "{stamp}");
            app.queue.remove(app.queue.tasks[0].id);
            app.queue.pause();
        }
        app.undo_in(None, vec![undo("came")]);
        let t = wait(&mut app, &mut win);
        assert!(has(&t, &t!("main-worlds-risk", name = "mill", place = crate::world::mods::place(&["Island".into()]))));
        assert_eq!(["Island", "Lake"].map(|w| tick_of(&t, w)), [Some(true), None]);
        win.press(&mut app, &t!("windows-undo"));
        assert!(matches!(&app.queue.tasks[0].fixes[..], [Fix::Restore(_), Fix::CopyWorld { world }] if world == "Island"));
        app.queue.remove(app.queue.tasks[0].id);
        app.queue.pause();
        // Played with the newer version since.
        for w in &mut app.report.as_mut().unwrap().worlds {
            w.played = crate::time::now() + 60;
        }
        app.undo_in(None, vec![undo("updated")]);
        let t = wait(&mut app, &mut win);
        assert!(has(&t, &t!("worlds-older", name = "boats", place = crate::world::mods::place(&["Island".into(), "Lake".into()]))));
        app.ask.open = None;
        let b: Vec<Batch> = ["came", "updated"].iter().map(|s| batch(&changes::backup_dir(&root).join(s)).unwrap()).collect();
        let said = app.undo_warnings(&b.iter().collect::<Vec<_>>());
        assert!(matches!(&said[..], [all] if all.lines().count() == 2), "in one warning: {said:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A copy that did not go: its window instead of the usual message. Tried again, the copies made are not made twice;
    /// left, the task is gone.
    #[test]
    fn a_move_not_started() {
        let root = game_folder("move-not-started");
        let worlds = ["Остров", "Домик у озера"].map(|n| world(&root, n, "26.3", 5, 10)).to_vec();
        let (mut app, mut win) = app(&root, worlds);
        let copy = |w: &str| Fix::CopyWorld { world: w.into() };
        let loader = Fix::Loader { version: "0.21".into(), mc: "26.4".into() };
        for again in [true, false] {
            let game = crate::queue::Game { root: root.clone(), p: fabric_game(), at: None, name: "x".into() };
            let id = app.queue.push("move".into(), game, vec![loader.clone(), copy("Остров"), copy("Домик у озера")], (Vec::new(), false));
            app.queue.get(id).unwrap().state = State::Runs;
            app.queue.on(Event::Coming(id, vec![("Остров".into(), "Остров".into(), 9, 9), ("Домик у озера".into(), "Домик у озера".into(), 1, 9)]));
            app.queue.on(Event::Failed(id, "Домик у озера".into(), "Домик у озера".into(), "файл занят.".into(), crate::apply::Help::Retry));
            for (f, ok) in [(copy("Остров"), true), (copy("Домик у озера"), false), (loader.clone(), false)] {
                app.queue.on(Event::Tried(id, Box::new(f), ok));
            }
            app.queue.on(Event::Applied(id, crate::queue::Applied { failed: 2, ..Default::default() }));
            app.task_applied(id, None, 2, Vec::new(), 0);
            let title = t!("copies_move-not", mc = "26.4");
            assert!(node(&win.settle(&mut app), &title).is_none(), "its game is still being read");
            app.queue.on(Event::Checked(id));
            let t = win.settle(&mut app);
            for text in [title.as_str(), &t!("copies_move-not-copied", world = "Домик у озера"), "Файл занят.", &t!("copies_move-not-ready", n = 1, names = "«Остров»")] {
                assert!(node(&t, text).is_some(), "{text}");
            }
            assert!(app.toast.now.is_none(), "said once");
            // The pause ended with the only task: tried again, it would really start, up to asking the internet.
            app.queue.pause();
            win.press(&mut app, &if again { t!("copies_move-not-again") } else { t!("copies_move-not-leave") });
            assert!(app.ask.not_moved.is_none());
            let left = app.queue.tasks.iter().find(|t| t.id == id).map(|t| t.fixes.clone());
            assert_eq!(left, again.then(|| vec![loader.clone(), copy("Домик у озера")]));
            app.queue.remove(id);
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The undo of a move, from the history or a message: the worlds opened since go with it, but only from the copies
    /// that held them as they were; an undo of anything else asks as before.
    #[test]
    fn asked_before_a_move_is_undone() {
        let root = game_folder("move-undone");
        let now = crate::time::now();
        let worlds = vec![world(&root, "Остров", "26.3", now - 50, 10), world(&root, "Проба", "26.3", now - 60, 10)];
        for w in ["Остров", "Проба"] {
            copies::keep(&root, &Default::default(), w, &()).unwrap();
        }
        let of = Move { from: "26.3".into(), to: "26.4".into(), copies: copies::as_now(&root) };
        for stamp in ["move", "other"] {
            let step = changes::write(&root, &root.join(format!("{stamp}.txt")), "new", stamp).unwrap();
            changes::write_journal(&root, stamp, &[step]);
        }
        let dir = changes::backup_dir(&root);
        changes::add_move(&dir.join("move"), &of);
        let level = root.join("saves/Остров/level.dat");
        world(&root, "Остров", "26.4", now, 10);
        std::fs::File::options().write(true).open(&level).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(60)).unwrap();
        let (mut app, mut win) = app(&root, worlds);
        assert!(!app.moved_back(None, &[Fix::Restore(dir.join("other"))]) && app.ask.open.is_none());
        let undo = Fix::Restore(dir.join("move"));
        // Its copy deleted since: the game goes back all the same, and it is said that the world does not.
        let (copy, aside) = (root.join(&of.copies.iter().find(|c| c.0 == "Остров").unwrap().1), root.join("aside.zip"));
        std::fs::rename(&copy, &aside).unwrap();
        let gone = t!("copies_move-back-gone", world = "Остров");
        app.undo_in(None, vec![undo.clone()]);
        // Two threads read for it, in any order: what is lost, and the worlds, without which there is no «yes».
        let t = win.until(&mut app, 60.0, |t| node(t, &gone).is_some() && !off(t, &t!("windows-undo")));
        assert!(node(&t, &gone).is_some() && !off(&t, &t!("windows-undo")));
        app.ask.open = None;
        std::fs::rename(&aside, &copy).unwrap();
        app.undo_in(None, vec![Fix::Restore(dir.join("other")), undo.clone()]);
        let t = wait(&mut app, &mut win);
        assert!(node(&t, &gone).is_none());
        for text in [t!("copies_move-undo", mc = "26.4"), t!("copies_move-back-title"), t!("copies_move-back-lost")] {
            assert!(node(&t, &text).is_some(), "{text}");
        }
        assert_eq!((tick_of(&t, "Остров"), tick_of(&t, "Проба")), (Some(true), None), "only the one opened in the new version");
        win.press(&mut app, &t!("windows-undo"));
        let fixes = &app.queue.tasks[0].fixes;
        assert!(matches!(&fixes[..], [Fix::Restore(_), Fix::Restore(b), Fix::WorldBack { world, copy }] if *b == dir.join("move") && world == "Остров" && copy.starts_with(root.join("backups"))), "{fixes:?}");
        assert_eq!(app.queue.tasks[0].title.text(), t!("main-task-undo"));
        // Several entries at once: said that the worlds stay.
        let (a, b) = (changes::batch(&dir.join("move")).unwrap(), changes::batch(&dir.join("other")).unwrap());
        assert_eq!(alone(&[&a, &b]), Some(t!("copies_move-back-alone", mc = "26.4")));
        assert_eq!((alone(&[&a]), alone(&[&b, &b])), (None, None));
        let _ = std::fs::remove_dir_all(&root);
    }
}
