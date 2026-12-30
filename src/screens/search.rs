//! Ctrl+K: one search over the pages, the mods, their settings and what Modivi can do. Owner: the «Поиск Ctrl+K» session.
//!
//! The window opens over the page (Ctrl+K, or the magnifier at the top of the side menu). As one types it finds:
//! - the pages of Modivi and what it can do, by their names and by other words for them, in the window's language
//!   and in English;
//! - the files installed (mods, resource packs, shaders, datapacks), by name, id and author;
//! - single settings of the mods (`config/`), by their names and what they do, as the mod's settings screen shows
//!   them;
//! - and last, the same words on Modrinth.
//!
//! The matching is our own: every word typed must be there, in any order — whole, as the beginning of a word, inside
//! a longer one, or with a slip (a letter wrong, missing, extra, or two swapped). Words typed with the other keyboard
//! layout on ("ыщвшгь" for "sodium") are understood too.
//!
//! What is searched is made off the window's thread when the window first opens, and made again only when the files
//! or the language change. The mods' settings cost most (each mod's language files are read): they are read only once
//! something is typed, and a mod's are read again only when its files change.

use crate::game::config::{self, Val, Words};
use crate::matching::{self, Query, dense, fold, other_layout, squash};
use crate::ui::suggest::{self, Offer, Suggest};
use crate::ui::find_box::{self, lit};
use crate::ui::icons::{self, Icon};
use crate::game::options::Screen;
use crate::game::model::{Item, Kind, Report};
use crate::screens::settings::Target;
use crate::screens::setup::Part;
use crate::ui::*;
use crate::{App, Tab};
use crate::screens::lists::Show;
use eframe::egui::{self, Align2, Color32, FontId, Key, Modifiers, Rect, Sense, vec2};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

// ---------- what can be found ----------

/// A page of Modivi, or something it does, that the search takes one to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Place {
    Home,
    Mods,
    Updates,
    Off,
    Packs,
    Shaders,
    Datapacks,
    Catalog,
    Crashes,
    More,
    Upgrade,
    Speed,
    Keys,
    Server,
    Share,
    Take,
    World,
    History,
    Cleaning,
    Access,
    Settings,
    Memory,
    Language,
    Update,
    Playful,
    Festive,
    Card,
    Parts,
    Ai,
    Wait,
    Folder,
    Tune,
    Help,
    Tour,
    Play,
    Check,
    Quiz,
    OwnServer,
    Tips,
    News,
    Support,
    Game,
}

/// Where a place is in the window. Said under its name, so next time it is found without the search.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot {
    Menu,
    Home,
    Build,
    More,
    Settings,
    Share,
    Catalog,
}

/// Shown before anything is typed: what is looked for most.
const FIRST: [Place; 9] = [Place::Home, Place::Mods, Place::Catalog, Place::Speed, Place::Keys, Place::Server, Place::Share, Place::History, Place::Settings];

/// Each place: its icon, where it is in the window (said under its name), its name and other words people may look
/// for it by. The words are made when asked for, in the language `t!` speaks on that thread (see
/// `i18n::in_english`).
type Named = (Place, Icon, Spot, fn() -> String, fn() -> String);
const PLACES: [Named; 42] = [
    (Place::Home, Icon::Home, Spot::Menu, || t!("search-go-home"), || t!("search-go-home.words")),
    (Place::Mods, Icon::Cube, Spot::Build, || t!("search-go-mods"), || t!("search-go-mods.words")),
    (Place::Updates, Icon::Up, Spot::Build, || t!("search-go-updates"), || t!("search-go-updates.words")),
    (Place::Off, Icon::Power, Spot::Build, || t!("search-go-off"), || t!("search-go-off.words")),
    (Place::Packs, Icon::Picture, Spot::Build, || t!("search-go-packs"), || t!("search-go-packs.words")),
    (Place::Shaders, Icon::Sun, Spot::Build, || t!("search-go-shaders"), || t!("search-go-shaders.words")),
    (Place::Datapacks, Icon::Map, Spot::Build, || t!("search-go-datapacks"), || t!("search-go-datapacks.words")),
    (Place::Catalog, Icon::Search, Spot::Menu, || t!("search-go-catalog"), || t!("search-go-catalog.words")),
    (Place::Crashes, Icon::Bolt, Spot::Menu, || t!("search-go-crashes"), || t!("search-go-crashes.words")),
    (Place::More, Icon::Dots, Spot::Menu, || t!("search-go-more"), || t!("search-go-more.words")),
    (Place::Upgrade, Icon::Up, Spot::More, || t!("search-go-upgrade"), || t!("search-go-upgrade.words")),
    (Place::Speed, Icon::Gauge, Spot::More, || t!("search-go-speed"), || t!("search-go-speed.words")),
    (Place::Keys, Icon::Keyboard, Spot::More, || t!("search-go-keys"), || t!("search-go-keys.words")),
    (Place::Server, Icon::Friends, Spot::More, || t!("search-go-server"), || t!("search-go-server.words")),
    (Place::Share, Icon::Share, Spot::Share, || t!("search-go-share"), || t!("search-go-share.words")),
    (Place::Take, Icon::Down, Spot::Share, || t!("search-go-take"), || t!("search-go-take.words")),
    (Place::World, Icon::Map, Spot::Share, || t!("search-go-world"), || t!("search-go-world.words")),
    (Place::History, Icon::Clock, Spot::More, || t!("search-go-history"), || t!("search-go-history.words")),
    (Place::Cleaning, Icon::Disk, Spot::More, || t!("search-go-cleaning"), || t!("search-go-cleaning.words")),
    (Place::Access, Icon::Access, Spot::More, || t!("search-go-access"), || t!("search-go-access.words")),
    (Place::Settings, Icon::Gear, Spot::Settings, || t!("search-go-settings"), || t!("search-go-settings.words")),
    (Place::Memory, Icon::Chip, Spot::Settings, || t!("search-go-memory"), || t!("search-go-memory.words")),
    (Place::Language, Icon::Globe, Spot::Settings, || t!("search-go-language"), || t!("search-go-language.words")),
    (Place::Update, Icon::Down, Spot::Settings, || t!("search-go-update"), || t!("search-go-update.words")),
    (Place::Playful, Icon::Motion, Spot::Settings, || t!("search-go-playful"), || t!("search-go-playful.words")),
    (Place::Festive, Icon::Contrast, Spot::Settings, || t!("search-go-festive"), || t!("search-go-festive.words")),
    (Place::Card, Icon::Card, Spot::Settings, || t!("search-go-card"), || t!("search-go-card.words")),
    (Place::Parts, Icon::Down, Spot::Settings, || t!("search-go-parts"), || t!("search-go-parts.words")),
    (Place::Ai, Icon::Spark, Spot::Settings, || t!("search-go-ai"), || t!("search-go-ai.words")),
    (Place::Wait, Icon::Trash, Spot::Settings, || t!("search-go-wait"), || t!("search-go-wait.words")),
    (Place::Folder, Icon::Folder, Spot::More, || t!("search-go-folder"), || t!("search-go-folder.words")),
    (Place::Tune, Icon::Sliders, Spot::More, || t!("search-go-tune"), || t!("search-go-tune.words")),
    (Place::Help, Icon::Help, Spot::More, || t!("search-go-news"), || format!("{} {} {}", t!("tour-tools"), t!("tour-terms"), t!("tour-practice"))),
    (Place::Tour, Icon::Help, Spot::More, || t!("search-go-tour"), || t!("search-go-tour.words")),
    (Place::Play, Icon::Play, Spot::Menu, || t!("search-go-play"), || t!("search-go-play.words")),
    (Place::Check, Icon::Refresh, Spot::Home, || t!("search-go-check"), || t!("search-go-check.words")),
    (Place::Quiz, Icon::Choose, Spot::Catalog, || t!("search-go-quiz"), || t!("search-go-quiz.words")),
    (Place::OwnServer, Icon::Server, Spot::More, || t!("search-go-own-server"), || t!("search-go-own-server.words")),
    (Place::Tips, Icon::Dots, Spot::More, || t!("search-go-tips"), || t!("search-go-tips.words")),
    (Place::News, Icon::Picture, Spot::More, || t!("update-news-title"), || t!("search-go-news.words")),
    (Place::Support, Icon::Heart, Spot::More, || t!("search-go-support"), || t!("search-go-support.words")),
    (Place::Game, Icon::Home, Spot::Home, || t!("search-go-game"), || t!("search-go-game.words")),
];

// In the order of `Place`, so a place is its own index; `Game` is the last one (see the test `places_in_order`).
const _: () = assert!(PLACES.len() == Place::Game as usize + 1);

impl Place {
    fn named(self) -> &'static Named {
        &PLACES[self as usize]
    }

    fn icon(self) -> Icon {
        self.named().1
    }

    fn spot(self) -> Spot {
        self.named().2
    }
}

impl Spot {
    fn text(self) -> String {
        match self {
            Spot::Menu => t!("search-spot-menu"),
            Spot::Home => t!("main-nav-home"),
            Spot::Build => t!("main-nav-build"),
            Spot::More => t!("main-nav-more"),
            Spot::Settings => t!("search-spot-settings"),
            Spot::Share => t!("search-spot-share"),
            Spot::Catalog => t!("main-nav-catalog"),
        }
    }
}

/// The places with their names and other words for them.
fn named() -> Vec<(Place, String, String)> {
    PLACES.iter().map(|&(place, _, _, title, words)| (place, title(), words())).collect()
}

/// What the search looks through, besides the mods' settings: the places, and the files installed.
pub struct Index {
    sig: (u64, &'static str), // what it was made from: the report and the window's language
    places: Vec<Entry>,
    items: Vec<Entry>,
}

/// Something to find, with its words made ready for matching (`fold`), each with how much a match there counts.
struct Entry {
    go: Go,
    title: String,
    sub: String,
    fields: Vec<(f32, String)>,
}

#[derive(Clone)]
enum Go {
    Place(Place),
    Item(usize, PathBuf), // a file of the report, by its place there and its path (checked before it is opened)
}

/// What the index needs of an installed file, taken from the report on the window's thread.
struct Raw {
    i: usize,
    path: PathBuf,
    name: String,
    id: String,
    by: String, // the author, or the world a datapack lives in
    file: String,
}

fn raws(r: &Report) -> Vec<Raw> {
    r.items
        .iter()
        .enumerate()
        .map(|(i, it)| Raw { i, path: it.path.clone(), name: it.name().to_string(), id: it.local.id.clone(), by: if it.kind == Kind::Datapack { it.world.clone() } else { author(it) }, file: it.file.clone() })
        .collect()
}

fn author(it: &Item) -> String {
    it.project.as_ref().map(|p| p.author.clone()).filter(|a| !a.is_empty()).or_else(|| it.local.authors.first().cloned()).unwrap_or_default()
}

/// Made off the window's thread: the places in the window's language and in English, and the files.
fn make_index(sig: (u64, &'static str), raws: Vec<Raw>) -> Index {
    let english = (sig.1 != "en").then(|| crate::i18n::in_english(named));
    let places = named()
        .into_iter()
        .enumerate()
        .map(|(k, (place, title, words))| {
            let mut fields = vec![(1.0, fold(&title)), (0.8, fold(&words))];
            if let Some((_, title, words)) = english.as_ref().and_then(|e| e.get(k)) {
                fields.push((0.95, fold(title)));
                fields.push((0.75, fold(words)));
            }
            let mut sub = place.spot().text();
            if place == Place::Update {
                // The version itself is what is asked for by «версия», and it is found by its number too.
                fields.push((0.7, fold(crate::net::update::CURRENT)));
                sub = format!("{sub} · {}", crate::net::update::CURRENT);
            }
            Entry { go: Go::Place(place), sub, title, fields }
        })
        .collect();
    let items = raws
        .into_iter()
        .map(|r| {
            let name = fold(&r.name);
            let mut fields = vec![(1.0, name.clone())];
            if name.contains(' ') {
                fields.push((0.95, name.replace(' ', ""))); // "sodiumextra" finds "Sodium Extra"
            }
            if !r.id.is_empty() {
                let id = fold(&r.id);
                if id.contains(' ') {
                    fields.push((0.9, id.replace(' ', "")));
                }
                fields.push((0.9, id));
            }
            if !r.by.is_empty() {
                fields.push((0.6, fold(&r.by)));
            }
            let stem = r.file.trim_end_matches(".disabled").trim_end_matches(".jar").trim_end_matches(".zip");
            fields.push((0.5, fold(stem)));
            let sub = [r.id.as_str(), r.by.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
            Entry { go: Go::Item(r.i, r.path), title: r.name, sub, fields }
        })
        .collect();
    Index { sig, places, items }
}

/// What the report holds that the index is made from: when this changes, the index is made again.
fn report_sig(r: Option<&Report>) -> u64 {
    let mut h = DefaultHasher::new();
    if let Some(r) = r {
        r.profile.id.hash(&mut h);
        for it in &r.items {
            (&it.path, it.enabled, it.local.size, it.local.mtime, it.name()).hash(&mut h);
        }
        for c in &r.configs {
            (&c.path, c.owner).hash(&mut h);
        }
    }
    h.finish()
}

// ---------- the mods' settings ----------

/// One mod's settings as its settings screen names them, or those of one settings file no mod owns.
pub struct Tuned {
    stamp: u64,              // its files and its jar as they were read, and the language
    owner: Option<PathBuf>,  // the mod's file
    name: String,            // the mod's name, or the file's path from `config/`
    fold: String,            // the name made ready for matching
    files: Vec<(PathBuf, String)>, // the settings files: the path, and the path from `config/`
    paths: Vec<String>,      // folded just once per file, not once per value
    text: String,            // the words of all its settings, one after another (see `Setting`)
    rows: Vec<Setting>,
}

/// One setting, in 16 bytes: its words are in `Tuned::text` from `at`, one part after another — its name; the words
/// matched (name | key | what it does); its key; its value as text. One text for all of a mod's settings: thousands of small strings would cost
/// thousands of allocations more.
struct Setting {
    at: u32,
    len: [u16; 4],
    file: u16,
    value: Short,
}

/// A setting's value, short, for the right side of its row. `Text`: the value is the setting's fourth part.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Short {
    On,
    Off,
    Text,
}

impl Tuned {
    /// Part `k` of a setting's words (see `Setting`).
    fn part(&self, s: &Setting, k: usize) -> &str {
        let at = s.at as usize + s.len[..k].iter().map(|&l| l as usize).sum::<usize>();
        self.text.get(at..at + s.len[k] as usize).unwrap_or("")
    }

    fn name(&self, s: &Setting) -> &str {
        self.part(s, 0)
    }

    /// What the settings screen's search box gets to show just this setting: its name, when that finds it alone (the
    /// box finds as this search does, by the same words); else its key. Worked out for the one clicked: for every
    /// setting of every mod it would take long.
    fn find(&self, s: &Setting) -> &str {
        let q = Query::new(self.name(s));
        let alone = self.rows.iter().filter(|o| q.fits(&self.part(o, 1).replace('|', " "))).take(2).count() == 1;
        if alone { self.name(s) } else { self.part(s, 2) }
    }
}

/// At most `max` bytes of `s`, cut between letters.
fn cut(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// A mod's settings to read, taken from the report on the window's thread.
struct Want {
    owner: Option<PathBuf>,
    name: String,
    jar: Option<PathBuf>, // whose language files name the settings
    files: Vec<(PathBuf, String)>,
}

/// The settings files grouped by the mod they belong to, as the settings screen groups them. Broken files are left
/// out: they have no settings to find (the main page tells about them).
fn wants(r: &Report) -> Vec<Want> {
    let mut by_owner: HashMap<usize, usize> = HashMap::new();
    let mut out: Vec<Want> = Vec::new();
    for c in r.configs.iter().filter(|c| c.broken.is_none()) {
        match c.owner.and_then(|i| r.items.get(i).map(|it| (i, it))) {
            Some((i, it)) => {
                let k = *by_owner.entry(i).or_insert_with(|| {
                    let jar = (it.kind != Kind::Shader).then(|| it.path.clone());
                    out.push(Want { owner: Some(it.path.clone()), name: it.name().to_string(), jar, files: Vec::new() });
                    out.len() - 1
                });
                out[k].files.push((c.path.clone(), c.rel.clone()));
            }
            None => out.push(Want { owner: None, name: c.rel.clone(), jar: None, files: vec![(c.path.clone(), c.rel.clone())] }),
        }
    }
    for item in r.items.iter().filter(|i| i.kind == Kind::Shader) {
        let file = crate::game::shaders::settings_file(&item.path);
        let rel = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
        out.push(Want { owner: Some(item.path.clone()), jar: None, name: item.name().into(), files: vec![(file, rel)] });
    }
    out
}

/// A file's size and time, to tell it changed.
fn meta(p: &Path) -> (u64, u128) {
    std::fs::metadata(p).map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos()))).unwrap_or_default()
}

fn stamp(w: &Want, code: &str) -> u64 {
    let mut h = DefaultHasher::new();
    (code, &w.name, &w.owner).hash(&mut h);
    if let Some(j) = &w.jar {
        (j, meta(j)).hash(&mut h);
    }
    if w.jar.is_none() && let Some(p) = &w.owner { meta(p).hash(&mut h); }
    for (p, _) in &w.files {
        (p, meta(p)).hash(&mut h);
    }
    h.finish()
}

/// Off the window's thread: every mod's settings, read again only for the mods whose files changed since `old`.
fn read_tunes(wants: Vec<Want>, old: Vec<Arc<Tuned>>, code: &str) -> Vec<Arc<Tuned>> {
    let old: HashMap<u64, Arc<Tuned>> = old.into_iter().map(|t| (t.stamp, t)).collect();
    wants
        .into_iter()
        .map(|w| {
            let s = stamp(&w, code);
            old.get(&s).cloned().unwrap_or_else(|| Arc::new(read_mod(w, s, code)))
        })
        .collect()
}

/// The most settings of one file kept for the search.
const PER_FILE: usize = 3000;

/// The settings of one mod, named by `settings::row` as the settings screen names them (the mod's own words, else
/// the comment, else the key), so that what its search box gets finds the same one there.
fn read_mod(w: Want, stamp: u64, code: &str) -> Tuned {
    let words = w.jar.as_deref().map(|j| Words::of_jar(j, code)).unwrap_or_default();
    let mut found: Vec<(u16, crate::screens::settings::Row, Val)> = Vec::new();
    if let Some(pack) = w.owner.as_ref().filter(|_| w.jar.is_none()) && let Some((path, _)) = w.files.first()
        && let Ok(pack) = crate::game::shaders::read(pack, code)
    {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(String::new()),
            Err(_) => None,
        };
        if let Some(text) = text {
            let values = pack.values(&crate::game::shaders::chosen(&text));
            for o in pack.on_screens().into_iter().take(PER_FILE) {
                let v = &values[&o.name];
                let val = if o.switch() { Val::Bool(v == "true") } else { Val::Text(pack.value_name(&o.name, v)) };
                let mut row = crate::screens::settings::row(&config::Entry { path: vec![o.name.clone()], val: val.clone(), span: (0, 0), note: String::new() }, &words);
                row.name = pack.name_of(&o.name);
                row.about = pack.about(&o.name);
                found.push((0, row, val));
            }
        }
    }
    for (k, (path, _)) in w.files.iter().enumerate().take(u16::MAX as usize) {
        if w.owner.is_some() && w.jar.is_none() { break; }
        let Ok(bytes) = std::fs::read(path) else { continue };
        // Not plain UTF-8: the settings screen shows it only as it is, and its search passes it by.
        let Ok(text) = std::str::from_utf8(&bytes) else { continue };
        let Some((_, Ok(entries))) = config::read(path, text) else { continue };
        // Keys that begin with "_" are the mod's own notes, not settings: the screen does not show them. A file with
        // thousands is data more than settings: its first ones are enough to find it.
        for e in entries.into_iter().filter(|e| !e.path.is_empty() && !e.path.iter().any(|p| p.starts_with('_'))).take(PER_FILE) {
            found.push((k as u16, crate::screens::settings::row(&e, &words), e.val));
        }
    }
    let (mut text, mut rows) = (String::new(), Vec::with_capacity(found.len()));
    for (file, r, val) in &found {
        let last = r.key.rsplit('.').next().unwrap_or("");
        let about: String = r.about.as_deref().unwrap_or("").chars().take(240).collect();
        let words = format!("{}|{} {}|{}", fold(&r.name), fold(&r.key), fold(last).replace(' ', ""), fold(&about));
        let (value, shown) = match val {
            Val::Bool(true) => (Short::On, String::new()),
            Val::Bool(false) => (Short::Off, String::new()),
            Val::Num(x) | Val::Text(x) => (Short::Text, short(x.trim(), 16)),
        };
        let (at, mut len) = (text.len() as u32, [0u16; 4]);
        for (k, part) in [r.name.trim(), &words, &r.key, &shown].into_iter().enumerate() {
            let part = cut(part, 4000);
            text.push_str(part);
            len[k] = part.len() as u16;
        }
        rows.push(Setting { at, len, file: *file, value });
    }
    text.shrink_to_fit();
    Tuned { stamp, paths: w.files.iter().map(|(_, rel)| fold(rel)).collect(), owner: w.owner, fold: fold(&w.name), name: w.name, files: w.files, text, rows }
}

/// What came back from the background.
pub enum Built {
    Index(Index),
    Tunes((u64, &'static str), Vec<Arc<Tuned>>),
}

// ---------- what is typed ----------

/// Whether the words typed say enough to look through the mods' settings (reading them is the costly part): three
/// letters, or two Chinese, Japanese or Korean signs. Two letters begin the names of most settings: every mod would be
/// read for a list of little use.
fn wants_settings(q: &str) -> bool {
    q.chars().filter(|c| c.is_alphanumeric()).count() >= 3 || q.chars().filter(|&c| dense(c)).count() >= 2
}

// ---------- the window ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Group {
    Places,
    Items,
    Settings,
}

impl Group {
    fn title(self) -> String {
        match self {
            Group::Places => t!("search-group-places"),
            Group::Items => t!("search-group-items"),
            Group::Settings => t!("settings-all-title"),
        }
    }

    /// Rows shown before «Ещё N».
    fn few(self) -> usize {
        match self {
            Group::Settings => 6,
            _ => 5,
        }
    }
}

/// A line of the list.
#[derive(Clone)]
enum Row {
    Head(Group),
    Place(usize),
    Item(usize),
    Setting(Arc<Tuned>, usize),
    More(Group, usize),
    Reading,      // the settings are being read
    Hint(String), // a grey line
    Modrinth(String),
}

impl Row {
    fn pick(&self) -> bool {
        matches!(self, Row::Place(_) | Row::Item(_) | Row::Setting(..) | Row::More(..) | Row::Modrinth(_))
    }
}

/// The search window's state and what it looks through. Everything it reads is kept until the files or the language
/// change, so it opens at once the next time.
#[derive(Default)]
pub struct Finder {
    open: bool,
    query: String,
    sel: usize,         // the chosen row, among those that can be chosen
    scroll: bool,       // the chosen row moved by a key: bring it into view
    index: Option<Index>,
    indexing: bool,
    tunes: Vec<Arc<Tuned>>,
    tunes_for: Option<(u64, &'static str)>, // the report and the game's language code they were read for
    tuning: bool,
    edition: u64,
    rows: Vec<Row>,
    rows_for: Option<(String, u64)>, // the words and the state the rows were found for
    fresh: u64,                      // goes up when what is searched changes
    more: [bool; 3],                 // a group shown whole
    toks: Vec<String>,               // the words found, to light them in the names
    pointer: Option<egui::Pos2>,     // where the mouse was: a row is chosen by pointing only when it moves
    seen: f64,                       // when the window was last open
    suggest: Suggest,                // the mods offered after `@`
    counts: Vec<(usize, usize)>,     // with `@`: the files of the report something would be found of, and how much
}

/// Seconds the window stays closed before the mods' settings are let go (read again when next searched).
const FORGET: f64 = 120.0;

/// The hits of one search: (score, which).
#[derive(Default)]
struct Hits {
    places: Vec<(f32, usize)>,
    items: Vec<(f32, usize)>,
    settings: Vec<(f32, Arc<Tuned>, usize)>,
}

impl Hits {
    fn is_empty(&self) -> bool {
        self.places.is_empty() && self.items.is_empty() && self.settings.is_empty()
    }
}

fn best_first<T>(list: &mut [(f32, T)]) {
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
}

impl App {
    /// The magnifier at the top of the side menu, next to «?», for those who do not know Ctrl+K.
    pub(crate) fn find_button(&mut self, ui: &mut egui::Ui) {
        let tip = t!("search-button.tip", keys = crate::ui::shortcut(Modifiers::COMMAND, Key::K));
        let b = crate::ui::icon_button(ui, Icon::Search).tip(tip);
        crate::ui::name_for_reader(&b, || t!("search-button"));
        self.spots.insert("search", b.rect);
        if b.clicked() {
            self.finder_show();
        }
    }

    pub(crate) fn tune_search(&mut self, text: &str) {
        self.finder_show();
        self.finder.query = text.to_owned();
    }

    pub(crate) fn forget_settings_index(&mut self) {
        let f = &mut self.finder;
        f.tunes_for = None;
        f.tunes.clear();
        f.rows.clear();
        f.rows_for = None;
        f.edition = f.edition.wrapping_add(1);
    }

    fn finder_show(&mut self) {
        let f = &mut self.finder;
        (f.open, f.sel, f.rows_for, f.pointer) = (true, 0, None, None);
        f.query.clear();
        self.ctx.request_repaint();
    }

    /// Each frame, before the page: Ctrl+K, and the window with what it does. Drawn here (not with the other windows)
    /// so that a page picked in it shows in this very frame.
    pub(crate) fn finder_frame(&mut self, ctx: &egui::Context) {
        if (self.finder.open || ctx.memory(|m| m.top_modal_layer().is_none())) && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            if self.finder.open {
                self.finder.open = false;
            } else if self.tour.is_none() {
                self.finder_show(); // not over another window: what it opens would go under that one
            }
        }
        let now = ctx.input(|i| i.time);
        if self.finder.open {
            self.finder.seen = now;
        } else if now - self.finder.seen > FORGET && self.finder.tunes_for.is_some() && !self.finder.tuning {
            // Not searched for a while: the settings (the costly part) are let go, and read again when next wanted.
            let f = &mut self.finder;
            (f.tunes, f.tunes_for, f.rows, f.rows_for) = (Vec::new(), None, Vec::new(), None);
        }
        if !self.finder.open {
            return;
        }
        self.finder_keep();
        // The keys the window answers to are taken before the box sees them.
        let (mut close, mut go, mut step) = (false, false, 0i32);
        // While the mods after `@` are offered, Esc, Enter and the arrows are theirs (`Suggest::keys`); Tab still goes
        // through the lines.
        let offered = self.finder.suggest.is_open();
        ctx.input_mut(|i| {
            if !offered {
                close = i.consume_key(Modifiers::NONE, Key::Escape);
                go = i.consume_key(Modifiers::NONE, Key::Enter);
                step += i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown) as i32;
                step -= i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp) as i32;
            }
            if i.consume_key(Modifiers::SHIFT, Key::Tab) {
                step -= 1;
            }
            step += i.count_and_consume_key(Modifiers::NONE, Key::Tab) as i32;
            step += 5 * i.count_and_consume_key(Modifiers::NONE, Key::PageDown) as i32;
            step -= 5 * i.count_and_consume_key(Modifiers::NONE, Key::PageUp) as i32;
            i.consume_key(Modifiers::COMMAND, Key::F); // the list's own search is under this window
        });
        if close {
            self.finder.open = false;
            return;
        }
        self.finder_rows();
        let n = self.finder.rows.iter().filter(|r| r.pick()).count();
        if step != 0 && n > 0 {
            let f = &mut self.finder;
            f.sel = (f.sel as i32 + step).rem_euclid(n as i32) as usize;
            f.scroll = true;
        }
        self.finder.sel = self.finder.sel.min(n.saturating_sub(1));
        let (clicked, shut) = self.finder_window(ctx);
        if shut {
            self.finder.open = false;
        } else if let Some(k) = clicked.or(go.then_some(self.finder.sel)) {
            self.finder_go(k);
        }
    }

    /// What is searched, kept up to date: made when the window first opens, again when the files or the language
    /// change; the settings only once something is typed.
    fn finder_keep(&mut self) {
        let report = report_sig(self.report.as_ref());
        let sig = (report, crate::i18n::current());
        if self.finder.index.as_ref().is_none_or(|x| x.sig != sig) && !self.finder.indexing {
            self.finder.indexing = true;
            let raws = self.report.as_ref().map(raws).unwrap_or_default();
            self.spawn(move || crate::Msg::Finder(Built::Index(make_index(sig, raws))));
        }
        let want = (report ^ self.finder.edition, crate::i18n::game_code());
        let typed = wants_settings(&self.finder.query);
        if typed && self.finder.tunes_for != Some(want) && !self.finder.tuning {
            match self.report.as_ref().filter(|r| !r.configs.is_empty() || r.items.iter().any(|i| i.kind == Kind::Shader)) {
                Some(r) => {
                    self.finder.tuning = true;
                    let (wants, old) = (wants(r), self.finder.tunes.clone());
                    self.spawn(move || crate::Msg::Finder(Built::Tunes(want, read_tunes(wants, old, want.1))));
                }
                None => (self.finder.tunes, self.finder.tunes_for) = (Vec::new(), Some(want)),
            }
        }
    }

    pub(crate) fn finder_built(&mut self, b: Built) {
        let f = &mut self.finder;
        match b {
            Built::Index(x) => (f.index, f.indexing) = (Some(x), false),
            Built::Tunes(sig, list) => {
                f.tuning = false;
                if sig == (report_sig(self.report.as_ref()) ^ f.edition, crate::i18n::game_code()) {
                    (f.tunes, f.tunes_for) = (list, Some(sig));
                }
            }
        }
        f.fresh += 1;
    }

    /// Whether a place makes sense for the game shown now.
    fn finder_can(&self, p: Place) -> bool {
        match p {
            Place::Play => self.play.launcher.is_some() && !self.play.running,
            Place::Game => self.profiles.len() + self.games.len() > 1,
            Place::World => self.report.as_ref().is_some_and(|r| !r.worlds.is_empty()),
            Place::Check => !self.reading,
            _ => true,
        }
    }

    /// Everything that fits `q`. `all`: each word must be there; else all but one will do.
    fn finder_hits(&self, q: &str, all: bool) -> Hits {
        let mut hits = Hits::default();
        let q = Query::new(q);
        let Some(index) = &self.finder.index else { return hits };
        let n = q.toks().len();
        if n == 0 || (!all && n < 2) {
            return hits;
        }
        let need = if all { n } else { n - 1 };
        let entries = |list: &[Entry], out: &mut Vec<(f32, usize)>, bonus: f32| {
            for (k, e) in list.iter().enumerate() {
                if matches!(e.go, Go::Place(p) if !self.finder_can(p)) {
                    continue;
                }
                let fields: Vec<(f32, &str)> = e.fields.iter().map(|(w, s)| (*w, s.as_str())).collect();
                let (have, _, score) = q.rate(&fields, 0);
                if have >= need {
                    out.push((score + bonus, k));
                }
            }
        };
        entries(&index.places, &mut hits.places, 0.03);
        entries(&index.items, &mut hits.items, 0.0);
        for t in &self.finder.tunes {
            for (k, s) in t.rows.iter().enumerate() {
                let mut part = t.part(s, 1).split('|');
                let mut next = || part.next().unwrap_or("");
                let fields = [(1.0, next()), (0.8, next()), (0.55, next()), (0.65, t.paths[s.file as usize].as_str()), (0.6, t.fold.as_str())];
                let (have, mine, score) = q.rate(&fields, 1);
                // A setting is found by its own words; its mod's name only narrows ("sodium fog").
                if have >= need && mine > 0 {
                    hits.settings.push((score, t.clone(), k));
                }
            }
        }
        best_first(&mut hits.places);
        best_first(&mut hits.items);
        hits.settings.sort_by(|a, b| b.0.total_cmp(&a.0));
        hits
    }

    /// The rows for the words in the box, found again only when the words or what is searched changed.
    fn finder_rows(&mut self) {
        let q = self.finder.query.trim().to_string();
        let key = (q.clone(), self.finder.fresh);
        if self.finder.rows_for.as_ref() == Some(&key) {
            return;
        }
        if self.finder.rows_for.as_ref().is_none_or(|(old, _)| *old != q) {
            (self.finder.sel, self.finder.more) = (0, [false; 3]);
        }
        self.finder.rows_for = Some(key);
        let mut rows = Vec::new();
        let Some(index) = &self.finder.index else {
            self.finder.rows = rows; // being made: a moment
            return;
        };
        if q.contains('@') {
            return self.finder_mod_rows(&q);
        }
        self.finder.counts.clear();
        if q.is_empty() {
            rows.push(Row::Hint(t!("search-start")));
            rows.push(Row::Hint(t!("search-at-tip")));
            rows.push(Row::Head(Group::Places));
            for p in FIRST.into_iter().filter(|&p| self.finder_can(p)) {
                if let Some(k) = index.places.iter().position(|e| matches!(e.go, Go::Place(x) if x == p)) {
                    rows.push(Row::Place(k));
                }
            }
            (self.finder.rows, self.finder.toks) = (rows, Vec::new());
            return;
        }
        let mut used = q.clone();
        let mut hits = self.finder_hits(&q, true);
        if hits.is_empty() && let Some(other) = other_layout(&q, crate::i18n::current()) {
            let h = self.finder_hits(&other, true);
            if !h.is_empty() {
                rows.push(Row::Hint(t!("search-layout", query = &other)));
                (hits, used) = (h, other);
            }
        }
        if hits.is_empty() {
            hits = self.finder_hits(&used, false); // every word but one
        }
        // The groups, the one with the best hit first: Enter opens what fits best.
        let top = |l: &[(f32, usize)]| l.first().map_or(f32::MIN, |h| h.0);
        let mut groups = [(Group::Places, top(&hits.places)), (Group::Items, top(&hits.items)), (Group::Settings, hits.settings.first().map_or(f32::MIN, |h| h.0))];
        groups.sort_by(|a, b| b.1.total_cmp(&a.1));
        let reading = self.finder.tuning && self.finder.tunes.is_empty();
        for (g, _) in groups {
            let count = match g {
                Group::Places => hits.places.len(),
                Group::Items => hits.items.len(),
                Group::Settings => hits.settings.len(),
            };
            if count == 0 {
                if g == Group::Settings && reading {
                    rows.push(Row::Head(g));
                    rows.push(Row::Reading);
                }
                continue;
            }
            rows.push(Row::Head(g));
            let shown = if self.finder.more[g as usize] { count.min(60) } else { count.min(g.few()) };
            match g {
                Group::Places => rows.extend(hits.places.iter().take(shown).map(|h| Row::Place(h.1))),
                Group::Items => rows.extend(hits.items.iter().take(shown).map(|h| Row::Item(h.1))),
                Group::Settings => rows.extend(hits.settings.iter().take(shown).map(|h| Row::Setting(h.1.clone(), h.2))),
            }
            if count > shown && !self.finder.more[g as usize] {
                rows.push(Row::More(g, count - shown));
            }
        }
        if !rows.iter().any(Row::pick) {
            rows.push(Row::Hint(t!("search-nothing")));
        }
        rows.push(Row::Modrinth(used.clone()));
        self.finder.toks = Query::new(&used).words();
        self.finder.rows = rows;
    }

    /// With `@`: the files and the settings of the mods typed (`-@`: but theirs), found by the other words or all of
    /// them; no pages, nothing on Modrinth. And how much of each mod the other words find, for the mods offered.
    fn finder_mod_rows(&mut self, q: &str) {
        let (Some(report), Some(index)) = (self.report.as_ref(), self.finder.index.as_ref()) else {
            self.finder.rows = Vec::new();
            return;
        };
        let rest = matching::without_mods(q);
        let filters = matching::mod_words(q);
        let fits = |i: usize, word: &str| report.items.get(i).is_some_and(|it| squash(&it.local.id).starts_with(word) || squash(it.name()).starts_with(word));
        let passes = |i: Option<usize>| {
            let any = |not: bool| filters.iter().filter(|f| f.1 == not).map(|f| f.2.as_str()).collect::<Vec<_>>();
            let (keep, out) = (any(false), any(true));
            (keep.is_empty() || i.is_some_and(|i| keep.iter().any(|w| fits(i, w)))) && !i.is_some_and(|i| out.iter().any(|w| fits(i, w)))
        };
        // Which file of the report each line is of.
        let at: HashMap<&Path, usize> = report.items.iter().enumerate().map(|(i, it)| (it.path.as_path(), i)).collect();
        let item = |k: usize| match &index.items[k].go {
            Go::Item(i, path) => report.items.get(*i).filter(|it| it.path == *path).map(|_| *i),
            Go::Place(_) => None,
        };
        let owner = |t: &Tuned| t.owner.as_deref().and_then(|p| at.get(p).copied());
        let hits = if rest.trim().is_empty() {
            Hits {
                items: (0..index.items.len()).map(|k| (0.0, k)).collect(),
                settings: self.finder.tunes.iter().flat_map(|t| (0..t.rows.len()).map(|k| (0.0, t.clone(), k))).collect(),
                ..Hits::default()
            }
        } else {
            self.finder_hits(&rest, true)
        };
        let mut counts: HashMap<usize, usize> = HashMap::new();
        for i in hits.items.iter().filter_map(|h| item(h.1)).chain(hits.settings.iter().filter_map(|h| owner(&h.1))) {
            *counts.entry(i).or_default() += 1;
        }
        let mut rows = Vec::new();
        for f in filters.iter().filter(|f| !f.1 && !report.items.iter().enumerate().any(|(i, _)| fits(i, &f.2))) {
            rows.push(Row::Hint(t!("search-no-mod", name = q[f.0.clone()].trim_start_matches('@'))));
        }
        let items: Vec<usize> = hits.items.iter().filter(|h| passes(item(h.1))).map(|h| h.1).collect();
        let settings: Vec<(Arc<Tuned>, usize)> = hits.settings.iter().filter(|h| passes(owner(&h.1))).map(|h| (h.1.clone(), h.2)).collect();
        for (g, count) in [(Group::Items, items.len()), (Group::Settings, settings.len())] {
            let reading = g == Group::Settings && self.finder.tuning && self.finder.tunes.is_empty();
            if count == 0 && !reading {
                continue;
            }
            rows.push(Row::Head(g));
            if reading {
                rows.push(Row::Reading);
                continue;
            }
            let shown = if self.finder.more[g as usize] { count.min(60) } else { count.min(g.few()) };
            match g {
                Group::Items => rows.extend(items.iter().take(shown).map(|&k| Row::Item(k))),
                _ => rows.extend(settings.iter().take(shown).map(|(t, k)| Row::Setting(t.clone(), *k))),
            }
            if count > shown && !self.finder.more[g as usize] {
                rows.push(Row::More(g, count - shown));
            }
        }
        if rows.is_empty() && !filters.is_empty() {
            rows.push(Row::Hint(t!("search-mod-nothing")));
        }
        let mut counts: Vec<(usize, usize)> = counts.into_iter().filter(|c| report.items[c.0].kind == Kind::Mod).collect();
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| report.items[a.0].name().cmp(report.items[b.0].name())));
        self.finder.counts = counts;
        self.finder.toks = Query::new(&rest).words();
        self.finder.rows = rows;
    }

    /// Draws the window. Returns the row clicked (among those that can be chosen), and whether to close.
    fn finder_window(&mut self, ctx: &egui::Context) -> (Option<usize>, bool) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 64.0).clamp(320.0, 660.0);
        let top = (screen.height() * 0.12).clamp(24.0, 110.0);
        let id = egui::Id::unique("find");
        // Open at once, with no fading in: it is called by keys, many times in a row (as Raycast's).
        let area = crate::ui::modal_area(ctx, "find", &t!("search-button")).anchor(Align2::CENTER_TOP, vec2(0.0, top)).fade_in(false);
        let v = ctx.style_of(ctx.theme()).visuals.clone();
        let frame = egui::Frame::new().fill(v.window_fill).stroke(v.window_stroke).shadow(v.window_shadow).corner_radius(14.0);
        let box_id = egui::Id::unique("find-box");
        let mut clicked = None;
        let (f, report) = (&mut self.finder, self.report.as_ref());
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let moved = pointer.is_some() && pointer != f.pointer;
        f.pointer = pointer;
        let resp = egui::Modal::new(id).area(area).frame(frame).show(ctx, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.visuals_mut().text_cursor.blink = false; // a blinking cursor would wake the program twice a second
            egui::Frame::new().inner_margin(egui::Margin { left: 18, right: 18, top: 14, bottom: 12 }).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    icons::show(ui, Icon::Search, 20.0, ui.visuals().weak_text_color());
                    // The font for `suggest::lit` too: it draws the words with `@mod` lit.
                    ui.style_mut().override_font_id = Some(FontId::proportional(18.0));
                    f.suggest.keys(ui, box_id, &mut f.query, false);
                    let edit = egui::TextEdit::singleline(&mut f.query).frame(egui::Frame::new()).hint_text(t!("search-hint")).desired_width(f32::INFINITY);
                    let mut lit = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, _wrap: f32| suggest::lit(ui, buf.as_str());
                    let out = f.suggest.field(ui, box_id, edit.layouter(&mut lit), false);
                    name_for_reader(&out.response.response, || t!("search-hint")); // the grey words go once one types
                    // After `@`: the installed mods something would be found of.
                    if let (Some(typed), Some(r)) = (f.suggest.typed(&out, &f.query), report) {
                        let word = squash(&typed);
                        let mods: Vec<(&Item, usize)> = f.counts.iter().filter_map(|&(i, n)| r.items.get(i).map(|it| (it, n))).filter(|(it, _)| squash(&it.local.id).starts_with(&word) || squash(it.name()).starts_with(&word)).collect();
                        let offers: Vec<Offer> = mods.iter().map(|(it, n)| Offer { name: it.name().to_string(), word: if it.local.id.is_empty() { squash(it.name()) } else { it.local.id.clone() }, n: *n }).collect();
                        f.suggest.list(ui, &out, box_id, &mut f.query, &offers, false, |p, rect, k| suggest::mod_icon(p, rect, icon_of(mods[k].0), mods[k].0.name()));
                    }
                });
            });
            rule(ui);
            let tall = (screen.height() - top - 150.0).clamp(140.0, 470.0);
            egui::ScrollArea::vertical().max_height(tall).auto_shrink([false, true]).roomy(ui, |ui| {
                ui.add_space(6.0);
                if f.index.is_none() {
                    waiting(ui, None);
                }
                let mut k = 0;
                for row in &f.rows {
                    let resp = match row {
                        Row::Head(g) => {
                            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
                            let color = ui.visuals().weak_text_color();
                            ui.painter().text(r.left_bottom() + vec2(20.0, -6.0), Align2::LEFT_BOTTOM, g.title(), FontId::proportional(12.5), color);
                            continue;
                        }
                        Row::Hint(text) => {
                            egui::Frame::new().inner_margin(egui::Margin::symmetric(20, 6)).show(ui, |ui| {
                                ui.add(egui::Label::new(egui::RichText::new(text).weak()).wrap());
                            });
                            continue;
                        }
                        Row::Reading => {
                            waiting(ui, Some(t!("search-reading").as_str()));
                            continue;
                        }
                        Row::More(_, n) => more_row(ui, &t!("search-more", n = *n), k == f.sel),
                        Row::Modrinth(q) => {
                            ui.add_space(4.0);
                            let look = Look { pic: Pic::Icon(Icon::Search), title: t!("search-modrinth", query = q), sub: t!("search-modrinth.sub"), right: None, lit: false };
                            item_row(ui, look, &f.toks, k == f.sel)
                        }
                        Row::Place(i) => {
                            let Some(e) = f.index.as_ref().and_then(|x| x.places.get(*i)) else { continue };
                            let Go::Place(p) = e.go else { continue };
                            let look = Look { pic: Pic::Icon(p.icon()), title: e.title.clone(), sub: e.sub.clone(), right: None, lit: true };
                            item_row(ui, look, &f.toks, k == f.sel)
                        }
                        Row::Item(i) => {
                            let Some(e) = f.index.as_ref().and_then(|x| x.items.get(*i)) else { continue };
                            let Go::Item(at, path) = &e.go else { continue };
                            let it = report.and_then(|r| r.items.get(*at)).filter(|it| it.path == *path);
                            let pic = it.map_or(Pic::Letter(e.title.clone()), |it| Pic::Url(icon_of(it).to_string(), e.title.clone()));
                            let right = it.map(|it| if it.enabled { (kind_word(it), false) } else { (t!("search-off"), true) });
                            item_row(ui, Look { pic, title: e.title.clone(), sub: e.sub.clone(), right, lit: true }, &f.toks, k == f.sel)
                        }
                        Row::Setting(t, i) => {
                            let Some(s) = t.rows.get(*i) else { continue };
                            let file = t.files.get(s.file as usize).map_or("", |f| f.1.as_str());
                            let sub = if t.owner.is_some() { format!("{} · {file}", t.name) } else { file.to_string() };
                            let value = match s.value {
                                Short::On => t!("search-on-value"),
                                Short::Off => t!("search-off-value"),
                                Short::Text => t.part(s, 3).to_string(),
                            };
                            let right = (!value.is_empty()).then_some((value, false));
                            item_row(ui, Look { pic: Pic::Icon(Icon::Sliders), title: t.name(s).to_string(), sub, right, lit: true }, &f.toks, k == f.sel)
                        }
                    };
                    if resp.clicked() {
                        clicked = Some(k);
                    }
                    if resp.hovered() && moved {
                        f.sel = k;
                    }
                    if k == f.sel && f.scroll {
                        resp.scroll_to_me(None);
                        f.scroll = false;
                    }
                    k += 1;
                }
                ui.add_space(6.0);
            });
            rule(ui);
            footer(ui);
        });
        ctx.memory_mut(|m| m.request_focus(box_id)); // the words typed always go into the box
        (clicked, resp.should_close())
    }

    /// Does what row `k` (among those that can be chosen) leads to.
    fn finder_go(&mut self, k: usize) {
        let Some(row) = self.finder.rows.iter().filter(|r| r.pick()).nth(k).cloned() else { return };
        if let Row::More(g, _) = row {
            self.finder.more[g as usize] = true; // the window stays, with the whole group
            self.finder.fresh += 1;
            return;
        }
        self.finder.open = false;
        let index = self.finder.index.as_ref();
        match row {
            Row::Place(i) => {
                if let Some(Go::Place(p)) = index.and_then(|x| x.places.get(i)).map(|e| e.go.clone()) {
                    self.go_place(p);
                }
            }
            Row::Item(i) => {
                if let Some(Go::Item(at, path)) = index.and_then(|x| x.items.get(i)).map(|e| e.go.clone()) {
                    self.go_item(at, &path);
                }
            }
            Row::Setting(t, i) => self.go_setting(&t, i),
            Row::Modrinth(q) => {
                self.finder_leave();
                self.tab = Tab::Catalog;
                (self.catalog.query, self.catalog.kind, self.catalog.started) = (q, Kind::Mod, false); // the catalog looks it up
            }
            _ => {}
        }
    }

    /// Leaves the page shown (and the pages it was opened from), the settings and the screens over it, as a click in
    /// the menu does.
    pub(crate) fn finder_leave(&mut self) {
        let mut page = self.page.shown.take();
        while let Some(p) = page {
            self.forget_pictures(&p);
            page = p.from.map(|b| *b);
        }
        self.tune_leave();
        self.opts.open = None;
    }

    pub(super) fn go_list(&mut self, tab: Tab, show: Show) {
        self.finder_leave();
        (self.tab, self.lists.tab, self.lists.show) = (tab, tab, show);
        self.lists.filter.clear(); // the whole list, not what was searched in it before
    }

    pub(crate) fn go_place(&mut self, p: Place) {
        let page = |app: &mut App, tab: Tab| {
            app.finder_leave();
            app.tab = tab;
        };
        if matches!(p, Place::OwnServer | Place::Speed | Place::Keys) {
            self.finder_leave(); // one Back would open the page underneath instead
        }
        match p {
            Place::Home => page(self, Tab::Home),
            Place::Game => self.open_games(),
            Place::Quiz => self.open_quiz(false),
            Place::OwnServer => self.open_own_server(),
            Place::Mods => self.go_list(Tab::Mods, Show::All),
            Place::Updates => {
                self.finder_leave();
                self.ask_updates();
            }
            Place::Off => self.go_list(Tab::Mods, Show::Off),
            Place::Packs => self.go_list(Tab::Packs, Show::All),
            Place::Shaders => self.go_list(Tab::Shaders, Show::All),
            Place::Datapacks => self.go_list(Tab::Datapacks, Show::All),
            Place::Catalog => page(self, Tab::Catalog),
            Place::Crashes => page(self, Tab::Crashes),
            Place::More => page(self, Tab::More),
            Place::Upgrade => {
                self.finder_leave();
                self.sub_page(Tab::Upgrade);
            }
            Place::Speed => self.open_options(Screen::Speed),
            Place::Keys => self.open_options(Screen::Keys),
            Place::Server => self.open_servers(),
            Place::Share | Place::Take => {
                self.finder_leave();
                self.sharing.share_take = p == Place::Take;
                self.sub_page(Tab::Share);
            }
            Place::World => self.open_world_share(),
            Place::History => self.open_history(),
            Place::Cleaning => self.open_space(),
            Place::Access => self.open_access(),
            Place::Settings | Place::Memory | Place::Language | Place::Playful | Place::Festive | Place::Card | Place::Parts | Place::Ai | Place::Wait => {
                self.finder_leave();
                // On the part it is in: the page opens on the one shown last.
                match p {
                    Place::Memory | Place::Ai => self.open_settings_at(Part::Game),
                    Place::Language | Place::Playful | Place::Festive | Place::Card => self.open_settings_at(Part::Look),
                    Place::Parts => self.open_settings_at(Part::Mods),
                    Place::Wait => self.open_settings_at(Part::Safety),
                    _ => self.open_settings(),
                }
            }
            Place::Update => {
                self.finder_leave();
                self.open_updates();
            }
            Place::Folder => crate::os::open(&self.root),
            Place::Tune => {
                self.finder_leave();
                self.open_tune(Target::All);
            }
            Place::Help => self.open_help(),
            Place::Tour => self.start_tour(),
            Place::Tips => self.start_part(crate::screens::tour::Part::Tips),
            Place::News => self.open_news(),
            Place::Support => {
                self.finder_leave();
                self.open_support();
            }
            Place::Play => self.launch_game(),
            Place::Check => {
                page(self, Tab::Home);
                self.run(Vec::new());
            }
        }
    }

    /// An installed file's page, opened from its list.
    fn go_item(&mut self, at: usize, path: &Path) {
        let Some(r) = &self.report else { return };
        let Some(i) = r.items.get(at).filter(|it| it.path == path).map(|_| at).or_else(|| r.items.iter().position(|it| it.path == path)) else { return };
        let back = match r.items[i].kind {
            Kind::Mod => Tab::Mods,
            Kind::Pack => Tab::Packs,
            Kind::Shader => Tab::Shaders,
            Kind::Datapack => Tab::Datapacks,
            Kind::Plugin => Tab::Mods, // a server's: never among the game's things
        };
        let page = crate::screens::mod_page::page_for(r, i, back);
        self.finder_leave();
        (self.tab, self.lists.tab) = (back, back);
        self.open_page(page);
    }

    /// A mod's settings, with their search box holding what finds this one setting there.
    fn go_setting(&mut self, t: &Tuned, i: usize) {
        let (Some(r), Some(s)) = (&self.report, t.rows.get(i)) else { return };
        let Some((path, rel)) = t.files.get(s.file as usize) else { return };
        let target = t.owner.as_ref().and_then(|jar| crate::screens::settings::target_of(r, jar));
        let target = target.unwrap_or_else(|| Target::Mod { name: rel.clone(), jar: None, files: vec![path.clone()] });
        let (find, key) = (t.find(s).to_string(), t.part(s, 2).to_string());
        self.open_tune_at(target, find, Some((path.clone(), key)));
        if let Some(t) = &mut self.tune { t.remember_search(self.finder.query.clone()); }
    }
}

/// What a file is, in a word.
fn kind_word(it: &Item) -> String {
    let kind = match it.kind {
        Kind::Mod if it.library => "library",
        Kind::Mod => "mod",
        Kind::Pack => "pack",
        Kind::Shader => "shader",
        Kind::Datapack => "datapack",
        Kind::Plugin => "plugin",
    };
    t!("search-kind", kind = kind)
}

// ---------- drawing ----------

enum Pic {
    Icon(Icon),
    Url(String, String), // a file's picture, and its name for the letter while there is none
    Letter(String),
}

/// How a row looks: its picture, name, grey line and what is on its right (`true`: as a mark, such as "off").
struct Look {
    pic: Pic,
    title: String,
    sub: String,
    right: Option<(String, bool)>,
    lit: bool, // light the words typed in the name
}

/// A thin line across the window.
fn rule(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, ui.visuals().widgets.noninteractive.bg_stroke);
}

/// The light behind the chosen row (as behind the chosen row of the menu), or a softer one under the pointer.
fn row_light(ui: &egui::Ui, rect: Rect, chosen: bool, hovered: bool) {
    let v = ui.visuals();
    let r = rect.shrink2(vec2(8.0, 1.0));
    if chosen {
        ui.painter().rect_filled(r, 10.0, chosen_fill(v));
    } else if hovered {
        ui.painter().rect_filled(r, 10.0, v.widgets.hovered.weak_bg_fill.gamma_multiply(0.7));
    }
}

fn item_row(ui: &mut egui::Ui, look: Look, toks: &[String], chosen: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::ListBoxOption, true, chosen, format!("{} {}", look.title, look.sub)));
    if chosen {
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_live(egui::accesskit::Live::Polite));
    }
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    row_light(ui, rect, chosen, resp.hovered());
    let v = ui.visuals().clone();
    let pic = Rect::from_center_size(rect.left_center() + vec2(36.0, 0.0), vec2(26.0, 26.0));
    match look.pic {
        Pic::Icon(icon) => icons::paint(ui.painter(), pic.shrink(2.0), icon, if chosen { Color32::from(GREEN) } else { v.text_color().gamma_multiply(0.8) }),
        // Only an icon already in the shared texture (the mod list puts them there): the search, opened over the first
        // page, does not bring that texture in by itself (~9 MB). Else the first letter, as while an icon loads.
        Pic::Url(url, name) => match crate::ui::images::icon_shown(&url) {
            Some((texture, uv)) => {
                egui::Image::from_texture(egui::load::SizedTexture::new(texture, pic.size())).uv(uv).corner_radius(pic.width() * 0.22).paint_at(ui, pic);
            }
            None => {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(pic));
                crate::ui::icon(&mut child, "", &name, 26.0);
            }
        },
        Pic::Letter(name) => {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(pic));
            crate::ui::icon(&mut child, "", &name, 26.0);
        }
    }
    let left = rect.left() + 64.0;
    let mut right_edge = rect.right() - 20.0;
    if let Some((text, mark)) = look.right {
        let tint = ORANGE.gamma_multiply(0.18);
        let color = if mark { crate::ui::ink_over(&v, *ORANGE, tint) } else { v.weak_text_color() };
        let g = ui.painter().layout_no_wrap(text, FontId::proportional(12.5), color);
        right_edge -= g.size().x;
        if mark {
            let pill = Rect::from_min_size(egui::pos2(right_edge - 7.0, rect.center().y - g.size().y / 2.0 - 3.0), g.size() + vec2(14.0, 6.0));
            ui.painter().rect_filled(pill, pill.height() / 2.0, tint);
            right_edge -= 7.0;
        }
        ui.painter().galley(egui::pos2(right_edge + if mark { 7.0 } else { 0.0 }, rect.center().y - g.size().y / 2.0), g, color);
        right_edge -= 14.0;
    }
    let width = (right_edge - left).max(40.0);
    let mark = find_box::mark();
    let title = lit(&look.title, if look.lit { toks } else { &[] }, FontId::proportional(15.5), v.strong_text_color(), mark, width);
    let title = ui.painter().layout_job(title);
    let has_sub = !look.sub.is_empty();
    let y = if has_sub { rect.top() + 6.0 } else { rect.center().y - title.size().y / 2.0 };
    ui.painter().galley(egui::pos2(left, y), title, v.strong_text_color());
    if has_sub {
        let sub = lit(&look.sub, &[], FontId::proportional(12.5), v.weak_text_color(), mark, width);
        let sub = ui.painter().layout_job(sub);
        ui.painter().galley(egui::pos2(left, rect.bottom() - 6.0 - sub.size().y), sub, v.weak_text_color());
    }
    resp
}

/// «Ещё N — показать».
fn more_row(ui: &mut egui::Ui, text: &str, chosen: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::ListBoxOption, true, chosen, text));
    if chosen {
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_live(egui::accesskit::Live::Polite));
    }
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    row_light(ui, rect, chosen, resp.hovered());
    let color = if chosen { ui.visuals().strong_text_color() } else { ui.visuals().weak_text_color() };
    icons::paint(ui.painter(), Rect::from_center_size(rect.left_center() + vec2(36.0, 0.0), vec2(16.0, 16.0)), Icon::Dots, color);
    ui.painter().text(rect.left_center() + vec2(64.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(12.5), color);
    resp
}

/// A turning circle, and what is being done.
fn waiting(ui: &mut egui::Ui, text: Option<&str>) {
    egui::Frame::new().inner_margin(egui::Margin::symmetric(20, 8)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            crate::ui::spinner(ui);
            if let Some(t) = text {
                ui.label(egui::RichText::new(t).weak());
            }
        });
    });
}

/// A key drawn as a key: its name, or an arrow.
fn cap(ui: &mut egui::Ui, text: Option<&str>, arrow: Option<Icon>) {
    let v = ui.visuals().clone();
    let font = FontId::proportional(12.5);
    let g = text.map(|t| ui.painter().layout_no_wrap(t.to_string(), font, v.text_color()));
    let w = g.as_ref().map_or(20.0, |g| g.size().x + 12.0).max(20.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
    ui.painter().rect(r, 5.0, v.widgets.inactive.weak_bg_fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
    if let Some(g) = g {
        ui.painter().galley(r.center() - g.size() / 2.0, g, v.text_color());
    }
    if let Some(icon) = arrow {
        icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(11.0, 11.0)), icon, v.text_color());
    }
}

/// Under the list: which keys do what.
fn footer(ui: &mut egui::Ui) {
    egui::Frame::new().inner_margin(egui::Margin::symmetric(18, 9)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let note = |ui: &mut egui::Ui, text: String| {
                ui.add_space(3.0);
                ui.label(egui::RichText::new(text).size(12.5).weak());
                ui.add_space(14.0);
            };
            cap(ui, None, Some(Icon::Up));
            cap(ui, None, Some(Icon::Down));
            note(ui, t!("search-keys-pick"));
            cap(ui, Some(t!("search-key-enter").as_str()), None);
            note(ui, t!("search-keys-open"));
            cap(ui, Some(t!("search-key-esc").as_str()), None);
            note(ui, t!("search-keys-close"));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_rows_for_reader() {
        let ctx = egui::Context::default();
        crate::ui::setup(&ctx);
        ctx.enable_accesskit();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.set_width(600.0);
            item_row(ui, Look { pic: Pic::Icon(Icon::Cube), title: "Mod".into(), sub: "One".into(), right: None, lit: false }, &[], true);
            more_row(ui, "More", false);
            pick_card(ui, Icon::Cube, 3, "Ready", "Mods", ACCENT, true);
        });
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.unwrap();
        let nodes: Vec<_> = tree.nodes.iter().map(|(_, n)| n).collect();
        for label in ["Mod One", "More"] {
            assert!(nodes.iter().any(|n| n.role() == egui::accesskit::Role::ListBoxOption && n.label() == Some(label)));
        }
        assert!(nodes.iter().any(|n| n.role() == egui::accesskit::Role::RadioButton && n.label() == Some("Ready 3 Mods") && n.toggled() == Some(egui::accesskit::Toggled::True)));
    }

    #[test]
    fn search_leaves_nested_mod_pages() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("nested-search"));
        for place in [Place::Keys, Place::Speed, Place::OwnServer] {
            let page = |from| crate::screens::mod_page::Page {
                item: None, project: String::new(), kind: Kind::Mod, author: String::new(), back: Tab::Mods, from,
            };
            app.page.shown = Some(page(Some(Box::new(page(None)))));
            app.go_place(place);
            assert!(app.page.shown.is_none());
            assert!(app.opts.open.is_some() || app.tab == Tab::OwnServer);
        }
    }

    #[test]
    fn settings_read_from_three_letters() {
        assert!(!wants_settings("sh"));
        assert!(!wants_settings(" s h "));
        assert!(wants_settings("sha"));
        assert!(wants_settings("fog"));
        assert!(wants_settings("设置"));
        assert!(!wants_settings("雾"));
    }

    #[test]
    fn places_in_order() {
        assert!(PLACES.iter().enumerate().all(|(k, n)| n.0 as usize == k));
    }

    #[test]
    fn places_in_the_language_and_in_english() {
        crate::i18n::set("ru");
        let index = make_index((0, "ru"), Vec::new());
        assert_eq!(index.places.len(), named().len());
        let find = |q: &str| {
            let q = Query::new(q);
            let mut best: Vec<(f32, Place)> = index
                .places
                .iter()
                .filter_map(|e| {
                    let fields: Vec<(f32, &str)> = e.fields.iter().map(|(w, s)| (*w, s.as_str())).collect();
                    let (have, _, s) = q.rate(&fields, 0);
                    let Go::Place(p) = e.go else { return None };
                    (have == q.toks().len()).then_some((s, p))
                })
                .collect();
            best.sort_by(|a, b| b.0.total_cmp(&a.0));
            best.first().map(|b| b.1)
        };
        assert_eq!(find("тормозит"), Some(Place::Speed));
        for words in ["память", "ОЗУ", "RAM"] {
            // Both pages that have the choice: «Настройки» and «Игра тормозит?».
            let q = Query::new(words);
            for page in [Place::Memory, Place::Speed] {
                let e = index.places.iter().find(|e| matches!(e.go, Go::Place(p) if p == page)).unwrap();
                let fields: Vec<(f32, &str)> = e.fields.iter().map(|(w, s)| (*w, s.as_str())).collect();
                assert_eq!(q.rate(&fields, 0).0, q.toks().len(), "«{words}»");
            }
        }
        assert_eq!(find("память"), Some(Place::Memory));
        assert_eq!(find("снег"), Some(Place::Festive));
        assert_eq!(find("history"), Some(Place::History)); // English, in a Russian window
        assert_eq!(find("отменить"), Some(Place::History));
        assert_eq!(find("клавиши"), Some(Place::Keys));
        assert_eq!(find("histroy"), Some(Place::History)); // a slip
        for words in ["версия", "версия modivi", "modivi version", crate::net::update::CURRENT] {
            assert_eq!(find(words), Some(Place::Update), "«{words}»");
        }
        for words in ["специальные возможности", "доступность", "крупный текст", "контраст", "диктор", "accessibility"] {
            assert_eq!(find(words), Some(Place::Access), "«{words}»");
        }
        // English is there for every place (a missing text would come back as its id).
        assert!(crate::i18n::in_english(named).iter().all(|(_, t, w)| !t.starts_with("search-") && !w.starts_with("search-")));
    }

    #[test]
    fn a_mods_settings_and_what_finds_one() {
        let dir = crate::testkit::temp("search");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        let file = dir.join("config").join("cool.json");
        std::fs::write(&file, r#"{ "_comment": "x", "showFog": true, "fogStart": 8, "render": { "showFog": false }, "title": "Hello there, a long title" }"#).unwrap();
        let want = Want { owner: None, name: "cool.json".into(), jar: None, files: vec![(file.clone(), "cool.json".into())] };
        let t = read_mod(want, 1, "ru_ru");
        let names: Vec<&str> = t.rows.iter().map(|r| t.name(r)).collect();
        assert_eq!(names, ["Show fog", "Fog start", "Show fog", "Title"]); // no "_comment"
        // "Show fog" is there twice: those are pointed at by their keys; "Fog start" by its name.
        let finds: Vec<&str> = t.rows.iter().map(|r| t.find(r)).collect();
        assert_eq!(finds, ["showFog", "Fog start", "render.showFog", "Title"]);
        assert_eq!(t.rows[0].value, Short::On);
        assert_eq!((t.rows[3].value, t.part(&t.rows[3], 3)), (Short::Text, "Hello there, a …"));
        assert_eq!((t.rows[1].value, t.part(&t.rows[1], 3)), (Short::Text, "8"));
        assert_eq!(std::mem::size_of::<Setting>(), 16);
        // Read again only when the file changes.
        let w = || Want { owner: None, name: "cool.json".into(), jar: None, files: vec![(file.clone(), "cool.json".into())] };
        let first = read_tunes(vec![w()], Vec::new(), "ru_ru");
        let again = read_tunes(vec![w()], first.clone(), "ru_ru");
        assert!(Arc::ptr_eq(&first[0], &again[0]));
        let other = read_tunes(vec![w()], first.clone(), "en_us");
        assert!(!Arc::ptr_eq(&first[0], &other[0]));
        // JSON with comments, under a name of its own.
        let noted = dir.join("config").join("cool.jsonc");
        std::fs::write(&noted, "{\n  // Whether the fog is there.\n  \"showFog\": true,\n}\n").unwrap();
        let t = read_mod(Want { owner: None, name: "cool.jsonc".into(), jar: None, files: vec![(noted, "cool.jsonc".into())] }, 1, "ru_ru");
        assert_eq!(t.rows.iter().map(|r| t.name(r)).collect::<Vec<_>>(), ["Show fog"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
