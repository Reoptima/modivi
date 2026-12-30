//! «Что менял Modivi»: every batch of changes with what it did, when, and the room its backup takes; each can be
//! undone, or its backup deleted for good (asked in «Место на диске»'s window), one or several ticked at once. Also
//! the question before an undo.

#[path = "historyflow.rs"]
mod historyflow;

use crate::apply::{Clean, Fix};
use crate::game::changes::{self, Act, Batch, Gist, Part, Room, Undo, What};
use crate::game::model::{Item, Kind};
use changes::{ModChange, ModChanges};
use crate::screens::dialogs::{Asker, Confirm};
use crate::ui::*;
use crate::{App, Msg};
use eframe::egui::{self, Button, RichText, vec2};
use std::collections::HashSet;
use std::path::PathBuf;

/// The window's state; `App::history`.
#[derive(Default)]
pub struct History {
    open: bool,
    manage: bool,
    versions: ModChanges,
    list: Option<Vec<Entry>>, // None while it is read
    room: Option<Room>,       // the room the copies take, each file once, once counted
    read: u64,                // the newest reading asked for: an older one's answer is dropped
    at: Option<crate::own_server::Server>, // a server's history («Свой сервер»), not the game's
    picked: HashSet<PathBuf>, // the entries ticked, by their folder
    warned: Option<(Ticked, Vec<String>)>, // what undoing them warns of, until something of `Ticked` or the list changes
}

/// What a warning about the entries ticked was worked out from: them, the report (`App::scans`) and the language.
type Ticked = (HashSet<PathBuf>, u64, &'static str);

impl History {
    fn transition(&self, b: &Batch) -> Option<&(String, String)> {
        single(b, self.versions.get(&b.path)?.as_slice()).map(|m| &m.versions)
    }

    /// Whether the window is open (the tour waits for it).
    pub fn shown(&self) -> bool {
        self.open
    }

    /// An undo asked about here said yes: the window closes, as the change starts, and its ticks go.
    pub(crate) fn done(&mut self) {
        self.open = false;
        self.picked.clear();
    }

    /// Whether the entries are read, each with the room it takes.
    #[cfg(test)]
    pub fn sized(&self) -> bool {
        self.list.as_ref().is_some_and(|l| !l.is_empty() && l.iter().all(|e| e.size.is_some()))
    }
}

struct Entry {
    batch: Batch,
    when: String,      // its date and time on this computer's clock
    size: Option<u64>, // bytes its backup holds, once counted
    own: u64,          // of them, those only it holds: what deleting it frees
    with: Option<usize>, // another entry holding some of the same files, kept once (`changes::share`)
}

/// One entry's room: what its backup holds, what only it holds, and the entry it shares files with.
type Sized = (u64, u64, Option<usize>);

/// What a reading sends: first the batches, each with its local time; then the room each takes, in the same order,
/// and the room of them all (a batch in it by its place in the list).
pub enum Read {
    Versions(u64, ModChanges),
    List(u64, Vec<(Batch, i64)>),
    Sizes(u64, Vec<Sized>, Room),
}

/// One step of a batch, as a line under «Что именно».
pub(crate) fn step_text(s: &Undo) -> String {
    if s.dir == changes::INSTALL_STEP || s.dir == crate::launcher::others::MODRINTH_STEP {
        return t!("history-launcher");
    }
    if s.renamed {
        return match (&s.old, &s.new) {
            (Some(o), Some(_)) if o.ends_with(".disabled") => t!("history-step-on", file = o.trim_end_matches(".disabled")),
            (Some(o), Some(_)) => t!("history-step-off", file = o),
            _ => String::new(),
        };
    }
    match (&s.old, &s.new) {
        (Some(o), Some(n)) if o == n => t!("history-step-replaced", file = o),
        (Some(o), Some(n)) => t!("history-step-swapped", old = o, new = n),
        (Some(o), None) => t!("history-step-removed", file = o),
        (None, Some(n)) => t!("history-step-added", file = n),
        _ => String::new(),
    }
}

fn kind_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Mod => "mod",
        Kind::Pack => "pack",
        Kind::Shader => "shader",
        Kind::Datapack => "datapack",
        Kind::Plugin => "plugin",
    }
}

fn act_key(act: Act) -> &'static str {
    match act {
        Act::Updated => "updated",
        Act::Added => "added",
        Act::Removed => "removed",
        Act::Off => "off",
        Act::On => "on",
        Act::Changed => "changed",
    }
}

fn parts_text(parts: &[Part]) -> String {
    let word = |p: &Part| match p {
        Part::Mods => t!("history-part-mods"),
        Part::Packs => t!("history-part-packs"),
        Part::Shaders => t!("history-part-shaders"),
        Part::Datapacks => t!("history-part-datapacks"),
        Part::Plugins => t!("history-part-plugins"),
        Part::Worlds => t!("history-part-worlds"),
        Part::Settings => t!("history-part-settings"),
        Part::Options => t!("history-part-options"),
        Part::Launcher => t!("history-part-launcher"),
        Part::Other => t!("history-part-other"),
    };
    parts.iter().map(word).collect::<Vec<_>>().join(&t!("common-list-sep"))
}

/// A file by the name its mod (or pack) goes by, if the check of the game knows it; else by the file's.
fn shown_name(kind: Kind, file: &str, items: &[Item]) -> String {
    let base = file.strip_suffix(".disabled").unwrap_or(file);
    let found = items.iter().find(|it| it.kind == kind && it.path.file_name().is_some_and(|f| f.to_string_lossy().strip_suffix(".disabled").unwrap_or(&f.to_string_lossy()) == base));
    found.map_or_else(|| base.to_string(), |it| it.name().to_string())
}

/// The files of a batch of one kind by the names their mods go by (as one file is called), each once, as the batch
/// left them: switched off, by the name before.
fn names(kind: Kind, act: Act, steps: &[changes::Undo], items: &[Item]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in steps {
        let file = if act == Act::Off { s.old.as_ref() } else { s.new.as_ref().or(s.old.as_ref()) };
        if let Some(n) = file.map(|f| shown_name(kind, f, items)).filter(|n| !out.contains(n)) {
            out.push(n);
        }
    }
    out
}

/// How many names a line says before «и ещё N».
const NAMED: usize = 3;

/// What a batch touched, as words that go after «Возврат как было:». `name`: its one file's mod, as the file says it.
/// Several files of one kind say which, the first few by name («6 модов — Sodium, Lithium, Iris и ещё 3»).
fn subject(g: &Gist, steps: &[changes::Undo], items: &[Item], name: Option<&str>) -> String {
    match g {
        Gist::Trim { world } => t!("history-what-world", name = world), // undone: the world is as it was
        Gist::Files { kind, one: Some(file), .. } => {
            let shown = shown_name(*kind, file, items);
            let shown = if shown == file.strip_suffix(".disabled").unwrap_or(file) { name.map_or(shown, String::from) } else { shown };
            t!("history-what-file", kind = kind_key(*kind), name = shown)
        }
        Gist::Files { kind, act, n, .. } => {
            let names = names(*kind, *act, steps, items);
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            if names.is_empty() {
                t!("history-what-files", kind = kind_key(*kind), n = *n)
            } else {
                t!("history-what-files-named", kind = kind_key(*kind), n = *n, names = short_list(&names, NAMED))
            }
        }
        Gist::Settings(n) => t!("history-what-settings", n = *n),
        Gist::Options => t!("history-what-options"),
        Gist::Launcher => t!("history-what-launcher"),
        Gist::World { name, .. } => t!("history-what-world", name = name),
        Gist::Mixed { n, parts } => t!("history-what-mixed", n = *n, parts = parts_text(parts)),
    }
}

/// One change in words: «Sodium с 0.5.8 на 0.6.0», the game's memory with its numbers, or a name alone.
fn said_line(s: &changes::Said) -> String {
    match (s.name.is_empty(), s.from.is_empty() || s.to.is_empty()) {
        (true, false) => t!("history-said-memory", from = &s.from, to = &s.to),
        (false, false) => t!("history-said-version", name = &s.name, from = &s.from, to = &s.to),
        // Gone or switched off: by the version it was, «Fabric API 0.92»; come in: by its name.
        (false, true) if !s.from.is_empty() => format!("{} {}", s.name, s.from),
        _ => s.name.clone(),
    }
}

/// One change of an AI app in a line of its own: «Обновлено: Iris с 1.9.1 на 1.9.3». It switches mods off and never removes
/// them. `on`: this one was here and is switched on.
pub(crate) fn did_line(s: &changes::Said, on: bool) -> String {
    if !s.setting.is_empty() {
        let line = setting_line(s);
        return t!("history-settings-said", what = if s.name.is_empty() { t!("history-what-options-of", what = line) } else { t!("history-what-settings-of", name = &s.name, what = line) });
    }
    let act = match (s.from.is_empty(), s.to.is_empty()) {
        (false, false) => Act::Updated,
        (_, true) => Act::Off,
        _ if on => Act::On,
        _ => Act::Added,
    };
    t!("history-files", act = act_key(act), what = said_line(s))
}

/// A setting of the game's own (`options.txt`) as the window names it; the others by their key made readable.
pub(crate) fn option_name(key: &str) -> String {
    match key {
        "renderDistance" => t!("speed-distance"),
        "simulationDistance" => t!("history-option-simulation"),
        _ => crate::game::config::readable(key),
    }
}

/// One setting in words: «Кадры в секунду: 60 → 120»; by its name alone when it came or went.
fn setting_line(s: &changes::Said) -> String {
    match (s.from.is_empty(), s.to.is_empty()) {
        (false, false) => t!("history-said-setting", name = &s.setting, from = &s.from, to = &s.to),
        (true, false) => format!("{}: {}", s.setting, s.to),
        _ => s.setting.clone(),
    }
}

/// Whose settings a batch of settings changed, in their order, each with its settings' lines: as the batch said them
/// (the game's own under an empty name), or, for an older batch, the mods and packs by their files, without settings.
fn settings_said(b: &Batch, g: &Gist, items: &[Item]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    if !matches!(g, Gist::Settings(_) | Gist::Options) {
        return out;
    }
    let mut put = |name: &str, line: Option<String>| {
        let k = out.iter().position(|(n, _)| n == name).unwrap_or_else(|| { out.push((name.to_string(), Vec::new())); out.len() - 1 });
        out[k].1.extend(line);
    };
    if !b.said.is_empty() {
        for s in &b.said {
            put(&s.name, (!s.setting.is_empty()).then(|| setting_line(s)));
        }
    } else if let Gist::Settings(_) = g {
        let mods: Vec<usize> = (0..items.len()).filter(|&i| items[i].kind == Kind::Mod && !items[i].local.id.is_empty()).collect();
        let ids: Vec<(&str, &str)> = mods.iter().map(|&i| (items[i].local.id.as_str(), items[i].local.name.as_str())).collect();
        for s in &b.steps {
            let Some(file) = s.new.as_ref().or(s.old.as_ref()) else { continue };
            let name = if s.dir == "shaderpacks" {
                // A pack's settings lie beside it: «BSL.zip.txt».
                let pack = file.strip_suffix(".txt").unwrap_or(file);
                items.iter().find(|it| it.kind == Kind::Shader && it.path.file_name().is_some_and(|f| f.to_string_lossy() == pack)).map_or_else(|| pack.to_string(), |it| it.name().to_string())
            } else {
                let path = std::path::Path::new(&s.dir).join(file);
                match crate::game::config::owner(std::path::Path::new(""), &path, &ids) {
                    Some(k) => items[mods[k]].name().to_string(),
                    None => continue,
                }
            };
            put(&name, None);
        }
    }
    out
}

/// What a batch of settings changed: «настройки Sodium — Кадры в секунду: 60 → 120, Облака: да → нет и ещё 2» for one
/// mod (or the game's own), «настройки Sodium, Iris» for several. None: it does not say, nor do its files.
fn settings_what(b: &Batch, g: &Gist, items: &[Item]) -> Option<String> {
    let groups = settings_said(b, g, items);
    if let [(name, lines)] = &groups[..] && !lines.is_empty() {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        return Some(if name.is_empty() {
            t!("history-what-options-of", what = short_list(&lines, NAMED))
        } else {
            t!("history-what-settings-of", name = name, what = short_list(&lines, NAMED))
        });
    }
    let names: Vec<&str> = groups.iter().map(|(n, _)| n.as_str()).filter(|n| !n.is_empty()).collect();
    (!names.is_empty()).then(|| t!("history-what-settings-named", names = short_list(&names, NAMED)))
}

/// The changes of a batch with their versions, the first few («и ещё N»): as the batch said them (`changes::Said`), or,
/// for an older batch of mods, as their files tell (`ModChanges`, read for the history window). None: neither knows.
fn told(b: &Batch, g: &Gist, items: &[Item], mods: &[ModChange]) -> Option<String> {
    if matches!(g, Gist::Settings(_) | Gist::Options) {
        return settings_what(b, g, items);
    }
    let mut lines: Vec<String> = Vec::new();
    if !b.said.is_empty() {
        lines.extend(b.said.iter().map(said_line));
    } else if !mods.is_empty() && let Gist::Files { kind: Kind::Mod, act, .. } = g {
        for (index, s) in b.steps.iter().enumerate() {
            lines.push(match mods.iter().find(|m| m.index == index) {
                // `versions` is (now, before): the way back
                Some(m) => t!("history-said-version", name = if m.name.is_empty() { &m.id } else { &m.name }, from = &m.versions.1, to = &m.versions.0),
                None => names(Kind::Mod, *act, std::slice::from_ref(s), items).pop().unwrap_or_default(),
            });
        }
    }
    let mut seen = Vec::new();
    lines.retain(|l| !l.is_empty() && !seen.contains(l) && { seen.push(l.clone()); true });
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    (!lines.is_empty()).then(|| short_list(&lines, NAMED))
}

/// Why a batch was made, when it says so: the problems it mended, as the window told them then.
pub(crate) fn why(b: &Batch) -> Option<String> {
    let mut whys: Vec<&str> = Vec::new();
    for s in b.said.iter().filter(|s| !s.why.is_empty()) {
        if !whys.contains(&s.why.as_str()) {
            whys.push(&s.why);
        }
    }
    // «…можно убрать и ещё 2»: a sentence's own full stop is not left in the middle.
    if let [first, _, ..] = whys.as_mut_slice() {
        *first = first.trim_end_matches(['.', '。']);
    }
    (!whys.is_empty()).then(|| t!("history-why", why = short_list(&whys, 1)))
}

/// What a batch did, in one line: «Обновлено: 6 модов», «Обрезка мира «Дом»». `items`: the mods of the game,
/// to call one file by its mod's name (none at hand: by the file's).
pub(crate) fn headline(b: &Batch, items: &[Item]) -> String {
    headline_with(b, items, &[])
}

/// `headline` with the versions read for the history window (`ModChanges`), for a batch that does not say them itself:
/// «Обновлено: Sodium с 0.5.8 на 0.6.0, Lithium с 0.12 на 0.13 и ещё 3».
pub(crate) fn headline_with(b: &Batch, items: &[Item], mods: &[ModChange]) -> String {
    let g = changes::gist(&b.steps);
    let what = || told(b, &g, items, mods).unwrap_or_else(|| subject(&g, &b.steps, items, b.name.as_deref()));
    if b.what == What::Undo {
        return t!("history-undone", what = what());
    }
    if b.what == What::Rollback {
        return t!("history-rolled-back", what = what());
    }
    match &g {
        Gist::Files { act, .. } => t!("history-files", act = act_key(*act), what = what()),
        // Whose settings, and which with their values: «Изменены настройки Sodium — Кадры в секунду: 60 → 120».
        Gist::Settings(_) | Gist::Options if let Some(w) = settings_what(b, &g, items) => t!("history-settings-said", what = w),
        // The loader, the memory: what they were and are now, when the batch says so.
        Gist::Launcher if !b.said.is_empty() => t!("history-files", act = act_key(Act::Changed), what = what()),
        Gist::Trim { world } => t!("history-trim", world = world),
        Gist::Settings(n) => t!("history-settings", n = *n),
        Gist::Options => t!("history-options"),
        Gist::Launcher => t!("history-launcher"),
        Gist::World { name, act } => t!("history-world", act = act_key(*act), name = name),
        Gist::Mixed { n, parts } => t!("history-mixed", n = *n, parts = parts_text(parts)),
    }
}

/// The batch's mark beside its headline.
fn icon(b: &Batch) -> Icon {
    if b.what == What::Undo {
        return Icon::Undo;
    }
    match changes::gist(&b.steps) {
        Gist::Trim { .. } | Gist::World { .. } | Gist::Files { kind: Kind::Datapack, .. } => Icon::Map,
        Gist::Files { kind: Kind::Mod, .. } => Icon::Cube,
        Gist::Files { kind: Kind::Pack, .. } => Icon::Picture,
        Gist::Files { kind: Kind::Shader, .. } => Icon::Sun,
        Gist::Files { kind: Kind::Plugin, .. } => Icon::Server,
        Gist::Settings(_) => Icon::Sliders,
        Gist::Options => Icon::Keyboard,
        Gist::Launcher => Icon::Play,
        Gist::Mixed { .. } => Icon::Clock,
    }
}

/// «Что именно: 98 файлов», folded: every step, a line each.
fn files_fold(ui: &mut egui::Ui, b: &Batch, mods: &[ModChange], state: &mut egui::collapsing_header::CollapsingState) {
    state.show_body_unindented(ui, |ui| {
        ui.label(RichText::new(t!("history-what-exactly", n = b.steps.len())).weak());
        // Every setting changed, under its mod (the headline names the first few).
        for (name, lines) in settings_said(b, &changes::gist(&b.steps), &[]).iter().filter(|(_, l)| !l.is_empty()) {
            ui.strong(if name.is_empty() { t!("history-part-options") } else { name.clone() });
            for l in lines {
                ui.add(egui::Label::new(RichText::new(l).small()).wrap());
            }
        }
        for (index, s) in b.steps.iter().enumerate() {
            if b.steps.len() > 1 && let Some(m) = mods.iter().find(|m| m.index == index) {
                let name = if m.name.is_empty() { &m.id } else { &m.name };
                ui.strong(historyflow::detail(name, Some(&m.versions)));
            }
            ui.add(egui::Label::new(RichText::new(step_text(s)).small()).wrap());
        }
    });
}

/// What the buttons of an entry asked for.
enum Pick {
    Undo(usize),
    Delete(usize),
    Tick(usize, bool),
}

/// What the line over the list asked for, for the entries ticked.
enum Bulk {
    Mode,
    All(bool),
    Clear,
    Undo,
    Delete,
}

impl App {
    /// Opens «Что менял Modivi»; the batches are read in the background.
    pub(crate) fn open_history(&mut self) {
        self.open_history_at(None);
    }

    /// The same, for the game shown (None) or for a server's folder.
    pub(crate) fn open_history_at(&mut self, at: Option<crate::own_server::Server>) {
        self.history.manage = false;
        self.history.versions.clear();
        self.history.open = true;
        self.history.list = None;
        self.history.room = None;
        self.history.picked.clear();
        self.history.at = at;
        self.history_read();
    }

    /// The folder whose history is shown, and the last look at what is in it.
    fn history_of(&self) -> (std::path::PathBuf, &[Item]) {
        self.folder_of(self.history.at.as_ref())
    }

    /// The game shown (None) or a server's folder, and the last look at what is in it.
    fn folder_of(&self, at: Option<&crate::own_server::Server>) -> (std::path::PathBuf, &[Item]) {
        match at {
            Some(s) => (s.root.clone(), self.own.report().map_or(&[][..], |r| &r.items[..])),
            None => (self.root.clone(), self.report.as_ref().map_or(&[][..], |r| &r.items[..])),
        }
    }

    /// Reads the batches again while the window is open: a batch was done, or a backup deleted.
    pub(crate) fn history_changed(&mut self) {
        if self.history.open {
            self.history_read();
        }
    }

    fn history_read(&mut self) {
        self.history.read += 1;
        let (read, root, send) = (self.history.read, self.history_of().0, self.sender());
        std::thread::spawn(move || {
            let mut list = changes::batches(&root);
            let versions = changes::mod_versions(&root, &mut list);
            let paths: Vec<_> = list.iter().map(|b| b.path.clone()).collect();
            let list = list.into_iter().map(|mut b| {
                if b.name.is_none() { b.name = changes::one_name(&b); } // a file no more in the game is called by its mod's name
                let local = b.time as i64 + crate::os::local_offset(b.time);
                (b, local)
            });
            send(Msg::History(Read::List(read, list.collect())));
            send(Msg::History(Read::Versions(read, versions)));
            let room = Room::of(&paths);
            let sizes = (0..paths.len()).map(|k| (room.size(k), room.freed(|i| i == k), room.with(k))).collect();
            send(Msg::History(Read::Sizes(read, sizes, room)));
        });
    }

    pub(crate) fn history_msg(&mut self, r: Read) {
        match r {
            Read::Versions(read, versions) if read == self.history.read => self.history.versions = versions,
            Read::List(read, mut list) if read == self.history.read => {
                self.history.versions.clear();
                self.history.room = None;
                for (b, _) in &mut list {
                    if self.queue.running().is_some_and(|t| t.batch.as_ref() == Some(&b.path)) {
                        b.unfinished = false;
                    }
                }
                let when = |local: i64| crate::game::crash::when(&crate::game::crash::time_text(local));
                // A tick stays on an entry still there: one whose copy was deleted, or that was undone, is gone.
                self.history.picked.retain(|p| list.iter().any(|(b, _)| &b.path == p));
                self.history.warned = None;
                self.history.list = Some(list.into_iter().map(|(batch, local)| Entry { batch, when: when(local), size: None, own: 0, with: None }).collect());
            }
            Read::Sizes(read, sizes, room) if read == self.history.read => {
                for (e, (size, own, with)) in self.history.list.iter_mut().flatten().zip(sizes) {
                    (e.size, e.own, e.with) = (Some(size), own, with);
                }
                self.history.room = Some(room);
            }
            _ => {}
        }
    }

    pub(crate) fn history_window(&mut self, ctx: &egui::Context) {
        if !self.history.open {
            return;
        }
        // Not at every frame: with many mods and many entries ticked it takes longer than a frame.
        let lang = crate::i18n::current();
        if !self.history.warned.as_ref().is_some_and(|((picked, scans, at), _)| *scans == self.scans && *at == lang && *picked == self.history.picked) {
            let chosen: Vec<&Batch> = self.history.list.iter().flatten().map(|e| &e.batch).filter(|b| self.history.picked.contains(&b.path)).collect();
            let said = self.undo_warnings(&chosen);
            self.history.warned = Some(((self.history.picked.clone(), self.scans, lang), said));
        }
        let (root, items) = self.history_of();
        let (now, screen) = (crate::time::now(), ctx.content_rect().height());
        let (mut close, mut free, mut pick, mut bulk) = (false, false, None, None);
        let picked = &self.history.picked;
        let manage = self.history.manage;
        let title = if manage { historyflow::title() } else { t!("history-title") };
        let closed = dismissible(ctx, "history", (ctx.content_rect().width() - 76.0).clamp(270.0, 808.0), &title, |ui| {
            if !manage {
                ui.horizontal(|ui| {
                    if self.history.at.is_none() && let Some(p) = self.profile().filter(|p| !p.unconfirmed) {
                        hint(ui, &p.label());
                    }
                    ui.vertical(|ui| self.learning.inline(ui, super::tour::Advice::Undo));
                });
            }
            ui.add_space(6.0);
            match &self.history.list {
                None => waiting(ui, &t!("history-reading")),
                Some(list) if list.is_empty() => { ui.label(t!("history-empty")); }
                Some(list) => {
                    let n = picked.len();
                    let warnings = self.history.warned.as_ref().filter(|_| !manage).map_or(&[][..], |w| &w.1);
                    let room = self.history.room.as_ref();
                    ui.horizontal_wrapped(|ui| {
                        let mut all = n == list.len();
                        if tick(ui, &mut all, t!("common-bulk-all")).changed() {
                            bulk = Some(Bulk::All(all));
                        }
                        if ui.available_size_before_wrap().x > 670.0 { ui.add_space(96.0); }
                        if ui.button((icons::atom(if manage { Icon::Left } else { Icon::Folder }, 15.0), historyflow::mode(manage))).clicked() {
                            bulk = Some(Bulk::Mode);
                        }
                        if let Some(room) = room {
                            let total = t!("history-total", size = size_text(room.total()));
                            let measure = |s, style: egui::TextStyle| ui.painter().layout_no_wrap(s, style.resolve(ui.style()), *GREEN).size().x;
                            let button = if self.history.at.is_none() { measure(t!("history-free"), egui::TextStyle::Button) + ui.spacing().item_spacing.x } else { 0.0 };
                            let gap = ui.available_size_before_wrap().x - measure(total.clone(), egui::TextStyle::Small) - button - 1.0;
                            if gap > 0.0 { ui.add_space(gap); }
                            ui.label(RichText::new(total).small().weak());
                            free = self.history.at.is_none() && ui.add(Button::new(RichText::new(t!("history-free")).color(GREEN)).frame(false)).tip(t!("history-free.tip")).clicked();
                        }
                    });
                    ui.add_space(6.0);
                    // In a low window only a warning stands under the list: with the hint there one row of it was left.
                    let noted = !warnings.is_empty() || manage || screen > 480.0;
                    let reserve = ui.cursor().top() - ui.min_rect().top() + if !warnings.is_empty() { 225.0 } else if noted { 195.0 } else { 120.0 };
                    egui::ScrollArea::vertical().id_salt("history-list").max_height((screen - reserve).clamp(90.0, 500.0)).min_scrolled_height(60.0).roomy(ui, |ui| {
                        let origin = ui.cursor().top();
                        for (k, e) in list.iter().enumerate() {
                            let with = e.with.and_then(|j| list.get(j)).map(|o| o.when.as_str());
                            let row = Row { e, with, now, k, manage, picked: picked.contains(&e.batch.path), mods: self.history.versions.get(&e.batch.path).map_or(&[], Vec::as_slice), origin };
                            ui.scope_builder(egui::UiBuilder::new().scope_id(ui.make_persistent_id((&e.batch.path, manage))), |ui| {
                                if let Some(p) = entry(ui, row, items) {
                                    pick = Some(p);
                                }
                            });
                            ui.add_space(5.0);
                        }
                    });
                    ui.add_space(6.0);
                    let warning = !warnings.is_empty() || manage;
                    let note = if manage {
                        historyflow::danger()
                    } else if warning {
                        warnings.join("\n")
                    } else if self.history.versions.is_empty() {
                        t!("history-bulk-undo.tip")
                    } else {
                        historyflow::order()
                    };
                    if noted {
                        historyflow::notice(ui, &t!("history-hint"), &note, warning);
                        ui.add_space(6.0);
                    }
                    ui.separator();
                }
            }
            let n = picked.len();
            let mut clear = false;
            crate::ui::sides(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if let Some(list) = self.history.list.as_ref().filter(|l| !l.is_empty()) {
                        let room = self.history.room.as_ref();
                        let count = t!("common-bulk-picked", n = n);
                        let id = ui.scope_id().with("selection");
                        if changed(ui.ctx(), id, &n).is_some() { kick(ui.ctx(), id); }
                        let k = kicked(ui.ctx(), id, play(0.2)).map_or(1.0, ease);
                        let ink = mix(*GREEN, ui.visuals().text_color(), k);
                        ui.label(RichText::new(count).color(ink).strong()).tip(t!("history-bulk-hint"));
                        if manage && n > 0 && let Some(room) = room {
                            ui.label(size_text(room.freed(|i| picked.contains(&list[i].batch.path))));
                        }
                        if n > 0 && ui.button(t!("common-bulk-clear")).clicked() {
                            clear = true;
                        }
                    }
                });
            }, |ui| {
                let folder = icon_button(ui, Icon::Folder).tip(t!("history-folder"));
                name_for_reader(&folder, || t!("history-folder"));
                if folder.clicked() {
                    let dir = changes::backup_dir(&root);
                    let _ = std::fs::create_dir_all(&dir);
                    crate::os::open(&dir);
                }
                close = ui.button(t!("common-close")).clicked();
                if self.history.list.as_ref().is_some_and(Vec::is_empty) {
                    // nothing to undo or to delete: no button for it
                } else if manage {
                    let tip = if self.history.room.is_some() { t!("history-bulk-delete.tip") } else { t!("space-counting") };
                    if soft_button(ui, n > 0 && self.history.room.is_some(), Some(Icon::Trash), &t!("history-bulk-delete", n = n), RED).tip(tip).clicked() {
                        bulk = Some(Bulk::Delete);
                    }
                } else if primary(ui, n > 0, &t!("history-bulk-undo", n = n), ACCENT).tip(t!("history-bulk-undo.tip")).clicked() {
                    bulk = Some(Bulk::Undo);
                }
            });
            if clear { bulk = Some(Bulk::Clear); }
        });
        if closed || close {
            self.history.open = false;
        }
        if free {
            self.history.open = false;
            self.open_space();
        }
        match pick {
            Some(Pick::Undo(k)) => {
                let Some(b) = self.history.list.as_ref().and_then(|l| l.get(k)).map(|e| e.batch.clone()) else { return };
                // A shortcut must not bypass the warning shown when ticking this entry.
                if !self.undo_warnings(&[&b]).is_empty() && (self.history.picked.len() != 1 || !self.history.picked.contains(&b.path)) {
                    self.history.picked = [b.path].into();
                    ctx.request_repaint();
                } else {
                    self.undo_question(b, self.history.at.clone());
                    self.asked_here();
                }
            }
            Some(Pick::Delete(k)) => self.delete_question(k),
            Some(Pick::Tick(k, on)) => {
                if let Some(e) = self.history.list.as_ref().and_then(|l| l.get(k)) {
                    let path = e.batch.path.clone();
                    if on {
                        self.history.picked.insert(path);
                    } else {
                        self.history.picked.remove(&path);
                    }
                }
            }
            None => {}
        }
        match bulk {
            Some(Bulk::Mode) => {
                self.history.manage = !manage;
                self.history.picked.clear();
            }
            Some(Bulk::All(true)) => self.history.picked = self.history.list.iter().flatten().map(|e| e.batch.path.clone()).collect(),
            Some(Bulk::All(false) | Bulk::Clear) => self.history.picked.clear(),
            Some(Bulk::Undo) => self.undo_picked(),
            Some(Bulk::Delete) => self.delete_picked(),
            None => {}
        }
    }

    /// The entries ticked, by their place in the list (the newest first).
    fn picked(&self) -> Vec<usize> {
        let list = self.history.list.as_deref().unwrap_or_default();
        (0..list.len()).filter(|&k| self.history.picked.contains(&list[k].batch.path)).collect()
    }

    /// The question just opened is asked from this window: it stays under it with its ticks, and closes on «yes»
    /// (`Asker::History`). «Отмена» leaves it as it was.
    fn asked_here(&mut self) {
        if let Some(c) = self.ask.open.as_mut() {
            c.from = Asker::History;
        }
    }

    /// What worlds of the game shown lose when these changes, the newest first, are undone (the mods they brought go, the
    /// ones they updated go back), and these worlds.
    pub(crate) fn undo_losses(&self, chosen: &[&Batch]) -> (Vec<String>, Vec<crate::world::mods::World>) {
        let Some(r) = self.report.as_ref().filter(|_| chosen.iter().all(|b| b.path.starts_with(&self.root))) else { return Default::default() };
        let (gone, older) = crate::world::mods::brought(r, chosen);
        crate::world::mods::losses(r, &gone, &older)
    }

    pub(crate) fn undo_warnings(&self, chosen: &[&Batch]) -> Vec<String> {
        let mut warnings: Vec<String> = crate::world::copies_move::alone(chosen).into_iter().collect();
        let lost = self.undo_losses(chosen).0;
        if !lost.is_empty() {
            warnings.push(lost.join("\n"));
        }
        if chosen.iter().any(|b| b.steps.iter().any(|s| s.dir == crate::launcher::others::MODRINTH_STEP)) {
            warnings.push(t!("history-instance-limit"));
        }
        let Some(list) = self.history.list.as_ref().filter(|_| self.history.open) else { return warnings };
        // Compare each selected file only with later, unselected entries.
        if chosen.is_empty() { return warnings; }
        let selected: HashSet<_> = chosen.iter().map(|b| &b.path).collect();
        let mut later = std::collections::HashMap::<_, &str>::new();
        for e in list {
            let covered = selected.contains(&e.batch.path);
            for s in &e.batch.steps {
                for name in [&s.old, &s.new].into_iter().flatten() {
                    let file = (&s.base, &s.dir, name);
                    if covered {
                        if let Some(when) = later.get(&file) {
                            warnings.push(format!("{} {}", t!("history-newer-change"), historyflow::later(when)));
                            return warnings;
                        }
                    } else {
                        later.insert(file, &e.when);
                    }
                }
            }
        }
        warnings
    }

    /// Asks once before the entries ticked are undone: then each goes as a task of its own, the newest first, and
    /// the next only once the one before went whole (`App::run_each`). The window closes on «yes», as for one.
    fn undo_picked(&mut self) {
        let ks = self.picked();
        let at = self.history.at.clone();
        let Some(list) = self.history.list.as_ref() else { return };
        if let [k] = ks[..] {
            let b = list[k].batch.clone();
            self.undo_question(b, at);
            return self.asked_here();
        }
        let items = self.history_of().1;
        let now = crate::time::now();
        let chosen: Vec<&Batch> = ks.iter().map(|&k| &list[k].batch).collect();
        // The worlds that lose something by it are copied first, a task each: with no copy the rest does not go.
        let worlds = if at.is_none() { self.undo_losses(&chosen).1 } else { Vec::new() };
        let copies = worlds.iter().map(|w| Fix::CopyWorld { world: w.name.clone() });
        let ask = Confirm {
            warn: self.undo_warnings(&chosen),
            title: t!("history-undo-many", n = chosen.len()),
            ok: t!("windows-undo"),
            notes: vec![t!("history-undo-many.note")],
            lines: ks.iter().enumerate().map(|(i, &k)| {
                let e = &list[k];
                let mods = self.history.versions.get(&e.batch.path).map_or(&[][..], Vec::as_slice);
                let what = t!("history-undo-what", what = headline_with(&e.batch, items, mods), ago = ago(now.saturating_sub(e.batch.time)));
                let detail = historyflow::detail(&e.when, self.history.transition(&e.batch));
                (format!("{}. {what}\n    {detail}", i + 1), String::new())
            }).collect(),
            each: worlds.iter().map(|w| t!("main-task-copy-world", name = w.shown())).chain(chosen.iter().map(|b| t!("history-undo-task", what = headline(b, items)))).collect(),
            fixes: copies.chain(chosen.iter().map(|b| Fix::Restore(b.path.clone()))).collect(),
            at,
            from: Asker::History,
            ..Default::default()
        };
        self.ask.open = Some(ask);
    }

    /// Asks once, with one wait, before the copies of the entries ticked are deleted for good. Their ticks stay until
    /// the entries are gone: «Отмена» keeps them.
    fn delete_picked(&mut self) {
        let ks = self.picked();
        if let [k] = ks[..] {
            return self.delete_question(k);
        }
        let items = self.history_of().1;
        let (Some(list), Some(room)) = (self.history.list.as_ref(), self.history.room.as_ref()) else { return };
        let gone = |k: usize| ks.contains(&k);
        let size = room.freed(gone); // a file they share is freed too, unless an entry that stays keeps it
        let now = crate::time::now();
        let sizes = room.freed_by(gone);
        let rows = ks.iter().map(|&k| (headline(&list[k].batch, items), t!("history-meta", when = &list[k].when, ago = ago(now.saturating_sub(list[k].batch.time))), sizes[k])).collect();
        let fixes = ks.iter().map(|&k| Fix::Clean(Clean::Batch(list[k].batch.path.clone()))).collect();
        let text = if room.shares(gone) { t!("history-delete-many.shared") } else { t!("history-delete-many.text") };
        let title = t!("history-delete-many", n = ks.len(), size = size_text(size));
        let at = self.history.at.clone();
        self.space_ask(title, text, rows, fixes, t!("history-delete-go"), Some(Waiting::Copies));
        self.space_ask_at(at);
    }

    /// Asks in «Место на диске»'s window, with its wait, before a backup is deleted for good. This window stays
    /// under it, and loses the entry once it is gone.
    fn delete_question(&mut self, k: usize) {
        let items = self.history_of().1;
        let Some(list) = self.history.list.as_ref() else { return };
        let Some(e) = list.get(k) else { return };
        let size = e.own; // what deleting it frees: files kept once with another entry stay with that one
        let row = (headline(&e.batch, items), t!("history-meta", when = &e.when, ago = ago(crate::time::now().saturating_sub(e.batch.time))), size);
        let fixes = vec![Fix::Clean(Clean::Batch(e.batch.path.clone()))];
        let at = self.history.at.clone();
        let (title, text) = match e.with.and_then(|j| list.get(j)) {
            Some(o) => (t!("history-delete-shared", size = size_text(size)), t!("history-delete-shared.text", when = &o.when)),
            None => (t!("history-delete-ask", size = size_text(size)), t!("history-delete-ask.text")),
        };
        self.space_ask(title, text, vec![row], fixes, t!("history-delete-go"), Some(Waiting::Copies));
        self.space_ask_at(at);
    }

    /// Asks before undoing a batch of changes (from the history, the first page or the crash page), in the game shown
    /// (`at` None) or in a server's folder.
    pub(crate) fn undo_question(&mut self, b: Batch, at: Option<crate::own_server::Server>) {
        if at.is_none() && self.beside_back(&self.root.clone(), &b, &[Fix::Restore(b.path.clone())]) {
            return;
        }
        if at.is_none() && b.moved.is_some() {
            return self.undo_move_question(&b, vec![Fix::Restore(b.path.clone())]);
        }
        let items = self.folder_of(at.as_ref()).1;
        let mods = self.history.versions.get(&b.path).map_or(&[][..], Vec::as_slice);
        let mut notes = vec![t!("history-undo-what", what = headline_with(&b, items, mods), ago = ago(crate::time::now().saturating_sub(b.time)))];
        notes.extend(why(&b)); // what it mended: undone, the problem may come back
        if self.history.open && let Some(e) = self.history.list.iter().flatten().find(|e| e.batch.path == b.path) {
            notes.push(historyflow::detail(&e.when, self.history.transition(&b)));
        }
        notes.push(t!("history-undo-note"));
        let worlds = match at {
            Some(_) => None,
            None if !b.removal.is_empty() => Some(self.undo_worlds(&b)),
            None => { let (_, worlds) = self.undo_losses(&[&b]); self.removal_worlds(worlds) }
        };
        let ask = Some(Confirm {
            warn: self.undo_warnings(&[&b]),
            title: t!("windows-undo-title"),
            ok: t!("windows-undo"),
            notes,
            files: b.steps.iter().map(step_text).collect(),
            worlds,
            fixes: vec![Fix::Restore(b.path)],
            at,
            ..Default::default()
        });
        self.ask.open = ask;
    }
}

/// Same entry widget as the history window. The returned action is deliberately discarded.
pub(super) fn example(ui: &mut egui::Ui) {
    let origin = ui.cursor().top();
    for (k, (name, old, new)) in [("Cloud Atlas", "1.7.1", "1.7.2"), ("Amber Leaves", "2.4.0", "2.4.1")].into_iter().enumerate() {
        let step = Undo { dir: "mods".into(), old: Some(format!("{name}-{old}.jar")), new: Some(format!("{name}-{new}.jar")), ..Default::default() };
        let batch = Batch { name: Some(name.into()), steps: vec![step], journal: true, ..Default::default() };
        let e = Entry { batch, when: format!("18:0{}", 5-k), size: Some(180_000), own: 180_000, with: None };
        ui.push_id(k, |ui| entry(ui, Row { e: &e, with: None, now: 0, k, manage: false, picked: false,
            mods: &[ModChange { index: 0, id: String::new(), name: name.into(), versions: (new.into(), old.into()) }], origin }, &[]));
        ui.add_space(6.0);
    }
}

struct Row<'a> {
    e: &'a Entry,
    with: Option<&'a str>,
    now: u64,
    k: usize,
    manage: bool,
    picked: bool,
    mods: &'a [ModChange],
    origin: f32,
}

fn single<'a>(b: &Batch, mods: &'a [ModChange]) -> Option<&'a ModChange> {
    if b.steps.len() == 1 { mods.first() } else { None }
}

fn entry(ui: &mut egui::Ui, row: Row<'_>, items: &[Item]) -> Option<Pick> {
    let Row { e, with, now, k, manage, picked, mods, origin } = row;
    let b = &e.batch;
    let change = single(b, mods);
    let versions = change.map(|m| &m.versions);
    let what = headline_with(b, items, mods);
    let mut title = what.clone();
    let mut image = "";
    if let [step] = &b.steps[..] && let Gist::Files { kind, act, .. } = changes::gist(&b.steps) {
        let item = items.iter().find(|it| it.kind == kind && match change {
            Some(m) => !m.id.is_empty() && m.id == it.local.id,
            None => step.new.as_deref().or(step.old.as_deref()).is_some_and(|file| it.path.file_name().is_some_and(|n| n == file)),
        });
        image = item.map_or("", icon_of);
        if act == Act::Updated && b.what == What::Change
            && let Some(name) = b.name.as_deref().or_else(|| item.map(Item::name)).filter(|n| !n.trim().is_empty())
        {
            title = name.into();
        }
    }
    let mut pick = None;
    let id = ui.scope_id();
    let y = ui.cursor().top() - origin;
    let start = ui.painter().add(egui::Shape::Noop);
    let mut files = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id.with("files"), false);
    let base = mix(ui.visuals().window_fill(), ui.visuals().text_color(), 0.065);
    let color = if manage { *ORANGE } else { *GREEN };
    let bg = glide(ui.ctx(), id.with("picked"), if picked { mix(ui.visuals().window_fill(), color, 0.14) } else { base }, 0.18);
    let edge = mix(base, ui.visuals().text_color(), 0.13);
    let stroke = egui::Stroke::new(1.0, if picked { color } else { edge });
    egui::Frame::new().inner_margin(10).corner_radius(10).fill(bg).stroke(stroke).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut ticked = None;
        level_row(ui, 38.0, |ui| {
            let mut v = picked;
            let t = tick(ui, &mut v, "");
            name_for_reader(&t, || format!("{what}, {}", historyflow::detail(&e.when, versions.filter(|_| !manage))));
            if t.changed() {
                ticked = Some(Pick::Tick(k, v));
            }
            if image.is_empty() {
                let (r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 8.0, color.gamma_multiply(0.12));
                icons::paint(ui.painter(), r.shrink(8.0), icon(b), color);
            } else if ui.is_rect_visible(egui::Rect::from_min_size(ui.cursor().min, vec2(38., 38.))) {
                crate::ui::icon(ui, image, &title, 38.0);
            } else {
                ui.allocate_space(vec2(38., 38.));
            }
        }, |ui| {
            ui.add(egui::Label::new(RichText::new(&title).strong()).wrap()).tip(&what);
            if let Some(why) = why(b) {
                ui.add(egui::Label::new(RichText::new(why).small()).wrap());
            }
            let ago = ago(now.saturating_sub(b.time));
            let meta = match e.size {
                Some(size) => t!("history-meta-size", when = &e.when, ago = ago, size = size_text(size)),
                None => t!("history-meta", when = &e.when, ago = ago),
            };
            let short = e.size.map_or_else(|| e.when.clone(), |s| format!("{} · {}", e.when, size_text(s)));
            ui.add(egui::Label::new(RichText::new(short).small().weak()).wrap()).tip(meta);
            if let Some(when) = with {
                ui.add(egui::Label::new(RichText::new(t!("history-shared", when = when)).small().weak()).wrap());
            }
            if b.ai {
                ui.add(egui::Label::new(RichText::new(t!("history-ai")).small().weak()).wrap());
            }
            if !b.journal {
                ui.add(egui::Label::new(RichText::new(t!("history-old")).small().weak()).wrap());
            }
            if b.unfinished {
                ui.add(egui::Label::new(RichText::new(t!("history-unfinished")).small().color(*ORANGE)).wrap());
            }
        }, |ui| {
            if let Some((from, to)) = versions {
                historyflow::transition(ui, from, to, manage);
            }
            let details = t!("history-what-exactly", n = b.steps.len());
            let button = icon_button(ui, if files.is_open() { Icon::Down } else { Icon::Folder }).tip(&details);
            name_for_reader(&button, || format!("{details} · {what}, {}", e.when));
            button.ctx.accesskit_node_builder(button.id, |n| n.set_expanded(files.is_open()));
            if button.clicked() { files.toggle(ui); }
            if manage {
                let tip = if e.size.is_some() { t!("history-delete-tip") } else { t!("space-counting") };
                let bin = ui.add_enabled(e.size.is_some(), Button::new(icons::atom(Icon::Trash, 16.0)).min_size(vec2(34.0, 30.0))).tip(tip);
                name_for_reader(&bin, || t!("history-delete-name", what = &what));
                if bin.clicked() { pick = Some(Pick::Delete(k)); }
            } else {
                let undo = turning(ui, |ui, k| icon_button_with(ui, undo_icon(17.0, k))).tip(t!("history-undo"));
                name_for_reader(&undo, || t!("history-undo-name", what = &what));
                if undo.clicked() { pick = Some(Pick::Undo(k)); }
            }
        });
        pick = ticked.or(pick.take());
        files_fold(ui, b, mods, &mut files);
    });
    historyflow::move_row(ui, id, start, y, k);
    pick
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::changes::backup_dir;
    use crate::testkit::{Window, game_folder};
    use eframe::egui::accesskit::{Action, ActionRequest, NodeId, Role, Toggled, TreeId, TreeUpdate};

    #[test]
    #[ignore] // changes the global language; run with every_language in one thread
    fn history_in_every_language() {
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let root = game_folder("history-languages");
            let dirs = three(&root);
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            let mut win = Window::new(&ctx, 900.0, 560.0);
            app.history.open = true;
            let mut list = changes::batches(&root);
            list[0].name = Some("Cloud Atlas Extended Edition for very large multiplayer worlds".into());
            list[2].steps[0].new = list[0].steps[0].old.clone();
            app.history_msg(Read::List(0, list.into_iter().map(|b| (b, 0)).collect()));
            app.history.picked.insert(dirs[2].clone());
            app.history.versions.insert(dirs[0].clone(), vec![ModChange { index: 0, id: "atlas".into(), name: "Atlas".into(), versions: ("1.2.0".into(), "1.1.0".into()) }]);
            for manage in [false, true] {
                app.history.manage = manage;
                let tree = win.settle(&mut app);
                let label = if manage { t!("history-bulk-delete", n = 1) } else { t!("history-bulk-undo", n = 1) };
                let (id, disabled, _) = find(&tree, Role::Button, &label).expect("primary action");
                assert_eq!(disabled, manage, "deletion waits for sizes");
                let rect = tree.nodes.iter().find(|(key, _)| *key == id).unwrap().1.bounds().unwrap();
                assert!(rect.y1 <= 561.0 && rect.x1 <= 901.0, "{}: {rect:?}", lang.code);
            }
            drop(app);
            let _ = std::fs::remove_dir_all(root);
        }
        crate::i18n::set("ru");
    }

    /// An entry's tick and buttons are in the middle of its words, with one line of them and with several; the head's
    /// link is level with the game's name; and with text at 200 % two entries are in sight, not one.
    #[test]
    fn an_entry_is_level() {
        crate::i18n::set("ru");
        let root = game_folder("history-level");
        three(&root);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        (app.profiles, app.sel) = (vec![crate::testkit::fabric_game()], 0);
        app.history.open = true;
        let mut list = changes::batches(&root);
        list[0].steps[0].old = Some("a file with a name so long that it takes several lines ".repeat(4) + ".jar");
        app.history_msg(Read::List(0, list.into_iter().map(|b| (b, 0)).collect()));
        let mid = |n: &egui::accesskit::Node| n.bounds().map(|b| (b.y0 + b.y1) / 2.0).unwrap();
        for (wide, tall) in [(900.0, 560.0), (813.0, 418.0)] {
            let t = Window::new(&ctx, wide, tall).settle(&mut app);
            let of = |role: Role, start: &str| t.nodes.iter().map(|(_, n)| n).filter(|n| n.role() == role && n.label().is_some_and(|l| l.starts_with(start))).map(mid).collect::<Vec<_>>();
            let sorted = |mut v: Vec<f64>| { v.sort_by(f64::total_cmp); v };
            let undo = t!("history-undo-name", what = "|");
            let undo = sorted(of(Role::Button, undo.split('|').next().unwrap()));
            let ticks = sorted(of(Role::CheckBox, ""));
            let ticks = &ticks[1..]; // under «Выбрать все»
            assert_eq!((undo.len(), ticks.len()), (3, 3));
            assert!(undo.iter().zip(ticks).all(|(a, b)| (a - b).abs() < 1.0), "{undo:?}, {ticks:?}");
            // A label, not a line of it: each line of its words is a node too.
            let name = |start: &str| t.nodes.iter().map(|(_, n)| n).find(|n| n.role() == Role::Label && n.value().is_some_and(|l| l.contains(start))).map(mid);
            assert!((name("a file with a name").unwrap() - undo[0]).abs() < 14.0, "the words and their size under them");
            let (game, help) = (name(&crate::testkit::fabric_game().label()), of(Role::Button, &t!("common-more")));
            assert!((help[0] - game.unwrap()).abs() < 2.0, "{help:?}, {game:?}");
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// Several mods changed at once say which, not only how many: the first ones by the names the game knows them by
    /// (a file it does not know, by its name), then how many more. A roll back too, and an undo of it; in English too.
    #[test]
    fn several_mods_are_named() {
        let step = |old: &str, new: &str| Undo { dir: "mods".into(), old: Some(old.into()), new: Some(new.into()), ..Default::default() };
        let steps: Vec<Undo> = ["sodium", "lithium", "iris", "a", "b"].iter().map(|m| step(&format!("{m}-1.jar"), &format!("{m}-2.jar"))).collect();
        let mut items = vec![crate::testkit::item("mods/sodium-2.jar", crate::testkit::fabric("sodium", "2"))];
        items[0].local.name = "Sodium".into();
        let b = Batch { steps, ..Default::default() };
        let rollback = Batch { what: What::Rollback, steps: b.steps[..2].to_vec(), ..Default::default() };
        let undone = Batch { what: What::Undo, ..rollback.clone() };
        crate::i18n::set("ru");
        assert_eq!(headline(&b, &items), "Обновлено: 5 модов — Sodium, lithium-2.jar, iris-2.jar и ещё\u{a0}2");
        assert_eq!(headline(&rollback, &items), "Возвращены прежние версии: 2 мода — Sodium, lithium-2.jar");
        assert_eq!(headline(&undone, &items), "Возвращено как было: 2 мода — Sodium, lithium-2.jar");
        // The other languages have the same values (`i18n::translations_follow_russian`); English as one of them.
        let said = crate::i18n::in_english(|| headline(&b, &items));
        assert_eq!(said, "Updated: 5 mods — Sodium, lithium-2.jar, iris-2.jar and 2\u{a0}more");
    }

    /// Each kind of entry says what changed, from which version to which and why, as its batch said it; an older batch
    /// of mods says the versions its files tell; one with neither, the names.
    #[test]
    fn entries_say_what_from_what_and_why() {
        use crate::game::changes::Said;
        crate::i18n::set("ru");
        let step = |old: Option<&str>, new: Option<&str>| Undo { dir: "mods".into(), old: old.map(Into::into), new: new.map(Into::into), ..Default::default() };
        let said = |name: &str, from: &str, to: &str, why: &str| Said { name: name.into(), from: from.into(), to: to.into(), why: why.into(), ..Default::default() };
        let up: Vec<Undo> = ["sodium", "lithium", "iris", "a", "b"].iter().map(|m| step(Some(&format!("{m}-1.jar")), Some(&format!("{m}-2.jar")))).collect();
        let five = vec![said("Sodium", "0.5.8", "0.6.0", ""), said("Lithium", "0.12", "0.13", ""), said("Iris", "1.7", "1.8", ""), said("A", "1", "2", ""), said("B", "1", "2", "")];
        let b = Batch { steps: up.clone(), said: five, ..Default::default() };
        assert_eq!(headline(&b, &[]), "Обновлено: Sodium с 0.5.8 на 0.6.0, Lithium с 0.12 на 0.13, Iris с 1.7 на 1.8 и ещё\u{a0}2");
        assert_eq!(why(&b), None);
        let back = Batch { what: What::Rollback, steps: up[..1].to_vec(), said: vec![said("Sodium", "0.6.0", "0.5.8", "")], ..Default::default() };
        assert_eq!(headline(&back, &[]), "Возвращены прежние версии: Sodium с 0.6.0 на 0.5.8");
        let undone = Batch { what: What::Undo, steps: up[..1].to_vec(), said: vec![said("Sodium", "0.5.8", "0.6.0", "")], ..Default::default() };
        assert_eq!(headline(&undone, &[]), "Возвращено как было: Sodium с 0.5.8 на 0.6.0");
        let off = Batch { steps: vec![Undo { renamed: true, ..step(Some("iris.jar"), Some("iris.jar.disabled")) }], said: vec![said("Iris", "1.8", "", "«Iris» не работает вместе с «Sodium» 0.6")], ..Default::default() };
        assert_eq!(headline(&off, &[]), "Выключено: Iris 1.8");
        assert_eq!(why(&off).as_deref(), Some("Почему: «Iris» не работает вместе с «Sodium» 0.6"));
        let copy = Batch { steps: vec![step(Some("fabric-api-0.92.jar"), None)], said: vec![said("Fabric API", "0.92", "", "Лишняя копия «Fabric API»")], ..Default::default() };
        assert_eq!(headline(&copy, &[]), "Убрано: Fabric API 0.92");
        assert_eq!(why(&copy).as_deref(), Some("Почему: Лишняя копия «Fabric API»"));
        let three = Batch { said: ["GEODE", "JamLib", "Prickle"].map(|n| said(n, "1", "", &format!("«{n}» никому не нужна. Её можно убрать."))).to_vec(), ..Default::default() };
        assert_eq!(why(&three).as_deref(), Some("Почему: «GEODE» никому не нужна. Её можно убрать и ещё\u{a0}2"));
        let put = Batch { steps: vec![step(None, Some("sodium-0.6.jar")), step(None, Some("fabric-api.jar"))], said: vec![said("Sodium", "", "", "")], ..Default::default() };
        assert_eq!(headline(&put, &[]), "Поставлено: Sodium");
        let launcher = Undo { dir: String::new(), old: Some("launcher_profiles.json".into()), new: Some("launcher_profiles.json".into()), ..Default::default() };
        let loader = Batch { steps: vec![launcher.clone()], said: vec![said("Fabric Loader", "0.15.11", "0.16.9", "")], ..Default::default() };
        assert_eq!(headline(&loader, &[]), "Изменено: Fabric Loader с 0.15.11 на 0.16.9");
        let memory = Batch { steps: vec![launcher], said: vec![said("", "2", "4", "")], ..Default::default() };
        assert_eq!(headline(&memory, &[]), "Изменено: память игры с 2 до 4\u{a0}ГБ");
        // From before: no words of its own. The versions read from its files, else the names.
        let old = Batch { steps: up[..2].to_vec(), ..Default::default() };
        let mods = [ModChange { index: 0, id: "sodium".into(), name: "Sodium".into(), versions: ("0.6.0".into(), "0.5.8".into()) }];
        assert_eq!(headline_with(&old, &[], &mods), "Обновлено: Sodium с 0.5.8 на 0.6.0, lithium-2.jar");
        assert_eq!(headline(&old, &[]), "Обновлено: 2 мода — sodium-2.jar, lithium-2.jar");
        assert_eq!(crate::i18n::in_english(|| headline(&back, &[])), "Earlier versions put back: Sodium from 0.6.0 to 0.5.8");
    }

    /// A batch of settings says whose and which, with their values before and after: one mod's in the headline, several
    /// mods by name; every setting under «Что именно». An older batch names the mods by their files.
    #[test]
    fn settings_entries_say_whose_and_which() {
        use crate::game::changes::Said;
        crate::i18n::set("ru");
        let file = |dir: &str, f: &str| Undo { dir: dir.into(), old: Some(f.into()), new: Some(f.into()), ..Default::default() };
        let set = |name: &str, setting: &str, from: &str, to: &str| Said { name: name.into(), setting: setting.into(), from: from.into(), to: to.into(), ..Default::default() };
        let sodium = vec![set("Sodium", "Кадры в секунду", "60", "120"), set("Sodium", "Облака", "да", "нет"), set("Sodium", "Туман", "да", "нет"), set("Sodium", "Частицы", "все", "мало"), set("Sodium", "Тени", "да", "нет")];
        let one = Batch { steps: vec![file("config", "sodium-options.json")], said: sodium.clone(), ..Default::default() };
        assert_eq!(headline(&one, &[]), "Изменены настройки Sodium — Кадры в секунду: 60 → 120, Облака: да → нет, Туман: да → нет и ещё\u{a0}2");
        let mut both = sodium.clone();
        both.push(set("Iris", "Тени", "вкл", "выкл"));
        let two = Batch { steps: vec![file("config", "sodium-options.json"), file("config", "iris.properties")], said: both, ..Default::default() };
        assert_eq!(headline(&two, &[]), "Изменены настройки Sodium, Iris");
        let game = Batch { steps: vec![file("", "options.txt")], said: vec![set("", "Дальность прорисовки", "12", "8")], ..Default::default() };
        assert_eq!(headline(&game, &[]), "Изменены настройки игры — Дальность прорисовки: 12 → 8");
        // A broken file put back: the mod, and the problem it mended.
        let rescue = Batch { steps: one.steps.clone(), said: vec![Said { name: "Sodium".into(), why: "Файл настроек «sodium-options.json» сломан".into(), ..Default::default() }], ..Default::default() };
        assert_eq!(headline(&rescue, &[]), "Изменены настройки Sodium");
        assert_eq!(why(&rescue).as_deref(), Some("Почему: Файл настроек «sodium-options.json» сломан"));
        let undone = Batch { what: What::Undo, steps: one.steps.clone(), said: vec![set("Sodium", "Кадры в секунду", "120", "60")], ..Default::default() };
        assert_eq!(headline(&undone, &[]), "Возвращено как было: настройки Sodium — Кадры в секунду: 120 → 60");
        assert_eq!(crate::i18n::in_english(|| headline(&two, &[])), "Changed settings of Sodium, Iris");
        // From before: no words of its own. The mods by their files; none known: as ever.
        let mut items = Vec::new();
        for (id, name) in [("sodium", "Sodium"), ("iris", "Iris")] {
            let mut it = crate::testkit::item(&format!("mods/{id}.jar"), crate::testkit::fabric(id, "1"));
            it.local.name = name.into();
            items.push(it);
        }
        let old = Batch { steps: two.steps.clone(), ..Default::default() };
        assert_eq!(headline(&old, &items), "Изменены настройки Sodium, Iris");
        assert_eq!(headline(&old, &[]), "Изменены настройки модов: 2 файла");
        let pack = Batch { steps: vec![file("shaderpacks", "BSL.zip.txt")], ..Default::default() };
        assert_eq!(headline(&pack, &[]), "Изменены настройки BSL.zip");
        // «Что именно»: every setting, under its mod.
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.scope_id().with("files"), true);
            files_fold(ui, &two, &[], &mut state);
        });
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.take().unwrap();
        for line in ["Sodium", "Iris", "Частицы: все → мало", "Тени: да → нет", "Тени: вкл → выкл"] {
            assert!(crate::testkit::node(&tree, line).is_some(), "{line}");
        }
    }

    /// What a batch says of itself is in its journal; a journal from before has none and is read as ever.
    #[test]
    fn a_journal_keeps_what_its_batch_said() {
        let root = game_folder("history-said");
        let step = Undo { dir: "mods".into(), old: Some("a-1.jar".into()), new: Some("a-2.jar".into()), ..Default::default() };
        changes::write_journal(&root, "old", std::slice::from_ref(&step));
        let old = backup_dir(&root).join("old");
        assert!(changes::batch(&old).is_some_and(|b| b.said.is_empty()), "a journal from before");
        changes::write_journal(&root, "new", &[step]);
        let new = backup_dir(&root).join("new");
        let said = vec![changes::Said { name: "A".into(), from: "1".into(), to: "2".into(), why: String::new(), ..Default::default() }];
        changes::add_said(&new, &said);
        let b = changes::batch(&new).unwrap();
        assert_eq!((b.said, b.steps.len()), (said, 1));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn updates_show_the_name_and_files_even_without_versions() {
        let root = game_folder("history-update-name");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.profiles = vec![crate::testkit::fabric_game()];
        app.history.open = true;
        let step = Undo { dir: "mods".into(), old: Some("old.jar".into()), new: Some("new.jar".into()), ..Default::default() };
        let b = Batch { path: backup_dir(&root).join("a"), journal: true, steps: vec![step.clone()], name: Some("Atlas".into()), ..Default::default() };
        let what = headline(&b, &[]);
        app.history_msg(Read::List(0, vec![(b, 0)]));
        let mut win = Window::new(&ctx, 900.0, 560.0);
        let tree = win.settle(&mut app);
        assert!(crate::testkit::node(&tree, "Atlas").is_some());
        assert!(find(&tree, Role::CheckBox, &what).is_some());
        assert!(app.history.versions.is_empty());
        let details = find(&tree, Role::Button, &t!("history-what-exactly", n = 1)).unwrap().0;
        win.draw_with(&mut app, press(details));
        let tree = win.settle(&mut app);
        assert!(crate::testkit::node(&tree, &step_text(&step)).is_some());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn versions_need_two_matching_mods_and_follow_the_next_backup() {
        let root = crate::testkit::game_folder("history-versions");
        let jar = |p: &std::path::Path, id: &str, version: &str| {
            let json = serde_json::json!({"schemaVersion":1,"id":id,"version":version,"name":"Atlas"});
            crate::testkit::zip(p, &[("fabric.mod.json", &json.to_string())]);
        };
        let mut list = Vec::new();
        for n in [2, 1] {
            let path = changes::backup_dir(&root).join(n.to_string());
            let old = format!("atlas-{n}.jar");
            jar(&path.join("mods").join(&old), "atlas", &n.to_string());
            let step = Undo { dir: "mods".into(), old: Some(old), new: Some(format!("atlas-{}.jar", n+1)), ..Default::default() };
            list.push(Batch { path, steps: vec![step], journal: true, ..Default::default() });
        }
        let game = root.join("mods/atlas-3.jar");
        jar(&game, "atlas", "3");
        let versions = changes::mod_versions(&root, &mut list);
        assert_eq!(versions[&list[0].path][0].versions, ("3".into(), "2".into()));
        assert_eq!(versions[&list[1].path][0].versions, ("2".into(), "1".into()));
        list[0].steps.push(Undo { dir: "mods".into(), new: Some("unknown.jar".into()), ..Default::default() });
        let many = changes::mod_versions(&root, &mut list);
        let found = &many[&list[0].path];
        assert!(single(&list[0], found).is_none());
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].index, found[0].id.as_str()), (0, "atlas"));
        list[0].steps.pop();
        jar(&game, "other", "3");
        assert!(!changes::mod_versions(&root, &mut list).contains_key(&list[0].path));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn reading_history_forgets_sizes_and_hides_launcher_keys() {
        let root = crate::testkit::game_folder("history-new-list");
        let mut app = crate::App::before_check(&egui::Context::default(), root);
        app.history.room = Some(Room::of(&[]));
        app.history_msg(Read::List(app.history.read, Vec::new()));
        assert!(app.history.room.is_none());
        for dir in [changes::INSTALL_STEP, crate::launcher::others::MODRINTH_STEP] {
            let s = Undo { dir: dir.into(), new: Some("local:secret".into()), ..Default::default() };
            assert_eq!(step_text(&s), t!("history-launcher"));
        }
    }

    #[test]
    fn later_changes_are_warned_about_only_when_left_in_place() {
        let root = crate::testkit::game_folder("undo-later");
        let mut app = crate::App::before_check(&egui::Context::default(), root.clone());
        three(&root);
        let mut list = changes::batches(&root);
        list[1].steps[0].new = list[0].steps[0].old.clone();
        app.history.open = true;
        app.history_msg(Read::List(app.history.read, list.iter().cloned().map(|b| (b, 0)).collect()));
        assert_eq!(app.undo_warnings(&[&list[1]]).len(), 1);
        assert!(app.undo_warnings(&[&list[0], &list[1]]).is_empty());
        let mut window = Window::new(&app.ctx, 900.0, 560.0);
        let tree = window.settle(&mut app);
        let label = t!("history-undo-name", what = headline(&list[1], &[]));
        let id = find(&tree, Role::Button, &label).unwrap().0;
        window.draw_with(&mut app, press(id));
        assert!(app.ask.open.is_none());
        assert_eq!(app.picked(), vec![1], "warn before the direct undo question");
        let tree = window.settle(&mut app);
        let warning = t!("history-newer-change");
        assert!(tree.nodes.iter().any(|(_, node)| node.value().or(node.label()).is_some_and(|s| s.contains(&warning))));
        window.draw_with(&mut app, press(find(&tree, Role::Button, &label).unwrap().0));
        assert!(app.ask.open.as_ref().is_some_and(|c| !c.warn.is_empty()));
    }

    /// A warning for many mods scrolls: the list and the buttons stay in a small window. It is worked out anew when the
    /// game is read again.
    #[test]
    fn a_long_warning_leaves_room() {
        crate::i18n::set("ru");
        let root = game_folder("history-many-lost");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause();
        let ids: Vec<String> = (0..60).map(|k| format!("mill{k}")).collect();
        let items = ids.iter().map(|id| crate::testkit::fabric_mod(root.join(format!("mods/{id}.jar")).to_str().unwrap(), id, "1", &[], &[])).collect();
        let world = crate::world::mods::World { mods: ids.clone(), known: true, ..crate::testkit::world(&root, "Island", "26.3", crate::time::now() - 60, 100) };
        app.report = Some(crate::game::model::Report { profile: crate::testkit::fabric_game(), items, worlds: vec![world], online: Some(String::new()), ..Default::default() });
        app.scans += 1;
        let steps: Vec<Undo> = ids.iter().map(|id| Undo { dir: "mods".into(), new: Some(format!("{id}.jar")), ..Default::default() }).collect();
        changes::write_journal(&root, "came", &steps);
        three(&root);
        app.history.open = true;
        let list = changes::batches(&root);
        app.history.picked = list.iter().map(|b| b.path.clone()).collect();
        let picked = app.history.picked.clone();
        app.history_msg(Read::List(app.history.read, list.into_iter().map(|b| (b, 0)).collect()));
        assert_eq!(app.history.picked, picked);
        let mut win = Window::new(&ctx, 900.0, 560.0);
        let t = win.settle(&mut app);
        crate::testkit::on_screen(&t, 560.0, &[t!("history-bulk-undo", n = 4), t!("common-close"), t!("common-bulk-all")]);
        let place = crate::world::mods::place(&["Island".into()]);
        let says = |t: &TreeUpdate, id: &str| t.nodes.iter().any(|(_, n)| n.value().or(n.label()).is_some_and(|v| v.contains(&t!("main-worlds-risk", name = id, place = &place))));
        assert!(says(&t, "mill0") && says(&t, "mill59"), "all of it can be read");
        app.report.as_mut().unwrap().worlds.clear();
        app.scans += 1;
        assert!(!says(&win.settle(&mut app), "mill0"));
        let _ = std::fs::remove_dir_all(root);
    }

    /// Three changes, the newest first, each with the copy of one mod it took away.
    fn three(root: &std::path::Path) -> Vec<PathBuf> {
        let now = crate::time::now();
        let mut dirs = Vec::new();
        for (k, file) in ["c.jar", "b.jar", "a.jar"].iter().enumerate() {
            let dir = backup_dir(root).join(format!("2026-11-2{}_10-00-00", 3 - k));
            std::fs::create_dir_all(dir.join("mods")).unwrap();
            std::fs::write(dir.join("mods").join(file), vec![k as u8; 1000 * (k + 1)]).unwrap();
            let steps = vec![Undo { dir: "mods".into(), old: Some(file.to_string()), ..Default::default() }];
            let journal = serde_json::json!({ "steps": steps, "time": now - 3600 * (k as u64 + 1) });
            std::fs::write(dir.join("journal.json"), serde_json::to_vec(&journal).unwrap()).unwrap();
            dirs.push(dir);
        }
        dirs
    }

    fn press(id: NodeId) -> Vec<egui::Event> {
        vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })]
    }

    /// The node a reader hears by this role and these words (the start of them, for a button counting down).
    fn find(t: &TreeUpdate, role: Role, words: &str) -> Option<(NodeId, bool, Option<Toggled>)> {
        t.nodes.iter().find(|(_, n)| n.role() == role && n.label().is_some_and(|l| l.starts_with(words))).map(|(id, n)| (*id, n.is_disabled(), n.toggled()))
    }

    /// Nothing to undo: the words, the folder and «Закрыть», without a count of nothing and a button that cannot be pressed.
    #[test]
    fn an_empty_history_offers_nothing() {
        crate::i18n::set("ru");
        let root = game_folder("history-empty");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.history.open = true;
        app.history_msg(Read::List(app.history.read, Vec::new()));
        let mut win = Window::new(&ctx, 900.0, 560.0);
        for manage in [false, true] {
            app.history.manage = manage;
            let t = win.settle(&mut app);
            assert!(crate::testkit::node(&t, &t!("history-empty")).is_some());
            for there in [t!("history-folder"), t!("common-close")] {
                assert!(find(&t, Role::Button, &there).is_some(), "{there}");
            }
            for gone in [t!("history-bulk-undo", n = 0), t!("history-bulk-delete", n = 0), t!("common-bulk-picked", n = 0)] {
                assert!(crate::testkit::node(&t, &gone).is_none(), "{gone}");
            }
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// Several entries are ticked by their own tick boxes (a reader hears each by its headline), or all at once. Their
    /// copies are deleted after one question with one wait; «Больше не ждать» under its button switches that wait off
    /// for the copies, and the next question opens at once. Undone together, they go a task each, the newest first, each
    /// after the one before; «Отмена» in that question keeps the window and its ticks.
    #[test]
    fn several_entries_at_once() {
        crate::i18n::set("ru");
        let root = game_folder("history-bulk");
        let dirs = three(&root);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause(); // the undos stay in the queue: nothing is undone here
        app.history.open = true;
        let list = changes::batches(&root);
        let paths: Vec<PathBuf> = list.iter().map(|b| b.path.clone()).collect();
        assert_eq!(paths, dirs, "the newest first");
        let heads: Vec<String> = list.iter().map(|b| headline(b, &[])).collect();
        app.history_msg(Read::List(0, list.into_iter().map(|b| (b, 0)).collect()));
        let room = Room::of(&paths);
        let sizes = (0..paths.len()).map(|k| (room.size(k), room.freed(|i| i == k), room.with(k))).collect();
        app.history_msg(Read::Sizes(0, sizes, room));
        let mut win = Window::new(&ctx, 1280.0, 820.0);
        let t = win.settle(&mut app);
        for h in &heads {
            assert_eq!(find(&t, Role::CheckBox, h).map(|n| n.2), Some(Some(Toggled::False)), "a tick named «{h}»");
        }
        // All, and none again.
        let all = find(&t, Role::CheckBox, &t!("common-bulk-all")).expect("«Выбрать все»").0;
        win.draw_with(&mut app, press(all));
        assert_eq!(app.history.picked.len(), 3);
        let t = win.draw(&mut app);
        win.draw_with(&mut app, press(find(&t, Role::CheckBox, &t!("common-bulk-all")).unwrap().0));
        assert!(app.history.picked.is_empty());
        // The newest and the oldest.
        let t = win.draw(&mut app);
        win.draw_with(&mut app, press(find(&t, Role::CheckBox, &heads[0]).unwrap().0));
        let t = win.draw(&mut app);
        win.draw_with(&mut app, press(find(&t, Role::CheckBox, &heads[2]).unwrap().0));
        let t = win.draw(&mut app);
        assert_eq!(app.picked(), vec![0, 2]);
        assert!(crate::testkit::node(&t, &t!("common-bulk-picked", n = 2)).is_some());
        crate::testkit::read_in_order(&mut win, &mut app, &t!("history-bulk-undo", n = 2));
        let switch = |app: &mut App, win: &mut Window, mode| {
            let tree = win.settle(app);
            win.draw_with(app, press(find(&tree, Role::Button, &historyflow::mode(mode)).unwrap().0));
            assert!(app.history.picked.is_empty());
            for index in [0, 2] {
                let tree = win.draw(app);
                win.draw_with(app, press(find(&tree, Role::CheckBox, &heads[index]).unwrap().0));
            }
            win.settle(app)
        };
        assert!(find(&t, Role::Button, &t!("history-bulk-delete", n = 2)).is_none());
        let t = switch(&mut app, &mut win, false);
        // Their copies: one question for both, with one wait.
        let delete = t!("history-bulk-delete", n = 2);
        win.draw_with(&mut app, press(find(&t, Role::Button, &delete).unwrap().0));
        let fixes = app.space.asked().map(<[Fix]>::to_vec);
        assert_eq!(fixes, Some(vec![Fix::Clean(Clean::Batch(dirs[0].clone())), Fix::Clean(Clean::Batch(dirs[2].clone()))]));
        let go = t!("history-delete-go");
        let t = win.draw(&mut app);
        let buttons = t.nodes.iter().filter(|(_, n)| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with(go.as_str()))).count();
        assert_eq!(buttons, 1, "one question");
        assert_eq!(find(&t, Role::Button, &go).map(|b| b.1), Some(true), "its button waits");
        // «Больше не ждать»: the copies wait no more, from this question on; the settings keep it.
        let skip = find(&t, Role::CheckBox, &t!("ui-wait-skip")).expect("under the button");
        assert_eq!(skip.2, Some(Toggled::False));
        win.draw_with(&mut app, press(skip.0));
        assert!(!app.waits.on(Waiting::Copies) && app.waits.on(Waiting::Space));
        assert_eq!(crate::game::prefs::setting(&root, crate::game::prefs::NO_WAIT), serde_json::json!({ "copies": true }));
        let t = win.draw(&mut app);
        assert_eq!(find(&t, Role::Button, &go).map(|b| b.1), Some(false), "it opens at once");
        win.draw_with(&mut app, press(find(&t, Role::Button, &t!("common-cancel")).unwrap().0));
        assert!(!app.space.asking());
        assert_eq!(app.picked(), vec![0, 2], "«Отмена» keeps the ticks");
        // Asked again: no wait from the first frame.
        let t = win.draw(&mut app);
        win.draw_with(&mut app, press(find(&t, Role::Button, &delete).unwrap().0));
        let t = win.draw(&mut app);
        assert_eq!(find(&t, Role::Button, &go).map(|b| b.1), Some(false));
        win.draw_with(&mut app, press(find(&t, Role::Button, &t!("common-cancel")).unwrap().0));
        // Undone together: one question over the window, which keeps its ticks; «Отмена» leaves both as they were.
        switch(&mut app, &mut win, true);
        let undo = t!("history-bulk-undo", n = 2);
        let t = win.draw(&mut app);
        win.draw_with(&mut app, press(find(&t, Role::Button, &undo).unwrap().0));
        assert!(app.history.open && app.ask.open.is_some(), "the question over the window");
        let t = win.draw(&mut app);
        win.draw_with(&mut app, press(find(&t, Role::Button, &t!("common-cancel")).unwrap().0));
        assert!(app.history.open && app.ask.open.is_none(), "«Отмена» keeps the window");
        assert_eq!(app.picked(), vec![0, 2], "and its ticks");
        // Said yes: the window closes, as for one, and a task each goes, the newest first, each after the one before.
        let t = win.draw(&mut app);
        win.draw_with(&mut app, press(find(&t, Role::Button, &undo).unwrap().0));
        let c = app.ask.open.as_ref().expect("one question");
        assert_eq!(c.fixes, vec![Fix::Restore(dirs[0].clone()), Fix::Restore(dirs[2].clone())]);
        assert_eq!(c.each, vec![t!("history-undo-task", what = heads[0].as_str()), t!("history-undo-task", what = heads[2].as_str())]);
        let t = win.draw(&mut app);
        let ok = t.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(t!("windows-undo").as_str())).expect("«Вернуть»").0;
        win.draw_with(&mut app, press(ok));
        assert!(!app.history.open && app.history.picked.is_empty(), "the window closes, its ticks gone");
        let tasks: Vec<(String, Option<u64>, u64)> = app.queue.tasks.iter().map(|t| (t.title.text(), t.after, t.id)).collect();
        assert_eq!(tasks.len(), 2);
        assert_eq!((tasks[0].1, tasks[1].1), (None, Some(tasks[0].2)), "the second after the first");
        assert!(tasks[0].0.contains(heads[0].as_str()) && tasks[1].0.contains(heads[2].as_str()));
        app.queue.tasks.clear();
        let _ = std::fs::remove_dir_all(&root);
    }
}
