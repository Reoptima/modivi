//! A mod's and a shader pack's own settings, changed right in the window: the same switches, sliders and choices
//! as on the mod's own settings screen (or on Iris's screen for a shader pack), in parts inside parts as there,
//! named in the mod's own words. Saving is an ordinary change (`Fix::Write`): the file as it was goes to the
//! backup, so the history can put it back. A broken file can be put back as it was, made anew by the mod, or
//! mended by hand as text.
//!
//! Here: what is shown and its state, the view itself and its bar. A mod's files are drawn in `file.rs`, a shader
//! pack in `shader.rs`, the look before saving in `check.rs`, every settings file in `all.rs`.

use crate::apply::Fix;
use crate::game::config::{self, Broken, Entry, Format, Hints, Val, Why, Words};
use crate::game::model::{Kind, Report};
use crate::game::shaders::{self, Pack};
use crate::matching::{Query, fold, query};
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::{App, Msg};
use eframe::egui::{self, Button, RichText, vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

mod all;
mod check;
mod file;
mod navigation;
#[cfg(test)]
mod regression;
mod conflict;
mod shader;

use all::all_view;

use shader::shader_view;

/// Whose settings are shown.
#[derive(Clone, Debug, PartialEq, Hash)]
pub enum Target {
    Mod { name: String, jar: Option<PathBuf>, files: Vec<PathBuf> },
    Shader { name: String, pack: PathBuf },
    All, // every settings file, by mod
}

/// The settings of a mod's jar or a shader pack, from a list row (rows cannot reach the App).
pub fn ask(ui: &egui::Ui, path: PathBuf) {
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("tune-ask"), Some(path)));
}

pub fn asked(ctx: &egui::Context) -> Option<PathBuf> {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Option<PathBuf>>(egui::Id::unique("tune-ask")).take())
}

/// What to open for a file of the game: a shader pack's settings, or a mod's files.
pub fn target_of(r: &Report, path: &Path) -> Option<Target> {
    let i = r.items.iter().position(|it| it.path == path)?;
    let it = &r.items[i];
    Some(match it.kind {
        Kind::Shader => Target::Shader { name: it.name().to_string(), pack: it.path.clone() },
        _ => Target::Mod { name: it.name().to_string(), jar: Some(it.path.clone()), files: r.configs.iter().filter(|c| c.owner == Some(i)).map(|c| c.path.clone()).collect() },
    })
}

/// Whether a file of the game has settings to show.
pub fn has(r: &Report, i: usize) -> bool {
    r.items[i].kind == Kind::Shader || r.configs.iter().any(|c| c.owner == Some(i))
}

/// The settings view: what it shows (read in the background) and where one is in it.
pub struct Tune {
    pub target: Target,
    nav: navigation::Nav,
    from: Option<Target>, // opened from the list of all: "Назад" goes there
    state: Option<Loaded>,
    filter: String,
    screen: Vec<String>, // a shader pack's parts opened, from the first
    raw: Option<usize>,  // the file shown as text
    leaving: bool,       // "Назад" with changes not saved: asking
    checking: Option<f64>, // the look at the changes before saving, opened at this time
    close_after: bool,     // saving on the way out: the view closes once saved
    at: Option<crate::own_server::Server>, // a server's files («Свой сервер»): saved there, with its backup
    // The setting picked in the search (Ctrl+K): its file and key. Its words may find a few more (English Sodium
    // Extra's "Show FPS" finds "Show FPS Extended" too): they are shown, to pick from, and this one is edged in green.
    pick: Option<(PathBuf, String)>,
}

/// Seconds before "Сохранить" can be pressed in the look at the changes: a slip of the hand is seen first.
const WAIT: f64 = 3.0;

/// A setting with another value than on disk, for the look before saving.
struct Change {
    file: usize,      // which of the mod's files (0 for a shader pack)
    key: Vec<String>, // empty: the file is changed as text, its values are the same
    name: String,     // the setting's name, or the file's for a change as text
    place: Option<String>, // the file, when several are changed
    was: Option<String>,   // None: a new setting (written in the text)
    now: Option<String>,   // None: taken out of the text
}

pub enum Loaded {
    Mod(Vec<File>, Words),
    Shader(Box<Shader>),
}

pub struct File {
    path: PathBuf,
    rel: String,
    format: Format,
    saved: String, // as on disk
    text: String,  // with the changes made here
    entries: Result<Vec<Entry>, Broken>,
    rows: Vec<Row>,
    tree: Node,
    about: Option<String>,             // what the file says of itself ("__comment")
    before: HashMap<Vec<String>, Val>, // the values as saved
    good: Option<String>,              // a broken file's last good text
    gone: bool,                        // not there (the mod writes it when the game starts)
    stale: bool,
    external: Option<Box<File>>,
    error: Option<String>,
    invalid: Option<(Vec<String>, String)>, // number still being typed
    bad_value: Option<usize>, // row outside the author's documented choices
    baseline: Vec<(Vec<String>, (usize, usize))>,
    rejected: bool,
    locked: bool,                      // not plain UTF-8: changing it would spoil its letters
    loose: bool,                       // a kind told by its text that did not read: only as text, and not checked
}

/// The view read again after a batch keeps the changes not saved yet: a batch of something else (an update still
/// downloading when the settings were opened) wiped them without a word. Where the batch saved them (the file is
/// now as they made it), the file as it is now is taken.
fn keep_edits(old: Option<Loaded>, new: Option<Loaded>) -> Option<Loaded> {
    match (old, new) {
        (Some(Loaded::Mod(old, _)), Some(Loaded::Mod(mut files, words))) => {
            // Keep the file under the cursor even when the sort order changes after a save.
            let order: HashMap<_, _> = old.iter().enumerate().map(|(k, f)| (f.path.clone(), k)).collect();
            files.sort_by_key(|f| order.get(&f.path).copied().unwrap_or(usize::MAX));
            for mut draft in old.into_iter().filter(File::dirty) {
                let Some(f) = files.iter_mut().find(|f| f.path == draft.path) else {
                    draft.gone = true;
                    draft.stale = true;
                    files.push(draft);
                    continue;
                };
                if f.readable() && draft.text == f.saved && draft.invalid.is_none() { continue; }
                draft.stale = !f.readable() || draft.saved != f.saved;
                draft.external = None;
                let fresh = std::mem::replace(f, draft);
                if f.stale { f.external = Some(Box::new(fresh)); }
            }
            Some(Loaded::Mod(files, words))
        }
        (Some(Loaded::Shader(mut old)), Some(Loaded::Shader(s))) if old.values != old.before => {
            if s.error.is_none() && old.values == s.before && old.pack == s.pack {
                return Some(Loaded::Shader(s));
            }
            old.external = (s.error.is_some() || old.saved != s.saved || old.missing != s.missing || old.pack != s.pack).then_some(s);
            Some(Loaded::Shader(old))
        }
        (old, None) => old,
        (_, new) => new,
    }
}

/// What a setting is called and what it does, worked out once (not each frame). The search (Ctrl+K) names the
/// settings by it too, so that what it finds the screen's search box finds as well.
pub(crate) struct Row {
    pub(crate) name: String,
    pub(crate) about: Option<String>,
    hints: Hints,
    translated: bool,
    described: bool,
    pub(crate) key: String,
    pub(crate) find: String, // its name, key and what it does made plain (`matching::fold`), for the search
}

/// A part of a file: its own settings, then the parts inside it.
#[derive(Default)]
struct Node {
    key: Vec<String>,
    title: String,
    rows: Vec<usize>,
    kids: Vec<Node>,
}

pub struct Shader {
    pack: Pack,
    error: Option<String>,
    missing: bool,
    external: Option<Box<Shader>>,
    file: PathBuf, // <pack>.txt
    saved: String,
    before: HashMap<String, String>,
    values: HashMap<String, String>,
}

/// Reads what the view shows. Off the window's thread: a jar's language files and a shader pack's sources
/// take a moment.
pub fn load(root: &Path, target: &Target) -> Option<Loaded> {
    let code = crate::i18n::game_code();
    match target {
        Target::Mod { jar, files, .. } => {
            let words = jar.as_deref().map(|j| Words::of_jar(j, code)).unwrap_or_default();
            let mut files: Vec<File> = files.iter().map(|p| read_file(root, p, &words)).collect();
            // A broken file first, then the ones with most settings; files of lists only go last.
            files.sort_by_key(|f| (f.entries.is_ok(), std::cmp::Reverse(f.count(&f.tree, &Query::new("")))));
            Some(Loaded::Mod(files, words))
        }
        Target::Shader { pack, .. } => {
            let file = shaders::settings_file(pack);
            let (pack_data, mut error) = match shaders::read(pack, code) {
                Ok(data) => (data, None),
                Err(e) => (Pack::default(), Some(read_error(&e))),
            };
            let (saved, missing) = match std::fs::read_to_string(&file) {
                Ok(text) => (text, false),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (String::new(), true),
                Err(e) => {
                    error = Some(if e.kind() == std::io::ErrorKind::InvalidData { t!("settings-locked") } else { read_error(&e) });
                    (String::new(), false)
                }
            };
            let before = pack_data.values(&shaders::chosen(&saved));
            Some(Loaded::Shader(Box::new(Shader { pack: pack_data, error, missing, external: None, file, saved, values: before.clone(), before })))
        }
        Target::All => None,
    }
}

fn read_error(e: &std::io::Error) -> String {
    t!("settings-unread", why = crate::fault::of_io(e).map_or_else(|| e.to_string(), crate::fault::say))
}

fn read_file(root: &Path, path: &Path, words: &Words) -> File {
    let read = std::fs::read(path);
    let gone = read.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
    let error = read.as_ref().err().filter(|_| !gone).map(read_error);
    let bytes = read.unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let rel = path.strip_prefix(root.join("config")).or_else(|_| path.strip_prefix(root)).unwrap_or(path).to_string_lossy().replace('\\', "/");
    let read = config::read(path, &text);
    let format = read.as_ref().map_or(Format::Lines, |r| r.0);
    // Read only as far as Modivi is sure of it: when it does not read, it is no broken file but one to change as text.
    let loose = !gone && read.as_ref().is_none_or(|(f, r)| !f.sure() && r.is_err());
    let mut f = File {
        path: path.to_path_buf(),
        rel,
        format,
        saved: text.clone(),
        text,
        entries: Ok(Vec::new()),
        rows: Vec::new(),
        tree: Node::default(),
        about: None,
        before: HashMap::new(),
        good: None,
        gone,
        stale: false,
        external: None,
        error,
        invalid: None,
        bad_value: None,
        baseline: Vec::new(),
        rejected: false,
        locked: std::str::from_utf8(&bytes).is_err(),
        loose,
    };
    f.reparse(words);
    f.before = f.values();
    f.baseline = f.entries.iter().flatten().map(|e| (e.path.clone(), e.span)).collect();
    if f.entries.is_err() {
        f.good = config::good_text(root, path);
    }
    f
}

impl File {
    fn readable(&self) -> bool {
        !self.gone && !self.locked && self.error.is_none()
    }

    fn valid(&self) -> bool {
        self.readable() && !self.stale && self.entries.is_ok() && self.invalid.is_none() && self.bad_value.is_none()
    }

    fn reparse(&mut self, words: &Words) {
        self.entries = if !self.readable() || self.loose { Ok(Vec::new()) } else { config::parse(self.format, &self.text) };
        self.rejected = false;
        self.bad_value = None;
        // Properties and plain lines carry no type. A text field must survive typing "1", "true" or a space.
        if matches!(self.format, Format::Properties | Format::Lines) && let Ok(entries) = &mut self.entries {
            for e in entries {
                if matches!(self.before.get(&e.path), Some(Val::Text(_))) {
                    if self.format == Format::Lines {
                        let rest = &self.text[e.span.1..];
                        e.span.1 += rest.len() - rest.trim_start_matches([' ', '\t']).len();
                    }
                    if self.format == Format::Lines || !matches!(e.val, Val::Text(_)) {
                        e.val = Val::Text(self.text[e.span.0..e.span.1].to_owned());
                    }
                }
            }
        }
        // The names stay while only values change; they are worked out again when settings come or go.
        if self.rows.is_empty() { self.tree = Node::default(); self.about = None; }
        if let Ok(es) = &self.entries
            && (es.len() != self.rows.len() || es.iter().zip(&self.rows).any(|(e, r)| e.path.join(".") != r.key))
        {
            self.rows = es.iter().map(|e| row(e, words)).collect();
            self.tree = tree(es, words);
            self.about = es.iter().find_map(|e| match (&e.val, &e.path[..]) {
                (Val::Text(t), [k]) if k.starts_with('_') && k.trim_start_matches('_').eq_ignore_ascii_case("comment") => Some(t.clone()),
                _ => None,
            });
        }
        if let Ok(es) = &self.entries {
            self.bad_value = es.iter().enumerate().position(|(i, e)| {
                self.before.get(&e.path).is_some_and(|old| old != &e.val && !fits_value(old, &e.val, &self.rows[i].hints))
            });
        }
    }

    fn values(&self) -> HashMap<Vec<String>, Val> {
        self.entries.iter().flatten().map(|e| (e.path.clone(), e.val.clone())).collect()
    }

    fn dirty(&self) -> bool {
        self.text != self.saved || self.invalid.is_some()
    }

    fn hit(&self, i: usize, q: &Query) -> bool {
        q.fits(&self.rows[i].find)
    }

    fn count(&self, n: &Node, q: &Query) -> usize {
        n.rows.iter().filter(|&&i| self.hit(i, q)).count() + n.kids.iter().map(|k| self.count(k, q)).sum::<usize>()
    }
}

pub(crate) fn fits_value(old: &Val, value: &Val, hints: &Hints) -> bool {
    match (old, value) {
        (Val::Num(a), Val::Num(b)) => {
            let Ok(n) = b.parse::<f64>() else { return false };
            n.is_finite() && a.contains(['.', 'e', 'E']) == b.contains(['.', 'e', 'E'])
                && hints.range.is_none_or(|(lo, hi)| (lo..=hi).contains(&n))
                && (hints.allowed.is_empty() || hints.allowed.contains(b))
        }
        (Val::Text(_), Val::Text(b)) => hints.allowed.is_empty() || hints.allowed.contains(b),
        (Val::Bool(_), Val::Bool(_)) => true,
        _ => false,
    }
}

pub(crate) fn row(e: &Entry, words: &Words) -> Row {
    let (name, about) = words.of(&e.path);
    // A mod's words with a gap for a value ("Processes %s particles") are not a name.
    let name = name.filter(|n| !n.contains('%'));
    let (translated, described) = (name.is_some(), about.is_some());
    let hints = config::hints(&e.note);
    let key = e.path.join(".");
    let name = name.unwrap_or_else(|| config::readable(e.path.last().map_or("", |s| s.as_str())));
    let about = about.or_else(|| (!hints.about.is_empty()).then(|| hints.about.clone()));
    // As the search (Ctrl+K) has them: a key's last part run together too ("showFoodValues", "showfoodvalues").
    let last = fold(key.rsplit('.').next().unwrap_or("")).replace(' ', "");
    let find = format!("{} {} {last} {}", fold(&name), fold(&key), fold(about.as_deref().unwrap_or("")));
    Row { name, about, hints, key, find, translated, described }
}

/// The parts of a file, as its keys nest them ("client.render.fog": the part "render" inside "client").
/// Keys that begin with "_" are the mod's own notes and marks ("__comment", "_firstLaunch"), not settings:
/// they are seen only in the file as text.
fn tree(es: &[Entry], words: &Words) -> Node {
    let mut top = Node::default();
    for (i, e) in es.iter().enumerate().filter(|(_, e)| !e.path.iter().any(|k| k.starts_with('_'))) {
        let mut node = &mut top;
        for k in 1..e.path.len() {
            let key = &e.path[..k];
            let at = match node.kids.iter().position(|n| n.key == key) {
                Some(at) => at,
                None => {
                    let title = words.of(key).0.unwrap_or_else(|| config::readable(&key[k - 1]));
                    node.kids.push(Node { key: key.to_vec(), title, ..Default::default() });
                    node.kids.len() - 1
                }
            };
            node = &mut node.kids[at];
        }
        node.rows.push(i);
    }
    top
}

impl Tune {
    fn new(target: Target, from: Option<Target>) -> Tune {
        Tune { nav: Default::default(), target, from, state: None, filter: String::new(), screen: Vec::new(), raw: None, leaving: false, checking: None, close_after: false, at: None, pick: None }
    }

    /// How many settings have another value than on disk.
    fn changes(&self) -> usize {
        match &self.state {
            Some(Loaded::Mod(files, _)) => files.iter().filter(|f| f.dirty()).map(|f| {
                let Ok(es) = &f.entries else { return 0 };
                let same = es.iter().filter(|e| f.before.get(&e.path) == Some(&e.val)).count();
                let added = es.iter().filter(|e| !f.before.contains_key(&e.path)).count();
                f.before.len().saturating_sub(same) + added
            }).sum(),
            Some(Loaded::Shader(s)) => s.values.iter().filter(|(k, v)| s.before.get(*k) != Some(*v)).count(),
            None => 0,
        }
    }

    fn dirty(&self) -> bool {
        match &self.state {
            Some(Loaded::Mod(files, _)) => files.iter().any(File::dirty),
            Some(Loaded::Shader(s)) => s.values != s.before,
            None => false,
        }
    }

    /// Nothing is written that would not read back.
    fn valid(&self) -> bool {
        match &self.state {
            Some(Loaded::Mod(files, _)) => files.iter().filter(|f| f.dirty()).all(File::valid),
            Some(Loaded::Shader(s)) => s.error.is_none() && s.external.is_none(),
            _ => true,
        }
    }

    /// Each file to write, saying what it changes («Что менял Modivi»: the mod and its settings, before and after).
    fn save(&self) -> Vec<Fix> {
        let list = self.list();
        match &self.state {
            Some(Loaded::Mod(files, _)) => files.iter().enumerate().filter(|(_, f)| f.dirty() && f.valid()).map(|(k, f)| Fix::edit(&f.path, &f.saved, f.text.clone()).saying(self.said(&list, k))).collect(),
            Some(Loaded::Shader(s)) if s.values != s.before && self.valid() => {
                let text = shaders::settings_text(&s.pack, &s.values, &s.saved);
                if s.missing {
                    vec![Fix::Write { path: s.file.clone(), text, before: None, mode: crate::apply::WriteMode::Create, said: self.said(&list, 0) }]
                } else {
                    vec![Fix::edit(&s.file, &s.saved, text).saying(self.said(&list, 0))]
                }
            }
            _ => Vec::new(),
        }
    }

    fn undo(&mut self) {
        match &mut self.state {
            Some(Loaded::Mod(files, words)) => {
                for f in files.iter_mut().filter(|f| f.dirty()) {
                    if let Some(fresh) = f.external.take() {
                        *f = *fresh;
                        continue;
                    }
                    f.invalid = None;
                    f.stale = false;
                    f.text = f.saved.clone();
                    f.reparse(words);
                }
            }
            Some(Loaded::Shader(s)) => {
                if let Some(fresh) = s.external.take() { *s = fresh; } else { s.values = s.before.clone(); }
            }
            None => {}
        }
    }
}

impl Tune {
    /// Whether the words find anything here (else the other keyboard layout is tried: `matching::query`).
    fn finds(&self, q: &Query, r: Option<&Report>, own: &[PathBuf]) -> bool {
        match (&self.state, &self.target) {
            (_, Target::All) => r.is_some_and(|r| {
                let named = |c: &crate::game::model::Config| q.fits(&fold(c.owner.map_or("", |i| r.items[i].name()))) || q.fits(&fold(&c.rel));
                r.configs.iter().any(named) || r.items.iter().any(|it| it.kind == Kind::Shader && q.fits(&fold(it.name()))) || own.iter().any(|p| q.fits(&fold(&all::file_name(p))))
            }),
            (Some(Loaded::Mod(files, _)), _) => files.iter().any(|f| (0..f.rows.len()).any(|i| f.hit(i, q))),
            (Some(Loaded::Shader(s)), _) => s.pack.on_screens().into_iter().any(|o| shader::hit(&s.pack, o, q)),
            (None, _) => true,
        }
    }

    /// "Назад" with changes not saved: save them (after the look at them), drop them, or stay. True to close.
    fn leave_window(&mut self, ctx: &egui::Context, can: bool, _now: f64) -> bool {
        let mut close = false;
        let closed = crate::ui::dialog(ctx, "tune-leave", 460.0, None, &t!("settings-leave"), |ui| {
            ui.add(egui::Label::new(t!("settings-leave.text")).wrap());
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if primary(ui, can, &t!("settings-save"), ACCENT).clicked() {
                    self.leaving = false;
                    self.nav.preflight = true;
                    self.close_after = true;
                }
                if ui.button(t!("settings-leave-drop")).clicked() {
                    close = true;
                }
                if ui.button(t!("settings-leave-stay")).clicked() {
                    self.leaving = false;
                }
            });
        });
        if closed {
            self.leaving = false;
        }
        if !close && !self.leaving && !self.close_after { self.cancel_intent(); }
        close
    }

    pub(crate) fn remember_search(&mut self, query: String) {
        self.nav.global = Some(query);
    }

    fn cancel_intent(&mut self) {
        self.close_after = false;
        if self.nav.next.is_some() { self.nav.global = None; }
        self.nav.next = None;
        self.nav.game = None;
        self.nav.quit = false;
        self.nav.returning = false;
        self.nav.offered = None;
    }
}

/// What is wrong in a broken file, in the window's words.
fn why(w: Why) -> String {
    match w {
        Why::Empty => t!("settings-why-empty"),
        Why::Cut => t!("settings-why-cut"),
        Why::Quote => t!("settings-why-quote"),
        Why::Comment => t!("settings-why-comment"),
        Why::Colon => t!("settings-why-colon"),
        Why::Comma => t!("settings-why-comma"),
        Why::Extra => t!("settings-why-extra"),
        Why::Odd => t!("settings-why-odd"),
    }
}

impl App {
    pub(crate) fn open_tune(&mut self, target: Target) {
        self.open_tune_in(None, target);
    }

    /// The same for a server's files (`at`), saved as changes in its folder. Not over settings changed and not saved
    /// (Ctrl+K to another setting): their question comes first (`tune_leave`).
    pub(crate) fn open_tune_in(&mut self, at: Option<crate::own_server::Server>, target: Target) {
        if let Some(t) = self.tune.as_mut().filter(|t| t.dirty()) {
            if at.is_none() && t.at.is_none() { t.nav.next = Some((target, String::new(), None)); }
            t.leaving = true;
            return;
        }
        self.tune = Some(Tune { at, ..Tune::new(target, None) });
        self.tune_reload();
    }

    /// A mod's settings with their search box already holding `find`: the search (Ctrl+K) points at one setting,
    /// `pick` (its file and key), edged in green and scrolled to among those `find` finds.
    pub(crate) fn open_tune_at(&mut self, target: Target, find: String, pick: Option<(PathBuf, String)>) {
        if let Some(t) = self.tune.as_mut().filter(|t| t.at.is_none() && t.target == target)
            && let Some(hit) = pick.as_ref()
        {
            t.leaving = false;
            t.jump(&self.ctx, hit.clone());
            return;
        }
        if let Some(t) = self.tune.as_mut().filter(|t| t.dirty()) {
            t.nav.next = Some((target, find, pick));
            t.leaving = true;
            return;
        }
        let from = self.tune.as_ref().filter(|t| t.at.is_none() && t.target == Target::All).map(|t| t.filter.clone());
        self.open_tune(target);
        self.ctx.data_mut(|d| d.remove::<bool>(picked_shown()));
        if let Some(t) = &mut self.tune {
            if let Some(filter) = from { t.from = Some(Target::All); t.nav.from_filter = filter; }
            (t.filter, t.pick) = (find, pick);
        }
    }

    /// A way out of the settings shown (the menu, Ctrl+K, the tour, another page): with changes not saved, the question
    /// «Сохранить изменения?» comes first, as on «Назад», and the page then shown is the one asked for; with none,
    /// they close. True while the changes hold the way: what was to open over the settings waits for another press.
    pub(crate) fn tune_leave(&mut self) -> bool {
        match &mut self.tune {
            Some(t) if t.dirty() => {
                t.from = None;
                t.leaving = true;
                true
            }
            _ => {
                self.tune = None;
                false
            }
        }
    }

    pub(crate) fn tune_loaded(&mut self, target: Target, loaded: Option<Loaded>) {
        if let Some(t) = self.tune.as_mut().filter(|t| t.target == target) {
            let first = t.state.is_none();
            t.state = keep_edits(t.state.take(), loaded);
            t.nav.reload = false;
            if first {
                if let Some(Loaded::Mod(files, _)) = &t.state
                    && let Some(i) = files.iter().position(|f| !t.nav.from_filter.is_empty() && Query::new(&t.nav.from_filter).fits(&fold(&f.rel))) {
                    t.nav.file = i;
                }
                t.locate();
            }
            // A changed baseline invalidates any review that is already on screen.
            if t.nav.preflight {
                t.nav.preflight = false;
                if t.valid() && t.dirty() {
                    t.checking = Some(self.ctx.input(|i| i.time));
                } else { t.cancel_intent(); }
            } else if t.checking.take().is_some() { t.cancel_intent(); }
            if t.nav.returning && t.dirty() { t.cancel_intent(); }
        }
    }

    pub(crate) fn tune_answer(&mut self, round: u64, target: Target, loaded: Option<Loaded>) {
        if self.tune.as_ref().is_some_and(|t| t.nav.round == round) { self.tune_loaded(target, loaded); }
    }

    pub(crate) fn tune_reload(&mut self) {
        let Some(t) = &mut self.tune else { return };
        if t.target == Target::All { return; }
        let root = t.at.as_ref().map_or_else(|| self.root.clone(), |s| s.root.clone());
        let target = t.target.clone();
        let round = crate::round();
        t.nav.round = round;
        t.nav.reload = true;
        t.nav.repair = None;
        t.nav.conflict = None;
        self.spawn(move || {
            let loaded = load(&root, &target);
            Msg::Tune(round, target, loaded)
        });
    }

    /// Only a confirmed batch and its fresh read may finish a deferred exit.
    pub(crate) fn tune_applied(&mut self, id: u64) {
        if self.queue.tasks.iter().any(|task| task.id == id && task.done.iter().any(|(fix, ok)| *ok && matches!(fix, Fix::Write { .. } | Fix::Restore(_)))) {
            self.forget_settings_index();
        }
        if let Some(t) = &mut self.tune && let Some(offered) = &t.nav.offered
            && let Some(task) = self.queue.tasks.iter().find(|task| task.id == id && task.fixes.iter().any(|f| offered.contains(f)))
        {
            t.nav.returning = offered.iter().all(|f| task.done.iter().any(|(done, ok)| *ok && done == f));
            if !t.nav.returning { t.cancel_intent(); }
        }
        self.tune_reload();
    }

    /// Settings changed and not saved.
    pub(crate) fn tune_unsaved(&self) -> bool {
        self.tune.as_ref().is_some_and(Tune::dirty)
    }

    pub(crate) fn tune_block_exit(&mut self) -> bool {
        if let Some(t) = self.tune.as_mut().filter(|t| t.dirty()) {
            if t.checking.is_none() && !t.nav.preflight && t.nav.offered.is_none() && !t.leaving
                && !t.nav.discard && t.nav.repair.is_none() && t.nav.conflict.is_none()
                && self.ask.open.is_none() && self.queue.close != crate::queue::Close::Asking
            {
                t.nav.quit = true;
                t.leaving = true;
            }
            return true;
        }
        false
    }

    pub(crate) fn tune_pick_game(&mut self, pick: (Option<usize>, usize)) -> bool {
        if let Some(t) = self.tune.as_mut().filter(|t| t.dirty()) {
            t.nav.game = Some(pick);
            t.leaving = true;
            return true;
        }
        false
    }

    pub(crate) fn tune_view(&mut self, ui: &mut egui::Ui, game_fixes: &mut Vec<Fix>) {
        let Some(mut tune) = self.tune.take() else { return };
        // What is saved goes where the files are: the game's batch, or one in the server's folder.
        let mut own = Vec::new();
        let fixes = if tune.at.is_some() { &mut own } else { game_fixes };
        // While a file is waiting to be written, a second edit would start from the same old contents.
        let pending = self.queue.waiting().flat_map(|task| &task.fixes).any(|fix| {
            let Fix::Write { path, .. } = fix else { return false };
            match &tune.state {
                Some(Loaded::Mod(files, _)) => files.iter().any(|f| &f.path == path),
                Some(Loaded::Shader(s)) => &s.file == path,
                _ => false,
            }
        });
        let enabled = !pending && !tune.nav.reload;
        if enabled && tune.nav.offered.is_some() && !tune.nav.returning && self.ask.open.is_none() && tune.at.is_none() {
            tune.cancel_intent();
        }
        // The game rewrites its own settings while it runs and as it closes: a save waiting in the queue till then would
        // write its old copy over theirs. Changed now, saved once the game is closed (as the keys). A server's own
        // running is asked about as its save goes (`own_held`).
        let held = tune.at.is_none() && self.play.running;
        if tune.nav.returning && !tune.nav.reload && !tune.dirty() { tune.leaving = false; }
        let mut close = tune.nav.returning && !tune.nav.reload && !tune.dirty();
        let (dirty, valid) = (tune.dirty(), tune.valid() && !held);
        let (mut save, mut undo, mut defaults) = (false, false, false);
        // First: a panel takes its room before the page is laid out.
        let reason = if held { Some(t!("common-close-game-first")) }
            else if pending { Some(t!("queue-in-queue")) }
            else if tune.nav.reload { Some(t!("settings-loading")) }
            else if !valid { Some(t!("settings-invalid")) } else { None };
        save_bar(ui, dirty, reason, tune.changes(), &mut save, &mut undo);
        let (title, about, mark) = match &tune.target {
            Target::Mod { name, .. } if tune.at.is_some() => (t!("settings-mod-title", name = name), t!("settings-server-about"), Icon::Sliders),
            Target::Mod { name, .. } => (t!("settings-mod-title", name = name), t!("settings-mod-about"), Icon::Sliders),
            Target::Shader { name, .. } => (t!("settings-shader-title", name = name), t!("settings-shader-about"), Icon::Sun),
            Target::All => match &tune.at {
                Some(s) => (t!("settings-mod-title", name = s.name()), t!("settings-server-all-about"), Icon::Sliders),
                None => (t!("settings-all-title"), t!("settings-all-about"), Icon::Sliders),
            },
        };
        let compact = ui.ctx().content_rect().height() < 650.0;
        let back = if compact {
            ui.horizontal(|ui| {
                let b = back_button(ui, &title);
                ui.add(egui::Label::new(RichText::new(&title).size(18.0).strong()).truncate()).tip(&title);
                b
            }).inner
        } else { sub_page_head(ui, mark, &title, &about) };
        let escape = ui.ctx().memory(|m| m.top_modal_layer().is_none()) && !ui.ctx().text_edit_focused()
            && !egui::Popup::is_any_open(ui.ctx()) && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if back || escape {
            if !tune.filter.is_empty() && tune.target != Target::All {
                tune.filter.clear();
            } else if tune.raw.is_some() && tune.valid() {
                tune.raw = None;
            } else if let Some(q) = tune.nav.global.take() {
                self.tune_search(&q);
            } else if !tune.nav.last_search.is_empty() {
                tune.filter = std::mem::take(&mut tune.nav.last_search);
            } else if tune.dirty() {
                tune.leaving = true;
            } else {
                close = true;
            }
        }
        let shader = matches!(tune.state, Some(Loaded::Shader(_)));
        let now = ui.input(|i| i.time);
        if save {
            tune.nav.preflight = true;
        }
        if undo && enabled { tune.nav.discard = true; }
        // The search, and for a shader pack its way back to the pack's own values beside it.
        let mut history = false;
        let mut show_all = false;
        let wide = ui.available_width() > 800.0;
        let mut search = false;
        ui.horizontal_wrapped(|ui| {
            let id = egui::Id::unique("tune-search");
            tune.nav.enter = ui.memory(|m| m.has_focus(id)) && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
            crate::ui::find_box::show(ui, &mut tune.filter, egui::Id::unique("tune-search"), &t!("settings-search"), 300.0);
            if tune.target != Target::All {
                let all = if wide { ui.button((icons::atom(Icon::Sliders, 16.0), t!("settings-all-title"))) }
                    else { icon_button(ui, Icon::Sliders).tip(t!("settings-all-title")) };
                name_for_reader(&all, || t!("settings-all-title"));
                show_all = all.clicked();
            }
            let clock = if wide { ui.button((icons::atom(Icon::Clock, 16.0), t!("history-title"))) }
                else { icon_button(ui, Icon::Clock).tip(t!("history-title")) };
            name_for_reader(&clock, || t!("history-title"));
            history = clock.clicked();
            if tune.at.is_none() && (wide || tune.target == Target::All) { search = ui.button((icons::atom(Icon::Search, 14.0), crate::ui::shortcut(egui::Modifiers::COMMAND, egui::Key::K))).clicked(); }
            if shader {
                let b = Button::new((icons::atom(Icon::Refresh, 15.0), t!("settings-defaults"))).min_size(vec2(0.0, 34.0));
                defaults = ui.add_enabled(enabled, b).tip(t!("settings-defaults.tip")).clicked();
            }
        });
        if search || (tune.nav.enter && tune.target == Target::All && tune.at.is_none()) { self.tune_search(&tune.filter); }
        if history { self.open_history_at(tune.at.clone()); }
        if show_all {
            if tune.dirty() { tune.nav.next = Some((Target::All, String::new(), None)); tune.leaving = true; }
            else { tune.from = Some(Target::All); close = true; }
        }
        if let (true, Some(Loaded::Shader(s))) = (defaults, &mut tune.state) {
            s.values = s.pack.values(&HashMap::new());
        }
        ui.add_space(6.0);
        if held || pending {
            hint(ui, &if held { t!("common-close-game-first") } else { t!("queue-in-queue") });
        }
        tune.problem_bar(ui);

        // A server's files are listed from its own last check, the game's from the game's.
        let report = if tune.at.is_some() { self.own.report() } else { self.report.as_ref() };
        let server_files: Vec<PathBuf> = tune.at.as_ref().map_or_else(Vec::new, |s| s.settings.clone());
        let q = query(&tune.filter, |q| tune.finds(q, report, &server_files));
        let mut open = None;
        let place = egui::Id::unique(("tune", tune.at.as_ref().map(|s| &s.root), &tune.target, &tune.screen));
        if matches!(tune.state, Some(Loaded::Mod(..))) {
            tune.editor(ui, place, &q, enabled);
        } else {
            page_scroll(ui, (place, q.words()), |ui| {
                match (&mut tune.state, &tune.target) {
                    (_, Target::All) => open = report.and_then(|r| all_view(ui, r, &server_files, &q)),
                    (Some(Loaded::Shader(s)), _) => {
                        let picked = tune.pick.as_ref().map(|(_, k)| k.as_str());
                        shader_view(ui, s, &mut tune.screen, &q, enabled, picked);
                    }
                    _ => { crate::ui::spinner(ui); ui.label(t!("settings-loading")); }
                }
            });
        }

        if tune.leaving {
            close |= tune.leave_window(ui.ctx(), enabled && valid, now);
        }
        if tune.checking.is_some() {
            tune.check_window(ui.ctx(), enabled && valid, now, fixes);
        }

        tune.questions(ui.ctx(), enabled && !held, fixes);
        if !own.is_empty() {
            self.request_at(tune.at.clone(), own);
        }
        if let Some(target) = open {
            let mut next = Tune { at: tune.at, ..Tune::new(target, Some(Target::All)) };
            next.nav.from_filter = tune.filter;
            self.tune = Some(next);
            self.tune_reload();
        } else if close {
            if let Some((target, find, pick)) = tune.nav.next.take() {
                if target == Target::All { self.open_tune_in(tune.at, target); }
                else { self.open_tune_at(target, find, pick); }
                if let Some(t) = &mut self.tune { t.nav.global = tune.nav.global; }
            } else if let Some(game) = tune.nav.game {
                self.pick_game(game);
            } else if tune.nav.quit {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            } else if let Some(from) = tune.from.take() {
                self.open_tune_in(tune.at, from);
                if let Some(t) = &mut self.tune { t.filter = tune.nav.from_filter; }
            }
        } else {
            let reload = (tune.nav.preflight || tune.nav.retry) && !tune.nav.reload;
            tune.nav.retry = false;
            self.tune = Some(tune);
            if reload { self.tune_reload(); }
        }
    }
}

/// The bar that slides up from below once something is changed: how much, and "save" or "undo". It stays at
/// hand however far down the list is scrolled.
fn save_bar(ui: &mut egui::Ui, dirty: bool, reason: Option<String>, n: usize, save: &mut bool, undo: &mut bool) {
    let t = ui.ctx().animate_bool_with_time(egui::Id::unique("tune-bar"), dirty, anim(0.22));
    if t <= 0.0 {
        // The number the bar takes when it is there: egui numbers the page's widgets after it, and a slider or a
        // field the first change brought the bar under would become another widget mid-drag or mid-word.
        ui.skip_ahead_auto_ids(1);
        return;
    }
    let frame = egui::Frame::new().inner_margin(egui::Margin { left: 0, right: 0, top: 8, bottom: 0 });
    egui::Panel::bottom("tune-bar").exact_size(74.0 * ease(t)).frame(frame).show_separator_line(false).show(ui, |ui| {
        ui.multiply_opacity(t);
        egui::Frame::new()
            .fill(ui.visuals().faint_bg_color)
            .stroke(egui::Stroke::new(1.0, ACCENT.gamma_multiply(0.6)))
            .corner_radius(14.0)
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // As high as its buttons: the words stand in their middle.
                egui::Sides::new().height(36.0).shrink_left().show(
                    ui,
                    |ui| {
                        icons::show(ui, Icon::Sliders, 20.0, GREEN);
                        let text = if n > 0 { t!("settings-changed", n = n) } else { t!("settings-changed-some") };
                        ui.add(egui::Label::new(RichText::new(text).strong()).truncate());
                    },
                    |ui| in_order(ui, |ui| {
                        *undo = ui.add(Button::new(t!("settings-undo")).min_size(vec2(0.0, 36.0))).tip(t!("settings-undo.tip")).clicked();
                        let b = green_button(Icon::Check, 16.0, t!("settings-save")).min_size(vec2(0.0, 36.0)).corner_radius(10.0);
                        let b = ui.add_enabled(reason.is_none(), b).tip(t!("settings-save.tip"));
                        // While the game is open: why it waits, also for a screen reader.
                        *save = b.clicked();
                        if let Some(why) = reason {
                            b.ctx.accesskit_node_builder(b.id, |n| n.set_description(why.clone()));
                            b.on_disabled_hover_text(why);
                        }
                    }),
                );
            });
    });
}

/// How lit a part of the page is under the pointer: 0..1, coming and going softly. Inside a `scope_builder`
/// that senses the pointer.
fn lit(ui: &egui::Ui) -> f32 {
    ui.ctx().animate_bool_with_time(ui.scope_id().with("lit"), ui.response().hovered(), anim(0.12))
}

/// A setting's row: lit softly under the pointer; while its value is changed and not saved, tinted green with a
/// green stripe on the left, drawn in. `salt` keeps each row's glow its own: rows side by side (in columns,
/// in one list) share the same scope, and a shared glow would flicker between them.
/// `picked`: the one the search (Ctrl+K) pointed at, edged in green, as a picked chip.
fn row_box(ui: &mut egui::Ui, salt: impl std::hash::Hash + std::fmt::Debug, changed: bool, picked: bool, margin: egui::Margin, add: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    ui.scope_builder(egui::UiBuilder::new().id_salt(salt).sense(egui::Sense::hover()), |ui| {
        let hot = lit(ui);
        let c = ui.ctx().animate_bool_with_time(ui.scope_id().with("changed"), changed, anim(0.25));
        let v = ui.visuals();
        let fill = mix(mix(v.faint_bg_color, v.widgets.hovered.weak_bg_fill, hot * 0.6), ACCENT, 0.12 * c);
        let edge = if picked { egui::Stroke::new(1.5, *GREEN) } else { egui::Stroke::NONE };
        let row = egui::Frame::new().fill(fill).stroke(edge).corner_radius(10.0).inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
        stripe(ui, row.response.rect, c);
        row.response
    })
    .inner
}

/// Whether the setting picked in the search has been scrolled to: once, so the list can then be scrolled away.
fn picked_shown() -> egui::Id {
    egui::Id::unique("tune-picked-shown")
}

/// The green stripe of a changed setting, `t` of the way in.
fn stripe(ui: &egui::Ui, rect: egui::Rect, t: f32) {
    if t > 0.0 {
        let h = (rect.height() - 16.0).max(4.0) * ease(t);
        let bar = egui::Rect::from_center_size(egui::pos2(rect.left() + 4.0, rect.center().y), vec2(3.0, h));
        ui.painter().rect_filled(bar, 2.0, ACCENT.gamma_multiply(t));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bar that comes up with the first change takes its room before the page: the page's widgets stay the same
    /// ones as it comes. Else a slider dragged, a number dragged or a field typed in when the first change brings the
    /// bar became another widget, and the drag or the typing stopped (egui numbers widgets by what is drawn before).
    #[test]
    fn the_bar_coming_up_keeps_the_page_widgets() {
        let ctx = egui::Context::default();
        let mut ids = Vec::new();
        for (k, dirty) in [false, true, true].into_iter().enumerate() {
            let input = egui::RawInput { time: Some(k as f64 * 0.1), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                let (mut save, mut undo) = (false, false);
                save_bar(ui, dirty, None, 1, &mut save, &mut undo);
                ids.push((ui.add(egui::Slider::new(&mut 1, 0..=4)).id, ui.add(egui::DragValue::new(&mut 1)).id));
            });
            out.textures_delta.clear();
        }
        assert_eq!(ids[0], ids[1], "the bar came up");
        assert_eq!(ids[1], ids[2]);
    }

    /// A mod's file as the view reads it: nested parts, names from the mod, a change, and a broken file with its
    /// good copy.
    /// Read again after a batch, the view keeps what was changed and not saved; after its own save, it takes the
    /// file as saved.
    #[test]
    fn a_text_setting_stays_text_while_typing() {
        let root = crate::testkit::game_folder("plain-setting");
        for file in ["server.properties", "mod.ini", "mod.cfg", "mod.txt"] {
            let path = root.join(file);
            std::fs::write(&path, "motd=Hello\n").unwrap();
            let words = Words::default();
            let mut f = read_file(&root, &path, &words);
            for value in ["1", "true", "one ", "one two"] {
                let v = Val::Text(value.into());
                let e = &f.entries.as_ref().unwrap()[0];
                f.text = config::edit(f.format, &f.text, e, &v).unwrap();
                f.reparse(&words);
                assert_eq!(f.entries.as_ref().unwrap()[0].val, v, "{file}");
                assert_eq!(f.text, format!("motd={value}\n"));
            }
        }
    }

    #[test]
    fn edits_survive_another_batch() {
        let root = crate::testkit::temp("tune-keep");
        std::fs::create_dir_all(root.join("config")).unwrap();
        let path = root.join("config/demo.toml");
        let (was, made) = ("size = 16\nfog = false\n", "size = 8\nfog = false\n");
        std::fs::write(&path, was).unwrap();
        let words = Words::default();
        let edited = || {
            let mut f = read_file(&root, &path, &words);
            f.text = f.text.replace("size = 16", "size = 8");
            f.reparse(&words);
            Some(Loaded::Mod(vec![f], Words::default()))
        };
        let again = || Some(Loaded::Mod(vec![read_file(&root, &path, &words)], Words::default()));
        let text = |l: &Option<Loaded>| match l {
            Some(Loaded::Mod(files, _)) => (files[0].text.clone(), files[0].dirty()),
            _ => panic!("a mod's files"),
        };
        assert_eq!(text(&keep_edits(edited(), again())), (made.to_string(), true), "kept");
        let before = edited();
        let waiting = edited();
        std::fs::write(&path, "size = 16\nfog = true\n").unwrap();
        let Some(Loaded::Mod(files, _)) = keep_edits(waiting, again()) else { panic!() };
        assert!(files[0].stale && files[0].dirty());
        std::fs::write(&path, made).unwrap(); // saved
        assert_eq!(text(&keep_edits(before, again())), (made.to_string(), false), "saved");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Changes not saved are not dropped by a way out other than «Назад»: a row of the side menu asks «Сохранить
    /// изменения?» first, and «Не сохранять» then shows the page asked for. While the game is open its settings are not
    /// saved (it rewrites them as it closes, and a save waiting till then wrote its old copy over theirs): «Сохранить»
    /// waits, and says why.
    #[test]
    fn changes_not_saved_are_asked_about() {
        use eframe::egui::accesskit::{Action, ActionRequest, Role, TreeId};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("tune-leave");
        std::fs::create_dir_all(root.join("config")).unwrap();
        let path = root.join("config/demo.toml");
        std::fs::write(&path, "size = 16\n").unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        let edited = || {
            let words = Words::default();
            let mut f = read_file(&root, &path, &words);
            f.text = f.text.replace("size = 16", "size = 8");
            f.reparse(&words);
            Some(Loaded::Mod(vec![f], words))
        };
        let target = Target::Mod { name: "Demo".into(), jar: None, files: vec![path.clone()] };
        app.tune = Some(Tune { state: edited(), ..Tune::new(target.clone(), None) });
        app.start_tour();
        let mut tour = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        tour.settle(&mut app);
        tour.draw_with(&mut app, vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        assert!(app.tour.is_none() && app.tune.as_ref().is_some_and(|t| t.dirty() && !t.leaving));
        let mut w = crate::testkit::Window::new(&ctx, 1707.0, 996.0);
        let t = w.settle(&mut app);
        let named = |t: &egui::accesskit::TreeUpdate, role: Role, name: &str| t.nodes.iter().find(|(_, n)| n.role() == role && n.label() == Some(name)).map(|(id, n)| (*id, n.clone()));
        let row = t.nodes.iter().find(|(_, n)| n.label().is_some_and(|l| l.starts_with(&t!("main-nav-build")))).map(|(id, _)| *id).expect("the menu's row");
        w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: row, data: None })]);
        let t = w.settle(&mut app);
        assert!(app.tune.as_ref().is_some_and(|t| t.leaving && t.dirty()), "kept, and asked about");
        let (drop, _) = named(&t, Role::Button, &t!("settings-leave-drop")).expect("«Не сохранять»");
        w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: drop, data: None })]);
        w.settle(&mut app);
        assert!(app.tune.is_none() && app.tab == app.lists.tab, "dropped as asked, and the list is shown");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "size = 16\n", "nothing written");

        // The game open: «Сохранить» waits for it to close, and says why.
        app.tune = Some(Tune { state: edited(), ..Tune::new(target, None) });
        app.play.running = true;
        let t = w.settle(&mut app);
        let (_, save) = named(&t, Role::Button, &t!("settings-save")).expect("«Сохранить»");
        assert!(save.is_disabled() && save.description() == Some(t!("common-close-game-first").as_str()), "{save:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_mods_file_in_parts() {
        let root = crate::testkit::temp("tune");
        std::fs::create_dir_all(root.join("config")).unwrap();
        let path = root.join("config/demo.toml");
        std::fs::write(&path, "top = true\n[client]\n#Range: 0 ~ 32\nsize = 16\n[client.render]\nfog = false\n").unwrap();
        let words = Words::from_map([("demo.options.fog.name".to_string(), "Туман".to_string())].into_iter().collect());
        let mut f = read_file(&root, &path, &words);
        assert_eq!(f.rel, "demo.toml");
        assert_eq!(f.tree.rows, [0]);
        assert_eq!(f.tree.kids[0].title, "Client");
        assert_eq!(f.tree.kids[0].kids[0].rows, [2]);
        assert_eq!(f.rows[2].name, "Туман");
        assert_eq!(f.rows[1].hints.range, Some((0.0, 32.0)));
        assert_eq!(f.count(&f.tree, &Query::new("туман")), 1);
        assert_eq!(f.count(&f.tree, &Query::new("тумн")), 1, "with a slip, as Ctrl+K finds");
        assert_eq!(f.count(&f.tree, &Query::new("render fog")), 1, "by the key");
        let es = f.entries.clone().unwrap();
        f.text = config::edit(f.format, &f.text, &es[1], &Val::Num("24".into())).unwrap();
        f.reparse(&words);
        assert!(f.dirty() && f.text.contains("size = 24"));
        assert_ne!(f.before.get(&es[1].path), Some(&f.entries.as_ref().unwrap()[1].val));

        config::check(&root); // keeps a good copy
        std::fs::write(&path, "top = tru\n").unwrap();
        let f = read_file(&root, &path, &words);
        assert_eq!(f.entries.as_ref().unwrap_err().line, 1);
        assert!(f.good.as_deref().is_some_and(|g| g.contains("size = 16")));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A `.jsonc` file (JSON with comments, as Resourceful Config writes) in the view: whose it is, a note over a setting,
    /// and a change that leaves every comment and trailing comma as it was.
    #[test]
    fn a_jsonc_file_in_the_view() {
        let root = crate::testkit::temp("tune-jsonc");
        std::fs::create_dir_all(root.join("config")).unwrap();
        let path = root.join("config/demo.jsonc");
        let text = "{\n  // Whether blocks break.\n  \"destroyBlocks\": true,\n  \"spawns\": {\n    /* Range: 0 ~ 8 */\n    \"most\": 4, // a day\n  },\n}\n";
        std::fs::write(&path, text).unwrap();
        let demo = crate::testkit::item("mods/demo.jar", crate::game::model::Local { id: "demo".into(), ..Default::default() });
        let config = crate::game::model::Config { path: path.clone(), rel: "demo.jsonc".into(), owner: Some(0), broken: None, good: None, before: None };
        let r = Report { items: vec![demo], configs: vec![config], ..Default::default() };
        assert!(matches!(target_of(&r, &r.items[0].path), Some(Target::Mod { files, .. }) if files == [path.clone()]));
        let words = Words::default();
        let mut f = read_file(&root, &path, &words);
        assert_eq!((f.format, f.loose), (Format::Json, false));
        assert_eq!(f.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Destroy blocks", "Most"]);
        assert_eq!(f.rows[0].about.as_deref(), Some("Whether blocks break."));
        let es = f.entries.clone().unwrap();
        f.text = config::edit(f.format, &f.text, &es[1], &Val::Num("6".into())).unwrap();
        f.reparse(&words);
        assert!(f.dirty() && f.entries.is_ok());
        assert_eq!(f.text, text.replace("4, // a day", "6, // a day"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// YAML files of mods in the settings view, as JSON and TOML are: rows by part, names from the mod's language
    /// file, a range from a comment, and the look before saving. Made-up files as mods write YAML: a far-land mod's
    /// client file, a web map's, a Bukkit-style one with what is left out.
    #[test]
    fn yaml_files_in_the_view() {
        let root = crate::testkit::temp("tune-yaml");
        std::fs::create_dir_all(root.join("config")).unwrap();
        // A far-land mod's client file.
        let vss = root.join("config/vss-client-config.yaml");
        std::fs::write(&vss, include_str!("../../../data/test/made-up-client.yaml")).unwrap();
        let f = read_file(&root, &vss, &Words::default());
        let es = f.entries.as_ref().unwrap();
        let key = |k: &str| es.iter().position(|e| e.path.join(".") == k);
        assert_eq!(es[key("lod.receive").unwrap()].val, Val::Bool(true));
        assert_eq!(es[key("lod.distance_chunks").unwrap()].val, Val::Num("0".into()));
        assert_eq!(es[key("compatibility.block_fallbacks.default").unwrap()].val, Val::Text("minecraft:stone".into()));
        assert!(key("cache.address_aliases").is_none() && key("compatibility.block_fallbacks.overrides").is_none(), "[] and {{}} are left out");
        assert!(f.tree.kids.iter().any(|k| k.title == "Lod") && f.tree.kids.iter().any(|k| k.title == "Far players"));
        assert!(f.rows[key("lod.receive").unwrap()].about.as_deref().is_some_and(|a| a.contains("Download far land from the server")), "the comment after it is its hint");

        // A web map's file: an address with colons, a range in a comment, a name from the mod's language file.
        let map = root.join("config/webmap/config.yml");
        std::fs::create_dir_all(map.parent().unwrap()).unwrap();
        let text = "settings:\n  # Web address the map is served on\n  web-address: http://localhost:8080\n  internal-webserver:\n    # Enable the built-in web server\n    enabled: true\n    port: 8080\n  zoom:\n    # Range: 0 ~ 8\n    default: 3\nworld-settings:\n  \"minecraft:the_nether\":\n    enabled: false\n";
        std::fs::write(&map, text).unwrap();
        let words = Words::from_map([("webmap.options.port.name".to_string(), "Порт".to_string())].into_iter().collect());
        let mut f = read_file(&root, &map, &words);
        let es = f.entries.clone().unwrap();
        let at = |k: &str| es.iter().position(|e| e.path.join(".") == k).unwrap_or_else(|| panic!("{k}: {:?}", es.iter().map(|e| e.path.join(".")).collect::<Vec<_>>()));
        assert_eq!(es[at("settings.web-address")].val, Val::Text("http://localhost:8080".into()));
        assert_eq!(f.rows[at("settings.internal-webserver.port")].name, "Порт");
        assert_eq!(f.rows[at("settings.zoom.default")].hints.range, Some((0.0, 8.0)));
        assert_eq!(es[at("world-settings.minecraft:the_nether.enabled")].val, Val::Bool(false));
        assert_eq!(f.count(&f.tree, &Query::new("порт")), 1);
        // A change, and the look before saving: was and becomes, the rest of the file as it was.
        f.text = config::edit(f.format, &f.text, &es[at("settings.internal-webserver.port")], &Val::Num("8081".into())).unwrap();
        f.reparse(&words);
        assert_eq!(f.text, text.replace("port: 8080", "port: 8081"));
        let mut tune = Tune::new(Target::All, None);
        tune.state = Some(Loaded::Mod(vec![f], words));
        let list = tune.list();
        assert_eq!((list.len(), list[0].name.as_str(), list[0].was.as_deref(), list[0].now.as_deref()), (1, "Порт", Some("8080"), Some("8081")));

        // A Bukkit-style file: what YAML 1.1 reads otherwise and anchors are left out, the rest is there.
        let old = root.join("config/oldstyle.yml");
        std::fs::write(&old, "debug: no\nlimits: &lim\n  max: 5\ncopy: *lim\nmessages:\n  join: 'Hello, {player}!'\n  motd: |\n    line one\n    line two\nradius: 64\n").unwrap();
        let f = read_file(&root, &old, &Words::default());
        let keys: Vec<String> = f.entries.as_ref().unwrap().iter().map(|e| e.path.join(".")).collect();
        assert_eq!(keys, ["messages.join", "radius"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Files of the kinds told by their text in the view: a map mod's `.cfg` with rows and a change; an FTB file that
    /// does not read, shown only as text and never as broken; one that read, broken by hand, not saved.
    #[test]
    fn files_told_by_their_text_in_the_view() {
        let root = crate::testkit::temp("tune-told");
        std::fs::create_dir_all(root.join("config/somemap")).unwrap();
        let map = root.join("config/somemap/client.cfg");
        std::fs::write(&map, include_str!("../../../data/test/made-up-map.cfg")).unwrap();
        let words = Words::default();
        let mut f = read_file(&root, &map, &words);
        assert_eq!((f.format, f.loose), (Format::Lines, false));
        assert_eq!(f.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Profile name", "Show map", "Map zoom", "Frame color", "Teleport format"]);
        let es = f.entries.clone().unwrap();
        f.text = config::edit(f.format, &f.text, &es[1], &Val::Bool(false)).unwrap();
        f.reparse(&words);
        assert!(f.dirty() && f.text.contains("show_map = false"));
        // A hand-made mistake in a file that read: it is told, and saving waits.
        f.text = f.text.replace("show_map = false", "show_map");
        f.reparse(&words);
        assert!(f.entries.is_err(), "a line without a value");

        let gates = root.join("config/gates.snbt");
        std::fs::write(&gates, "# Default: 1\n{\n\ta: \n}\n").unwrap();
        let mut f = read_file(&root, &gates, &words);
        assert_eq!((f.format, f.loose, f.entries.as_ref().map(Vec::len)), (Format::Snbt, true, Ok(0)), "not read, not broken");
        assert!(f.good.is_none());
        f.text.push_str("anything\n");
        f.reparse(&words);
        assert!(f.entries.is_ok(), "its text is not checked");
        let _ = std::fs::remove_dir_all(&root);
    }
}
