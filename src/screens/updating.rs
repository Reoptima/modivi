//! The question before files are updated («Обновить N файлов?»). On the left the updates, in groups by what
//! `game::together` worked out of them off the window's thread; on the right what is in the way, and what is new in the
//! one picked. A tick takes along the updates it does not go without, so there is nothing to find out one by one.
//! «Поставить N?» is the same window (`installing::Adding`): there the new mods are asked for, and the updates come along.

use super::dialogs::Confirm;
use super::installing::{self, Adding};
use super::mod_page::{News, news_ui};
use super::lists::{Show, TABS};
use crate::{App, Tab, on_page, safe_update};
use crate::apply::Fix;
use crate::game::ahead::called;
use crate::game::model::{Choice, Item, Kind, Look, Remote, Report};
use crate::game::install::Loader;
use crate::game::together::{self, Ask, Blocker, Doubt, Fresh, Read, Study, Up, Who, Why};
use crate::ui::*;
use eframe::egui::{self, Align, Color32, FontId, Label, Layout, Rect, RichText, Sense, Shape, Stroke, UiBuilder, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// How far the look into the new versions has come.
#[derive(Default)]
pub(super) enum Check {
    #[default]
    Off, // switched off in the settings, a server's folder, or no mod among them: nothing is claimed of them
    Waiting(u64),
    Ready,
    Failed(String), // not one of the new versions could be read, or Modrinth did not say what would come
}

/// What the question knows of its updates; their ticks are in `Confirm::choices`.
#[derive(Default)]
pub(crate) struct Updates {
    pub(super) check: Check,
    pub(super) add: Option<Adding>, // new mods are asked for, not updates
    read: Read,
    pub(super) study: Option<Study>, // kept while it is worked out again
    added: HashSet<PathBuf>, // not asked for: brought by those that need them
    pub(super) off: Vec<Off>,
    shown: Option<PathBuf>, // the one whose news is on the right
    said: Option<String>,   // what the last tick took along
    pub(super) risk: HashMap<PathBuf, Vec<String>>, // mods in the way whose things are in worlds, and these worlds
    go: Option<egui::Id>, // the main button, as last drawn
    held: bool,           // it had the keyboard's focus when the check began, and gets it back after
}

/// A mod in the way that is to be switched off with the updates.
pub(super) struct Off {
    pub(super) who: Who,
    worlds: Vec<String>,
    frees: Vec<PathBuf>,
    own: bool, // its own update had a tick
}

/// What the mods' authors wrote of their versions, as it comes (`mod_page::Page::news`).
type Page = HashMap<String, Result<Vec<News>, String>>;

/// What was pressed in the question, done once it is drawn.
pub(super) enum Act {
    News(String, Kind), // what changed did not load: once more
    Again,              // the check failed: once more
    Off(Blocker),
    Keep(PathBuf),
    Fix(Box<Fix>), // what is lacking: the loader, a mod
    Loader(bool),  // the tick of the loader's version that goes in too
    Other,         // another version of the mod, with which nothing here changes
    OtherBack,
}

/// The file an update replaces; of a mod that is not here and comes with them, the name of its own (`Up::path`).
pub(super) fn old(c: &Choice) -> Option<&Path> {
    match &c.fix {
        Fix::Update { old, .. } => Some(old),
        Fix::Get { kind: Kind::Mod, new } => Some(Path::new(&new.file)),
        _ => None,
    }
}

/// What the file it brings is.
pub(crate) fn kind(c: &Choice) -> Option<Kind> {
    match &c.fix {
        Fix::Update { kind, .. } | Fix::Get { kind, .. } => Some(*kind),
        _ => None,
    }
}

/// A mod that is not here.
pub(super) fn fresh(c: &Choice) -> bool {
    matches!(c.fix, Fix::Get { .. })
}

/// How long ago it came out, while that is less than a day.
fn age(c: &Choice) -> Option<u64> {
    if let Fix::Update { new, .. } = &c.fix { crate::game::version::fresh(&new.date, crate::time::now()) } else { None }
}

pub(super) fn name(c: &Choice) -> &str {
    c.look.as_ref().map_or(c.text.as_str(), |l| l.name.as_str())
}

/// An update as a line of a question: the mod it is, from which version to which, what is new in it.
pub(crate) fn choice(r: &Report, f: Fix, on: bool) -> Choice {
    let Fix::Update { old, new, .. } = &f else { return Choice { group: "", text: String::new(), more: String::new(), fix: f, on, look: None } };
    let it = r.items.iter().find(|it| &it.path == old);
    let name = it.map_or(new.file.as_str(), |it| it.name());
    let from = it.map_or("", version_of);
    // Another file of the same version: told by the files' names.
    let same = it.and_then(|i| i.current.as_ref()).filter(|c| c.version == new.version && c.file != new.file);
    let from = same.map_or(from, |c| c.file.as_str());
    let to = if same.is_some() { new.file.clone() } else { format!("{}{}", new.version, tag(&new.channel)) };
    let text = t!("main-update-line", name = name, from = from, to = &to);
    let look = it.map(|it| Look::of(it, t!("updating-versions", from = from, to = &to)));
    Choice { look, group: "", text, more: new.changelog.clone(), on, fix: f }
}

/// A mod that is not here, as a line of the question.
fn coming(up: &Up, f: &Fresh) -> Choice {
    let version = format!("{}{}", up.new.version, tag(&up.new.channel));
    let text = t!("updating-new-line", name = &f.title, version = &version);
    let look = Some(Look { icon: f.icon.clone(), name: f.title.clone(), version, about: f.about.clone(), ..Default::default() });
    Choice { look, group: "", text, more: String::new(), on: false, fix: Fix::Get { kind: Kind::Mod, new: up.new.clone() } }
}

impl Updates {
    pub(crate) fn new(choices: &[Choice]) -> Updates {
        let mut ups = choices.iter().filter_map(old);
        // One alone: what is new in it at once.
        let shown = ups.next().filter(|_| ups.next().is_none()).map(Path::to_path_buf);
        Updates { shown, ..Default::default() }
    }

    pub(super) fn up(&self, c: &Choice) -> Option<&Up> {
        self.study.as_ref()?.up(old(c)?)
    }

    /// Cannot go in as things are.
    pub(super) fn stuck(&self, c: &Choice) -> bool {
        self.up(c).is_some_and(|u| u.why.is_some())
    }

    /// The main button's focus (`had`: it was there before this frame). Tab does not leave a button that is off, so
    /// for the time of the check the focus is nowhere; then the button has it again, unless the player moved it.
    fn focus(&mut self, b: &egui::Response, idle: bool, had: bool) {
        let old = self.go.replace(b.id);
        if !b.enabled() {
            if had && let Some(id) = old {
                b.ctx.memory_mut(|m| m.surrender_focus(id));
            }
            self.held = !idle && (had || self.held);
        } else if std::mem::take(&mut self.held) && b.ctx.memory(|m| m.focused()).is_none() {
            b.request_focus();
        }
    }

    /// Asked for itself, not brought by those that need it.
    pub(super) fn asked(&self, c: &Choice) -> bool {
        old(c).is_some_and(|p| !self.added.contains(p))
    }

    /// Whether new mods are asked for or updates, for the words that tell them apart.
    fn what(&self) -> &'static str {
        if self.add.is_some() { "new" } else { "old" }
    }

    /// An update of a mod that is to be switched off: not shown.
    fn gone(&self, c: &Choice) -> bool {
        self.off.iter().any(|o| Some(o.who.path.as_path()) == old(c))
    }

    fn can(&self, c: &Choice) -> bool {
        old(c).is_some() && !self.stuck(c) && !self.gone(c)
    }

    /// Nothing is being worked out: a press while it is would act on what was.
    pub(super) fn idle_now(&self) -> bool {
        !matches!(self.check, Check::Waiting(_))
    }

    fn all_on(&self, choices: &[Choice]) -> bool {
        choices.iter().filter(|c| self.can(c)).all(|c| c.on)
    }

    /// The study came: the updates it brings get their lines, those that cannot go in lose their ticks, and no tick is
    /// left without the ones it needs.
    pub(super) fn arrive(&mut self, choices: &mut Vec<Choice>, r: &Report, read: Read, study: Study) {
        let first = self.study.is_none();
        let held: HashSet<PathBuf> = self.study.iter().flat_map(|s| &s.ups).filter(|u| u.why.is_some()).map(|u| u.path.clone()).collect();
        (self.read, self.check) = (read, Check::Ready);
        self.risk = study.blockers.iter().filter(|b| !b.frees.is_empty()).filter_map(|b| {
            let at = r.items.iter().position(|it| it.path == b.who.path)?;
            Some((b.who.path.clone(), crate::world::mods::at_risk(r, &[at]).pop()?.1))
        }).chain(self.off.iter().filter(|o| !o.worlds.is_empty()).map(|o| (o.who.path.clone(), o.worlds.clone()))).collect();
        let is = |path: &Path, list: &[Choice]| list.iter().position(|c| old(c) == Some(path));
        // A mod that is not here is not told of where none of those that need it can go in; but it may be why one asked
        // for cannot.
        let install = self.add.is_some();
        let brought = |u: &Up| install || u.added && !(u.fresh.is_some() && u.why.is_some());
        choices.retain(|c| old(c).is_none_or(|p| !self.added.contains(p) || study.up(p).is_some_and(brought)));
        self.added.retain(|p| study.up(p).is_some_and(brought));
        for up in study.ups.iter().filter(|u| brought(u)) {
            if is(&up.path, choices).is_none() {
                choices.push(match &up.fresh {
                    Some(f) => Choice { on: !up.added, ..coming(up, f) },
                    None => choice(r, Fix::Update { kind: Kind::Mod, old: up.path.clone(), new: up.new.clone() }, false),
                });
                if up.added {
                    self.added.insert(up.path.clone());
                }
            }
        }
        let set = |list: &mut [Choice], path: &Path, on: bool| {
            if let Some(k) = is(path, list) {
                list[k].on = on;
            }
        };
        let ticked = |list: &[Choice], path: &Path| is(path, list).is_some_and(|k| list[k].on);
        study.ups.iter().filter(|u| u.why.is_some()).for_each(|u| set(choices, &u.path, false));
        self.off.iter().for_each(|o| set(choices, &o.who.path, false));
        let free = || study.ups.iter().filter(|u| u.why.is_none());
        let whole = |list: &mut [Choice], up: &Up| up.with.iter().for_each(|w| set(list, w, true));
        // What it lacked is here now (its button was pressed): it goes with the rest.
        for up in free().filter(|u| held.contains(&u.path)) {
            set(choices, &up.path, true);
        }
        for up in free().filter(|u| !self.along(u)) {
            if ticked(choices, &up.path) {
                whole(choices, up);
            }
        }
        self.idle(&study, choices);
        if let (true, more) = (first && !install, self.names(choices, |c| old(c).is_some_and(|p| self.added.contains(p)) && c.on))
            && !more.is_empty()
        {
            self.said = Some(t!("updating-said-added", n = more.len(), names = few(&more)));
        }
        let apart = !self.off.is_empty() || study.ups.iter().any(|u| u.why.is_some() || u.fresh.is_none());
        self.study = Some(study);
        if let Some(a) = &mut self.add {
            a.wide |= apart || a.loader.is_some();
        }
    }

    fn names(&self, choices: &[Choice], which: impl Fn(&Choice) -> bool) -> Vec<String> {
        choices.iter().filter(|c| which(c)).map(|c| name(c).to_string()).collect()
    }

    /// The tick `k` was moved: those it does not go without go with it, those that do not go without it lose theirs.
    fn follow(&mut self, choices: &mut [Choice], k: usize) {
        self.said = None;
        let (Some(study), Some(path)) = (&self.study, old(&choices[k]).map(Path::to_path_buf)) else { return };
        let (on, new, me) = (choices[k].on, fresh(&choices[k]), name(&choices[k]).to_string());
        // A mod that is not here goes in for those that need it, so with them.
        let all = |path: &Path| study.up(path).into_iter().flat_map(|u| u.with.iter());
        let users: Vec<&Up> = study.up(&path).filter(|u| self.along(u)).into_iter().flat_map(|u| study.users(&u.path)).filter(|u| !self.along(u)).collect();
        let tied: HashSet<&PathBuf> = all(&path).chain(users.iter().flat_map(|u| u.with.iter().chain([&u.path]))).collect();
        let (mut moved, mut news) = (Vec::new(), Vec::new());
        for c in choices.iter_mut() {
            let Some(p) = old(c) else { continue };
            let tied = if on { tied.contains(&p.to_path_buf()) } else { study.up(p).is_some_and(|u| u.with.contains(&path)) };
            if tied && c.on != on {
                c.on = on;
                if fresh(c) { &mut news } else { &mut moved }.push(name(c).to_string());
            }
        }
        news.extend(self.idle(study, choices));
        self.said = if on && moved.len() + news.len() > 0 {
            moved.extend(news);
            let (names, n) = (few(&moved), moved.len());
            Some(if new { t!("updating-said-with", name = me, names = names) } else { t!("updating-said-on", what = self.what(), name = me, names = names, n = n) })
        } else if !moved.is_empty() {
            let (names, n) = (few(&moved), moved.len());
            Some(if new || self.add.is_some() { t!("updating-said-without", what = self.what(), name = me, names = names) } else { t!("updating-said-off", name = me, names = names, n = n) })
        } else {
            (!news.is_empty()).then(|| t!("updating-said-idle", names = few(&news)))
        };
    }

    /// Goes in only for others: a mod that is not here and that they need; for a new mod, an update as well.
    fn along(&self, u: &Up) -> bool {
        u.added && (self.add.is_some() || u.fresh.is_some())
    }

    /// Takes the ticks off those that go in only for others, none of which is ticked; their names.
    fn idle(&self, study: &Study, choices: &mut [Choice]) -> Vec<String> {
        let up = |c: &Choice| study.up(old(c)?);
        let kept: HashSet<&PathBuf> = choices.iter().filter(|c| c.on).filter_map(up).filter(|u| !self.along(u)).flat_map(|u| &u.with).collect();
        let mut out = Vec::new();
        for c in choices.iter_mut().filter(|c| c.on) {
            if up(c).is_some_and(|u| self.along(u) && !kept.contains(&u.path)) {
                c.on = false;
                out.push(name(c).to_string());
            }
        }
        out
    }

    /// «Отметить всё», «Снять всё»: what cannot go in stays as it is, or goes with the rest.
    fn tick_all(&mut self, choices: &mut [Choice], on: bool) {
        self.said = None;
        for c in choices.iter_mut().filter(|c| old(c).is_some()) {
            c.on = on && !self.stuck(c) && !self.gone(c);
        }
    }

    /// The problems the player takes with what is ticked although it cannot go in (`checks::key`); and what of it is ticked
    /// only for the sake of others (`stage::helping`).
    pub(crate) fn agreed(&self, choices: &[Choice]) -> Vec<String> {
        let held = choices.iter().filter(|c| c.on).filter_map(|c| self.up(c)).filter(|u| u.why.is_some()).flat_map(|u| &u.stops);
        let problems = held.chain(self.study.iter().filter(|_| self.loader().is_some()).flat_map(|s| &s.loader)).map(|s| s.key.clone());
        let ticked: HashSet<&PathBuf> = choices.iter().filter(|c| c.on).filter_map(|c| self.up(c)).map(|u| &u.path).collect();
        problems.chain(self.study.iter().flat_map(|s| crate::stage::helping(s, |u| ticked.contains(&u.path)))).collect()
    }

    /// The loader's version that goes in too.
    pub(super) fn loader(&self) -> Option<&Loader> {
        self.add.as_ref()?.loader.as_ref().filter(|l| l.1).map(|l| &l.0)
    }

    /// What goes beside the ticked lines: the mods in the way are switched off, and the loader is renewed.
    pub(crate) fn fixes(&self) -> impl Iterator<Item = Fix> {
        let off = self.off.iter().map(|o| Fix::Toggle { kind: Kind::Mod, path: o.who.path.clone(), on: false });
        off.chain(self.loader().map(|l| l.fix.clone()))
    }

    /// The groups on the left, in their order, by the places of their lines in `choices`.
    pub(super) fn groups(&self, choices: &[Choice]) -> Vec<Group> {
        let mut out = Vec::new();
        let mut add = |title: String, rows: Vec<usize>, main: bool| {
            if !rows.is_empty() {
                out.push(Group { title, rows, main });
            }
        };
        let of = |f: &dyn Fn(&Choice) -> bool| (0..choices.len()).filter(|&k| f(&choices[k])).collect::<Vec<_>>();
        let rest = of(&|c| old(c).is_none());
        let last = rest.iter().map(|&k| choices[k].group).find(|g| !g.is_empty()).unwrap_or_default();
        add(String::new(), rest.iter().copied().filter(|&k| choices[k].group.is_empty()).collect(), false);
        match &self.study {
            None => add(t!("updating-list"), of(&|c| old(c).is_some()), true),
            Some(s) => {
                // Those tied to each other stand together, as the study has them.
                let place = |k: usize| old(&choices[k]).and_then(|p| s.place(p)).unwrap_or(usize::MAX);
                let mut part = |title: String, f: &dyn Fn(&Choice) -> bool, main: bool| {
                    let mut rows = of(&|c| old(c).is_some() && !self.gone(c) && f(c));
                    // Of the new ones first those asked for, then what they need.
                    rows.sort_by_key(|&k| (self.add.is_some() && fresh(&choices[k]) && !self.asked(&choices[k]), place(k)));
                    add(title, rows, main);
                };
                let added = |c: &Choice| old(c).is_some_and(|p| self.added.contains(p));
                let clash = |c: &Choice| self.up(c).is_some_and(|u| u.clash);
                let asked = choices.iter().filter(|c| old(c).is_some() && !added(c)).count();
                if self.add.is_some() {
                    part(t!("updating-stuck", what = "new"), &|c| fresh(c) && self.stuck(c), false);
                    part(t!("updating-new-mods"), &|c| fresh(c) && !self.stuck(c), asked > 1);
                    part(t!("updating-along", n = asked), &|c| !fresh(c), false);
                    return out;
                }
                part(t!("updating-can"), &|c| !self.stuck(c) && !added(c), true);
                part(t!("updating-needed", n = asked), &|c| !self.stuck(c) && added(c), false);
                part(t!("updating-held"), &|c| self.stuck(c) && clash(c), false);
                part(t!("updating-stuck", what = "old"), &|c| self.stuck(c) && !clash(c), false);
            }
        }
        add(last.to_string(), rest.into_iter().filter(|&k| !choices[k].group.is_empty()).collect(), false);
        out
    }

    /// The grey or orange lines under a mod's name: with which it goes in, or why it does not; how new it is.
    pub(super) fn lines(&self, c: &Choice, choices: &[Choice]) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        // Among mods, or packs among shaders: what it is.
        if let Some(k) = kind(c).filter(|k| *k != Kind::Mod && called(choices.iter().filter_map(kind)) == "files") {
            out.push((t!("updating-kind", kind = match k { Kind::Pack => "pack", Kind::Shader => "shader", _ => "datapack" }), false));
        }
        if let Some(u) = self.up(c) {
            if let Some(f) = u.fresh.as_ref().filter(|_| u.added) {
                out.push((t!("updating-new", names = few(&f.users)), false));
            }
            // For new mods the groups say what comes along; under an update, which of them it is for.
            let install = self.add.is_some();
            if install && !u.wanted.is_empty() {
                out.push((t!("updating-wanted", names = few(&u.wanted)), false));
            }
            match &u.why {
                None if install && (u.fresh.is_some() || !u.wanted.is_empty()) => {}
                None if !u.with.is_empty() => {
                    let names: Vec<String> = u.with.iter().filter_map(|p| choices.iter().find(|c| old(c) == Some(p))).map(|c| name(c).to_string()).collect();
                    // A new mod goes in with those that need it: said already.
                    let said = u.fresh.as_ref().is_some_and(|f| names.iter().all(|n| f.users.contains(n)));
                    if !said {
                        out.push((t!("updating-with", names = few(&names)), false));
                    }
                }
                None => {}
                Some(Why::Refuses(w)) => out.push((t!("updating-refuses", name = &w.name, version = &w.version), true)),
                Some(Why::Refused(w)) => out.push((t!("updating-refused", name = &w.name, version = &w.version), true)),
                Some(Why::Uses(w)) => out.push((t!("updating-uses", sure = 1, name = &w.name, version = &w.version), true)),
                Some(Why::Needs(w)) => {
                    let new = self.study.as_ref().and_then(|s| s.up(&w.path)).is_some_and(|w| w.fresh.is_some());
                    out.push((t!("updating-needs", what = if new { "new" } else { "old" }, name = &w.name), install));
                }
                Some(Why::Twice(w)) => out.push((t!("updating-twice", name = &w.name, version = &w.version), true)),
                Some(Why::Other(i)) => out.push((term::plain(&i.text), true)),
            }
            match u.doubt.as_ref().filter(|_| u.why.is_none()) {
                None => {}
                Some(Doubt::Unread(_)) => out.push((t!("updating-unread"), true)),
                Some(Doubt::Parts) => out.push((t!("updating-parts"), true)),
                Some(Doubt::With(w)) => out.push((t!("updating-parts-with", name = &w.name), true)),
                Some(Doubt::Uses(w)) => out.push((t!("updating-uses", sure = 0, name = &w.name, version = &w.version), true)),
                Some(Doubt::Calls(text)) => out.push((term::plain(text), true)),
            }
        }
        if let Some(secs) = age(c) {
            out.push((t!("updating-fresh", ago = ago(secs)), false));
        }
        out
    }
}

/// A heading on the left and its lines. `main`: the updates that can go in, with «Отметить всё».
pub(super) struct Group {
    pub(super) title: String,
    pub(super) rows: Vec<usize>,
    pub(super) main: bool,
}

/// The first of `names`, and how many more.
pub(super) fn few(names: &[String]) -> String {
    short_list(&names.iter().map(String::as_str).collect::<Vec<_>>(), 3)
}

/// How wide the question must be for its two halves side by side; narrower (a small window, big text), one stands under
/// the other.
const TWO: f32 = 700.0;
/// What the halves are not lower than, if the window has the room: what is new needs some to be read.
const LOW: f32 = 340.0;

impl App {
    /// Works out in the background which of the question's updates go in and which not, if the setting is on. The
    /// new versions read before are not read again.
    pub(crate) fn look_updates(&mut self) {
        let Some(c) = &self.ask.open else { return };
        let (Some(u), Some(r)) = (&c.updates, &self.report) else { return };
        let mods = |c: &&Choice| matches!(c.fix, Fix::Update { kind: Kind::Mod, .. });
        let both = |c: &Choice| if let Fix::Update { old, new, .. } = &c.fix { Some((old.clone(), new.clone())) } else { None };
        let asked: Vec<(PathBuf, Remote)> = c.choices.iter().filter(mods).filter(|c| old(c).is_some_and(|p| !u.added.contains(p))).filter_map(both).collect();
        if !self.ask.precheck || c.at.is_some() || asked.is_empty() && u.add.is_none() {
            // Nothing to look into (any more), so nothing is waited for.
            if let Some(u) = self.ask.open.as_mut().and_then(|c| c.updates.as_mut()).filter(|u| !u.idle_now()) {
                u.check = Check::Off;
            }
            return;
        }
        let has = |p: &PathBuf| asked.iter().any(|(q, _)| q == p);
        let fix = |p: &PathBuf, new: &Remote| Fix::Update { kind: Kind::Mod, old: p.clone(), new: new.clone() };
        let more = r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled && !has(&it.path)).filter_map(|it| Some((it.path.clone(), it.update.clone()?)));
        let more = more.filter(|(p, n)| !self.queue.has(&self.root, &fix(p, n))).collect();
        let ask = Ask { asked, more, off: u.off.iter().map(|o| o.who.path.clone()).collect(), ..Default::default() };
        let ask = u.add.as_ref().map_or(ask.clone(), |a| a.ask(ask));
        // Once it is offered, its tick decides.
        let loader = u.add.as_ref().is_some_and(|a| a.loader.is_none());
        let (r, read, channel) = (r.clone(), u.read.clone(), crate::game::prefs::load_channel(&self.root));
        self.ask.seq += 1;
        let (id, root) = (self.ask.seq, self.root.clone());
        // Of all there are, with nothing switched off: then the number the card says is known by it too.
        let (all, send) = (u.add.is_none() && u.off.is_empty(), self.sender());
        self.spawn(move || {
            let purse = crate::net::peeks::Purse::new(u64::MAX);
            let peeks = crate::net::peeks::open(&root);
            let (get, find) = (|list| peeks.read_for(list, &r, Some(&purse)), |lack| crate::game::ahead::lacking(lack, &r, &channel, &purse));
            let (read, mut study, loader) = if loader { crate::game::install::study(&r, &ask, read, get, find) } else {
                let (read, study) = together::study(&r, &ask, read, get, find);
                (read, study, None)
            };
            let versions = |it: &crate::game::model::Item| it.current.as_ref().and_then(|c| crate::net::modrinth::versions_only(&c.project, Kind::Mod, &r.profile).ok()).unwrap_or_default();
            crate::game::linked::betas(&r, &ask, &mut study, versions, get);
            let unread = study.ups.iter().any(|u| matches!(u.doubt, Some(Doubt::Unread(_))));
            if all && !unread && !purse.missed() && let Some(count) = crate::game::ahead::Count::of(&r, &study) {
                send(crate::Msg::Counted(count));
            }
            crate::Msg::Updates(id, Box::new((read, study, loader)))
        });
        if let Some(u) = self.ask.open.as_mut().and_then(|c| c.updates.as_mut()) {
            u.check = Check::Waiting(id);
        }
    }

    /// The game was read again under the question (a button in it put in what was lacking): files that are no more leave
    /// it, and the rest is worked out anew.
    pub(crate) fn updates_scanned(&mut self) {
        let (Some(c), Some(r)) = (&mut self.ask.open, &self.report) else { return };
        if c.updates.is_none() || c.at.is_some() {
            return;
        }
        c.choices.retain(|ch| fresh(ch) || old(ch).is_none_or(|p| r.items.iter().any(|it| it.path == *p)));
        if c.choices.is_empty() && c.fixes.is_empty() {
            self.ask.open = None;
            return;
        }
        // What Modrinth said may be another thing now; the files read are kept (`net::peeks`).
        if let Some(u) = &mut c.updates {
            u.read = Read::default();
        }
        self.look_updates();
    }

    /// The question is back from under another one. An answer that came meanwhile found it not there: asked again.
    pub(super) fn updates_back(&mut self, c: Confirm) {
        let waits = c.updates.as_ref().is_some_and(|u| !u.idle_now());
        self.ask.open = Some(c);
        if waits {
            self.look_updates();
        }
    }

    /// The study came: for the question still open, if it is the one that asked.
    pub(crate) fn updates_came(&mut self, id: u64, (read, study, loader): (Read, Study, Option<Loader>)) {
        let (Some(c), Some(r)) = (&mut self.ask.open, &self.report) else { return };
        let Some(u) = c.updates.as_mut().filter(|u| matches!(u.check, Check::Waiting(w) if w == id)) else { return };
        // Not one was read: Modrinth does not answer, and there is nothing to say of any.
        let unread = |u: &Up| if let Some(Doubt::Unread(e)) = &u.doubt { Some(e.clone()) } else { None };
        if let Some(e) = study.ups.first().and_then(unread).filter(|_| u.add.is_none() && study.ups.iter().all(|u| unread(u).is_some())) {
            u.check = Check::Failed(e);
            return;
        }
        if let (Some(a), Some(l)) = (&mut u.add, loader) {
            a.loader = Some((l, true));
        }
        u.arrive(&mut c.choices, r, read, study);
        let news = c.choices.iter().filter_map(|c| if let Fix::Update { kind, new, .. } = &c.fix { Some((new.project.clone(), *kind)) } else { None }).collect();
        self.want_news(news);
    }

    /// The question, its ticks and what is pressed in it.
    pub(super) fn updates_window(&mut self, ctx: &egui::Context) {
        let running = self.play.running;
        let Some(c) = &mut self.ask.open else { return };
        let report = if c.at.is_some() { self.own.report() } else { self.report.as_ref() };
        let (news, queue, root) = (&self.page.news, &self.queue, &self.root);
        let screen = ctx.content_rect().size();
        let small = c.updates.as_ref().and_then(|u| u.add.as_ref()).is_some_and(|a| !a.wide);
        let wide = (screen.x - 72.0).min(if small { installing::SMALL } else { 1010.0 });
        let (mut act, mut answer) = (None, None);
        let head = head(c);
        let idle = c.updates.as_ref().is_some_and(Updates::idle_now);
        let at_go = c.updates.as_ref().and_then(|u| u.go).is_some_and(|id| ctx.memory(|m| m.has_focus(id)));
        let mut go = None;
        let closed = dialog(ctx, "confirm", wide, None, &head, |ui| {
            let line = ui.text_style_height(&egui::TextStyle::Body);
            let long = if c.at.is_some() {
                Some(t!("windows-close-server"))
            } else if running {
                Some(t!("windows-close-game"))
            } else {
                None
            };
            let back = t!("updating-back");
            let two = wide >= TWO;
            let foot = if long.is_some() { 2.0 * line + 6.0 } else if two { 0.0 } else { 2.0 * line };
            // The screen less the title above, and below the line, the buttons, the frame and some air around it.
            let room = (screen.y - 40.0 - 22.0 * 1.3 - 4.0 - foot - 34.0 - 25.0 - 32.0).max(120.0);
            let going = |f: &Fix| queue.has(root, f);
            act = if small { installing::small(ui, c, room) } else if two { halves(ui, c, report, news, &going, room) } else { stacked(ui, c, report, news, &going, room) };
            ui.add_space(4.0);
            ui.separator();
            if let Some(words) = long.as_ref().or((!two && !small).then_some(&back)) {
                hint(ui, words);
            }
            let Some(u) = &c.updates else { return };
            // Until it is known what goes in there is nothing to press, and no number to say.
            let (picked, ok) = match &u.add {
                _ if !idle => (0, c.ok.clone()),
                Some(a) => a.button(u, c),
                None => match c.choices.iter().filter(|ch| ch.on && !fresh(ch)).count() {
                    0 => (0, c.ok.clone()),
                    n => (n, t!("windows-ok-count", ok = &c.ok, n = n)),
                },
            };
            let risky = c.choices.iter().any(|ch| ch.on && u.stuck(ch)) || u.loader().is_some() && u.study.as_ref().is_some_and(|s| !s.loader.is_empty());
            ui.horizontal(|ui| {
                let b = primary(ui, picked > 0, &ok, if c.danger || risky { *RED } else { ACCENT });
                if b.clicked() {
                    answer = Some(true);
                }
                go = Some(b);
                if ui.button(t!("common-cancel")).clicked() {
                    answer = Some(false);
                }
                if two && !small && long.is_none() {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add(Label::new(RichText::new(&back).weak()).truncate()));
                }
            });
        });
        if let (Some(u), Some(b)) = (&mut c.updates, go) {
            u.focus(&b, idle, at_go);
        }
        if closed && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => return self.confirm_go(),
            Some(false) => {
                if let Some(c) = self.ask.open.take() {
                    self.asked_back(c.from);
                }
                return;
            }
            None => {}
        }
        match act {
            Some(Act::News(project, kind)) => self.news_again(&project, kind),
            Some(Act::Again) => self.check_again(),
            Some(Act::Loader(on)) => self.loader_ticked(on),
            Some(Act::Other) => self.other_taken(),
            Some(Act::OtherBack) => self.other_left(),
            Some(Act::Off(b)) => self.blocker_off(b),
            Some(Act::Keep(path)) => self.blocker_stays(&path),
            // Its own question comes over this one, which is back after it: on «Отмена», and where there is nothing
            // to ask. Once the mod is in, the game is read again, and this question with it.
            Some(Act::Fix(fix)) => {
                // A mod: worked out here already that it is what they lack.
                if matches!(*fix, Fix::Install { .. }) {
                    return self.run(vec![*fix]);
                }
                let back = self.ask.open.take();
                self.request(vec![*fix]);
                match &mut self.ask.open {
                    Some(c) => c.from = back.map_or(super::dialogs::Asker::Other, |b| super::dialogs::Asker::Updates(Box::new(b))),
                    None => self.ask.open = back,
                }
            }
            None => {}
        }
    }

    /// «Выключить и обновить N»: the mod in the way is to be switched off, and what it held gets its ticks.
    fn blocker_off(&mut self, b: Blocker) {
        let Some(c) = &mut self.ask.open else { return };
        let Some(u) = &mut c.updates else { return };
        for ch in c.choices.iter_mut().filter(|ch| old(ch).is_some_and(|p| b.frees.iter().any(|f| f == p))) {
            ch.on = true;
        }
        let own = c.choices.iter_mut().find(|ch| old(ch) == Some(b.who.path.as_path())).is_some_and(|ch| std::mem::take(&mut ch.on));
        u.said = None;
        let worlds = u.risk.get(&b.who.path).cloned().unwrap_or_default();
        u.off.push(Off { who: b.who, worlds, frees: b.frees, own });
        // Known already from the study: shown at once, and worked out anew for the rest.
        if let Some(s) = &mut u.study {
            let frees = &u.off[u.off.len() - 1].frees;
            s.ups.iter_mut().filter(|up| frees.contains(&up.path)).for_each(|up| (up.why, up.clash) = (None, false));
            s.blockers.retain(|x| x.who.path != u.off[u.off.len() - 1].who.path);
        }
        self.look_updates();
    }

    /// «Не выключать»: what only it was in the way of cannot go in again.
    fn blocker_stays(&mut self, path: &PathBuf) {
        let Some(c) = &mut self.ask.open else { return };
        let Some(u) = &mut c.updates else { return };
        let Some(at) = u.off.iter().position(|o| &o.who.path == path) else { return };
        let gone = u.off.remove(at);
        for ch in &mut c.choices {
            if old(ch) == Some(path.as_path()) {
                ch.on = gone.own;
            } else if old(ch).is_some_and(|p| gone.frees.iter().any(|f| f == p)) {
                ch.on = false;
            }
        }
        u.said = None;
        self.look_updates();
    }
}

impl App {
    /// «Посмотреть» on the first page and «Обновления» in the search: the question of all there is to update, whatever
    /// tab it is on. What waits in the queue is not asked of again; when only that would go in, or nothing is out, the
    /// list shows it.
    pub(crate) fn ask_updates(&mut self) {
        let out = |it: &&Item| it.enabled && it.update.is_some();
        let (waits, new): (Vec<&Item>, Vec<&Item>) = self.report.iter().flat_map(|r| &r.items).filter(out).partition(|it| safe_update(it).is_some_and(|f| self.queue.has(&self.root, &f)));
        let held = |it: &&Item| self.report.as_ref().is_some_and(|r| r.held(it));
        if new.is_empty() || (!waits.is_empty() && new.iter().all(held)) {
            let tab = TABS.into_iter().find(|&t| waits.iter().any(|it| on_page(t, it))).unwrap_or(Tab::Mods);
            return self.go_list(tab, Show::Updates);
        }
        let all = new.into_iter().filter_map(safe_update).collect();
        self.request(all);
    }
}

/// The question's title: how many can be updated, not how many are ticked, which the button says. Among other changes
/// («Исправить всё») it counts them all by their ticks.
fn head(c: &Confirm) -> String {
    let Some(u) = &c.updates else { return c.title.clone() };
    if let Some(a) = &u.add {
        return a.head(u, c);
    }
    if let Some(title) = c.counted {
        return title(c.choices.iter().filter(|ch| ch.on).count().max(1));
    }
    let can = || c.choices.iter().filter(|ch| u.can(ch) && !fresh(ch));
    match can().count() {
        0 => t!("updating-none"),
        n => t!("main-update-files", n = n, kind = called(can().filter_map(kind))),
    }
}

/// The updates on the left, the rest on the right, each with its own scrolling.
fn halves(ui: &mut egui::Ui, c: &mut Confirm, r: Option<&Report>, news: &Page, going: &dyn Fn(&Fix) -> bool, room: f32) -> Option<Act> {
    // As high as the list needs, within the window: what is new, or a tick, does not move the question about.
    let (key, side_key) = (ui.scope_id().with("updating-tall"), ui.scope_id().with("updating-side"));
    let was = ui.data(|d| d.get_temp::<f32>(key));
    // The cards on the right too; it does not grow lower again when one of them goes.
    let cards_tall = ui.data(|d| d.get_temp::<f32>(side_key)).unwrap_or(0.0);
    let tall = was.unwrap_or(LOW).max(LOW).max(cards_tall).min(room);
    let all = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), tall));
    let cut = all.left() + (all.width() * 0.53).round();
    let mut l = ui.new_child(UiBuilder::new().id_salt("rows").max_rect(all.with_max_x(cut - 14.0)));
    let out = egui::ScrollArea::vertical().id_salt("rows").auto_shrink(false).max_height(tall).roomy(&mut l, |ui| rows(ui, c, r, news, false));
    fade_below(&l, &out);
    if was.is_none_or(|w| (w - out.content_size.y).abs() > 0.5) {
        ui.data_mut(|d| d.insert_temp(key, out.content_size.y));
        ui.ctx().request_discard("updating: the list's height");
    }
    ui.painter().vline(cut, all.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
    let mut right = ui.new_child(UiBuilder::new().id_salt("about").max_rect(all.with_min_x(cut + 14.0)));
    let shown = c.updates.as_ref().and_then(|u| u.shown.clone());
    let side = egui::ScrollArea::vertical().id_salt(("about", &shown)).auto_shrink(false).max_height(tall).roomy(&mut right, |ui| {
        let act = cards(ui, c, r, going);
        let act = act.or(status(ui, c));
        let told = ui.min_rect().height();
        let act = act.or(about(ui, c, r, news));
        // With nothing picked there is only a hint under them.
        (act, if shown.is_none() { ui.min_rect().height() } else { told })
    });
    fade_below(&right, &side);
    let (act, told) = side.inner;
    if told > cards_tall + 0.5 {
        ui.data_mut(|d| d.insert_temp(side_key, told));
        ui.ctx().request_discard("updating: the cards' height");
    }
    ui.advance_cursor_after_rect(all);
    out.inner.or(act)
}

/// The same one under the other: what a tick took along stays in sight above the list, what is new opens under its
/// mod, and what is in the way comes last.
fn stacked(ui: &mut egui::Ui, c: &mut Confirm, r: Option<&Report>, news: &Page, going: &dyn Fn(&Fix) -> bool, room: f32) -> Option<Act> {
    let top = ui.cursor().top();
    let line = ui.text_style_height(&egui::TextStyle::Body);
    let act = ui.vertical(|ui| {
        ui.set_min_height(2.0 * line); // the words change with the ticks: the list below stays where it is
        status(ui, c)
    }).inner;
    let room = (room - (ui.cursor().top() - top)).max(120.0);
    let out = egui::ScrollArea::vertical().id_salt("whole").max_height(room).roomy(ui, |ui| {
        let act = rows(ui, c, r, news, true);
        ui.add_space(6.0);
        act.or(cards(ui, c, r, going))
    });
    fade_below(ui, &out);
    act.or(out.inner)
}

/// The groups and their lines. `inside`: what is new opens under the line.
fn rows(ui: &mut egui::Ui, c: &mut Confirm, r: Option<&Report>, news: &Page, inside: bool) -> Option<Act> {
    for w in &c.warn {
        banner(ui, ORANGE, &t!("windows-careful"), w);
    }
    for n in &c.notes {
        term::text(ui, n, |r| r);
    }
    let mut act = None;
    let u = c.updates.as_mut()?;
    if let Some(a) = &u.add {
        a.plain_lines(ui);
    }
    let groups = u.groups(&c.choices);
    for (n, g) in groups.iter().enumerate() {
        if n > 0 {
            ui.add_space(8.0);
        }
        if !g.title.is_empty() {
            let all_on = u.all_on(&c.choices);
            if heading(ui, g, (g.main && g.rows.len() > 1).then_some(all_on)) {
                u.tick_all(&mut c.choices, !all_on);
            }
        }
        for &k in &g.rows {
            let lines = u.lines(&c.choices[k], &c.choices);
            let shown = old(&c.choices[k]).is_some() && u.shown.as_deref() == old(&c.choices[k]);
            let (ticked, clicked) = row(ui, &mut c.choices[k], &lines, shown, inside);
            if ticked {
                u.follow(&mut c.choices, k);
            }
            if clicked {
                u.shown = if shown && inside { None } else { old(&c.choices[k]).map(Path::to_path_buf) };
            }
            if inside && shown && !clicked {
                ui.indent(("news", k), |ui| act = act.take().or(whats_new(ui, &c.choices[k], r, news)));
                ui.add_space(6.0);
            }
        }
    }
    act
}

/// A group's title with how many it has, and on the right «Отметить всё» or «Снять всё»
/// (`all`: whether all are ticked; None: no such link). True when that was pressed.
pub(super) fn heading(ui: &mut egui::Ui, g: &Group, all: Option<bool>) -> bool {
    let mut pressed = false;
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            let words = ui.add(Label::new(RichText::new(&g.title).size(16.0).strong()).wrap());
            as_heading(&words, 2);
            ui.label(RichText::new(g.rows.len().to_string()).weak());
        },
        |ui| {
            if let Some(all) = all {
                pressed = link_button(ui, if all { t!("windows-untick-all") } else { t!("windows-tick-all") }).clicked();
            }
        },
    );
    pressed
}

/// An update's line: the tick, the picture, the name, from which version to which at the right, and the `lines` under
/// it. Returns whether the tick was moved, and whether the line was pressed, which shows what is new.
fn row(ui: &mut egui::Ui, ch: &mut Choice, lines: &[(String, bool)], shown: bool, inside: bool) -> (bool, bool) {
    const FACE: f32 = 32.0;
    let v = ui.visuals().clone();
    let (body, small) = (egui::TextStyle::Body.resolve(ui.style()), egui::TextStyle::Small.resolve(ui.style()));
    let (ink, weak) = (v.strong_text_color(), v.weak_text_color());
    let title = name(ch).to_string();
    let versions = ch.look.as_ref().map_or("", |l| l.version.as_str()).to_string();
    let wide = ui.available_width();
    let tick_w = ui.spacing().icon_width + 18.0;
    let from = tick_w + if ch.look.is_some() { FACE + 12.0 } else { 0.0 };
    let room = (wide - from - 10.0).max(60.0);
    let put = |text: &str, font: &FontId, color: Color32, wrap: f32| ui.painter().layout(text.to_string(), font.clone(), color, wrap);
    // The versions stand at the right of the name; where both do not fit in a line, under it.
    let (one, at_right) = (put(&title, &body, ink, f32::INFINITY), put(&versions, &small, weak, f32::INFINITY));
    let beside = one.size().x + 16.0 + at_right.size().x <= room;
    let one = if beside { one } else { put(&title, &body, ink, room) };
    let mut under = Vec::new();
    if !beside && !versions.is_empty() {
        under.push((put(&versions, &small, weak, room), weak));
    }
    under.extend(lines.iter().map(|(text, loud)| {
        let color = if *loud { *ORANGE } else { weak };
        (put(text, &small, color, room), color)
    }));
    let words = one.size().y + under.iter().map(|(g, _)| g.size().y + 1.0).sum::<f32>();
    let (rect, _) = ui.allocate_exact_size(vec2(wide, words.max(FACE) + 12.0), Sense::hover());
    // Out of sight only its place is taken, but for a screen reader, which goes through them all.
    if !ui.is_rect_visible(rect) && !reader(ui) && ui.memory(|m| m.focused()).is_none() {
        return (false, false);
    }
    let back = ui.painter().add(Shape::Noop);
    let key = old(ch).map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from(&ch.text));
    let spot = Rect::from_min_size(rect.min + vec2(4.0, 0.0), vec2(tick_w - 4.0, rect.height()));
    let mut t = ui.new_child(UiBuilder::new().id_salt(("tick", &key)).max_rect(spot).layout(Layout::left_to_right(Align::Center)));
    let ticked = tick(&mut t, &mut ch.on, "");
    let said = lines.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>().join(". ");
    ticked.ctx.accesskit_node_builder(ticked.id, |n| {
        n.set_label(ch.text.as_str());
        if !said.is_empty() {
            n.set_description(said);
        }
    });
    let (news, new) = (old(ch).is_some(), fresh(ch));
    let press = Rect::from_min_max(pos2(rect.left() + tick_w, rect.top()), rect.max);
    let resp = ui.interact(press, ui.scope_id().with(("line", &key)), if news { Sense::click() } else { Sense::hover() });
    if news {
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, about_title(new, &title)));
        resp.ctx.accesskit_node_builder(resp.id, |n| if inside { n.set_expanded(shown) } else { n.set_selected(shown) });
        for one in [&ticked, &resp] {
            if one.gained_focus() && keyboard_used(ui.ctx()) && !ui.clip_rect().contains_rect(rect) {
                ui.scroll_to_rect(rect, None);
            }
        }
    }
    let over = news && resp.hovered();
    if shown || over {
        let fill = v.widgets.hovered.weak_bg_fill.gamma_multiply(if shown { 1.0 } else { 0.5 });
        ui.painter().set(back, Shape::rect_filled(rect, 10.0, fill));
    }
    if keyboard_focus(&resp) {
        ui.painter().rect_stroke(press, 10.0, Stroke::new(2.0, ink), egui::StrokeKind::Inside);
    }
    let picture = Rect::from_center_size(pos2(rect.left() + tick_w + FACE / 2.0, rect.center().y), vec2(FACE, FACE));
    if let Some(l) = &ch.look {
        let letter = if l.letter.is_empty() { &l.name } else { &l.letter };
        icon(&mut ui.new_child(UiBuilder::new().max_rect(picture)), &l.icon, letter, FACE);
    }
    let mut at = pos2(rect.left() + from, rect.center().y - words / 2.0);
    if beside {
        let drop = one.size().y - at_right.size().y; // on the line of the name
        ui.painter().galley(pos2(rect.right() - 10.0 - at_right.size().x, at.y + drop * 0.7), at_right, weak);
    }
    let next = one.size().y;
    ui.painter().galley(at, one, ink);
    at.y += next;
    for (g, color) in under {
        let next = g.size().y + 1.0;
        ui.painter().galley(at, g, color);
        at.y += next;
    }
    (ticked.changed(), news && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked())
}

/// What a world loses without a mod that is to be switched off.
pub(super) fn risk(who: &Who, worlds: &[String]) -> String {
    t!("main-worlds-risk", name = &who.name, place = crate::world::mods::place(worlds))
}

/// What is in the way, and what can be done about it.
fn cards(ui: &mut egui::Ui, c: &Confirm, r: Option<&Report>, going: &dyn Fn(&Fix) -> bool) -> Option<Act> {
    let u = c.updates.as_ref()?;
    let s = u.study.as_ref()?;
    let mut act = None;
    let held = s.ups.iter().filter(|x| x.clash).count();
    let idle = u.idle_now();
    if u.add.is_some() {
        return installing::cards(ui, c, r).or(lacking(ui, u, s, going)).or(installing::other(ui, c));
    }
    if held > 0 || !u.off.is_empty() {
        tinted(ui, ORANGE, |ui| {
            act = going_off(ui, u, r);
            if held == 0 {
                return;
            }
            if !u.off.is_empty() {
                ui.add_space(4.0);
            }
            let words = ui.add(Label::new(RichText::new(t!("updating-card", n = held)).size(16.0).strong()).wrap());
            as_heading(&words, 2);
            ui.add(Label::new(RichText::new(t!("updating-card.text")).weak()).wrap());
            if s.blockers.is_empty() {
                return;
            }
            ui.add_space(2.0);
            ui.label(t!("updating-blockers", n = s.blockers.len()));
            for b in &s.blockers {
                let mut lines = Vec::new();
                if s.blockers.len() > 1 {
                    lines.push((t!("updating-holds", n = b.holds), false));
                }
                if b.needed {
                    lines.push((t!("updating-blocker-needed"), false));
                } else if b.frees.is_empty() {
                    lines.push((t!("updating-blocker-both", what = "old"), false));
                } else if let Some(worlds) = u.risk.get(&b.who.path) {
                    lines.push((risk(&b.who, worlds), true));
                }
                if let Some(v) = &b.beta {
                    lines.push((t!("updating-beta", channel = &v.channel, version = &v.version), false));
                }
                let button = (!b.frees.is_empty()).then(|| (t!("updating-off", n = b.frees.len()), idle));
                if blocker(ui, r, &b.who, &lines, button) {
                    act = Some(Act::Off(b.clone()));
                }
            }
        });
        ui.add_space(8.0);
    }
    act.or(lacking(ui, u, s, going))
}

/// The mods that are to be switched off, each with «Не выключать».
pub(super) fn going_off(ui: &mut egui::Ui, u: &Updates, r: Option<&Report>) -> Option<Act> {
    let mut act = None;
    for o in &u.off {
        let mut lines = vec![(t!("updating-goes-off"), false)];
        if !o.worlds.is_empty() {
            lines.push((risk(&o.who, &o.worlds), true));
        }
        if blocker(ui, r, &o.who, &lines, Some((t!("updating-keep"), u.idle_now()))) {
            act = Some(Act::Keep(o.who.path.clone()));
        }
    }
    act
}

/// A mod in the way (`told`).
pub(super) fn blocker(ui: &mut egui::Ui, r: Option<&Report>, who: &Who, lines: &[(String, bool)], button: Option<(String, bool)>) -> bool {
    let face = r.and_then(|r| r.items.iter().find(|it| it.path == who.path)?.project.as_ref()).map_or("", |p| p.icon.as_str());
    told(ui, face, (&who.name, &who.version), lines, button)
}

/// A mod on a card: its picture, name and version, some lines under them, and a button at the right, or under them where
/// it does not fit. True when that was pressed.
pub(super) fn told(ui: &mut egui::Ui, face: &str, (name, version): (&str, &str), lines: &[(String, bool)], button: Option<(String, bool)>) -> bool {
    let mut pressed = false;
    let left = |ui: &mut egui::Ui| {
        icon(ui, face, name, 28.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            if lines.is_empty() {
                ui.add_space(((28.0 - ui.text_style_height(&egui::TextStyle::Body)) / 2.0).max(0.0)); // level with the picture
            }
            ui.add(Label::new(format!("{name} {version}")).wrap());
            for (text, loud) in lines {
                let text = RichText::new(text).small();
                ui.add(Label::new(if *loud { text.color(*ORANGE) } else { text.weak() }).wrap());
            }
        });
    };
    ui.add_space(4.0);
    let font = egui::TextStyle::Button.resolve(ui.style());
    let wide = button.as_ref().map_or(0.0, |(b, _)| ui.painter().layout_no_wrap(b.clone(), font, Color32::WHITE).size().x + 2.0 * ui.spacing().button_padding.x);
    let mut press = |ui: &mut egui::Ui| {
        if let Some((text, on)) = &button {
            let b = ui.add_enabled(*on, egui::Button::new(text.as_str()));
            name_for_reader(&b, || format!("{text}. {}", t!("common-quote", text = name)));
            pressed = b.clicked();
        }
    };
    if ui.available_width() - wide > 200.0 {
        egui::Sides::new().shrink_left().show(ui, left, press);
    } else {
        ui.horizontal_top(left);
        press(ui);
    }
    pressed
}

/// The updates no mod is in the way of, but the loader, the game or a mod that is not here: the check's own words are
/// by each on the left; here the buttons, each once with the mods it is for.
fn lacking(ui: &mut egui::Ui, u: &Updates, s: &Study, going: &dyn Fn(&Fix) -> bool) -> Option<Act> {
    // Of an update that comes along nothing is told where what it is for cannot go in all the same.
    let n = s.ups.iter().filter(|x| x.why.is_some() && !x.clash && !(x.added && u.add.is_some())).count();
    // The loader has a tick of its own by then, and that a mod is here already is said under its name.
    let offered = u.add.as_ref().is_some_and(|a| a.loader.is_some());
    let told = |i: &&crate::game::model::Issue| {
        offered && i.fix.as_ref().is_some_and(|(_, f)| matches!(f, Fix::Loader { .. })) || matches!(i.cause, Some(crate::game::model::Cause::Pair("duplicate", ..)))
    };
    let others: Vec<_> = s.others.iter().filter(|i| !told(i)).collect();
    if n == 0 || others.is_empty() {
        return None;
    }
    let mut act = None;
    tinted(ui, ORANGE, |ui| {
        let words = ui.add(Label::new(RichText::new(if u.add.is_some() { t!("updating-stuck", what = "new") } else { t!("updating-lacking", n = n) }).size(16.0).strong()).wrap());
        as_heading(&words, 2);
        // What mends it, or the words where nothing does: one cause for all with the same.
        // A file that is not here is not to be taken away.
        let taken = |f: &Fix| u.add.is_some() && matches!(f, Fix::Backup(_) | Fix::Toggle { .. });
        let mends = |i: &crate::game::model::Issue| i.fix.clone().filter(|(_, f)| !i.off && !taken(f));
        let key = |i: &crate::game::model::Issue| mends(i).map(|(label, _)| label).or_else(|| super::home::site(i).map(|(label, ..)| label)).unwrap_or_else(|| i.text.clone());
        let mut told: Vec<String> = Vec::new();
        for i in others {
            let (k, fix, site) = (key(i), mends(i), super::home::site(i));
            if told.contains(&k) {
                continue;
            }
            ui.add_space(4.0);
            term::text(ui, &i.text, |r| r.weak());
            let holds = s.ups.iter().filter(|u| matches!(&u.why, Some(Why::Other(o)) if key(o) == k)).count();
            if holds > 1 && u.add.is_none() {
                ui.label(RichText::new(t!("updating-holds", n = holds)).small().weak());
            }
            told.push(k);
            if let Some((label, fix)) = fix {
                if going(&fix) {
                    waiting(ui, &label);
                } else if ui.button(label.as_str()).clicked() {
                    act = Some(Act::Fix(Box::new(fix)));
                }
            } else if let Some((label, tip, url)) = site
                && ui.button(label).tip(tip).clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
    });
    ui.add_space(8.0);
    act
}

/// One line on how things stand: the check on its way or failed, what the last tick took along, or that nothing breaks.
pub(super) fn status(ui: &mut egui::Ui, c: &Confirm) -> Option<Act> {
    let u = c.updates.as_ref()?;
    let what = u.what();
    match &u.check {
        Check::Off => {
            if let Some(a) = &u.add {
                hint(ui, &a.unchecked());
            }
        }
        Check::Waiting(_) => waiting(ui, &t!("updating-checking", what = what)),
        Check::Failed(e) => {
            let again = failure(ui, &t!("updating-failed", what = what, error = crate::net::say(e, "Modrinth")), e, true);
            if let Some(a) = &u.add {
                hint(ui, &a.unchecked());
            }
            if again {
                return Some(Act::Again);
            }
        }
        Check::Ready => {
            let ticked = || c.choices.iter().filter(|ch| ch.on);
            let doubt = |ch: &Choice| u.up(ch).and_then(|u| u.doubt.as_ref());
            let unread: Vec<(String, String)> = c.choices.iter().filter_map(|ch| if let Some(Doubt::Unread(e)) = doubt(ch) { Some((name(ch).to_string(), e.clone())) } else { None }).collect();
            if let Some(said) = &u.said {
                // Said by a screen reader as it comes: the focus is on the tick.
                let words = ui.add(Label::new(said).wrap());
                words.ctx.accesskit_node_builder(words.id, |n| n.set_live(egui::accesskit::Live::Polite));
            } else if ticked().any(|ch| u.stuck(ch)) {
                ui.add(Label::new(RichText::new(t!("updating-breaks", what = what)).color(*RED)).wrap());
            } else if ticked().next().is_some() && ticked().all(|ch| doubt(ch).is_none()) {
                ui.horizontal_top(|ui| {
                    icons::show(ui, Icon::Check, 16.0, GREEN);
                    ui.add(Label::new(RichText::new(t!("updating-fine", what = what)).color(GREEN)).wrap());
                });
            }
            if !unread.is_empty() {
                let errors = unread.iter().map(|(name, e)| t!("net-file-failed", name = name, why = crate::net::say(e, "Modrinth"))).collect::<Vec<_>>().join("; ");
                hint(ui, &t!("updating-not-read", errors = errors));
            }
            // With new mods in two halves something here is changed too.
            if ticked().any(|ch| !matches!(doubt(ch), None | Some(Doubt::Uses(_) | Doubt::Calls(_))) || !fresh(ch) && u.add.is_some()) {
                hint(ui, &t!("updating-doubt"));
            }
        }
    }
    None
}

/// What is new in the update picked on the left, or a word on how to see it.
fn about(ui: &mut egui::Ui, c: &Confirm, r: Option<&Report>, news: &Page) -> Option<Act> {
    let u = c.updates.as_ref()?;
    ui.add_space(6.0);
    let Some(ch) = c.choices.iter().find(|ch| u.shown.is_some() && old(ch) == u.shown.as_deref()) else {
        card(ui, |ui| hint(ui, &t!("updating-pick", what = u.what())));
        return None;
    };
    let words = ui.add(Label::new(RichText::new(about_title(fresh(ch), name(ch))).size(16.0).strong()).wrap());
    as_heading(&words, 2);
    ui.add_space(2.0);
    whats_new(ui, ch, r, news)
}

/// Over what is on the right: what is new in a mod, or what a mod that is not here is.
fn about_title(new: bool, name: &str) -> String {
    if new { t!("updating-about", name = name) } else { t!("windows-news-of", name = name) }
}

fn whats_new(ui: &mut egui::Ui, ch: &Choice, r: Option<&Report>, news: &Page) -> Option<Act> {
    if fresh(ch) {
        // In its author's words.
        match ch.look.as_ref().map(|l| l.about.as_str()).filter(|a| !a.is_empty()) {
            Some(about) => drop(ui.add(Label::new(about).wrap())),
            None => hint(ui, &t!("updating-new-about")),
        }
        return None;
    }
    let Fix::Update { kind, old, new } = &ch.fix else { return None };
    let from = r.and_then(|r| r.items.iter().find(|it| &it.path == old)?.current.as_ref()).map_or("", |c| c.date.as_str());
    // Not newer than what is here (another file of the same version): nothing to tell.
    if new.date.as_str() <= from {
        hint(ui, &t!("page-news-none"));
        return None;
    }
    news_ui(ui, news.get(&new.project), from, &new.date, &ch.more).then(|| Act::News(new.project.clone(), *kind))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::testkit::{Window, fabric_game, fabric_mod};
    use eframe::egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};

    /// A mod with a newer version: (id, what the version here needs and breaks, the same of the new one, how many hours
    /// ago that came out).
    pub type Mod = (&'static str, &'static [(&'static str, &'static str)], &'static [(&'static str, &'static str)], &'static [(&'static str, &'static str)], &'static [(&'static str, &'static str)], i64);

    fn ago_date(hours: i64) -> String {
        let [y, mo, d, h, mi, s] = crate::time::civil(crate::time::now() as i64 - hours * 3600);
        format!("{y}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.5Z")
    }

    /// A game with these mods in the window, nothing asked of the network, and what each new version says of itself.
    pub struct Case {
        pub root: PathBuf,
        pub app: App,
        pub win: Window,
        news: HashMap<PathBuf, Result<crate::game::model::Local, String>>,
        pub there: Vec<crate::game::model::Item>, // mods that are not in the game, on Modrinth
    }

    impl Case {
        pub fn new(name: &str, size: (f32, f32), mods: &[Mod]) -> Case {
            crate::i18n::set("ru");
            let root = crate::testkit::game_folder(name);
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            app.queue.pause(); // nothing is changed here
            app.ask.precheck = false;
            let (mut items, mut news) = (Vec::new(), HashMap::new());
            for (id, deps, breaks, new_deps, new_breaks, hours) in mods {
                let file = format!("{id}.jar");
                let mut it = fabric_mod(&file, id, "1", deps, breaks);
                it.current = Some(Remote { project: format!("p{id}"), version: "1".into(), date: "2020-01-01T00:00:00Z".into(), ..Default::default() });
                if *hours >= 0 {
                    it.update = Some(Remote { project: format!("p{id}"), version: "2".into(), date: ago_date(*hours), ..Default::default() });
                    news.insert(it.path.clone(), Ok(fabric_mod(&file, id, "2", new_deps, new_breaks).local));
                }
                app.page.news.insert(format!("p{id}"), Ok(Vec::new()));
                items.push(it);
            }
            let n = items.len();
            app.report = Some(Report { profile: fabric_game(), copy_of: vec![None; n], items, online: Some(String::new()), ..Default::default() });
            (app.tab, app.lists.tab) = (crate::Tab::Mods, crate::Tab::Mods);
            Case { root, app, win: Window::new(&ctx, size.0, size.1), news, there: Vec::new() }
        }

        pub fn path(&self, id: &str) -> PathBuf {
            self.app.report.as_ref().unwrap().items.iter().find(|it| it.local.id == id).unwrap().path.clone()
        }

        fn ask(&mut self, ids: &[&str]) {
            let paths: Vec<PathBuf> = ids.iter().map(|id| self.path(id)).collect();
            let items = &self.app.report.as_ref().unwrap().items;
            let fixes = paths.iter().map(|p| Fix::Update { kind: Kind::Mod, old: p.clone(), new: items.iter().find(|it| &it.path == p).unwrap().update.clone().unwrap() }).collect();
            self.app.request(fixes);
        }

        /// The new versions as Modrinth gives them.
        pub fn peek(&self, list: Vec<(PathBuf, Remote)>) -> crate::net::modrinth::Peeked {
            let (mut found, mut failed) = (Vec::new(), Vec::new());
            for (p, _) in list {
                let there = || self.there.iter().find(|it| Path::new(&it.file) == p).map(|it| Ok(it.local.clone()));
                match self.news.get(&p).cloned().or_else(there).unwrap() {
                    Ok(l) => found.push((p, l)),
                    Err(e) => failed.push((p, e)),
                }
            }
            (found, failed)
        }

        /// The study comes, as from the background: of what is asked now.
        pub fn study(&mut self) {
            let c = self.app.ask.open.as_mut().unwrap();
            let u = c.updates.as_mut().unwrap();
            let asked: Vec<(PathBuf, Remote)> = c.choices.iter().filter_map(|c| if let Fix::Update { old, new, .. } = &c.fix { Some((old.clone(), new.clone())) } else { None }).filter(|(p, _)| !u.added.contains(p)).collect();
            let r = self.app.report.clone().unwrap();
            let more = r.items.iter().filter(|it| !asked.iter().any(|(p, _)| p == &it.path)).filter_map(|it| Some((it.path.clone(), it.update.clone()?))).collect();
            let ask = Ask { asked, more, off: u.off.iter().map(|o| o.who.path.clone()).collect(), ..Default::default() };
            let ask = u.add.as_ref().map_or(ask.clone(), |a| a.ask(ask));
            u.check = Check::Waiting(7);
            let had = u.read.clone();
            let came = together::study(&r, &ask, had, |list| self.peek(list), |lack| {
                let found = |it: &crate::game::model::Item| together::Found {
                    id: it.local.id.clone(),
                    project: it.local.id.clone(),
                    title: it.local.name.clone(),
                    sure: true,
                    options: vec![Remote { project: it.local.id.clone(), version: it.local.version.clone(), file: it.file.clone(), sha1: it.file.clone(), ..Default::default() }],
                    ..Default::default()
                };
                self.there.iter().filter(|it| lack.iter().any(|l| l.id == it.local.id)).map(found).collect()
            });
            self.app.updates_came(7, (came.0, came.1, None));
        }

        /// The ids ticked, in the order of the question's lines.
        pub fn on(&self) -> Vec<String> {
            let mut out: Vec<String> = self.app.ask.open.as_ref().unwrap().choices.iter().filter(|c| c.on).map(|c| name(c).to_string()).collect();
            out.sort();
            out
        }

        pub fn tree(&mut self) -> TreeUpdate {
            self.win.settle(&mut self.app)
        }

        pub fn press(&mut self, role: Role, label: &str) {
            let t = self.tree();
            let id = t.nodes.iter().find(|(_, n)| n.role() == role && n.label() == Some(label)).unwrap_or_else(|| panic!("«{label}»")).0;
            self.win.draw_with(&mut self.app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })]);
        }

        fn tick(&mut self, id: &str) {
            self.press(Role::CheckBox, &t!("main-update-line", name = id, from = "1", to = "2"));
        }
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    pub fn has(t: &TreeUpdate, s: &str) -> bool {
        t.nodes.iter().any(|(_, n)| [n.label(), n.value(), n.description()].into_iter().flatten().any(|w| w.contains(s)))
    }

    /// The main button: what it says, whether it may be pressed, whether it has the keyboard.
    fn main_button(c: &mut Case, ok: &str) -> (String, bool, bool) {
        let t = c.tree();
        let (id, n) = t.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with(ok) && !l.contains('?'))).expect(ok);
        (n.label().unwrap().into(), !n.is_disabled(), t.focus == *id)
    }

    fn key(c: &mut Case, key: egui::Key) {
        for pressed in [true, false] {
            c.win.draw_with(&mut c.app, vec![egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }]);
        }
    }

    fn check(c: &mut Case, check: Check) {
        c.app.ask.open.as_mut().unwrap().updates.as_mut().unwrap().check = check;
    }

    /// While it is worked out what goes in, the main button is off and says no number, by the mouse and by the keyboard;
    /// after it what goes in is pressed, and the focus it had is back.
    #[test]
    fn nothing_to_press_while_it_is_checked() {
        let mods: &[Mod] = &[FREE, ("held", &[], &[], &[], &[], 1), ("voxel", &[], &[("held", ">=2")], &[], &[], -1)];
        let mut c = Case::new("updating-wait", (1280.0, 820.0), mods);
        c.app.tab = crate::Tab::Home;
        let ok = t!("main-update-files.ok");
        let count = |n: usize| t!("windows-ok-count", ok = t!("main-update-files.ok"), n = n);
        c.ask(&["free", "held"]);
        assert_eq!(main_button(&mut c, &ok), (count(2), true, false), "the check is switched off");
        // Pressed from the keyboard's place on it, as Tab gets there.
        for _ in 0..20 {
            if main_button(&mut c, &ok).2 {
                break;
            }
            key(&mut c, egui::Key::Tab);
        }
        assert_eq!(main_button(&mut c, &ok), (count(2), true, true));
        check(&mut c, Check::Waiting(1));
        assert_eq!(main_button(&mut c, &ok), (ok.clone(), false, false));
        c.press(Role::Button, &ok);
        key(&mut c, egui::Key::Enter);
        assert!(c.app.ask.open.is_some() && c.app.queue.tasks.is_empty());
        c.study();
        assert_eq!(main_button(&mut c, &ok), (count(1), true, true), "«held» does not go in");
        // Checked anew: the answer there was says nothing now. Tab goes on meanwhile, and the focus is left where it went.
        check(&mut c, Check::Waiting(1));
        assert_eq!(main_button(&mut c, &ok), (ok.clone(), false, false));
        key(&mut c, egui::Key::Tab);
        let at = c.tree().focus;
        c.study();
        assert_eq!(main_button(&mut c, &ok), (count(1), true, false));
        assert_eq!(c.tree().focus, at);
        check(&mut c, Check::Failed("503".into()));
        assert_eq!(main_button(&mut c, &ok), (count(1), true, false));
        c.press(Role::Button, &count(1));
        let free = c.path("free");
        assert!(matches!(&c.app.queue.tasks[0].fixes[..], [Fix::Update { old, .. }] if *old == free), "{:?}", c.app.queue.tasks[0].fixes);
    }

    /// Another question came over this one while it was checked, and the answer with it: it does not wait for ever.
    #[test]
    fn back_from_under_another_question() {
        let mut c = Case::new("updating-under", (1280.0, 820.0), &[FREE]);
        c.ask(&["free"]);
        check(&mut c, Check::Waiting(1));
        let under = c.app.ask.open.take().unwrap();
        c.app.asked_back(super::super::dialogs::Asker::Updates(Box::new(under)));
        assert!(main_button(&mut c, &t!("main-update-files.ok")).1);
    }

    const FREE: Mod = ("free", &[], &[], &[], &[], 200);

    /// How new a version is moves no tick: one just out comes ticked with the rest, whether all are updated or problems
    /// mended, and it is said under the mod. Only what cannot go in comes without a tick.
    #[test]
    fn versions_just_out() {
        let mods: &[Mod] = &[FREE, ("two", &[], &[], &[], &[], 1), ("now", &[], &[], &[], &[], 0), ("held", &[], &[], &[], &[], 1), ("voxel", &[], &[("held", ">=2")], &[], &[], -1)];
        let mut c = Case::new("updating-fresh", (1280.0, 820.0), mods);
        c.ask(&["free", "two", "now", "held"]);
        assert_eq!(c.on(), ["free", "held", "now", "two"]);
        c.study();
        assert_eq!(c.on(), ["free", "now", "two"], "«voxel» does not take the new one");
        let t = c.tree();
        assert!(has(&t, "Вышла 1 час назад") && has(&t, "Вышла только что") && has(&t, "Обновить 3 мода?") && has(&t, &t!("windows-untick-all")));
        c.press(Role::Button, &t!("updating-off", n = 1).add_name("voxel"));
        c.study();
        assert_eq!(c.on(), ["free", "held", "now", "two"]);
        c.press(Role::Button, &t!("updating-keep").add_name("voxel"));
        c.study();
        assert_eq!(c.on(), ["free", "now", "two"]);
        // «Исправить всё»: another change beside the updates.
        let mut fixes: Vec<Fix> = c.app.ask.open.take().unwrap().choices.into_iter().map(|c| c.fix).collect();
        fixes.insert(0, Fix::Backup(c.path("voxel")));
        c.app.request(fixes);
        assert!(c.app.ask.open.as_ref().unwrap().choices.iter().all(|c| c.on));
    }

    /// An update that lacked a mod gets its tick once that mod is in, however new it is.
    #[test]
    fn what_it_lacked_came() {
        let mut c = Case::new("updating-lacked", (1280.0, 820.0), &[FREE, ("needy", &[], &[], &[("core", "*")], &[], 1)]);
        c.ask(&["free", "needy"]);
        c.study();
        assert_eq!(c.on(), ["free"]);
        let r = c.app.report.as_mut().unwrap();
        r.items.push(fabric_mod("core.jar", "core", "1", &[], &[]));
        r.copy_of.push(None);
        c.study();
        assert_eq!(c.on(), ["free", "needy"]);
    }

    /// An update the player did not ask for goes with the task as such: for whom it is there.
    #[test]
    fn an_update_brought_along_is_known_as_one() {
        let mut c = Case::new("updating-brought", (1280.0, 820.0), &[FREE, ("app", &[], &[], &[("base", ">=2")], &[], 200), ("base", &[], &[], &[], &[], 200)]);
        c.ask(&["free", "app"]);
        c.study();
        assert_eq!(c.on(), ["app", "base", "free"]);
        let agreed = |c: &Case| c.app.ask.open.as_ref().map(|q| q.updates.as_ref().unwrap().agreed(&q.choices)).unwrap();
        assert_eq!(agreed(&c), ["for|pbase|papp"]);
        c.tick("base");
        assert!(agreed(&c).is_empty());
    }

    /// A mod that is not here comes with the updates that need it: a line among those needed, which says for whom, counted
    /// neither in the title nor on the button, its tick tied to theirs.
    #[test]
    fn a_new_mod_comes_along() {
        let mods: &[Mod] = &[FREE, ("end", &[], &[], &[("lib", ">=2")], &[], 200), ("nether", &[], &[], &[("lib", ">=2")], &[], 200)];
        let mut c = Case::new("updating-new-mod", (1280.0, 820.0), mods);
        let mut lib = fabric_mod("lib-2.jar", "lib", "2", &[], &[]);
        lib.local.name = "Lib".into();
        c.there = vec![lib];
        c.ask(&["free", "end", "nether"]);
        c.study();
        assert_eq!(c.on(), ["Lib", "end", "free", "nether"]);
        let t = c.tree();
        for words in ["Обновить 3 мода?", &t!("windows-ok-count", ok = t!("main-update-files.ok"), n = 3), "новый мод, нужен для: end, nether", &t!("updating-said-added", n = 1, names = "Lib")] {
            assert!(has(&t, words), "«{words}»");
        }
        let lib = t!("updating-new-line", name = "Lib", version = "2");
        c.press(Role::CheckBox, &lib);
        assert_eq!(c.on(), ["free"], "neither goes without it");
        assert!(has(&c.tree(), "Без «Lib»"));
        c.tick("end");
        assert_eq!(c.on(), ["Lib", "end", "free"]);
        c.tick("end");
        assert_eq!(c.on(), ["free"], "nothing ticked needs it");
        assert!(has(&c.tree(), "Lib"));
        c.press(Role::CheckBox, &lib);
        assert_eq!(c.on(), ["Lib", "end", "free", "nether"]);
        c.press(Role::Button, &t!("updating-about", name = "Lib"));
        assert!(has(&c.tree(), &t!("updating-new-about")));
        assert!(c.app.ask.open.as_ref().unwrap().choices.iter().any(|c| matches!(&c.fix, Fix::Get { kind: Kind::Mod, new } if new.file == "lib-2.jar")));
    }

    /// The new map has not got what a mod beside it calls: said with it, and under that mod which beta of it would do. To the
    /// one that can do without the map, it is a word under a line that goes.
    #[test]
    fn a_new_version_lacks_what_another_calls() {
        let needs: &[(&str, &str)] = &[("map", "*")];
        let mut c = Case::new("updating-uses", (1280.0, 820.0), &[FREE, ("map", &[], &[], &[], &[], 200), ("pins", needs, &[], &[], &[], -1), ("atlas", &[], &[], &[], &[], 200), ("roads", &[], &[], &[], &[], -1)]);
        let jar = |id: &str, has: &[&str], names: &[&str]| crate::testkit::coded(&format!(r#"{{"id":"{id}","version":"1"}}"#), has, names, &[]);
        for (id, bytes) in [("map", jar("map", &["map/api/Pin"], &[])), ("pins", jar("pins", &["pins/main/Pins"], &["map/api/Pin"])), ("atlas", jar("atlas", &["atlas/api/Page"], &[])), ("roads", jar("roads", &["roads/main/Roads"], &["atlas/api/Page"]))] {
            let at = c.root.join(format!("{id}-1.jar"));
            std::fs::write(&at, bytes).unwrap();
            let path = c.path(id);
            let it = c.app.report.as_mut().unwrap().items.iter_mut().find(|it| it.path == path).unwrap();
            (it.local.at, it.local.optional) = (Some(at), if id == "roads" { vec!["atlas".into()] } else { Vec::new() });
            if let Some(Ok(l)) = c.news.get_mut(&path) {
                l.classes = Some(String::new());
            }
        }
        crate::game::scan::relations(c.app.report.as_mut().unwrap());
        c.ask(&["free", "map", "atlas"]);
        c.study();
        assert_eq!(c.on(), ["atlas", "free"]);
        let s = c.app.ask.open.as_mut().unwrap().updates.as_mut().unwrap().study.as_mut().unwrap();
        s.blockers[0].beta = Some(Box::new(Remote { version: "2.1".into(), channel: "beta".into(), ..Default::default() }));
        let t = c.tree();
        for words in [t!("updating-uses", sure = 1, name = "pins", version = "1"), t!("updating-uses", sure = 0, name = "roads", version = "1"), t!("updating-beta", channel = "beta", version = "2.1")] {
            assert!(has(&t, &words), "«{words}»");
        }
        assert!(!has(&t, &t!("updating-doubt")) && !has(&t, &t!("updating-fine")), "neither that it is not read nor that all is well");
    }

    /// Not read to the end: said under the mod, and that nothing breaks is not said.
    #[test]
    fn a_part_not_read() {
        let mut c = Case::new("updating-part", (1280.0, 820.0), &[FREE, ("two", &[], &[], &[], &[], 200)]);
        let two = c.path("two");
        if let Some(Ok(l)) = c.news.get_mut(&two) {
            l.unread = vec!["META-INF/jars/big.jar".into()];
        }
        c.ask(&["free", "two"]);
        c.study();
        assert_eq!(c.on(), ["free", "two"]);
        let t = c.tree();
        assert!(has(&t, &t!("updating-parts")) && has(&t, &t!("updating-doubt")) && !has(&t, &t!("updating-fine")));
        c.tick("two");
        assert!(has(&c.tree(), &t!("updating-fine")));
    }

    /// One picked by hand that does not go without two others: they are brought, ticked and said. A tick moves those
    /// tied to it one way only.
    #[test]
    fn a_tick_takes_along_what_it_needs() {
        let mods: &[Mod] = &[FREE, ("end", &[], &[], &[("lib", ">=2")], &[], 200), ("lib", &[], &[], &[], &[], 3)];
        let mut c = Case::new("updating-tied", (1280.0, 820.0), mods);
        c.app.lists.checked = [c.path("end")].into();
        c.ask(&["end"]);
        c.study();
        assert_eq!(c.on(), ["end", "lib"], "however new");
        let t = c.tree();
        assert!(has(&t, "Ещё нужен мод: lib") && has(&t, "Нужны вместе с ним") && has(&t, "Обновить 2 мода?") && has(&t, "вместе с: lib"));
        c.tick("lib");
        assert!(c.on().is_empty(), "«end» does not go without it");
        assert!(has(&c.tree(), "Без новой версии «lib»"));
        assert!(!has(&c.tree(), &t!("updating-fine")), "nothing is ticked, so nothing is promised");
        c.tick("lib");
        assert_eq!(c.on(), ["lib"], "it goes without «end»");
        assert!(has(&c.tree(), &t!("updating-fine")));
        c.tick("end");
        assert_eq!(c.on(), ["end", "lib"]);
        // All at once: each of them is ticked, and none is an extra.
        c.app.lists.checked.clear();
        c.ask(&["free", "end", "lib"]);
        c.study();
        assert_eq!(c.on(), ["end", "free", "lib"]);
    }

    /// A mod in the way: what it holds is told apart and not counted; it can be switched off with the update, and left on
    /// again. Ticked by hand all the same, the button is said to break the game.
    #[test]
    fn a_mod_in_the_way() {
        let mods: &[Mod] = &[FREE, ("look", &[], &[], &[], &[], 200), ("extra", &[], &[], &[("look", ">=2")], &[], 200), ("voxel", &[], &[("look", ">=2")], &[], &[], -1)];
        let mut c = Case::new("updating-held", (1280.0, 820.0), mods);
        c.ask(&["free", "look", "extra"]);
        c.study();
        assert_eq!(c.on(), ["free"]);
        let t = c.tree();
        assert!(has(&t, "Обновить 1 мод?") && has(&t, "Из-за конфликта сейчас нельзя обновить: 2") && has(&t, "«voxel» 1 не работает с этой версией") && has(&t, "нужна новая версия «look»"));
        c.tick("extra");
        assert_eq!(c.on(), ["extra", "free", "look"]);
        assert!(has(&c.tree(), "Отмечено ещё: look"));
        c.press(Role::Button, &t!("updating-off", n = 2).to_string().add_name("voxel"));
        c.study();
        assert_eq!(c.on(), ["extra", "free", "look"]);
        let t = c.tree();
        assert!(has(&t, "Обновить 3 мода?") && has(&t, "будет выключен") && !has(&t, "Нельзя обновить"));
        assert!(matches!(&c.app.ask.open.as_ref().unwrap().updates.as_ref().unwrap().fixes().collect::<Vec<_>>()[..], [Fix::Toggle { path, on: false, .. }] if *path == c.path("voxel")));
        c.press(Role::Button, &t!("updating-keep").add_name("voxel"));
        c.study();
        assert_eq!(c.on(), ["free"]);
        assert!(has(&c.tree(), "Обновить 1 мод?"));
    }

    /// The list has one button for several updates, over it: all of them, or the ones ticked. Ticking moves no row. With a
    /// search typed that card is gone, and the button is in the row of the ticked.
    #[test]
    fn the_list_has_one_button() {
        for w in [1280.0, 900.0, 813.0] {
            let mut c = Case::new(&format!("updating-list-{w}"), (w, 820.0), &[FREE, ("two", &[], &[], &[], &[], 200), ("still", &[], &[], &[], &[], -1)]);
            let buttons = |t: &TreeUpdate| -> Vec<String> {
                let (all, some, row) = (t!("pages-update-all", n = 2), t!("pages-update-picked.button", n = 1), t!("pages-bulk-update", n = 1));
                t.nodes.iter().filter(|(_, n)| n.role() == Role::Button).filter_map(|(_, n)| n.label()).filter(|l| [&*all, &*some, &*row].contains(l)).map(String::from).collect()
            };
            let top = |t: &TreeUpdate| t.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some("still")).and_then(|(_, n)| n.bounds()).unwrap().y0;
            let t = c.tree();
            let was = top(&t);
            assert_eq!(buttons(&t), [t!("pages-update-all", n = 2)]);
            for ids in [&["two"][..], &["still"], &["free", "two", "still"], &[]] {
                c.app.lists.checked = ids.iter().map(|id| c.path(id)).collect();
                let t = c.tree();
                assert_eq!(top(&t), was, "{w}: {ids:?} ticked");
            }
            c.app.lists.checked = ["two", "still"].iter().map(|id| c.path(id)).collect();
            let t = c.tree();
            assert_eq!(buttons(&t), [t!("pages-update-picked.button", n = 1)]);
            assert!(has(&t, &t!("pages-update-picked", n = 1, all = 2)));
            assert!(!t.nodes.iter().any(|(_, n)| n.label() == Some(&*t!("pages-switch-on"))), "both are on already");
            c.press(Role::Button, &t!("pages-update-picked.button", n = 1));
            assert_eq!(c.on(), ["two"]);
            c.app.ask.open = None;
            c.app.lists.filter = "two".into();
            assert_eq!(buttons(&c.tree()), [t!("pages-bulk-update", n = 1)]);
        }
    }

    /// Three groups that have nothing to do with one another, two mods in the way, and an update both of them hold: a
    /// tick moves its own group only, each mod in the way frees what it alone holds, and the update held by both neither.
    #[test]
    fn groups_apart() {
        let mods: &[Mod] = &[
            ("a1", &[], &[], &[("a2", ">=2")], &[], 200),
            ("b1", &[], &[], &[("b2", ">=2")], &[], 200),
            ("c1", &[], &[], &[], &[], 200),
            ("a2", &[], &[], &[("a1", ">=2")], &[], 200),
            ("b2", &[], &[], &[], &[], 200),
            ("held1", &[], &[], &[], &[], 200),
            ("held2", &[], &[], &[], &[], 200),
            ("both", &[], &[], &[], &[], 200),
            ("one", &[], &[("held1", ">=2"), ("both", ">=2")], &[], &[], -1),
            ("other", &[], &[("held2", ">=2"), ("both", ">=2")], &[], &[], -1),
        ];
        let mut c = Case::new("updating-apart", (1280.0, 820.0), mods);
        let ids: Vec<&str> = mods.iter().filter(|m| m.5 >= 0).map(|m| m.0).collect();
        c.ask(&ids);
        c.study();
        assert_eq!(c.on(), ["a1", "a2", "b1", "b2", "c1"]);
        let u = c.app.ask.open.as_ref().unwrap();
        let order: Vec<&str> = u.updates.as_ref().unwrap().groups(&u.choices)[0].rows.iter().map(|&k| name(&u.choices[k])).collect();
        let at = |id: &str| order.iter().position(|o| *o == id).unwrap();
        assert!(at("a1").abs_diff(at("a2")) == 1 && at("b1").abs_diff(at("b2")) == 1, "{order:?}");
        c.tick("b2");
        assert_eq!(c.on(), ["a1", "a2", "c1"], "«b1» does not go without it");
        c.tick("b2");
        assert_eq!(c.on(), ["a1", "a2", "b2", "c1"]);
        c.tick("a2");
        assert_eq!(c.on(), ["b2", "c1"]);
        let t = c.tree();
        assert!(has(&t, "Обновить 5 модов?") && has(&t, "нельзя обновить: 3") && has(&t, "мешает обновить: 2"));
        c.press(Role::Button, &t!("updating-off", n = 1).add_name("one"));
        c.study();
        assert_eq!(c.on(), ["b2", "c1", "held1"], "«both» is held by the other still");
        assert!(has(&c.tree(), "Обновить 6 модов?"));
        c.press(Role::Button, &t!("updating-off", n = 2).add_name("other"));
        c.study();
        assert_eq!(c.on(), ["b2", "both", "c1", "held1", "held2"]);
    }

    /// Tab goes through the updates from the top down, then to the right, then to the buttons.
    #[test]
    fn tab_goes_down_the_list() {
        let mods: &[Mod] = &[FREE, ("two", &[], &[], &[], &[], 200), ("held", &[], &[], &[], &[], 200), ("voxel", &[], &[("held", ">=2")], &[], &[], -1)];
        let mut c = Case::new("updating-tab", (1280.0, 820.0), mods);
        c.ask(&["free", "two", "held"]);
        c.study();
        let mut stops: Vec<String> = Vec::new();
        for _ in 0..14 {
            let t = c.win.draw_with(&mut c.app, vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
            let n = &t.nodes.iter().find(|(id, _)| *id == t.focus).unwrap().1;
            stops.push(n.label().or(n.value()).unwrap_or_default().to_string());
        }
        let line = |id: &str| t!("main-update-line", name = id, from = "1", to = "2");
        let want = [t!("windows-untick-all"), line("free"), line("two"), line("held"), t!("updating-off", n = 1).add_name("voxel"), t!("windows-ok-count", ok = t!("main-update-files.ok"), n = 2), t!("common-cancel")];
        // From the first of them on, whatever has the focus when the question opens.
        let twice: Vec<&String> = stops.iter().filter(|s| want.contains(s)).collect();
        let from = twice.iter().position(|s| **s == want[0]).unwrap_or_else(|| panic!("{stops:?}"));
        assert_eq!(twice.iter().skip(from).take(want.len()).map(|s| s.as_str()).collect::<Vec<_>>(), want, "{stops:?}");
        let end = stops.iter().position(|s| *s == want[6]).unwrap();
        assert!(stops[..end].iter().all(|s| !s.is_empty()), "a stop without a name: {stops:?}");
    }

    pub trait AddName {
        fn add_name(&self, name: &str) -> String;
    }
    impl AddName for str {
        /// A button beside a mod's name, as a screen reader says it.
        fn add_name(&self, name: &str) -> String {
            format!("{self}. {}", t!("common-quote", text = name))
        }
    }

    /// A version that could not be read is said by its name and stays among those that go in; none read is a failure
    /// that can be tried again.
    #[test]
    fn not_read() {
        let mut c = Case::new("updating-unread", (1280.0, 820.0), &[FREE, ("two", &[], &[], &[], &[], 200)]);
        let two = c.path("two");
        c.news.insert(two, Err("http status: 503".into()));
        c.ask(&["free", "two"]);
        c.study();
        let t = c.tree();
        let why = t!("net-file-failed", name = "two", why = crate::net::say("http status: 503", "Modrinth"));
        assert!(has(&t, &t!("updating-not-read", errors = why)) && has(&t, &t!("updating-unread")) && !has(&t, &t!("updating-fine")));
        assert_eq!(c.on(), ["free", "two"]);
        let free = c.path("free");
        c.news.insert(free, Err("http status: 503".into()));
        c.ask(&["free", "two"]);
        c.study();
        c.press(Role::Button, &t!("ui-retry"));
        assert!(c.app.ask.open.is_some(), "asked again, the question still open");
    }

    /// In the smallest window (813×418 points: 200 % text on a 1707×996 screen) and in a wide one the title and the
    /// buttons are on screen, and what is new opens by the mod's line.
    #[test]
    fn it_fits_the_window() {
        for (w, h) in [(813.0, 418.0), (600.0, 400.0), (1280.0, 820.0)] {
            let ids: Vec<&'static str> = (0..40).map(|k| &*format!("mod-{k:02}").leak()).collect();
            let mods: Vec<Mod> = ids.iter().map(|id| (*id, &[][..], &[][..], &[][..], &[][..], 200)).collect();
            let mut c = Case::new("updating-fits", (w, h), &mods);
            c.ask(&ids);
            c.study();
            let t = c.tree();
            for name in [t!("main-update-files", n = 40, kind = "mods"), t!("windows-ok-count", ok = t!("main-update-files.ok"), n = 40), t!("common-cancel")] {
                let b = t.nodes.iter().filter(|(_, n)| [n.label(), n.value()].contains(&Some(&*name))).find_map(|(_, n)| n.bounds()).unwrap_or_else(|| panic!("«{name}»"));
                assert!(b.y0 >= 0.0 && b.y1 <= h as f64 && b.x0 >= 0.0 && b.x1 <= w as f64, "«{name}» on screen {w}×{h}: {b:?}");
            }
            c.press(Role::Button, &t!("windows-news-of", name = "mod-01"));
            assert!(has(&c.tree(), &t!("page-news-none")), "{w}×{h}");
        }
    }
}
