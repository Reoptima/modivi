//! «Поставить рядом» in the window: the question (what the new game takes from the old one), what came of it, and taking
//! it away again. What is copied and how is `launcher/beside.rs`.

use crate::App;
use crate::apply::Fix;
use crate::game::changes::Batch;
use crate::game::model::{self, Kind, Profile, Remote, Report};
use crate::game::wait::Wait;
use crate::game::{checks, wait};
use crate::launcher::beside::{self, Carry, Look, PARTS, Part, Take};
use crate::launcher::others::{self, PRISM};
use crate::screens::dialogs::{Asker, Confirm, Way, name_rows, way_cards};
use crate::world::copies_move::face;
use crate::screens::upgrade;
use crate::screens::wait::names;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::world::mods::World;
use crate::{net, queue, world};
use eframe::egui::{self, Color32, RichText};
use std::path::{Path, PathBuf};

/// How many worlds are shown before «Показать ещё».
const SHOWN: usize = 5;

/// What the app keeps for this part (one field of `App`).
#[derive(Default)]
pub(crate) struct Beside {
    open: Option<Open>,
    made: Option<Made>,
    half: Option<(u64, Made)>, // the game made by a task stopped or paused before all its mods came
    seq: u64, // of the newest question: the disk's answer to one closed is dropped
}

impl Beside {
    /// The name and folder being picked in the question, for the system's window for a folder.
    pub(crate) fn way(&mut self) -> Option<&mut Way> {
        self.open.as_mut().map(|o| &mut o.way)
    }
}

/// The old game's worlds and folders came from the disk.
pub(crate) struct Came(u64, Look);

/// What else there is to take, ticked or not.
type Takes = Vec<(Part, Take, bool)>;

/// The question.
struct Open {
    way: Way,
    from: String,           // the old game's version
    back: Option<Confirm>,  // the question of the ordinary move, for its card
    old: Profile,
    root: PathBuf,
    read: Option<(Vec<Row>, Takes)>, // None: not read yet
    all: bool,              // every world is shown
    down: Vec<Remote>,
    notes: [Vec<String>; 3], // under the names of each card: the mods new to the game, what is not sure, why some stay
    keep: Vec<(String, String, u64)>, // file, name, size
    gone: Vec<String>,
    risk: Vec<(String, Vec<String>)>, // a mod that stays behind, and the worlds with its things
    wait: Option<Wait>,
    waits: bool,
    lot: usize,             // whose names are shown under the cards
    free: (PathBuf, Option<u64>), // the free room, and the place it is of
}

struct Row {
    world: World,
    size: Result<u64, String>,
    on: bool,
}

/// What came of it.
#[derive(Clone, Debug, PartialEq)]
struct Made {
    root: PathBuf,
    name: String,
    launcher: Option<&'static str>, // None: the Minecraft launcher
    mc: String,
    from: String,
    mods: usize,
    own: bool, // with the game's settings
    worlds: Vec<String>,
    gone: Vec<String>,
    waits: bool,
    failed: usize, // mods that did not come
}

/// Can Modivi put a newer version beside this game: where it puts the loader in itself, and in Prism, which makes the
/// game from a few lines Modivi writes.
pub(crate) fn can(p: &Profile) -> bool {
    net::loaders::moves(p) || p.launcher == PRISM && matches!(p.loader.as_str(), "fabric" | "quilt")
}

/// The two ways to a newer game version. True: the other one was clicked.
pub(crate) fn ways(ui: &mut egui::Ui, beside: bool, from: &str, to: &str) -> bool {
    way_cards(ui, [
        (!beside, t!("beside-way-move"), t!("beside-way-move.about", to = to), false),
        (beside, t!("beside-way"), t!("beside-way.about", from = from, to = to), false),
    ])
}

fn words(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) {
    ui.add(egui::Label::new(text).wrap());
}

fn quoted(names: impl Iterator<Item = String>) -> Vec<String> {
    names.map(|n| t!("common-quote", text = n)).collect()
}

fn joined(all: &[String], max: usize) -> String {
    names(&all.iter().map(String::as_str).collect::<Vec<_>>(), max)
}

fn world_face(ui: &mut egui::Ui, w: &World, sub: String, sub_color: Option<Color32>) {
    face(ui, w, 36.0);
    ui.add_space(2.0);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.add_space(1.0);
        ui.add(egui::Label::new(RichText::new(w.shown()).strong()).truncate());
        let sub = RichText::new(sub).small();
        words(ui, sub_color.map_or_else(|| sub.clone().weak(), |c| sub.clone().color(c)));
    });
}

/// In the question before an installation is taken away: the worlds played there since it was made, and when.
pub(crate) fn played_box(ui: &mut egui::Ui, played: &Option<(String, Vec<World>)>) {
    let Some((from, worlds)) = played.as_ref().filter(|(_, w)| !w.is_empty()) else { return };
    ui.add_space(6.0);
    crate::world::copies_move::frame(*ORANGE, true).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Map, 20.0, *ORANGE);
            words(ui, RichText::new(t!("beside-played")).strong().color(*ORANGE));
        });
        words(ui, t!("beside-played.about", from = from));
        ui.add_space(2.0);
        let wall = |t: u64| t as i64 + crate::os::local_offset(t);
        for w in worlds {
            let (days, time, day) = crate::world::copies_view::when(wall(w.played), wall(crate::time::now()));
            ui.horizontal(|ui| world_face(ui, w, t!("copies_view-ask-played", days = days, time = time, when = day), None));
        }
    });
}

impl Open {
    fn worlds(&self) -> impl Iterator<Item = &Row> {
        self.read.iter().flat_map(|(w, _)| w).filter(|r| r.on)
    }

    /// The room all that is ticked takes, the mods too.
    fn need(&self) -> u64 {
        let worlds: u64 = self.worlds().filter_map(|r| r.size.as_ref().ok()).sum();
        let takes: u64 = self.read.iter().flat_map(|(_, t)| t).filter(|t| t.2).map(|t| t.1.size).sum();
        worlds + takes + self.down.iter().map(|v| v.size).sum::<u64>() + self.keep.iter().map(|k| k.2).sum::<u64>()
    }

    /// What is lost in the copies of the worlds ticked.
    fn lost(&self) -> Option<String> {
        let mut worlds: Vec<String> = Vec::new();
        let mut mods: Vec<String> = Vec::new();
        for (name, at) in &self.risk {
            let here: Vec<String> = self.worlds().map(|r| r.world.shown().to_string()).filter(|w| at.contains(w)).collect();
            if !here.is_empty() {
                mods.push(name.clone());
                here.into_iter().for_each(|w| if !worlds.contains(&w) { worlds.push(w) });
            }
        }
        let (n, count) = (mods.len(), worlds.len());
        (n > 0).then(|| t!("beside-lost", count = count, worlds = joined(&quoted(worlds.into_iter()), 3), n = n, mods = joined(&mods, 4), to = &self.way.game.mc))
    }

    /// The box of worlds.
    fn worlds_box(&mut self, ui: &mut egui::Ui) {
        if self.read.as_ref().is_some_and(|(w, _)| w.is_empty()) {
            return;
        }
        let lost = self.lost();
        crate::world::copies_move::frame(*BLUE, false).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 5.0;
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Map, 20.0, *BLUE);
                words(ui, RichText::new(t!("beside-worlds")).strong().color(*BLUE));
            });
            words(ui, t!("beside-worlds.about", from = &self.from));
            ui.add_space(2.0);
            let Some((rows, _)) = &mut self.read else { return waiting(ui, &t!("beside-reading")) };
            let n = rows.len();
            if n > SHOWN {
                ui.horizontal(|ui| {
                    for (label, on) in [(t!("windows-tick-all"), true), (t!("windows-untick-all"), false)] {
                        if ui.small_button(label).clicked() {
                            rows.iter_mut().filter(|r| r.size.is_ok()).for_each(|r| r.on = on);
                        }
                    }
                });
            }
            rows.iter_mut().take(if self.all { n } else { SHOWN }).for_each(|r| r.draw(ui));
            if n > SHOWN && !self.all && ui.small_button(t!("copies_move-more", n = n - SHOWN)).clicked() {
                self.all = true;
            }
            if let Some(lost) = lost {
                ui.horizontal(|ui| {
                    icons::show(ui, Icon::Alert, 16.0, *ORANGE);
                    words(ui, RichText::new(lost).color(*ORANGE));
                });
            }
        });
    }

    fn takes(&mut self, ui: &mut egui::Ui) {
        let Some((_, takes)) = &mut self.read else { return };
        if takes.is_empty() {
            return;
        }
        nav_caption(ui, &t!("beside-takes", from = &self.from));
        ui.add_space(2.0);
        for (part, take, on) in takes {
            let name = match part {
                Part::Own => t!("beside-take-own"),
                Part::Mods => t!("beside-take-mods"),
                Part::Packs => t!("beside-take-packs", n = take.n),
                Part::Marks => t!("beside-take-marks"),
            };
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| tick(ui, on, name),
                |ui| {
                    ui.add_space(10.0); // the scroll bar's place, in a low window
                    if *part != Part::Own {
                        ui.label(RichText::new(size_text(take.size)).weak());
                    }
                },
            );
        }
    }

    /// What becomes of the mods: three cards, and the names of the one picked.
    fn mods(&mut self, ui: &mut egui::Ui) {
        let to = &self.way.game.mc;
        let lots = [
            (Icon::Down, self.down.len(), t!("beside-down"), t!("beside-down.about", to = to), ACCENT),
            (Icon::Copy, self.keep.len(), t!("beside-keep"), t!("beside-keep.about"), *BLUE),
            (Icon::Clock, self.gone.len(), t!("beside-gone"), t!("beside-gone.about", to = to), *ORANGE),
        ];
        let shown: Vec<usize> = (0..3).filter(|&k| lots[k].1 > 0).collect();
        if shown.is_empty() {
            return;
        }
        nav_caption(ui, &t!("upgrade-window-mods"));
        ui.add_space(2.0);
        if !shown.contains(&self.lot) {
            self.lot = shown[shown.len() - 1];
        }
        ui.columns(shown.len(), |cols| {
            for (col, &k) in cols.iter_mut().zip(&shown) {
                let (icon, n, label, sub, color) = &lots[k];
                if pick_card(col, *icon, *n, label, sub, *color, self.lot == k).clicked() {
                    self.lot = k;
                }
            }
        });
        ui.add_space(6.0);
        let list = match self.lot {
            0 => self.down.iter().map(|v| if v.name.is_empty() { v.file.clone() } else { v.name.clone() }).collect(),
            1 => self.keep.iter().map(|k| k.1.clone()).collect(),
            _ => self.gone.clone(),
        };
        let all = joined(&list, usize::MAX);
        words(ui, RichText::new(if self.lot == 2 { t!("beside-gone-names", n = list.len(), names = all, from = &self.from) } else { t!("beside-names", names = all) }).weak());
        for note in &self.notes[self.lot] {
            point(ui, if self.lot == 0 { ACCENT } else { *ORANGE }, note.as_str());
        }
        if self.wait.is_some() {
            tick(ui, &mut self.waits, t!("beside-wait"));
        }
    }

    /// Draws the question.
    fn draw(&mut self, ctx: &egui::Context) -> Option<Press> {
        self.way.refresh();
        let folder = self.way.folder();
        let place = folder.parent().unwrap_or(&folder);
        if self.free.0 != place {
            self.free = (place.to_path_buf(), beside::room(&folder));
        }
        let (screen, mut press) = (ctx.content_rect().height(), None);
        let title = t!("beside-title", to = &self.way.game.mc);
        let closed = dialog(ctx, "beside", 760.0, None, &title, |ui| {
            let line = ui.text_style_height(&egui::TextStyle::Body);
            let middle = |ui: &mut egui::Ui| {
                if self.back.is_some() {
                    if ways(ui, true, &self.from, &self.way.game.mc) {
                        press = Some(Press::Back);
                    }
                    ui.add_space(4.0);
                }
                egui::Grid::new("beside-name").num_columns(2).spacing(egui::vec2(12.0, 8.0)).show(ui, |ui| name_rows(ui, &mut self.way));
                ui.add_space(6.0);
                self.worlds_box(ui);
                self.takes(ui);
                self.mods(ui);
            };
            let room = screen - (7.0 * line + 130.0).max(230.0);
            let out = egui::ScrollArea::vertical().id_salt("whole").max_height(room.max(120.0)).roomy(ui, middle);
            fade_below(ui, &out);
            ui.add_space(6.0);
            let need = self.need();
            let lack = world::copies::lack(self.free.1, need);
            if let Some(free) = self.free.1.filter(|_| self.read.is_some()) {
                ui.horizontal(|ui| {
                    let color = if lack.is_some() { *ORANGE } else { *BLUE };
                    icons::show(ui, if lack.is_some() { Icon::Alert } else { Icon::Disk }, 16.0, color);
                    let (need, free) = (size_text(need), size_text(free));
                    match lack {
                        Some(lack) => words(ui, RichText::new(t!("beside-short", need = need, lack = size_text(lack))).color(color)),
                        None => words(ui, RichText::new(t!("beside-room", need = need, free = free)).weak()),
                    }
                });
            }
            hint(ui, &if self.way.at.is_none() { t!("windows-close-launcher") } else { t!("beside-close-game") });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let can = self.read.is_some() && lack.is_none() && !self.way.name.trim().is_empty();
                if primary(ui, can, &t!("beside-way"), ACCENT).clicked() {
                    press = Some(Press::Go);
                }
                if ui.button(t!("common-cancel")).clicked() {
                    press = Some(Press::Close);
                }
            });
        });
        if closed { Some(Press::Close) } else { press }
    }

    /// The new game and what makes it.
    fn fixes(self) -> (queue::Game, Vec<Fix>) {
        let (root, _, p) = self.way.target();
        let name = self.way.name.trim().to_string();
        let worlds = self.worlds().map(|r| r.world.name.clone()).collect();
        let parts = self.read.into_iter().flat_map(|(_, t)| t).filter(|t| t.2).flat_map(|t| t.1.names).collect();
        let carry = Carry {
            name: name.clone(),
            from: self.root,
            old: self.old,
            worlds,
            parts,
            mods: self.keep.into_iter().map(|k| k.0).collect(),
            gone: self.gone,
            wait: self.wait.filter(|_| self.waits),
        };
        let mut fixes = vec![Fix::Carry(Box::new(carry))];
        fixes.extend(self.down.into_iter().map(|new| Fix::Get { kind: Kind::Mod, new }));
        let name = t!("main-game-instance", name = &name, launcher = crate::screens::games::whose(&p));
        (queue::Game { name, root, p, at: None }, fixes)
    }
}

enum Press {
    Go,
    Back, // to the ordinary move
    Close,
}

impl Row {
    fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.set_min_height(40.0);
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    let t = ui.add_enabled_ui(self.size.is_ok(), |ui| tick(ui, &mut self.on, "")).inner;
                    t.ctx.accesskit_node_builder(t.id, |n| n.set_label(self.world.shown()));
                    let played = t!("pages-home-played", when = ago(crate::time::now().saturating_sub(self.world.played)));
                    match &self.size {
                        Ok(_) => world_face(ui, &self.world, played, None),
                        Err(e) => world_face(ui, &self.world, t!("copies_view-make-cannot", error = crate::fault::told(e)), Some(*ORANGE)),
                    }
                },
                |ui| {
                    if let Ok(size) = &self.size {
                        ui.label(RichText::new(size_text(*size)).weak());
                    }
                },
            );
        });
    }
}

/// What the new game gets, by what the page found: the question before the disk is read.
fn plan(r: &Report, root: &Path, home: PathBuf, mc: &str, loader_ver: &str, m: &checks::Move, answer: Option<&wait::Answer>) -> Open {
    let p = &r.profile;
    let game = Profile { id: model::installer_id(&p.loader, loader_ver, mc), mc: mc.into(), loader: p.loader.clone(), loader_ver: loader_ver.into(), ..Default::default() };
    let theirs = p.launcher == PRISM;
    // Another instance stands beside this one: "<instances>/<instance>/minecraft".
    let place = if theirs { root.ancestors().nth(2).unwrap_or(root).to_path_buf() } else { home.join("games") };
    let way = Way {
        own: true,
        why: String::new(),
        other: Default::default(),
        name: format!("{} {mc}", model::loader_name(&p.loader)),
        launchers: if theirs { vec![(PRISM, Some(place.clone()))] } else { Vec::new() },
        place,
        mine: false,
        game,
        home,
        into: String::new(),
        pick: false,
        at: theirs.then_some(PRISM),
        official: !theirs,
        pack: None,
        dir: Default::default(),
    };
    let gone: Vec<usize> = m.gone().into_iter().filter(|&i| r.items[i].kind == Kind::Mod).collect();
    let item = |i: usize| &r.items[i];
    let mods = |i: &usize| item(*i).kind == Kind::Mod;
    // Shown by the mod's name: a version has a name of its own.
    let own = m.update.iter().filter(|(i, _)| mods(i)).map(|(i, v)| (item(*i).name().to_string(), v));
    let down = own.chain(m.adds.iter().map(|a| (a.title.clone(), &a.new))).map(|(name, v)| Remote { name, changelog: String::new(), ..v.clone() }).collect();
    let told = m.adds.iter().map(upgrade::added).chain(upgrade::notes(r, m)).collect();
    Open {
        way,
        from: p.mc.clone(),
        back: None,
        old: p.clone(),
        root: root.to_path_buf(),
        read: None,
        all: false,
        down,
        notes: [told, Vec::new(), gone.iter().filter_map(|&i| upgrade::behind(r, m, i)).collect()],
        keep: m.keep.iter().map(|(i, _)| i).filter(|i| mods(i)).map(|&i| (item(i).file.clone(), item(i).name().to_string(), item(i).local.size)).collect(),
        risk: world::mods::at_risk(r, &gone),
        wait: answer.and_then(|a| wait::absent(r, a, &gone, crate::time::now())),
        gone: gone.iter().map(|&i| item(i).name().to_string()).collect(),
        waits: true,
        lot: 2,
        free: Default::default(),
    }
}

impl App {
    /// «Поставить рядом»: its question, for the version the page checked. `back`: the question of the ordinary move it
    /// was picked in.
    pub(crate) fn beside_question(&mut self, back: Option<Confirm>) {
        let answer = self.wait_page_answer();
        let (Some(r), Some((mc, _, Some(loader)))) = (&self.report, &self.upgrade.ready) else { return };
        let home = r.profile.launcher_home(&self.root);
        self.beside.open = Some(Open { back, ..plan(r, &self.root, home, mc, loader, &self.upgrade.plan, answer.as_ref()) });
        self.beside.seq += 1;
        let (seq, root) = (self.beside.seq, self.root.clone());
        self.spawn(move || crate::Msg::Beside(Came(seq, beside::look(&root))));
    }

    pub(crate) fn beside_came(&mut self, Came(seq, look): Came) {
        if let Some(o) = self.beside.open.as_mut().filter(|_| seq == self.beside.seq) {
            let rows = look.worlds.into_iter().map(|(world, size)| Row { world, on: size.is_ok(), size }).collect();
            let takes = PARTS.into_iter().zip(look.takes).filter(|(_, t)| !t.names.is_empty()).map(|(p, t)| (p, t, true)).collect();
            o.read = Some((rows, takes));
        }
    }

    pub(crate) fn beside_window(&mut self, ctx: &egui::Context) {
        if let Some(press) = self.beside.open.as_mut().and_then(|o| o.draw(ctx)) {
            let Some(o) = self.beside.open.take() else { return };
            match press {
                Press::Close => {}
                Press::Back => self.ask.open = o.back,
                Press::Go => {
                    let (game, fixes) = o.fixes();
                    self.enqueue(game, fixes);
                }
            }
        }
        let Some(m) = &self.beside.made else { return };
        let Some(open) = m.draw(ctx) else { return };
        let Some(m) = self.beside.made.take().filter(|_| open) else { return };
        if let Some(k) = self.games.iter().position(|g| g.dir == m.root) {
            self.pick_game((Some(k), self.sel));
            self.close_page();
            self.tab = crate::Tab::Home;
        }
    }

    /// Task `id` ended: when it put a game beside another one, its window tells what came of it. True: it did.
    /// `begun`: it is stopped or paused, and the window waits for its end.
    pub(crate) fn beside_done(&mut self, id: u64, begun: bool) -> bool {
        let half = self.beside.half.take_if(|(task, _)| *task == id).map(|(_, made)| made);
        let made = self.queue.get(id).and_then(|t| Made::of(t, half));
        if begun {
            self.beside.half = made.map(|m| (id, m));
            return false;
        }
        self.beside.made = made;
        self.beside.made.is_some()
    }

    /// Undoing the change that made game folder `root` takes the whole game away: asked with the worlds played there.
    /// What was done in it since goes back first, each change as a task of its own: with the game gone from its launcher,
    /// nobody would see it. True: asked.
    pub(crate) fn beside_back(&mut self, root: &Path, b: &Batch, fixes: &[Fix]) -> bool {
        if !crate::launcher::fresh::made_by(root, &b.steps) {
            return false;
        }
        let Some(k) = self.games.iter().position(|g| g.dir == root) else { return false };
        if self.games[k].profile.official() {
            self.ask_remove(k, Asker::Other);
        } else {
            let g = &self.games[k];
            let mut since: Vec<Batch> = crate::game::changes::batches(root).into_iter().take_while(|x| x.path != b.path).collect();
            since.push(b.clone());
            let many = since.len() > 1;
            self.ask.open = Some(Confirm {
                warn: self.undo_warnings(&since.iter().collect::<Vec<_>>()),
                each: if many { since.iter().map(|b| t!("history-undo-task", what = super::history::headline(b, &[]))).collect() } else { Vec::new() },
                title: t!("games-remove-title", name = &g.name),
                ok: t!("games-remove-ok"),
                notes: vec![t!("beside-remove-theirs", launcher = others::title(&g.profile.launcher)), t!("games-remove-path", path = g.dir.display().to_string())],
                played: played(&g.dir),
                fixes: if many { since.iter().map(|b| Fix::Restore(b.path.clone())).collect() } else { fixes.to_vec() },
                game: Some(queue::Game { name: g.name.clone(), root: g.dir.clone(), p: g.profile.clone(), at: None }),
                ..Default::default()
            });
        }
        true
    }
}

/// The worlds played in the game in `root` since it was put beside another one, with that one's version.
pub(crate) fn played(root: &Path) -> Option<(String, Vec<World>)> {
    let born = beside::born(root)?;
    let worlds = beside::played(root, &born);
    Some((born.from, worlds))
}

impl Made {
    /// From task `t`, when its game is there; `half`: what it did before it was stopped or paused.
    fn of(t: &queue::Task, half: Option<Made>) -> Option<Made> {
        let got = |good: bool| t.done.iter().filter(|(f, ok)| matches!(f, Fix::Get { .. }) && *ok == good).count();
        if let Some(m) = half {
            return Some(Made { mods: m.mods + got(true), failed: got(false), ..m });
        }
        let c = t.done.iter().find_map(|(f, ok)| if let Fix::Carry(c) = f && *ok { Some(c) } else { None })?;
        let shown = |w: &String| t.files.iter().find(|f| f.sort == queue::Sort::Copy && &f.file == w).map_or(w.clone(), |f| f.name.clone());
        Some(Made {
            root: t.game.root.clone(),
            name: c.name.clone(),
            launcher: (!t.game.p.official()).then(|| others::title(&t.game.p.launcher)),
            mc: t.game.p.mc.clone(),
            from: c.old.mc.clone(),
            mods: got(true) + c.mods.len(),
            own: c.parts.iter().any(|p| p == "options.txt"),
            worlds: c.worlds.iter().map(shown).collect(),
            gone: c.gone.clone(),
            waits: c.wait.is_some(),
            failed: got(false),
        })
    }

    /// Draws the window. Some(true): open the new game; Some(false): stay.
    fn draw(&self, ctx: &egui::Context) -> Option<bool> {
        let mut done = None;
        let (to, from) = (&self.mc, &self.from);
        let closed = dialog(ctx, "beside-made", 620.0, Some((Icon::Check, *GREEN)), &t!("beside-made", to = to, from = from), |ui| {
            ui.add_space(2.0);
            point(ui, *GREEN, match self.launcher {
                Some(l) => t!("beside-made-theirs", launcher = l, name = &self.name),
                None => t!("beside-made-official", name = &self.name),
            });
            point(ui, *GREEN, t!("beside-made-mods", n = self.mods, own = if self.own { "yes" } else { "no" }));
            if !self.worlds.is_empty() {
                point(ui, *GREEN, t!("beside-made-worlds", n = self.worlds.len(), names = joined(&quoted(self.worlds.iter().cloned()), 5)));
            }
            point(ui, *GREEN, t!("beside-made-old", from = from));
            if self.failed > 0 {
                point(ui, *ORANGE, t!("beside-made-failed", n = self.failed));
            }
            if !self.gone.is_empty() {
                let wait = if self.waits { "yes" } else { "no" };
                point(ui, *ORANGE, t!("beside-made-gone", n = self.gone.len(), to = to, names = joined(&self.gone, 8), wait = wait));
            }
            ui.add_space(6.0);
            words(ui, RichText::new(t!("beside-made-now", from = from)).weak());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if primary(ui, true, &t!("beside-made-open", to = to), ACCENT).clicked() {
                    done = Some(true);
                }
                if ui.button(t!("beside-made-stay", from = from)).clicked() {
                    done = Some(false);
                }
            });
        });
        if closed { Some(false) } else { done }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::{Item, Project};
    use crate::game::scan;
    use crate::testkit::{self, Window, node};
    use std::collections::HashMap;

    fn known(id: &str, name: &str, games: &str) -> Item {
        let mut it = testkit::fabric_mod(&format!("{id}.jar"), id, "1.0", &[("minecraft", games)], &[]);
        (it.local.sha1, it.local.name, it.local.size) = (format!("sha-{id}"), name.into(), 1000);
        it.current = Some(Remote { project: id.into(), version_id: "old".into(), ..Default::default() });
        it.project = Some(Project { title: name.into(), updated: "2026-12-01T00:00:00Z".into(), ..Default::default() });
        it
    }

    /// A game with two worlds, a mod with a version for 26.4, one that runs there as it is and one that does not.
    fn app(name: &str, p: Profile) -> (App, Window) {
        let ctx = egui::Context::default();
        let home = testkit::game_folder(name);
        let root = if p.launcher == PRISM { home.join("Old/minecraft") } else { home.clone() };
        let now = crate::time::now();
        let mut worlds = vec![testkit::world(&root, "Остров", "26.3", now - 100, 3000), testkit::world(&root, "Проба", "26.3", now - 9000, 500)];
        worlds[0].mods = vec!["caves".into()];
        std::fs::create_dir_all(root.join("mods")).unwrap();
        std::fs::write(root.join("options.txt"), "lang:ru_ru\n").unwrap();
        let items = vec![known("up", "Frost Glass", "~26.3"), known("keep", "Cloud Shelf", ">=26.3"), known("caves", "Quiet Caves", "~26.3")];
        for it in &items {
            std::fs::write(root.join("mods").join(&it.file), "jar").unwrap();
        }
        let mut app = App::before_check(&ctx, home);
        let mut r = Report { profile: p.clone(), online: Some(String::new()), items, worlds, ..Default::default() };
        scan::relations(&mut r);
        (app.root, app.profiles, app.sel, app.report) = (root, vec![p], 0, Some(r));
        app.scans += 1;
        app.queue.pause();
        let found = HashMap::from([("sha-up".to_string(), Remote { project: "up".into(), version_id: "new".into(), file: "up-2.jar".into(), size: 5000, ..Default::default() })]);
        app.sub_page(crate::Tab::Upgrade);
        app.upgrade.versions = Some(Ok(vec![("26.4".into(), true)]));
        app.upgrade.show("26.4".into());
        app.upgrade.stop();
        app.upgrade.found("26.4", found, Some("0.21.0"), app.report.as_ref().unwrap());
        (app, Window::new(&ctx, 1200.0, 1500.0))
    }

    fn read(app: &mut App, win: &mut Window) -> egui::accesskit::TreeUpdate {
        for _ in 0..500 {
            let t = win.draw(app);
            if app.beside.open.as_ref().is_some_and(|o| o.read.is_some()) {
                return t;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the worlds were not read");
    }

    /// From the question of a move to a game beside: what is ticked goes, the rest does not; and what the window says
    /// at the end.
    #[test]
    fn from_the_move_to_a_game_beside() {
        crate::i18n::set("ru");
        let (mut app, mut win) = app("beside-window", testkit::fabric_game());
        let home = app.root.clone();
        win.press(&mut app, &t!("upgrade-go", version = "26.4"));
        win.press(&mut app, &t!("beside-way"));
        assert!(app.ask.open.is_none());
        read(&mut app, &mut win);
        let t = win.settle(&mut app);
        for text in [t!("beside-title", to = "26.4"), t!("beside-worlds"), "Остров".into(), t!("beside-take-own"), t!("beside-wait"), "Quiet Caves. В 26.3 он останется.".into(), "В копии мира «Остров» пропадут вещи из Quiet Caves: для 26.4 этого мода ещё нет.".into()] {
            assert!(node(&t, &text).is_some(), "{text}");
        }
        // Back to the ordinary move, and here again.
        win.press(&mut app, &t!("beside-way-move"));
        assert!(app.beside.open.is_none() && app.ask.open.as_ref().is_some_and(|c| c.switch.is_some()));
        win.press(&mut app, &t!("beside-way"));
        read(&mut app, &mut win);

        let o = app.beside.open.as_mut().unwrap();
        assert!(o.lost().is_some());
        o.read.as_mut().unwrap().0[0].on = false;
        assert!(o.lost().is_none(), "the world with its things is not taken");
        let full = o.need();
        o.free.1 = Some(full - 1);
        let t = win.settle(&mut app);
        let go = t.nodes.iter().map(|(_, n)| n).find(|n| n.role() == egui::accesskit::Role::Button && n.label() == Some(t!("beside-way").as_str())).unwrap();
        assert!(go.is_disabled() && node(&t, &t!("beside-short", need = size_text(full), lack = size_text(1))).is_some());
        app.beside.open.as_mut().unwrap().free.1 = Some(full);
        let press = |app: &mut App, o: Open| {
            let (game, fixes) = o.fixes();
            app.enqueue(game, fixes);
        };
        let o = app.beside.open.take().unwrap();
        app.queue.pause(); // only asked for, not done
        press(&mut app, o);
        let t = &app.queue.tasks[0];
        assert_eq!(t.game.root, home.join("games").join("Fabric 26.4"));
        assert_eq!((t.game.p.mc.as_str(), t.game.p.loader_ver.as_str(), t.game.p.launcher_dir.as_deref()), ("26.4", "0.21.0", Some(home.as_path())));
        assert!(matches!(&t.title, queue::Title::NewGame(n) if n == "Fabric 26.4"));
        let [Fix::Carry(c), Fix::Get { new, .. }] = &t.fixes[..] else { panic!("{:?}", t.fixes) };
        assert_eq!((c.worlds.as_slice(), c.parts.as_slice(), c.mods.as_slice(), c.gone.as_slice()), (&["Проба".to_string()][..], &["options.txt".to_string()][..], &["keep.jar".to_string()][..], &["Quiet Caves".to_string()][..]));
        assert_eq!((new.file.as_str(), c.wait.as_ref().unwrap().mods.as_slice()), ("up-2.jar", &["caves".to_string()][..]));

        let carry = Carry::clone(c);

        // It went, but for the download.
        let id = t.id;
        let task = app.queue.get(id).unwrap();
        task.done = task.fixes.iter().cloned().map(|f| { let ok = !matches!(f, Fix::Get { .. }); (f, ok) }).collect();
        assert!(app.beside_done(id, false));
        let t = win.settle(&mut app);
        for text in [t!("beside-made", to = "26.4", from = "26.3"), t!("beside-made-old", from = "26.3"), "В ней 1 мод и твои настройки игры.".into(), "Скопирован мир «Проба».".into(), "1 мод не скачался. Докачать можно в «Ход работы», кнопкой «Повторить».".into(), "Для 26.4 ещё не вышел Quiet Caves. В новой игре его нет, на «Моя игра» будет видно, когда он выйдет.".into()] {
            assert!(node(&t, &text).is_some(), "{text}");
        }
        win.press(&mut app, &t!("beside-made-stay", from = "26.3"));
        assert!(app.beside.made.is_none() && app.root == home);
        // Paused with the mods still to come: told at the end, with all that came.
        app.queue.get(id).unwrap().done.truncate(1);
        assert!(!app.beside_done(id, true) && app.beside.made.is_none());
        let task = app.queue.get(id).unwrap();
        let get = task.fixes.pop().unwrap();
        (task.fixes, task.done) = (vec![get.clone()], vec![(get, true)]);
        assert!(app.beside_done(id, false) && app.beside.made.take().is_some_and(|m| (m.mods, m.failed) == (2, 0)));
        // Not made: there is nothing to tell but the failure.
        let task = app.queue.get(id).unwrap();
        (task.fixes, task.done) = (vec![Fix::Carry(Box::new(carry.clone()))], vec![(Fix::Carry(Box::new(carry)), false)]);
        assert!(!app.beside_done(id, false));

        // Closing Modivi before all is copied: what becomes of the new game is said, and nothing else is promised.
        let task = app.queue.get(id).unwrap();
        task.done.clear();
        assert_eq!(task.state, queue::State::Waits);
        app.queue.close = queue::Close::Asking;
        let t = win.settle(&mut app);
        assert!(node(&t, &t!("queue-close-beside")).is_some() && node(&t, &t!("queue-close-note")).is_none());
        app.queue.close = queue::Close::No;
        let _ = std::fs::remove_dir_all(home);
    }

    /// Prism moves its game itself, but one beside can be made: into its folder of instances, in "minecraft".
    #[test]
    fn beside_a_prism_instance() {
        crate::i18n::set("ru");
        let p = Profile { id: "Old".into(), launcher: PRISM.into(), ..testkit::fabric_game() };
        let (mut app, mut win) = app("beside-prism-window", p);
        assert!(node(&win.settle(&mut app), &t!("upgrade-go", version = "26.4")).is_none());
        win.press(&mut app, &t!("upgrade-go-beside"));
        read(&mut app, &mut win);
        let t = win.settle(&mut app);
        assert!(node(&t, &t!("beside-way-move")).is_none() && node(&t, &t!("beside-close-game")).is_some());
        let (game, _) = app.beside.open.take().unwrap().fixes();
        let top = app.root.ancestors().nth(2).unwrap().to_path_buf();
        assert_eq!((game.root, game.p.launcher.as_str(), game.p.id.as_str()), (top.join("Fabric 26.4/minecraft"), PRISM, "Fabric 26.4"));
        let _ = std::fs::remove_dir_all(top);
    }

    /// «Вернуть» of the change that made the game asks about the worlds played there; another change does not.
    #[test]
    fn undone_with_the_worlds_played() {
        crate::i18n::set("ru");
        let home = testkit::game_folder("beside-undo");
        let root = home.join("Новая/minecraft");
        testkit::world(&root, "Остров", "26.4", crate::time::now() - 60, 100);
        testkit::world(&root, "Проба", "26.3", 1000, 100);
        // Its copy kept the time of the old one: nobody has been there.
        let level = std::fs::File::options().write(true).open(root.join("saves/Проба/level.dat")).unwrap();
        level.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000)).unwrap();
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/beside.json"), r#"{"from":"26.3","at":2000,"stamp":"s1"}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, home.clone());
        let p = Profile { launcher: PRISM.into(), id: "Новая".into(), ..testkit::fabric_game() };
        app.games = vec![others::Instance { dir: root.clone(), name: "Новая".into(), profile: p, played: 0 }];
        let made = |stamp: &str| crate::game::changes::Undo { new: Some(if stamp == "s1" { "instance.cfg" } else { "options.txt" }.into()), base: root.parent().map(Into::into), ..Default::default() };
        let batch = |stamp: &str| Batch { path: root.join("modivi/backup").join(stamp), steps: vec![made(stamp)], ..Default::default() };
        assert!(!app.beside_back(&root, &batch("s2"), &[]));
        let fix = Fix::Restore(root.join("modivi/backup/s1"));
        assert!(app.beside_back(&root, &batch("s1"), std::slice::from_ref(&fix)));
        let c = app.ask.open.as_ref().unwrap();
        assert_eq!((c.fixes.as_slice(), c.game.as_ref().map(|g| g.root.clone())), (&[fix][..], Some(root.clone())));
        let mut win = Window::new(&ctx, 1000.0, 900.0);
        let t = win.settle(&mut app);
        assert!(node(&t, &t!("beside-played")).is_some() && node(&t, "Остров").is_some() && node(&t, "Проба").is_none());
        // Finished after a break: what came later goes back first, each change by itself.
        for (stamp, file) in [("s1", "instance.cfg"), ("s2", "a.jar")] {
            let base = (stamp == "s1").then(|| root.parent().unwrap().to_path_buf());
            crate::game::changes::write_journal(&root, stamp, &[crate::game::changes::Undo { new: Some(file.into()), base, ..Default::default() }]);
        }
        let all = crate::game::changes::batches(&root);
        assert!(app.beside_back(&root, all.iter().find(|b| b.path.ends_with("s1")).unwrap(), &[]));
        let c = app.ask.open.as_ref().unwrap();
        let back = |s: &str| Fix::Restore(root.join("modivi/backup").join(s));
        assert_eq!((c.fixes.as_slice(), c.each.len()), (&[back("s2"), back("s1")][..], 2));
        let _ = std::fs::remove_dir_all(home);
    }
}
