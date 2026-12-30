//! The work Modivi does on the players' files, one task (a batch of fixes) at a time, in the order asked: what waits,
//! what runs and how far it got, what is done (and can be undone), and what did not go. Each task remembers its game,
//! so the game shown can change meanwhile. `main.rs` runs the tasks; the window draws them (`screens/queue.rs`).

use crate::apply::{Fix, Help, Watch};
use crate::game::model::{Kind, Profile, Report};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Where a task works: a game (its folder and version) or a server's folder («Свой сервер», `at`).
#[derive(Clone, Debug)]
pub struct Game {
    pub root: PathBuf,
    pub p: Profile,
    pub at: Option<crate::own_server::Server>,
    pub name: String, // as the window names it: «26.3 — Fabric 0.20.1», «Выживание (Prism Launcher)»
}

/// How far a task is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Waits,    // in the queue
    Runs,     // its fixes are being done
    Checking, // done; its game is being read again
    Done,
    Stopped, // «Отменить остальное»: what was done stays, the rest is not done
    Decide,  // it cannot run as asked (its game moved to another version meanwhile): `why`, and the player decides
}

/// What a running task waits for, besides its own work.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Wait {
    #[default]
    Nothing,
    Game,     // the game is open: files go in once it closes
    Internet, // no connection: it carries on once there is one
    Launcher, // the Minecraft launcher is open: a new installation goes into its list once it closes
}

/// What a file of a task is: one that comes from elsewhere, or a world copied or put back whole.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Sort {
    #[default]
    File,
    Copy, // a world's copy as it is made (`Fix::CopyWorld`), or what goes into a game beside (`Fix::Carry`)
    Back, // a world as it is put back from its copy (`Fix::WorldBack`)
}

/// One file of a task as it comes.
#[derive(Clone, Debug, Default)]
pub struct File {
    pub file: String, // its name on disk; a world's folder
    pub name: String, // as the window shows it: an update by its mod's name
    pub sort: Sort,
    pub got: u64,
    pub size: u64, // 0: not known
    pub why: Option<(String, Help)>,
}

impl File {
    pub fn whole(&self) -> bool {
        self.size > 0 && self.got >= self.size && self.why.is_none()
    }
}

/// The original operation, even after the old file disappears or only part of a batch is left.
pub enum Title {
    Remove(String, String),
    Toggle(String, bool),
    Update(String, String, String),
    Rollback(String, String, String),
    Config(String),
    Options(bool),
    Install(String),
    NewGame(String),
    Move(String),      // of the game to this version
    CopyWorld(String), // the world's name
    WorldBack(String),
    Installs(usize),
    Updates(usize),
    Changes(usize),
    Undo,
    // A caption supplied by history or a check is already translated. Fall back to the operation in another language.
    Caption(&'static str, String, Box<Title>),
    Other,
}

impl From<String> for Title {
    fn from(s: String) -> Self {
        Self::Caption(crate::i18n::current(), s, Box::new(Self::Undo))
    }
}

#[cfg(test)]
impl From<&str> for Title {
    fn from(s: &str) -> Self {
        s.to_owned().into()
    }
}

pub enum Reason {
    None,
    Undo(usize),
    Copies, // the worlds were not copied first
    Version(String, String),
    Needed(String, Vec<String>),
}

pub struct Task {
    pub journal_failed: bool,
    pub id: u64,
    pub title: Title, // what was asked, in the window's words: «Обновить 5 модов»
    pub game: Game,
    pub fixes: Vec<Fix>,
    pub undo: (Vec<Fix>, bool), // what switches back what it switched, and whether the task is itself an undo
    pub state: State,
    pub wait: Wait,
    pub files: Vec<File>,
    pub(crate) previous_ok: usize, // completed before a pause or retry
    pub done: Vec<(Fix, bool)>, // the fixes tried so far, and whether each went
    pub batch: Option<PathBuf>, // its backup folder, once it changed something: «Вернуть»
    pub ended: u64,             // when it ended, seconds since 1970
    pub why: Reason,            // why it waits for the player (`State::Decide`)
    pub pausing: bool,          // «Пауза» stopped it: it goes back to wait, with what it did not do
    pub earlier: Vec<PathBuf>,  // its backup folders from before a pause: «Вернуть» undoes them too
    pub asked: Vec<(String, Vec<String>)>, // the mods it takes away that others needed when it was asked: the question said so
    /// The task before it among several undos asked at once: this one starts only once that one went whole (`may_start`).
    pub after: Option<u64>,
    /// What each change is, for its batch's line in «Что менял Modivi» (`changes::Said`): worked out as it was asked.
    pub said: Vec<(Fix, crate::game::changes::Said)>,
    pub removal: Vec<(PathBuf, Vec<String>)>, // each removed mod and its worlds, kept across retries
    /// An AI app's plan (`mcp`): its id, and whether it goes without the player's yes. What is not done of it at closing
    /// is not kept here: it still lies where the AI app left it.
    pub ai: Option<(String, bool)>,
    pub agreed: Vec<String>, // the problems it brings that the player was asked about and took (`checks::key`)
    pub kept: Vec<crate::stage::Kept>, // what it left as it was, and why
    /// The problems the game had before it (`checks::key`), and since then those told of as new: what it brought is told once.
    pub before: Option<HashSet<String>>,
    stop: Arc<AtomicBool>,
}

impl Task {
    pub fn failed(&self) -> usize {
        self.done.iter().filter(|(_, ok)| !ok).count() + usize::from(self.journal_failed)
    }

    /// How far it is, 0 to 1: by the bytes of its downloads, when it has any; else by its fixes.
    pub fn part(&self) -> f32 {
        let (got, size) = self.at_hand().fold((0_u64, 0_u64), |(g, s), f| (g.saturating_add(f.got.min(f.size)), s.saturating_add(f.size)));
        if size > 0 && self.at_hand().all(|f| f.size > 0) { got as f32 / size as f32 } else { self.done.len() as f32 / self.fixes.len().max(1) as f32 }
    }

    /// Whether the worlds' copies are its work now: the rest waits for them. They are gigabytes, and the mods after them
    /// megabytes: counted together, the mods would not be seen to come.
    pub fn copying(&self) -> bool {
        self.files.iter().any(|f| f.sort == Sort::Copy && !f.whole()) || !self.fixes.is_empty() && self.fixes.iter().all(|f| matches!(f, Fix::CopyWorld { .. }))
    }

    /// Its files of the work it is at (`copying`).
    pub fn at_hand(&self) -> impl Iterator<Item = &File> {
        let copying = self.copying();
        self.files.iter().filter(move |f| (f.sort == Sort::Copy) == copying)
    }

    fn sort_of(&self, file: &str) -> Sort {
        let of = |f: &Fix| match f {
            Fix::CopyWorld { world } if world == file => Some(Sort::Copy),
            Fix::WorldBack { world, .. } if world == file => Some(Sort::Back),
            Fix::Carry(c) if file == crate::launcher::beside::REST || c.worlds.iter().any(|w| w == file) => Some(Sort::Copy),
            _ => None,
        };
        self.fixes.iter().find_map(of).unwrap_or_default()
    }

    /// «Остановить» cut it short (`Queue::stop`).
    pub fn stopped(&self) -> bool {
        !self.pausing && self.stop.load(Ordering::Relaxed) && !self.left().is_empty()
    }

    pub fn active(&self) -> bool {
        matches!(self.state, State::Waits | State::Runs | State::Checking)
    }
}

/// What a fix is about, for its row in a list: a file of the game, or a Modrinth project put in.
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    Path(PathBuf),
    Project(String),
    Other,
}

pub fn key(f: &Fix) -> Key {
    match f {
        Fix::Rollback(req) => Key::Path(req.old.clone()),
        Fix::Enable(req) => Key::Path(req.path.clone()),
        Fix::Update { old: p, .. } | Fix::Backup(p) | Fix::Toggle { path: p, .. } | Fix::Disable(p) => Key::Path(p.clone()),
        Fix::Install { project, .. } => Key::Project(project.clone()),
        Fix::Get { new, .. } => Key::Project(new.project.clone()),
        _ => Key::Other,
    }
}

/// A row's state in a list while its fix is in the queue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Row {
    Waits,
    Coming(f32), // part of its file
    Went,        // done; the list shows it once its game is read again
    Failed,
}

/// The tasks of this run of Modivi: the ones to do, and the ones done (for «Готово» and «Вернуть»).
#[derive(Default)]
pub struct Queue {
    pub tasks: Vec<Task>,
    next: u64,
    /// The last reading of a game that is not shown, for planning its next task (its files changed meanwhile).
    pub reports: HashMap<PathBuf, Report>,
    pub open: bool,       // «Ход работы» is unfolded
    pub play_after: bool, // «Играть после установки» pressed: the launcher opens when the shown game's tasks are done
    pub left: Option<Left>, // the shown game's work left from before: the card on the first page
    pub unmade: Option<crate::launcher::fresh::Unmade>, // an installation asked for before 0.1.2 and never made: a card of its own
    pub close: Close,
    pub close_unseen: bool, // closing was asked for while the window was not seen: asked again once it is (`App::close_unseen`)
    pub paused: bool, // «Пауза»: no task starts until «Продолжить»; the running one stops before its next change
    pub forget: Vec<PathBuf>, // backup folders whose rest a task holds now: their journal's «осталось» goes (`App`, off the window's thread)
}

/// Closing Modivi while tasks are not done.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Close {
    #[default]
    No,
    Asking, // «Ещё не всё поставлено»: wait, or close now
    Now,    // closing: once the running task has stopped, what is not done is kept and the window closes
}

impl Queue {
    /// The queue of a new run of Modivi, with the work `left` from the one before.
    pub fn new(left: Option<Left>) -> Queue {
        Queue { left, ..Default::default() }
    }

    /// Puts a task at the end: its id.
    pub fn push(&mut self, title: Title, game: Game, fixes: Vec<Fix>, undo: (Vec<Fix>, bool)) -> u64 {
        self.next += 1;
        let t = Task {
            journal_failed: false,
            id: self.next,
            title,
            game,
            fixes,
            undo,
            state: State::Waits,
            wait: Wait::Nothing,
            files: Vec::new(),
            previous_ok: 0,
            done: Vec::new(),
            batch: None,
            ended: 0,
            why: Reason::None,
            pausing: false,
            earlier: Vec::new(),
            asked: Vec::new(),
            after: None,
            said: Vec::new(),
            removal: Vec::new(),
            ai: None,
            agreed: Vec::new(),
            kept: Vec::new(),
            before: None,
            stop: Arc::default(),
        };
        self.tasks.push(t);
        self.next
    }

    pub fn get(&mut self, id: u64) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }

    /// The task being done or checked, if any.
    pub fn running(&self) -> Option<&Task> {
        self.tasks.iter().find(|t| matches!(t.state, State::Runs | State::Checking))
    }

    /// After Close now the next task belongs to the next session, even if Checked arrives before the last frame.
    pub fn next_up(&mut self) -> Option<&mut Task> {
        if self.close == Close::Now || self.paused || self.running().is_some() {
            return None;
        }
        self.tasks.iter_mut().find(|t| t.state == State::Waits)
    }

    /// Tasks not done yet.
    pub fn waiting(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|t| t.active())
    }

    /// At work: a task runs, or one waits for its turn (not while paused: then nothing goes on).
    pub fn busy(&self) -> bool {
        self.running().is_some() || (!self.paused && self.tasks.iter().any(|t| t.state == State::Waits))
    }

    /// What closing Modivi now leaves for next time (`keep`): the tasks not done, and of one whose game is only read
    /// again, what the pause held back. What it tried without luck is offered in «Готово» of this run alone.
    pub fn undone(&self) -> Vec<(Game, String, Vec<Fix>)> {
        let over = |t: &Task| matches!(t.state, State::Done | State::Stopped) || (t.state == State::Checking && !t.holds());
        self.tasks.iter().filter(|t| !over(t) && t.ai.is_none()).map(|t| (t.game.clone(), t.title.text(), t.left())).collect()
    }

    /// Closing now would cut work short. A task whose fixes are done, its game only being read again, loses nothing by
    /// it (`undone` is kept without a question), unless the launcher is to open after it. A new game not made yet is lost
    /// by it, paused too.
    pub fn cut_short(&self) -> bool {
        self.waiting().any(|t| t.state != State::Checking && lost(&t.game, &t.left())) || self.busy() && (self.play_after || self.tasks.iter().any(|t| matches!(t.state, State::Runs | State::Waits)))
    }

    /// The task the pause holds: the one stopped by it, else the next one to go.
    pub fn held(&self) -> Option<&Task> {
        self.paused.then(|| self.tasks.iter().find(|t| t.state == State::Waits)).flatten()
    }

    /// «Пауза»: the running task stops before its next change (a file coming breaks off, and what came of it stays, to
    /// go on from there), and none starts until «Продолжить».
    pub fn pause(&mut self) {
        self.paused = true;
        if let Some(t) = self.tasks.iter_mut().find(|t| t.state == State::Runs) {
            t.pausing = true;
            t.stop.store(true, Ordering::Relaxed);
        }
    }

    /// «Продолжить» after «Пауза»: the queue goes on (the caller starts the next task).
    pub fn go_on(&mut self) {
        self.paused = false;
    }

    /// «Продолжить» of a task stopped before («Отменить остальное»): what it did not do waits for its turn again, one
    /// task still, so one «Вернуть» undoes all of it.
    pub fn again(&mut self, id: u64) {
        if let Some(b) = self.get(id).filter(|t| t.state == State::Stopped).and_then(Task::rest) {
            self.forget.push(b);
        }
    }

    /// A retry is a continuation with its original game and undo journals.
    /// Remove the old retry target before the next frame can submit it again.
    pub(crate) fn retry(&mut self, id: u64) -> bool {
        let Some(i) = self.tasks.iter().position(|t| t.id == id) else { return false };
        let fixes = self.tasks[i].retry_fixes();
        if fixes.is_empty() { return false; }
        let mut task = self.tasks.remove(i);
        task.before = None; // what the first try brought is told
        if let Some(batch) = task.rest() { self.forget.push(batch); }
        task.fixes = fixes;
        task.files.retain(File::whole);
        self.tasks.push(task);
        true
    }

    /// «Поставить всё равно»: what a task left as it was for a problem goes in with that problem.
    pub fn anyway(&mut self, id: u64) -> bool {
        if let Some(t) = self.get(id) {
            let keys: Vec<String> = t.kept.iter().filter(|k| k.by_word()).flat_map(|k| k.keys.clone()).collect();
            t.agreed.extend(keys);
        }
        self.retry(id)
    }

    /// «Отменить остальное» of the task the pause holds: what it did stays, the rest is not done (it can still go on
    /// from «Готово»).
    pub fn cancel(&mut self, id: u64) {
        if let Some(t) = self.get(id).filter(|t| t.state == State::Waits) {
            (t.state, t.ended) = (State::Stopped, crate::time::now());
        }
        self.unpause_if_idle();
    }

    /// «Остановить» of one task, while the queue goes on: a waiting one leaves it, the running one breaks off the change
    /// in hand. What it did not do can still be done from «Готово».
    pub fn stop(&mut self, id: u64) {
        match self.get(id) {
            Some(t) if t.state == State::Runs => {
                t.pausing = false;
                t.stop.store(true, Ordering::Relaxed);
            }
            Some(t) if t.previous_ok > 0 => self.cancel(id),
            _ => self.remove(id),
        }
    }

    /// Takes away a task that ended with nothing done, when the player does not want it any more.
    pub fn drop_ended(&mut self, id: u64) {
        self.tasks.retain(|t| t.id != id || t.active());
    }

    /// Nothing left to hold: the pause ends by itself, so what is asked next is not held unseen.
    fn unpause_if_idle(&mut self) {
        if !self.tasks.iter().any(|t| matches!(t.state, State::Waits | State::Runs | State::Checking)) {
            self.paused = false;
        }
    }

    /// Whether a task not done yet works on this game.
    pub fn busy_with(&self, root: &Path) -> bool {
        self.waiting().any(|t| t.game.root == root)
    }

    /// Takes a waiting task (or one waiting for the player) out of the queue.
    pub fn remove(&mut self, id: u64) {
        self.tasks.retain(|t| t.id != id || !matches!(t.state, State::Waits | State::Decide));
        self.unpause_if_idle();
    }

    /// The tasks ended so far, the last first: «Готово».
    pub fn ended(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().rev().filter(|t| matches!(t.state, State::Done | State::Stopped))
    }

    /// Whether task `id` may start now: it is not one of several undos asked at once (`Task::after`), or the one before
    /// it went whole. Else the undos would put files back out of order: it waits for the player (`State::Decide`, its
    /// `why` made from how many of them do not start), and the ones after it leave the queue.
    pub fn may_start(&mut self, id: u64) -> bool {
        let Some(before) = self.tasks.iter().find(|t| t.id == id).and_then(|t| t.after) else { return true };
        if self.tasks.iter().any(|t| t.id == before && t.state == State::Done && t.failed() == 0) {
            return true;
        }
        let copies = self.tasks.iter().any(|t| t.id == before && t.fixes.iter().all(|f| matches!(f, Fix::CopyWorld { .. })));
        let mut rest = Vec::new();
        let mut last = id;
        while let Some(t) = self.tasks.iter().find(|t| t.after == Some(last) && t.state == State::Waits) {
            last = t.id;
            rest.push(last);
        }
        self.tasks.retain(|t| !rest.contains(&t.id));
        if let Some(t) = self.get(id) {
            (t.state, t.why) = (State::Decide, if copies { Reason::Copies } else { Reason::Undo(rest.len() + 1) });
        }
        false
    }

    /// The tasks waiting for the player.
    pub fn deciding(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|t| t.state == State::Decide)
    }

    /// The work for a game (`profile`: its version, for the official launcher's that share a folder), for the list of
    /// games: how far the running task is, if it is this game's, and how many of its tasks wait.
    pub fn work_of(&self, root: &Path, profile: &str) -> Option<(Option<f32>, usize)> {
        let mine = |t: &&Task| t.game.root == root && t.game.p.id == profile && t.game.at.is_none();
        let running = self.running().filter(mine).map(Task::part);
        let waiting = self.waiting().filter(mine).filter(|t| t.state == State::Waits).count();
        (running.is_some() || waiting > 0).then_some((running, waiting))
    }

    /// The fixes of a game in tasks not done yet: a button whose fix is among them is not pressed twice.
    pub fn queued(&self, root: &Path) -> Vec<Fix> {
        self.waiting().filter(|t| t.game.root == root).flat_map(|t| t.fixes.iter().cloned()).collect()
    }

    pub fn has(&self, root: &Path, f: &Fix) -> bool {
        self.waiting().any(|t| t.game.root == root && t.fixes.contains(f))
    }

    /// The rows of a game's list that have a fix in the queue, by file.
    pub fn rows(&self, root: &Path) -> HashMap<PathBuf, Row> {
        let paths = self.waiting().filter(|t| t.game.root == root).flat_map(|t| t.fixes.iter().map(key));
        paths.filter_map(|k| if let Key::Path(p) = &k { Some((p.clone(), self.row(root, &k)?)) } else { None }).collect()
    }

    /// The row of a game's file or project in a list, while a task not ended yet has a fix for it.
    pub fn row(&self, root: &Path, k: &Key) -> Option<Row> {
        let t = self.waiting().find(|t| t.game.root == root && t.fixes.iter().any(|f| &key(f) == k))?;
        if let Some((_, ok)) = t.done.iter().find(|(d, _)| &key(d) == k) {
            return Some(if *ok { Row::Went } else { Row::Failed });
        }
        if t.state != State::Runs {
            return Some(Row::Waits);
        }
        // An update: its new file, as it comes.
        let file = t.fixes.iter().find_map(|f| match f {
            Fix::Rollback(req) if &Key::Path(req.old.clone()) == k => Some(req.new.file.as_str()),
            Fix::Update { old, new, .. } if &Key::Path(old.clone()) == k => Some(new.file.as_str()),
            _ => None,
        });
        let coming = file.and_then(|n| t.files.iter().find(|f| f.file == n));
        Some(match coming {
            Some(f) if f.size > 0 => Row::Coming(f.got as f32 / f.size as f32),
            _ => Row::Waits,
        })
    }

    /// A task's worker sent this.
    pub fn on(&mut self, e: Event) {
        match e {
            Event::MissingVersion(id, old, now) => {
                if let Some(t) = self.get(id) { (t.state, t.why) = (State::Decide, Reason::Version(old, now)); }
            }
            Event::Started(id, path) => {
                if let Some(t) = self.get(id) { t.batch = Some(path); }
            }
            Event::Coming(id, files) => {
                if let Some(t) = self.get(id) {
                    for (file, name, got, size) in files {
                        match t.files.iter_mut().find(|f| f.file == file) {
                            Some(f) => (f.got, f.size, f.why) = (got, size, None),
                            None => t.files.push(File { sort: t.sort_of(&file), file, name, got, size, why: None }),
                        }
                    }
                }
            }
            Event::Failed(id, file, name, why, help) => {
                if let Some(t) = self.get(id) {
                    match t.files.iter_mut().find(|f| f.file == file) {
                        Some(f) => f.why = Some((why, help)),
                        None => t.files.push(File { sort: t.sort_of(&file), name, file, why: Some((why, help)), ..Default::default() }),
                    }
                }
            }
            Event::Kept(id, kept) => {
                if let Some(t) = self.get(id) { t.kept = kept; }
            }
            Event::Waiting(id, w) => {
                if let Some(t) = self.get(id) {
                    t.wait = w;
                }
            }
            Event::Tried(id, f, ok) => {
                if ok && let Fix::Restore(path) = f.as_ref() {
                    self.restored(path);
                    for t in &mut self.tasks {
                        if t.batch.as_ref() == Some(path) {
                            t.batch = None;
                        }
                        t.earlier.retain(|p| p != path);
                    }
                }
                if let Some(t) = self.get(id) {
                    t.done.push((*f, ok));
                }
            }
            Event::Applied(id, a) => {
                if let Some(t) = self.get(id) {
                    t.journal_failed |= a.journal_failed;
                    (t.batch, t.state, t.wait) = (a.batch, State::Checking, Wait::Nothing);
                }
            }
            Event::Checked(id) => {
                if let Some(t) = self.get(id) {
                    if t.holds() {
                        // Paused: it waits again with what it did not do; the files that came in part stay, to go on.
                        if let Some(b) = t.rest() {
                            self.forget.push(b);
                        }
                    } else {
                        // Paused after its last change: nothing was cut short, it is done.
                        let state = if t.stopped() { State::Stopped } else { State::Done };
                        (t.state, t.pausing, t.ended) = (state, false, crate::time::now());
                    }
                }
                self.unpause_if_idle();
                // Only the last few done ones are kept, for «Готово».
                let done: Vec<u64> = self.tasks.iter().filter(|t| matches!(t.state, State::Done | State::Stopped)).map(|t| t.id).collect();
                let old = done.len().saturating_sub(KEEP_DONE);
                self.tasks.retain(|t| !done[..old].contains(&t.id));
            }
        }
    }

    /// The worker of a task: what it tells the window, and what it asks. `held` says whether the game holds its files
    /// now (it is open).
    pub fn watcher(&self, id: u64, tell: impl Fn(Event) + Send + Sync + 'static, held: impl Fn() -> bool + Send + Sync + 'static) -> Arc<dyn Watch> {
        let stop = self.tasks.iter().find(|t| t.id == id).map(|t| t.stop.clone()).unwrap_or_default();
        Arc::new(Watcher { id, tell: Box::new(tell), held: Box::new(held), stop, coming: Mutex::default() })
    }
}

/// What a task's worker tells the window as it goes.
#[derive(Debug)]
pub enum Event {
    MissingVersion(u64, String, String),
    Started(u64, PathBuf),
    Coming(u64, Vec<(String, String, u64, u64)>), // files coming: file, name to show, bytes here, size
    Failed(u64, String, String, String, Help), // a file that did not come: file, name, why, what helps
    Waiting(u64, Wait),
    Kept(u64, Vec<crate::stage::Kept>), // what stays as it was, and why
    Tried(u64, Box<Fix>, bool), // a fix done (true) or failed
    Applied(u64, Applied), // its fixes are done
    Checked(u64),          // its game was read again: the task is over
}

/// What came of a task's fixes.
#[derive(Debug, Default)]
pub struct Applied {
    pub journal_failed: bool,
    pub batch: Option<PathBuf>, // its backup folder, when it changed something to undo
    pub failed: usize,
    pub dangers: Vec<String>, // files the antivirus kept out
    pub freed: u64,           // what a cleaning freed, in bytes
}

/// Done tasks kept for «Готово».
const KEEP_DONE: usize = 5;

/// The tasks still waiting when Modivi was closed, in the game's own Modivi folder (`Saved` each).
const SAVED: &str = "queue.json";

/// Those from the first one that Modivi 0.1.0 does not know (`since_010`) on. It cannot read a list with such a task, and
/// would write its own over it: in a file of their own they wait until this version, or a newer one, is back.
const SAVED_NEWER: &str = "queue-newer.json";

/// Whether 0.1.0 does not know this change. A new one says so here.
fn since_010(f: &Fix) -> bool {
    match f {
        Fix::CopyWorld { .. } | Fix::WorldBack { .. } | Fix::Carry(_) => true,
        Fix::Backup(_) | Fix::Rollback(_) | Fix::Enable(_) | Fix::Update { .. } | Fix::Install { .. } | Fix::Get { .. } | Fix::Options(_) | Fix::Extract { .. }
        | Fix::Foreign { .. } | Fix::World { .. } | Fix::Toggle { .. } | Fix::On { .. } | Fix::Disable(_) | Fix::Restore(_) | Fix::Loader { .. } | Fix::Pick { .. }
        | Fix::Memory { .. } | Fix::Clean(_) | Fix::Write { .. } | Fix::NewInstall { .. } | Fix::Settings { .. } | Fix::Unmake { .. } => false,
    }
}

/// The tasks kept for the game in `root`, in their order.
fn saved(root: &Path) -> Vec<Saved> {
    let read = |file: &str| crate::game::scan::read_json::<Vec<Saved>>(&crate::game::prefs::home(root).join(file)).unwrap_or_default();
    let mut all = read(SAVED);
    for t in read(SAVED_NEWER) {
        if !all.contains(&t) {
            all.push(t); // else a closing cut short between the two files left it in both
        }
    }
    all
}

/// Keeps `tasks`, and nothing else, for the game in `root`.
fn save(root: &Path, tasks: &[Saved]) {
    let (older, newer) = tasks.split_at(tasks.iter().position(|t| t.fixes.iter().any(since_010)).unwrap_or(tasks.len()));
    for (file, list) in [(SAVED_NEWER, newer), (SAVED, older)] {
        let path = crate::game::prefs::home(root).join(file);
        if list.is_empty() {
            let _ = std::fs::remove_file(&path);
        } else if crate::game::prefs::write_whole(&path, &serde_json::to_vec_pretty(list).unwrap_or_default()).is_err() {
            return; // what could not go into the one file stays in the other
        }
    }
}

/// A task not done, kept for next time: its title, the version of the game it was for (the official launcher's share
/// one folder), and its fixes. An undo keeps its being one: its fixes are `Fix::Restore`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Saved {
    pub title: String,
    pub profile: String,
    pub fixes: Vec<Fix>,
}

/// What is left of a game's work from before: the fixes of a task cut short (Modivi closed or the computer off while
/// it ran; from its journal) and the tasks that waited when Modivi was closed.
#[derive(Clone, Debug)]
pub struct Left {
    pub root: PathBuf,
    pub batch: Option<(PathBuf, String)>, // the batch cut short, and the version of the game it was for
    pub tasks: Vec<Saved>,
}

impl Left {
    /// Its tasks for the game shown at version `profile`.
    pub fn of(&self, profile: &str) -> impl Iterator<Item = &Saved> {
        self.tasks.iter().filter(move |t| t.profile == profile)
    }

    /// What is left for the other versions of the game, once version `profile`'s is taken; None: nothing.
    pub fn without(&self, profile: &str) -> Option<Left> {
        let tasks: Vec<Saved> = self.tasks.iter().filter(|t| t.profile != profile).cloned().collect();
        let batch = self.batch.clone().filter(|(_, p)| p != profile);
        (!tasks.is_empty()).then(|| Left { root: self.root.clone(), batch, tasks })
    }
}

/// What is left of the work in the game `root`, if anything. A deletion for good is never among it: that is asked
/// about every time, with its own wait.
pub fn left(root: &Path) -> Option<Left> {
    crate::game::doing::settle(root);
    let cut = crate::game::changes::left_over(root).and_then(|(b, l)| {
        let mut fixes = serde_json::from_value::<Vec<Fix>>(l["fixes"].clone()).ok()?;
        fixes.retain(|f| !matches!(f, Fix::Clean(_)));
        if fixes.is_empty() { return None; }
        Some((b, Saved { title: String::new(), profile: l["profile"].as_str().unwrap_or_default().to_string(), fixes }))
    });
    let mut tasks = saved(root);
    // A task cut short is in both: what its folder had left, and the queue kept as Modivi closed. Said once.
    if let Some((_, saved)) = &cut {
        for t in tasks.iter_mut().filter(|t| t.profile == saved.profile) {
            t.fixes.retain(|f| !saved.fixes.contains(f));
        }
    }
    let batch = cut.map(|(b, saved)| {
        let profile = saved.profile.clone();
        tasks.insert(0, saved);
        (b, profile)
    });
    for t in &mut tasks {
        t.fixes.retain(|f| !matches!(f, Fix::Clean(_)));
    }
    tasks.retain(|t| !t.fixes.is_empty());
    (!tasks.is_empty()).then(|| Left { root: root.to_path_buf(), batch, tasks })
}

/// Forgets what was left for version `profile` of the game: it was put in the queue again, or the player did not want
/// it. What was left for other versions (the card shows only the version shown) stays for them.
pub fn forget(l: &Left, profile: &str) {
    if let Some((b, _)) = l.batch.as_ref().filter(|(_, p)| p == profile) {
        crate::game::changes::forget_left(b);
    }
    let mut kept = saved(&l.root);
    kept.retain(|t| t.profile != profile);
    save(&l.root, &kept);
}

/// Keeps the tasks not done (`tasks`: a game, a title and the fixes not tried yet), each game's in its own folder, to
/// be offered when Modivi opens next time. Servers' tasks are not kept: their folder is shown by its own page. Nor is a
/// deletion for good: that is asked about every time. Nor one that is to make a game no launcher knows yet: its folder would be seen by nobody.
pub fn keep(tasks: &[(Game, String, Vec<Fix>)]) {
    let mut by: HashMap<&Path, Vec<Saved>> = HashMap::new();
    for (g, title, fixes) in tasks.iter().filter(|(g, _, fixes)| g.at.is_none() && !lost(g, fixes)) {
        let fixes: Vec<Fix> = fixes.iter().filter(|f| !matches!(f, Fix::Clean(_))).cloned().collect();
        if !fixes.is_empty() {
            by.entry(&g.root).or_default().push(Saved { title: title.clone(), profile: g.p.id.clone(), fixes });
        }
    }
    for (root, list) in by {
        // The player may still be deciding about last time's work, including another profile in this folder.
        let mut kept = saved(root);
        for task in list {
            if !kept.iter().any(|old| old.profile == task.profile && old.fixes == task.fixes) {
                kept.push(task);
            }
        }
        save(root, &kept);
    }
}

/// The mods a batch takes away or switches off that switched-on mods (not going too) need: each with those that need it,
/// by index in the report.
pub fn needed(r: &Report, fixes: &[Fix]) -> Vec<(usize, Vec<usize>)> {
    let find = |p: &PathBuf| r.items.iter().position(|it| &it.path == p);
    let leaving: Vec<usize> = fixes
        .iter()
        .filter_map(|f| match f {
            Fix::Toggle { path, on: false, .. } | Fix::Backup(path) => find(path),
            _ => None,
        })
        .collect();
    leaving
        .iter()
        .map(|&i| (i, r.needed_by.get(i).into_iter().flatten().copied().filter(|j| !leaving.contains(j) && r.items[*j].enabled).collect::<Vec<_>>()))
        .filter(|(_, users)| !users.is_empty())
        .collect()
}

/// What the removals of a batch break, as the question before them told it (`checks::key`).
pub fn needed_keys(r: &Report, fixes: &[Fix]) -> Vec<String> {
    let gives = |i: usize| std::iter::once(&r.items[i].local.id).chain(r.items[i].local.provides.iter().map(|(id, _)| id));
    needed(r, fixes).into_iter().flat_map(|(i, users)| users.into_iter().flat_map(move |j| gives(i).map(move |id| format!("missing|{}|{id}", r.items[j].id())))).collect()
}

/// `needed` by name: what the question at a press told, and what the newest reading says when the task's turn comes.
pub fn needed_names(r: &Report, fixes: &[Fix]) -> Vec<(String, Vec<String>)> {
    needed(r, fixes).into_iter().map(|(i, users)| (r.items[i].name().to_string(), users.into_iter().map(|j| r.items[j].name().to_string()).collect())).collect()
}

/// Of what the newest reading says a task's removals break (`now`), what the question at its press did not tell
/// (`asked`): the player decides about that.
pub fn needed_new(asked: &[(String, Vec<String>)], now: Vec<(String, Vec<String>)>) -> Vec<(String, Vec<String>)> {
    now.into_iter()
        .filter_map(|(name, users)| {
            let told = asked.iter().find(|(n, _)| *n == name).map(|(_, u)| u.as_slice()).unwrap_or(&[]);
            let new: Vec<String> = users.into_iter().filter(|u| !told.contains(u)).collect();
            (!new.is_empty()).then_some((name, new))
        })
        .collect()
}

/// The official launcher's version a task was asked for is not among those there (`profiles`), and the task does not
/// bring it itself, as a first start with mods does: its loader makes it.
pub fn gone(g: &Game, fixes: &[Fix], profiles: &[Profile]) -> bool {
    let brings = |f: &Fix| matches!(f, Fix::Loader { version, mc } if *version == g.p.loader_ver && *mc == g.p.mc);
    g.at.is_none() && g.p.official() && g.p.install.is_empty() && !profiles.iter().any(|p| p.id == g.p.id) && !fixes.iter().any(brings)
}

/// Whether a game is still to be put beside another one: all it takes from there is one copy.
pub fn carries(fixes: &[Fix]) -> bool {
    fixes.iter().any(|f| matches!(f, Fix::Carry(_)))
}

/// Whether closing Modivi loses the work left of a task: a new game to be made that its launcher does not know yet.
pub fn lost(g: &Game, fixes: &[Fix]) -> bool {
    fixes.iter().any(Fix::makes_game) && !crate::launcher::fresh::begun(&g.root)
}

/// Whether all a task does is copy worlds or put them back.
pub fn worlds_only(fixes: &[Fix]) -> bool {
    !fixes.is_empty() && fixes.iter().all(|f| matches!(f, Fix::CopyWorld { .. } | Fix::WorldBack { .. }))
}

/// A task's fixes made again from the newest reading of its game, when its turn comes (tasks before it may have changed
/// the game): a mod put in knows what is there by now (no library twice), an update starts from the file there now, and
/// one that is done already (or whose mod is gone) is left out.
pub fn replan(fixes: &[Fix], r: &Report) -> Vec<Fix> {
    fixes
        .iter()
        .filter_map(|f| match f {
            Fix::Install { project, kind, version, .. } => Some(Fix::Install { project: project.clone(), kind: *kind, have: r.have_for_install(project), version: version.clone() }),
            // In already: put in before it was cut short, or by a task before this one.
            Fix::Get { kind: Kind::Mod, new } if let Some(it) = r.items.iter().find(|it| it.current.as_ref().is_some_and(|c| c.project == new.project && !new.project.is_empty())) => {
                let same = it.local.sha1 == new.sha1 || it.current.as_ref().is_some_and(|c| c.date >= new.date);
                (!same).then(|| Fix::Update { kind: Kind::Mod, old: it.path.clone(), new: new.clone() })
            }
            Fix::Update { kind, old, new } if !r.items.iter().any(|it| &it.path == old) => {
                let now = r.items.iter().find(|it| it.current.as_ref().is_some_and(|c| c.project == new.project))?;
                let there = now.current.as_ref().is_some_and(|c| c.version == new.version) || now.file == new.file;
                (!there).then(|| Fix::Update { kind: *kind, old: now.path.clone(), new: new.clone() })
            }
            Fix::Backup(path) | Fix::Disable(path) if !path.exists() => None,
            other => Some(other.clone()),
        })
        .collect()
}

impl Queue {
    /// A completed undo consumes the interrupted journal, but leaves unrelated saved tasks alone.
    fn restored(&mut self, path: &Path) {
        if let Some(left) = &mut self.left && left.batch.as_ref().is_some_and(|(p, _)| p == path) {
            left.batch = None;
            if !left.tasks.is_empty() {
                left.tasks.remove(0);
            }
            if left.tasks.is_empty() {
                self.left = None;
            }
        }
    }

    /// Whether the task `id` has ended (or is no more): what waited for it may look at its game now.
    pub fn over(&self, id: u64) -> bool {
        self.tasks.iter().find(|t| t.id == id).is_none_or(|t| !t.active())
    }
}

impl Task {
    pub(crate) fn retry_fixes(&self) -> Vec<Fix> {
        if self.state != State::Done { return Vec::new(); }
        let mut failed = Vec::new();
        // Keep the requested order even when downloads finished out of order.
        for fix in &self.fixes {
            if !failed.contains(fix) && self.done.iter().any(|(other, ok)| !ok && other == fix)
                && !self.done.iter().any(|(other, success)| *success && other == fix) {
                failed.push(fix.clone());
            }
        }
        failed
    }

    /// Whether «Пауза» cut it short: it goes back to wait with what is left (a pause after its last change does not).
    pub fn holds(&self) -> bool {
        self.pausing && self.stop.load(Ordering::Relaxed) && !self.left().is_empty()
    }

    /// Its fixes not done: not tried, or tried and failed (they are tried again when it goes on).
    pub fn left(&self) -> Vec<Fix> {
        self.fixes.iter().filter(|f| !self.done.iter().any(|(d, ok)| d == *f && *ok)).cloned().collect()
    }

    /// Back to wait for its turn with what is left: its plan is worked out again then (`replan`), the files it got
    /// part of are taken on from there, and its backup folder so far joins the earlier ones (one «Вернуть» for all).
    /// That folder is given back: the task holds what is left now, so its journal is to offer it no more at the next
    /// start (`changes::forget_left`, written off the window's thread).
    fn rest(&mut self) -> Option<PathBuf> {
        self.previous_ok += self.done.iter().filter(|(_, ok)| *ok).count();
        self.fixes = self.left();
        self.done.clear();
        self.kept.clear();
        (self.state, self.pausing, self.ended) = (State::Waits, false, 0);
        self.stop = Arc::default();
        let b = self.batch.take()?;
        self.earlier.push(b.clone());
        Some(b)
    }

    /// The problems the game has now (`r`) that it had not before this task, and that nobody was asked about; each is told
    /// once. A file it replaced is known by its new name too.
    pub(crate) fn brought(&mut self, r: &Report) -> Vec<crate::game::model::Issue> {
        let Some(before) = &mut self.before else { return Vec::new() };
        let renamed = |k: &String| self.done.iter().any(|(f, ok)| *ok && matches!(f, Fix::Update { old, new, .. }
            if old.file_name().is_some_and(|o| k.contains(&new.file) && before.contains(&k.replace(&new.file, &o.to_string_lossy())))));
        let new: Vec<_> = crate::game::checks::keys(r).into_iter().filter(|(k, _)| !before.contains(k) && !crate::game::checks::taken(&self.agreed, k) && !renamed(k)).map(|(k, i)| (k, i.clone())).collect();
        before.extend(new.iter().map(|(k, _)| k.clone()));
        new.into_iter().map(|(_, i)| i).collect()
    }

    /// Its backup folders, the newest first: what «Вернуть» puts back.
    pub fn batches(&self) -> Vec<PathBuf> {
        self.batch.iter().chain(self.earlier.iter().rev()).cloned().collect()
    }
}

/// How often the bytes coming are told: the window draws a frame for each.
const TELL_EVERY: Duration = Duration::from_millis(250);

/// How often a task waiting for the game or the internet looks again.
const LOOK_EVERY: [Duration; 2] = [Duration::from_secs(3), Duration::from_secs(30)];

/// Where to knock to learn whether the internet is back: Modrinth's file server, which every download comes from.
const PROBE: &str = "https://cdn.modrinth.com/";

struct Watcher {
    id: u64,
    tell: Box<dyn Fn(Event) + Send + Sync>,
    held: Box<dyn Fn() -> bool + Send + Sync>,
    stop: Arc<AtomicBool>,
    coming: Mutex<Coming>,
}

/// The bytes of files coming not told yet, and when they were told last.
#[derive(Default)]
struct Coming {
    files: HashMap<String, (String, u64, u64)>,
    told: Option<Instant>,
}

impl Watcher {
    /// Waits until `over` says so (looked at every `every`), or «Остановить»; told as `w` meanwhile.
    fn wait(&self, w: Wait, every: Duration, over: impl Fn() -> bool) -> bool {
        (self.tell)(Event::Waiting(self.id, w));
        let mut since = Instant::now();
        let over = loop {
            if self.stopped() {
                break false;
            }
            if since.elapsed() >= every {
                if over() {
                    break true;
                }
                since = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        (self.tell)(Event::Waiting(self.id, Wait::Nothing));
        over
    }
}

impl Watch for Watcher {
    fn coming(&self, file: &str, name: &str, got: u64, size: u64) {
        let Ok(mut c) = self.coming.lock() else { return };
        c.files.insert(file.to_string(), (name.to_string(), got, size));
        // A file begun or whole is told at once; the bytes between, at most every `TELL_EVERY`.
        let due = got == 0 || (size > 0 && got >= size) || c.told.is_none_or(|at| at.elapsed() >= TELL_EVERY);
        if due {
            c.told = Some(Instant::now());
            let files = c.files.drain().map(|(file, (name, got, size))| (file, name, got, size)).collect();
            (self.tell)(Event::Coming(self.id, files));
        }
    }

    fn failed(&self, file: &str, name: &str, why: &str, help: Help) {
        (self.tell)(Event::Failed(self.id, file.to_string(), name.to_string(), why.to_string(), help));
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn wait_online(&self) -> bool {
        self.wait(Wait::Internet, LOOK_EVERY[1], || crate::net::download::online(PROBE))
    }

    fn hold(&self) {
        if (self.held)() {
            self.wait(Wait::Game, LOOK_EVERY[0], || !(self.held)());
        }
    }

    fn launcher(&self) {
        let open = || crate::launcher::starter::launcher_open() == Some(true);
        if open() {
            self.wait(Wait::Launcher, LOOK_EVERY[0], || !open());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Kind;

    fn game(root: &str) -> Game {
        Game { root: root.into(), p: Profile { id: "fabric".into(), ..Default::default() }, at: None, name: String::new() }
    }

    /// The player goes back to 0.1.0 with work left. It reads `queue.json` whole or not at all and writes its own over what
    /// it could not read: nothing it does not know is there. Back here, all is offered in its order, with 0.1.0's own.
    #[test]
    fn work_left_outlives_an_older_modivi() {
        let root = crate::testkit::game_folder("queue-older");
        std::fs::create_dir_all(crate::game::prefs::home(&root)).unwrap();
        let (file, newer) = (crate::game::prefs::home(&root).join(SAVED), crate::game::prefs::home(&root).join(SAVED_NEWER));
        let g = Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: "g".into() };
        let jar = |f: &str| Fix::Backup(f.into());
        let copy = Fix::CopyWorld { world: "Остров".into() };
        let task = |title: &str, fixes: Vec<Fix>| (g.clone(), title.to_string(), fixes);
        let titles = |tasks: &[Saved]| tasks.iter().map(|t| t.title.clone()).collect::<Vec<_>>().join(" ");
        let here = || left(&root).map_or(String::new(), |l| titles(&l.tasks));
        let there = || titles(&crate::game::scan::read_json::<Vec<Saved>>(&file).unwrap_or_default());

        keep(&[task("a", vec![jar("a")]), task("copy", vec![copy, jar("b")]), task("c", vec![jar("c")])]);
        assert_eq!((there(), here()), ("a".into(), "a copy c".into()), "what comes after the copy waits for it");
        assert!(!std::fs::read_to_string(&file).unwrap().contains("CopyWorld"));
        // 0.1.0 adds a task to those it read.
        let mut list: Vec<Saved> = crate::game::scan::read_json(&file).unwrap();
        list.push(Saved { title: "old".into(), profile: g.p.id.clone(), fixes: vec![jar("d")] });
        std::fs::write(&file, serde_json::to_vec(&list).unwrap()).unwrap();
        assert_eq!(here(), "a old copy c");
        // All in one file, as a build before this wrote it: parted as soon as it is written again.
        std::fs::write(&file, serde_json::to_vec(&saved(&root)).unwrap()).unwrap();
        std::fs::remove_file(&newer).unwrap();
        keep(&[task("e", vec![jar("e")])]);
        assert_eq!((there(), here()), ("a old".into(), "a old copy c e".into()));
        // Cut short between the two files: said once.
        std::fs::write(&file, serde_json::to_vec(&saved(&root)).unwrap()).unwrap();
        assert_eq!(here(), "a old copy c e");
        forget(&left(&root).unwrap(), &g.p.id);
        assert!(left(&root).is_none() && !file.exists() && !newer.exists());
        let _ = std::fs::remove_dir_all(root);
    }

    /// A first start with mods is for a version the launcher does not have yet: its loader makes it. Another loader, or
    /// none, does not; a version there is not gone.
    #[test]
    fn a_first_start_brings_its_version() {
        let mut g = game("/g");
        g.p = Profile { id: "fabric-loader-0.20.1-26.4".into(), mc: "26.4".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let plain = Profile { id: "26.3".into(), mc: "26.3".into(), ..Default::default() };
        let loader = |v: &str| Fix::Loader { version: v.into(), mc: "26.4".into() };
        let game_there = [plain, g.p.clone()];
        assert!(gone(&g, &[Fix::Backup("/g/mods/a.jar".into())], &game_there[..1]));
        assert!(gone(&g, &[loader("0.19.0")], &game_there[..1]));
        assert!(!gone(&g, &[loader("0.20.1")], &game_there[..1]));
        assert!(!gone(&g, &[], &game_there));
    }

    #[test]
    fn close_now_leaves_the_next_task_waiting() {
        let mut q = Queue::default();
        q.pause();
        let first = q.push("first".into(), game("/g"), vec![], Default::default());
        let next = q.push("next".into(), game("/g"), vec![], Default::default());
        q.get(first).unwrap().state = State::Checking;
        q.go_on();
        q.close = Close::Now;
        q.on(Event::Checked(first));
        assert!(q.running().is_none() && q.next_up().is_none());
        assert_eq!(q.waiting().next().unwrap().id, next);
    }

    /// Closing is asked about while files go in or wait to, not while the game is only read again after them.
    #[test]
    fn a_close_asks_only_about_work_it_cuts_short() {
        let mut q = Queue::default();
        assert!(!q.cut_short());
        let id = q.push("first".into(), game("/g"), vec![], Default::default());
        assert!(q.cut_short(), "waits");
        q.get(id).unwrap().state = State::Runs;
        assert!(q.cut_short(), "runs");
        q.get(id).unwrap().state = State::Checking;
        assert!(q.busy() && !q.cut_short(), "read again");
        q.play_after = true;
        assert!(q.cut_short(), "the launcher is to open");
        q.play_after = false;
        let next = q.push("next".into(), game("/g"), vec![], Default::default());
        assert!(q.cut_short(), "another waits");
        // Paused, what waits is kept; but not a game put beside whose copy is still to be made.
        q.remove(next);
        q.get(id).unwrap().state = State::Waits;
        q.pause();
        assert!(!q.cut_short(), "kept for next time");
        q.get(id).unwrap().fixes = vec![Fix::Carry(Default::default())];
        assert!(q.cut_short(), "its copy would be lost");
        q.get(id).unwrap().fixes = vec![Fix::NewInstall { key: "k".into(), name: "Пак".into(), version: "26.3".into(), from: None }];
        assert!(q.cut_short(), "a pack's installation is not made yet");
    }

    /// One task at a time, in the order asked; a waiting one can be taken out, a running one cannot.
    #[test]
    fn one_at_a_time() {
        let mut q = Queue::default();
        let a = q.push("a".into(), game("/g"), vec![Fix::Backup("/g/mods/a.jar".into())], Default::default());
        let b = q.push("b".into(), game("/h"), vec![], Default::default());
        assert_eq!(q.next_up().map(|t| t.id), Some(a));
        q.get(a).unwrap().state = State::Runs;
        assert!(q.next_up().is_none(), "one runs");
        q.remove(a);
        assert!(q.get(a).is_some(), "running: not taken out");
        q.remove(b);
        assert!(q.get(b).is_none());
        assert!(q.busy_with(Path::new("/g")) && !q.busy_with(Path::new("/h")));
    }

    /// Several undos asked at once go a task each, the newest first, each after the one before. One that went whole lets
    /// the next start; one that failed holds the next for the player and takes the rest out of the queue, so no file
    /// comes back out of order. One taken out of the queue counts as not gone.
    #[test]
    fn undos_one_after_another() {
        let mut q = Queue::default();
        let undo = |n: &str| vec![Fix::Restore(format!("/g/modivi/backup/{n}").into())];
        let mut chain = Vec::new();
        for n in ["4", "3", "2", "1"] {
            let id = q.push(format!("undo {n}").into(), game("/g"), undo(n), (Vec::new(), true));
            q.get(id).unwrap().after = chain.last().copied();
            chain.push(id);
        }
        let run = |q: &mut Queue, id: u64, ok: bool| {
            assert_eq!(q.next_up().map(|t| t.id), Some(id));
            q.get(id).unwrap().state = State::Runs;
            let f = q.get(id).unwrap().fixes[0].clone();
            q.on(Event::Tried(id, Box::new(f), ok));
            q.on(Event::Applied(id, Applied { failed: usize::from(!ok), ..Default::default() }));
            q.on(Event::Checked(id));
        };
        assert!(q.may_start(chain[0]), "the first one waits for nothing");
        run(&mut q, chain[0], true);
        assert!(q.may_start(chain[1]), "the one before went whole");
        run(&mut q, chain[1], false);
        assert!(!q.may_start(chain[2]), "the one before failed");
        let t = q.get(chain[2]).unwrap();
        assert!(t.state == State::Decide && matches!(t.why, Reason::Undo(2)));
        assert!(q.get(chain[3]).is_none(), "the rest left the queue");
        assert!(q.next_up().is_none(), "nothing else to start");
        // Taken out before its turn: the next does not start either.
        let a = q.push("a".into(), game("/g"), undo("a"), (Vec::new(), true));
        let b = q.push("b".into(), game("/g"), undo("b"), (Vec::new(), true));
        q.get(b).unwrap().after = Some(a);
        q.remove(a);
        assert!(!q.may_start(b));
        assert_eq!(q.get(b).unwrap().state, State::Decide);
    }

    /// «Пауза» holds the whole queue: the running task, once its worker is over, waits again with what it did not do
    /// (a failed change too), and nothing starts; «Продолжить» goes on with it. Its backup folders stay together, for
    /// one «Вернуть».
    #[test]
    fn a_pause_holds_the_queue() {
        let mut q = Queue::default();
        let (a, b, c) = (Fix::Backup("/g/mods/a.jar".into()), Fix::Backup("/g/mods/b.jar".into()), Fix::Backup("/g/mods/c.jar".into()));
        let one = q.push("one".into(), game("/g"), vec![a.clone(), b.clone(), c.clone()], Default::default());
        let two = q.push("two".into(), game("/g"), vec![], Default::default());
        q.next_up().unwrap().state = State::Runs;
        q.pause();
        assert!(q.get(one).unwrap().stop.load(Ordering::Relaxed), "the running one stops");
        q.on(Event::Tried(one, Box::new(a.clone()), true));
        q.on(Event::Tried(one, Box::new(b.clone()), false));
        q.on(Event::Applied(one, Applied { batch: Some("/g/modivi/backup/1".into()), ..Default::default() }));
        q.on(Event::Checked(one));
        let t = q.get(one).unwrap();
        assert_eq!((t.state, t.fixes.clone()), (State::Waits, vec![b, c]), "it waits with what it did not do");
        assert!(!t.stop.load(Ordering::Relaxed) && t.done.is_empty());
        assert!(q.next_up().is_none() && !q.busy(), "nothing starts, nothing is at work");
        assert_eq!(q.held().map(|t| t.id), Some(one));
        assert_eq!(q.forget, [PathBuf::from("/g/modivi/backup/1")], "its journal offers the rest no more (written by the window's owner)");
        q.go_on();
        assert_eq!(q.next_up().map(|t| t.id), Some(one), "it goes on first");
        q.get(one).unwrap().state = State::Runs;
        q.on(Event::Applied(one, Applied { batch: Some("/g/modivi/backup/2".into()), ..Default::default() }));
        q.on(Event::Checked(one));
        let t = q.get(one).unwrap();
        assert_eq!(t.state, State::Done);
        assert_eq!(t.batches(), [PathBuf::from("/g/modivi/backup/2"), PathBuf::from("/g/modivi/backup/1")], "one «Вернуть» for both");
        assert_eq!(q.next_up().map(|t| t.id), Some(two));
    }

    /// «Пауза» after a task's last change, or while the game is read again after it: it is done (not stopped, so its note
    /// says «готово»), and with nothing else waiting the pause ends by itself; with another waiting, that one is held.
    #[test]
    fn a_pause_after_the_last_change_is_done() {
        let mut q = Queue::default();
        let a = Fix::Backup("/g/mods/a.jar".into());
        let one = q.push("one".into(), game("/g"), vec![a.clone()], Default::default());
        q.next_up().unwrap().state = State::Runs;
        q.on(Event::Tried(one, Box::new(a), true));
        q.pause();
        assert!(!q.get(one).unwrap().holds(), "nothing cut short: its note is told");
        q.on(Event::Applied(one, Applied { batch: Some("/g/modivi/backup/1".into()), ..Default::default() }));
        q.on(Event::Checked(one));
        let t = q.get(one).unwrap();
        assert_eq!((t.state, t.pausing), (State::Done, false));
        assert!(!q.paused, "nothing left to hold");
        assert!(q.forget.is_empty());
        // Paused while it is read again, with another waiting: it is done, and the other one is held.
        let b = Fix::Backup("/g/mods/b.jar".into());
        let two = q.push("two".into(), game("/g"), vec![b.clone()], Default::default());
        let three = q.push("three".into(), game("/g"), vec![], Default::default());
        q.next_up().unwrap().state = State::Runs;
        q.on(Event::Tried(two, Box::new(b), true));
        q.on(Event::Applied(two, Applied::default()));
        q.pause();
        q.on(Event::Checked(two));
        assert_eq!(q.get(two).unwrap().state, State::Done);
        assert!(q.paused && q.next_up().is_none(), "«three» is held");
        assert_eq!(q.held().map(|t| t.id), Some(three));
    }

    /// «Отменить остальное» of the task the pause holds: it ends stopped, with its rest kept for «Продолжить» there; with
    /// nothing else to hold, the pause ends by itself.
    #[test]
    fn the_rest_can_be_cancelled_and_taken_up_again() {
        let mut q = Queue::default();
        let (a, b) = (Fix::Backup("/g/mods/a.jar".into()), Fix::Backup("/g/mods/b.jar".into()));
        let one = q.push("one".into(), game("/g"), vec![a, b.clone()], Default::default());
        q.pause();
        q.cancel(one);
        assert_eq!(q.get(one).unwrap().state, State::Stopped);
        assert!(!q.paused, "nothing left to hold");
        q.again(one);
        let t = q.get(one).unwrap();
        assert_eq!((t.state, t.fixes.len()), (State::Waits, 2));
        assert_eq!(q.next_up().map(|t| t.id), Some(one));
        let _ = b;
    }

    /// A task cut short and kept as Modivi closed is offered once at the next start, not from both places.
    #[test]
    fn what_is_left_is_offered_once() {
        let root = crate::testkit::temp("queue-left-once");
        std::fs::create_dir_all(crate::game::prefs::home(&root)).unwrap();
        let fixes = vec![Fix::Backup(root.join("mods/a.jar")), Fix::Backup(root.join("mods/b.jar"))];
        let batch = crate::game::changes::backup_dir(&root).join("20261123-120000");
        std::fs::create_dir_all(&batch).unwrap();
        let journal = serde_json::json!({ "steps": [], "left": { "profile": "fabric", "fixes": fixes } });
        std::fs::write(batch.join("journal.json"), serde_json::to_vec(&journal).unwrap()).unwrap();
        keep(&[(Game { root: root.clone(), ..game("/g") }, "Обновить".into(), fixes.clone())]);
        let l = left(&root).expect("kept");
        assert_eq!(l.of("fabric").map(|t| t.fixes.len()).sum::<usize>(), 2, "{:?}", l.tasks);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A list row follows its fix: waiting, coming by its file's bytes, then gone in.
    #[test]
    fn a_row_follows_its_fix() {
        let mut q = Queue::default();
        let old = PathBuf::from("/g/mods/x-1.jar");
        let new = crate::game::model::Remote { file: "x-2.jar".into(), ..Default::default() };
        let id = q.push("u".into(), game("/g"), vec![Fix::Update { kind: Kind::Mod, old: old.clone(), new }], Default::default());
        let k = Key::Path(old);
        assert_eq!(q.row(Path::new("/g"), &k), Some(Row::Waits));
        assert_eq!(q.row(Path::new("/other"), &k), None, "another game");
        q.get(id).unwrap().state = State::Runs;
        q.on(Event::Coming(id, vec![("x-2.jar".into(), "X".into(), 25, 100)]));
        assert_eq!(q.row(Path::new("/g"), &k), Some(Row::Coming(0.25)));
        // One that failed before its first byte has its name too, not its file's.
        q.on(Event::Failed(id, "y-1.jar".into(), "Y".into(), "no".into(), Help::Retry));
        assert_eq!(q.get(id).unwrap().files.pop().map(|f| (f.file, f.name)), Some(("y-1.jar".into(), "Y".into())));
        q.on(Event::Tried(id, Box::new(q.tasks[0].fixes[0].clone()), true));
        assert_eq!(q.row(Path::new("/g"), &k), Some(Row::Went));
        assert!((q.get(id).unwrap().part() - 0.25).abs() < 1e-6);
    }

    /// What waited when Modivi closed comes back next time, with what a task cut short had left; forgotten once taken.
    #[test]
    fn left_comes_back() {
        let root = crate::testkit::temp("queue-left");
        std::fs::create_dir_all(crate::game::prefs::home(&root)).unwrap();
        assert!(left(&root).is_none());
        let fixes = vec![Fix::Backup(root.join("mods/a.jar"))];
        // A deletion for good is never kept: it is asked about every time.
        let with_clean = [fixes.clone(), vec![Fix::Clean(crate::apply::Clean::OldBackups)]].concat();
        keep(&[(Game { root: root.clone(), ..game("/g") }, "Убрать".into(), with_clean), (Game { root: root.clone(), ..game("/g") }, "Очистить".into(), vec![Fix::Clean(crate::apply::Clean::Icons)])]);
        let l = left(&root).expect("kept");
        assert_eq!(l.tasks, [Saved { title: "Убрать".into(), profile: "fabric".into(), fixes: fixes.clone() }]);
        assert_eq!(l.of("fabric").count(), 1);
        assert_eq!(l.of("another version").count(), 0, "kept for its own version of the game");
        forget(&l, "fabric");
        assert!(left(&root).is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn undo_clears_only_the_interrupted_card() {
        let root = crate::testkit::game_folder("undo-cut-queue");
        let file = root.join("mods/a.jar");
        let fix = Fix::Backup(file);
        let step = crate::game::changes::Undo { dir: "mods".into(), new: Some("b.jar".into()), ..Default::default() };
        let journal = serde_json::json!({"profile": "cut", "fixes": [fix.clone()]});
        crate::game::changes::write_journal_running(&root, "batch", Default::default(), &[step], &journal).unwrap();
        keep(&[(Game { root: root.clone(), ..game("/g") }, String::new(), vec![fix])]);
        let mut queue = Queue::new(left(&root));
        assert_eq!(queue.left.as_ref().unwrap().tasks.len(), 2);
        let path = crate::game::changes::backup_dir(&root).join("batch");
        queue.on(Event::Tried(1, Box::new(Fix::Restore(path)), true));
        let saved = queue.left.unwrap();
        assert_eq!(saved.tasks.len(), 1);
        assert_eq!(saved.tasks[0].profile, "fabric");
    }

    /// Two versions of the official launcher share one folder: what one of them had left is forgotten (put in the queue
    /// again, or not wanted) without the other's, which waits for its own version.
    #[test]
    fn left_for_one_version_only() {
        let root = crate::testkit::temp("queue-left-version");
        std::fs::create_dir_all(crate::game::prefs::home(&root)).unwrap();
        let other = Game { root: root.clone(), p: Profile { id: "neoforge".into(), ..Default::default() }, at: None, name: String::new() };
        keep(&[(Game { root: root.clone(), ..game("/g") }, "Убрать".into(), vec![Fix::Backup(root.join("mods/a.jar"))]), (other, "Обновить".into(), vec![Fix::Backup(root.join("mods/b.jar"))])]);
        let l = left(&root).expect("kept");
        assert_eq!(l.without("fabric").map(|r| r.tasks.len()), Some(1), "the card leaves the other version's for it");
        forget(&l, "fabric");
        let rest = left(&root).expect("the other version's stays");
        assert_eq!((rest.of("fabric").count(), rest.of("neoforge").count()), (0, 1));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A fix broken off by «Пауза» (or Modivi closing) is not among the done: it is kept for next time.
    #[test]
    fn a_stopped_fix_is_left() {
        let mut q = Queue::default();
        let (a, b) = (Fix::Backup("/g/mods/a.jar".into()), Fix::Backup("/g/mods/b.jar".into()));
        let id = q.push("t".into(), game("/g"), vec![a.clone(), b.clone()], Default::default());
        q.on(Event::Tried(id, Box::new(a), true)); // b was stopped: no word of it came
        assert_eq!(q.get(id).unwrap().left(), [b]);
        assert_eq!(q.get(id).unwrap().failed(), 0, "stopped is not failed");
    }

    /// What waits for a task (a friend's pack put in) may look at its game only once that task is over.
    #[test]
    fn over_once_checked() {
        let mut q = Queue::default();
        let id = q.push("t".into(), game("/g"), vec![], Default::default());
        assert!(!q.over(id));
        q.get(id).unwrap().state = State::Checking;
        assert!(!q.over(id), "its game is still being read");
        q.on(Event::Checked(id));
        assert!(q.over(id) && q.over(999));
    }

    /// The copies before a move are counted by themselves, and one task is stopped while the queue goes on.
    #[test]
    fn worlds_before_the_rest() {
        let copy = |w: &str| Fix::CopyWorld { world: w.into() };
        let back = Fix::WorldBack { copy: "backups/a.zip".into(), world: "Остров".into() };
        assert!(worlds_only(&[copy("Остров"), back.clone()]) && !worlds_only(&[copy("Остров"), Fix::Backup("a".into())]) && !worlds_only(&[]));
        let mut q = Queue::new(None);
        let game = Game { root: "/g".into(), p: crate::testkit::fabric_game(), at: None, name: "g".into() };
        let jar = Fix::Backup("/g/mods/a.jar".into());
        let id = q.push("move".into(), game.clone(), vec![copy("Остров"), copy("Проба"), jar.clone()], (vec![], false));
        q.get(id).unwrap().state = State::Runs;
        let coming = |q: &mut Queue, f: &str, got: u64, size: u64| q.on(Event::Coming(id, vec![(f.into(), f.into(), got, size)]));
        coming(&mut q, "Остров", 0, 100);
        coming(&mut q, "Проба", 0, 100);
        coming(&mut q, "Остров", 100, 100);
        let t = q.get(id).unwrap();
        assert!(t.copying() && t.part() == 0.5);
        // The mods' files are counted by themselves once all the copies are there: beside gigabytes they are nothing.
        coming(&mut q, "Проба", 100, 100);
        coming(&mut q, "a.jar", 1, 4);
        let t = q.get(id).unwrap();
        assert!(!t.copying() && t.part() == 0.25);
        assert_eq!(t.at_hand().map(|f| f.file.as_str()).collect::<Vec<_>>(), ["a.jar"]);
        // «Остановить» of the world's tab: that task only, and the queue is not paused.
        let next = q.push("next".into(), game, vec![back], (vec![], false));
        q.stop(id);
        let t = q.get(id).unwrap();
        assert!(t.stopped() && t.stop.load(Ordering::Relaxed) && !t.holds());
        q.on(Event::Tried(id, Box::new(copy("Остров")), true));
        q.on(Event::Applied(id, Applied::default()));
        q.on(Event::Checked(id));
        let t = q.get(id).unwrap();
        assert_eq!((t.state, t.left()), (State::Stopped, vec![copy("Проба"), jar]), "the copy made is not made again");
        assert!(!q.paused && q.next_up().is_some_and(|t| t.id == next));
        q.stop(next);
        assert!(q.tasks.iter().all(|t| t.id != next), "not begun: it leaves");
        q.drop_ended(id);
        assert!(q.tasks.is_empty());
    }

    /// When a task's turn comes, its fixes follow the game as it is by then: a mod put in knows the library an earlier
    /// task brought; an update starts from the file there now, or goes when that version is there already.
    #[test]
    fn a_task_follows_its_game() {
        let lib = |file: &str, ver: &str| {
            let mut it = crate::testkit::fabric_mod(file, "lib", ver, &[], &[]);
            it.current = Some(crate::game::model::Remote { project: "LIB".into(), version: ver.into(), file: file.rsplit('/').next().unwrap().into(), ..Default::default() });
            it
        };
        let r = Report { items: vec![lib("mods/lib-2.jar", "2")], ..Default::default() };
        let install = Fix::Install { project: "X".into(), kind: Kind::Mod, have: vec![], version: None };
        let to = |v: &str| crate::game::model::Remote { project: "LIB".into(), version: v.into(), file: format!("lib-{v}.jar"), ..Default::default() };
        let fixes = vec![
            install,
            Fix::Update { kind: Kind::Mod, old: "mods/lib-1.jar".into(), new: to("3") },
            Fix::Update { kind: Kind::Mod, old: "mods/lib-1.jar".into(), new: to("2") },
            Fix::Update { kind: Kind::Mod, old: "mods/gone-1.jar".into(), new: crate::game::model::Remote { project: "GONE".into(), ..to("2") } },
        ];
        let now = replan(&fixes, &r);
        assert_eq!(now.len(), 2, "{now:?}");
        assert!(matches!(&now[0], Fix::Install { have, .. } if have == &["LIB".to_string()]));
        assert!(matches!(&now[1], Fix::Update { old, new, .. } if old == Path::new("mods/lib-2.jar") && new.version == "3"));
    }

    /// A removal that the newest reading says breaks a mod the question did not name is for the player to decide.
    #[test]
    fn a_new_need_is_asked() {
        let asked = vec![("A".to_string(), vec!["B".to_string()])];
        assert!(needed_new(&asked, vec![("A".into(), vec!["B".into()])]).is_empty());
        assert_eq!(needed_new(&asked, vec![("A".into(), vec!["B".into(), "C".into()])]), [("A".to_string(), vec!["C".to_string()])]);
        assert_eq!(needed_new(&[], vec![("D".into(), vec!["E".into()])]).len(), 1);
    }

    /// Bytes are told at most four times a second, but a file's start and end at once; «Остановить» ends a wait.
    #[cfg(windows)]
    #[test]
    fn short_server_lock_does_not_park_a_task() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("queue-jar");
        let jar = root.join("fabric-server-launch.jar");
        std::fs::write(&jar, "test").unwrap();
        let crate::own_server::Look::Server(server) = crate::own_server::look(&root) else { panic!() };
        assert_eq!(server.jar.as_ref(), Some(&jar));
        let mut q = Queue::default();
        let id = q.push("t".into(), game("/g"), vec![], Default::default());
        let lock = std::fs::OpenOptions::new().read(true).share_mode(0).open(&jar).unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            drop(lock);
        });
        let w = q.watcher(id, |e| panic!("unexpected wait: {e:?}"), move || server.running());
        w.hold();
        release.join().unwrap();
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_watcher_tells_little() {
        let mut q = Queue::default();
        let id = q.push("t".into(), game("/g"), vec![], Default::default());
        let told = Arc::new(Mutex::new(Vec::new()));
        let t2 = told.clone();
        let w = q.watcher(id, move |e| t2.lock().unwrap().push(format!("{e:?}")), || true);
        for got in [0, 10, 20, 30, 100] {
            w.coming("f.jar", "F", got, 100);
        }
        let n = told.lock().unwrap().len();
        assert_eq!(n, 2, "{:?}", told.lock().unwrap());
        q.get(id).unwrap().state = State::Runs;
        q.pause();
        w.hold(); // the game «open» for ever: «Пауза» ends the wait
        assert!(w.stopped());
    }
}
