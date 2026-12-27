//! The page «Свой сервер»: the server folders the player added, and the one shown — what runs it, whether it is
//! running, its EULA, its problems — with its mods held against the player's game and the plans that make them
//! agree. Every change goes as a batch into the server's folder (`App::run_at`): its backup and journal are there,
//! and «Что менял Modivi» of the server undoes it.

use crate::{game::causes::Card, screens::home::Said};
use super::pair::{self, Pair};
use super::{Look, Server, look, save, saved};
use crate::apply::Fix;
use crate::game::model::{Cause, Issue, Kind, Level, Note, Report};
use crate::screens::settings::Target;
use crate::game::server::{Status, ask};
use crate::screens::dialogs::Confirm;
use crate::ui::icons::Icon;
use crate::ui::term;
use crate::ui::*;
use crate::{App, Tab};
use eframe::egui::{self, Button, Color32, RichText};
use std::path::PathBuf;

/// The page's state; `App::own`.
#[derive(Default)]
pub(crate) struct OwnServer {
    list: Vec<PathBuf>,            // the folders added, as the settings keep them
    server: Option<Server>,        // the one shown, as read; None while it is read
    shown: Option<PathBuf>,        // its folder
    report: Option<(Report, bool)>, // its mods, checked: the report, and whether Modrinth was asked
    reads: u64,                    // reports come so far: the comparison is made again when this changes
    round: u64,                    // the newest reading asked for: older answers are let go
    answer: Option<Answer>,        // how it answered on its port
    pair: Option<(u64, u64, Pair)>, // the comparison, for the game's scans and the server's reports it was made of
    found: Option<Found>,          // the folder just picked is not a plain server: what to say
    pick: Pick,                    // the system's window for folders
    checked: std::collections::HashSet<PathBuf>, // the plugins ticked, by their file, for what is done to several at once
    holding: bool,                 // fixes for a server wait to hear whether it holds its files (`App::own_held`)
}

/// How the server answered on its port, and whether it holds its jar.
enum Answer {
    Asking,
    Got(Option<Status>, bool), // its answer (None: none), and whether its files are held open
}

#[derive(Default, PartialEq)]
enum Pick {
    #[default]
    No,
    Want, // a button asked in this frame: the system's window opens at its end
    Open,
}

/// A folder picked that is not just a server.
enum Found {
    Game(PathBuf, Option<Option<usize>>), // a game's folder; the game Modivi knows it as (None: the official one's)
    Neither(PathBuf),
    Both(Box<Server>), // a server inside a game's folder: is it the server that is meant?
}

/// What the background tells the page.
pub enum Msg {
    Picked(Option<(PathBuf, Look)>),
    Read(u64, Option<Box<Server>>),
    Report(u64, PathBuf, Box<Report>, bool), // the server's mods: a first look, then after Modrinth
    Answer(u64, Option<Status>, bool),
    Held(Box<Server>, Vec<String>, Vec<Fix>, bool), // fixes for a server's folder (`App::own_held`) and whether it holds its files open
}

/// What the page asked for in a frame.
enum Go {
    Add,
    Show(PathBuf),
    Forget,
    Again,
    World,
    Folder,
    History,
    ToServer,
    ToGame,
    Share,
    Fix(Box<Fix>),
    Fixes(Vec<Fix>),
    Settings(Target),
    Eula,
    Open(PathBuf),
    AsServer,
    AsGame(Option<usize>),
    Dismiss,
}

impl OwnServer {
    /// The server shown, once read and checked: what a batch for it names its files by.
    pub(crate) fn report(&self) -> Option<&Report> {
        self.report.as_ref().map(|(r, _)| r)
    }

    /// Whether the report is of the server in `root`.
    pub(crate) fn shows(&self, root: &std::path::Path) -> bool {
        self.server.as_ref().is_some_and(|s| s.root == root)
    }

    /// The reading the page waits for: a batch's new look at the server comes under it.
    pub(crate) fn round(&self) -> u64 {
        self.round
    }

    fn answering(&self) -> bool {
        matches!(self.answer, Some(Answer::Got(Some(_), _)))
    }

    /// Whether the server shown is running, as last asked: it answered, or holds its files.
    pub(crate) fn running(&self) -> bool {
        self.answering() || matches!(self.answer, Some(Answer::Got(_, true)))
    }

    /// A change goes: the plugins it touches are ticked no more (`lists::untick`).
    pub(crate) fn untick(&mut self, fixes: &[Fix]) {
        crate::screens::lists::untick(&mut self.checked, fixes);
    }

    /// A server shown as read, without reading its folder (the window's tests).
    #[cfg(test)]
    pub(crate) fn show(&mut self, s: Server, r: Report) {
        (self.list, self.shown) = (vec![s.root.clone()], Some(s.root.clone()));
        (self.server, self.report, self.answer) = (Some(s), Some((r, true)), Some(Answer::Got(None, false)));
    }
}

/// The EULA a server's eula.txt links to: the server starts only once it is agreed to there.
const EULA: &str = "https://aka.ms/MinecraftEULA";

impl App {
    /// «Свой сервер», a page behind «Ещё»: the folders are read again from the settings, the one shown anew.
    pub(crate) fn open_own_server(&mut self) {
        self.sub_page(Tab::OwnServer);
        self.own.list = saved(&self.root);
        let dir = self.own.shown.clone().filter(|d| self.own.list.contains(d)).or_else(|| self.own.list.first().cloned());
        match dir {
            Some(d) => self.own_read(d),
            None => (self.own.shown, self.own.server, self.own.report) = (None, None, None),
        }
    }

    /// Reads a server's folder anew in the background: what it is, whether it answers, its mods.
    fn own_read(&mut self, dir: PathBuf) {
        self.own.round += 1;
        let round = self.own.round;
        let o = &mut self.own;
        (o.shown, o.server, o.report, o.pair, o.answer) = (Some(dir.clone()), None, None, None, Some(Answer::Asking));
        let send = self.sender();
        std::thread::spawn(move || {
            let s = match look(&dir) {
                Look::Server(s) | Look::Both(s) => Some(s),
                Look::Game | Look::Neither => None,
            };
            send(crate::Msg::Own(Msg::Read(round, s.clone())));
            let Some(s) = s else { return };
            send(crate::Msg::Own(Msg::Answer(round, ask(&s.address(), -1).ok(), s.running())));
            super::scan(&s.root, &s.profile, |r, done| send(crate::Msg::Own(Msg::Report(round, s.root.clone(), Box::new(r), done))));
        });
    }

    /// Asks the server shown again whether it is running.
    fn own_ping(&mut self) {
        let Some(s) = self.own.server.clone() else { return };
        self.own.answer = Some(Answer::Asking);
        let round = self.own.round;
        self.spawn(move || crate::Msg::Own(Msg::Answer(round, ask(&s.address(), -1).ok(), s.running())));
    }

    /// Fixes for a server's folder go on once it is known whether it holds its files open (`Server::running`), asked
    /// off the window's thread: Windows' Restart Manager, asked who holds its jar, takes a tenth of a second. Running,
    /// it is asked about first (`crate::running_ask`); else they go into the queue, one task each where they have
    /// `titles` (`App::run_each`). A click while the one before is asked about is let go.
    pub(crate) fn own_held(&mut self, s: Server, titles: Vec<String>, fixes: Vec<Fix>) {
        if std::mem::replace(&mut self.own.holding, true) {
            return;
        }
        self.spawn(move || {
            let held = s.running();
            crate::Msg::Own(Msg::Held(Box::new(s), titles, fixes, held))
        });
    }

    /// Is the server running: it holds its files open (`held`), or it answered on its port when last asked (it is asked
    /// again then, so that «Проверить снова» knows).
    fn own_running(&mut self, s: &Server, held: bool) -> bool {
        let shown = self.own.server.as_ref().is_some_and(|x| x.root == s.root);
        let on = held || (shown && self.own.answering());
        if on && shown {
            self.own_ping();
        }
        on
    }

    pub(crate) fn own_msg(&mut self, m: Msg) {
        match m {
            Msg::Picked(got) => {
                self.own.pick = Pick::No;
                match got {
                    Some((dir, Look::Server(_))) => self.own_add(dir),
                    Some((_, Look::Both(s))) => self.own.found = Some(Found::Both(s)),
                    Some((dir, Look::Game)) => {
                        let known = self.games.iter().position(|g| g.dir == dir).map(Some).or_else(|| (dir == crate::game::prefs::main_root()).then_some(None));
                        self.own.found = Some(Found::Game(dir, known));
                    }
                    Some((dir, Look::Neither)) => self.own.found = Some(Found::Neither(dir)),
                    None => {}
                }
            }
            Msg::Read(round, s) if round == self.own.round => {
                if s.is_none() {
                    self.own.answer = None; // no server to ask: no Answer or Report will follow
                }
                self.own.server = s.map(|s| *s);
            }
            Msg::Report(round, root, r, done) => {
                self.told_after(&root, &r);
                if round == self.own.round {
                    self.own.report = Some((*r, done));
                    self.own.reads += 1;
                }
            }
            Msg::Answer(round, st, held) if round == self.own.round => self.own.answer = Some(Answer::Got(st, held)),
            Msg::Read(..) | Msg::Answer(..) => {}
            Msg::Held(s, titles, fixes, held) => {
                self.own.holding = false;
                if self.own_running(&s, held) {
                    self.ask.open = Some(Confirm { fixes, each: titles, ..crate::running_ask(&s) });
                } else if titles.is_empty() {
                    let game = self.game_at(Some(*s), &fixes);
                    self.enqueue(game, fixes);
                } else {
                    self.enqueue_each(Some(*s), None, titles.into_iter().zip(fixes).collect());
                }
            }
        }
    }

    /// A server's folder joins the list (kept in the settings) and is shown.
    fn own_add(&mut self, dir: PathBuf) {
        self.own.found = None;
        if !self.own.list.contains(&dir) {
            self.own.list.push(dir.clone());
            save(&self.root, &self.own.list);
        }
        self.own_read(dir);
    }

    /// At the end of the frame: the system's window for a folder, if a button asked for it. It waits for the player
    /// off the window's thread, and what was picked is looked at there too.
    pub(crate) fn own_pick(&mut self, frame: &eframe::Frame) {
        if self.own.pick != Pick::Want {
            return;
        }
        self.own.pick = Pick::Open;
        let start = self.own.shown.as_ref().and_then(|d| d.parent()).map_or_else(crate::share::pack::downloads_dir, PathBuf::from);
        let picker = crate::os::Picker::new(Some(frame), &t!("own_server-pick"), &start, &[]);
        self.spawn(move || crate::Msg::Own(Msg::Picked(picker.folder().map(|d| {
            let l = look(&d);
            (d, l)
        }))));
    }

    /// The page: the head, the servers to choose from, then the one shown.
    pub(crate) fn own_page(&mut self, ui: &mut egui::Ui) {
        if sub_page_head(ui, Icon::Server, &t!("own_server-title"), &t!("own_server-about")) {
            self.sub_back();
        }
        // Still in the works: said under the head, a pill and what it means.
        ui.horizontal_wrapped(|ui| {
            pill(ui, &t!("common-beta"), BLUE.gamma_multiply(0.22), ui.visuals().strong_text_color());
            hint(ui, &t!("common-beta.text"));
        });
        ui.add_space(8.0);
        page_width(ui, PAGE_MAX);
        let mut go = None;
        let picking = self.own.pick != Pick::No;
        if let Some(f) = &self.own.found {
            go = found_card(ui, f).or(go);
            ui.add_space(8.0);
        }
        if self.own.list.is_empty() {
            card(ui, |ui| {
                ui.label(RichText::new(t!("own_server-empty")).strong());
                term::text(ui, &t!("own_server-empty.text"), |r| r);
                ui.add_space(6.0);
                if ui.add_enabled(!picking, green_button(Icon::Folder, 16.0, t!("own_server-add-first"))).clicked() {
                    go = Some(Go::Add);
                }
            });
        } else {
            go = self.own_chooser(ui, picking).or(go);
            ui.add_space(8.0);
            go = self.own_shown(ui).or(go);
            go = self.own_notes(ui).or(go);
        }
        if let Some(g) = go {
            self.own_go(g);
        }
    }

    /// The servers added, one chip each, and the buttons to add another one or take this one off the list.
    fn own_chooser(&self, ui: &mut egui::Ui, picking: bool) -> Option<Go> {
        let mut go = None;
        ui.horizontal_wrapped(|ui| {
            for dir in &self.own.list {
                let name = dir.file_name().map_or_else(|| dir.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned());
                let chip = chip_icon(ui, self.own.shown.as_ref() == Some(dir), Some(Icon::Server), name).tip(dir.to_string_lossy().into_owned());
                if chip.clicked() && self.own.shown.as_ref() != Some(dir) {
                    go = Some(Go::Show(dir.clone()));
                }
            }
            if ui.add_enabled(!picking, Button::new((crate::ui::icons::atom(Icon::Plus, 14.0), t!("own_server-add")))).tip(t!("own_server-add.tip")).clicked() {
                go = Some(Go::Add);
            }
            if self.own.shown.is_some() && crate::ui::small_button(ui, t!("own_server-forget")).tip(t!("own_server-forget.tip")).clicked() {
                go = Some(Go::Forget);
            }
        });
        go
    }

    /// The server shown: its card, what holds it back, its mods against the game's.
    fn own_shown(&mut self, ui: &mut egui::Ui) -> Option<Go> {
        let Some(s) = &self.own.server else {
            return match &self.own.shown {
                // Read, and no server there now (moved, or removed by hand).
                Some(dir) if !matches!(self.own.answer, Some(Answer::Asking)) || self.own.report.is_some() => {
                    tinted(ui, *ORANGE, |ui| point(ui, ORANGE, t!("own_server-gone", folder = dir.to_string_lossy().into_owned())));
                    None
                }
                _ => {
                    waiting(ui, &t!("own_server-reading"));
                    None
                }
            };
        };
        let configs = self.own.report.as_ref().is_some_and(|(r, _)| !r.configs.is_empty());
        let held = self.queue.busy_with(&s.root);
        let mut go = server_card(ui, s, self.own.answer.as_ref(), held, configs, self.own.report.is_some());
        // The comparison: made again when the game or the server was looked at anew.
        if let (Some((sr, _)), Some(mine)) = (&self.own.report, &self.report)
            && self.own.pair.as_ref().is_none_or(|(a, b, _)| (*a, *b) != (self.scans, self.own.reads))
        {
            self.own.pair = Some((self.scans, self.own.reads, pair::compare(mine, sr)));
        }
        let Some((sr, full)) = &self.own.report else {
            waiting(ui, &t!("own_server-checking"));
            return go;
        };
        if idle_mods(sr) {
            term::point(ui, ORANGE, &t!("own_server-mods-idle"), |r| r);
        }
        ui.add_space(8.0);
        go = problems(ui, sr, held).or(go);
        if s.engine.plugins() {
            return plugins_part(ui, sr, held, &mut self.own.checked).or(go);
        }
        let Some(mine) = &self.report else { return go };
        if mine.profile.unconfirmed {
            point(ui, ORANGE, t!("scan-choose-game"));
            return go;
        }
        if let Some(it) = mine.busy_mod().or_else(|| sr.busy_mod()) {
            point(ui, ORANGE, t!("scan-unread", file = &it.file));
            return go;
        }
        let running = self.own.running();
        let pair = self.own.pair.as_ref().map(|(_, _, p)| p);
        if let Some(p) = pair {
            go = verdict_card(ui, s, sr, mine, p, running, held, *full).or(go);
            ui.add_space(8.0);
            groups(ui, p, mine, sr);
        }
        go
    }

    /// What nothing is wrong with, under all the rest.
    fn own_notes(&self, ui: &mut egui::Ui) -> Option<Go> {
        let (s, (r, _)) = (self.own.server.as_ref()?, self.own.report.as_ref()?);
        notes(ui, r, self.queue.busy_with(&s.root))
    }

    fn own_go(&mut self, g: Go) {
        let at = self.own.server.clone();
        match g {
            Go::Add => self.own.pick = Pick::Want,
            Go::Show(dir) => self.own_read(dir),
            Go::Forget => {
                // Off the list only: the folder and its files stay as they are.
                if let Some(dir) = self.own.shown.take() {
                    self.own.list.retain(|d| *d != dir);
                    save(&self.root, &self.own.list);
                    self.own.server = None;
                    match self.own.list.first().cloned() {
                        Some(d) => self.own_read(d),
                        None => self.own.report = None,
                    }
                }
            }
            Go::Again => {
                if let Some(d) = self.own.shown.clone() {
                    self.own_read(d);
                }
            }
            Go::World => {
                if let Some(s) = &at {
                    self.open_server_world(s);
                }
            }
            Go::Folder => {
                if let Some(s) = &at {
                    crate::os::open(&s.root);
                }
            }
            Go::Open(path) => crate::os::open(&path),
            Go::History => self.open_history_at(at),
            Go::Eula => self.ctx.open_url(egui::OpenUrl::new_tab(EULA)),
            Go::Fix(fix) => self.request_at(at, vec![*fix]),
            Go::Fixes(fixes) => self.request_at(at, fixes),
            Go::Settings(target) => self.open_tune_in(at, target),
            Go::ToServer => self.own_to_server(),
            Go::ToGame => self.own_to_game(),
            Go::Share => self.sub_page(Tab::Share),
            Go::AsServer => {
                if let Some(Found::Both(s)) = self.own.found.take() {
                    self.own_add(s.root);
                }
            }
            Go::AsGame(game) => {
                self.own.found = None;
                self.switch_game(game);
                self.tab = Tab::Home;
            }
            Go::Dismiss => self.own.found = None,
        }
    }

    /// «Сделать как у меня»: the plan with its ticks, in a window, run in the server's folder.
    fn own_to_server(&mut self) {
        let (Some(s), Some((sr, _)), Some(mine), Some((_, _, p))) = (&self.own.server, &self.own.report, &self.report, &self.own.pair) else { return };
        let (choices, kept) = pair::to_server(p, mine, sr);
        if choices.is_empty() {
            self.log.push(t!("own_server-nothing"));
            return;
        }
        let notes = vec![t!("own_server-to-server.note", name = s.name())];
        self.ask.open = Some(Confirm { title: t!("own_server-to-server"), ok: t!("own_server-to-server.ok"), notes, choices, kept, at: Some(s.clone()), ..Default::default() });
    }

    /// «Взять себе»: the server's mods the game lacks, and its newer versions, into the game shown.
    fn own_to_game(&mut self) {
        let (Some(s), Some((sr, _)), Some(mine), Some((_, _, p))) = (&self.own.server, &self.own.report, &self.report, &self.own.pair) else { return };
        let choices = pair::to_game(p, mine, sr);
        if choices.is_empty() {
            self.log.push(t!("own_server-nothing"));
            return;
        }
        let notes = vec![t!("own_server-to-game.note", name = s.name())];
        self.ask.open = Some(Confirm { title: t!("own_server-to-game"), ok: t!("own_server-to-game.ok"), notes, choices, ..Default::default() });
    }
}

/// Mods lie in the folder of a server that surely loads none.
fn idle_mods(r: &Report) -> bool {
    r.profile.plain() && r.items.iter().any(|it| it.kind == Kind::Mod && it.enabled)
}

/// What to say of a folder that is not just a server, with its buttons.
fn found_card(ui: &mut egui::Ui, f: &Found) -> Option<Go> {
    let mut go = None;
    tinted(ui, *ORANGE, |ui| {
        match f {
            Found::Game(dir, known) => {
                point(ui, ORANGE, RichText::new(t!("own_server-is-game")).strong());
                term::text(ui, &t!("own_server-is-game.text", folder = dir.to_string_lossy().into_owned()), |r| r);
                ui.horizontal_wrapped(|ui| {
                    if let Some(game) = known
                        && ui.button(t!("own_server-as-game")).clicked()
                    {
                        go = Some(Go::AsGame(*game));
                    }
                    if ui.button(t!("common-close")).clicked() {
                        go = Some(Go::Dismiss);
                    }
                });
            }
            Found::Neither(dir) => {
                point(ui, ORANGE, RichText::new(t!("own_server-not-server")).strong());
                term::text(ui, &t!("own_server-not-server.text", folder = dir.to_string_lossy().into_owned()), |r| r);
                if ui.button(t!("common-close")).clicked() {
                    go = Some(Go::Dismiss);
                }
            }
            Found::Both(s) => {
                point(ui, ORANGE, RichText::new(t!("own_server-both")).strong());
                term::text(ui, &t!("own_server-both.text", folder = s.root.to_string_lossy().into_owned()), |r| r);
                ui.horizontal_wrapped(|ui| {
                    if primary(ui, true, &t!("own_server-both.ok"), ACCENT).clicked() {
                        go = Some(Go::AsServer);
                    }
                    if ui.button(t!("common-cancel")).clicked() {
                        go = Some(Go::Dismiss);
                    }
                });
            }
        }
    });
    go
}

/// The server's card: its name and folder, what runs it, whether it is running, its EULA, and its buttons.
/// `configs`: its mods have settings files; `read`: its mods are known, whose blocks and achievements its world shows.
fn server_card(ui: &mut egui::Ui, s: &Server, answer: Option<&Answer>, busy: bool, configs: bool, read: bool) -> Option<Go> {
    let mut go = None;
    card(ui, |ui| {
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(s.name()).size(18.0).strong());
                    ui.label(RichText::new(s.root.to_string_lossy()).small().weak());
                });
            },
            |ui| match answer {
                None | Some(Answer::Asking) => {
                    crate::ui::spinner(ui);
                }
                Some(Answer::Got(st, held)) => {
                    let (text, color) = if st.is_some() || *held { (t!("own_server-on"), *GREEN) } else { (t!("own_server-off"), ui.visuals().weak_text_color()) };
                    pill(ui, &text, color.gamma_multiply(0.22), color);
                }
            },
        );
        ui.add_space(4.0);
        let what = match (s.engine.title(), s.profile.loader_ver.as_str(), s.profile.mc.as_str()) {
            (_, _, "") => t!("own_server-runs-unknown", engine = s.engine.title()),
            ("", _, mc) => t!("own_server-runs-vanilla", mc = mc),
            (e, "", mc) => t!("own_server-runs-plain", engine = e, mc = mc),
            (e, v, mc) => t!("own_server-runs", engine = e, version = v, mc = mc),
        };
        point(ui, ui.visuals().weak_text_color(), what);
        match answer {
            Some(Answer::Got(Some(st), _)) => {
                term::point(ui, *GREEN, &t!("own_server-answers", address = s.address(), online = st.online, max = st.max), |r| r);
                hint(ui, &t!("own_server-answers.note"));
            }
            Some(Answer::Got(None, true)) => point(ui, *GREEN, t!("own_server-held")),
            Some(Answer::Got(None, false)) => term::point(ui, ui.visuals().weak_text_color(), &t!("own_server-silent", address = s.address()), |r| r),
            _ => {}
        }
        // The EULA: the server stops at once without it. Modivi never agrees to it for the player.
        if s.eula != Some(true) {
            ui.add_space(4.0);
            let text = if s.eula.is_none() { t!("own_server-eula-none") } else { t!("own_server-eula-false") };
            term::point(ui, ORANGE, &text, |r| r);
            ui.horizontal_wrapped(|ui| {
                ui.add_space(16.0);
                if ui.button((crate::ui::icons::atom(Icon::Out, 14.0), t!("own_server-eula-read"))).tip(EULA).clicked() {
                    go = Some(Go::Eula);
                }
                if s.eula.is_some() && ui.button(t!("own_server-eula-open")).tip(t!("own_server-eula-open.tip")).clicked() {
                    go = Some(Go::Open(s.root.join("eula.txt")));
                }
            });
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if s.world.is_some() && ui.add_enabled(read, Button::new((crate::ui::icons::atom(Icon::Map, 14.0), t!("own_server-world")))).tip(t!("own_server-world.tip")).clicked() {
                go = Some(Go::World);
            }
            if ui.add_enabled(!busy, Button::new((crate::ui::icons::atom(Icon::Refresh, 14.0), t!("own_server-again")))).tip(t!("own_server-again.tip")).clicked() {
                go = Some(Go::Again);
            }
            if ui.button((crate::ui::icons::atom(Icon::Folder, 14.0), t!("own_server-folder"))).clicked() {
                go = Some(Go::Folder);
            }
            if ui.button((crate::ui::icons::atom(Icon::Clock, 14.0), t!("own_server-history"))).tip(t!("own_server-history.tip")).clicked() {
                go = Some(Go::History);
            }
            // A plugin server's plugins have their settings on their rows; a mod server's mods, in the list with its own files.
            let (shown, tip) = if s.engine.plugins() { (!s.settings.is_empty(), t!("own_server-settings.tip")) } else { (!s.settings.is_empty() || configs, t!("own_server-settings.mods")) };
            if shown && ui.button((crate::ui::icons::atom(Icon::Sliders, 14.0), t!("own_server-settings"))).tip(tip).clicked() {
                go = Some(Go::Settings(if s.engine.plugins() { Target::Mod { name: s.name(), jar: None, files: s.settings.clone() } } else { Target::All }));
            }
        });
    });
    go
}

/// The server's own problems, each with its button: the same checks as the game's, with the server's side.
fn problems(ui: &mut egui::Ui, r: &Report, busy: bool) -> Option<Go> {
    let list = crate::game::causes::problems(r);
    if list.is_empty() {
        return None;
    }
    let mut go = None;
    section(ui, Icon::Alert, &t!("own_server-problems", n = list.len()));
    for (k, c) in list.iter().enumerate() {
        let color = if c.level() == Level::Error { *RED } else { *ORANGE };
        let card = |ui: &mut egui::Ui| match c.one() {
            Some(i) => told(ui, color, i, busy),
            None => told_together(ui, color, c, &Said::of(r, c), busy),
        };
        go = ui.push_id(("problem", k), card).inner.or(go.take());
    }
    ui.add_space(8.0);
    go
}

/// The client-side mods in the server's folder that its loader leaves out by itself: they hold nothing back, and are
/// said in a group like the others. Many (a whole client pack put there) wait folded.
fn notes(ui: &mut egui::Ui, r: &Report, busy: bool) -> Option<Go> {
    let list: Vec<_> = r.issues.iter().filter(|i| i.level == Level::Info && matches!(i.cause, Some(Cause::Note(Note::Server, _)))).collect();
    if list.is_empty() {
        return None;
    }
    let head = RichText::new(t!("own_server-group-notes", n = list.len())).strong();
    let rows = |ui: &mut egui::Ui| {
        let mut go = None;
        for (k, i) in list.iter().enumerate() {
            go = ui.push_id(k, |ui| told(ui, ui.visuals().weak_text_color(), i, busy)).inner.or(go.take());
        }
        go
    };
    egui::CollapsingHeader::new(head).id_salt(("own-group", "notes")).default_open(list.len() <= 5).show(ui, rows).body_returned.flatten()
}

/// What a check says, and its button under it.
fn told(ui: &mut egui::Ui, color: Color32, i: &Issue, busy: bool) -> Option<Go> {
    point(ui, color, i.text.as_str());
    let (label, fix) = i.fix.as_ref()?;
    let row = ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.add_enabled(!busy, Button::new(label.as_str())).clicked()
    });
    row.inner.then(|| Go::Fix(Box::new(fix.clone())))
}

/// The same of several problems that one button mends.
fn told_together(ui: &mut egui::Ui, color: Color32, c: &Card, said: &Said, busy: bool) -> Option<Go> {
    point(ui, color, said.title.as_str());
    let row = ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.vertical(|ui| {
            if !said.line.is_empty() {
                term::explained(ui, &said.line, |t| t.weak(), |id| (id == "pages-rest").then(|| said.names.clone()));
            }
            let label = said.button.as_deref()?;
            let b = ui.add_enabled(!busy, Button::new(label));
            b.ctx.accesskit_node_builder(b.id, |n| n.set_description(said.whole.as_str()));
            b.clicked().then(|| Go::Fixes(c.fixes().into_iter().cloned().collect()))
        }).inner
    });
    row.inner
}

/// One line saying whether friends with the player's game get in, the game against the server, and the buttons that
/// make them agree.
#[allow(clippy::too_many_arguments)] // all of it is what the card says; a struct would only carry it here
fn verdict_card(ui: &mut egui::Ui, s: &Server, sr: &Report, mine: &Report, p: &Pair, running: bool, busy: bool, full: bool) -> Option<Go> {
    let mut go = None;
    let (theirs, ours) = (&sr.profile, &mine.profile);
    // Another game version or loader: the mods would not run there, so nothing is copied until they agree.
    let apart = (!theirs.mc.is_empty() && theirs.mc != ours.mc) || theirs.loader != ours.loader;
    let (color, head) = if apart {
        (*RED, t!("own_server-verdict-game"))
    } else if !p.joins() {
        (*RED, t!("own_server-verdict-out"))
    } else if !p.other.is_empty() {
        (*ORANGE, t!("own_server-verdict-maybe", n = p.other.len()))
    } else {
        (*GREEN, t!("own_server-verdict-in"))
    };
    tinted(ui, color, |ui| {
        term::point(ui, color, &head, |r| r.strong());
        if apart {
            term::text(ui, &t!("own_server-game-apart", server = theirs.label(), mine = ours.label()), |r| r);
            hint(ui, &if s.engine.loader().is_empty() { t!("own_server-loader-none") } else { t!("own_server-loader-where", engine = s.engine.title()) });
        } else {
            let counts = [
                (p.not_on_server.len(), t!("own_server-count-not-on-server", n = p.not_on_server.len())),
                (p.not_mine.len(), t!("own_server-count-not-mine", n = p.not_mine.len())),
                (p.other.len(), t!("own_server-count-other", n = p.other.len())),
            ];
            for (_, text) in counts.into_iter().filter(|(n, _)| *n > 0 && !p.joins()) {
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    bullet(ui, color);
                    ui.add(egui::Label::new(text).wrap());
                });
            }
            ui.label(RichText::new(t!("own_server-mine", game = ours.label())).small().weak());
        }
        if !full {
            hint(ui, &t!("own_server-asking-modrinth"));
        }
        ui.add_space(6.0);
        let can = full && !apart && !busy;
        ui.horizontal_wrapped(|ui| {
            let to = primary(ui, can && !running, &t!("own_server-to-server"), ACCENT);
            let tip = if running { t!("own_server-running.note") } else { t!("own_server-to-server.tip") };
            if to.tip(tip.as_str()).on_disabled_hover_text(tip.as_str()).clicked() {
                go = Some(Go::ToServer);
            }
            if ui.add_enabled(can, Button::new((crate::ui::icons::atom(Icon::Down, 14.0), t!("own_server-to-game")))).tip(t!("own_server-to-game.tip")).clicked() {
                go = Some(Go::ToGame);
            }
            if ui.button((crate::ui::icons::atom(Icon::Share, 14.0), t!("own_server-share"))).tip(t!("own_server-share.tip")).clicked() {
                go = Some(Go::Share);
            }
        });
        if running && !apart {
            hint(ui, &t!("own_server-running.note"));
        }
    });
    go
}

/// A plugin server's plugins, a row each: its tick, its switch, its name and version, and its buttons (update, its
/// settings, remove); over them, updating all of them at once, and what to do with the ones ticked (as in the lists of
/// mods: switch them on or off, update them, remove them).
fn plugins_part(ui: &mut egui::Ui, r: &Report, busy: bool, checked: &mut std::collections::HashSet<PathBuf>) -> Option<Go> {
    let mut go = None;
    let list: Vec<usize> = (0..r.items.len()).filter(|&i| r.items[i].kind == Kind::Plugin).collect();
    section(ui, Icon::Cube, &t!("own_server-plugins", n = list.len()));
    if list.is_empty() {
        hint(ui, &t!("own_server-plugins-none"));
        return None;
    }
    let updates: Vec<Fix> =
        r.items.iter().filter(|it| it.kind == Kind::Plugin && it.enabled).filter_map(|it| Some(Fix::Update { kind: Kind::Plugin, old: it.path.clone(), new: it.update.clone()? })).collect();
    if !updates.is_empty() {
        let b = ui.add_enabled(!busy, green_button(Icon::Up, 15.0, t!("own_server-plugins-update-all", n = updates.len())));
        if b.tip(t!("own_server-plugins-update-all.tip")).clicked() {
            go = Some(Go::Fixes(updates));
        }
        ui.add_space(4.0);
    }
    // Ticks for several at once, where there are several.
    let ticks = list.len() > 1;
    if ticks {
        let mut fixes = Vec::new();
        ui.add_enabled_ui(!busy, |ui| crate::screens::lists::bulk_bar(ui, r, &list, &mut fixes, checked, true));
        if !fixes.is_empty() {
            go = Some(Go::Fixes(fixes));
        }
        ui.add_space(4.0);
    }
    let known = r.online.as_deref() == Some("");
    for &i in &list {
        let it = &r.items[i];
        ui.push_id(i, |ui| {
            card(ui, |ui| {
                let (left, right) = egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        let mut go = None;
                        if ticks {
                            let mut on = checked.contains(&it.path);
                            let t = tick(ui, &mut on, "");
                            crate::ui::name_for_reader(&t, || it.name().to_string());
                            if t.changed() {
                                if on {
                                    checked.insert(it.path.clone());
                                } else {
                                    checked.remove(&it.path);
                                }
                            }
                        }
                        if switch(ui, it.enabled, !busy, it.name()).tip(if it.enabled { t!("own_server-plugin-is-on") } else { t!("own_server-plugin-is-off") }).clicked() {
                            go = Some(Go::Fix(Box::new(Fix::Toggle { kind: Kind::Plugin, path: it.path.clone(), on: !it.enabled })));
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(it.name()).strong());
                            let mut more = vec![it.local.version.clone()];
                            if it.local.loaders.iter().any(|l| l == "paper") {
                                more.push(t!("own_server-plugin-for-paper"));
                            }
                            if known && !it.local.busy && it.current.is_none() && it.local.problem.is_empty() {
                                more.push(t!("own_server-plugin-not-on-modrinth"));
                            }
                            more.retain(|m| !m.is_empty());
                            ui.label(RichText::new(more.join(" · ")).small().weak());
                        });
                        go
                    },
                    |ui| {
                        let mut go = None;
                        let remove = ui.add_enabled(!busy, Button::new(t!("scan-fix-remove")));
                        crate::ui::name_for_reader(&remove, || t!("common-pick", group = it.name(), choice = t!("scan-fix-remove").as_str()));
                        if remove.clicked() {
                            go = Some(Go::Fix(Box::new(Fix::Backup(it.path.clone()))));
                        }
                        let files: Vec<std::path::PathBuf> = r.configs.iter().filter(|c| c.owner == Some(i)).map(|c| c.path.clone()).collect();
                        if !files.is_empty() {
                            let b = ui.button((crate::ui::icons::atom(Icon::Sliders, 14.0), t!("own_server-plugin-settings")));
                            crate::ui::name_for_reader(&b, || t!("common-pick", group = it.name(), choice = t!("own_server-plugin-settings").as_str()));
                            if b.clicked() {
                                go = Some(Go::Settings(Target::Mod { name: it.name().to_string(), jar: None, files }));
                            }
                        }
                        if let Some(u) = it.update.as_ref().filter(|_| it.enabled) {
                            let b = ui.add_enabled(!busy, green_button(Icon::Up, 14.0, t!("own_server-plugin-update", version = &u.version)));
                            crate::ui::name_for_reader(&b, || t!("common-pick", group = it.name(), choice = t!("own_server-plugin-update", version = &u.version).as_str()));
                            if b.clicked() {
                                go = Some(Go::Fix(Box::new(Fix::Update { kind: Kind::Plugin, old: it.path.clone(), new: u.clone() })));
                            }
                        }
                        go
                    },
                );
                if let Some(g) = left.or(right) {
                    go = Some(g);
                }
            });
        });
    }
    go
}

/// The mods by who needs them, each group folded under its heading with how many are in it.
fn groups(ui: &mut egui::Ui, p: &Pair, mine: &Report, sr: &Report) {
    let (g, s) = (&mine.items, &sr.items);
    let both = p.same.len() + p.other.len() + p.not_on_server.len() + p.not_mine.len();
    group(ui, "both", &t!("own_server-group-both", n = both), &t!("own_server-group-both.text"), |ui| {
        for &(i, k) in &p.other {
            point(ui, ORANGE, t!("own_server-row-other", name = g[i].name(), mine = &g[i].local.version, theirs = &s[k].local.version));
        }
        for &i in &p.not_on_server {
            point(ui, RED, t!("own_server-row-not-on-server", name = g[i].name()));
        }
        for &k in &p.not_mine {
            point(ui, RED, t!("own_server-row-not-mine", name = s[k].name()));
        }
        if !p.same.is_empty() {
            let names: Vec<&str> = p.same.iter().map(|&(i, _)| g[i].name()).collect();
            point(ui, GREEN, t!("own_server-row-same", n = names.len(), names = short_list(&names, 12)));
        }
    });
    let names = |list: &[usize], items: &[crate::game::model::Item]| -> String {
        let n: Vec<&str> = list.iter().map(|&k| items[k].name()).collect();
        short_list(&n, 40)
    };
    if !p.server_only.is_empty() {
        group(ui, "server", &t!("own_server-group-server", n = p.server_only.len()), &t!("own_server-group-server.text"), |ui| {
            ui.add(egui::Label::new(names(&p.server_only, s)).wrap());
        });
    }
    if !p.game_only.is_empty() || !p.extra.is_empty() {
        group(ui, "game", &t!("own_server-group-game", n = p.game_only.len() + p.extra.len()), &t!("own_server-group-game.text"), |ui| {
            for &k in &p.extra {
                if sr.profile.skips(&s[k].local) {
                    term::point(ui, ui.visuals().weak_text_color(), &t!("own_server-row-skipped", name = s[k].name()), |r| r);
                } else {
                    term::point(ui, ORANGE, &t!("own_server-row-extra", name = s[k].name()), |r| r);
                }
            }
            if !p.game_only.is_empty() {
                ui.add(egui::Label::new(names(&p.game_only, g)).wrap());
            }
        });
    }
    if !p.unsure_mine.is_empty() || !p.unsure_theirs.is_empty() {
        group(ui, "unsure", &t!("own_server-group-unknown", n = p.unsure_mine.len() + p.unsure_theirs.len()), &t!("own_server-group-unknown.text"), |ui| {
            for &i in &p.unsure_mine {
                point(ui, ui.visuals().weak_text_color(), t!("own_server-row-unsure-mine", name = g[i].name()));
            }
            for &k in &p.unsure_theirs {
                point(ui, ui.visuals().weak_text_color(), t!("own_server-row-unsure-theirs", name = s[k].name()));
            }
        });
    }
}

/// A group of the comparison: folded, its heading with the count, a line about it, then its rows.
fn group(ui: &mut egui::Ui, id: &str, head: &str, about: &str, rows: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(RichText::new(head).strong()).id_salt(("own-group", id)).show(ui, |ui| {
        hint(ui, about);
        ui.add_space(2.0);
        rows(ui);
    });
}

#[test]
fn a_missing_server_finishes_reading() {
    let ctx = egui::Context::default();
    let root = crate::testkit::game_folder("gone-server");
    let mut app = App::before_check(&ctx, root.clone());
    app.own.shown = Some(root.join("missing"));
    app.own.round = 2;
    app.own.answer = Some(Answer::Asking);
    app.own_msg(Msg::Read(1, None));
    assert!(matches!(app.own.answer, Some(Answer::Asking)));
    app.own_msg(Msg::Read(2, None));
    assert!(app.own.answer.is_none() && app.own.server.is_none() && app.own.shown.is_some());
}

/// A client-side mod in a server's folder: where the loader leaves it out by itself, a calm line under the rest; where
/// it may stop the server, one of the problems. «Убрать» is there in both.
#[test]
fn a_client_mod_holds_back_only_a_server_that_loads_it() {
    use crate::{game::model::Profile, testkit};
    let ctx = egui::Context::default();
    let game = testkit::game_folder("client-mod-game");
    let mut app = App::before_check(&ctx, game.clone());
    let mut window = testkit::Window::new(&ctx, 900.0, 900.0);
    for (loader, ver, calm) in [("fabric", "0.20.1", true), ("quilt", "0.30.0", true), ("forge", "47.4.0", true), ("forge", "47.3.0", false), ("neoforge", "21.1.200", false)] {
        let profile = Profile { mc: "1.20.1".into(), loader: loader.into(), loader_ver: ver.into(), launcher: crate::game::model::SERVER.into(), ..Default::default() };
        let mut hud = testkit::item("server/mods/hud.jar", testkit::fabric("hud", "1.0"));
        (hud.local.env, hud.local.loaders) = ("client".into(), vec![loader.into()]);
        let mut r = Report { profile: profile.clone(), items: vec![hud], ..Default::default() };
        crate::game::scan::relations(&mut r);
        r.issues = crate::game::checks::check(&r, &Default::default()).0;
        let mine = Profile { launcher: String::new(), ..profile.clone() };
        app.report = Some(Report { profile: mine, ..Default::default() });
        app.scans += 1;
        app.own.show(Server { root: game.join("server"), profile, port: 25565, eula: Some(true), ..Default::default() }, r);
        app.tab = Tab::OwnServer;
        let tree = window.settle(&mut app);
        let has = |t: &str| testkit::node(&tree, t).is_some();
        assert_eq!((has(&t!("scan-client-skipped", name = "hud")), has(&t!("scan-client-only", name = "hud"))), (calm, !calm), "{loader} {ver}");
        assert_eq!((has(&t!("own_server-group-notes", n = 1)), has(&t!("own_server-problems", n = 1))), (calm, !calm), "{loader} {ver}");
        assert!(has(&t!("scan-fix-remove")), "{loader} {ver}");
        window.press(&mut app, &t!("own_server-group-game", n = 1));
        let tree = window.settle(&mut app);
        let line = |id: String| id.replace("](term-client-mod)", "").replace('[', "");
        let has = |t: String| testkit::node(&tree, &line(t)).is_some();
        assert_eq!((has(t!("own_server-row-skipped", name = "hud")), has(t!("own_server-row-extra", name = "hud"))), (calm, !calm), "{loader} {ver}");
        window.press(&mut app, &t!("own_server-group-game", n = 1));
    }
    let _ = std::fs::remove_dir_all(game);
}

/// The game's own server with mods in its folder says that it will not load them; one with Fabric does not, nor one
/// started by a jar Modivi does not know.
#[test]
fn a_server_without_a_loader_says_the_mods_stay_out() {
    use crate::testkit;
    let ctx = egui::Context::default();
    let game = testkit::game_folder("idle-mods-game");
    let root = testkit::temp("idle-mods-server");
    std::fs::write(root.join("server.properties"), "server-port=25565\n").unwrap();
    testkit::zip(&root.join("mods/a.jar"), &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"a","version":"1"}"#)]);
    let jar = |class: &str| testkit::zip(&root.join("server.jar"), &[("META-INF/MANIFEST.MF", &format!("Manifest-Version: 1.0\r\nMain-Class: {class}\r\n")), ("version.json", r#"{"id":"26.3"}"#)]);
    let mut app = App::before_check(&ctx, game.clone());
    let mut window = testkit::Window::new(&ctx, 900.0, 700.0);
    for (class, plain) in [("net.minecraft.bundler.Main", true), ("net.minecraft.server.MinecraftServer", true), ("org.example.Launcher", false)] {
        jar(class);
        let super::Look::Server(s) = look(&root) else { panic!("{class}") };
        assert_eq!((s.profile.mc.as_str(), s.profile.plain()), ("26.3", plain), "{class}");
        let r = crate::game::scan::scan_local(&root, &s.profile);
        (app.own.list, app.own.shown) = (vec![root.clone()], Some(root.clone()));
        (app.own.server, app.own.report, app.own.answer) = (Some(*s), Some((r, true)), Some(Answer::Got(None, false)));
        app.tab = Tab::OwnServer;
        let tree = window.settle(&mut app);
        let said = t!("own_server-mods-idle").replace("](term-loader)", "").replace('[', "");
        assert_eq!(testkit::node(&tree, &said).is_some(), plain, "{class}: {said}");
    }
    std::fs::create_dir_all(root.join("libraries/net/fabricmc/fabric-loader/0.20.1")).unwrap();
    let super::Look::Server(s) = look(&root) else { panic!() };
    assert!(!s.profile.plain());
    for d in [game, root] {
        let _ = std::fs::remove_dir_all(d);
    }
}
