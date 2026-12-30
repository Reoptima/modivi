//! What an AI app left for the player (`ask`), in the window: its plan is worked out anew here, shown whole, and goes into
//! the queue as any other change; the file is taken away once that is over. So is its wish to take its change back. And
//! what AI apps did by themselves: the card on the first page.

use super::ask::{self, Ask};
use super::connect_view::Connect;
use super::plan::{self, Worked};
use super::clean;
use super::tools::{self, Args, Desk};
use crate::apply::Fix;
use crate::game::changes::{self, Batch, Said};
use crate::game::model::{Item, Kind, Report};
use crate::game::{causes, prefs};
use crate::queue::{Game, Title};
use crate::screens::history;
use crate::ui::fit::giving_way;
use crate::ui::icons::{self, Icon};
use crate::ui::term::plain;
use crate::ui::*;
use crate::world::{copies_move, mods as things};
use eframe::egui::{self, Label, RichText};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// What the window knows of the player's AI apps.
#[derive(Default)]
pub(crate) struct Ai {
    pub(super) root: PathBuf, // the game AI apps work with: the official launcher's (`prefs::main_root`)
    pub tools: bool, // the player's three ticks (`prefs::AI_TOOLS` and on)
    pub deeds: bool,
    pub alone: bool,
    pub connect: Connect,
    rung: Arc<AtomicBool>, // an AI app left something (`start::ring`)
    listens: bool,         // somebody hears that (`start::listen`)
    focused: Option<bool>, // whether the window was in front in the last frame
    now: Option<Now>,
    news: Vec<Batch>, // what AI apps did by themselves and the player has not seen yet, newest first
}

/// The request at hand.
struct Now {
    ask: Ask,
    stage: Stage,
    no: Option<egui::Id>, // «Отказаться» of its window, once that was drawn
    changed: bool,        // it was worked out anew, as the game's files changed while it waited
}

enum Stage {
    New,
    Reads,
    Asks(Box<Ready>),
    Again(Box<Ready>), // the player agreed: whether all is as it was shown is looked at
    Goes(u64),         // the task of the queue that does it
}

/// A plan worked out for the window.
#[derive(Clone)]
pub(crate) struct Ready {
    game: Game,
    label: String, // the game's version and loader
    mark: u64,     // the game's files as it knew them
    steps: Vec<(Fix, Vec<Said>)>,
    removal: Vec<(PathBuf, Vec<String>)>,
    wait: Vec<String>,
    warn: Vec<String>,
    helps: Vec<String>,
    why: String, // the AI app's words
    rows: Vec<Row>,
    checked: Option<bool>, // mods change: true, nothing speaks against it; false, not all could be read
}

#[derive(Clone, Debug, PartialEq)]
struct Row {
    what: String,
    how: String,
    size: Option<u64>,
}

/// A task of the queue that does what an AI app asked for: what `App::enqueue_as` is to know of it.
pub(crate) struct Going {
    pub id: String, // the plan's
    pub alone: bool, // without the player's yes
    pub said: Vec<(Fix, Said)>,
    pub removal: Vec<(PathBuf, Vec<String>)>,
}

pub(crate) enum Msg {
    Looked(Option<Ask>, Vec<Batch>),
    /// The plan `.0` (`.1`: to be taken back) worked out; whether it is the one that was shown.
    Worked(String, bool, Result<(Box<Ready>, bool), String>),
    Connected(super::connect::App, std::io::Result<bool>),
}

impl Ask {
    fn back(&self) -> bool {
        self.what.is_none()
    }
}

impl Ai {
    pub(crate) fn load(root: &Path) -> Ai {
        let on = |key| prefs::setting(root, key) == true;
        let main = prefs::shared(root).parent().unwrap_or(root).to_path_buf();
        Ai { tools: on(prefs::AI_TOOLS), deeds: on(prefs::AI_DEEDS), alone: on(prefs::AI_ALONE), connect: Connect::load(root), root: main, ..Default::default() }
    }

    /// For `start::listen`: an AI app left something.
    pub(crate) fn bell(&self, ctx: &egui::Context) -> impl Fn() + Send + 'static {
        let (rung, ctx) = (self.rung.clone(), ctx.clone());
        move || {
            rung.store(true, Relaxed);
            ctx.request_repaint();
        }
    }

    /// The player lets no AI app change the game any more: what waits goes, but what is being done is finished.
    pub(super) fn forget(&mut self) {
        if !matches!(self.now, Some(Now { stage: Stage::Goes(_), .. })) {
            self.now = None;
        }
    }
}

/// The batch of an AI app's plan is made (`batch`), or its change is taken back: written down, then the request goes. So
/// the AI app never finds it gone and nothing said of it.
pub(crate) fn carried(root: &Path, (id, alone): &(String, bool), batch: Option<&Path>, went: &[Fix], back: bool) {
    let old = went.iter().find_map(|f| if let Fix::Restore(p) = f { Some(p) } else { None });
    match (old, batch) {
        (Some(old), _) => changes::mark_ai(old, None, false),
        (None, Some(b)) if !back => changes::mark_ai(b, Some(id), *alone),
        _ => {}
    }
    ask::over(root, id, back);
}

fn work(root: &Path, ask: &Ask) -> Result<Ready, String> {
    let mut desk = Desk::new(root);
    let peeks = desk.peeks();
    let seen = desk.look()?;
    let (mark, r) = (seen.mark, &seen.report);
    let (w, why, rows) = match &ask.what {
        Some(what) => {
            let a = Args::read(what)?;
            let w = plan::work_out(root, r, &a, &peeks, true)?;
            if w.bad {
                return Err(w.told["problems"].as_array().into_iter().flatten().filter_map(|p| p.as_str()).collect::<Vec<_>>().join("\n"));
            }
            let rows = rows(r, &w);
            (w, a.why.unwrap_or_default(), rows)
        }
        None => {
            let (w, rows) = back(root, r, &ask.id)?;
            (w, String::new(), rows)
        }
    };
    if w.steps.is_empty() {
        return Err("Nothing is left to do.".into());
    }
    let p = r.profile.clone();
    let mods = |f: &Fix| matches!(f, Fix::Update { .. } | Fix::Get { kind: Kind::Mod, .. } | Fix::Enable(_) | Fix::Disable(_) | Fix::Loader { .. });
    Ok(Ready {
        label: p.label(),
        game: Game { root: root.to_path_buf(), name: p.label(), at: None, p },
        mark,
        checked: w.steps.iter().any(|(f, _)| mods(f)).then_some(!w.unsure),
        steps: w.steps,
        removal: w.removal,
        wait: w.wait,
        warn: w.warn,
        helps: w.helps,
        why: clean::foreign(&why, 300),
        rows,
    })
}

/// The change an AI app asks to take back: the worlds that would lose something by that are copied first.
fn back(root: &Path, r: &Report, id: &str) -> Result<(Worked, Vec<Row>), String> {
    let (batch, _) = changes::by_ai(root, Some(id)).ok_or("That change is not there any more.")?;
    let b = changes::batch(&batch).ok_or("That change is not there any more.")?;
    let (gone, older) = things::brought(r, &[&b]);
    let (wait, worlds) = things::losses(r, &gone, &older);
    let mut w = Worked { wait, ..Default::default() };
    if !worlds.is_empty() {
        w.removal.push((batch.clone(), worlds.iter().map(|w| w.name.clone()).collect()));
    }
    if copies_move::played_since(root, &b) {
        w.wait.push(t!("copies_move-mod-alone")); // only the player puts a world back
    }
    let mut rows: Vec<Row> = b.said.iter().map(|s| row(s, true)).collect();
    if rows.is_empty() {
        rows.push(Row { what: history::headline(&b, &r.items), how: String::new(), size: None });
    }
    w.steps.push((Fix::Restore(batch), Vec::new()));
    plan::copy_first(root, worlds, true, &mut w);
    rows.extend(w.worlds.iter().filter_map(copy_row));
    Ok((w, rows))
}

fn copy_row((_, name, size): &(String, String, Option<u64>)) -> Option<Row> {
    Some(Row { what: t!("mcp-do", act = "copy", name = name), how: String::new(), size: Some((*size)?) })
}

/// One change of a plan; `back`: it is taken back.
fn row(s: &Said, back: bool) -> Row {
    let (from, to) = if back { (&s.to, &s.from) } else { (&s.from, &s.to) };
    if !s.setting.is_empty() {
        let what = if s.name.is_empty() { t!("mcp-do-options") } else { t!("mcp-do-settings", name = &s.name) };
        return Row { what, how: t!("mcp-how-setting", name = &s.setting, from = from, to = to), size: None };
    }
    let act = match (from.is_empty(), to.is_empty(), back) {
        (false, false, false) => "update",
        (false, false, true) => "older",
        (true, _, false) => "add",
        (true, _, true) => "on",
        (_, true, false) => "off",
        (_, true, true) => "remove",
    };
    let how = if act == "update" || act == "older" { t!("mcp-how-versions", from = from, to = to) } else { String::new() };
    Row { what: t!("mcp-do", act = act, name = &s.name), how, size: None }
}

/// All a plan does, a row for each mod and for each file of settings.
fn rows(r: &Report, w: &Worked) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    let item = |p: &Path| r.items.iter().find(|it| it.path == p);
    let mut copied: Vec<&str> = Vec::new(); // the worlds a row tells of already
    for (f, said) in &w.steps {
        let Some(first) = said.first() else { continue };
        let mut one = row(first, false);
        match f {
            Fix::Update { old, new, .. } => {
                if item(old).and_then(|it| it.current.as_ref()).is_some_and(|c| new.date < c.date) {
                    one.what = t!("mcp-do", act = "older", name = &first.name);
                }
                one.how = t!("mcp-how-modrinth", versions = one.how);
                one.size = Some(new.size).filter(|s| *s > 0);
            }
            Fix::Get { new, .. } => {
                one.how = t!("mcp-how-modrinth", versions = &first.to);
                one.size = Some(new.size).filter(|s| *s > 0);
            }
            Fix::Enable(_) => one.what = t!("mcp-do", act = "on", name = &first.name),
            Fix::Disable(_) => {}
            _ => {
                let more = said.iter().skip(1).map(|s| row(s, false).how);
                one.how = std::iter::once(one.how).chain(more).filter(|h| !h.is_empty()).collect::<Vec<_>>().join("\n");
            }
        }
        if let Fix::Update { old: p, .. } | Fix::Disable(p) = f && let Some((_, worlds)) = w.removal.iter().find(|(q, _)| q == p) {
            let its: Vec<_> = w.worlds.iter().filter(|(dir, ..)| worlds.contains(dir)).collect();
            let names: Vec<String> = its.iter().map(|(_, name, _)| name.clone()).collect();
            let fresh = its.iter().filter(|(dir, ..)| !copied.contains(&dir.as_str()));
            let size: u64 = fresh.filter_map(|(.., size)| *size).sum();
            let (lost, copy) = (if matches!(f, Fix::Disable(_)) { "off" } else { "older" }, if its.iter().any(|(.., s)| s.is_some()) { "made" } else { "there" });
            let line = t!("mcp-how-worlds", place = things::place(&names), lost = lost, copy = copy, n = names.len());
            one.how = if one.how.is_empty() { line } else { format!("{}\n{line}", one.how) };
            one.size = Some(one.size.unwrap_or_default() + size).filter(|s| *s > 0);
            copied.extend(its.iter().map(|(dir, ..)| dir.as_str()));
        }
        out.push(one);
    }
    out.extend(w.worlds.iter().filter(|(dir, ..)| !copied.contains(&dir.as_str())).filter_map(copy_row));
    out
}

impl Ready {
    /// Whether it is what the player was shown (a world grows while it is played).
    fn same(&self, was: &Ready) -> bool {
        let fixes = |r: &Ready| r.steps.iter().map(|(f, _)| f.clone()).collect::<Vec<_>>();
        let rows = |r: &Ready| r.rows.iter().map(|r| (r.what.clone(), r.how.clone())).collect::<Vec<_>>();
        fixes(self) == fixes(was) && rows(self) == rows(was) && self.wait == was.wait && self.warn == was.warn
    }
}

impl crate::App {
    /// Hears an AI app ring. On Windows nothing of it runs until the player lets AI apps in; elsewhere the window hears a
    /// second start the same way, and is called once, at the start.
    pub(crate) fn ai_listen(&mut self) {
        if !std::mem::replace(&mut self.ai.listens, true) {
            crate::start::listen(&self.ai.root, || {}, self.ai.bell(&self.ctx));
        }
    }

    pub(crate) fn ai_listens(&mut self) {
        self.ai.listens = cfg!(unix) || self.ai.tools;
    }

    /// Looks for what an AI app left: at the start, when it rings, and when the player comes back to the window.
    pub(crate) fn ai_frame(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.focused);
        let came = self.ai.focused.replace(focused).is_none_or(|was| !was && focused);
        let rung = self.ai.rung.swap(false, Relaxed);
        if !self.ai.tools {
            return;
        }
        if came || rung {
            self.ai_look();
        }
        let root = self.ai.root.clone();
        let busy = self.queue.busy_with(&root);
        let Some(now) = &mut self.ai.now else { return };
        let (id, back) = (now.ask.id.clone(), now.ask.back());
        match now.stage {
            // Not while the game is being changed: it would be worked out twice.
            Stage::New if !busy => {
                now.stage = Stage::Reads;
                let ask = now.ask.clone();
                self.spawn(move || crate::Msg::Ai(Msg::Worked(id, back, work(&root, &ask).map(|r| (Box::new(r), false)))));
            }
            Stage::Goes(task) if !self.queue.tasks.iter().any(|t| t.id == task && t.active()) => {
                self.ai.now = None;
                self.ai_done(id, back); // also of one that was taken out of the queue
            }
            _ => {}
        }
    }

    /// Reads, off the window's thread, what waits and what AI apps did by themselves.
    pub(crate) fn ai_look(&self) {
        if self.ai.tools {
            let (root, may) = (self.ai.root.clone(), self.ai.deeds);
            self.spawn(move || {
                if !may {
                    ask::drop(&root);
                }
                crate::Msg::Ai(Msg::Looked(ask::read(&root), changes::new_by_ai(&root)))
            });
        }
    }

    /// The window is through with a request: it goes, and the next one is looked for.
    fn ai_done(&self, id: String, back: bool) {
        let root = self.ai.root.clone();
        self.spawn(move || {
            ask::over(&root, &id, back);
            crate::Msg::Ai(Msg::Looked(ask::read(&root), changes::new_by_ai(&root)))
        });
    }

    pub(crate) fn ai_msg(&mut self, m: Msg) {
        match m {
            Msg::Looked(ask, news) => {
                self.ai.news = news;
                let goes = matches!(self.ai.now, Some(Now { stage: Stage::Goes(_), .. }));
                let known = |a: &Ask| self.ai.now.as_ref().is_some_and(|n| n.ask.id == a.id && n.ask.back() == a.back());
                match ask.filter(|_| self.ai.tools && self.ai.deeds) {
                    _ if goes => {} // looked for again once that is over
                    Some(ask) if known(&ask) => {}
                    Some(ask) => self.ai.now = Some(Now { ask, stage: Stage::New, no: None, changed: false }),
                    None => self.ai.now = None,
                }
            }
            Msg::Worked(id, back, came) => {
                let Some(now) = self.ai.now.as_mut().filter(|n| n.ask.id == id && n.ask.back() == back && matches!(n.stage, Stage::Reads | Stage::Again(_))) else { return };
                match came {
                    Ok((ready, same)) if same || self.ai.alone && ready.wait.is_empty() => self.ai_go(*ready, !same),
                    Ok((ready, _)) => {
                        now.changed = matches!(now.stage, Stage::Again(_));
                        now.stage = Stage::Asks(ready);
                    }
                    Err(e) => {
                        self.ai.now = None;
                        self.failed(if back { t!("mcp-failed-back") } else { t!("mcp-failed") }, e);
                        self.ai_done(id, back);
                    }
                }
            }
            Msg::Connected(app, came) => self.ai_connected(app, came),
        }
    }

    /// Into the queue with it, as one task.
    fn ai_go(&mut self, ready: Ready, alone: bool) {
        let Some(now) = &self.ai.now else { return };
        let title = if now.ask.back() { t!("mcp-task-back") } else { t!("mcp-task", n = ready.rows.len()) };
        let said = ready.steps.iter().flat_map(|(f, said)| said.iter().map(|s| (f.clone(), s.clone()))).collect();
        self.ask.ai = Some(Going { id: now.ask.id.clone(), alone, said, removal: ready.removal });
        let fixes: Vec<Fix> = ready.steps.into_iter().map(|(f, _)| f).collect();
        let title = Title::Caption(crate::i18n::current(), title, Box::new(Title::Changes(fixes.len())));
        let mut task = 0;
        self.agreeing(ready.helps, |app| task = app.enqueue_as(ready.game, fixes, Some(title), None));
        if let Some(now) = &mut self.ai.now {
            now.stage = Stage::Goes(task);
        }
    }

    /// The plan an AI app asks about. After the other windows: it does not come over one that is open.
    pub(crate) fn plan_window(&mut self, ctx: &egui::Context) {
        let free = self.ask.open.is_none() && self.tour.is_none() && !self.access.welcoming() && ctx.memory(|m| m.top_modal_layer().is_none());
        let (open, alone) = (self.play.running, self.ai.alone);
        let Some(now) = self.ai.now.as_mut().filter(|n| n.no.is_some() || free) else { return };
        let ready = match &now.stage {
            Stage::Reads if !alone => None,
            Stage::Asks(r) | Stage::Again(r) => Some(r),
            _ => return,
        };
        if now.no.is_none() && !ctx.input(|i| i.focused) {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
        }
        let (back, looks) = (now.ask.back(), matches!(now.stage, Stage::Again(_)));
        let title = match ready {
            _ if back => t!("mcp-plan-back"),
            Some(r) => t!("mcp-plan", n = r.rows.len()),
            None => t!("mcp-plan-reads"),
        };
        let mut yes = None;
        let closed = dismissible(ctx, "ai-plan", 640.0, &title, |ui| {
            let from = if now.ask.from.is_empty() { t!("mcp-app") } else { clean::foreign(&now.ask.from, 40) };
            let ago = ago(crate::time::now().saturating_sub(now.ask.at));
            let line = match ready {
                Some(r) => t!("mcp-plan-from", app = from, ago = ago, game = &r.label),
                None => t!("mcp-plan-from-reads", app = from, ago = ago),
            };
            ui.add(Label::new(RichText::new(line).weak()).wrap());
            ui.add_space(6.0);
            if let Some(r) = ready {
                let out = giving_way(ui, f32::INFINITY, |ui, room| egui::ScrollArea::vertical().id_salt("plan").max_height(room).roomy(ui, |ui| plan_body(ui, r, now.changed)));
                fade_below(ui, &out);
                ui.add_space(6.0);
                let loader = r.steps.iter().any(|(f, _)| matches!(f, Fix::Loader { .. }));
                hint(ui, &if loader { t!("main-close-launcher") } else if open { t!("windows-close-game") } else { t!("windows-back-anytime") });
            } else {
                waiting(ui, &t!("mcp-plan-reading"));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ready.is_some() && primary(ui, !looks, &t!("mcp-plan-yes"), ACCENT).clicked() {
                    yes = Some(true);
                }
                let no = ui.button(t!("mcp-plan-no"));
                focus_first(ui, &no);
                // The plan takes the place of the waiting, and the button's id changes: the focus stays on it.
                if now.no.replace(no.id).is_some_and(|was| was != no.id && ui.memory(|m| m.has_focus(was))) {
                    no.request_focus();
                }
                if no.clicked() {
                    yes = Some(false);
                }
                if looks {
                    spinner(ui);
                }
            });
        });
        let (id, back) = (now.ask.id.clone(), now.ask.back());
        match yes.or(closed.then_some(false)) {
            Some(true) => {
                let Stage::Asks(r) = std::mem::replace(&mut now.stage, Stage::New) else { return };
                let (ask, was, root) = (now.ask.clone(), r.clone(), self.ai.root.clone());
                now.stage = Stage::Again(r);
                self.spawn(move || {
                    // The logs of an open game change all the time: what counts is whether the same comes out.
                    let came = if tools::mark(&root) == was.mark { Ok((was, true)) } else {
                        work(&root, &ask).map(|r| { let same = r.same(&was); (Box::new(r), same) })
                    };
                    crate::Msg::Ai(Msg::Worked(id, back, came))
                });
            }
            Some(false) => {
                self.ai.now = None;
                self.ai_done(id, back);
            }
            None => {}
        }
    }

    /// On the first page: what an AI app did by itself since the player looked last.
    pub(crate) fn ai_card(&mut self, ui: &mut egui::Ui) {
        if self.root != self.ai.root {
            return;
        }
        let Some(b) = self.ai.news.first() else { return };
        let r = self.report.as_ref().filter(|_| !self.reading && !self.queue.busy_with(&self.root));
        let items = self.report.as_ref().map_or(&[][..], |r| &r.items[..]);
        let (lines, copied) = done_lines(b, items);
        let why = b.said.iter().map(|s| s.why.as_str()).find(|w| !w.is_empty()).unwrap_or_default();
        let (mut seen, mut undo, mut more) = (false, false, false);
        ui.add_space(8.0);
        card(ui, |ui| {
            section(ui, Icon::Spark, &t!("mcp-did", n = lines.len()));
            let ago = ago(crate::time::now().saturating_sub(b.time));
            hint(ui, &if why.is_empty() { ago } else { t!("mcp-did-words", ago = ago, why = why) });
            ui.add_space(4.0);
            for line in lines.iter().chain(&copied) {
                ui.horizontal_top(|ui| {
                    icons::show(ui, Icon::Check, 16.0, *GREEN);
                    ui.add(Label::new(line).wrap());
                });
            }
            if r.is_some_and(|r| causes::problems(r).is_empty()) {
                ui.add_space(4.0);
                ui.add(Label::new(RichText::new(t!("mcp-did-fine")).color(*GREEN)).wrap());
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                seen = primary(ui, true, &t!("mcp-did-seen"), ACCENT).clicked();
                undo = ui.button((icons::atom(Icon::Undo, 15.0), t!("mcp-did-undo"))).clicked();
                if self.ai.news.len() > 1 {
                    more = link_button(ui, t!("mcp-did-more", n = self.ai.news.len() - 1)).clicked();
                }
            });
        });
        if undo {
            let b = b.clone();
            return self.undo_question(b, None);
        }
        if more {
            self.open_history();
        }
        if seen {
            let all: Vec<PathBuf> = self.ai.news.drain(..).map(|b| b.path).collect();
            std::thread::spawn(move || all.iter().for_each(|b| changes::seen_ai(b)));
        }
    }
}

/// What a batch did, a line each, by the words of «Что менял Modivi»; and the worlds copied before it.
fn done_lines(b: &Batch, items: &[Item]) -> (Vec<String>, Option<String>) {
    // Switched on, or came in: the name of its file tells.
    let on = |name: &str| items.iter().find(|it| it.name() == name).is_some_and(|it| b.steps.iter().any(|s| s.new.as_ref() == Some(&it.file) && s.old.as_ref().is_some_and(|o| o.ends_with(".disabled"))));
    let lines: Vec<String> = b.said.iter().map(|s| history::did_line(s, on(&s.name))).collect();
    let names: Vec<String> = b.removal.iter().map(|(name, _)| t!("common-quote", text = name)).collect();
    let copied = (!names.is_empty()).then(|| t!("mcp-did-copied", n = names.len(), names = names.join(&t!("common-list-sep"))));
    (if lines.is_empty() { vec![history::headline(b, items)] } else { lines }, copied)
}

fn plan_body(ui: &mut egui::Ui, r: &Ready, changed: bool) {
    if changed {
        ui.add(Label::new(RichText::new(t!("mcp-plan-changed")).color(*ORANGE)).wrap());
        ui.add_space(6.0);
    }
    if !r.why.is_empty() {
        card(ui, |ui| {
            hint(ui, &t!("mcp-plan-words"));
            ui.add(Label::new(t!("common-quote", text = &r.why)).wrap());
        });
        ui.add_space(8.0);
    }
    // Before the changes: under a long list nobody would see it in a small window.
    if !r.wait.is_empty() || !r.warn.is_empty() {
        copies_move::frame(*ORANGE, true).show(ui, |ui| {
            ui.set_width(ui.available_width());
            r.wait.iter().chain(&r.warn).for_each(|line| point(ui, *ORANGE, plain(line)));
        });
        ui.add_space(6.0);
    }
    for (k, row) in r.rows.iter().enumerate() {
        ui.push_id(k, |ui| {
            level_row(ui, ui.spacing().interact_size.y, |_| {}, |ui| {
                ui.add(Label::new(RichText::new(&row.what).strong()).wrap());
                if !row.how.is_empty() {
                    ui.add(Label::new(RichText::new(&row.how).weak()).wrap());
                }
            }, |ui| {
                if let Some(size) = row.size {
                    ui.label(RichText::new(size_text(size)).weak());
                }
            });
        });
        ui.separator();
    }
    ui.add_space(2.0);
    match r.checked {
        Some(true) => {
            ui.horizontal_top(|ui| {
                icons::show(ui, Icon::Check, 16.0, *GREEN);
                ui.add(Label::new(RichText::new(t!("updating-fine", what = "new")).color(*GREEN)).wrap());
            });
        }
        Some(false) => hint(ui, &t!("updating-doubt")),
        None => {}
    }
}
