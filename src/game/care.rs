//! Taking care of mods: pinned versions, known incompatibilities, abandoned mods; and what is kept for a .jar dropped
//! onto the window (`dropped.rs`).
//!
//! - A pinned file keeps its updates out of "Update all" and out of the update badges (`hold`). Pins live in
//!   `prefs::home(root)/pins.json`, one list per game, by the mod's id and Modrinth project: updated by hand, a
//!   pinned mod stays pinned at its new version.
//! - Incompatibilities the mods do not declare themselves come from a list built into the exe (`data/known.txt`,
//!   each entry with its source). No network.
//! - A mod is "abandoned" when Modrinth says its project is archived, or it has not changed for a year and has no
//!   version for the game checked. That is only a note; the mod's page shows similar mods from Modrinth's search.

use crate::App;
use crate::game::dropped::{Plan, Stage};
use crate::ui::icons::{self, Icon};
use crate::net;
use crate::game::scan;
use crate::apply::Fix;
use crate::game::model::{Cause, Dep, Issue, Item, Kind, Level, Note, Profile, Remote, Report};
use crate::ui::*;
use crate::game::prefs;
use eframe::egui::{self, Button, RichText};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// What the app keeps for this part (one field of `App`).
#[derive(Default)]
pub struct Care {
    root: PathBuf,                   // the game these belong to: another one starts afresh
    pub(crate) era: u64,             // bumped with the game, so late answers about the one before are dropped
    pub(crate) seq: u64,             // the newest reading of dropped files
    pub(crate) drop: Option<Stage>,  // the window about dropped files
    pub(crate) queued: Vec<PathBuf>, // dropped before the first check was done: read once it is
    similar: HashMap<String, Option<Result<Vec<net::modrinth::Hit>, String>>>, // project -> similar mods (None: asked)
}

/// Answers from the background.
pub enum Msg {
    Plan(u64, Plan),
    Similar(u64, String, Result<Vec<net::modrinth::Hit>, String>),
}

/// What a mod's page asks for while it is drawn (it cannot change the app then): done right after (`care_ask`).
pub(crate) enum Ask {
    Pin(PathBuf, bool),
    Similar { project: String, title: String, about: String, author: String, categories: Vec<String> },
}

fn today() -> i64 {
    (crate::time::now() / 86400) as i64
}

/// Problems and notes for `checks::check`: known incompatibilities (each with a button that switches one mod off),
/// and abandoned mods (a quiet note). `mods`: the switched-on mods, by item index.
pub fn check(r: &Report, mods: &[usize]) -> Vec<Issue> {
    let mut out = known(r, mods);
    // Modrinth's word on a project is only there after a lookup that worked.
    if r.told() == Some("") {
        let today = today();
        for &i in mods {
            let it = &r.items[i];
            if r.copy_of.get(i).copied().flatten().is_some() {
                continue; // a spare copy: "Проблемы" takes it out anyway
            }
            match stale(it, today) {
                Some(Stale::Archived) => out.push(Issue { cause: Some(Cause::Note(Note::Archived, i)), level: Level::Info, text: t!("care-archived-home", name = it.name()), fix: None, link: None, site: None, off: false }),
                Some(Stale::Old(years)) => {
                    let text = t!("care-stale-home", name = it.name(), years = years, mc = &r.profile.mc);
                    out.push(Issue { cause: Some(Cause::Note(Note::Old(years), i)), level: Level::Info, text, fix: None, link: None, site: None, off: false })
                }
                None => {}
            }
        }
    }
    out
}

// ---------- known incompatibilities ----------

/// The list built into the exe: pairs of mods that do not work together and do not say so themselves.
const KNOWN: &str = include_str!("../../data/known.txt");

/// One side of a pair: a mod id from the jar's own metadata (with a version rule in Fabric's syntax, or none), or
/// Java packages for a jar without metadata of its own (OptiFine).
#[derive(Debug, PartialEq)]
struct Side {
    id: String,        // the mod id; for `pkg`, the packages, comma-separated
    pkg: bool,
    rule: String,
}

impl Side {
    fn parse(s: &str) -> Result<Side, String> {
        let s = s.trim();
        let (id, rule) = s.split_once(' ').map_or((s, ""), |(a, b)| (a, b.trim()));
        let (id, pkg) = match id.strip_prefix("pkg:") {
            Some(p) => (p, true),
            None => (id, false),
        };
        if id.is_empty() || (pkg && !rule.is_empty()) || (!pkg && id.contains(',')) {
            return Err(format!("bad side «{s}»"));
        }
        Ok(Side { id: id.to_string(), pkg, rule: rule.to_string() })
    }

    /// Is this file that mod (at a version the rule takes in)? Unsure counts as no.
    fn matches(&self, it: &Item) -> bool {
        if !self.pkg {
            let ok = |v: &str| self.rule.is_empty() || crate::game::version::allows(&Dep { id: self.id.clone(), any: vec![self.rule.clone()] }, v, false) == Some(true);
            return it.local.id == self.id && ok(&it.local.version);
        }
        // Its classes, and no metadata naming another mod: a mod that carries a few of its classes for
        // compatibility is not it.
        self.id.split(',').any(|pkg| {
            let own = it.local.id.is_empty() || pkg.rsplit('.').next().is_some_and(|last| it.local.id.eq_ignore_ascii_case(last));
            own && it.local.packages.iter().any(|p| p == pkg || p.starts_with(&format!("{pkg}.")))
        })
    }
}

#[derive(Debug)]
struct Rule {
    a: Side,
    b: Side,
    reason: String, // which text says why (`reason_text`)
    level: Level,
    off_a: bool, // the button switches off `a` (else `b`)
}

/// "a | b | reason | error or warn | a or b", one per line; `#` starts a comment.
fn parse(text: &str) -> Result<Vec<Rule>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        let [a, b, reason, level, off] = parts[..] else { return Err(format!("line {}: five parts wanted", n + 1)) };
        let level = match level {
            "error" => Level::Error,
            "warn" => Level::Warn,
            _ => return Err(format!("line {}: level «{level}»", n + 1)),
        };
        let off_a = match off {
            "a" => true,
            "b" => false,
            _ => return Err(format!("line {}: «{off}» is not a or b", n + 1)),
        };
        let at = |e: String| format!("line {}: {e}", n + 1);
        out.push(Rule { a: Side::parse(a).map_err(at)?, b: Side::parse(b).map_err(at)?, reason: reason.to_string(), level, off_a });
    }
    Ok(out)
}

fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| parse(KNOWN).unwrap_or_default()) // the tests make sure it reads
}

/// OptiFine has no mod id: it is known by its classes, as in the list. OptiFabric only brings it to Fabric.
pub fn is_optifine(it: &Item) -> bool {
    static OPTIFINE: OnceLock<Side> = OnceLock::new();
    OPTIFINE.get_or_init(|| Side { id: "net.optifine,notch.net.optifine".into(), pkg: true, rule: String::new() }).matches(it) || it.local.id == "optifabric"
}

/// Why two mods do not work together, in a whole sentence.
fn reason_text(reason: &str, a: &str, b: &str) -> Option<String> {
    Some(match reason {
        "renderer" => t!("care-known-renderer", a = a, b = b),
        "shaders" => t!("care-known-shaders", a = a, b = b),
        "replaced" => t!("care-known-replaced", a = a, b = b),
        _ => return None,
    })
}

/// The mods say it themselves (then `checks::check` has told it already).
fn declared(a: &Item, b: &Item) -> bool {
    let says = |x: &Item, y: &Item| {
        x.local.breaks.iter().chain(&x.local.conflicts).any(|d| y.local.provides.iter().any(|(id, _)| *id == d.id))
            || x.current.as_ref().zip(y.current.as_ref()).is_some_and(|(cx, cy)| cx.incompatible.contains(&cy.project))
    };
    says(a, b) || says(b, a)
}

fn known(r: &Report, mods: &[usize]) -> Vec<Issue> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for rule in rules() {
        for &i in mods.iter().filter(|&&i| rule.a.matches(&r.items[i])) {
            for &j in mods.iter().filter(|&&j| j != i && rule.b.matches(&r.items[j])) {
                let (a, b) = (&r.items[i], &r.items[j]);
                if declared(a, b) || !seen.insert((i.min(j), i.max(j))) {
                    continue;
                }
                let Some(text) = reason_text(&rule.reason, a.name(), b.name()) else { continue };
                let off = if rule.off_a { a } else { b };
                let fix = (t!("care-known-fix", name = off.name()), Fix::Toggle { kind: Kind::Mod, path: off.path.clone(), on: false });
                out.push(Issue { cause: Some(Cause::Pair("known", i, j, rule.reason.clone())), level: rule.level, text, fix: Some(fix), link: None, site: None, off: false });
            }
        }
    }
    out
}

// ---------- abandoned mods ----------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stale {
    Archived, // its authors archived the project on Modrinth
    Old(i64), // whole years without a change, and no version for the game checked
}

fn stale(it: &Item, today: i64) -> Option<Stale> {
    let p = it.project.as_ref()?;
    if it.kind != Kind::Mod || it.library {
        return None; // a library is kept for the mods that need it: those decide
    }
    if p.archived {
        return Some(Stale::Archived);
    }
    let days = today - crate::time::day_of(&p.updated)?;
    (days >= 365 && !p.has_game).then_some(Stale::Old(days / 365))
}

/// Words worth searching for, at most `n`: "Xaero's Minimap" -> "minimap", "Better Third Person" -> "third person".
fn keywords(title: &str, n: usize) -> String {
    const PLAIN: [&str; 24] = [
        "mod", "mods", "fabric", "forge", "neoforge", "quilt", "the", "and", "for", "of", "a", "an", "better", "more", "simple", "extra", "port",
        "api", "lib", "library", "reforged", "unofficial", "fix", "fixes",
    ];
    let words: Vec<String> = title
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .map(|w| w.to_lowercase())
        .filter(|w| w.chars().count() >= 3 && !w.ends_with("'s") && !PLAIN.contains(&w.as_str()) && !w.bytes().all(|b| b.is_ascii_digit()))
        .collect();
    words.into_iter().take(n).collect::<Vec<_>>().join(" ")
}

/// Mods like this one for this game, in its categories: by the words of its name; when that finds little, by the
/// last of them (usually what the mod is: "Minimap", "Lamps"), then by the longest word of its description.
/// Modrinth wants every word of a query to match, hence one word. One request, three at most. `skip`: projects installed already. Its own family is
/// left out (the same author, add-ons named after it): a replacement is wanted, not a companion.
fn similar(title: &str, about: &str, author: &str, categories: &[String], skip: &[String], p: &Profile) -> Result<Vec<net::modrinth::Hit>, String> {
    let cats: Vec<String> = categories.iter().filter(|c| *c != "library").map(|c| format!("categories:{c}")).collect();
    let mut facets = vec![vec!["project_type:mod".to_string()], vec![format!("versions:{}", p.mc)]];
    let loaders = net::modrinth::mod_loaders(p);
    if !loaders.is_empty() {
        facets.push(loaders.iter().map(|l| format!("categories:{l}")).collect());
    }
    if !cats.is_empty() {
        facets.push(cats);
    }
    let facets = json!(facets);
    let family: Vec<String> = [Some(title.to_string()), scan::series_of(title).map(|s| s.trim_end_matches("'s").to_string())]
        .into_iter()
        .flatten()
        .map(|n| n.to_lowercase())
        .filter(|n| n.chars().count() >= 3)
        .collect();
    let other = |h: &net::modrinth::Hit| {
        let t = h.title.to_lowercase();
        !skip.contains(&h.id) && !(h.author.eq_ignore_ascii_case(author) && !author.is_empty()) && !family.iter().any(|f| t.contains(f.as_str()))
    };
    let mut hits: Vec<net::modrinth::Hit> = Vec::new();
    let name = keywords(title, 3);
    let last = name.rsplit(' ').next().unwrap_or("").to_string();
    let longest = keywords(about, 8).split(' ').max_by_key(|w| w.chars().count()).unwrap_or("").to_string();
    let mut asked: Vec<String> = Vec::new();
    for words in [name.clone(), last, longest] {
        if hits.len() >= 3 || words.is_empty() || asked.contains(&words) {
            continue;
        }
        asked.push(words.clone());
        for h in net::modrinth::search_by(&words, &facets, "relevance", 20, 0)?.0 {
            if other(&h) && !hits.iter().any(|x| x.id == h.id) {
                hits.push(h);
            }
        }
    }
    hits.truncate(5);
    Ok(hits)
}

// ---------- pins ----------

/// A pinned file: by its mod id, its Modrinth project and its file name, whichever the file still has.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Pin {
    dir: String, // "mods", "resourcepacks"…
    id: String,
    project: String,
    file: String,
}

impl Pin {
    fn of(it: &Item) -> Pin {
        let id = if it.kind == Kind::Mod { it.local.id.clone() } else { String::new() };
        Pin { dir: it.kind.dir().into(), id, project: it.current.as_ref().map(|c| c.project.clone()).unwrap_or_default(), file: it.file.clone() }
    }

    /// The same pin, though `hold` may have given it fresher names since: by its project, its mod id or its file.
    fn same(&self, other: &Pin) -> bool {
        self.dir == other.dir
            && ((!self.project.is_empty() && self.project == other.project) || (!self.id.is_empty() && self.id == other.id) || self.file == other.file)
    }

    fn holds(&self, it: &Item) -> bool {
        self.dir == it.kind.dir()
            && ((!self.id.is_empty() && it.kind == Kind::Mod && self.id == it.local.id)
                || (!self.project.is_empty() && it.current.as_ref().is_some_and(|c| c.project == self.project))
                || self.file == it.file)
    }
}

/// The pins of one game, and the updates held back by them (file -> its newer version).
#[derive(Clone, Debug, Default)]
pub struct Pins {
    list: Vec<Pin>,
    pub held: HashMap<PathBuf, Remote>,
}

fn pins_path(root: &Path) -> PathBuf {
    prefs::home(root).join("pins.json")
}

fn load_pins(root: &Path) -> Vec<Pin> {
    scan::read_json(&pins_path(root)).unwrap_or_default()
}

fn save_pins(root: &Path, list: &[Pin]) {
    // Written next to it and then put in its place: a cut write must not lose every pin.
    let tmp = prefs::home(root).join(".pins.json.part");
    let _ = fs::create_dir_all(prefs::home(root));
    if fs::write(&tmp, serde_json::to_vec_pretty(list).unwrap_or_default()).is_ok() {
        let _ = fs::rename(&tmp, pins_path(root));
    }
}

/// Pins `it`, as a step of the batch that put it in (`changes::PIN_STEP`): «Вернуть» of that change takes the pin away
/// too. None: it was pinned already, and stays so whatever is undone. A queued rollback can finish after the versions
/// window or the whole app has closed: the pin is its own step then.
pub(crate) fn pin_step(root: &Path, it: &Item) -> Option<crate::game::changes::Undo> {
    let mut list = load_pins(root);
    if list.iter().any(|p| p.holds(it)) {
        return None;
    }
    let pin = Pin::of(it);
    list.push(pin.clone());
    save_pins(root, &list);
    Some(crate::game::changes::Undo { dir: crate::game::changes::PIN_STEP.into(), new: serde_json::to_string(&pin).ok(), ..Default::default() })
}

/// The undo of a pin step: a pin the batch put is taken away, one it took away comes back. `done` gets the reverse, so
/// the undo can be undone too.
pub(crate) fn pin_undo(root: &Path, s: &crate::game::changes::Undo, done: &mut Vec<crate::game::changes::Undo>) {
    let read = |t: &Option<String>| t.as_deref().and_then(|t| serde_json::from_str::<Pin>(t).ok());
    let step = |old: Option<String>, new: Option<String>| crate::game::changes::Undo { dir: crate::game::changes::PIN_STEP.into(), old, new, ..Default::default() };
    let mut list = load_pins(root);
    if let Some(pin) = read(&s.new) {
        let before = list.len();
        list.retain(|p| !p.same(&pin));
        if list.len() != before {
            save_pins(root, &list);
            done.push(step(s.new.clone(), None));
        }
    } else if let Some(pin) = read(&s.old)
        && !list.iter().any(|p| p.same(&pin))
    {
        list.push(pin);
        save_pins(root, &list);
        done.push(step(None, s.old.clone()));
    }
}

/// Reads this game's pins and takes the updates of pinned files out of the list (`Item::update`), so "Update all",
/// the badges and the counts leave them alone; the page still tells of them (`Pins::held`). Called by
/// `scan::full_scan`. A pinned mod updated by hand stays pinned: the pin follows its new file.
pub fn hold(root: &Path, r: &mut Report) {
    let saved = load_pins(root);
    let mut list = saved.clone();
    let mut held = HashMap::new();
    for it in r.items.iter_mut() {
        let Some(k) = list.iter().position(|p| p.holds(it)) else { continue };
        if let Some(u) = it.update.take() {
            held.insert(it.path.clone(), u);
        }
        if it.current.is_some() {
            list[k] = Pin::of(it); // known on Modrinth: the freshest names to know it by
        }
    }
    if list != saved {
        save_pins(root, &list);
    }
    r.pins = Pins { list, held };
}

pub fn pinned(r: &Report, it: &Item) -> bool {
    r.pins.list.iter().any(|p| p.holds(it))
}

/// An update of a pinned file: left out of "Исправить всё" (the problem's own button still does it).
pub fn held_back(r: &Report, f: &Fix) -> bool {
    let Fix::Update { old, .. } = f else { return false };
    !r.pins.list.is_empty() && r.items.iter().any(|it| &it.path == old && pinned(r, it))
}

/// In a list row: a pin when the file is pinned; blue, and the version in its tip, when an update is held back.
pub fn pin_mark(ui: &mut egui::Ui, r: &Report, it: &Item) {
    if r.pins.list.is_empty() || !pinned(r, it) {
        return;
    }
    let (color, tip) = match r.pins.held.get(&it.path) {
        Some(u) => (*BLUE, t!("care-pin-mark-held", version = format!("{}{}", u.version, tag(&u.channel)))),
        None => (ui.visuals().weak_text_color(), t!("care-pin-mark")),
    };
    icons::show(ui, Icon::Pin, 16.0, color).tip(tip);
}

/// On a mod's page, under its state: the pin switch (and a newer version it holds back), and the note about an
/// abandoned mod with similar ones. Returns what is to be done for it.
pub fn page_part(ui: &mut egui::Ui, care: &Care, r: &Report, it: &Item, fixes: &mut Vec<Fix>) -> Option<Ask> {
    let mut asked = None;
    if it.current.is_some() {
        let on = pinned(r, it);
        let color = if on { *BLUE } else { ui.visuals().weak_text_color() };
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Pin, 16.0, color);
            let words = t!("care-pin");
            ui.label(&words);
            if switch(ui, on, true, &words).tip(t!("care-pin-tip")).clicked() {
                asked = Some(Ask::Pin(it.path.clone(), !on));
            }
        });
        if on {
            match r.pins.held.get(&it.path) {
                Some(u) => {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t!("care-pin-held", version = format!("{}{}", u.version, tag(&u.channel)))).color(BLUE));
                        let b = ui.add(Button::new(t!("care-pin-update"))).tip(t!("care-pin-update-tip"));
                        if b.clicked() {
                            fixes.push(Fix::Update { kind: it.kind, old: it.path.clone(), new: u.clone() });
                        }
                    });
                }
                None => hint(ui, &t!("care-pin-on")),
            }
        }
    }
    let Some(s) = stale(it, today()).filter(|_| r.asked(it)) else { return asked };
    let text = match s {
        Stale::Archived => t!("care-archived", name = it.name()),
        Stale::Old(years) => t!("care-stale", name = it.name(), years = years, mc = &r.profile.mc),
    };
    ui.add_space(6.0);
    tinted(ui, BLUE, |ui| {
        ui.horizontal_top(|ui| {
            icons::show(ui, Icon::Clock, 18.0, BLUE);
            ui.add(egui::Label::new(text).wrap());
        });
        let (Some(c), Some(p)) = (&it.current, &it.project) else { return };
        ui.add_space(4.0);
        ui.label(RichText::new(t!("care-similar")).strong());
        match care.similar.get(&c.project) {
            None => {
                let (title, about, author, categories) = (p.title.clone(), p.description.clone(), p.author.clone(), p.categories.clone());
                asked = Some(Ask::Similar { project: c.project.clone(), title, about, author, categories });
                crate::ui::spinner(ui);
            }
            Some(None) => waiting(ui, &t!("care-similar-wait")),
            Some(Some(Err(e))) => {
                if crate::ui::failure(ui, &t!("care-similar-error", error = crate::net::say(e, "Modrinth")), e, true) {
                    let (title, about, author, categories) = (p.title.clone(), p.description.clone(), p.author.clone(), p.categories.clone());
                    asked = Some(Ask::Similar { project: c.project.clone(), title, about, author, categories });
                }
            }
            Some(Some(Ok(hits))) if hits.is_empty() => hint(ui, &t!("care-similar-none")),
            Some(Some(Ok(hits))) => {
                for h in hits {
                    ui.horizontal(|ui| {
                        icon(ui, &h.icon, &h.title, 28.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let link = ui.add(Button::new(RichText::new(&h.title).strong()).frame(false)).tip(t!("care-similar-tip"));
                            if link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                // Opens on its own page here (see `App::follow`), and «Назад» comes back.
                                ui.ctx().open_url(egui::OpenUrl::same_tab(format!("https://modrinth.com/project/{}", h.id)));
                            }
                            let about = h.description.trim();
                            let line = t!("care-similar-line", author = &h.author, count = count_ru(h.downloads), n = plural_of(h.downloads), about = about);
                            ui.add(egui::Label::new(RichText::new(line).small().weak()).truncate());
                        });
                    });
                }
            }
        }
    });
    asked
}

impl App {
    pub(crate) fn care_msg(&mut self, m: Msg) {
        match m {
            Msg::Plan(seq, plan) => {
                if matches!(self.care.drop, Some(Stage::Reading(s, _)) if s == seq) {
                    self.care.drop = Some(Stage::Ready(plan));
                }
            }
            Msg::Similar(era, project, found) => {
                if era == self.care.era {
                    self.care.similar.insert(project, Some(found));
                }
            }
        }
    }

    /// Each frame, after the page: the window about dropped files.
    pub(crate) fn care_ui(&mut self, ctx: &egui::Context) {
        self.care_sync();
        self.care_start();
        self.drop_window(ctx);
    }

    /// What a mod's page asked for: a pin set or let go, similar mods looked for.
    pub(crate) fn care_ask(&mut self, a: Ask) {
        self.care_sync();
        match a {
            Ask::Pin(path, on) => self.set_pin(&path, on),
            Ask::Similar { project, title, about, author, categories } => {
                // Asked already, unless it failed: then once more («Повторить»).
                if self.care.similar.get(&project).is_some_and(|s| !matches!(s, Some(Err(_)))) {
                    return;
                }
                self.care.similar.insert(project.clone(), None);
                let Some(r) = &self.report else { return };
                let (p, era) = (r.profile.clone(), self.care.era);
                let skip: Vec<String> = r.items.iter().filter_map(|it| it.current.as_ref().map(|c| c.project.clone())).collect();
                self.spawn(move || crate::Msg::Care(Msg::Similar(era, project, similar(&title, &about, &author, &categories, &skip, &p))));
            }
        }
    }

    /// Another game shown: its pins come with its report, and what was found for the one before goes.
    pub(crate) fn care_sync(&mut self) {
        if self.care.root != self.root {
            self.care = Care { root: self.root.clone(), era: self.care.era + 1, seq: self.care.seq, ..Default::default() };
        }
    }

    /// Pins a file or lets it go: saved at once, and shown at once (its update leaves the list, or comes back).
    fn set_pin(&mut self, path: &Path, on: bool) {
        let root = self.root.clone();
        let Some(r) = self.report.as_mut() else { return };
        let Some(i) = r.items.iter().position(|it| it.path == path) else { return };
        let mut list = load_pins(&root);
        list.retain(|p| !p.holds(&r.items[i]));
        if on {
            list.push(Pin::of(&r.items[i]));
        }
        save_pins(&root, &list);
        for it in r.items.iter_mut() {
            let holds = list.iter().any(|p| p.holds(it));
            if holds {
                if let Some(u) = it.update.take() {
                    r.pins.held.insert(it.path.clone(), u);
                }
            } else if let Some(u) = r.pins.held.remove(&it.path) {
                it.update = Some(u);
            }
        }
        r.pins.list = list;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(file: &str, id: &str, ver: &str) -> Item {
        crate::testkit::item(file, crate::testkit::fabric(id, ver))
    }

    /// The list inside the exe reads, every reason has its words, and no pair is there twice.
    #[test]
    fn known_list_reads() {
        let list = parse(KNOWN).unwrap();
        assert!(!list.is_empty());
        for r in &list {
            assert!(reason_text(&r.reason, "A", "B").is_some(), "no text for «{}»", r.reason);
        }
        let mut pairs = HashSet::new();
        for r in &list {
            let key = (r.a.id.clone().min(r.b.id.clone()), r.a.id.clone().max(r.b.id.clone()), r.a.rule.clone(), r.b.rule.clone());
            assert!(pairs.insert(key), "{r:?} is there twice");
        }
        assert!(parse("a | b | renderer | error").is_err());
        assert!(parse("a | b | renderer | bad | a").is_err());
        assert!(parse("pkg:x >=1 | b | renderer | error | a").is_err());
        assert!(parse("a,b | c | renderer | error | a").is_err());
    }

    #[test]
    fn known_pairs() {
        let rules = parse("pkg:net.optifine,notch.net.optifine | sodium | renderer | error | a\nold | new >=2 | replaced | warn | a").unwrap();
        let mut optifine = item("OptiFine.jar", "", "");
        optifine.local.loaders.clear();
        optifine.local.provides.clear();
        optifine.local.packages = vec!["net.optifine".into(), "net.optifine.shaders".into()];
        assert!(rules[0].a.matches(&optifine) && !rules[0].a.matches(&item("sodium.jar", "sodium", "0.6")));
        optifine.local.packages = vec!["notch.net.optifine".into(), "optifine".into()]; // OptiFine from 1.17.1 on
        assert!(rules[0].a.matches(&optifine));
        // A mod carrying a few OptiFine classes for compatibility is not OptiFine.
        let mut carrier = item("c.jar", "carrier", "1");
        carrier.local.packages = vec!["net.optifine".into()];
        assert!(!rules[0].a.matches(&carrier));
        assert!(rules[1].b.matches(&item("n.jar", "new", "2.1")) && !rules[1].b.matches(&item("n.jar", "new", "1.9")));
        assert!(!rules[1].b.matches(&item("n.jar", "new", "beta")), "an unreadable version is not a match");
        // From the list itself: Indium is a problem only next to Sodium 0.6 and newer (betas too).
        let indium = super::rules().iter().find(|r| r.a.id == "indium").unwrap();
        for (v, hit) in [("0.6.0+mc1.21.1", true), ("0.6.0-beta.2+mc1.21.1", true), ("0.8.12+mc1.21.1", true), ("0.5.11+mc1.21", false)] {
            assert_eq!(indium.b.matches(&item("s.jar", "sodium", v)), hit, "{v}");
        }
    }

    /// A pair from the list becomes a problem with a button that switches one of them off; a pair the mods
    /// declare themselves is left to the usual check.
    #[test]
    fn known_from_the_list() {
        let Some(rule) = rules().iter().find(|r| !r.a.pkg && !r.b.pkg && r.a.rule.is_empty() && r.b.rule.is_empty()) else { return };
        let mut r = Report { profile: crate::testkit::fabric_game(), items: vec![item("a.jar", &rule.a.id, "1.0"), item("b.jar", &rule.b.id, "1.0")], ..Default::default() };
        let found = known(&r, &[0, 1]);
        assert_eq!(found.len(), 1, "{found:?}");
        let off = if rule.off_a { "a.jar" } else { "b.jar" };
        assert!(matches!(&found[0].fix, Some((_, Fix::Toggle { path, on: false, .. })) if path.as_os_str() == off), "{found:?}");
        r.items[1].local.breaks.push(Dep { id: rule.a.id.clone(), any: vec![] });
        assert!(known(&r, &[0, 1]).is_empty());
    }

    #[test]
    fn abandoned_mods() {
        let today = crate::time::day_of("2026-11-14").unwrap();
        let with = |updated: &str, has_game: bool, archived: bool| {
            let mut it = item("a.jar", "a", "1");
            it.project = Some(crate::game::model::Project { updated: updated.into(), has_game, archived, ..Default::default() });
            it
        };
        assert_eq!(stale(&with("2025-11-01T00:00:00Z", false, false), today), Some(Stale::Old(1)));
        assert_eq!(stale(&with("2023-10-01T00:00:00Z", false, false), today), Some(Stale::Old(3)));
        assert_eq!(stale(&with("2023-10-01T00:00:00Z", true, false), today), None, "it has a version for this game");
        assert_eq!(stale(&with("2026-06-01T00:00:00Z", false, false), today), None, "changed this year");
        assert_eq!(stale(&with("2026-06-01T00:00:00Z", true, true), today), Some(Stale::Archived));
        let mut lib = with("2020-01-01T00:00:00Z", false, false);
        lib.library = true;
        assert_eq!(stale(&lib, today), None);
        assert_eq!(stale(&item("a.jar", "a", "1"), today), None, "not known to Modrinth");
        crate::i18n::set("ru");
        let text = |years: i64| t!("care-stale", name = "X", years = years, mc = "26.3");
        assert!(text(1).contains("больше года назад"), "{}", text(1));
        assert!(text(3).contains("больше 3 лет назад"), "{}", text(3));
        assert!(t!("care-stale-home", name = "X", years = 2, mc = "26.3").starts_with(&text(2)));
        assert_eq!(keywords("Xaero's Minimap", 3), "minimap");
        assert_eq!(keywords("Better Third Person (Fabric)", 3), "third person");
        assert_eq!(keywords("Sodium", 3), "sodium");
        assert_eq!(keywords("Warm lamps for cosy houses, and more.", 4), "warm lamps cosy houses");
    }

    /// A pin holds back the update; updated by hand (another file, the same mod id) the mod stays pinned, and the
    /// pin follows it; let go, the update is offered again.
    #[test]
    fn pins() {
        let root = crate::testkit::temp("care-pins");
        let new = Remote { project: "P".into(), version_id: "v3".into(), version: "3.0".into(), ..Default::default() };
        let mut it = item("mod-1.0.jar", "mod", "1.0");
        it.current = Some(Remote { project: "P".into(), version_id: "v1".into(), ..Default::default() });
        it.update = Some(new.clone());
        let other = Item { update: Some(new.clone()), ..item("other.jar", "other", "1.0") };
        let mut r = Report { items: vec![it.clone(), other], ..Default::default() };
        hold(&root, &mut r);
        assert!(r.items[0].update.is_some() && r.pins.held.is_empty());
        save_pins(&root, &[Pin::of(&it)]);
        hold(&root, &mut r);
        assert!(r.items[0].update.is_none() && r.items[1].update.is_some());
        assert_eq!(r.pins.held.get(Path::new("mod-1.0.jar")).map(|u| u.version.as_str()), Some("3.0"));
        assert!(pinned(&r, &r.items[0]) && !pinned(&r, &r.items[1]));
        let update = |file: &str| Fix::Update { kind: Kind::Mod, old: file.into(), new: Remote::default() };
        assert!(held_back(&r, &update("mod-1.0.jar")) && !held_back(&r, &update("other.jar")), "«Исправить всё» leaves the pinned one alone");
        // Updated by hand to 2.0: another file, another version on Modrinth, the same mod.
        let mut by_hand = item("mod-2.0.jar", "mod", "2.0");
        by_hand.current = Some(Remote { project: "P".into(), version_id: "v2".into(), ..Default::default() });
        by_hand.update = Some(new);
        let mut r = Report { items: vec![by_hand], ..Default::default() };
        hold(&root, &mut r);
        assert!(r.items[0].update.is_none() && pinned(&r, &r.items[0]));
        assert_eq!(load_pins(&root)[0].file, "mod-2.0.jar");
        // Let go, the way the page does it.
        r.pins.list = load_pins(&root);
        let mut list = load_pins(&root);
        list.retain(|p| !p.holds(&r.items[0]));
        save_pins(&root, &list);
        hold(&root, &mut r);
        assert!(r.pins.held.is_empty() && !pinned(&r, &r.items[0]));
        let _ = fs::remove_dir_all(&root);
    }

    /// Real Modrinth: mods like Xaero's Minimap for Fabric 1.21.1.
    #[test]
    #[ignore]
    fn similar_on_modrinth() {
        let p = Profile { mc: "1.21.1".into(), loader: "fabric".into(), ..Default::default() };
        let hits = similar("Xaero's Minimap", "Displays a minimap", "thexaero", &["adventure".into(), "utility".into()], &["1bokaNcj".into()], &p).unwrap();
        let found = hits.iter().map(|h| (&h.title, h.downloads)).collect::<Vec<_>>();
        assert!(!hits.is_empty() && hits.len() <= 5 && !hits.iter().any(|h| h.id == "1bokaNcj" || h.title.contains("Xaero") || h.author == "thexaero"), "{found:#?}");
    }
}
