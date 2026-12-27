//! The crashes: each with what changed before it, what to try, the suspects, and what the mods' authors know.

use super::crashflow;

use crate::apply::Fix;
use crate::game::crash::{self, Group};
use crate::game::model::{Kind, Report};
use crate::ui::*;
use crate::{App, Msg, Tab, game::changes, net, os::open, os::reveal};
use eframe::egui::{self, Button, RichText};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// What the crash page wants done: undo a batch (it asks first), look crashes up at the mods' authors.
#[derive(Default)]
struct CrashActs {
    toggle: Option<usize>,
    undo: Option<changes::Batch>,
    again: Vec<String>, // crashes whose lookup failed, looked up once more
    search: Vec<crash::Lookup>,
    versions: Option<PathBuf>, // open the other versions of this file
    trial: Option<PathBuf>,  // ask before temporarily switching a mod off
    visit: Option<String>,   // the issue or its tracker, only on an explicit click
    queued: HashMap<PathBuf, crate::queue::Row>,
    cleanup: bool,             // open "Уборка"
}

/// What the mods' authors know, per crash (`Crash::key`), and which crashes are being looked up now.
#[derive(Default)]
pub struct Known {
    found: HashMap<String, Result<Vec<net::Known>, String>>,
    waiting: HashSet<String>,
    hidden: HashSet<String>,
}

// A rotated latest.log has a different path. The local start and the cause stay the same.
// Only a digest goes into shared preferences, never log text or a game path.
fn event(root: &std::path::Path, p: &crate::game::model::Profile, c: &crash::Crash) -> String {
    use sha1::{Digest, Sha1};
    let mut h = Sha1::new();
    h.update(root.as_os_str().as_encoded_bytes());
    for s in [&p.launcher, &p.install, &p.id, &c.time, &c.key] {
        h.update([0]);
        h.update(s.as_bytes());
    }
    if c.source != crash::Source::Startup {
        h.update(c.unix.to_le_bytes());
        h.update(changes::name(&c.path).as_bytes());
    }
    format!("{:x}", h.finalize())
}

impl Known {
    pub(crate) fn load(root: &std::path::Path) -> Self {
        let value = crate::game::prefs::setting(root, crate::game::prefs::HIDDEN_CRASHES);
        Self { hidden: serde_json::from_value(value).unwrap_or_default(), ..Default::default() }
    }

    pub(crate) fn mark(&self, root: &std::path::Path, profile: &crate::game::model::Profile, groups: &mut [Group]) {
        for g in groups {
            g.hidden = !self.hidden.is_empty() && self.hidden.contains(&event(root, profile, g.newest()));
        }
    }

    /// Claim a lookup before spawning it. A retry invalidates just that answer.
    fn start(&mut self, mut acts: CrashActs) -> Vec<crash::Lookup> {
        for key in acts.again {
            self.found.remove(&key);
        }
        acts.search.retain(|look| !self.found.contains_key(&look.key) && self.waiting.insert(look.key.clone()));
        acts.search
    }

    fn receive(&mut self, key: String, found: Result<Vec<net::Known>, String>) {
        self.waiting.remove(&key);
        self.found.insert(key, found);
    }
}

impl App {
    pub(crate) fn can_search_issues(&self) -> bool {
        self.report.as_ref().is_some_and(|r| r.crashes.iter().any(|g| crash::lookup(g, r).is_some()))
    }

    /// The crash detective's page, and what its buttons ask for.
    pub(crate) fn crashes_page(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        let Some(r) = &self.report else { return };
        let (title, about) = super::lists::intro(Tab::Crashes);
        page_title(ui, title, about);
        if self.tour.is_some() && !ui.is_enabled() {
            let crashes = ["18:24", "18:21", "18:17"].map(|at| crash::Crash { time: format!("2026-12-12 {at}:00"), ..Default::default() });
            let group = Group { crashes: crashes.into(), ..Default::default() };
            let line = ui.scope(|ui| {
                ui.colored_label(*BLUE, t!("tour-example"));
                crashflow::timeline(ui, &group);
            });
            self.spots.insert("crash-list", line.response.rect);
            crashflow::warning(ui);
            if self.can_search_issues() { crashflow::tracker(ui); }
            return;
        }
        if self.can_search_issues() { self.learning.inline(ui, super::tour::Advice::GitHub); }
        let mut acts = CrashActs { queued: self.queue.rows(&self.root), ..Default::default() };
        page_scroll(ui, "crashes", |ui| crashes(ui, r, fixes, &self.known, &mut acts));
        if let Some(path) = &acts.trial
            && let Some(it) = r.items.iter().find(|it| &it.path == path && it.kind == Kind::Mod && it.enabled)
        {
            let (mut question, worlds) = crashflow::ask(r, it);
            question.worlds = self.removal_worlds(worlds);
            self.ask.open = Some(question);
        }
        if let Some(index) = acts.toggle && let Some(report) = &mut self.report {
            let g = &mut report.crashes[index];
            let id = event(&self.root, &report.profile, g.newest());
            g.hidden = !g.hidden;
            if g.hidden { self.known.hidden.insert(id); } else { self.known.hidden.remove(&id); }
            crate::game::prefs::save_setting(&self.root, crate::game::prefs::HIDDEN_CRASHES, serde_json::json!(self.known.hidden));
            ui.ctx().request_repaint();
        }
        if let Some(url) = &acts.visit {
            open(url);
        }
        if let Some(b) = acts.undo.take() {
            self.undo_question(b, None);
        }
        if let Some(path) = acts.versions.take() {
            self.open_versions(path);
        }
        if acts.cleanup {
            self.open_space();
        }
        for look in self.known.start(acts) {
            self.spawn(move || Msg::Known(look.key.clone(), net::known_issues(&look)));
        }
    }

    pub(crate) fn known_came(&mut self, key: String, found: Result<Vec<net::Known>, String>) {
        self.known.receive(key, found);
    }

    /// Looked at with whether the game is open, every few seconds, as its answer comes (`App::game_probe`): when the
    /// crash files changed (the game crashed, would not start, or was closed), the crashes alone are read again, off the
    /// window's thread. A batch of changes reads everything again anyway, and a server's logs are not the game's.
    pub(crate) fn crash_probe(&mut self, now: f64) {
        let Some(r) = self.report.as_ref().filter(|r| !self.queue.busy_with(&self.root) && !self.reading && !r.profile.server()) else { return };
        match self.play.crashes.next(r.crashes_at, crash::stamp(&self.root), self.play.running) {
            crash::Next::Wait => {}
            crash::Next::Soon => {
                self.play.probed = now - 2.5; // looked at again in a moment, not in four seconds
                self.ctx.request_repaint_after(std::time::Duration::from_millis(1500));
            }
            crash::Next::Read => {
                let (root, scans) = (self.root.clone(), self.scans);
                // What a crash is matched against: the game and its mods, not the rest of the report.
                let r = Report { profile: r.profile.clone(), items: r.items.clone(), ..Default::default() };
                self.spawn(move || {
                    let at = crash::stamp(&root); // first: what is written while they are read is read again later
                    let groups = crash::analyse(&root, &r, &changes::batches(&root));
                    Msg::Crashes(root, scans, at, groups)
                });
            }
        }
    }

    /// The crashes read again: shown in place of the ones before, unless a newer report came meanwhile. A crash newer
    /// than every one shown before is told about once.
    pub(crate) fn crashes_came(&mut self, root: PathBuf, scans: u64, at: crash::Stamp, groups: Vec<Group>) {
        if root != self.root {
            return; // another game is shown now
        }
        self.play.crashes.read();
        if scans != self.scans {
            return; // a newer report has its own
        }
        let Some(r) = self.report.as_mut() else { return };
        (r.crashes, r.crashes_at) = (groups, at);
        self.known.mark(&self.root, &r.profile, &mut r.crashes);
        if let Some(startup) = self.play.crashes.news(&r.crashes).map(|c| c.source == crash::Source::Startup) {
            self.crash_news(startup);
        }
    }

    /// A crash has just come. The first page and «Вылеты» show it by themselves; this says so at the bottom (a screen
    /// reader hears it too), and a window behind the game blinks on the taskbar until it is come back to. Nothing
    /// opens or moves by itself, and the page shown stays.
    fn crash_news(&mut self, startup: bool) {
        // Said by `crash_untold` in this very frame, or, as a message lives a few seconds, once the window is in front.
        self.play.untold = Some(if startup { t!("pages-crashes-new-startup") } else { t!("pages-crashes-new") });
        if !front(&self.ctx) {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
        }
    }

    /// A crash's news, said once the window is in front.
    pub(crate) fn crash_untold(&mut self, ctx: &egui::Context) {
        if let Some(text) = self.play.untold.take_if(|_| front(ctx)) {
            self.toast.push(super::dialogs::Toast::new(true, vec![text], Vec::new(), ""));
        }
    }
}

/// The window is the one in front (where the system does not say: as if it were).
fn front(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().focused.unwrap_or(true))
}

/// The crash detective's page.
fn crashes(ui: &mut egui::Ui, r: &Report, fixes: &mut Vec<Fix>, known: &Known, acts: &mut CrashActs) {
    if r.crashes.is_empty() {
        banner(ui, GREEN, &t!("pages-crashes-none"), &t!("pages-crashes-none-text"));
        return;
    }
    let (old, fresh): (Vec<&Group>, Vec<&Group>) = r.crashes.iter().partition(|g| g.quiet());
    if fresh.is_empty() {
        banner(ui, GREEN, &t!("pages-crashes-calm"), &t!("pages-crashes-calm-text"));
    } else if fresh.len() > 1 && fresh.iter().any(|g| g.newest().source != crash::Source::Startup) {
        let n = fresh.len();
        let text = t!("pages-crashes-fresh-text");
        banner(ui, ORANGE, &t!("pages-crashes-fresh", n = n), &text);
    }
    for g in &fresh {
        ui.push_id((&r.profile.id, &g.newest().key), |ui| crash_card(ui, r, g, fixes, known, acts));
    }
    if !old.is_empty() {
        ui.add_space(8.0);
        // Folded under fresh crashes, open where there are none: the player's own choice is kept for each of the two.
        egui::CollapsingHeader::new(RichText::new(t!("pages-crashes-old", n = old.len())).strong())
            .id_salt(("crashes-old", fresh.is_empty()))
            .default_open(fresh.is_empty())
            .show(ui, |ui| {
                for g in &old {
                    ui.push_id((&r.profile.id, &g.newest().key), |ui| crash_card(ui, r, g, fixes, known, acts));
                }
            });
    }
}

/// What the mods' authors know about a crash: reports on their GitHub issue pages that look like it.
/// A crash that still happens is looked up at once; an old one, on a click.
fn authors(ui: &mut egui::Ui, r: &Report, g: &Group, known: &Known, acts: &mut CrashActs) {
    let Some(look) = crash::lookup(g, r) else { return };
    crashflow::tracker(ui);
    let key = &g.newest().key;
    let weak = ui.visuals().weak_text_color();
    match known.found.get(key) {
        None if known.waiting.contains(key) => {
            ui.horizontal(|ui| {
                crate::ui::spinner(ui);
                ui.label(RichText::new(t!("pages-authors-looking")).color(weak));
            });
        }
        None if g.quiet() => {
            if ui.button(t!("pages-authors-search")).tip(t!("pages-authors-search-tip")).clicked() {
                acts.search.push(look);
            }
        }
        None => acts.search.push(look),
        Some(Err(e)) => {
            if crate::ui::failure(ui, &t!("pages-authors-error", error = crate::net::say(e, "GitHub")), e, true) {
                acts.again.push(key.clone());
                acts.search.push(look);
            }
        }
        Some(Ok(list)) if list.is_empty() => {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(t!("pages-authors-none")).color(weak));
                if crate::ui::small_button(ui, t!("pages-authors-open")).tip(t!("pages-authors-open-tip")).clicked() {
                    acts.visit = Some(look.page);
                }
            });
        }
        Some(Ok(list)) => {
            ui.add_space(2.0);
            // Found by every search: the same error. By one only: it may be something else that looks alike.
            let sure = list.first().is_some_and(|k| k.found >= 2);
            let head = if sure { t!("pages-authors-known") } else { t!("pages-authors-alike") };
            ui.label(RichText::new(head).small().color(weak));
            for k in list {
                let (color, state) = match (k.open, k.fixed) {
                    (true, _) => (*ORANGE, "open"),
                    (false, true) => (*GREEN, "fixed"),
                    (false, false) => (weak, "closed"),
                };
                ui.horizontal_top(|ui| {
                    bullet(ui, color);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        if ui.link(&k.title).tip(t!("pages-opens-in-browser")).clicked() {
                            acts.visit = Some(k.url.clone());
                        }
                        crashflow::result(ui, k);
                        let when = day(&k.updated);
                        let line = t!("pages-authors-report", name = &k.mod_name, number = k.number.to_string(), state = state, when = when);
                        ui.add(egui::Label::new(RichText::new(line).small().color(weak)).wrap());
                    });
                });
            }
        }
    }
}

fn crash_card(ui: &mut egui::Ui, r: &Report, g: &Group, fixes: &mut Vec<Fix>, known: &Known, acts: &mut CrashActs) {
    let c = g.newest();
    let n = g.crashes.len();
    let head = match c.source {
        crash::Source::Report => t!("pages-crash-report", n = n),
        crash::Source::Startup => t!("pages-crash-startup", n = n),
        crash::Source::Driver => t!("pages-crash-driver", n = n),
        crash::Source::NoMemory => t!("pages-crash-memory-out", n = n),
    };
    let weak = ui.visuals().weak_text_color();
    // A single candidate gets the action next to the advice. With several, keep each action beside its name.
    let mut candidates = c.suspects.iter().filter(|s| !s.engine).filter_map(|s| {
        let path = s.path.as_ref()?;
        r.items.iter().find(|it| it.path == *path && it.kind == Kind::Mod && (!g.quiet() || !it.enabled))
    });
    let trial = candidates.next().filter(|_| candidates.next().is_none());
    let version_change = trial.and_then(|it| {
        let ch = g.changed.as_ref()?;
        let [one] = ch.list.as_slice() else { return None };
        if one.pack || !one.suspect || one.path.as_ref() != Some(&it.path) {
            return None;
        }
        Some((one.then.as_deref()?, one.now.as_deref()?))
    });
    card(ui, |ui| {
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                dot(ui, if g.quiet() { GREEN } else { RED });
                ui.add(egui::Label::new(RichText::new(format!("{head} · {}", crash::span(g))).strong().size(16.0)).wrap());
            },
            |ui| {
                let gz = c.path.extension().is_some_and(|e| e == "gz");
                let label = if c.source == crash::Source::Startup { t!("pages-crash-open-log") } else { t!("pages-crash-open-report") };
                if ui.button(label).tip(if gz { t!("pages-crash-open-gz-tip") } else { t!("pages-crash-open-tip") }).clicked() {
                    if gz { reveal(&c.path) } else { open(&c.path) }
                }
            },
        );
        if !g.quiet() {
            let label = if g.hidden { t!("pages-crash-show") } else { t!("pages-crash-hide") };
            if ui.button(label).clicked() {
                acts.toggle = r.crashes.iter().position(|item| std::ptr::eq(g, item));
            }
        }
        crashflow::timeline(ui, g);
        if let Some(t) = &c.target {
            let short = t.id.strip_prefix("minecraft:").unwrap_or(&t.id);
            let shown = if t.name.is_empty() { short.to_string() } else { format!("{} ({short})", t.name) };
            ui.label(t!("pages-crash-where", kind = t.kind, name = shown));
        }
        if !c.suspects.is_empty() {
            ui.add_space(2.0);
            ui.label(RichText::new(t!("pages-crash-suspects")).small().color(weak));
            for s in &c.suspects {
                let featured = trial.is_some_and(|it| s.path.as_ref() == Some(&it.path));
                let inline = !featured && !s.engine && (!g.quiet() || !s.enabled);
                suspect_row(ui, r, s, c.target.as_ref().map_or("", |t| t.kind), inline, acts, fixes);
            }
        }
        for (name, file) in &c.packs {
            let pack = file.as_ref().and_then(|f| r.items.iter().find(|it| &it.path == f));
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    icon(ui, pack.map_or("", icon_of), name, 26.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(egui::Label::new(RichText::new(name).strong()).truncate());
                        ui.label(RichText::new(t!("pages-crash-pack")).small().color(weak));
                    });
                },
                |ui| {
                    if let Some(p) = pack.filter(|p| p.enabled && !g.quiet())
                        && ui.add(Button::new(t!("pages-switch-off"))).tip(t!("pages-crash-pack-off-tip")).clicked()
                    {
                        fixes.push(Fix::Toggle { kind: Kind::Pack, path: p.path.clone(), on: false });
                    }
                },
            );
        }
        if let Some(ch) = &g.changed {
            if let Some((from, to)) = version_change {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(t!("pages-changed-head", calm = crash::when(&ch.calm))).small().weak());
                    ui.label(RichText::new(t!("common-ver-update", from = from, to = to)).strong());
                });
            } else {
                changed_block(ui, r, ch, g.quiet(), fixes, acts);
            }
        }
        if !g.quiet() && c.suspects.iter().any(|s| !s.engine) {
            crashflow::warning(ui);
        }
    });
    card(ui, |ui| {
        if let Some(it) = trial {
            crashflow::status(ui, it);
        }
        for t in crash::advice(g) {
            tip_row(ui, r, &t, g.quiet(), fixes, acts);
        }
        if let Some(it) = trial {
            ui.horizontal_wrapped(|ui| {
                trial_button(ui, it, acts, fixes);
                if let Some((from, _)) = version_change
                    && !g.quiet() && it.current.is_some() && !acts.queued.contains_key(&it.path)
                    && ui.button(t!("pages-other-versions")).tip(t!("pages-changed-versions-tip", version = from)).clicked()
                {
                    acts.versions = Some(it.path.clone());
                }
            });
        }
        if g.quiet() {
            let k = g.calm;
            let text = if c.source == crash::Source::Startup { t!("pages-crash-started") } else { t!("pages-crash-calm", n = k) };
            ui.label(RichText::new(text).color(GREEN));
        } else {
            if let Some(b) = &g.after {
                let what: Vec<String> = b.steps.iter().take(3).map(crate::screens::history::step_text).collect();
                let rest = b.steps.len().saturating_sub(3);
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        let text = t!("pages-crash-after", ago = ago(b.age), steps = what.join(&t!("common-list-sep")), rest = rest);
                        ui.add(egui::Label::new(RichText::new(text).color(ORANGE)).wrap());
                    },
                    |ui| {
                        if ui.add(Button::new(t!("pages-crash-undo"))).clicked() {
                            acts.undo = Some(b.clone());
                        }
                    },
                );
            }
            if c.resolution.is_empty() && let Some(age) = g.changed_since {
                hint(ui, &t!("pages-crash-changed-since", ago = ago(age)));
            } else if c.resolution.is_empty() && g.later > 0 {
                hint(ui, &t!("pages-crash-later"));
            }
        }
        if g.came_back {
            hint(ui, &t!("pages-crash-came-back"));
        }
        authors(ui, r, g, known, acts);
        egui::CollapsingHeader::new(RichText::new(t!("pages-crash-details")).small()).id_salt(("crash", &c.key)).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(&c.title).strong()).wrap());
            for l in std::iter::once(&c.error).chain(c.details.iter().filter(|s| **s != c.error)).filter(|l| !l.is_empty()).take(30) {
                ui.add(egui::Label::new(RichText::new(l).monospace().small()).wrap());
            }
            let shaders = g.shaders();
            if !shaders.is_empty() {
                let off = t!("pages-crash-shaders-off");
                let list: Vec<&str> = shaders.iter().map(|s| if *s == "(off)" { off.as_str() } else { s }).collect();
                ui.label(RichText::new(t!("pages-crash-shaders", list = list.join(&t!("common-list-sep")))).small());
            }
            if !c.memory.is_empty() {
                ui.label(RichText::new(t!("pages-crash-memory", memory = c.memory.replace("MiB", &t!("pages-crash-mib")))).small());
            }
            if n > 1 {
                let list: Vec<String> = g.crashes.iter().map(|c| crash::when(&c.time)).collect();
                ui.label(RichText::new(t!("pages-crash-times", list = list.join("; "))).small());
            }
            ui.label(RichText::new(changes::name(&c.path)).small().color(weak));
        });
    });
}

/// What was different in the first game with this crash from the last game without one, with buttons
/// to take a new mod or pack back out, or to put another version in. `over`: no buttons.
fn changed_block(ui: &mut egui::Ui, r: &Report, ch: &crash::Changed, over: bool, fixes: &mut Vec<Fix>, acts: &mut CrashActs) {
    const SHOWN: usize = 6;
    let weak = ui.visuals().weak_text_color();
    let calm = crash::when(&ch.calm);
    ui.add_space(2.0);
    if ch.list.is_empty() {
        ui.label(RichText::new(t!("pages-changed-none", calm = &calm)).small().color(weak));
        return;
    }
    ui.label(RichText::new(t!("pages-changed-head", calm = &calm)).small().color(weak));
    for c in ch.list.iter().take(SHOWN) {
        let it = c.path.as_ref().and_then(|p| r.items.iter().find(|it| &it.path == p));
        let text = match (&c.then, &c.now) {
            (None, _) if c.pack => t!("pages-changed-pack-on", name = &c.name),
            (_, None) if c.pack => t!("pages-changed-pack-off", name = &c.name),
            (None, Some(v)) if c.library => t!("pages-changed-added-library", name = &c.name, version = v),
            (None, Some(v)) => t!("pages-changed-added-mod", name = &c.name, version = v),
            (Some(_), None) if c.library => t!("pages-changed-removed-library", name = &c.name),
            (Some(_), None) => t!("pages-changed-removed-mod", name = &c.name),
            (Some(a), Some(b)) => t!("pages-changed-version", name = &c.name, then = a, now = b),
            (None, None) => continue,
        };
        // The button this line gets, if any: switch a new mod or pack off (true), or pick another version.
        let button = it.filter(|_| !over).and_then(|it| match (&c.then, &c.now) {
            (None, Some(_)) if it.enabled && !c.library => Some((true, it)),
            (Some(_), Some(_)) if it.current.is_some() => Some((false, it)),
            _ => None,
        });
        let line = |ui: &mut egui::Ui| {
            bullet(ui, if c.suspect { *ORANGE } else { weak });
            ui.vertical(|ui| {
                ui.add(egui::Label::new(text).wrap());
                if c.suspect {
                    ui.add(egui::Label::new(RichText::new(t!("pages-changed-suspect")).small().color(ORANGE)).wrap());
                }
            });
        };
        let Some((off, it)) = button else {
            ui.horizontal_top(line);
            continue;
        };
        egui::Sides::new().shrink_left().show(ui, line, |ui| {
            if let Some(row) = acts.queued.get(&it.path) {
                crate::screens::queue::row_state(ui, *row);
            } else if off {
                let kind = if c.pack { Kind::Pack } else { Kind::Mod };
                if ui.add(Button::new(t!("pages-switch-off"))).tip(t!("pages-try-off-tip")).clicked() {
                    if kind == Kind::Mod {
                        acts.trial = Some(it.path.clone());
                    } else {
                        fixes.push(Fix::Toggle { kind, path: it.path.clone(), on: false });
                    }
                }
            } else {
                let hover = t!("pages-changed-versions-tip", version = c.then.as_deref().unwrap_or(""));
                if ui.add(Button::new(t!("pages-other-versions"))).tip(hover).clicked() {
                    acts.versions = Some(it.path.clone());
                }
            }
        });
    }
    if ch.list.len() > SHOWN {
        let n = ch.list.len() - SHOWN;
        ui.label(RichText::new(t!("pages-changed-more", n = n)).small().color(weak));
    }
}

/// One thing to try, with the button that does it. `over`: the crash stopped coming back, no buttons.
fn tip_row(ui: &mut egui::Ui, r: &Report, t: &crash::Tip, over: bool, fixes: &mut Vec<Fix>, acts: &mut CrashActs) {
    let help = t.help.as_ref().filter(|_| !over).filter(|h| match h {
        crash::Help::Versions(path) => r.items.iter().any(|it| &it.path == path && it.current.is_some()),
        _ => true,
    });
    let line = |ui: &mut egui::Ui| {
        bullet(ui, BLUE);
        crate::ui::term::text(ui, &t.text, |r| r);
    };
    let Some(help) = help else {
        ui.horizontal_top(line);
        return;
    };
    egui::Sides::new().shrink_left().show(ui, line, |ui| match help {
        crash::Help::Memory(gb) => {
            let b = ui.add(Button::new(t!("pages-tip-memory", gb = *gb))).tip(t!("pages-tip-memory-tip"));
            if b.clicked() {
                fixes.push(Fix::Memory { version: r.profile.id.clone(), gb: *gb });
            }
        }
        crash::Help::Graphics(java) => in_order(ui, |ui| {
            // Windows' own graphics settings; Linux and macOS have no such page (the advice says what to do there).
            if cfg!(windows) && ui.button(t!("pages-tip-graphics")).tip(t!("pages-tip-graphics-tip")).clicked() {
                open("ms-settings:display-advancedgraphics");
            }
            if let Some(j) = java {
                let path = j.display().to_string();
                let id = egui::Id::unique(("copied", &path));
                let now = ui.input(|i| i.time);
                let copied = ui.data(|d| d.get_temp::<f64>(id)).is_some_and(|t| now - t < 2.0);
                if copied {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                }
                if ui.button(if copied { t!("pages-tip-copied") } else { t!("pages-tip-copy-path") }).tip(path.as_str()).clicked() {
                    ui.ctx().copy_text(path);
                    ui.data_mut(|d| d.insert_temp(id, now));
                }
            }
        }),
        crash::Help::Versions(path) => {
            if ui.add(Button::new(t!("pages-other-versions"))).tip(t!("pages-tip-versions-tip")).clicked() {
                acts.versions = Some(path.clone());
            }
        }
        crash::Help::Cleanup => {
            if ui.button(t!("space-title")).tip(t!("pages-tip-cleanup-tip")).clicked() {
                acts.cleanup = true;
            }
        }
    });
}

/// One mod in a crash: why it is suspected, and a button to switch it off for a try.
/// `inline`: keep the action beside this mod when more than one could be tried.
/// `kind`: what the game was busy with ("block", "mob", "item", "picture"), "" if not known.
fn suspect_row(ui: &mut egui::Ui, r: &Report, s: &crash::Suspect, kind: &str, inline: bool, acts: &mut CrashActs, fixes: &mut Vec<Fix>) {
    let it = s.path.as_ref().and_then(|p| r.items.iter().find(|it| &it.path == p));
    let weak = ui.visuals().weak_text_color();
    let mut why = match s.why {
        crash::Why::Named => t!("pages-why-named"),
        crash::Why::Owner => t!("pages-why-owner", kind = kind),
        crash::Why::Code => t!("pages-why-code"),
        crash::Why::Mixin => t!("pages-why-mixin"),
    };
    if s.engine {
        why = t!("pages-why-engine");
    }
    if it.is_none() {
        why.push_str(&format!(" · {}", t!("pages-why-gone")));
    } else if !s.then.is_empty() && s.then != s.now {
        why.push_str(&format!(" · {}", t!("pages-why-updated", then = &s.then, now = &s.now)));
    }
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            icon(ui, it.map_or("", icon_of), &s.name, 42.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let name = RichText::new(&s.name).strong();
                ui.add(egui::Label::new(if s.engine { name.color(weak) } else { name.size(18.0) }).wrap());
                ui.add(egui::Label::new(RichText::new(why).small().color(weak)).wrap());
            });
        },
        |ui| match it {
            Some(it) if inline && it.kind == Kind::Mod => trial_button(ui, it, acts, fixes),
            Some(it) if !it.enabled => pill(ui, &t!("pages-pill-off"), ui.visuals().widgets.inactive.weak_bg_fill, weak),
            _ => {}
        },
    );
}

fn trial_button(ui: &mut egui::Ui, it: &crate::game::model::Item, acts: &mut CrashActs, fixes: &mut Vec<Fix>) {
    if let Some(row) = acts.queued.get(&it.path) {
        crate::screens::queue::row_state(ui, *row);
    } else if crashflow::trial(ui, it) {
        if it.enabled {
            acts.trial = Some(it.path.clone());
        } else {
            fixes.push(Fix::Toggle { kind: it.kind, path: it.path.clone(), on: true });
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::game::model::{Project, Remote};
    use crate::testkit;
    use egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
    use std::path::Path;

    pub(crate) fn report(root: &Path) -> Report {
        let mut it = testkit::fabric_mod("mods/cloud-atlas-1.7.2.jar", "cloud_atlas", "1.7.2", &[], &[]);
        it.local.name = "Cloud Atlas".into();
        it.local.content = vec!["cloud_atlas".into()];
        it.path = root.join(&it.path);
        it.project = Some(Project { issues: "https://github.com/ExampleStudio/CloudAtlas/issues".into(), ..Default::default() });
        it.current = Some(Remote { project: "cloud".into(), version: "1.7.2".into(), ..Default::default() });
        let suspect = crash::Suspect {
            name: it.name().into(), id: it.local.id.clone(), path: Some(it.path.clone()), enabled: true, why: crash::Why::Code,
            engine: false, then: "1.7.2".into(), now: "1.7.2".into(), method: "drawClouds".into(),
        };
        let crashes = [24, 21, 17].into_iter().map(|m| crash::Crash {
            key: "cloud".into(), time: format!("2026-12-12 18:{m}:00"), unix: 18000 + m * 60,
            title: "Rendering sky".into(), error: "IllegalStateException: Already building".into(),
            suspects: vec![suspect.clone()], path: root.join("crash-reports/example.txt"), ..Default::default()
        }).collect();
        let change = crash::Change {
            pack: false, name: it.name().into(), then: Some("1.7.1".into()), now: Some("1.7.2".into()),
            path: Some(it.path.clone()), suspect: true, library: false,
        };
        let changed = Some(crash::Changed { calm: "2026-12-12 17:46:00".into(), list: vec![change] });
        let mut r = Report { profile: testkit::fabric_game(), items: vec![it], crashes: vec![Group { crashes, changed, ..Default::default() }],
            online: Some(String::new()), channel: "release".into(), ..Default::default() };
        crate::game::scan::relations(&mut r);
        r
    }

    pub(crate) fn matches() -> Vec<net::Known> {
        [(84, "Cloud layer fails while rendering the sky", true, false, 2),
         (52, "Rebuild cloud buffer on world change", false, true, 2),
         (31, "Already building on startup", false, false, 1)]
            .into_iter().map(|(number, title, open, fixed, found)| net::Known {
                mod_name: "Cloud Atlas".into(), repo: "ExampleStudio/CloudAtlas".into(), number, title: title.into(),
                open, fixed, found, updated: "2026-12-10T18:00:00Z".into(),
                url: format!("https://github.com/ExampleStudio/CloudAtlas/issues/{number}"),
            }).collect()
    }

    pub(crate) fn fabric_failures(root: &Path) -> Report {
        use std::io::Write;
        let mut r = Report { profile: testkit::fabric_game(), online: Some(String::new()), ..Default::default() };
        for (name, version) in [("Voxy", "0.2.20-beta"), ("Iris", "1.11.7+mc26.3"), ("Sodium", "0.9.4+mc26.3")] {
            let mut it = testkit::fabric_mod(&format!("mods/{name}.jar"), &name.to_lowercase(), version, &[], &[]);
            it.local.name = name.into();
            it.path = root.join(&it.path);
            r.items.push(it);
        }
        let single = "[21:47:08] [main/WARN]: Mod resolution failed
[21:47:08] [main/INFO]: Immediate reason: [NEG_HARD_DEP voxy 0.2.21-beta {breaks iris @ [>=1.12-]}, ROOT_FORCELOAD_SINGLE voxy 0.2.21-beta]
[21:47:08] [main/INFO]: Reason: [NEG_HARD_DEP voxy 0.2.21-beta {breaks iris @ [>=1.12-]}]
[21:47:08] [main/INFO]: CLIENT environment disabled: [sodiumprovider]
[21:47:08] [main/INFO]: Fix: add [], remove [], replace [[voxy 0.2.21-beta] -> add:voxy 1 ([(-∞,∞)])]
[21:47:08] [main/ERROR]: Incompatible mods found!
net.fabricmc.loader.impl.FormattedException: Some of your mods are incompatible with the game or each other!
A potential solution has been determined, this may resolve your problem:
 - Replace mod 'Voxy' (voxy) 0.2.21-beta with any version that is compatible with:
   - iris 1.12.3+mc26.3
More details:
 - Mod 'Voxy' (voxy) 0.2.21-beta is incompatible with version 1.12- or later of mod 'Iris' (iris), yet a conflicting version is present: 1.12.3+mc26.3!";
        let many = single.replace("21:47:08", "18:49:10").replace("0.2.21-beta", "0.2.20-beta") + "
 - Mod 'Iris' (iris) 1.12.3+mc26.3 is incompatible with version 0.9.2-alpha.2 or earlier of mod 'Super Resolution' (super_resolution), yet a conflicting version is present: 0.9.2-alpha.2+opengl!
 - Mod 'Sodium Extra' (sodium-extra) 0.9.7-beta.2+mc26.3 requires version 0.9.4-beta.2+mc26.3 of mod 'Sodium' (sodium), but only the wrong version is present: 0.9.4+mc26.3!
 - Mod 'Voxy' (voxy) 0.2.20-beta requires version 0.9.2 or any version between 0.9.3- (inclusive) and 0.9.3 (inclusive) of mod 'Sodium' (sodium), but only the wrong version is present: 0.9.4+mc26.3!";
        let dir = root.join("logs");
        std::fs::create_dir_all(&dir).unwrap();
        for (day, text) in [("07", many.as_str()), ("10", single)] {
            let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            gz.write_all(text.as_bytes()).unwrap();
            std::fs::write(dir.join(format!("2026-12-{day}-1.log.gz")), gz.finish().unwrap()).unwrap();
        }
        r.crashes_at = crash::stamp(root);
        r.crashes = crash::analyse(root, &r, &[]);
        r
    }

    #[test]
    fn fabric_reports_each_cause_and_keeps_an_event_hidden_only_for_its_game() {
        let root = testkit::game_folder("fabric-startup");
        let r = fabric_failures(&root);
        let [one, four] = r.crashes.as_slice() else { panic!("{:?}", r.crashes) };
        assert_eq!(one.newest().resolution.len(), 2);
        let text = one.newest().resolution.join(" ");
        for s in ["Voxy 0.2.21-beta", "Iris 1.12-", "1.12.3+mc26.3", "Voxy 0.2.20-beta", "Iris 1.11.7+mc26.3"] {
            assert!(text.contains(s), "{text}");
        }
        assert_eq!(four.newest().resolution.len(), 5);
        let all = four.newest().resolution.join(" ");
        for s in ["Sodium Extra", "Super Resolution 0.9.2-alpha.2", "0.9.2", "0.9.3- … 0.9.3", "Iris 1.12-"] {
            assert!(all.contains(s), "{all}");
        }
        assert!(r.crashes.iter().all(|g| g.on_home() && g.newest().suspects.is_empty() && crash::lookup(g, &r).is_none()));
        let mut single = r.clone();
        single.crashes.truncate(1);
        let launch = |ctx: &egui::Context| {
            let mut app = App::before_check(ctx, root.clone());
            app.profiles = vec![single.profile.clone()];
            app.play.probed = 0.0;
            app.report_came(Box::new(single.clone()), true);
            app.tab = Tab::Crashes;
            app
        };
        let ctx = egui::Context::default();
        let mut app = launch(&ctx);
        let mut win = testkit::Window::new(&ctx, 900., 560.);
        let page = win.settle(&mut app);
        assert!(testkit::node(&page, &t!("crashflow-authors")).is_none());
        assert!(!app.can_search_issues());
        for line in &one.newest().resolution {
            assert!(testkit::node(&page, line).is_some(), "{line}");
        }
        win.draw_with(&mut app, press(&page, &t!("pages-crash-hide")));
        app.tab = Tab::Home;
        assert!(testkit::node(&win.settle(&mut app), &t!("pages-home-crash-look")).is_none());
        drop(app);
        let ctx = egui::Context::default();
        let mut app = launch(&ctx);
        assert!(!app.report.as_ref().unwrap().crashes[0].on_home());
        let mut other = single.clone();
        other.profile.id.push_str("-other");
        app.known.mark(&root, &other.profile, &mut other.crashes);
        assert!(other.crashes[0].on_home());
        other.profile = single.profile.clone();
        app.known.mark(&root.join("other"), &other.profile, &mut other.crashes);
        assert!(other.crashes[0].on_home());
        other.crashes[0].crashes[0].time = "2026-12-11 21:47:08".into();
        app.known.mark(&root, &other.profile, &mut other.crashes);
        assert!(other.crashes[0].on_home());
        let mut win = testkit::Window::new(&ctx, 900., 560.);
        let page = win.settle(&mut app);
        assert!(testkit::node(&page, &t!("pages-crash-open-log")).is_some());
        win.draw_with(&mut app, press(&page, &t!("pages-crash-show")));
        app.tab = Tab::Home;
        assert!(testkit::node(&win.settle(&mut app), &t!("pages-home-crash-look")).is_some());
        assert!(Known::load(&root).hidden.is_empty());
        assert_eq!(crash::stamp(&root), r.crashes_at);
        let _ = std::fs::remove_dir_all(root);
    }

    fn press(tree: &TreeUpdate, label: &str) -> Vec<egui::Event> {
        let (id, _) = tree.nodes.iter().find(|(_, n)| n.label() == Some(label) && n.supports_action(Action::Click))
            .unwrap_or_else(|| panic!("no button or link for {label}"));
        vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]
    }

    /// The real page, stopping at the dispatch boundary. No browser and no GitHub access.
    #[test]
    fn github_fresh_old_retry_and_links() {
        let root = testkit::game_folder("crashflow-github");
        let mut r = report(&root);
        let ctx = egui::Context::default();
        crate::ui::setup(&ctx);
        ctx.enable_accesskit();
        let mut known = Known::default();
        let mut sent = Vec::new();
        let mut time = 0.0;
        let mut frame = |r: &Report, known: &mut Known, sent: &mut Vec<crash::Lookup>, events| {
            time += 0.2;
            let input = egui::RawInput { time: Some(time), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(820.0, 1700.0))), events, ..Default::default() };
            let mut acts = CrashActs::default();
            let mut out = ctx.run_ui(input, |ui| {
                acts = CrashActs::default();
                crashes(ui, r, &mut Vec::new(), known, &mut acts);
            });
            let visit = acts.visit.take();
            sent.extend(known.start(acts));
            out.textures_delta.clear();
            (out.platform_output.accesskit_update.unwrap(), visit)
        };
        for _ in 0..4 {
            frame(&r, &mut known, &mut sent, vec![]);
        }
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].repos[0].2, ["drawClouds", "Already building"]);
        let (busy, _) = frame(&r, &mut known, &mut sent, vec![]);
        assert!(testkit::node(&busy, &t!("pages-authors-looking")).is_some());
        known.receive("cloud".into(), Err("offline".into()));
        let (error, _) = frame(&r, &mut known, &mut sent, vec![]);
        frame(&r, &mut known, &mut sent, press(&error, &t!("ui-retry")));
        assert_eq!(sent.len(), 2);
        known.receive("cloud".into(), Ok(Vec::new()));
        let (none, _) = frame(&r, &mut known, &mut sent, vec![]);
        assert!(testkit::node(&none, &t!("pages-authors-none")).is_some());
        let (_, link) = frame(&r, &mut known, &mut sent, press(&none, &t!("pages-authors-open")));
        assert_eq!(link.as_deref(), Some(sent[0].page.as_str()));
        known.receive("cloud".into(), Ok(matches()));
        let (found, _) = frame(&r, &mut known, &mut sent, vec![]);
        for (k, state) in matches().iter().zip(["open", "fixed", "closed"]) {
            let status = t!("pages-authors-report", name = &k.mod_name, number = k.number.to_string(), state = state, when = day(&k.updated));
            assert!(testkit::node(&found, &status).is_some(), "{status}");
            let (_, link) = frame(&r, &mut known, &mut sent, press(&found, &k.title));
            assert_eq!(link.as_deref(), Some(k.url.as_str()));
        }
        assert_eq!(sent.len(), 2);
        r.crashes[0].calm = 1;
        let mut old = Known::default();
        let (tree, _) = frame(&r, &mut old, &mut sent, vec![]);
        assert_eq!(sent.len(), 2);
        frame(&r, &mut old, &mut sent, press(&tree, &t!("pages-authors-search")));
        frame(&r, &mut old, &mut sent, vec![]);
        assert_eq!(sent.len(), 3);
        r.crashes[0].calm = 0;
        r.crashes[0].crashes[0].source = crash::Source::Startup;
        let (tree, _) = frame(&r, &mut Known::default(), &mut sent, vec![]);
        assert!(testkit::node(&tree, &t!("pages-crash-open-log")).is_some());
        assert_eq!(sent.len(), 3);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn trial_asks_with_risks_and_offers_to_turn_back_on_after_a_calm_game() {
        let root = testkit::game_folder("crashflow-trial");
        let mut r = report(&root);
        r.items[0].project = None;
        let mut user = testkit::fabric_mod("mods/other.jar", "other", "1.0", &[("cloud_atlas", "*")], &[]);
        user.path = root.join(&user.path);
        r.items.push(user);
        r.worlds.push(crate::world::mods::World { name: "Islands".into(), known: true, mods: vec!["cloud_atlas".into()], ..Default::default() });
        crate::game::scan::relations(&mut r);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.tab = Tab::Crashes;
        app.profiles = vec![r.profile.clone()];
        app.sel = 0;
        app.report = Some(r);
        app.queue.pause();
        let mut w = testkit::Window::new(&ctx, 1000.0, 980.0);
        let button = |tree: &TreeUpdate| tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label().is_some_and(|l| l.contains("Cloud Atlas"))).unwrap().1.label().unwrap().to_owned();
        let page = w.settle(&mut app);
        w.draw_with(&mut app, press(&page, &button(&page)));
        let ask = app.ask.open.as_ref().unwrap();
        assert!(ask.danger && ask.warn.iter().any(|l| l.contains("Islands")) && ask.warn.iter().any(|l| l.contains("other")), "{:?}", ask.warn);
        assert!(matches!(ask.fixes.as_slice(), [Fix::Toggle { on: false, .. }]));
        let question = w.settle(&mut app);
        w.draw_with(&mut app, press(&question, &t!("common-cancel")));
        assert!(app.ask.open.is_none() && app.queue.tasks.is_empty());
        let r = app.report.as_mut().unwrap();
        let it = &mut r.items[0];
        it.enabled = false;
        it.path = root.join("mods/cloud-atlas-1.7.2.jar.disabled");
        let off = it.path.clone();
        r.crashes[0].calm = 1;
        let suspect = &mut r.crashes[0].crashes[0].suspects[0];
        suspect.path = Some(off.clone());
        suspect.enabled = false;
        let back = w.settle(&mut app);
        assert_ne!(button(&back), button(&page));
        w.draw_with(&mut app, press(&back, &button(&back)));
        assert!(matches!(app.queue.tasks[0].fixes.as_slice(), [Fix::Toggle { path, on: true, .. }] if path == &off));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn report_details_and_other_kinds_of_failure_stay_accessible() {
        let root = testkit::game_folder("crashflow-help");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.tab = Tab::Crashes;
        app.sel = 0;
        let mut r = report(&root);
        r.items[0].project = None;
        app.profiles = vec![r.profile.clone()];
        let g = &mut r.crashes[0];
        g.memory = Some(crash::Memory { now: 4096, pc: 16384, give: Some(6) });
        let c = &mut g.crashes[0];
        c.error = "java.lang.OutOfMemoryError: Java heap space".into();
        c.java = Some((21, 17));
        c.suspects[0].why = crash::Why::Named;
        c.gpu = Some(crash::Gpu { used: "GPU 1".into(), better: "GPU 2".into(), java: Some(root.join("javaw.exe")) });
        c.details.push("No details left behind".into());
        c.shader = "Sunset.zip".into();
        c.memory = "4096 MiB".into();
        app.report = Some(r);
        let mut w = testkit::Window::new(&ctx, 1100.0, 1600.0);
        let page = w.settle(&mut app);
        for label in [t!("pages-tip-memory", gb = 6), t!("pages-other-versions"), t!("pages-tip-copy-path")] {
            assert!(testkit::node(&page, &label).is_some(), "{label}");
        }
        w.draw_with(&mut app, press(&page, &t!("pages-crash-details")));
        let open = w.settle(&mut app);
        assert!(testkit::node(&open, "No details left behind").is_some());
        assert!(testkit::node(&open, "example.txt").is_some());
        for source in [crash::Source::Driver, crash::Source::NoMemory, crash::Source::Startup] {
            let r = app.report.as_mut().unwrap();
            let c = &mut r.crashes[0].crashes[0];
            c.source = source;
            c.error = "No space left on device".into();
            c.suspects.clear();
            let tree = w.settle(&mut app);
            let open = if source == crash::Source::Startup { t!("pages-crash-open-log") } else { t!("pages-crash-open-report") };
            assert!(testkit::node(&tree, &open).is_some());
            assert!(testkit::node(&tree, &t!("space-title")).is_some());
        }
        app.report.as_mut().unwrap().crashes.clear();
        assert!(testkit::node(&w.settle(&mut app), &t!("pages-crashes-none")).is_some());
        std::fs::remove_dir_all(root).unwrap();
    }
}
