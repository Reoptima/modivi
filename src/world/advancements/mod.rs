//! «Достижения» of a world's window: what the game and the mods set to achieve, how far each player is, what is still to do
//! and when all was done.
//!
//! What there is to achieve (`defs.rs`) and what each thing asks for (`parts.rs`), what the players have (`record.rs`), where
//! the biomes still to be visited are (`land.rs`), the pictures (`pics.rs`), and what is drawn: the tab (`view.rs`), the one
//! chosen (`one_view.rs`), the days (`days_view.rs`), the players (`people_view.rs`); what is done, for the picture of the
//! world (`feats.rs`). Here: what the tab holds, and what is read for it in the background. Nothing is written to the world.

mod days_view;
mod defs;
pub(super) mod feats;
mod land;
mod one_view;
mod parts;
mod people_view;
mod pics;
mod record;
#[cfg(test)]
mod tests;
mod view;

pub(super) use people_view::controls;
pub(super) use view::{edge, panel_fill, tab};

use super::draw::Colors;
use super::loot::packs::Mod;
use super::marks::{self, Layer};
use super::{Win, map};
use crate::game::jar;
use crate::game::model::{Kind, Profile, Report};
use crate::game::scan;
use defs::Set;
use eframe::egui;
use record::{Count, Day, Record, Stamp};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// How often the players' files are looked at while the world is played, in seconds.
const EACH: f64 = 5.0;
/// Players counted at a time: a server's hundreds come a few at a time.
const AT_ONCE: usize = 24;
/// Threads that read another dimension while the game is closed.
const THREADS: usize = 4;

/// What the advancements are read from: the game the world is played in and its mods.
#[derive(Default)]
pub(super) struct From {
    pub rules: Option<(PathBuf, Profile)>, // the game that has them, its folder first
    pub words: Option<(PathBuf, Profile)>, // the one whose words they are told in: a server has English alone
    pub mods: Vec<Mod>,
    pub loaded: HashSet<String>,
    pub titles: HashMap<String, String>,
}

impl From {
    pub(super) fn of(rules: Option<(PathBuf, Profile)>, words: Option<(PathBuf, Profile)>, report: Option<&Report>, mods: &[Mod]) -> From {
        let mut out = From { rules, words, mods: mods.to_vec(), ..From::default() };
        for it in report.iter().flat_map(|r| &r.items).filter(|it| it.kind == Kind::Mod && it.enabled && mods.iter().any(|m| m.path == it.path)) {
            out.loaded.insert(it.local.id.clone());
            out.loaded.extend(it.local.provides.iter().map(|p| p.0.clone()));
            out.titles.insert(it.local.id.clone(), it.name().to_string());
        }
        out
    }
}

/// What is shown under the tiles.
#[derive(Clone, Copy, Default, PartialEq)]
enum Page {
    #[default]
    Left, // what is still to do
    Days,
}

/// A player of the world, with their files.
#[derive(Clone, Debug, Default, PartialEq)]
struct Person {
    uuid: String,
    name: String, // empty: not known
    seen: u64,    // when they last played
    you: bool,    // the one who plays the world alone
    file: Option<(PathBuf, Stamp)>,
    played: Option<u64>, // ticks
    count: Option<Count>,
    counted: Option<Stamp>, // the file as it was counted
}

/// The tab's own state.
#[derive(Default)]
pub(super) struct State {
    from: Arc<From>,
    set: Option<Arc<Set>>,
    lost: bool, // there is no game to read them from
    people: Vec<Person>, // the one whose world it is, then the last seen first
    who: String,         // whose they are now, by the UUID
    next: Option<String>, // another chosen: what is here stays till theirs is read
    record: Option<Arc<Record>>,
    recorded: Option<(String, Option<Stamp>)>, // whose, and their file as it was
    busy: bool,
    looked: Option<f64>, // when the files were last looked at
    focused: bool,       // the window had the focus
    page: Page,
    source: Option<usize>, // whose are shown; none: all together
    def: Option<usize>,    // the one chosen
    told: bool,            // what is worked out from the record below is of what is shown now
    nearly: Vec<usize>,
    days: Vec<Day>,
    pics: pics::Pics,
    land: land::Lands,
    all: bool,        // all that is lacking is told, not the first of it
    to_def: bool,     // the one chosen is brought into sight
    light: Option<Light>, // «Показать» for another dimension than the map shows
    wide: f32,            // how wide the tab's own buttons are
    under: bool,          // they stand under the tabs: beside them there is no room
    recap: bool,          // the picture of the world is asked for
}

/// A biome to light on a dimension's map once the land there is read.
struct Light {
    dim: usize,
    biome: u8,
    from: (f64, f64), // the nearest to this block
    at: super::cut::Pos,
}

/// What is read in the background.
pub(super) enum Ask {
    Look(Box<Look>),
    Count(Arc<Set>, PathBuf, Vec<(String, Option<(PathBuf, Stamp)>)>),
    Pics(Vec<pics::Pic>, Arc<Colors>),
    Land(land::Ask, Arc<Colors>),
}

/// The advancements, if they are not read yet, and the players.
pub(super) struct Look {
    from: Arc<From>,
    world: PathBuf,
    colors: Arc<Colors>,
    set: Option<Arc<Set>>,
    who: String,
    was: Option<(String, Option<Stamp>)>, // whose record is here, as of which file
    people: Vec<(String, String, u64)>,   // known from the world's own files: UUID, name, when last seen
    host: Option<String>,
    names: Vec<(String, String)>,
}

/// What came of it.
pub enum Told {
    Look(Box<Looked>),
    Count(Vec<Counted>),
    Pics(pics::Made),
    Land(String, land::Nearest, Arc<AtomicBool>), // and whether it was told to stop
}

/// A player counted: whose, how long they played, their file as it was, how much of each is done.
type Counted = (String, u64, Option<Stamp>, Option<Count>);

pub struct Looked {
    set: Option<Arc<Set>>,
    people: Vec<Person>,
    asked: String, // whose were asked for; theirs may be gone, then it is another's
    who: String,
    record: Option<(Option<Stamp>, Option<Record>)>, // none: as it was
}

impl State {
    pub(super) fn new(from: From) -> State {
        State { from: Arc::new(from), focused: true, ..State::default() }
    }

    /// The tab is opened: the files may have changed.
    pub(super) fn look_again(&mut self) {
        self.looked = None;
    }

    fn person(&self) -> Option<&Person> {
        self.people.iter().find(|p| p.uuid == self.who)
    }

    /// Shows another player.
    fn choose(&mut self, uuid: &str) {
        if self.next.as_deref().unwrap_or(&self.who) != uuid {
            (self.next, self.looked) = (Some(uuid.to_string()), None);
        }
    }

    /// What the record tells of what is shown, worked out once.
    fn tell(&mut self) {
        let (Some(set), Some(r), false) = (&self.set, &self.record, self.told) else { return };
        self.told = true;
        self.nearly = record::nearly(set, r);
        self.days = match self.source.and_then(|s| set.sources.get(s)) {
            Some(s) => record::days(r, s.defs.iter().copied()),
            None => record::days(r, 0..set.defs.len()),
        };
        // What is chosen stays so while it is among those shown.
        let here = |d: usize| self.source.is_none_or(|s| set.defs[d].source == s) && !(set.defs[d].hidden && r.got[d].at.is_none());
        if self.def.is_none_or(|d| !here(d) || self.source.is_none() && !self.nearly.contains(&d)) {
            let of = |d: &usize| here(*d);
            let first = self.source.and_then(|s| set.sources[s].defs.iter().copied().filter(of).min_by_key(|&d| r.got[d].at.is_some()));
            self.def = self.nearly.iter().copied().find(of).or(first);
        }
    }

    /// Shows those of a source (none: all together).
    fn show(&mut self, source: Option<usize>) {
        if self.source != source {
            (self.source, self.told, self.all) = (source, false, false);
        }
    }

    /// Shows one of them.
    fn pick(&mut self, def: usize) {
        if self.def != Some(def) {
            (self.def, self.all) = (Some(def), false);
        }
    }

    pub(super) fn arrived(&mut self, ctx: &egui::Context, told: Told) {
        match told {
            Told::Look(l) => {
                self.busy = false;
                if let Some(set) = l.set {
                    self.lost = false;
                    self.set = Some(set);
                } else if self.set.is_none() {
                    self.lost = true;
                }
                // What was counted of them holds while their files are the same.
                let mut people = l.people;
                for p in &mut people {
                    if let Some(o) = self.people.iter().find(|o| o.uuid == p.uuid) {
                        (p.played, p.count, p.counted) = (o.played, o.count.clone(), o.counted);
                    }
                }
                self.people = people;
                if self.next.as_ref().is_some_and(|n| *n != l.asked) {
                    self.looked = None; // another was chosen meanwhile
                } else {
                    self.next = None;
                    let other = self.who != l.who;
                    if other {
                        (self.who, self.told, self.land.told_by) = (l.who, false, None);
                    }
                    if let Some((stamp, r)) = l.record {
                        // A file caught half written: what was read before stays till the next time.
                        if let Some(r) = r {
                            (self.record, self.told) = (Some(Arc::new(r)), false);
                        } else if self.record.is_none() || other {
                            let n = self.set.as_ref().map_or(0, |s| s.defs.len());
                            (self.record, self.told) = (Some(Arc::new(Record { got: vec![record::Got::default(); n], unknown: 0 })), false);
                        }
                        self.recorded = Some((self.who.clone(), stamp));
                    }
                }
            }
            Told::Count(all) => {
                self.busy = false;
                for (uuid, played, stamp, count) in all {
                    if let Some(p) = self.people.iter_mut().find(|p| p.uuid == uuid) {
                        (p.played, p.counted) = (Some(played), stamp);
                        p.count = count.or(p.count.take());
                    }
                }
            }
            Told::Pics(made) => self.pics.arrived(ctx, made),
            // Told to stop, it was read in part, or before fair play was switched: the same dimension may be asked of anew.
            Told::Land(dim, near, stop) => {
                if let Some(t) = self.land.there.get_mut(&dim).filter(|_| !stop.load(Ordering::Relaxed)) {
                    t.1 = Some(near);
                }
            }
        }
    }
}

impl Ask {
    pub(super) fn make(self) -> Told {
        match self {
            Ask::Look(l) => Told::Look(Box::new(l.make())),
            Ask::Count(set, world, all) => {
                let one = |(uuid, file): (String, Option<(PathBuf, Stamp)>)| {
                    let count = file.as_ref().and_then(|(p, _)| record::read(p, &set)).map(|r| r.count());
                    let played = marks::played(&world, &uuid);
                    (uuid, played, file.map(|f| f.1), count)
                };
                Told::Count(all.into_iter().map(one).collect())
            }
            Ask::Pics(all, colors) => Told::Pics(pics::make(all, &colors)),
            Ask::Land(a, colors) => {
                let stop = a.stop.clone();
                let (dim, near) = a.make(&colors);
                Told::Land(dim, near, stop)
            }
        }
    }
}

impl Look {
    fn make(self) -> Looked {
        let set = self.set.clone().or_else(|| read_set(&self.from, &self.world, &self.colors).map(Arc::new));
        let mut people: Vec<Person> = self.people.iter().map(|(uuid, name, seen)| Person { uuid: uuid.to_ascii_lowercase(), name: name.clone(), seen: *seen, ..Person::default() }).collect();
        for (uuid, path) in record::files(&self.world) {
            let Some(stamp) = record::stamp(&path) else { continue };
            let k = people.iter().position(|p| p.uuid == uuid).unwrap_or_else(|| {
                let name = self.names.iter().find(|n| n.0.eq_ignore_ascii_case(&uuid)).map(|n| n.1.clone()).unwrap_or_default();
                people.push(Person { uuid, name, seen: crate::time::modified(&path).unwrap_or(0), ..Person::default() });
                people.len() - 1
            });
            people[k].file = Some((path, stamp));
        }
        for p in &mut people {
            p.you = self.host.as_ref().is_some_and(|h| h.eq_ignore_ascii_case(&p.uuid));
        }
        people.sort_by(|a, b| (b.you, b.seen).cmp(&(a.you, a.seen)).then_with(|| a.name.cmp(&b.name)));
        let who = if people.iter().any(|p| p.uuid == self.who) { self.who.clone() } else { people.first().map_or_else(String::new, |p| p.uuid.clone()) };
        let file = people.iter().find(|p| p.uuid == who).and_then(|p| p.file.clone());
        let now = file.as_ref().map(|f| f.1);
        let same = self.set.is_some() && self.was == Some((who.clone(), now));
        let record = set.as_ref().filter(|_| !same).map(|set| {
            let mut r = file.and_then(|f| record::read(&f.0, set));
            r.iter_mut().for_each(|r| r.by_the_clock(|at| crate::os::local_offset(at.max(0) as u64)));
            (now, r)
        });
        Looked { set, people, asked: self.who, who, record }
    }
}

/// What there is to achieve in a world.
fn read_set(from: &From, world: &Path, colors: &Colors) -> Option<Set> {
    let (root, p) = from.rules.as_ref()?;
    let lang = crate::i18n::game_code();
    let words = [(&from.words, lang), (&from.rules, "en_us")].map(|(whose, c)| whose.as_ref().and_then(|(root, p)| jar::game_lang(root, p, c)).map(|b| jar::lang_map(&b)).unwrap_or_default());
    let game = p.game_jar(root);
    defs::read(&defs::Where { game: &game, format: scan::game_info(root, p).1, mods: &from.mods, loaded: &from.loaded, titles: &from.titles, jars: colors.jars().1, world, lang, words: &words })
}

/// What is to be read for the tab now.
pub(super) fn asks(w: &mut Win, ctx: &egui::Context, now: f64) -> Vec<Ask> {
    let mut out = Vec::new();
    let open = w.tab == super::Tab::Advancements;
    if !open || w.dims.is_none() {
        return out;
    }
    map::read_on(ctx, w, now);
    let focused = ctx.input(|i| i.focused);
    let s = &mut w.advancements;
    if focused && !s.focused {
        s.looked = None; // the game may have been played meanwhile
    }
    s.focused = focused;
    if w.live.open {
        let left = s.looked.map_or(0.0, |t| (t + EACH - now).max(0.0));
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.max(0.05)));
    }
    if !s.busy && (s.looked.is_none_or(|t| w.live.open && now - t >= EACH)) {
        (s.busy, s.looked) = (true, Some(now));
        out.push(Ask::Look(Box::new(look(&w.layer, s, &w.dir, &w.colors))));
    }
    if let Some(set) = s.set.clone().filter(|_| !s.busy) {
        let stamp = |p: &Person| p.file.as_ref().map(|f| f.1);
        let some: Vec<(String, Option<(PathBuf, Stamp)>)> = s.people.iter().filter(|p| p.played.is_none() || p.counted != stamp(p)).take(AT_ONCE).map(|p| (p.uuid.clone(), p.file.clone())).collect();
        if !some.is_empty() {
            s.busy = true;
            out.push(Ask::Count(set, w.dir.clone(), some));
        }
    }
    if let Some(all) = s.pics.ask() {
        out.push(Ask::Pics(all, w.colors.clone()));
    }
    out.extend(land_ask(w));
    out
}

fn look(layer: &Layer, s: &State, world: &Path, colors: &Arc<Colors>) -> Look {
    Look {
        from: s.from.clone(),
        world: world.to_path_buf(),
        colors: colors.clone(),
        set: s.set.clone(),
        who: s.next.as_ref().unwrap_or(&s.who).clone(),
        was: s.recorded.clone(),
        people: layer.players.iter().filter(|p| !p.uuid.is_empty()).map(|p| (p.uuid.clone(), p.name.clone(), p.seen)).collect(),
        host: layer.host.clone(),
        names: layer.names.clone(),
    }
}

/// The biomes still to be visited of the one chosen: each with the dimensions it may be in.
fn wanted(s: &State) -> Vec<(&str, land::Home)> {
    let (Some(set), Some(r), Some(d), Page::Left) = (&s.set, &s.record, s.def, s.page) else { return Vec::new() };
    let (def, got) = (&set.defs[d], &r.got[d]);
    let lacking = def.needs.iter().filter(|g| !got.parts.iter().any(|p| g.contains(&p.0))).flatten();
    let biomes = lacking.filter_map(|&p| if let parts::About::Biome(b) = &def.parts[p as usize].about { Some(b.as_str()) } else { None });
    biomes.map(|b| (b, set.homes.get(b).copied().unwrap_or_default())).collect()
}

/// A dimension the map does not show, where a biome still to be visited may be: read once.
fn land_ask(w: &mut Win) -> Option<Ask> {
    let shown = w.map.as_ref()?.dim.id.clone();
    let all = w.dims.as_ref()?;
    let s = &w.advancements;
    if s.land.there.values().any(|t| t.1.is_none()) {
        return None; // one at a time
    }
    let there: HashSet<&str> = wanted(s).into_iter().filter(|(_, h)| !h.under).flat_map(|(_, h)| land::dims(h, all.iter().map(|d| d.id.as_str()))).collect();
    let stands = |dim: &str| w.layer.players.iter().find(|p| p.uuid.eq_ignore_ascii_case(&s.who) && p.dim == dim);
    let whose = |dim: &str| if stands(dim).is_some() { s.who.as_str() } else { "" };
    let d = all.iter().find(|d| d.id != shown && there.contains(d.id.as_str()) && s.land.there.get(&d.id).is_none_or(|t| t.0 != whose(&d.id)))?;
    let cut = w.cut_of(&d.id);
    let kept = w.kept_of(&d.id, cut.1);
    let from = stands(&d.id).map_or((0.0, 0.0), |p| (p.pos[0], p.pos[2]));
    let whose = whose(&d.id).to_string();
    let ask = land::Ask {
        dim: d.id.clone(),
        dir: d.dir.clone(),
        regions: d.regions.clone(),
        cut,
        kept,
        from,
        sight: w.fair.on.then_some(w.fair.sight),
        threads: if w.live.gives_way() { 1 } else { THREADS },
        stop: s.land.stop.0.clone(),
    };
    w.advancements.land.there.insert(ask.dim.clone(), (whose, None));
    Some(Ask::Land(ask, w.colors.clone()))
}

/// Fair play was switched: where the biomes are is told anew.
pub(super) fn land_anew(w: &mut Win) {
    w.advancements.land = land::Lands::default();
}

/// Once the map of another dimension is there: the biome «Показать» was pressed for is lit on it.
pub(super) fn shown(w: &mut Win) {
    let Some(l) = &w.advancements.light else { return };
    if l.dim != w.dim {
        w.advancements.light = None; // another was chosen meanwhile
    } else if w.map.as_ref().is_some_and(|m| m.areas.contains_key(&(l.at.0 >> 5, l.at.1 >> 5))) {
        let (biome, from) = (l.biome, l.from);
        w.advancements.light = None;
        super::find::light_biome(w, biome, from);
    }
}
