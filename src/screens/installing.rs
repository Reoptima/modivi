//! «Поставить «N»?»: new mods go in through the window updates have (`updating`), by the same reckoning. Before it opens
//! `game::install` works out off the window's thread what comes, what is updated along and what is in the way. Where
//! all of it simply goes in the window is small, and a set the player has said yes to already is not asked about again.

use super::catalog::{self, Msg};
use super::dialogs::{Asker, Confirm};
use super::updating::{Act, Check as Stand, Group, Updates, blocker, few, fresh, going_off, heading, name, old, risk, status, told};
use crate::App;
use crate::apply::Fix;
use crate::game::install::{self, Loader, Order, Plan};
use crate::game::model::{Choice, Kind, Look, Profile, Remote, Report, loader_name, loader_title};
use crate::game::together::{Ask, Coming, Read, Study, Why};
use crate::net::{self, modrinth::{self, Face, Lost}};
use crate::queue::Title;
use crate::ui::*;
use eframe::egui::{self, Label, RichText, vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// How wide the question is where all of it goes in.
pub(super) const SMALL: f32 = 620.0;

/// Whose «Поставить» it is.
#[derive(Clone, PartialEq)]
pub(crate) enum For {
    One(String), // a project in the catalog or on its page: always asked about
    Quiz,        // a set of «Подобрать моды»
    Set,         // what a button elsewhere puts in: asked about only where not all of it simply goes in
}

/// What is being looked into before it goes in: one «Поставить» at a time.
#[derive(Default)]
pub(crate) struct Installing {
    check: Option<Check>,
    later: Option<(u64, Result<Found, String>)>, // came while another question was open
    seq: u64,
}

#[derive(Clone)]
struct Check {
    id: u64,
    whose: For,
    name: String, // of the one asked for
    order: Order,
    fixes: Vec<Fix>, // what goes in if nothing is known of it, and what is no mod
}

/// What came of it.
#[derive(Clone)]
pub(crate) struct Found {
    plan: Plan,
    read: Read,
    study: Study,
    loader: Option<Loader>,
}

/// What the question about new mods has besides the ticks and the study of `Updates`.
pub(crate) struct Adding {
    check: Check, // to look once more
    coming: Vec<Coming>,
    instead: Vec<(PathBuf, Remote)>,
    plain: Vec<Look>, // what goes in without a tick: a resource pack, or a mod nothing is known of
    pub(super) loader: Option<(Loader, bool)>, // and whether it is ticked
    pub(super) wide: bool, // something is updated, switched off or in the way: two halves, for as long as it is open
    other: Other,
    back: Option<Box<Confirm>>, // the question about the version there was before `Act::Other`
}

/// Another version of the mod asked for, with which nothing here has to change (`install::other`).
enum Other {
    No, // not needed, or not known
    Looking,
    None(usize), // of so many looked at
    Here(Box<(Remote, Found)>),
}

/// What came of looking for it.
pub(crate) type Another = (usize, Option<(Remote, Found)>);

impl Installing {
    /// The answer, if one is awaited, is of no use: another game is shown.
    pub(super) fn forget(&mut self) {
        (self.check, self.later) = (None, None);
    }

    pub(super) fn busy(&self) -> bool {
        self.check.is_some()
    }

    pub(super) fn busy_with(&self, project: &str) -> bool {
        self.check.as_ref().is_some_and(|c| matches!(&c.whose, For::One(p) if p == project))
    }

    fn start(&mut self, whose: For, name: String, order: Order, fixes: Vec<Fix>) -> u64 {
        self.seq += 1;
        self.check = Some(Check { id: self.seq, whose, name, order, fixes });
        self.seq
    }
}

impl Adding {
    /// How many are asked for.
    pub(super) fn count(&self) -> usize {
        self.check.order.projects.len()
    }

    /// With these new files, and what may be updated along with them.
    pub(super) fn ask(&self, ask: Ask) -> Ask {
        let more = ask.more.iter().chain(&self.instead).cloned().collect();
        Ask { coming: self.coming.clone(), more, loader: self.loader.as_ref().filter(|l| l.1).map(|l| l.0.version.clone()), ..ask }
    }

    pub(super) fn head(&self, u: &Updates, c: &Confirm) -> String {
        if self.count() == 1 {
            return t!("installing-title", name = &self.check.name);
        }
        match c.fixes.len() + c.choices.iter().filter(|ch| fresh(ch) && !u.stuck(ch)).count() {
            0 => t!("updating-stuck", what = "new"),
            n => t!("quiz-ask-set", n = n),
        }
    }

    /// How many of those asked for go in (none: nothing to press), and the button's words.
    pub(super) fn button(&self, u: &Updates, c: &Confirm) -> (usize, String) {
        let n = self.going(u, c);
        let more = u.loader().is_some() || c.choices.iter().any(|ch| ch.on && !fresh(ch));
        let ok = if more && n > 0 { t!("installing-and-update") } else { c.ok.clone() };
        let all = c.fixes.len() + c.choices.iter().filter(|ch| ch.on && fresh(ch)).count();
        (n, if self.count() > 1 && n > 0 { t!("windows-ok-count", ok = ok, n = all) } else { ok })
    }

    fn going(&self, u: &Updates, c: &Confirm) -> usize {
        c.fixes.len() + c.choices.iter().filter(|ch| ch.on && u.asked(ch)).count()
    }

    /// What the task is called: by what was asked for, not by all that comes along.
    pub(crate) fn title(&self, u: &Updates, c: &Confirm) -> Title {
        if self.count() == 1 { Title::Install(self.check.name.clone()) } else { Title::Installs(self.going(u, c)) }
    }

    pub(super) fn unchecked(&self) -> String {
        t!("installing-unchecked")
    }

    /// Where the mod asked for does not go in just like that, a version that does is looked for off the window's thread.
    fn look_for_other(&mut self, app: &App, r: &Report, s: &Study) {
        let [(project, _)] = &self.check.order.projects[..] else { return };
        let Some(shown) = self.coming.iter().find(|c| c.new.project == *project).map(|c| c.new.clone()) else { return };
        let mine = s.up(shown.file.as_ref());
        // One that is here already is here in any version.
        if self.check.order.kind != Kind::Mod || mine.is_none_or(|u| matches!(u.why, Some(Why::Twice(_)))) {
            return;
        }
        self.other = Other::Looking;
        let (id, r, order, root) = (self.check.id, r.clone(), self.check.order.clone(), app.root.clone());
        let channel = crate::game::prefs::load_channel(&app.root);
        let job = move || crate::Msg::Search(Msg::Other(id, Box::new(another(&root, &r, &order, &shown, &channel).unwrap_or_default())));
        if !cfg!(test) { // the tests bring the answer themselves, without the network
            app.spawn(job);
        }
    }

    pub(super) fn plain_lines(&self, ui: &mut egui::Ui) {
        self.plain.iter().for_each(|l| line(ui, l, &[]));
    }
}

impl App {
    /// «Поставить» in the catalog or on a mod's page (`version`: the one picked in the versions window, else the
    /// newest offered). Even without the look into the files the player confirms first.
    pub(crate) fn install_checked(&mut self, project: String, kind: Kind, name: String, version: Option<String>, fixes: &mut Vec<Fix>) {
        let Some(r) = self.report.as_ref() else { return };
        // No mod runs without a loader: that first. An installation not read for sure may have one.
        if kind == Kind::Mod && r.profile.loader.is_empty() && !r.profile.unconfirmed && !r.profile.server() {
            return self.quiz_before_mod(name);
        }
        // A data pack from its page goes in as the mod it comes as (a lone data pack belongs in one world).
        let kind = if kind == Kind::Datapack && !r.profile.loader.is_empty() { Kind::Mod } else { kind };
        let have: Vec<String> = catalog::installed(r).into_iter().map(String::from).collect();
        let fix = Fix::Install { project: project.clone(), kind, have: have.clone(), version: version.clone() };
        if self.checking() || self.ask.open.is_some() { return; }
        self.catalog.names.insert(project.clone(), name.clone());
        // Nothing is known of what runs in a game whose loader is not known. A game without one takes a resource pack
        // and a shader, but none of the mods they ask for.
        let known = !r.profile.loader.is_empty() || kind != Kind::Mod && r.profile.plain();
        let check = self.ask.precheck && known && kind != Kind::Plugin;
        let here: Vec<String> = if r.profile.loader.is_empty() {
            r.items.iter().filter(|it| it.kind != Kind::Mod).filter_map(|it| Some(it.current.as_ref()?.project.clone())).collect()
        } else {
            have
        };
        // The versions window already confirmed an exact variant: only what a mod breaks or a pack brings is asked.
        if let Some(v) = &version
            && (!check || kind != Kind::Mod && self.page.required(v).is_some_and(|list| list.iter().all(|p| here.contains(p)))) {
            fixes.push(fix);
            return;
        }
        let order = Order { kind, projects: vec![(project.clone(), version)], have: here };
        if !check {
            return self.install_asks(Check { id: 0, whose: For::One(project), name, order, fixes: vec![fix] }, None);
        }
        self.check_first(For::One(project), name, order, vec![fix]);
    }

    /// What is in `order` is looked into off the window's thread, as if it were in; then the question, or straight in
    /// (`For`). `name`: of the one asked for.
    pub(crate) fn check_first(&mut self, whose: For, name: String, order: Order, fixes: Vec<Fix>) {
        let Some(r) = self.report.as_ref() else { return };
        let mut r = r.clone();
        // An update in the queue already goes in by itself.
        for it in &mut r.items {
            it.update.take_if(|new| self.queue.has(&self.root, &Fix::Update { kind: it.kind, old: it.path.clone(), new: new.clone() }));
        }
        let channel = crate::game::prefs::load_channel(&self.root);
        let (sent, root) = (order.clone(), self.root.clone());
        let id = self.catalog.installing.start(whose, name, order, fixes);
        self.spawn(move || crate::Msg::Search(Msg::Checked(id, look(&root, &r, &sent, &channel).map(Box::new))));
    }

    /// Whether mods are being checked before they go in: one «Поставить» at a time.
    pub(crate) fn checking(&self) -> bool {
        self.catalog.installing.busy()
    }

    /// What was looked into came: a set of which all goes in, with nothing else changed, goes in; the rest is asked about.
    /// Another question comes first.
    pub(super) fn install_checked_came(&mut self, id: u64, found: Result<Found, String>) {
        let i = &mut self.catalog.installing;
        if self.ask.open.is_some() && i.check.as_ref().is_some_and(|c| c.id == id) {
            i.later = Some((id, found));
            return;
        }
        let Some(c) = i.check.take_if(|c| c.id == id) else { return };
        if let Ok(f) = &found {
            self.catalog.names.extend(f.plan.faces.iter().map(|(id, f)| (id.clone(), f.title.clone()))); // the queue shows them too
        }
        if !matches!(c.whose, For::One(_)) && found.as_ref().is_ok_and(Found::simple) {
            if c.whose == For::Quiz {
                self.quiz_accepted();
            }
            return self.run(c.fixes);
        }
        self.install_asks(c, Some(found));
    }

    /// The answer that waited for another question to close.
    pub(super) fn install_waited(&mut self) {
        if self.ask.open.is_none() && let Some((id, found)) = self.catalog.installing.later.take() {
            self.install_checked_came(id, found);
        }
    }

    /// The question. `found`: None where the look into the files is switched off.
    fn install_asks(&mut self, check: Check, found: Option<Result<Found, String>>) {
        self.install_window(check, found, true);
    }

    /// `again`: where things here would have to change, a version without that is looked for.
    fn install_window(&mut self, mut check: Check, found: Option<Result<Found, String>>, again: bool) {
        let Some(r) = self.report.as_ref() else { return };
        let one = check.order.projects.first().map(|(p, _)| p.clone()).filter(|_| check.order.projects.len() == 1);
        let mut c = Confirm { ok: t!("catalog-install"), from: if check.whose == For::Quiz { Asker::Quiz } else { Asker::Other }, ..Default::default() };
        let mut u = Updates::default();
        // Nothing is known: it goes in as Modrinth tells once it is its turn.
        let blind = |check: &Check| -> Vec<Look> {
            let mut out: Vec<Look> = check.order.projects.iter().map(|(p, _)| {
                let hit = self.catalog.hits.iter().find(|h| h.id == *p);
                let name = if one.is_some() { Some(check.name.clone()) } else { self.catalog.name_of(p) };
                Look { icon: hit.map(|h| h.icon.clone()).unwrap_or_default(), name: name.unwrap_or_else(|| p.clone()), ..Default::default() }
            }).collect();
            out.dedup_by(|a, b| a.name == b.name);
            out
        };
        let add = |check, plain| Adding { check, coming: Vec::new(), instead: Vec::new(), plain, loader: None, wide: false, other: Other::No, back: None };
        match found {
            Some(Ok(f)) => {
                let Found { plan, read, study, loader } = f;
                if let Some(face) = one.as_ref().and_then(|p| plan.faces.get(p)) {
                    check.name = face.title.clone();
                }
                c.notes = plan.words(&check, &r.profile);
                let covers = |p: &String| plan.coming.iter().any(|c| c.new.project == *p) || plan.failed.iter().any(|(q, _)| q == p) || plan.plain.iter().any(|(_, f)| f.project == *p);
                c.fixes = check.fixes.iter().filter(|f| !matches!(f, Fix::Install { project, .. } if covers(project))).cloned().collect();
                c.fixes.extend(plan.plain.iter().map(|(kind, new)| Fix::Get { kind: *kind, new: new.clone() }));
                let look = |(_, f): &(Kind, Remote)| {
                    let face = plan.faces.get(&f.project).cloned().unwrap_or_default();
                    Look { icon: face.icon, name: if face.title.is_empty() { f.file.clone() } else { face.title }, version: format!("{}{}", f.version, tag(&f.channel)), ..Default::default() }
                };
                let plain = plan.plain.iter().map(look).collect();
                let mut a = Adding { coming: plan.coming, instead: plan.instead, loader: loader.clone().map(|l| (l, true)), ..add(check, plain) };
                if again && install::changes(&study, &loader) {
                    a.look_for_other(self, r, &study);
                }
                u.add = Some(a);
                u.arrive(&mut c.choices, r, read, study);
            }
            other => {
                u.check = other.and_then(Result::err).map_or(Stand::Off, Stand::Failed);
                (c.danger, c.fixes) = (true, check.fixes.clone());
                let plain = blind(&check);
                u.add = Some(add(check, plain));
            }
        }
        let news = c.choices.iter().filter_map(|c| if let Fix::Update { kind, new, .. } = &c.fix { Some((new.project.clone(), *kind)) } else { None }).collect();
        c.updates = Some(u);
        self.ask.open = Some(c);
        self.want_news(news);
    }

    /// The check failed: once more. Of new mods it is not known what would come either, so all of it.
    pub(super) fn check_again(&mut self) {
        let blind = |c: &mut Confirm| c.updates.as_ref().and_then(|u| u.add.as_ref()).is_some_and(|a| a.coming.is_empty());
        let add = self.ask.open.take_if(blind).and_then(|c| c.updates).and_then(|u| u.add);
        match add {
            Some(Adding { check: Check { whose, name, order, fixes, .. }, .. }) => self.check_first(whose, name, order, fixes),
            None => self.look_updates(),
        }
    }

    /// Another version was looked for. The question it was for may be closed, or be about something else by now.
    pub(super) fn other_came(&mut self, id: u64, (seen, found): Another) {
        let add = self.ask.open.as_mut().and_then(|c| c.updates.as_mut()?.add.as_mut());
        if let Some(a) = add.filter(|a| a.check.id == id && matches!(a.other, Other::Looking)) {
            a.other = match found {
                Some(f) => Other::Here(Box::new(f)),
                None if seen > 0 => Other::None(seen),
                None => Other::No,
            };
        }
    }

    /// «Взять эту версию»: the question about that one, all of it known already.
    pub(super) fn other_taken(&mut self) {
        let Some(c) = self.ask.open.take() else { return };
        let Some(a) = c.updates.as_ref().and_then(|u| u.add.as_ref()) else { return };
        let Other::Here(f) = &a.other else { return };
        let (version, found) = (**f).clone();
        let mut check = a.check.clone();
        for (_, v) in &mut check.order.projects {
            *v = Some(version.version_id.clone());
        }
        for f in &mut check.fixes {
            if let Fix::Install { version: v, .. } = f {
                *v = Some(version.version_id.clone());
            }
        }
        self.install_window(check, Some(Ok(found)), false);
        if let Some(a) = self.ask.open.as_mut().and_then(|c| c.updates.as_mut()?.add.as_mut()) {
            a.back = Some(Box::new(c));
        }
    }

    /// Back to the version there was before, as it was left.
    pub(super) fn other_left(&mut self) {
        if let Some(c) = self.ask.open.as_mut().and_then(|c| c.updates.as_mut()?.add.as_mut()?.back.take()) {
            self.ask.open = Some(*c);
        }
    }

    pub(super) fn loader_ticked(&mut self, on: bool) {
        if let Some(l) = self.ask.open.as_mut().and_then(|c| c.updates.as_mut()?.add.as_mut()?.loader.as_mut()) {
            l.1 = on;
        }
        self.look_updates();
    }
}

impl Found {
    /// All of it goes in, nothing here changes, and nothing is in doubt.
    fn simple(&self) -> bool {
        !install::changes(&self.study, &self.loader) && self.plan.lost.is_empty() && self.plan.failed.is_empty()
            && self.study.ups.iter().all(|u| u.doubt.is_none())
    }
}

/// What putting it in would do. Asks Modrinth, so off the window's thread.
fn look(root: &Path, r: &Report, order: &Order, channel: &str) -> Result<Found, String> {
    let (peeks, reader) = (crate::net::peeks::open(root), r.profile.reader());
    let read = |list| peeks.read(list, reader, None);
    let plan = install::plan(r, order, read)?;
    // Nothing but a pack or a shader: it has no description to read, and breaks no mod.
    let (had, study, loader) = if plan.coming.is_empty() { Default::default() } else {
        install::study(r, &plan.ask(r), Read::default(), read, |lack| modrinth::lacking(lack, &r.profile, channel))
    };
    Ok(Found { plan, read: had, study, loader })
}

/// `install::other`, asking Modrinth.
pub(crate) fn another(root: &Path, r: &Report, order: &Order, shown: &Remote, channel: &str) -> Result<Another, String> {
    let list = modrinth::versions_only(&shown.project, order.kind, &r.profile)?;
    let (peeks, reader) = (crate::net::peeks::open(root), r.profile.reader());
    let read = |list| peeks.read(list, reader, None);
    let plan = |v: &Remote| install::plan(r, &Order { projects: vec![(v.project.clone(), Some(v.version_id.clone()))], ..order.clone() }, read);
    let (seen, found) = install::other(r, &list, shown, read, plan, |lack| modrinth::lacking(lack, &r.profile, channel));
    Ok((seen, found.map(|(v, plan, read, study)| (v, Found { plan, read, study, loader: None }))))
}

impl Plan {
    /// What of it does not come, in words: a mod a resource pack goes in without, a dependency Modrinth has no version
    /// of, one of several there is nothing of.
    fn words(&self, check: &Check, p: &Profile) -> Vec<String> {
        let (mut out, rest) = without(&check.name, &self.lost, &self.faces, p);
        let title = |id: &String| self.faces.get(id).map_or(id.as_str(), |f| f.title.as_str()).to_string();
        let gone = self.failed.iter().map(|(id, why)| format!("{} — {}", title(id), net::say(why, "Modrinth")));
        let list: Vec<String> = rest.into_iter().chain(gone).collect();
        if !list.is_empty() {
            out.push(t!("installing-lost", list = list.join("; ")));
        }
        out
    }
}

/// The required projects that would not come: what the resource pack or the shader `title` goes in without, which the
/// game starts with all the same; and the rest.
fn without(title: &str, lost: &[Lost], names: &HashMap<String, Face>, p: &Profile) -> (Vec<String>, Vec<String>) {
    let (mut lines, mut mods, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for l in lost {
        match names.get(&l.project) {
            Some(f) if f.is_mod && l.none && l.by != Kind::Mod => {
                lines.push(t!("scan-dep-missing", name = title, mod = &f.title, count = 0, rule = "", search = "none"));
                mods.push(f.title.as_str());
            }
            Some(f) => rest.push(format!("{} — {}", f.title, l.why)),
            None => rest.push(l.why.clone()),
        }
    }
    if !mods.is_empty() {
        lines.push(if p.loader.is_empty() { t!("speed-no-loader") } else { format!("{} — {}", mods.join(&t!("common-list-sep")), modrinth::no_version(Some(Kind::Mod), p)) });
    }
    (lines, rest)
}

/// The whole question where all of it goes in: what was asked for, what it brings, and that nothing breaks. No ticks:
/// there is nothing to choose.
pub(super) fn small(ui: &mut egui::Ui, c: &Confirm, room: f32) -> Option<Act> {
    let u = c.updates.as_ref()?;
    let a = u.add.as_ref()?;
    let out = egui::ScrollArea::vertical().id_salt("small").max_height(room).roomy(ui, |ui| {
        a.plain_lines(ui);
        let mods = 0..c.choices.len();
        // The mods a resource pack brings are not what was asked for.
        let (asked, along): (Vec<usize>, Vec<usize>) = mods.partition(|&k| u.asked(&c.choices[k]) && a.check.order.kind == Kind::Mod);
        let row = |ui: &mut egui::Ui, k: usize| {
            let ch = &c.choices[k];
            let doubts: Vec<String> = u.lines(ch, &c.choices).into_iter().filter(|l| l.1).map(|l| l.0).collect();
            if let Some(l) = &ch.look {
                line(ui, l, &doubts);
            }
        };
        asked.iter().for_each(|&k| row(ui, k));
        if !along.is_empty() {
            ui.add_space(8.0);
            heading(ui, &Group { title: t!("updating-needed", n = a.count()), rows: along.clone(), main: false }, None);
            along.iter().for_each(|&k| row(ui, k));
        }
        ui.add_space(6.0);
        c.notes.iter().for_each(|n| hint(ui, n));
        // A pack alone: nothing was checked, and nothing is claimed.
        let act = if c.choices.is_empty() && matches!(u.check, Stand::Ready) { None } else { status(ui, c) };
        if a.back.is_some() {
            ui.add_space(6.0);
            hint(ui, &t!("installing-other-picked"));
            if ui.button(t!("installing-other-back")).clicked() {
                return Some(Act::OtherBack);
            }
        }
        act
    });
    fade_below(ui, &out);
    out.inner
}

/// A mod with no tick: its picture, its name with what is to know of it under it, and its version at the right.
fn line(ui: &mut egui::Ui, l: &Look, under: &[String]) {
    const FACE: f32 = 32.0;
    ui.add_space(5.0);
    egui::Sides::new().shrink_left().show(ui, |ui| {
        ui.add_space(6.0);
        icon(ui, &l.icon, &l.name, FACE);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let line = ui.text_style_height(&egui::TextStyle::Body);
            if under.is_empty() {
                ui.add_space(((FACE - line) / 2.0).max(0.0)); // level with the picture
            }
            ui.add(Label::new(RichText::new(&l.name).color(ui.visuals().strong_text_color())).wrap());
            for text in under {
                ui.add(Label::new(RichText::new(text).small().color(*ORANGE)).wrap());
            }
        });
    }, |ui| {
        ui.allocate_space(vec2(4.0, FACE));
        ui.label(RichText::new(&l.version).small().weak());
    });
    ui.add_space(5.0);
}

/// On the right: the loader's version that goes in too, and the mods in the way.
pub(super) fn cards(ui: &mut egui::Ui, c: &Confirm, r: Option<&Report>) -> Option<Act> {
    let u = c.updates.as_ref()?;
    let (s, a) = (u.study.as_ref()?, u.add.as_ref()?);
    let mut act = None;
    if let Some((l, on)) = &a.loader {
        card(ui, |ui| {
            let mut on = *on;
            let loader = r.map_or("", |r| r.profile.loader.as_str());
            ui.add_enabled_ui(u.idle_now(), |ui| {
                if tick(ui, &mut on, t!("scan-fix-loader", loader = loader_title(loader), version = &l.version)).changed() {
                    act = Some(Act::Loader(on));
                }
            });
            l.why.iter().for_each(|w| hint(ui, w));
            // The mods here that do not take it.
            for x in s.loader.iter().filter(|_| on) {
                ui.add(Label::new(RichText::new(term::plain(&x.text)).color(*ORANGE)).wrap());
            }
            if let Some(r) = r.filter(|r| on && r.profile.official()) {
                let note = if net::loaders::renews(&r.profile) { t!("main-loader.note-own", name = loader_name(loader)) } else { t!("main-loader.note", name = loader_name(loader)) };
                hint(ui, &format!("{note} {}", t!("main-close-launcher")));
            }
        });
        ui.add_space(8.0);
    }
    act.or(in_the_way(ui, c, u, s, r))
}

/// Under what is in the way: another version of the mod, with which nothing here has to change.
pub(super) fn other(ui: &mut egui::Ui, c: &Confirm) -> Option<Act> {
    let u = c.updates.as_ref()?;
    let a = u.add.as_ref()?;
    let mut act = None;
    match &a.other {
        Other::No => return None,
        Other::Looking => {
            ui.horizontal_top(|ui| {
                spinner(ui);
                ui.add(Label::new(RichText::new(t!("installing-other-looking")).weak()).wrap());
            });
        }
        Other::None(n) => hint(ui, &t!("installing-other-none", n = *n)),
        Other::Here(f) => {
            let v = &f.0;
            let look = c.choices.iter().find(|ch| fresh(ch) && u.asked(ch)).and_then(|ch| ch.look.as_ref());
            let face = look.map_or("", |l| l.icon.as_str());
            let version = format!("{}{}", v.version, tag(&v.channel));
            let this = v.date.get(..4).is_none_or(|y| y == crate::time::civil(crate::time::now() as i64)[0].to_string());
            let date = t!("installing-other-date", date = day(&v.date), year = if this { "this" } else { &v.date[..4] });
            let lines = [(t!("installing-other"), false), (date, false)];
            tinted(ui, GREEN, |ui| {
                if told(ui, face, (&a.check.name, &version), &lines, Some((t!("installing-other-take"), u.idle_now()))) {
                    act = Some(Act::Other);
                }
            });
        }
    }
    ui.add_space(8.0);
    act
}

/// The mods in the way, and those going off.
fn in_the_way(ui: &mut egui::Ui, c: &Confirm, u: &Updates, s: &Study, r: Option<&Report>) -> Option<Act> {
    let mut act = None;
    let held: Vec<&Choice> = c.choices.iter().filter(|ch| u.asked(ch) && u.up(ch).is_some_and(|x| x.clash)).collect();
    if held.is_empty() && u.off.is_empty() {
        return act;
    }
    tinted(ui, ORANGE, |ui| {
        act = act.take().or(going_off(ui, u, r));
        for b in s.blockers.iter().filter(|_| !held.is_empty()) {
            let frees = |ch: &&&Choice| old(ch).is_some_and(|p| b.frees.iter().any(|f| f == p));
            let mine: Vec<String> = held.iter().filter(|ch| held.len() == 1 || frees(ch)).map(|ch| t!("common-quote", text = name(ch))).collect();
            let free = held.iter().any(|ch| frees(&ch));
            let mut lines = Vec::new();
            if !mine.is_empty() {
                lines.push((t!("installing-holds", names = few(&mine)), false));
            }
            if b.needed {
                lines.push((t!("updating-blocker-needed"), false));
            } else if !free {
                lines.push((t!("updating-blocker-both", what = "new"), false));
            } else if let Some(worlds) = u.risk.get(&b.who.path) {
                lines.push((risk(&b.who, worlds), true));
            }
            let button = (free && !b.needed).then(|| (t!("installing-off", name = &b.who.name), u.idle_now()));
            if blocker(ui, r, &b.who, &lines, button) {
                act = Some(Act::Off(b.clone()));
            }
        }
    });
    ui.add_space(8.0);
    act
}

/// The words of the question about one mod, from the top down; none: it went in without one. For the runs over whole
/// packs (`game::popular`).
#[cfg(test)]
pub(crate) fn said(app: &mut App, win: &mut crate::testkit::Window, order: Order, title: &str, (plan, study, loader): (Plan, Study, Option<Loader>)) -> Vec<String> {
    let whose = For::One(order.projects[0].0.clone());
    let id = app.catalog.installing.start(whose, title.into(), order, Vec::new());
    app.install_checked_came(id, Ok(Found { plan, read: Read::default(), study, loader }));
    let t = win.settle(app);
    let Some(c) = app.ask.open.take() else { return Vec::new() };
    let head = c.updates.as_ref().and_then(|u| Some(u.add.as_ref()?.head(u, &c))).unwrap_or_default();
    let nodes: HashMap<_, _> = t.nodes.iter().map(|(id, n)| (*id, n)).collect();
    let Some(top) = t.nodes.iter().find(|(_, n)| n.label() == Some(&*head) && !n.children().is_empty()) else { return vec![head] };
    let (mut out, mut left) = (Vec::<String>::new(), vec![top.0]);
    while let Some(n) = left.pop().and_then(|id| nodes.get(&id)) {
        if let Some(words) = n.label().or(n.value()).filter(|w| !w.is_empty() && out.last().is_none_or(|o| o != w)) {
            out.push(words.to_string());
        }
        left.extend(n.children().iter().rev());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Item;
    use crate::screens::updating::tests::{AddName, Case, has};
    use crate::testkit::{fabric_mod, node};
    use eframe::egui::accesskit::Role;

    const SIZE: (f32, f32) = (1280.0, 820.0);

    fn order(ids: &[&str]) -> Order {
        Order { kind: Kind::Mod, projects: ids.iter().map(|id| (id.to_string(), None)).collect(), have: Vec::new() }
    }

    fn installs(ids: &[&str]) -> Vec<Fix> {
        ids.iter().map(|id| Fix::Install { project: id.to_string(), kind: Kind::Mod, have: vec![], version: None }).collect()
    }

    /// These files come, the ones after `asked` because the first needs them.
    fn plan(files: &[Item], asked: usize) -> Plan {
        let coming = files.iter().enumerate().map(|(k, it)| Coming {
            new: Remote { project: it.local.id.clone(), version: it.local.version.clone(), file: it.file.clone(), sha1: it.file.clone(), ..Default::default() },
            read: Ok(it.local.clone()),
            title: it.local.id.clone(),
            icon: String::new(),
            about: format!("about {}", it.local.id),
            by: if k < asked { Vec::new() } else { vec![files[0].local.id.clone()] },
        });
        Plan { coming: coming.collect(), ..Default::default() }
    }

    /// «Поставить» was pressed, and the answer came.
    fn came(c: &mut Case, whose: For, ids: &[&str], plan: Plan) {
        let r = c.app.report.clone().unwrap();
        let (read, study, loader) = install::study(&r, &plan.ask(&r), Read::default(), |list| c.peek(list), |_| Vec::new());
        let id = c.app.catalog.installing.start(whose, ids[0].into(), order(ids), installs(ids));
        c.app.install_checked_came(id, Ok(Found { plan, read, study, loader }));
    }

    fn one(c: &mut Case, files: &[Item]) {
        let id = files[0].local.id.clone();
        came(c, For::One(id.clone()), &[&id], plan(files, 1));
    }

    fn can_press(t: &egui::accesskit::TreeUpdate, name: &str) -> bool {
        node(t, name).is_some_and(|n| !n.is_disabled())
    }

    /// Checked anew (the loader's tick, a mod switched off): «Поставить» waits for the answer, in both windows.
    #[test]
    fn the_button_waits() {
        for mods in [&[("old", &[][..], &[][..], &[][..], &[][..], 5)][..], &[("voxel", &[], &[("jei", "*")], &[], &[], -1)]] {
            let mut c = Case::new("installing-button", SIZE, mods);
            c.app.tab = crate::Tab::Home;
            one(&mut c, &[fabric_mod("jei.jar", "jei", "1", &[], &[])]);
            c.app.ask.open.as_mut().unwrap().updates.as_mut().unwrap().check = Stand::Waiting(1);
            assert!(!can_press(&c.tree(), &t!("catalog-install")));
            c.press(Role::Button, &t!("catalog-install"));
            assert!(c.app.ask.open.is_some() && c.app.queue.tasks.is_empty());
            c.app.ask.open.as_mut().unwrap().updates.as_mut().unwrap().check = Stand::Failed("503".into());
            assert_eq!(can_press(&c.tree(), &t!("catalog-install")), mods[0].0 == "old", "as before the check: what is held has no tick");
        }
    }

    /// All of it goes in: a small window with no ticks, which says what comes along and that nothing breaks; the button
    /// makes one task called by the mod.
    #[test]
    fn all_goes_in() {
        let mut c = Case::new("installing-small", SIZE, &[("old", &[], &[], &[], &[], 5)]);
        c.app.tab = crate::Tab::Home; // no other ticks
        one(&mut c, &[fabric_mod("biomes.jar", "biomes", "3", &[("lib", "*")], &[]), fabric_mod("lib.jar", "lib", "1", &[], &[])]);
        let t = c.tree();
        for words in [t!("installing-title", name = "biomes"), t!("updating-needed", n = 1), "lib".into(), t!("updating-fine", what = "new")] {
            assert!(has(&t, &words), "«{words}»");
        }
        assert!(!t.nodes.iter().any(|(_, n)| n.role() == Role::CheckBox) && !has(&t, "«old»"), "nothing to choose, and the update it does without is not told of");
        c.press(Role::Button, &t!("catalog-install"));
        let task = &c.app.queue.tasks[0];
        assert!(matches!(&task.fixes[..], [Fix::Get { new: a, .. }, Fix::Get { new: b, .. }] if a.file == "lib.jar" && b.file == "biomes.jar"), "{:?}", task.fixes);
        assert_eq!(task.title.text(), Title::Install("biomes".into()).text());
    }

    /// Another mod is in the way: the new one stands apart and unticked, the button does nothing, and beside it that mod
    /// can be switched off. Ticked by hand it goes in all the same.
    #[test]
    fn a_mod_in_the_way() {
        let mut c = Case::new("installing-held", SIZE, &[("voxel", &[], &[("horizons", "*")], &[], &[], -1)]);
        one(&mut c, &[fabric_mod("horizons.jar", "horizons", "3", &[], &[])]);
        let t = c.tree();
        for words in [t!("updating-stuck", what = "new"), t!("updating-refused", name = "voxel", version = "1"), t!("installing-holds", names = t!("common-quote", text = "horizons")), t!("updating-pick", what = "new")] {
            assert!(has(&t, &words), "«{words}»");
        }
        assert!(c.on().is_empty() && !can_press(&t, &t!("catalog-install")));
        let line = t!("updating-new-line", name = "horizons", version = "3");
        c.press(Role::CheckBox, &line);
        let t = c.tree();
        assert!(can_press(&t, &t!("catalog-install")) && has(&t, &t!("updating-breaks", what = "new")));
        c.press(Role::CheckBox, &line);
        c.press(Role::Button, &t!("installing-off", name = "voxel").add_name("voxel"));
        c.study();
        assert_eq!(c.on(), ["horizons"]);
        let t = c.tree();
        assert!(has(&t, &t!("updating-goes-off")) && has(&t, &t!("updating-new-mods")));
        c.press(Role::Button, &t!("catalog-install"));
        assert!(matches!(&c.app.queue.tasks[0].fixes[..], [Fix::Toggle { path, on: false, .. }, Fix::Get { .. }] if *path == c.path("voxel")), "{:?}", c.app.queue.tasks[0].fixes);
    }

    /// The mod in the way is needed by others: it is said, and there is no button to switch it off.
    #[test]
    fn a_needed_mod_in_the_way() {
        let mods = [("render", &[][..], &[("gem", "*")][..], &[][..], &[][..], -1), ("extra", &[("render", "*")], &[], &[], &[], -1)];
        let mut c = Case::new("installing-needed", SIZE, &mods);
        crate::game::scan::relations(c.app.report.as_mut().unwrap());
        one(&mut c, &[fabric_mod("gem.jar", "gem", "1", &[], &[])]);
        let t = c.tree();
        assert!(has(&t, &t!("updating-blocker-needed")) && !has(&t, &t!("installing-off", name = "render")));
    }

    /// An update and a newer loader it does not go in without: told of with whom they are for; without the loader it is
    /// not ticked any more.
    #[test]
    fn an_update_and_the_loader() {
        let mut c = Case::new("installing-along", SIZE, &[("api", &[], &[], &[], &[], 200)]);
        let have = c.app.report.as_ref().unwrap().profile.loader_ver.clone();
        c.app.report.as_mut().unwrap().loader_latest = Some("99.0.0".into());
        one(&mut c, &[fabric_mod("jei.jar", "jei", "15", &[("api", ">=2"), ("fabricloader", ">=99")], &[])]);
        assert_eq!(c.on(), ["api", "jei"], "the loader here: {have}");
        let t = c.tree();
        let loader = t!("scan-fix-loader", loader = loader_title("fabric"), version = "99.0.0");
        for words in [&t!("updating-along", n = 1), &t!("updating-wanted", names = "jei"), &loader, &t!("updating-doubt")] {
            assert!(has(&t, words), "«{words}»");
        }
        assert!(can_press(&t, &t!("installing-and-update")));
        // The update is not left out without the mod that needs it.
        c.press(Role::CheckBox, &t!("main-update-line", name = "api", from = "1", to = "2"));
        assert!(c.on().is_empty());
        c.press(Role::CheckBox, &t!("updating-new-line", name = "jei", version = "15"));
        assert_eq!(c.on(), ["api", "jei"]);
        let c0 = c.app.ask.open.as_ref().unwrap();
        assert!(c0.updates.as_ref().unwrap().fixes().any(|f| matches!(f, Fix::Loader { .. })));
        c.press(Role::CheckBox, &loader);
        c.study();
        assert!(c.on().is_empty());
        assert!(!can_press(&c.tree(), &t!("catalog-install")));
        c.press(Role::CheckBox, &loader);
        c.study();
        assert_eq!(c.on(), ["api", "jei"]);
    }

    /// Something here would have to change: another version of the mod with which nothing does is looked for, and offered.
    /// Taken, it is asked about like any; and there is a way back.
    #[test]
    fn another_version() {
        let mut c = Case::new("installing-other", SIZE, &[("api", &[], &[], &[], &[], 200), ("voxel", &[], &[("jei", "13")], &[], &[], -1)]);
        let jei = |v: &str, needs: &[(&str, &str)]| fabric_mod(&format!("jei-{v}.jar"), "jei", v, needs, &[]);
        // 14 needs the update too, 13 another mod is at odds with, 12.5 needs one Modrinth does not have, and 11 is a beta.
        let all = [jei("15", &[("api", ">=2")]), jei("14", &[("api", ">=2")]), jei("13", &[]), jei("12.5", &[("gone", "*")]), jei("11", &[]), jei("10", &[])];
        let r = c.app.report.clone().unwrap();
        let versions: Vec<Remote> = all.iter().map(|it| {
            let v = it.local.version.clone();
            Remote { project: "jei".into(), channel: if v == "11" { "beta" } else { "release" }.into(), date: "2025-10-12T00:00:00Z".into(), file: it.file.clone(), version_id: v.clone(), version: v, ..Default::default() }
        }).collect();
        let of = |v: &Remote| all.iter().find(|it| it.local.version == v.version).unwrap();
        let read = |list: Vec<(PathBuf, Remote)>| (list.into_iter().map(|(p, v)| (p, of(&v).local.clone())).collect(), Vec::new());
        let asked = std::cell::RefCell::new(Vec::new());
        let planned = |v: &Remote| {
            asked.borrow_mut().push(v.version.clone());
            let mut p = plan(std::slice::from_ref(of(v)), 1);
            p.coming[0].new = v.clone();
            if v.version == "12.5" {
                p.lost.push(Lost { project: "gone".into(), by: Kind::Mod, none: true, why: "no".into() });
            }
            Ok(p)
        };
        let (seen, found) = install::other(&r, &versions, &versions[0], read, planned, |_| Vec::new());
        let (version, p, had, s) = found.unwrap();
        assert_eq!((seen, version.version.as_str(), asked.borrow().join(" ")), (4, "10", "12.5 10".to_string()));
        // A pinned mod is not updated, so the newest does not go in at all: the same one is found.
        let mut pinned = r.clone();
        pinned.items[0].update = None;
        let (_, held, loader) = install::study(&pinned, &plan(&all[..1], 1).ask(&pinned), Read::default(), read, |_| Vec::new());
        assert!(held.up("jei-15.jar".as_ref()).unwrap().why.is_some() && install::changes(&held, &loader));
        assert_eq!(install::other(&pinned, &versions, &versions[0], read, planned, |_| Vec::new()).1.unwrap().0.version, "10");
        assert!(install::other(&r, &versions[..3], &versions[0], read, planned, |_| Vec::new()).1.is_none());

        one(&mut c, &all[..1]);
        let t = c.tree();
        assert!(has(&t, &t!("installing-other-looking")) && has(&t, &t!("updating-along", n = 1)));
        let id = c.app.ask.open.as_ref().unwrap().updates.as_ref().unwrap().add.as_ref().unwrap().check.id;
        c.app.other_came(id + 1, (3, None));
        assert!(has(&c.tree(), &t!("installing-other-looking")), "of another question");
        c.app.other_came(id, (4, Some((version, Found { plan: p, read: had, study: s, loader: None }))));
        c.press(Role::Button, &t!("installing-other-take").add_name("jei"));
        let t = c.tree();
        assert!(has(&t, &t!("installing-other-picked")) && has(&t, &t!("updating-fine", what = "new")) && !has(&t, &t!("installing-other-looking")));
        assert_eq!(c.on(), ["jei"]);
        c.press(Role::Button, &t!("installing-other-back"));
        assert!(has(&c.tree(), &t!("updating-along", n = 1)));
        c.press(Role::Button, &t!("installing-other-take").add_name("jei"));
        c.press(Role::Button, &t!("catalog-install"));
        assert!(matches!(&c.app.queue.tasks[0].fixes[..], [Fix::Get { new, .. }] if new.version == "10"), "{:?}", c.app.queue.tasks[0].fixes);

        // None of them does.
        one(&mut c, &all[..1]);
        let id = c.app.ask.open.as_ref().unwrap().updates.as_ref().unwrap().add.as_ref().unwrap().check.id;
        c.app.other_came(id, (4, None));
        assert!(has(&c.tree(), &t!("installing-other-none", n = 4)));
    }

    /// Made for another loader: said, with no button to take away what is not here. A mod at odds with it in any version
    /// can go, however much its own update lacks.
    #[test]
    fn no_way_in() {
        let mut c = Case::new("installing-no-way", SIZE, &[("lights", &[], &[], &[("fabricloader", ">=99")], &[], 9)]);
        let mut odd = fabric_mod("odd.jar", "odd", "1", &[], &[]);
        odd.local.loaders = vec!["forge".into()];
        one(&mut c, &[odd]);
        let u = c.app.ask.open.as_ref().unwrap().updates.as_ref().unwrap();
        let text = u.study.as_ref().unwrap().others[0].text.clone();
        let t = c.tree();
        assert!(has(&t, &text) && !has(&t, &t!("scan-fix-remove")) && !can_press(&t, &t!("catalog-install")));
        c.app.ask.open = None;
        one(&mut c, &[fabric_mod("lamb.jar", "lamb", "4", &[], &[("lights", "*")])]);
        let t = c.tree();
        assert!(has(&t, &t!("installing-off", name = "lights")) && !has(&t, "Fabric Loader"), "the loader would not help");
        c.press(Role::Button, &t!("installing-off", name = "lights").add_name("lights"));
        c.study();
        assert_eq!(c.on(), ["lamb"]);
    }

    /// The mod is here already: that is all there is to say of it.
    #[test]
    fn here_already() {
        let mut c = Case::new("installing-twice", SIZE, &[("lib", &[], &[], &[], &[], -1)]);
        one(&mut c, &[fabric_mod("lib-9.jar", "lib", "9", &[], &[])]);
        let t = c.tree();
        assert!(has(&t, &t!("updating-twice", name = "lib", version = "1")) && !can_press(&t, &t!("catalog-install")));
    }

    /// A set of which all goes in is not asked about; where one of it does not, the rest is asked about without it.
    #[test]
    fn a_set() {
        let mods = [("voxel", &[][..], &[("bad", "*")][..], &[][..], &[][..], -1)];
        let files = [fabric_mod("a.jar", "a", "1", &[], &[]), fabric_mod("b.jar", "b", "1", &[], &[]), fabric_mod("bad.jar", "bad", "1", &[], &[])];
        for whose in [For::Set, For::Quiz] {
            let mut c = Case::new("installing-set", SIZE, &mods);
            came(&mut c, whose.clone(), &["a", "b"], plan(&files[..2], 2));
            assert!(c.app.ask.open.is_none());
            assert_eq!(c.app.queue.tasks[0].fixes, installs(&["a", "b"]));
            let mut c = Case::new("installing-set", SIZE, &mods);
            came(&mut c, whose, &["a", "b", "bad"], plan(&files, 3));
            assert_eq!(c.on(), ["a", "b"]);
            let t = c.tree();
            assert!(has(&t, &t!("quiz-ask-set", n = 2)) && has(&t, &t!("updating-stuck", what = "new")) && has(&t, &t!("windows-untick-all")));
            c.press(Role::Button, &t!("windows-ok-count", ok = t!("catalog-install"), n = 2));
            let task = &c.app.queue.tasks[0];
            assert!(task.fixes.len() == 2 && task.title.text() == Title::Installs(2).text(), "{:?}", task.fixes);
        }
    }

    /// Another question is open when the answer comes: that one first, and the set is not asked about twice.
    #[test]
    fn one_question_at_a_time() {
        let mut c = Case::new("installing-waits", SIZE, &[]);
        c.app.ask.open = Some(Default::default());
        came(&mut c, For::Quiz, &["a"], plan(&[fabric_mod("a.jar", "a", "1", &[], &[])], 1));
        assert!(c.app.ask.open.is_some() && c.app.queue.tasks.is_empty());
        c.app.ask.open = None;
        c.app.install_waited();
        assert!(c.app.ask.open.is_none());
        assert_eq!(c.app.queue.tasks[0].fixes, installs(&["a"]));
    }

    /// An answer about another game, or about what is not awaited any more, is dropped.
    #[test]
    fn answers_belong_to_their_game() {
        let mut c = Case::new("installing-answers", SIZE, &[]);
        let i = &mut c.app.catalog.installing;
        let old = i.start(For::Set, String::new(), order(&["one"]), installs(&["one"]));
        i.forget();
        assert!(!i.busy());
        let new = i.start(For::One("two".into()), String::new(), order(&["two"]), Vec::new());
        assert!(i.busy_with("two") && !i.busy_with("one") && old != new);
        c.app.install_checked_came(old, Err("old".into()));
        assert!(c.app.ask.open.is_none() && c.app.checking());
    }

    /// Not looked into, because that is switched off or Modrinth does not answer: said plainly, and it can go in all the
    /// same. A resource pack alone breaks nothing, so nothing is said of it; the mods it brings are named.
    #[test]
    fn not_checked_and_packs() {
        let mut c = Case::new("installing-unchecked", SIZE, &[]);
        c.app.install_checked("mod".into(), Kind::Mod, "Mod".into(), None, &mut vec![]);
        let t = c.tree();
        assert!(has(&t, "Mod") && has(&t, &t!("installing-unchecked")) && !has(&t, &t!("updating-fine", what = "new")));
        c.press(Role::Button, &t!("catalog-install"));
        assert!(matches!(&c.app.queue.tasks[0].fixes[..], [Fix::Install { project, .. }] if project == "mod"));

        let id = c.app.catalog.installing.start(For::One("mod".into()), "Mod".into(), order(&["mod"]), installs(&["mod"]));
        c.app.install_checked_came(id, Err("HTTP 500".into()));
        let t = c.tree();
        assert!(can_press(&t, &t!("catalog-install")) && has(&t, &t!("installing-unchecked")));
        c.app.ask.open = None;

        let pack = |with: Vec<Item>, lost: Vec<Lost>| {
            let file = Remote { project: "patrix".into(), file: "Patrix.zip".into(), version: "1".into(), ..Default::default() };
            let faces = [("patrix", "Patrix", false), ("etf", "ETF", true)].map(|(id, title, is_mod)| (id.to_string(), Face { title: title.into(), is_mod, ..Default::default() }));
            let p = plan(&with, with.len());
            Plan { plain: vec![(Kind::Pack, file)], faces: faces.into(), lost, ..p }
        };
        let lost = Lost { project: "etf".into(), by: Kind::Pack, none: true, why: "нет".into() };
        for (with, lost, fine, note) in [(vec![], vec![], false, false), (vec![fabric_mod("etf.jar", "etf", "1", &[], &[])], vec![], true, false), (vec![], vec![lost], false, true)] {
            let r = c.app.report.clone().unwrap();
            let p = pack(with, lost);
            let files = 1 + p.coming.len();
            let (read, study, loader) = install::study(&r, &p.ask(&r), Read::default(), |_| Default::default(), |_| Vec::new());
            let whose = Order { kind: Kind::Pack, ..order(&["patrix"]) };
            let id = c.app.catalog.installing.start(For::One("patrix".into()), "Patrix".into(), whose, installs(&["patrix"]));
            c.app.install_checked_came(id, Ok(Found { plan: p, read, study, loader }));
            let t = c.tree();
            assert!(has(&t, "Patrix") && !has(&t, &t!("installing-unchecked")));
            assert_eq!(has(&t, &t!("updating-fine", what = "new")), fine);
            assert_eq!(has(&t, "нужен ещё один мод — «ETF»"), note);
            c.app.queue.tasks.clear();
            c.press(Role::Button, &t!("catalog-install"));
            assert!(c.app.queue.tasks[0].fixes.len() == files, "{:?}", c.app.queue.tasks[0].fixes);
        }
    }

    /// What a resource pack goes in without is said as it is; a mod's own need, and what Modrinth did not tell, apart.
    #[test]
    fn what_does_not_come() {
        crate::i18n::set("ru");
        let lost = |by, none| Lost { project: "etf".into(), by, none, why: "нет".into() };
        let names = HashMap::from([("etf".to_string(), Face { title: "ETF".into(), is_mod: true, ..Default::default() })]);
        let plain = Profile { mc: "26.3".into(), no_loader: true, ..Default::default() };
        let (lines, rest) = without("Patrix", &[lost(Kind::Pack, true)], &names, &plain);
        assert_eq!(lines, ["Для «Patrix» нужен ещё один мод — «ETF», а его нет.".to_string(), t!("speed-no-loader")]);
        assert!(rest.is_empty());
        let fabric = crate::testkit::fabric_game();
        assert_eq!(without("Patrix", &[lost(Kind::Pack, true)], &names, &fabric).0[1], "ETF — на Modrinth нет версии под Fabric 26.3");
        for l in [lost(Kind::Mod, true), lost(Kind::Pack, false)] {
            assert_eq!(without("Patrix", &[l], &names, &fabric), (vec![], vec!["ETF — нет".to_string()]));
        }
    }
}
