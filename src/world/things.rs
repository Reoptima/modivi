//! What finding knows of the things, the traders and the mobs of the world (`census.rs` reads them): they are read once they are
//! wanted — players, mobs and traders when one begins to find, the containers when words are typed — and what the words find
//! comes as lots: one kind of thing, mob or offer, with all its places, the nearest to the player first. Fair play tells
//! only of where players were.

use super::census::{self, Census, Key, Mob, Reader, Told, What};
use super::hint::{Gate, Hint};
use super::loot::sealed::{Kind, Sealed};
use super::find::{self, fit_in, words_in};
use super::owners::Owners;
use super::marks::{NETHER, OVERWORLD, Player};
use super::naming::{Names, enchant_key, work_keys};
use super::stack::Stack;
use super::thing_icons::{Icons, egg, tool};
use super::trade::{Offer, Trader};
use super::{Map, Win, fair, layers};
use crate::matching::{Ask, Part, Whose, fold};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

/// No more lots of one section are shown, places of one kept.
pub(super) const LOTS: usize = 40;
const MOST: usize = 20_000;

/// How often what is found is made again while the world is read (seconds).
const EACH: f64 = 0.5;

#[derive(Default)]
pub(super) struct Things {
    pub census: Census,
    pub icons: Icons,
    dims: Vec<String>,       // the dimensions, as `census::Key` numbers them
    reader: Option<Reader>,
    want: (bool, bool),      // mobs, land: to be read (`start`)
    asked: (bool, bool),     // and asked for
    files: [Option<usize>; 2], // how many files of mobs, of land there are, once they are listed
    read: [usize; 2],        // how many of them were read
    old: bool,               // before 1.17: the mobs are in the land's files
    stale: bool,             // the game wrote since, or land was trimmed: what was read is looked at again
    fresh: Vec<Key>,         // files that were not there before
    pub seen: u32,           // what is known changed so many times
    herds: u32,              // and of the mobs
    told_herds: u32,         // (when that was told last)
    lang: &'static str,      // of the names
    changed: bool,
    moved: bool,             // a file was read again: what is lit may be elsewhere in it
    whole: bool,             // when it was told last, all that was asked for was read: what is lit has all its places
    at: f64,                 // when that was told last
    names: HashMap<String, String>, // mods' things and blocks
    own: HashMap<String, String>,   // mods' enchantments, mobs, works
    asked_names: HashSet<String>,   // looked for among the mods' words
    naming: bool,
    told: u32,                   // what was known when names were last looked for (`seen`)
    met: HashSet<String>,        // what 3D shows of mods: its mobs and their things, by ids
    told_met: usize,             // how many of them there were then
    labels: Vec<Label>,      // of `Census::kinds`
    labelled: u32,           // the words they are made of changed so many times
    said: u32,
    pub(super) index: Option<(Made, Index)>, // the traders and mobs by what they are found by
    pub level: Option<super::things_view::Level>, // a place to find the map's cut for
    drawing: bool, // what the game will put in containers nobody opened yet is drawn in the background (`loot_ask`)
}

/// What lists are made of: `Things::told_herds`, the words, the dimension, the language, fair play and its "came near".
pub(super) type Made = (u32, u32, String, &'static str, u32);

/// What a kind of thing is found by.
struct Label {
    name: String,
    folded: String,
    enchants: Vec<(String, String)>, // and folded
}

/// A mob or a trader's offer that may be found: what it is, where those are (its file, its number there, its price).
struct Head {
    lot: Lot,
    folded: String,
    of: Vec<(u32, u32, Option<i64>)>,
    ns: String, // whom it comes from, for `@`: the namespace of the mob, the work, the thing sold
}

/// The traders and mobs by what they are found by.
#[derive(Default)]
pub(super) struct Index {
    keys: Vec<Key>,
    traders: Vec<Head>,
    mobs: Vec<Head>,
    works: HashSet<String>,
    all: usize, // mobs
    here: (usize, usize), // traders and pets of the dimension shown
}

/// Where one of a lot is: in which file's part, and which of its holders or mobs.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spot {
    pub key: Key,
    pub index: u32,
    pub what: Is,
    pub dim: u16,
    pub at: [f32; 3],
    pub n: u32,
    pub deep: bool,         // in a box or a bag there
    pub price: Option<i64>, // a trader's
    id: u32,                // what it is (`Census::name`), and which: where it is after its file is read again
    uuid: [i32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Is {
    Holder(What),
    Mob,
    Trader,
}

/// What a lot is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Of {
    Thing,
    Sells,
    Buys,
    Work,
    Mob,
    Named, // mobs of one name, and pets
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Lot {
    pub key: String,
    pub of: Of,
    pub name: String,
    pub face: Stack, // whose picture stands for it
    pub kinds: Vec<u32>, // of things (`Census::kinds`)
    pub n: u64,
    pub rank: u8,
    pub own: bool,
    pub spots: Vec<Spot>,
}

impl Lot {
    /// The least a trader takes for it, in emeralds.
    pub fn price(&self) -> Option<i64> {
        self.spots.iter().filter_map(|s| s.price).min()
    }
}

/// What words found, or all there is for none.
#[derive(Clone, Debug, Default)]
pub(super) struct Found {
    pub things: Vec<Lot>,
    pub traders: Vec<Lot>,
    pub mobs: Vec<Lot>,
    pub more: [usize; 3], // how many lots more there are of each
    pub all: [usize; 3],  // how many traders and mobs there are (things: none), not only in the lots listed
    pub ahead: Vec<Coming>,
}

pub(super) use super::foresee::Found as Coming;

// ---------- reading ----------

/// Players, mobs and traders are wanted now; `land`: what the containers hold too.
pub(super) fn want(w: &mut Win, land: bool) {
    w.things.want.0 = true;
    w.things.want.1 |= land || w.things.old;
}

/// What is wanted and not read yet, is read; `send` takes what a file told.
pub(super) fn start(w: &mut Win, send: impl Fn(Told) + Clone + Send + 'static) {
    let gives_way = w.live.gives_way();
    if let Some(r) = &w.things.reader {
        r.game(gives_way);
    }
    if !w.things.want.0 {
        return;
    }
    let Some(dims) = w.dims.as_ref().filter(|d| !d.is_empty()) else { return };
    let t = &mut w.things;
    if t.dims.is_empty() {
        t.dims = dims.iter().map(|d| d.id.clone()).collect();
    }
    let reader = t.reader.get_or_insert_with(|| Reader::start(w.dir.clone(), dims.iter().map(|d| d.dir.clone()).collect(), w.dim, gives_way, send));
    if !std::mem::replace(&mut t.asked.0, true) {
        reader.list(false);
        reader.players(w.layer.players.clone());
    }
    if t.want.1 && !std::mem::replace(&mut t.asked.1, true) {
        reader.list(true);
    }
    // Once all that was asked for is read, what was written meanwhile.
    if t.stale && t.settled() {
        t.stale = false;
        let fresh: Vec<Key> = std::mem::take(&mut t.fresh).into_iter().filter(|k| !t.census.parts.contains_key(k) && (t.want.1 || matches!(k, Key::Mobs(..)))).collect();
        if let Some(r) = &t.reader {
            r.again(t.census.files().into_iter().chain(fresh.into_iter().map(|k| (k, None))));
        }
    }
}

/// Whether the mobs, and the traders among them, are known.
pub(super) fn traders_read(w: &Win) -> bool {
    let t = &w.things;
    t.mobs_read() && (!t.old || (t.asked.1 && reading(w).is_none()))
}

/// A file was read, or the files listed.
pub(super) fn arrived(w: &mut Win, told: Told) {
    let t = &mut w.things;
    match told {
        Told::Listed { land, files, old } => {
            t.files[land as usize] = Some(files);
            t.changed = true;
            if !land {
                t.old = old;
                t.want.1 |= old;
            }
        }
        Told::Read(read) => {
            let again = t.census.parts.contains_key(&read.key);
            if t.put(*read) && again {
                super::foresee::written(w); // a villager may have come to a level since
            }
        }
    }
}

/// Whether what is known is told anew now: at most twice a second while files come; when it will be, if not yet.
pub(super) fn tell(w: &mut Win, now: f64) -> Option<f64> {
    if std::mem::take(&mut w.things.moved) {
        follow(w);
    }
    let busy = reading(w).is_some() || !w.things.mobs_read();
    let t = &mut w.things;
    if !t.changed {
        return None;
    }
    if now - t.at < EACH && busy {
        return Some(EACH - (now - t.at));
    }
    (t.changed, t.at, t.seen, t.told_herds) = (false, now, t.seen + 1, t.herds);
    let whole = t.settled();
    if !std::mem::replace(&mut t.whole, whole) {
        grow(w);
    }
    None
}

/// How far the containers are read: the files done, of all; None: not being read.
pub(super) fn reading(w: &Win) -> Option<(usize, usize)> {
    let t = &w.things;
    if !t.asked.1 {
        return t.want.1.then_some((0, 1));
    }
    let all = t.files[1].unwrap_or(usize::MAX);
    (t.read[1] < all).then_some(if all == usize::MAX { (0, 1) } else { (t.read[1], all) })
}

/// As if the chests of the world were still being read, far from done (`reading`): what a test of the window draws.
#[cfg(test)]
pub(super) fn still_reading(w: &mut Win) {
    let t = &mut w.things;
    (t.asked.1, t.files[1], t.read[1]) = (true, Some(1000), 430);
}

/// The game wrote to the world, or its land was trimmed: what was read is looked at again (`fresh`: regions that were not
/// there); `players`: so are they.
pub(super) fn written(w: &mut Win, dim: &str, fresh: &[(i32, i32)], players: bool) {
    let t = &mut w.things;
    let Some(r) = t.reader.as_ref() else { return };
    t.stale = true;
    if let Some(k) = t.dims.iter().position(|d| d == dim).map(|k| k as u16) {
        t.fresh.extend(fresh.iter().flat_map(|p| [Key::Land(k, p.0, p.1), Key::Mobs(k, p.0, p.1)]));
    }
    if players {
        r.players(w.layer.players.clone());
    }
    super::foresee::written(w);
}

/// What is lit, and the trader looked at, where they are now that their files were read again.
fn follow(w: &mut Win) {
    let mut lot = find::take_lot(&mut w.find);
    let mut trader = w.trader.take();
    let mut next = w.foresee.shown.take();
    let c = &w.things.census;
    let (of_lot, of_next) = (lot.iter().flat_map(|l| &l.spots), next.iter().flat_map(|n| &n.near));
    let wanted: HashSet<[i32; 4]> = of_lot.chain(of_next).chain(trader.iter().map(|t| &t.spot)).map(|s| s.uuid).filter(|u| *u != [0; 4]).collect();
    let (mut mobs, mut holders) = (HashMap::<[i32; 4], (Key, u32)>::new(), HashMap::<[i32; 4], (Key, u32)>::new());
    for (k, p) in c.parts.iter().filter(|_| !wanted.is_empty()) {
        mobs.extend(p.mobs.iter().enumerate().filter(|(_, m)| wanted.contains(&m.uuid)).map(|(n, m)| (m.uuid, (*k, n as u32))));
        holders.extend(p.holders.iter().enumerate().filter(|(_, h)| wanted.contains(&h.uuid)).map(|(n, h)| (h.uuid, (*k, n as u32))));
    }
    let find = |s: &mut Spot| {
        let there = match s.what {
            Is::Holder(What::Player | What::Ender | What::Block) => {
                let Some(p) = c.parts.get(&s.key) else { return };
                let same = |h: &census::Holder| Is::Holder(h.what) == s.what && h.id == s.id && (h.what != What::Block || h.at == s.at);
                // Most are where they were.
                let n = if p.holders.get(s.index as usize).is_some_and(same) { Some(s.index) } else { p.holders.iter().position(same).map(|n| n as u32) };
                n.map(|n| (s.key, n))
            }
            Is::Holder(_) => holders.get(&s.uuid).copied(),
            Is::Mob | Is::Trader => mobs.get(&s.uuid).copied(),
        };
        let Some((key, n)) = there else { return };
        let at = c.parts.get(&key).and_then(|p| match s.what {
            Is::Holder(_) => p.holders.get(n as usize).map(|h| h.at),
            _ => p.mobs.get(n as usize).map(|m| m.at),
        });
        if let Some(at) = at {
            (s.key, s.index, s.at) = (key, n, at);
            s.dim = key.dim().unwrap_or(s.dim);
        }
    };
    lot.iter_mut().flat_map(|l| &mut l.spots).for_each(find);
    trader.iter_mut().for_each(|t| find(&mut t.spot));
    next.iter_mut().flat_map(|n| &mut n.near).for_each(find);
    if let Some(l) = lot {
        find::give_lot(&mut w.find, l);
    }
    (w.trader, w.foresee.shown) = (trader, next);
}

/// What is lit, with the places met since: it was lit while the world was still being read. The place gone to stays so.
fn grow(w: &mut Win) {
    let Some(old) = find::take_lot(&mut w.find) else { return };
    let Some(mut new) = again(w, &old) else { return find::give_lot(&mut w.find, old) };
    // Found again nearest first: in the order chosen for it, as the list has it (the fastest horses first).
    find::order_lot(w, &mut new);
    if let Some(s) = old.spots.get(w.find.at()) {
        let same = |o: &Spot| (o.what, o.dim, o.at, o.id, o.uuid) == (s.what, s.dim, s.at, s.id, s.uuid);
        let at = new.spots.iter().position(same).unwrap_or_else(|| {
            let at = w.find.at().min(new.spots.len());
            new.spots.insert(at, s.clone());
            at
        });
        w.find.set_at(at);
    }
    find::give_lot(&mut w.find, Box::new(new));
}

/// The same lot as it would be found now. None: it is not one that was found.
fn again(w: &mut Win, lot: &Lot) -> Option<Lot> {
    prepare(w);
    let a = Around::of(w)?;
    if lot.of == Of::Thing {
        let found = std::cell::RefCell::new(None);
        // Its key tells what it is: `@` does not matter.
        let none = std::cell::RefCell::new(Owners::default());
        crate::matching::ask(w.find.asked(), |_| false, |q| {
            *found.borrow_mut() = things(&a, q, Some(&lot.key), (&mut *none.borrow_mut(), false)).0.pop();
            found.borrow().is_some()
        });
        return found.into_inner();
    }
    let (_, i) = w.things.index.as_ref()?;
    let head = i.traders.iter().chain(&i.mobs).find(|h| h.lot.key == lot.key)?;
    a.lots(vec![(lot.rank, head)], &i.keys).0.pop()
}

impl Things {
    /// Whether the mobs are others now.
    fn put(&mut self, read: census::Read) -> bool {
        let key = read.key;
        let first = !self.census.parts.contains_key(&key);
        let other = self.census.put(read);
        match key {
            Key::Land(..) if first => self.read[1] += 1,
            Key::Mobs(..) if first => self.read[0] += 1,
            _ => {}
        }
        if first || other {
            self.changed = true;
            self.moved |= !first;
            self.herds += (!matches!(key, Key::Land(..)) || self.old) as u32;
        }
        other && (matches!(key, Key::Mobs(..)) || self.old)
    }

    fn mobs_read(&self) -> bool {
        self.files[0].is_some_and(|n| self.read[0] >= n) && self.census.parts.contains_key(&Key::Players)
    }

    /// Whether all that was asked for is read.
    fn settled(&self) -> bool {
        self.mobs_read() && (!self.asked.1 || self.files[1].is_some_and(|n| self.read[1] >= n))
    }

    pub fn names<'a>(&'a self, words: &'a HashMap<String, String>) -> Names<'a> {
        Names { things: &self.names, own: &self.own, game: words }
    }

    /// The mods' words came so many times.
    pub fn words_known(&self) -> u32 {
        self.said
    }

    pub fn dim(&self, k: u16) -> &str {
        self.dims.get(k as usize).map_or("", String::as_str)
    }
}

// ---------- the mods' words ----------

/// What is named in the mods' files: ids of things and blocks, other words with whose they are.
pub(super) struct AskNames {
    ids: Vec<String>,
    words: Vec<(String, String)>,
}

/// What 3D shows is told by these ids: its mods' words for them are looked for too.
pub(super) fn met<'a>(w: &mut Win, ids: impl Iterator<Item = &'a str>) {
    w.things.met.extend(ids.filter(|i| !i.starts_with("minecraft:")).map(str::to_string));
}

/// The mods' words for what came since, to be looked for in the background.
pub(super) fn ask_names(w: &mut Win) -> Option<AskNames> {
    let t = &mut w.things;
    if t.naming || (t.told == t.seen && t.told_met == t.met.len()) {
        return None;
    }
    (t.told, t.told_met) = (t.seen, t.met.len());
    let traders: Vec<&Trader> = t.census.mobs().filter_map(|(_, m)| m.trader.as_deref()).collect();
    let mut ids: HashSet<&str> = HashSet::new();
    let mut words: HashSet<(String, String)> = HashSet::new();
    let sold = traders.iter().flat_map(|t| t.offers.iter().flatten()).flat_map(|o| [&o.buy, &o.sell].into_iter().chain(&o.also));
    for s in t.census.kinds.iter().chain(sold) {
        ids.insert(&s.id);
        words.extend(s.enchants.iter().filter_map(|(id, _)| id.split_once(':').map(|(ns, p)| (ns.to_string(), enchant_key(ns, p)))));
    }
    for n in (0..t.census.count_names() as u32).map(|n| t.census.name(n)).chain(t.met.iter().map(String::as_str)) {
        ids.insert(n);
        if let Some((ns, p)) = n.split_once(':') {
            words.insert((ns.to_string(), format!("entity.{ns}.{p}")));
        }
    }
    for work in traders.iter().filter_map(|t| t.work.split_once(':')) {
        words.extend(work_keys(work.0, work.1).map(|k| (work.0.to_string(), k)));
    }
    let of_mod = |ns: &str| ns != "minecraft";
    let ids: Vec<String> = ids.into_iter().filter(|i| i.split_once(':').is_some_and(|p| of_mod(p.0)) && !t.asked_names.contains(*i)).map(str::to_string).collect();
    let words: Vec<(String, String)> = words.into_iter().filter(|(ns, k)| of_mod(ns) && !t.asked_names.contains(k) && !w.words.contains_key(k)).collect();
    if ids.is_empty() && words.is_empty() {
        return None;
    }
    t.asked_names.extend(ids.iter().cloned().chain(words.iter().map(|w| w.1.clone())));
    t.naming = true;
    Some(AskNames { ids, words })
}

impl AskNames {
    pub(super) fn make(self, colors: &super::draw::Colors) -> (HashMap<String, String>, HashMap<String, String>) {
        let code = crate::i18n::game_code();
        let ids: Vec<&str> = self.ids.iter().map(String::as_str).collect();
        (colors.mod_names(code, &ids), colors.mod_words(code, &self.words))
    }
}

pub(super) fn named(w: &mut Win, (names, own): (HashMap<String, String>, HashMap<String, String>)) {
    let t = &mut w.things;
    t.naming = false;
    if !names.is_empty() || !own.is_empty() {
        t.names.extend(names);
        t.own.extend(own);
        t.said += 1;
        t.changed = true;
    }
}

// ---------- finding ----------

/// The names of the kinds of things that came since.
pub(super) fn label(w: &mut Win) {
    let t = &mut w.things;
    if t.labelled != t.said {
        (t.labelled, t.labels) = (t.said, Vec::new());
    }
    let names = Names { things: &t.names, own: &t.own, game: &w.words };
    let new: Vec<Label> = t.census.kinds[t.labels.len()..]
        .iter()
        .map(|s| {
            let name = names.thing(s);
            let enchant = |(id, n): &(String, i64)| {
                let e = names.enchant(id, *n);
                let folded = fold(&e);
                (e, folded)
            };
            Label { folded: fold(&name), name, enchants: s.enchants.iter().map(enchant).collect() }
        })
        .collect();
    t.labels.extend(new);
}

/// The language changed: the names are made anew, and the mods' words looked for again.
fn relabel(t: &mut Things) {
    t.labels.clear();
    (t.names, t.own) = Default::default();
    t.asked_names.clear();
    (t.told, t.index) = (u32::MAX, None);
}

/// What the traders and mobs are found by, as they are known now.
pub(super) fn prepare(w: &mut Win) {
    let lang = crate::i18n::current();
    if !["", lang].contains(&std::mem::replace(&mut w.things.lang, lang)) {
        relabel(&mut w.things);
    }
    label(w);
    super::foresee::label(w);
    let fair = if w.fair.on { w.map.as_ref().map_or(0, |m| m.fair.made) + 1 } else { 0 };
    let t = &w.things;
    let key: Made = (t.told_herds, t.said, w.map.as_ref().map_or_else(String::new, |m| m.dim.id.clone()), crate::i18n::current(), fair);
    if t.index.as_ref().is_none_or(|i| i.0 != key) {
        let (index, t) = (index(w), &mut w.things);
        t.seen += t.index.as_ref().is_some_and(|i| i.0.2 != key.2) as u32; // of another dimension now: lists too
        t.index = Some((key, index));
    }
}

/// The player last seen in a dimension, who "nearest" counts from there.
pub(super) fn player_in<'a>(w: &'a Win, dim: &str) -> Option<&'a Player> {
    w.layer.players.iter().filter(|p| p.dim == dim).max_by_key(|p| p.seen)
}

/// Where "nearest" counts from in the dimension shown: the player there, or the map's middle.
pub(super) fn from(w: &Win, map: &Map) -> (f64, f64) {
    player_in(w, &map.dim.id).map_or((map.view.x, map.view.z), |p| (p.pos[0], p.pos[2]))
}

/// How many blocks a place is from the player in its dimension; None: nobody is there, or it is on them.
pub(super) fn away(w: &Win, s: &Spot) -> Option<u64> {
    let p = player_in(w, w.things.dim(s.dim))?;
    let on_them = matches!(s.what, Is::Holder(What::Player | What::Ender)) && w.things.census.name(s.id) == p.uuid;
    (!on_them).then(|| ((s.at[0] as f64 - p.pos[0]).powi(2) + (s.at[2] as f64 - p.pos[2]).powi(2)).sqrt().round() as u64)
}

/// Where lots are told from: the dimension shown, the player there (or the map's middle), what fair play lets be told.
struct Around<'a> {
    w: &'a Win,
    map: &'a Map,
    here: u16,
    from: Vec<(f64, f64)>, // in each dimension
    me: Option<&'a Player>,
}

/// What the places of a lot are in order by: on the player or in their ender chest, the dimension shown before the others,
/// what mobs hold last, the price, how far.
type Order = ((u8, bool, u16, bool, i64), f64);

/// The first of them in that order.
fn first<T>(mut all: Vec<(Order, T)>) -> impl Iterator<Item = T> {
    let by = |a: &(Order, T), b: &(Order, T)| a.0.0.cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1));
    if all.len() > MOST {
        all.select_nth_unstable_by(MOST, by);
        all.truncate(MOST);
    }
    all.sort_by(by);
    all.into_iter().map(|x| x.1)
}

impl<'a> Around<'a> {
    fn of(w: &'a Win) -> Option<Around<'a>> {
        let map = w.map.as_ref()?;
        let here = w.things.dims.iter().position(|d| *d == map.dim.id)? as u16;
        let there = |dim: &str| player_in(w, dim).map(|p| (p.pos[0], p.pos[2])).or_else(|| (dim == map.dim.id).then(|| from(w, map)));
        // Nobody there: where a portal leads to; else the middle of that dimension (in the End one comes out there).
        let portal = |dim: &str| match dim {
            NETHER => there(OVERWORLD).map(|(x, z)| (x / 8.0, z / 8.0)),
            OVERWORLD => there(NETHER).map(|(x, z)| (x * 8.0, z * 8.0)),
            _ => None,
        };
        let from = w.things.dims.iter().map(|d| there(d).or_else(|| portal(d)).unwrap_or_default()).collect();
        let me = player_in(w, &map.dim.id).or_else(|| w.layer.players.iter().max_by_key(|p| p.seen));
        Some(Around { w, map, here, from, me })
    }

    fn far(&self, dim: u16, at: [f32; 3]) -> f64 {
        let (x, z) = self.from.get(dim as usize).copied().unwrap_or_default();
        (at[0] as f64 - x).powi(2) + (at[2] as f64 - z).powi(2)
    }

    fn order(&self, s: &Spot) -> Order {
        let mine = || self.me.is_some_and(|p| self.w.things.census.name(s.id) == p.uuid);
        let on = match s.what {
            Is::Holder(What::Player) if mine() => 0,
            Is::Holder(What::Ender) if mine() => 1,
            _ => 2,
        };
        // What a hundred pillagers hold is not what one looks for first.
        ((on, s.dim != self.here, s.dim, s.what == Is::Holder(What::Mob), s.price.unwrap_or(i64::MAX)), self.far(s.dim, s.at))
    }

    /// Whether fair play lets this be told.
    fn lets(&self, dim: u16, at: [f32; 3], what: Is) -> bool {
        if !self.w.fair.on || matches!(what, Is::Holder(What::Player | What::Ender)) {
            return true;
        }
        // What is in a chest may be another's hiding place (`layers::hides_finds`).
        if matches!(what, Is::Holder(_)) && layers::hides_finds(self.w) {
            return false;
        }
        let chunk = ((at[0].floor() as i32) >> 4, (at[2].floor() as i32) >> 4);
        dim == self.here && self.map.fair.near.as_ref().unwrap_or(&fair::UNKNOWN).near(chunk)
    }

    /// The same of a mob: one with a name, or a pet, tells where another lives.
    fn lets_mob(&self, dim: u16, m: &Mob) -> bool {
        self.lets(dim, m.at, Is::Mob) && !((m.tame || m.name.is_some()) && m.trader.is_none() && layers::hides_finds(self.w))
    }

    /// The best of the heads the words find (with how well), with their places.
    fn lots(&self, mut found: Vec<(u8, &Head)>, keys: &[Key]) -> (Vec<Lot>, usize) {
        found.sort_by(|a, b| (a.0, !a.1.lot.own, &a.1.lot.name, &a.1.lot.key).cmp(&(b.0, !b.1.lot.own, &b.1.lot.name, &b.1.lot.key)));
        let more = found.len().saturating_sub(LOTS);
        let parts = &self.w.things.census.parts;
        let lots = found
            .into_iter()
            .take(LOTS)
            .map(|(rank, h)| {
                // Of hundreds of thousands, only the first are made spots.
                let of = h.of.iter().filter_map(|&(k, n, price)| {
                    let key = *keys.get(k as usize)?;
                    let s = spot_of(key, n as usize, parts.get(&key)?.mobs.get(n as usize)?, key.dim()?, price);
                    Some((self.order(&s), (k, n, price)))
                });
                let spots = first(of.collect()).filter_map(|(k, n, price)| {
                    let key = *keys.get(k as usize)?;
                    Some(spot_of(key, n as usize, parts.get(&key)?.mobs.get(n as usize)?, key.dim()?, price))
                });
                Lot { rank, spots: spots.collect(), ..h.lot.clone() }
            })
            .collect();
        (lots, more)
    }

    /// The player's first, then the nearest; other dimensions after the one shown.
    fn sorted(&self, spots: Vec<Spot>) -> Vec<Spot> {
        first(spots.into_iter().map(|s| (self.order(&s), s)).collect()).collect()
    }
}

/// Which of these is the nearest, but what the player has on them and what mobs hold (if there is anything else).
pub(super) fn nearest(w: &Win, spots: &[Spot]) -> Option<usize> {
    let a = Around::of(w)?;
    let by = |s: &Spot| {
        let ((on, other, dim, mob, _), far) = a.order(s);
        ((on != 2, other, dim, mob), far)
    };
    (0..spots.len()).min_by(|&i, &k| {
        let (i, k) = (by(&spots[i]), by(&spots[k]));
        i.0.cmp(&k.0).then(i.1.total_cmp(&k.1))
    })
}

/// The structure a place of the map's dimension is in, of those known.
pub(super) fn structure(map: &Map, at: [f32; 3]) -> Option<u16> {
    let [x, y, z] = at.map(|v| v.floor() as i32);
    let (rx, rz) = (x >> 9, z >> 9);
    (rx - 1..=rx + 1).flat_map(|rx| (rz - 1..=rz + 1).map(move |rz| (rx, rz))).filter_map(|k| map.areas.get(&k)).flat_map(|a| a.starts.iter()).find(|(_, b)| (b[0]..=b[2]).contains(&x) && (b[1]..=b[3]).contains(&z) && (b[4] - 1..=b[5] + 1).contains(&y)).map(|s| s.0)
}

/// Whether the words find any thing, trader or mob, `@` aside (the other keyboard layout is tried when nothing is found).
pub(super) fn any(w: &Win, q: &Ask) -> bool {
    let t = &w.things;
    let groups = [t!("world_things-group-things"), t!("world_things-group-traders"), t!("world_things-group-mobs")].map(|g| fold(&g));
    t.labels.iter().any(|l| rate(q, l, &groups[0], Whose::Any).is_some())
        || t.index.as_ref().is_some_and(|(_, i)| i.traders.iter().any(|h| rank(q, h, &groups[1], Whose::Any).is_some()) || i.mobs.iter().any(|h| rank(q, h, &groups[2], Whose::Any).is_some()))
        || super::foresee::any(w, q)
}

/// How well the words find a head (`whose`: whom it comes from, for `@`).
fn rank(q: &Ask, h: &Head, group: &str, whose: Whose) -> Option<u8> {
    match h.lot.of {
        Of::Sells => fit_in(q, &h.folded, "", whose),
        Of::Buys => fit_in(q, &h.folded, "", whose).map(|r| r + 1),
        _ => fit_in(q, &h.folded, group, whose).map(|r| r.max(h.lot.rank)),
    }
}

/// What the words find; with none, the traders by their work and the mobs by their kind (things only by words). `prepare`d
/// before. `owners`: whom each lot comes from, counted when `count` (`@` typed, the mods to choose from open).
pub(super) fn found(w: &Win, q: &Ask, typed: bool, (owners, count): (&mut Owners, bool)) -> Found {
    let Some(a) = Around::of(w) else { return Found::default() };
    let mut out = Found::default();
    if typed {
        (out.things, out.more[0]) = things(&a, q, None, (owners, count));
    }
    if let Some((_, i)) = &w.things.index {
        // Counted of all, not of the lots listed: past `LOTS` kinds the section's count fell short.
        let traders = i.traders.iter().filter(|h| h.lot.of == Of::Work).map(|h| h.lot.n as usize).sum();
        out.all = [0, traders, i.all];
        let groups = [t!("world_things-group-traders"), t!("world_things-group-mobs")].map(|g| fold(&g));
        let traders = if typed { ranked(&i.traders, q, &groups[0], (owners, count)) } else { i.traders.iter().filter(|h| h.lot.of == Of::Work).map(|h| (0, h)).collect() };
        (out.traders, out.more[1]) = a.lots(traders, &i.keys);
        let mobs = if typed { ranked(&i.mobs, q, &groups[1], (owners, count)) } else { i.mobs.iter().map(|h| (h.lot.rank, h)).collect() };
        (out.mobs, out.more[2]) = a.lots(mobs, &i.keys);
        if typed {
            out.ahead = coming(w, q, &i.works, owners);
        }
    }
    out
}

/// The heads the words find, and how well; `@` keeps out those of other mods. Counted for whom they come from.
fn ranked<'h>(heads: &'h [Head], q: &Ask, group: &str, (owners, count): (&mut Owners, bool)) -> Vec<(u8, &'h Head)> {
    if !count {
        return heads.iter().filter_map(|h| Some((rank(q, h, group, Whose::Any)?, h))).collect();
    }
    heads
        .iter()
        .filter_map(|h| {
            let k = owners.of_ns(&h.ns);
            let kept = rank(q, h, group, owners.whose(k));
            if kept.is_some() || (q.by_mods() && rank(q, h, group, Whose::Any).is_some()) {
                owners.count(k, kept.is_some());
            }
            Some((kept?, h))
        })
        .collect()
}

/// What the words find of what the next villagers will sell, the nearest to come first.
fn coming(w: &Win, q: &Ask, works: &HashSet<String>, owners: &mut Owners) -> Vec<Coming> {
    let mut out = super::foresee::find(w, q, works, owners);
    out.sort_by_key(|c| (c.count, c.price));
    out.truncate(24);
    out
}

fn own(id: &str) -> bool {
    id.split_once(':').is_none_or(|p| p.0 == "minecraft")
}

/// How well words find a thing: by its name, or by an enchantment of it (then which), or by both together; the best of the
/// parts (`|`) whose `@` lets in what comes from `whose`.
fn rate<'a>(q: &Ask, l: &'a Label, group: &str, whose: Whose) -> Option<(u8, Option<&'a String>)> {
    q.parts().iter().filter(|p| p.lets(whose)).filter_map(|p| rate_part(p, l, group)).min_by_key(|r| r.0)
}

fn rate_part<'a>(p: &Part, l: &'a Label, group: &str) -> Option<(u8, Option<&'a String>)> {
    if p.keeps(&[&l.folded])
        && let Some(r) = words_in(p.words(), &l.folded, group)
    {
        return Some((r, None));
    }
    let with = |f: &str| p.keeps(&[&l.folded, f]);
    let by = l.enchants.iter().filter(|(_, f)| with(f)).find_map(|(e, f)| words_in(p.words(), f, "").map(|r| (r.max(1), Some(e))));
    by.or_else(|| l.enchants.iter().find(|(_, f)| with(f) && p.words().toks().iter().all(|t| t.fits(&l.folded) || t.fits(f))).map(|(e, _)| (2, Some(e))))
}

/// The things the words find (`only`: the lot of this key), the best first: those whose names the words fit best, the game's
/// own before the mods', by name. Only where there are any is told: with what fair play hides, a kind may have no place at
/// all. `owners`: whom each lot comes from, counted when `count`.
fn things(a: &Around, q: &Ask, only: Option<&str>, (owners, count): (&mut Owners, bool)) -> (Vec<Lot>, usize) {
    let t = &a.w.things;
    let group = fold(&t!("world_things-group-things"));
    let mut lots: Vec<Lot> = Vec::new();
    let mut whose: Vec<(usize, bool)> = Vec::new(); // of each lot: whom it comes from, and whether `@` lets it in
    let mut at: HashMap<String, usize> = HashMap::new();
    for (k, (s, l)) in t.census.kinds.iter().zip(&t.labels).enumerate() {
        let from = if count { owners.of_id(&s.id) } else { usize::MAX };
        let kept = rate(q, l, &group, if count { owners.whose(from) } else { Whose::Any });
        let Some((rank, by)) = kept.or_else(|| rate(q, l, &group, Whose::Any).filter(|_| count && q.by_mods())) else { continue };
        let name = by.as_ref().map_or_else(|| l.name.clone(), |e| t!("world_things-with", name = l.name.as_str(), what = e.as_str()));
        let key = format!("thing {} {name}", s.id);
        if only.is_some_and(|o| o != key) {
            continue;
        }
        let n = *at.entry(key.clone()).or_insert_with(|| {
            lots.push(Lot { key, of: Of::Thing, name, face: s.clone(), kinds: Vec::new(), n: 0, rank, own: own(&s.id), spots: Vec::new() });
            whose.push((from, kept.is_some()));
            lots.len() - 1
        });
        lots[n].kinds.push(k as u32);
    }
    if lots.is_empty() {
        return (lots, 0);
    }
    // Every thing in a container fair play lets be told, of the lots `of` numbers: which, its file, the entry, the
    // holder, the dimension. What the game will put in containers nobody opened only while that may be told: fair play
    // switched on after the yes hides it again (`world/hint.rs`).
    let coming = a.w.hints.gate(&a.w.fair, Hint::Loot) == Gate::Open;
    let each = |of: &[u32], f: &mut dyn FnMut(usize, Key, &census::Entry, &census::Holder, u16)| {
        for (key, p) in &t.census.parts {
            for e in &p.entries {
                let n = of.get(e.kind as usize).copied().unwrap_or(u32::MAX);
                if n == u32::MAX || (e.coming && !coming) {
                    continue;
                }
                let Some(h) = p.holders.get(e.holder as usize) else { continue };
                let dim = match h.what {
                    What::Player | What::Ender => a.w.layer.players.iter().find(|p| p.uuid == t.census.name(h.id)).and_then(|p| t.dims.iter().position(|d| *d == p.dim)).map(|k| k as u16),
                    _ => key.dim(),
                };
                if let Some(dim) = dim.filter(|&d| a.lets(d, h.at, Is::Holder(h.what))) {
                    f(n as usize, *key, e, h, dim);
                }
            }
        }
    };
    // Of many, which have a place at all is found first: places are gathered only for those told.
    let all: Vec<usize> = (0..lots.len()).collect();
    let placed = if lots.len() > LOTS || count {
        let mut placed = vec![false; lots.len()];
        each(&numbered(&lots, &all, t.census.kinds.len()), &mut |n, _, _, _, _| placed[n] = true);
        placed
    } else {
        vec![true; lots.len()]
    };
    if count {
        for (&(from, kept), _) in whose.iter().zip(&placed).filter(|(_, p)| **p) {
            owners.count(from, kept);
        }
    }
    let mut told: Vec<usize> = all.into_iter().filter(|&n| placed[n] && whose[n].1).collect();
    told.sort_by(|&x, &y| (lots[x].rank, !lots[x].own, &lots[x].name, &lots[x].key).cmp(&(lots[y].rank, !lots[y].own, &lots[y].name, &lots[y].key)));
    let more = told.len().saturating_sub(LOTS);
    told.truncate(LOTS);
    let of = numbered(&lots, &told, t.census.kinds.len());
    let mut lots: Vec<Option<Lot>> = lots.into_iter().map(Some).collect();
    let mut out: Vec<Lot> = told.iter().filter_map(|&n| lots[n].take()).collect();
    each(&of, &mut |n, key, e, h, dim| {
        let l = &mut out[n];
        l.n += e.n as u64;
        match l.spots.iter_mut().rev().take(4).find(|s| s.key == key && s.index == e.holder) {
            Some(s) => (s.n, s.deep) = (s.n.saturating_add(e.n), s.deep && e.deep),
            None => l.spots.push(Spot { key, index: e.holder, what: Is::Holder(h.what), dim, at: h.at, n: e.n, deep: e.deep, price: None, id: h.id, uuid: h.uuid }),
        }
    });
    out.retain(|l| !l.spots.is_empty());
    for l in &mut out {
        l.spots = a.sorted(std::mem::take(&mut l.spots));
    }
    (out, more)
}

/// Each kind of thing (`Census::kinds`) numbered by the lot of these it is of (`u32::MAX`: none).
fn numbered(lots: &[Lot], these: &[usize], kinds: usize) -> Vec<u32> {
    let mut of = vec![u32::MAX; kinds];
    for (n, &l) in these.iter().enumerate() {
        lots[l].kinds.iter().for_each(|&k| of[k as usize] = n as u32);
    }
    of
}

/// A thing sold, with what tells it apart: "Чародейская книга (Починка)".
pub(super) fn sold(names: &Names, s: &Stack) -> String {
    let name = names.thing(s);
    if s.enchants.is_empty() {
        return name;
    }
    let list: Vec<String> = s.enchants.iter().map(|(id, n)| names.enchant(id, *n)).collect();
    t!("world_things-with", name = name, what = list.join(", "))
}

fn spot_of(key: Key, index: usize, m: &Mob, dim: u16, price: Option<i64>) -> Spot {
    Spot { key, index: index as u32, what: if m.trader.is_some() { Is::Trader } else { Is::Mob }, dim, at: m.at, n: 1, deep: false, price, id: m.id, uuid: m.uuid }
}

/// Every mob fair play lets be told: its file, its number there, its dimension.
fn each_mob<'a>(a: &'a Around) -> impl Iterator<Item = (Key, usize, u16, &'a Mob)> {
    a.w.things.census.parts.iter().flat_map(|(k, p)| p.mobs.iter().enumerate().map(move |(n, m)| (*k, n, m))).filter_map(|(k, n, m)| {
        let dim = k.dim()?;
        a.lets_mob(dim, m).then_some((k, n, dim, m))
    })
}

/// The work of a trader, as it is listed.
pub(super) fn work_of(t: &Trader) -> &str {
    if t.who == super::trade::Who::Wandering { "minecraft:wandering_trader" } else { &t.work }
}

/// A trader's work in words.
pub(super) fn work_name(names: &Names, t: &Trader) -> String {
    if t.who == super::trade::Who::Wandering { names.mob("minecraft:wandering_trader") } else { names.work(&t.work) }
}

/// All traders and mobs by what they are found by: a line for each thing sold and bought, each work, each kind of mob, each
/// name.
fn index(w: &Win) -> Index {
    let Some(a) = Around::of(w) else { return Index::default() };
    let names = w.things.names(&w.words);
    let mut out = Index::default();
    // The heads by what makes them one: of a trader's, what is sold or bought; of a mob, its name or kind.
    let mut offers: HashMap<(Of, Stack), usize> = HashMap::new();
    let mut works: HashMap<String, usize> = HashMap::new();
    let mut kinds: HashMap<u32, usize> = HashMap::new();
    let mut named: HashMap<(u32, Option<&str>), usize> = HashMap::new();
    fn head(list: &mut Vec<Head>, lot: Lot, id: &str) -> usize {
        let ns = id.split_once(':').map_or("minecraft", |p| p.0).to_string();
        list.push(Head { folded: fold(&lot.name), lot, of: Vec::new(), ns });
        list.len() - 1
    }
    fn put(h: &mut Head, at: (u32, u32, Option<i64>)) {
        match h.of.last_mut().filter(|l| (l.0, l.1) == (at.0, at.1)) {
            Some(l) => l.2 = [l.2, at.2].into_iter().flatten().min(),
            None => {
                h.lot.n += 1;
                h.of.push(at);
            }
        }
    }
    let lot = |key: String, of: Of, name: String, face: Stack, rank: u8, own: bool| Lot { key, of, name, face, kinds: Vec::new(), n: 0, rank, own, spots: Vec::new() };
    for (key, p) in &w.things.census.parts {
        let Some(dim) = key.dim() else { continue };
        let k = out.keys.len() as u32;
        out.keys.push(*key);
        for (n, m) in p.mobs.iter().enumerate() {
            if !a.lets_mob(dim, m) {
                continue;
            }
            out.all += 1;
            if dim == a.here {
                out.here.0 += m.trader.is_some() as usize;
                out.here.1 += (m.trader.is_none() && (m.name.is_some() || m.tame)) as usize;
            }
            let (n, id) = (n as u32, w.things.census.name(m.id));
            if m.name.is_some() || m.tame {
                let i = *named.entry((m.id, m.name.as_deref())).or_insert_with(|| {
                    let kind = names.mob(id);
                    let (name, rank) = match m.name.as_deref() {
                        Some(n) => (t!("world_things-named", name = n, kind = kind), 0),
                        None => (t!("world_things-named", name = kind, kind = t!("world_map-3d-thing-tame")), 1),
                    };
                    head(&mut out.mobs, lot(format!("named {id} {:?}", m.name), Of::Named, name, egg(id), rank, true), id)
                });
                put(&mut out.mobs[i], (k, n, None));
            }
            let i = *kinds.entry(m.id).or_insert_with(|| head(&mut out.mobs, lot(format!("mobs {id}"), Of::Mob, names.mob(id), egg(id), 1, own(id)), id));
            put(&mut out.mobs[i], (k, n, None));
            let Some(t) = m.trader.as_deref() else { continue };
            let work = work_of(t);
            let i = match works.get(work) {
                Some(&i) => i,
                None => {
                    let i = head(&mut out.traders, lot(format!("work {work}"), Of::Work, work_name(&names, t), tool(work), 0, own(work)), work);
                    works.insert(work.to_string(), i);
                    i
                }
            };
            put(&mut out.traders[i], (k, n, None));
            for o in t.offers.iter().flatten() {
                let sells = (o.sell.id != EMERALD).then_some((Of::Sells, &o.sell, in_emeralds(o)));
                let buys = [Some(&o.buy), o.also.as_ref()].into_iter().flatten().filter(|s| s.id != EMERALD && o.sell.id == EMERALD).map(|s| (Of::Buys, s, None));
                for (of, s, price) in sells.into_iter().chain(buys) {
                    let s = census::plain(s);
                    let i = match offers.get(&(of, s.clone())) {
                        Some(&i) => i,
                        None => {
                            let key = format!("{of:?} {} {:?} {:?} {:?}", s.id, s.enchants, s.name, s.potion);
                            let i = head(&mut out.traders, lot(key, of, sold(&names, &s), s.clone(), 0, own(&s.id)), &s.id);
                            offers.insert((of, s), i);
                            i
                        }
                    };
                    put(&mut out.traders[i], (k, n, price));
                }
            }
        }
    }
    out.works = works.into_keys().collect();
    out
}

/// The places of heads, as they are known (`prepare`d before).
fn spots_of<'a>(w: &'a Win, heads: impl Iterator<Item = &'a Head> + 'a) -> impl Iterator<Item = (Spot, &'a Head)> + 'a {
    let keys = w.things.index.as_ref().map_or(&[][..], |i| &i.1.keys);
    heads.flat_map(|h| h.of.iter().map(move |o| (o, h))).filter_map(move |(&(k, n, price), h)| {
        let key = *keys.get(k as usize)?;
        Some((spot_of(key, n as usize, w.things.census.parts.get(&key)?.mobs.get(n as usize)?, key.dim()?, price), h))
    })
}

/// Every trader fair play lets be told, with its work.
pub(super) fn all_traders(w: &Win) -> Vec<(Spot, &str)> {
    let heads = w.things.index.iter().flat_map(|i| &i.1.traders).filter(|h| h.lot.of == Of::Work);
    spots_of(w, heads).map(|(s, h)| (s, h.lot.key.strip_prefix("work ").unwrap_or(""))).collect()
}

/// Of the vaults the census read in a structure's box (`vault::count`) in the dimension shown: how many `me` opened,
/// and how many there are. None: the dimension is not read.
pub(super) fn vaults_in(w: &Win, me: [i32; 4], bb: &[i32; 6]) -> Option<(usize, usize)> {
    let here = w.map.as_ref().and_then(|m| w.things.dims.iter().position(|d| *d == m.dim.id))? as u16;
    Some(super::vault::count(w.things.census.vaults(here, bb), bb, me))
}

/// The trader at a place of the dimension shown.
pub(super) fn trader_at(w: &Win, at: [f32; 3]) -> Option<Spot> {
    let here = w.map.as_ref().and_then(|m| w.things.dims.iter().position(|d| *d == m.dim.id))? as u16;
    let far = |m: &Mob| [0, 1, 2].map(|k| (m.at[k] - at[k]).powi(2)).iter().sum::<f32>();
    let all = w.things.census.parts.iter().filter(|(k, _)| k.dim() == Some(here)).flat_map(|(k, p)| p.mobs.iter().enumerate().map(move |(n, m)| (*k, n, m)));
    all.filter(|(.., m)| m.trader.is_some() && far(m) < 1.0).min_by(|a, b| far(a.2).total_cmp(&far(b.2))).map(|(k, n, m)| spot_of(k, n, m, here, None))
}

/// The same, the nearest first.
pub(super) fn near_first(w: &Win, spots: Vec<Spot>) -> Vec<Spot> {
    match Around::of(w) {
        Some(a) => a.sorted(spots),
        None => spots,
    }
}

/// The mobs by their kinds, for the list beside the map: their lots without their places, and how many mobs there are, once
/// they are known.
pub(super) fn herd(w: &mut Win) -> Option<usize> {
    if !traders_read(w) {
        return None;
    }
    prepare(w);
    w.things.index.as_ref().map(|i| i.1.all)
}

/// The mobs' lines of that list: what each is, how many, whether all of a kind.
pub(super) fn herd_lines(w: &Win) -> Vec<(&Lot, usize)> {
    let Some((_, i)) = &w.things.index else { return Vec::new() };
    let mut all: Vec<(&Lot, usize)> = i.mobs.iter().enumerate().map(|(n, h)| (&h.lot, n)).collect();
    all.sort_by(|a, b| (a.0.rank, !a.0.own, &a.0.name, &a.0.key).cmp(&(b.0.rank, !b.0.own, &b.0.name, &b.0.key)));
    all
}

/// One of them with its places.
pub(super) fn herd_lot(w: &Win, n: usize) -> Option<Lot> {
    let (a, (_, i)) = (Around::of(w)?, w.things.index.as_ref()?);
    let h = i.mobs.get(n)?;
    a.lots(vec![(h.lot.rank, h)], &i.keys).0.pop()
}

/// The villagers of a work nearest to a level, who may be the next to come to it: the most experienced first. To the first
/// level: those nobody traded with yet.
pub(super) fn candidates(w: &Win, work: &str, level: u8) -> Vec<Spot> {
    let Some(a) = Around::of(w) else { return Vec::new() };
    let mut all: Vec<(i64, Spot)> = each_mob(&a)
        .filter_map(|(key, n, dim, m)| {
            let t = m.trader.as_deref().filter(|t| t.work == work && t.who == super::trade::Who::Villager)?;
            let next = if level == 1 { t.offers.is_none() && t.level == 1 } else { t.level < level };
            next.then(|| (t.xp, spot_of(key, n, m, dim, None)))
        })
        .collect();
    all.sort_by_key(|(xp, s)| (s.dim != a.here, -xp));
    all.into_iter().map(|c| c.1).collect()
}

/// Every mob with a name, and pets, but traders.
pub(super) fn all_pets(w: &Win) -> Vec<Spot> {
    let heads = w.things.index.iter().flat_map(|i| &i.1.mobs).filter(|h| h.lot.of == Of::Named);
    spots_of(w, heads).map(|s| s.0).filter(|s| s.what == Is::Mob).collect()
}

/// How many traders and how many pets there are in the dimension shown, once that is known.
pub(super) fn counts(w: &mut Win) -> (Option<usize>, Option<usize>) {
    if !traders_read(w) {
        return (None, None);
    }
    prepare(w);
    let here = w.things.index.as_ref().map_or((0, 0), |i| i.1.here);
    (Some(here.0), Some(here.1))
}

pub(super) const EMERALD: &str = "minecraft:emerald";

/// What is asked for it, if it is asked in emeralds.
pub(super) fn in_emeralds(o: &Offer) -> Option<i64> {
    (o.buy.id == EMERALD).then(|| o.price(0))
}

/// The mob of a spot.
pub(super) fn mob<'a>(w: &'a Win, s: &Spot) -> Option<&'a Mob> {
    // Read again since (`follow`), another may have its number.
    w.things.census.parts.get(&s.key)?.mobs.get(s.index as usize).filter(|m| !matches!(s.what, Is::Holder(_)) && (m.at, m.uuid) == (s.at, s.uuid))
}

/// A place alone as a lot: to light it.
pub(super) fn alone(w: &Win, s: &Spot) -> Lot {
    let name = place(w, s);
    Lot { key: format!("alone {:?} {}", s.key, s.index), of: Of::Named, face: face(w, s).unwrap_or_default(), name, kinds: Vec::new(), n: 1, rank: 0, own: true, spots: vec![s.clone()] }
}

/// What holds the thing of a spot.
pub(super) fn holder<'a>(w: &'a Win, s: &Spot) -> Option<&'a census::Holder> {
    w.things.census.parts.get(&s.key)?.holders.get(s.index as usize).filter(|h| Is::Holder(h.what) == s.what && (h.at, h.id, h.uuid) == (s.at, s.id, s.uuid))
}

/// Where a spot is, in words: with whom, in what, where it lies.
pub(super) fn place(w: &Win, s: &Spot) -> String {
    let names = w.things.names(&w.words);
    match s.what {
        Is::Holder(_) => {
            let Some(h) = holder(w, s) else { return t!("world_things-gone") };
            let id = w.things.census.name(h.id);
            let player = || w.layer.players.iter().find(|p| p.uuid == id).map(|p| p.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| t!("world-player-unknown"));
            let told = match h.what {
                What::Player => t!("world_things-at-player", name = player()),
                What::Ender => t!("world_things-at-ender", name = player()),
                What::Ground => t!("world_things-at-ground"),
                What::Block => h.name.as_deref().map_or_else(|| names.id(id), |n| t!("world_things-named", name = n, kind = names.id(id))),
                What::Frame | What::Stand => names.mob(id),
                What::Cart => h.name.as_deref().map_or_else(|| names.mob(id), |n| t!("world_things-named", name = n, kind = names.mob(id))),
                What::Pet | What::Mob => t!("world_things-at-mob", name = h.name.as_deref().map_or_else(|| names.mob(id), str::to_string)),
            };
            match unopened(w, s) {
                Some(u) => super::view3d::chest_loot::place(&told, u.sealed.kind == Kind::Brushed),
                None => told,
            }
        }
        Is::Trader => mob(w, s).and_then(|m| m.trader.as_deref()).map_or_else(|| t!("world_things-gone"), |t| {
            let work = work_name(&names, t);
            match t.who {
                super::trade::Who::Wandering => work,
                super::trade::Who::Zombie => t!("world_things-at-zombie", work = work, level = names.level(t.level)),
                super::trade::Who::Villager => t!("world_things-at-trader", work = work, level = names.level(t.level)),
            }
        }),
        Is::Mob => mob(w, s).map_or_else(|| t!("world_things-gone"), |m| {
            let kind = names.mob(w.things.census.name(m.id));
            m.name.as_deref().map_or(kind.clone(), |n| t!("world_things-named", name = n, kind = kind))
        }),
    }
}

/// The container nobody opened yet a spot is in (its things are what the game will put there).
pub(super) fn unopened<'a>(w: &'a Win, s: &Spot) -> Option<&'a census::Unopened> {
    holder(w, s)?;
    w.things.census.parts.get(&s.key)?.unopened.iter().find(|u| u.holder == s.index)
}

/// Why what the game will put where a spot is may differ from what is shown (`chest_loot::differ_lines`).
pub(super) fn differ(w: &Win, s: &Spot) -> Vec<String> {
    unopened(w, s).map_or_else(Vec::new, |u| super::view3d::chest_loot::differ_lines(w, u, &w.things.names(&w.words)))
}

// ---------- what containers nobody opened yet will hold ----------

/// To draw in the background what the game will put in the containers nobody opened yet, file by file as they were read:
/// with the dimension's id and folder.
pub(super) struct LootAsk {
    engine: Arc<super::loot::Engine>,
    files: Vec<(Key, census::Stamp, Vec<Sealed>, String, PathBuf)>,
}

/// What was drawn, file by file.
pub struct LootMade(Vec<(Key, census::Stamp, Vec<census::Drawn>)>);

/// Once it may be told (the question said yes to, or none to ask: `world/hint.rs`), the files read and not drawn yet.
pub(super) fn loot_ask(w: &mut Win) -> Option<LootAsk> {
    if w.things.drawing || w.hints.gate(&w.fair, Hint::Loot) != Gate::Open {
        return None;
    }
    let (t, dims) = (&w.things, w.dims.as_ref()?);
    let place = |key: Key| {
        let id = t.dims.get(key.dim()? as usize)?;
        Some((id.clone(), dims.iter().find(|d| d.id == *id)?.dir.clone()))
    };
    let files: Vec<_> = t.census.undrawn().into_iter().filter_map(|(key, stamp, all)| place(key).map(|(id, dir)| (key, stamp, all, id, dir))).collect();
    if files.is_empty() {
        return None;
    }
    w.things.drawing = true;
    Some(LootAsk { engine: w.loot.clone(), files })
}

impl LootAsk {
    pub(super) fn make(self) -> LootMade {
        LootMade(self.files.into_iter().map(|(key, stamp, all, id, dir)| (key, stamp, self.engine.draw_all(&all, &dir, &id))).collect())
    }
}

/// It was drawn: among the things found now. A file read again meanwhile is drawn once more.
pub(super) fn loot_arrived(w: &mut Win, made: LootMade) {
    let t = &mut w.things;
    t.drawing = false;
    for (key, stamp, drawn) in made.0 {
        t.changed |= t.census.draw_in(key, stamp, drawn);
    }
}

/// How many containers nobody opened yet there are, of those read; whether what they will hold is being drawn.
pub(super) fn unopened_count(w: &Win) -> (usize, bool) {
    (w.things.census.unopened(), w.things.drawing)
}

/// What stands for what a spot is in: its block, its mob, its work.
pub(super) fn face(w: &Win, s: &Spot) -> Option<Stack> {
    let id = |n: u32| w.things.census.name(n);
    Some(match s.what {
        Is::Holder(What::Player) => return None,
        Is::Holder(What::Ender) => Stack { id: "minecraft:ender_chest".into(), n: 1, ..Default::default() },
        Is::Holder(What::Pet | What::Mob) => egg(id(holder(w, s)?.id)),
        Is::Holder(What::Ground) => return None,
        Is::Holder(_) => Stack { id: id(holder(w, s)?.id).to_string(), n: 1, ..Default::default() },
        Is::Trader => tool(work_of(mob(w, s)?.trader.as_deref()?)),
        Is::Mob => egg(id(mob(w, s)?.id)),
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file, gzip};
    use crate::world::region::tests::{region, zlib};
    use eframe::egui;

    fn it(id: &'static str, n: i32) -> V<'static> {
        V::C(vec![("Slot", V::B(0)), ("id", V::S(id)), ("count", V::I(n))])
    }

    fn chest(x: i32, id: &'static str) -> V<'static> {
        V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(x)), ("y", V::I(64)), ("z", V::I(5)), ("Items", V::List(10, vec![it(id, 5)]))])
    }

    pub(in crate::world) fn land(world: &std::path::Path, chests: Vec<V<'static>>) {
        std::fs::create_dir_all(world.join("region")).unwrap();
        let land = crate::world::chunk::tests::chunk_118(0, "minecraft:full", true, vec![("block_entities", V::List(10, chests))]);
        std::fs::write(world.join("region/r.0.0.mca"), region(&[(0, 2, zlib(&land), 1)])).unwrap();
    }

    pub(in crate::world) fn live(id: &'static str, x: f64, more: Vec<(&'static str, V<'static>)>) -> V<'static> {
        let mut e = vec![("id", V::S(id)), ("Pos", V::List(6, vec![V::D(x), V::D(70.0), V::D(5.0)])), ("Health", V::D(20.0))];
        e.extend(more);
        V::C(e)
    }

    /// One who sells a sword.
    fn smith(x: f64) -> V<'static> {
        let offer = V::C(vec![("buy", it("minecraft:emerald", 7)), ("sell", it("minecraft:iron_sword", 1)), ("maxUses", V::I(3))]);
        let data = V::C(vec![("profession", V::S("minecraft:weaponsmith")), ("level", V::I(1))]);
        live("minecraft:villager", x, vec![("UUID", V::Ints(vec![9, 8, 7, 6])), ("VillagerData", data), ("Offers", V::C(vec![("Recipes", V::List(10, vec![offer]))]))])
    }

    pub(in crate::world) fn herd_of(world: &std::path::Path, all: Vec<V<'static>>) {
        let herd = file(V::C(vec![("Entities", V::List(10, all))]));
        std::fs::write(world.join("entities/r.0.0.mca"), region(&[(0, 2, zlib(&herd), 1)])).unwrap();
    }

    /// The world's window, drawn until all that is wanted of it is read (and more, `till`).
    pub(in crate::world) fn drawn(app: &mut crate::App, shown: &mut crate::testkit::Window, till: &dyn Fn(&Win) -> bool) {
        let done = (0..1000).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            shown.draw(app);
            let Some(w) = app.world.win.as_mut() else { return false };
            want(w, true);
            w.map.is_some() && traders_read(w) && w.things.settled() && !w.things.changed && till(w)
        });
        assert!(done, "all of it is read");
    }

    /// A world folder with the player, fair play off.
    pub(in crate::world) fn made(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let root = crate::testkit::game_folder(name);
        let world = root.join("saves/Мир");
        for d in ["region", "entities", "playerdata"] {
            std::fs::create_dir_all(world.join(d)).unwrap();
        }
        let player = file(V::C(vec![("Pos", V::List(6, vec![V::D(8.0), V::D(64.0), V::D(8.0)])), ("Dimension", V::S("minecraft:overworld")), ("Inventory", V::List(10, vec![it("minecraft:diamond", 2)]))]));
        std::fs::write(world.join("playerdata/00000000-0000-0000-0000-000000000001.dat"), gzip(&player)).unwrap();
        crate::game::prefs::save_setting(&root, crate::game::prefs::WORLD_FAIR, serde_json::json!({ world.to_string_lossy(): false }));
        (root, world)
    }

    /// The horses lit, the fastest first as chosen in the list: more of the world read (the lot found again, nearest
    /// first) keeps them so.
    #[test]
    fn a_herd_keeps_its_order() {
        crate::i18n::set("ru");
        let (root, world) = made("things-herd-order");
        land(&world, vec![]);
        let horse = |x: f64, speed| {
            let attr = V::C(vec![("id", V::S("minecraft:movement_speed")), ("base", V::D(speed)), ("modifiers", V::List(10, vec![]))]);
            live("minecraft:horse", x, vec![("UUID", V::Ints(vec![7, 7, 7, x as i32])), ("attributes", V::List(10, vec![attr]))])
        };
        herd_of(&world, vec![horse(9.0, 0.15), horse(40.0, 0.33)]);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        drawn(&mut app, &mut shown, &|w| w.things.census.mobs().count() == 2);
        let w = app.world.win.as_mut().unwrap();
        prepare(w);
        let lot = found(w, &Ask::new("horse"), true, (&mut Owners::default(), false)).mobs.into_iter().find(|l| l.key == "mobs minecraft:horse").expect("the horses");
        find::choose_order(w, &lot.key, crate::world::mob::ride::Order::Fast);
        let mut lot = lot;
        find::order_lot(w, &mut lot);
        assert_eq!(lot.spots[0].at[0] as i32, 40, "the fast one first");
        find::light_lot(w, lot, 0);
        grow(w);
        assert_eq!(find::lit_lot(&w.find).unwrap().0.spots[0].at[0] as i32, 40, "still the fast one first");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A world with diamonds with a player, in a chest and on a pillager, and a villager who sells a sword: what the words find,
    /// where, in which order; fair play tells only of the players' where nobody was.
    #[test]
    fn found_in_a_world() {
        crate::i18n::set("ru");
        let (root, world) = made("things-found");
        land(&world, vec![chest(100, "minecraft:diamond"), chest(9, "minecraft:diamond"), chest(12, "minecraft:coal"), chest(14, "farmersdelight:pie")]);
        let chests = |n: i32| V::List(10, vec![it("minecraft:coal", n)]);
        let tame = |x, n| live("minecraft:donkey", x, vec![("Tame", V::B(1)), ("Items", chests(n))]);
        let cart = V::C(vec![("id", V::S("minecraft:chest_minecart")), ("Pos", V::List(6, vec![V::D(11.0), V::D(64.0), V::D(5.0)])), ("Items", chests(4))]);
        herd_of(&world, vec![
            cart,
            tame(20.0, 3),
            smith(3.0),
            live("minecraft:pillager", 2.0, vec![("HandItems", V::List(10, vec![it("minecraft:diamond", 1)]))]),
            live("minecraft:cow", 4.0, vec![]),
            live("minecraft:cow", 5.0, vec![]),
            live("minecraft:wolf", 6.0, vec![("CustomName", V::S("Рекс")), ("Owner", V::Ints(vec![1, 2, 3, 4]))]),
        ]);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        drawn(&mut app, &mut shown, &|_| true);
        let w = app.world.win.as_mut().unwrap();
        prepare(w);
        // No language files here: things are called by their ids.
        let look = |w: &Win, words: &str| found(w, &Ask::new(words), true, (&mut Owners::default(), false));
        let f = look(w, "diamond");
        assert_eq!(f.things.iter().map(|l| (l.name.as_str(), l.n, l.spots.len())).collect::<Vec<_>>(), [("Diamond", 13, 4)]);
        let spots = &f.things[0].spots;
        let what: Vec<(Is, i32, u32)> = spots.iter().map(|s| (s.what, s.at[0] as i32, s.n)).collect();
        assert_eq!(what, [(Is::Holder(What::Player), 8, 2), (Is::Holder(What::Block), 9, 5), (Is::Holder(What::Block), 100, 5), (Is::Holder(What::Mob), 2, 1)], "the player's, the nearest chest, a pillager's last");
        assert_eq!(spots.iter().map(|s| away(w, s)).collect::<Vec<_>>(), [None, Some(3), Some(92), Some(7)], "none of what is on the player");
        assert_eq!(nearest(w, spots), Some(1), "not what one has already");
        // A cart's and a pet's are kept there, as a chest's are.
        let coal = look(w, "coal").things.remove(0);
        assert_eq!(coal.spots.iter().map(|s| (s.what, s.n)).collect::<Vec<_>>(), [(Is::Holder(What::Cart), 4), (Is::Holder(What::Block), 5), (Is::Holder(What::Pet), 3)]);
        assert_eq!((place(w, &coal.spots[0]), place(w, &coal.spots[2])), ("Chest minecart".into(), "У моба: Donkey".into()));
        assert!(place(w, &spots[0]).starts_with("У игрока") && place(w, &spots[1]) == "Chest" && holder(w, &spots[1]).is_some());
        let f = look(w, "sword");
        assert_eq!(f.traders.iter().map(|l| (l.of, l.name.as_str(), l.price())).collect::<Vec<_>>(), [(Of::Sells, "Iron sword", Some(7))]);
        assert!(f.things.is_empty() && mob(w, &f.traders[0].spots[0]).is_some_and(|m| m.trader.is_some()));
        let at = f.traders[0].spots[0].at;
        assert_eq!(trader_at(w, at).map(|s| s.at), Some(at));
        assert_eq!((candidates(w, "minecraft:weaponsmith", 2).len(), candidates(w, "minecraft:weaponsmith", 1).len(), candidates(w, "minecraft:farmer", 2).len()), (1, 0, 0), "one who trades already is next to the second level");
        assert_eq!(look(w, "рекс").mobs.iter().map(|l| (l.of, l.name.as_str())).collect::<Vec<_>>(), [(Of::Named, "Рекс (Wolf)")]);
        // `@`: only what comes from that mod (by its namespace: no mod of the folder has it), or the game's; what it keeps
        // out is counted, and what each would add.
        let at = |w: &Win, words: &str| {
            let mut owners = Owners::new(&w.mods, &w.icons);
            let mut a = Ask::new(words);
            a.settle(|x| owners.knows(x));
            (found(w, &a, true, (&mut owners, true)), owners)
        };
        let ids = |f: &Found| f.things.iter().chain(&f.traders).chain(&f.mobs).map(|l| l.key.split(' ').nth(1).unwrap_or("").to_string()).collect::<Vec<_>>();
        let (f, owners) = at(w, "@farmersdelight");
        assert_eq!(ids(&f), ["farmersdelight:pie"], "the game's things, traders and mobs are kept out");
        assert!(owners.hidden > 5);
        assert_eq!(owners.list.iter().filter(|o| o.n > 0).map(|o| o.name.as_str()).collect::<Vec<_>>(), ["Minecraft", "farmersdelight"]);
        assert_eq!(owners.list.iter().find(|o| o.name == "farmersdelight").map(|o| o.n), Some(1));
        assert_eq!(ids(&at(w, "@minecraft cow").0), ["minecraft:cow"]);
        assert!(at(w, "coal -@minecraft").0.things.is_empty());
        assert_eq!(ids(&at(w, "pie | rex").0), ["farmersdelight:pie"], "one or another");
        // Nothing typed: the traders by their work, the mobs by their kinds, no things.
        let f = found(w, &Ask::new(""), false, (&mut Owners::default(), false));
        assert_eq!(f.traders.iter().map(|l| (l.name.as_str(), l.n)).collect::<Vec<_>>(), [("Weaponsmith", 1)]);
        let mut mobs: Vec<(&str, u64)> = f.mobs.iter().map(|l| (l.name.as_str(), l.n)).collect();
        mobs.sort();
        assert_eq!(mobs, [("Cow", 2), ("Donkey", 1), ("Donkey (Приручено)", 1), ("Pillager", 1), ("Villager", 1), ("Wolf", 1), ("Рекс (Wolf)", 1)]);
        assert!(f.things.is_empty() && counts(w) == (Some(1), Some(2)) && super::herd(w) == Some(6));
        assert_eq!(herd_lines(w).len(), 7);
        // One read again has another at its number: it is not taken for it.
        let gone = Spot { at: [1.0; 3], ..f.mobs[0].spots[0].clone() };
        assert!(mob(w, &gone).is_none());
        w.fair.on = true;
        prepare(w);
        let f = look(w, "diamond");
        assert_eq!(f.things[0].spots.iter().map(|s| s.what).collect::<Vec<_>>(), [Is::Holder(What::Player)], "nobody was by the chests");
        assert!(look(w, "sword").traders.is_empty() && all_traders(w).is_empty() && look(w, "рекс").mobs.is_empty());
        // Where players were, the chests and mobs near are told of (in sight is not enough)…
        let m = w.map.as_mut().unwrap();
        (m.fair.near, m.fair.made) = (Some(fair::Near::by(&[(0, 0)])), m.fair.made + 1);
        prepare(w);
        assert_eq!(look(w, "diamond").things[0].spots.len(), 3);
        assert_eq!((look(w, "sword").traders.len(), look(w, "рекс").mobs.len(), all_traders(w).len()), (1, 1, 1));
        // …but not what may be another player's: the traders are everybody's.
        let other = w.layer.players[0].clone();
        w.layer.players.push(other);
        w.map.as_mut().unwrap().fair.made += 1;
        prepare(w);
        assert_eq!(look(w, "diamond").things[0].spots.iter().map(|s| s.what).collect::<Vec<_>>(), [Is::Holder(What::Player)]);
        assert_eq!((look(w, "sword").traders.len(), look(w, "рекс").mobs.len(), look(w, "wolf").mobs.len()), (1, 0, 0));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The world is played on: one who walked away is followed by its UUID, one who is gone is told to be; what was found and
    /// not shown any more does not come into the 3D view of another dimension; the cut one set oneself stays.
    #[test]
    fn played_on() {
        crate::i18n::set("ru");
        let (root, world) = made("things-played");
        land(&world, vec![chest(9, "minecraft:diamond")]);
        herd_of(&world, vec![smith(3.0)]);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        drawn(&mut app, &mut shown, &|_| true);
        let w = app.world.win.as_mut().unwrap();
        prepare(w);
        let lot = found(w, &Ask::new("sword"), true, (&mut Owners::default(), false)).traders.remove(0);
        super::super::trader_view::open(w, &lot.spots[0]);
        find::light_lot(w, lot, 0);
        // Nothing written: what is known stays as it is.
        drawn(&mut app, &mut shown, &super::super::foresee::ready);
        let w = app.world.win.as_mut().unwrap();
        let seen = w.things.seen;
        written(w, "minecraft:overworld", &[], true);
        drawn(&mut app, &mut shown, &|w| !w.things.stale);
        (0..20).for_each(|_| drawn(&mut app, &mut shown, &|_| true));
        assert_eq!(app.world.win.as_ref().unwrap().things.seen, seen);
        // It walked, and another is before it in the file; a chest was emptied, another filled.
        herd_of(&world, vec![live("minecraft:cow", 1.0, vec![]), live("minecraft:cow", 2.0, vec![]), smith(11.0)]);
        land(&world, vec![chest(12, "minecraft:coal"), chest(13, "minecraft:coal")]);
        let w = app.world.win.as_mut().unwrap();
        written(w, "minecraft:overworld", &[], false);
        drawn(&mut app, &mut shown, &|w| find::lit_lot(&w.find).is_some_and(|(l, _)| l.spots[0].at[0] == 11.0));
        let w = app.world.win.as_mut().unwrap();
        let s = find::lit_lot(&w.find).unwrap().0.spots[0].clone();
        assert!(s.index == 2 && mob(w, &s).is_some_and(|m| m.trader.is_some()) && w.trader.as_ref().is_some_and(|t| t.spot.at == s.at));
        assert_eq!(find::went_to(w).map(|b| b[0]), Some(11));
        drawn(&mut app, &mut shown, &|w| w.things.census.parts.values().map(|p| p.entries.len()).sum::<usize>() == 3);
        let w = app.world.win.as_mut().unwrap();
        prepare(w);
        let f = |w: &Win, words: &str| found(w, &Ask::new(words), true, (&mut Owners::default(), false)).things.iter().map(|l| l.n).collect::<Vec<_>>();
        assert_eq!((f(w, "diamond"), f(w, "coal")), (vec![2], vec![10]));
        // It is gone.
        herd_of(&world, vec![live("minecraft:cow", 1.0, vec![])]);
        written(w, "minecraft:overworld", &[], false);
        drawn(&mut app, &mut shown, &|w| w.things.census.mobs().count() == 1);
        let w = app.world.win.as_mut().unwrap();
        assert_eq!(place(w, &s), t!("world_things-gone"));
        // Another dimension: no beam there.
        let mut lot = find::take_lot(&mut w.find).unwrap();
        lot.spots[0].dim = 99;
        find::give_lot(&mut w.find, lot);
        assert!(find::went_to(w).is_none() && find::lit_lot(&w.find).is_some());
        // The map cut for it goes back with it; cut otherwise by hand, it stays.
        let cut = |w: &mut Win, slice| {
            let (at, dim) = (find::lit_lot(&w.find).unwrap().0.spots[0].at, w.map.as_ref().unwrap().dim.id.clone());
            super::super::things_view::cut(w, super::super::things_view::Cut { dim, at, slice });
        };
        let lot = alone(w, &s);
        for (mine, then) in [(None, None), (Some(50), Some(50))] {
            let w = app.world.win.as_mut().unwrap();
            find::light_lot(w, lot.clone(), 0);
            w.map.as_mut().unwrap().slice = None;
            cut(w, Some(20));
            assert_eq!(w.map.as_ref().unwrap().slice, Some(20));
            if mine.is_some() {
                w.map.as_mut().unwrap().slice = mine;
            }
            find::put_out(&mut w.find);
            (0..3).for_each(|_| drop(shown.draw(&mut app)));
            assert_eq!(app.world.win.as_ref().unwrap().map.as_ref().unwrap().slice, then);
        }
        // Fair play: nothing of it stays.
        let w = app.world.win.as_mut().unwrap();
        find::light_lot(w, lot, 0);
        super::super::trader_view::open(w, &s);
        super::super::things_view::fair_on(w);
        assert!(find::lit_lot(&w.find).is_none() && w.trader.is_none() && all_traders(w).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }
    /// Of the Nether's, the nearest is by where a portal leads to; the lot lit grows while the world is read, and the place gone
    /// to stays so.
    #[test]
    fn nearest_first() {
        crate::i18n::set("ru");
        let (root, world) = made("things-near");
        let player = file(V::C(vec![("Pos", V::List(6, vec![V::D(1600.0), V::D(64.0), V::D(8.0)])), ("Dimension", V::S("minecraft:overworld"))]));
        std::fs::write(world.join("playerdata/00000000-0000-0000-0000-000000000001.dat"), gzip(&player)).unwrap();
        land(&world, vec![chest(9, "minecraft:diamond"), chest(1500, "minecraft:diamond")]);
        land(&world.join("DIM-1"), vec![chest(230, "minecraft:diamond"), chest(190, "minecraft:diamond"), chest(205, "minecraft:diamond")]);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        drawn(&mut app, &mut shown, &|_| true);
        let w = app.world.win.as_mut().unwrap();
        prepare(w);
        let at = |l: &Lot| l.spots.iter().map(|s| s.at[0] as i32).collect::<Vec<_>>();
        let lot = found(w, &Ask::new("diamond"), true, (&mut Owners::default(), false)).things.remove(0);
        assert_eq!(at(&lot), [1500, 9, 205, 190, 230]);
        assert_eq!(lot.spots.iter().map(|s| away(w, s)).collect::<Vec<_>>(), [Some(100), Some(1591), None, None, None], "nobody is in the Nether");
        assert_eq!(nearest(w, &lot.spots), Some(0));
        assert_eq!([1, 2, 21, 111].map(|n| t!("world_find-away", n = n)), ["в 1 блоке", "в 2 блоках", "в 21 блоке", "в 111 блоках"]);
        // Lit when only one was read.
        let half = Lot { spots: vec![lot.spots[1].clone()], n: 5, ..lot.clone() };
        for (words, then) in [("diamond", vec![1500, 9, 205, 190, 230]), ("вшфьщтв", vec![1500, 9, 205, 190, 230]), ("coal", vec![9])] {
            let w = app.world.win.as_mut().unwrap();
            find::type_words(w, words);
            find::light_lot(w, half.clone(), 0);
            (w.things.whole, w.things.changed) = (false, true);
            (0..3).for_each(|_| drop(shown.draw(&mut app)));
            let w = app.world.win.as_ref().unwrap();
            let (l, k) = find::lit_lot(&w.find).unwrap();
            assert_eq!((at(l), l.spots[k].at[0], w.things.whole), (then, 9.0, true), "{words}");
        }
        // One gone since stays told of.
        let w = app.world.win.as_mut().unwrap();
        find::type_words(w, "diamond");
        find::light_lot(w, Lot { spots: vec![Spot { at: [7.0, 64.0, 5.0], ..lot.spots[1].clone() }], ..lot.clone() }, 0);
        (w.things.whole, w.things.changed) = (false, true);
        (0..3).for_each(|_| drop(shown.draw(&mut app)));
        let w = app.world.win.as_ref().unwrap();
        let (l, k) = find::lit_lot(&w.find).unwrap();
        assert_eq!((at(l), k), (vec![7, 1500, 9, 205, 190, 230], 0));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Of more than are kept, the nearest are.
    #[test]
    fn the_nearest_are_kept() {
        let far = |n: usize| (n * 7919 % (MOST + 500)) as f64;
        let kept: Vec<f64> = first((0..MOST + 500).map(|n| ((2, false, 0, false, 0), far(n))).map(|o| (o, o.1)).collect()).collect();
        assert_eq!(kept, (0..MOST).map(|n| n as f64).collect::<Vec<_>>());
        let by = |o: &(u8, bool, u16, bool, i64)| first(vec![((2, false, 0, false, 0), 9.0), (*o, 1.0)].into_iter().map(|o| (o, o.1)).collect()).next();
        assert_eq!([by(&(0, true, 1, false, 5)), by(&(2, true, 1, false, 0)), by(&(2, false, 0, true, 0)), by(&(2, false, 0, false, 0))], [Some(1.0), Some(9.0), Some(9.0), Some(1.0)]);
    }

    /// What the game will put in a chest nobody opened is found once that may be told (`world/hint.rs`), and fair play
    /// switched on after the yes hides it again.
    #[test]
    fn unopened_found_after_the_yes() {
        crate::i18n::set("ru");
        let (root, world) = made("things-unopened");
        let sealed = V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(9)), ("y", V::I(64)), ("z", V::I(5)), ("LootTable", V::S("minecraft:chests/test")), ("LootTableSeed", V::L(7))]);
        land(&world, vec![sealed, chest(12, "minecraft:diamond")]);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        drawn(&mut app, &mut shown, &|_| true);
        let w = app.world.win.as_mut().unwrap();
        assert_eq!(unopened_count(w), (1, false), "a survival world: nothing drawn before the yes");
        let (key, stamp, all) = w.things.census.undrawn().pop().unwrap();
        assert_eq!(all.iter().map(|s| (s.table.as_str(), s.seed, s.at)).collect::<Vec<_>>(), [("minecraft:chests/test", 7, [9, 64, 5])]);
        let diamonds = Stack { id: "minecraft:diamond".into(), n: 3, ..Default::default() };
        assert!(w.things.census.draw_in(key, stamp, vec![(vec![diamonds], None)]));
        let spots = |w: &mut Win| {
            prepare(w);
            let f = found(w, &Ask::new("diamond"), true, (&mut Owners::default(), false));
            f.things.iter().flat_map(|l| l.spots.iter().map(|s| (s.at[0] as i32, s.n))).collect::<Vec<_>>()
        };
        assert_eq!(spots(w), [(8, 2), (12, 5)], "asked about, not said yes to: the player's and the chest's");
        w.hints.ask(Hint::Loot);
        assert_eq!(w.hints.answer(true), Some(Hint::Loot));
        assert_eq!(spots(w), [(8, 2), (9, 3), (12, 5)], "the nearest first");
        let f = found(w, &Ask::new("diamond"), true, (&mut Owners::default(), false));
        assert!(place(w, &f.things[0].spots[1]).ends_with(", ещё не открывали") && !place(w, &f.things[0].spots[2]).contains("ещё"));
        w.fair.on = true;
        let m = w.map.as_mut().unwrap();
        (m.fair.near, m.fair.made) = (Some(fair::Near::by(&[(0, 0)])), m.fair.made + 1);
        assert_eq!(spots(w), [(8, 2), (12, 5)], "fair play");
        let _ = std::fs::remove_dir_all(&root);
    }
}
