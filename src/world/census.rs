//! What is where in a world: things with players, in containers, on mobs and stands, in frames, on the ground; mobs; traders.
//! Read in two parts: players and mobs (files of their own, quick), and the containers (the land's files: a second for each
//! hundred megabytes). Each region's is kept apart (`Part`), so that one the game wrote is read again alone; a kind of thing is
//! kept once, its places by number.

use super::loot::sealed::Sealed;
use super::loot::table::Notes;
use super::mob::being::{self, Being};
use super::mob::ride::{self, Ride};
use super::nbt::{self, Tag};
use super::region;
use super::stack::{self, Stack};
use super::trade::Trader;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::SystemTime;

/// What holds things.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Player, // `Holder::id` is their UUID
    Ender,
    Block,
    Frame,
    Stand,
    Cart, // a minecart or a boat with a chest
    Pet,
    Mob,
    Ground,
}

/// Where things are.
#[derive(Clone, Debug, PartialEq)]
pub struct Holder {
    pub what: What,
    pub id: u32, // of the block or the mob (`Census::name`), a player's UUID
    pub name: Option<Box<str>>,
    pub at: [f32; 3],
    pub uuid: [i32; 4], // a mob's or a thing's: it moves, its number in its file changes
}

impl Holder {
    pub fn block(&self) -> [i32; 3] {
        self.at.map(|v| v.floor() as i32)
    }
}

/// A kind of thing in a holder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub kind: u32,
    pub holder: u32, // in its part
    pub n: u32,
    pub deep: bool,   // in a box or a bag there
    pub coming: bool, // put there when the game fills it (`Census::draw_in`)
}

/// What the game will put in a container it has not filled yet, and what may make the game's differ (none: nothing).
pub type Drawn = (Vec<Stack>, Option<Arc<Notes>>);

/// A container the game has not filled yet (`world/loot`): its holder, what it is filled from; once drawn, what may make
/// the game's differ (none: nothing, or not drawn).
#[derive(Clone, Debug, PartialEq)]
pub struct Unopened {
    pub holder: u32,
    pub sealed: Sealed,
    pub notes: Option<Arc<Notes>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mob {
    pub id: u32,
    pub at: [f32; 3],
    pub name: Option<Box<str>>,
    pub tame: bool,
    pub baby: bool,
    pub uuid: [i32; 4], // none: zeros
    pub trader: Option<Box<Trader>>,
}

/// A file as it was when it was read: its size, when it was written.
pub type Stamp = (u64, Option<SystemTime>);

fn stamp(path: &Path) -> Stamp {
    std::fs::metadata(path).map_or((0, None), |m| (m.len(), m.modified().ok()))
}

/// What one file told.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub holders: Vec<Holder>,
    pub entries: Vec<Entry>,
    pub mobs: Vec<Mob>,
    /// Of those one rides, by their UUIDs: few, and not every `Mob` grows for them.
    pub rides: Vec<([i32; 4], Ride)>,
    pub unopened: Vec<Unopened>,
    pub drawn: bool, // what the game will put in them is among the entries
    pub vaults: Vec<super::vault::Seen>, // the trial chambers': who opened them
    stamp: Stamp,
}

/// Which file: the players', a region's mobs, its land.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Players,
    Mobs(u16, i32, i32), // the dimension, the region
    Land(u16, i32, i32),
}

impl Key {
    pub fn dim(self) -> Option<u16> {
        match self {
            Key::Players => None,
            Key::Mobs(d, ..) | Key::Land(d, ..) => Some(d),
        }
    }
}

/// No more kinds of things, places of them and mobs are kept: a world of chests as many as that is still found in, not whole.
const MOST_KINDS: usize = 60_000;
const MOST: usize = 1_500_000;
const MOST_MOBS: usize = 500_000;

/// All that was read.
#[derive(Default)]
pub struct Census {
    pub kinds: Vec<Stack>, // a thing of each kind: what it is, not how many or how worn
    of: HashMap<Stack, u32>,
    names: Vec<String>, // of blocks and mobs
    numbers: HashMap<String, u32>,
    pub parts: HashMap<Key, Part>,
    entries: usize,
    mobs: usize,
    pub full: bool, // there was more than is kept
}

impl Census {
    /// How many names of blocks and mobs (and players' UUIDs) there are.
    pub fn count_names(&self) -> usize {
        self.names.len()
    }

    pub fn name(&self, id: u32) -> &str {
        self.names.get(id as usize).map_or("", String::as_str)
    }

    /// What a file told, in the place of what it told before: whether that is something else.
    pub fn put(&mut self, r: Read) -> bool {
        let names: Vec<u32> = r.names.into_iter().map(|n| self.number(n)).collect();
        let kinds: Vec<u32> = r.kinds.into_iter().map(|k| self.kind(k)).collect();
        let mut part = r.part;
        for h in &mut part.holders {
            h.id = names.get(h.id as usize).copied().unwrap_or(0);
        }
        for m in &mut part.mobs {
            m.id = names.get(m.id as usize).copied().unwrap_or(0);
        }
        for e in &mut part.entries {
            e.kind = kinds.get(e.kind as usize).copied().unwrap_or(u32::MAX);
        }
        part.entries.retain(|e| e.kind != u32::MAX);
        let old = self.parts.remove(&r.key);
        if let Some(old) = &old {
            self.entries -= old.entries.len();
            self.mobs -= old.mobs.len();
            // The same containers not filled yet, where they were: what they will hold stays drawn.
            let same = |a: &Unopened, b: &Unopened| (a.holder, &a.sealed) == (b.holder, &b.sealed);
            if old.drawn && old.unopened.len() == part.unopened.len() && old.unopened.iter().zip(&part.unopened).all(|(a, b)| same(a, b)) && old.holders == part.holders {
                part.entries.extend(old.entries.iter().filter(|e| e.coming).copied());
                part.unopened = old.unopened.clone();
                part.drawn = true;
            }
        }
        let room = MOST.saturating_sub(self.entries);
        if part.entries.len() > room {
            part.entries.truncate(room);
            self.full = true;
        }
        let room = MOST_MOBS.saturating_sub(self.mobs);
        if part.mobs.len() > room {
            part.mobs.truncate(room);
            self.full = true;
        }
        self.entries += part.entries.len();
        self.mobs += part.mobs.len();
        let other = old.as_ref().is_none_or(|o| (&o.holders, &o.entries, &o.mobs, &o.rides, &o.unopened, &o.vaults) != (&part.holders, &part.entries, &part.mobs, &part.rides, &part.unopened, &part.vaults));
        self.parts.insert(r.key, part);
        other
    }

    /// The files with containers the game has not filled yet, not drawn: each as it was when it was read, and its
    /// containers in order.
    pub fn undrawn(&self) -> Vec<(Key, Stamp, Vec<Sealed>)> {
        let all = self.parts.iter().filter(|(_, p)| !p.drawn && !p.unopened.is_empty());
        all.map(|(k, p)| (*k, p.stamp, p.unopened.iter().map(|u| u.sealed.clone()).collect())).collect()
    }

    /// How many containers the game has not filled yet there are.
    pub fn unopened(&self) -> usize {
        self.parts.values().map(|p| p.unopened.len()).sum()
    }

    /// What the game will put in a file's containers it has not filled yet (`undrawn`), each's things and what may make
    /// the game's differ, where the file is as it was then: whether it was taken.
    pub fn draw_in(&mut self, key: Key, stamp: Stamp, drawn: Vec<Drawn>) -> bool {
        let Some(p) = self.parts.get(&key).filter(|p| !p.drawn && p.stamp == stamp && p.unopened.len() == drawn.len()) else { return false };
        let holders: Vec<u32> = p.unopened.iter().map(|u| u.holder).collect();
        let mut add = Vec::new();
        for (&holder, (items, _)) in holders.iter().zip(&drawn) {
            let mut all: Vec<(u32, u32, bool)> = Vec::new();
            for s in items {
                self.gather(s, false, 0, &mut all);
            }
            add.extend(all.into_iter().map(|(kind, n, deep)| Entry { kind, holder, n, deep, coming: true }));
        }
        let room = MOST.saturating_sub(self.entries);
        if add.len() > room {
            add.truncate(room);
            self.full = true;
        }
        self.entries += add.len();
        let Some(p) = self.parts.get_mut(&key) else { return false };
        p.entries.extend(add);
        for (u, (_, notes)) in p.unopened.iter_mut().zip(drawn) {
            u.notes = notes;
        }
        p.drawn = true;
        true
    }

    /// A thing drawn and those in it, numbered among the kinds, the same together (as `Reading::add`).
    fn gather(&mut self, s: &Stack, deep: bool, level: usize, all: &mut Vec<(u32, u32, bool)>) {
        if s.id.ends_with(":air") || level > 6 {
            return;
        }
        let kind = self.kind(plain(s));
        let n = s.n.clamp(0, u32::MAX as i64) as u32;
        if kind != u32::MAX {
            match all.iter_mut().find(|a| a.0 == kind && a.2 == deep) {
                Some(a) => a.1 = a.1.saturating_add(n),
                None => all.push((kind, n, deep)),
            }
        }
        for i in s.inside.iter().flat_map(|i| &i.items) {
            self.gather(i, true, level + 1, all);
        }
    }

    /// The files known but the players', each as it was when it was read.
    pub fn files(&self) -> Vec<(Key, Option<Stamp>)> {
        self.parts.iter().filter(|(k, _)| **k != Key::Players).map(|(k, p)| (*k, Some(p.stamp))).collect()
    }

    fn number(&mut self, name: String) -> u32 {
        if let Some(&n) = self.numbers.get(&name) {
            return n;
        }
        let n = self.names.len() as u32;
        self.numbers.insert(name.clone(), n);
        self.names.push(name);
        n
    }

    fn kind(&mut self, s: Stack) -> u32 {
        if let Some(&k) = self.of.get(&s) {
            return k;
        }
        if self.kinds.len() >= MOST_KINDS {
            self.full = true;
            return u32::MAX;
        }
        let k = self.kinds.len() as u32;
        self.of.insert(s.clone(), k);
        self.kinds.push(s);
        k
    }

    /// What a mob one rides is like (`mob` of the file `key`).
    pub fn ride(&self, key: Key, mob: &Mob) -> Option<&Ride> {
        self.parts.get(&key)?.rides.iter().find(|r| r.0 == mob.uuid && mob.uuid != [0; 4]).map(|r| &r.1)
    }

    /// Every mob, with its file.
    pub fn mobs(&self) -> impl Iterator<Item = (Key, &Mob)> {
        self.parts.iter().flat_map(|(k, p)| p.mobs.iter().map(move |m| (*k, m)))
    }

    /// The vaults in dimension `dim`'s regions that a structure's box reaches (`vault::count` takes those in it).
    pub fn vaults(&self, dim: u16, bb: &[i32; 6]) -> impl Iterator<Item = &super::vault::Seen> {
        let (rx, rz) = (bb[0] >> 9..=bb[2] >> 9, bb[1] >> 9..=bb[3] >> 9);
        let reaches = move |k: &Key| matches!(*k, Key::Land(d, x, z) if d == dim && rx.contains(&x) && rz.contains(&z));
        self.parts.iter().filter(move |(k, _)| reaches(k)).flat_map(|(_, p)| &p.vaults)
    }
}

/// What makes a thing another kind: not how many, how worn, where it lies.
pub fn plain(s: &Stack) -> Stack {
    Stack { slot: 0, n: 1, damage: 0, durability: None, lore: Vec::new(), inside: Vec::new(), ..s.clone() }
}

/// What a file told, numbered by its own lists.
pub struct Read {
    pub key: Key,
    part: Part,
    kinds: Vec<Stack>,
    names: Vec<String>,
}

/// A file being read: the kinds and names met so far.
#[derive(Default)]
struct Reading {
    part: Part,
    kinds: Vec<Stack>,
    of: HashMap<Stack, u32>,
    names: Vec<String>,
    numbers: HashMap<String, u32>,
}

impl Reading {
    fn name(&mut self, n: &str) -> u32 {
        if let Some(&k) = self.numbers.get(n) {
            return k;
        }
        let k = self.names.len() as u32;
        self.names.push(n.to_string());
        self.numbers.insert(n.to_string(), k);
        k
    }

    /// A holder with what is in it, the same things together; none of it: no holder, unless the game has not filled it
    /// yet (`sealed`).
    fn holder(&mut self, what: What, id: &str, name: Option<String>, (at, uuid): ([f32; 3], [i32; 4]), items: &[&Stack], sealed: Option<Sealed>) {
        let mut all: Vec<(u32, u32, bool)> = Vec::new();
        for s in items {
            self.add(s, false, 0, &mut all);
        }
        if all.is_empty() && sealed.is_none() {
            return;
        }
        let holder = self.part.holders.len() as u32;
        let id = self.name(id);
        self.part.holders.push(Holder { what, id, name: name.map(String::into_boxed_str), at, uuid });
        self.part.entries.extend(all.into_iter().map(|(kind, n, deep)| Entry { kind, holder, n, deep, coming: false }));
        if let Some(sealed) = sealed {
            self.part.unopened.push(Unopened { holder, sealed, notes: None });
        }
    }

    fn add(&mut self, s: &Stack, deep: bool, level: usize, all: &mut Vec<(u32, u32, bool)>) {
        if s.id.ends_with(":air") || level > 6 {
            return;
        }
        let p = plain(s);
        let kind = match self.of.get(&p) {
            Some(&k) => k,
            None => {
                let k = self.kinds.len() as u32;
                self.of.insert(p.clone(), k);
                self.kinds.push(p);
                k
            }
        };
        let n = s.n.clamp(0, u32::MAX as i64) as u32;
        match all.iter_mut().find(|a| a.0 == kind && a.2 == deep) {
            Some(a) => a.1 = a.1.saturating_add(n),
            None => all.push((kind, n, deep)),
        }
        for i in s.inside.iter().flat_map(|i| &i.items) {
            self.add(i, true, level + 1, all);
        }
    }

    fn being(&mut self, b: &Being, uuid: [i32; 4], trader: Option<Trader>) {
        let at = b.at.map(|v| v as f32);
        let path = b.id.rsplit(':').next().unwrap_or(&b.id);
        let what = match path {
            "item" => What::Ground,
            "item_frame" | "glow_item_frame" => What::Frame,
            "armor_stand" => What::Stand,
            _ if b.health.is_none() => What::Cart,
            _ if b.is.tame => What::Pet,
            _ => What::Mob,
        };
        let items: Vec<&Stack> = b.item.iter().chain(b.worn.iter().map(|w| &w.1)).chain(&b.inside).collect();
        if !matches!(path, "arrow" | "spectral_arrow" | "experience_orb" | "falling_block") {
            self.holder(what, &b.id, b.name.clone(), (at, uuid), &items, b.sealed.as_deref().cloned());
        }
        // What lives has health; things on the ground and stands have it too.
        if b.health.is_some() && !matches!(path, "item" | "experience_orb" | "armor_stand") {
            let id = self.name(&b.id);
            let name = b.name.clone().map(String::into_boxed_str);
            self.part.mobs.push(Mob { id, at, name, tame: b.is.tame, baby: b.baby, uuid, trader: trader.filter(Trader::trades).map(Box::new) });
        }
    }

    fn done(mut self, key: Key, stamp: Stamp) -> Read {
        self.part.stamp = stamp;
        Read { key, part: self.part, kinds: self.kinds, names: self.names }
    }
}

/// With each player: what they carry and wear, their ender chest.
pub fn players(world: &Path, all: &[super::marks::Player]) -> Read {
    let mut r = Reading::default();
    for p in all {
        let Some(k) = stack::kit(world, &p.uuid) else { continue };
        let at = p.pos.map(|v| v as f32);
        let carried: Vec<&Stack> = k.worn.iter().flatten().chain(&k.hand).chain(&k.items).chain(k.extra.iter().filter(|e| !e.look).flat_map(|e| &e.items)).collect();
        r.holder(What::Player, &p.uuid, None, (at, [0; 4]), &carried, None);
        r.holder(What::Ender, &p.uuid, None, (at, [0; 4]), &k.ender.iter().collect::<Vec<_>>(), None);
    }
    r.done(Key::Players, (0, None))
}

/// The mobs and things of a region's chunk: those that ride too.
fn entities(r: &mut Reading, all: &[Tag]) {
    fn one(r: &mut Reading, e: &Tag, deep: usize) {
        let mut out = Vec::new();
        being::being(e, &mut out, 8); // alone: those that ride it are gone through here
        if let Some(b) = out.first() {
            let trader = e.get("id").and_then(Tag::text).and_then(|id| Trader::of(&id, e));
            r.being(b, uuid(e), trader);
        }
        if deep < 8 {
            e.get("Passengers").map_or(&[][..], Tag::items).iter().for_each(|p| one(r, p, deep + 1));
        }
    }
    all.iter().for_each(|e| one(r, e, 0));
}

/// Whether a chunk's mobs (and those riding them) have one that is ridden.
fn any_rides(all: &[Tag]) -> bool {
    all.iter().any(|e| e.get("id").and_then(Tag::text).is_some_and(|id| ride::rides(&id)) || any_rides(e.get("Passengers").map_or(&[][..], Tag::items)))
}

/// Those ridden, with their UUIDs.
fn rides(r: &mut Reading, all: &[Tag], deep: usize) {
    for e in all {
        if let Some(ride) = ride::read(e) {
            r.part.rides.push((uuid(e), ride));
        }
        if deep < 8 {
            rides(r, e.get("Passengers").map_or(&[][..], Tag::items), deep + 1);
        }
    }
}

/// A mob's UUID: four numbers, two bigger ones before 1.16; zeros where there is none.
fn uuid(e: &Tag) -> [i32; 4] {
    if let Some(u) = e.get("UUID").and_then(Tag::ints).and_then(|u| u.try_into().ok()) {
        return u;
    }
    match (e.get("UUIDMost").and_then(Tag::int), e.get("UUIDLeast").and_then(Tag::int)) {
        (Some(m), Some(l)) => [(m >> 32) as i32, m as i32, (l >> 32) as i32, l as i32],
        _ => [0; 4],
    }
}

/// What of a chunk with mobs is not looked at.
fn of_mobs(n: &[u8]) -> bool {
    !matches!(n, b"Brain" | b"attributes" | b"Attributes" | b"memories" | b"active_effects" | b"Motion")
}

/// What of a chunk with a mob one rides is not looked at: its attributes are (`ride::read`).
fn of_rides(n: &[u8]) -> bool {
    !matches!(n, b"Brain" | b"memories" | b"active_effects" | b"Motion")
}

/// What of a chunk of land is not looked at: all but what its blocks keep (and its mobs, before 1.17).
fn of_land(n: &[u8]) -> bool {
    !matches!(
        n,
        b"sections" | b"Sections" | b"Heightmaps" | b"block_ticks" | b"fluid_ticks" | b"PostProcessing" | b"structures" | b"Structures" | b"blending_data" | b"carving_mask" | b"CarvingMasks" | b"Lights" | b"Biomes"
            | b"TileTicks" | b"LiquidTicks" | b"ToBeTicked" | b"LiquidsToBeTicked"
    ) && of_mobs(n)
}

/// A region's mobs, or what its land's blocks hold; `old`: its mobs are in the land's files. None: told to stop.
fn read(dim: &Path, key: Key, old: bool, stop: &AtomicBool) -> Option<Read> {
    let (land, rx, rz) = match key {
        Key::Players => return None,
        Key::Mobs(_, x, z) => (false, x, z),
        Key::Land(_, x, z) => (true, x, z),
    };
    let dir = dim.join(if land { "region" } else { "entities" });
    let path = dir.join(format!("r.{rx}.{rz}.mca"));
    let mut r = Reading::default();
    let stamp = stamp(&path); // before it is read: written meanwhile, it is read again
    let Ok(slots) = region::read_slots(&path) else { return Some(r.done(key, stamp)) };
    let Ok(mut w) = region::Window::open(&path, Vec::new()) else { return Some(r.done(key, stamp)) };
    let mut here: Vec<usize> = (0..1024).filter(|&i| slots[i].here()).collect();
    here.sort_by_key(|&i| slots[i].offset);
    let mut bytes = Vec::new();
    for i in here {
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        let (cx, cz) = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
        if !region::read_raw(&mut w, slots[i], &dir, cx, cz).is_ok_and(|raw| region::unpack_into(&raw, &mut bytes).is_ok()) {
            continue; // broken, or being written just now
        }
        let Some(t) = nbt::read_some(&bytes, if land { of_land } else { of_mobs }) else { continue };
        let at = t.get("Level").unwrap_or(&t);
        let all = at.any(&["Entities", "entities"]).map_or(&[][..], Tag::items);
        if !land || old {
            entities(&mut r, all);
            // Read once more with the attributes, only where there is one: they are a big part of the mobs' data.
            if any_rides(all)
                && let Some(t) = nbt::read_some(&bytes, of_rides)
            {
                let at = t.get("Level").unwrap_or(&t);
                rides(&mut r, at.any(&["Entities", "entities"]).map_or(&[][..], Tag::items), 0);
            }
        }
        if land {
            for e in at.any(&["block_entities", "TileEntities"]).map_or(&[][..], Tag::items) {
                block(&mut r, e);
            }
        }
    }
    Some(r.done(key, stamp))
}

fn block(r: &mut Reading, e: &Tag) {
    let int = |k: &str| e.get(k).and_then(Tag::int);
    let (Some(x), Some(y), Some(z)) = (int("x"), int("y"), int("z")) else { return };
    let Some(id) = e.get("id").and_then(Tag::text).filter(|i| i.len() <= 256) else { return };
    if id == "minecraft:vault" {
        let at = [x, y, z].map(|v| v as i32);
        r.part.vaults.push(super::vault::Seen { at, opened: super::vault::opened(e).into() });
        return; // it holds nothing: what it gives is drawn when it is opened
    }
    let (items, more) = stack::held(e);
    let all: Vec<&Stack> = items.iter().chain(more.iter().flat_map(|m| &m.items)).collect();
    // One the game has not filled yet holds nothing so far: what it will is drawn once asked for (`Census::draw_in`).
    let sealed = super::loot::sealed::of_block(&id, e, [x, y, z].map(|v| v as i32));
    if all.is_empty() && sealed.is_none() {
        return;
    }
    let name = e.any(&["CustomName", "custom_name"]).map(stack::words).filter(|n| !n.trim().is_empty());
    r.holder(What::Block, &id, name, ([x as f32, y as f32, z as f32], [0; 4]), &all, sealed);
}

/// The regions of a dimension's folder to read: its mobs' files, its land's.
fn mob_keys(dim: u16, dir: &Path) -> Vec<Key> {
    region::files(&dir.join("entities")).into_iter().map(|f| Key::Mobs(dim, f.0, f.1)).collect()
}

fn land_keys(dim: u16, dir: &Path) -> Vec<Key> {
    region::files(&dir.join("region")).into_iter().map(|f| Key::Land(dim, f.0, f.1)).collect()
}

/// What was asked for tells.
pub enum Told {
    Listed { land: bool, files: usize, old: bool }, // the files to read; whether the mobs are in the land's (before 1.17)
    Read(Box<Read>),
}

enum Job {
    List(bool), // the mobs' files, or the land's
    Players(Vec<super::marks::Player>),
    File(Key, Option<Stamp>), // only if it is another than that
}

/// What the threads share.
struct Shared {
    jobs: Mutex<VecDeque<Job>>,
    wake: Condvar,
    stop: AtomicBool,
    game: AtomicBool,
    dims: Vec<PathBuf>,
    first: usize, // the dimension shown: listed first
    old: OnceLock<Vec<bool>>, // dimensions whose mobs are in the land's files
}

/// Reads in the background: by as many threads as the computer spares, by one out of the game's way while it is open — asked
/// before every file. Asleep while there is nothing to read; stops once it is dropped.
pub struct Reader(Arc<Shared>);

impl Reader {
    pub fn start(world: PathBuf, dims: Vec<PathBuf>, first: usize, game: bool, send: impl Fn(Told) + Clone + Send + 'static) -> Reader {
        let shared = Arc::new(Shared { jobs: Mutex::default(), wake: Condvar::new(), stop: AtomicBool::new(false), game: AtomicBool::new(game), dims, first, old: OnceLock::new() });
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 3).clamp(1, 4);
        for k in 0..threads {
            let (shared, send, world) = (shared.clone(), send.clone(), world.clone());
            std::thread::spawn(move || {
                let mut mode = None;
                while let Some((job, game)) = shared.next(k == 0) {
                    if mode != Some(game) {
                        crate::os::give_way(game);
                        mode = Some(game);
                    }
                    shared.run(job, &world, &send);
                }
            });
        }
        Reader(shared)
    }

    fn push(&self, jobs: impl IntoIterator<Item = Job>, first: bool) {
        let Ok(mut q) = self.0.jobs.lock() else { return };
        for j in jobs {
            if first { q.push_front(j) } else { q.push_back(j) }
        }
        self.0.wake.notify_all();
    }

    /// All the mobs, or all the land.
    pub fn list(&self, land: bool) {
        self.push([Job::List(land)], !land);
    }

    pub fn players(&self, all: Vec<super::marks::Player>) {
        self.push([Job::Players(all)], true);
    }

    /// Files read before: before what was not read yet.
    pub fn again(&self, keys: impl IntoIterator<Item = (Key, Option<Stamp>)>) {
        if let Ok(mut q) = self.0.jobs.lock() {
            q.retain(|j| !matches!(j, Job::File(_, Some(_)))); // looked at anew anyway
        }
        self.push(keys.into_iter().map(|(k, s)| Job::File(k, s)), true);
    }

    /// The game opened or closed.
    pub fn game(&self, open: bool) {
        if self.0.game.swap(open, Ordering::Relaxed) != open {
            let _q = self.0.jobs.lock(); // under the lock, so one about to fall asleep sees it first
            self.0.wake.notify_all();
        }
    }
}

impl Shared {
    /// What to do next, and whether the game is open; none: told to stop. While the game is open only the first thread works.
    fn next(&self, first: bool) -> Option<(Job, bool)> {
        let mut q = self.jobs.lock().ok()?;
        loop {
            if self.stop.load(Ordering::Relaxed) {
                return None;
            }
            let game = self.game.load(Ordering::Relaxed);
            if (first || !game)
                && let Some(j) = q.pop_front()
            {
                return Some((j, game));
            }
            q = self.wake.wait(q).ok()?;
        }
    }

    fn old(&self) -> &[bool] {
        self.old.get_or_init(|| self.dims.iter().map(|d| !d.join("entities").is_dir()).collect())
    }

    fn run(&self, job: Job, world: &Path, send: &impl Fn(Told)) {
        match job {
            Job::List(land) => {
                let mut order: Vec<usize> = (0..self.dims.len()).collect();
                order.sort_by_key(|&k| k != self.first);
                let keys: Vec<Key> = order.into_iter().flat_map(|k| if land { land_keys(k as u16, &self.dims[k]) } else { mob_keys(k as u16, &self.dims[k]) }).collect();
                let old = self.old().iter().all(|o| *o);
                send(Told::Listed { land, files: keys.len(), old });
                if let Ok(mut q) = self.jobs.lock() {
                    // The mobs before the land that was listed already.
                    let jobs = keys.into_iter().map(|k| Job::File(k, None));
                    if land { q.extend(jobs) } else { jobs.rev().for_each(|j| q.push_front(j)) }
                    self.wake.notify_all();
                }
            }
            Job::Players(all) => send(Told::Read(Box::new(players(world, &all)))),
            Job::File(key, was) => {
                let Some(d) = key.dim().map(usize::from) else { return };
                let (Some(dir), Some(old)) = (self.dims.get(d), self.old().get(d)) else { return };
                if was.is_some_and(|was| was == stamp(&file_of(dir, key))) {
                    return; // as it was
                }
                if let Some(r) = read(dir, key, *old, &self.stop) {
                    send(Told::Read(Box::new(r)));
                }
            }
        }
    }
}

fn file_of(dim: &Path, key: Key) -> PathBuf {
    match key {
        Key::Players => dim.to_path_buf(),
        Key::Mobs(_, x, z) => dim.join(format!("entities/r.{x}.{z}.mca")),
        Key::Land(_, x, z) => dim.join(format!("region/r.{x}.{z}.mca")),
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        // Under the lock, so one about to fall asleep sees it first.
        let _q = self.0.jobs.lock();
        self.0.stop.store(true, Ordering::Relaxed);
        self.0.wake.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file};
    use crate::world::region::tests::{region, zlib};

    fn it(id: &'static str, n: i32) -> V<'static> {
        V::C(vec![("id", V::S(id)), ("count", V::I(n))])
    }

    fn all(dim: &Path, key: Key, old: bool) -> Read {
        read(dim, key, old, &AtomicBool::new(false)).unwrap()
    }

    /// Chests, a lectern, a box in a chest; a cow with a rider, a frame, a thing on the ground, a villager: each in its place,
    /// the same things together; a region read again takes the place of what it told.
    #[test]
    fn what_is_where() {
        let dim = crate::testkit::temp("census");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        std::fs::create_dir_all(dim.join("entities")).unwrap();
        let boxed = V::C(vec![
            ("Slot", V::B(3)),
            ("id", V::S("minecraft:shulker_box")),
            ("count", V::I(1)),
            ("components", V::C(vec![("minecraft:container", V::List(10, vec![V::C(vec![("slot", V::I(0)), ("item", it("minecraft:diamond", 7))])]))])),
        ]);
        let chest = |x: i32, items: Vec<V<'static>>| V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(x)), ("y", V::I(64)), ("z", V::I(5)), ("Items", V::List(10, items))]);
        let land = file(V::C(vec![(
            "block_entities",
            V::List(10, vec![
                chest(3, vec![it("minecraft:diamond", 2), it("minecraft:diamond", 3), boxed]),
                chest(4, vec![]),
                V::C(vec![("id", V::S("minecraft:lectern")), ("x", V::I(9)), ("y", V::I(60)), ("z", V::I(5)), ("Book", it("minecraft:written_book", 1))]),
                V::C(vec![("id", V::S("minecraft:vault")), ("x", V::I(12)), ("y", V::I(-20)), ("z", V::I(5)), ("server_data", V::C(vec![("rewarded_players", V::List(11, vec![V::Ints(vec![1, 2, 3, 4])]))]))]),
            ]),
        )]));
        std::fs::write(dim.join("region/r.0.0.mca"), region(&[(0, 2, zlib(&land), 1)])).unwrap();
        let pos = |x: f64| V::List(6, vec![V::D(x), V::D(64.0), V::D(8.5)]);
        let mobs = file(V::C(vec![(
            "Entities",
            V::List(10, vec![
                V::C(vec![("id", V::S("minecraft:cow")), ("Pos", pos(1.5)), ("Health", V::D(10.0)), ("CustomName", V::S("Bessie")), ("UUID", V::Ints(vec![1, 2, 3, 4])), ("Passengers", V::List(10, vec![V::C(vec![("id", V::S("minecraft:chicken")), ("Pos", pos(1.5)), ("Health", V::D(4.0))])]))]),
                V::C(vec![("id", V::S("minecraft:item_frame")), ("Pos", pos(2.5)), ("Item", it("minecraft:diamond", 1))]),
                V::C(vec![("id", V::S("minecraft:item")), ("Pos", pos(3.5)), ("Health", V::D(5.0)), ("Item", it("minecraft:apple", 4))]),
                V::C(vec![("id", V::S("minecraft:villager")), ("Pos", pos(4.5)), ("Health", V::D(20.0)), ("VillagerData", V::C(vec![("profession", V::S("minecraft:farmer"))]))]),
                V::C(vec![("id", V::S("minecraft:villager")), ("Pos", pos(5.5)), ("Health", V::D(20.0)), ("VillagerData", V::C(vec![("profession", V::S("minecraft:nitwit"))]))]),
                V::C(vec![
                    ("id", V::S("minecraft:horse")),
                    ("Pos", pos(6.5)),
                    ("Health", V::D(20.0)),
                    ("UUID", V::Ints(vec![5, 6, 7, 8])),
                    ("attributes", V::List(10, vec![V::C(vec![("id", V::S("minecraft:movement_speed")), ("base", V::D(0.25))])])),
                ]),
            ]),
        )]));
        std::fs::write(dim.join("entities/r.0.0.mca"), region(&[(0, 2, zlib(&mobs), 1)])).unwrap();
        assert_eq!((land_keys(1, &dim), mob_keys(1, &dim)), (vec![Key::Land(1, 0, 0)], vec![Key::Mobs(1, 0, 0)]));
        let mut c = Census::default();
        c.put(all(&dim, Key::Land(1, 0, 0), false));
        c.put(all(&dim, Key::Mobs(1, 0, 0), false));
        let diamonds = c.kinds.iter().position(|k| k.id == "minecraft:diamond").unwrap() as u32;
        let mut found: Vec<(What, String, u32, bool)> = c.parts.values().flat_map(|p| p.entries.iter().filter(|e| e.kind == diamonds).map(|e| { let h = &p.holders[e.holder as usize]; (h.what, c.name(h.id).to_string(), e.n, e.deep) })).collect();
        found.sort_by_key(|f| f.2);
        assert_eq!(found, [(What::Frame, "minecraft:item_frame".into(), 1, false), (What::Block, "minecraft:chest".into(), 5, false), (What::Block, "minecraft:chest".into(), 7, true)]);
        assert_eq!(c.parts[&Key::Land(1, 0, 0)].holders.len(), 2, "an empty chest holds nothing; the lectern its book");
        let vaults: Vec<_> = c.vaults(1, &[0, 0, 15, 15, -64, 0]).collect();
        assert_eq!(vaults, [&crate::world::vault::Seen { at: [12, -20, 5], opened: vec![[1, 2, 3, 4]].into() }], "a vault: who opened it");
        assert_eq!(c.vaults(2, &[0, 0, 15, 15, -64, 0]).count() + c.vaults(1, &[600, 0, 700, 15, -64, 0]).count(), 0, "another dimension, another region");
        let mut mobs: Vec<(String, bool, bool)> = c.mobs().map(|(_, m)| (c.name(m.id).to_string(), m.name.is_some(), m.trader.is_some())).collect();
        mobs.sort();
        assert!(c.mobs().any(|(_, m)| m.uuid == [1, 2, 3, 4] && m.name.is_some()));
        assert_eq!(mobs, [("minecraft:chicken", false, false), ("minecraft:cow", true, false), ("minecraft:horse", false, false), ("minecraft:villager", false, false), ("minecraft:villager", false, true)].map(|m| (m.0.to_string(), m.1, m.2)));
        let rides: Vec<Option<f32>> = c.mobs().filter_map(|(k, m)| c.ride(k, m)).map(|r| r.speed).collect();
        assert_eq!(rides, [Some(0.25)], "the horse's attributes, read again for it alone");
        // The same again: nothing twice, and nothing new.
        let n = c.entries;
        assert!(!c.put(all(&dim, Key::Land(1, 0, 0), false)));
        assert_eq!((c.entries, c.kinds.iter().filter(|k| k.id == "minecraft:diamond").count()), (n, 1));
        std::fs::remove_file(dim.join("region/r.0.0.mca")).unwrap();
        assert!(c.put(all(&dim, Key::Land(1, 0, 0), false)));
        assert!(c.parts[&Key::Land(1, 0, 0)].holders.is_empty());
    }

    /// A chest and a cart the game has not filled yet: kept with nothing in them till what they will hold is drawn in; a
    /// file read again as it was keeps that, one written since is drawn anew; what was drawn for another is not taken.
    #[test]
    fn unopened_drawn_in() {
        let dim = crate::testkit::temp("census-unopened");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        std::fs::create_dir_all(dim.join("entities")).unwrap();
        let sealed = |x: i32, seed: i64| V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(x)), ("y", V::I(64)), ("z", V::I(5)), ("LootTable", V::S("minecraft:chests/a")), ("LootTableSeed", V::L(seed))]);
        let land = |seed: i64| file(V::C(vec![("block_entities", V::List(10, vec![sealed(3, seed), sealed(4, 9)]))]));
        std::fs::write(dim.join("region/r.0.0.mca"), region(&[(0, 2, zlib(&land(7)), 1)])).unwrap();
        let cart = V::C(vec![("id", V::S("minecraft:chest_minecart")), ("Pos", V::List(6, vec![V::D(1.5), V::D(64.0), V::D(8.5)])), ("LootTable", V::S("minecraft:chests/b")), ("LootTableSeed", V::L(5))]);
        std::fs::write(dim.join("entities/r.0.0.mca"), region(&[(0, 2, zlib(&file(V::C(vec![("Entities", V::List(10, vec![cart]))]))), 1)])).unwrap();
        let mut c = Census::default();
        let key = Key::Land(0, 0, 0);
        c.put(all(&dim, key, false));
        c.put(all(&dim, Key::Mobs(0, 0, 0), false));
        assert_eq!(c.unopened(), 3);
        let p = &c.parts[&key];
        assert!(p.entries.is_empty() && p.holders.len() == 2 && !p.drawn);
        assert_eq!(p.unopened.iter().map(|u| (u.holder, u.sealed.seed, &*u.sealed.table)).collect::<Vec<_>>(), [(0, 7, "minecraft:chests/a"), (1, 9, "minecraft:chests/a")]);
        assert_eq!(c.parts[&Key::Mobs(0, 0, 0)].holders[0].what, What::Cart);
        let mut undrawn = c.undrawn();
        undrawn.sort_by_key(|u| u.0 == key);
        assert_eq!((undrawn.len(), undrawn[1].0, undrawn[1].2.len()), (2, key, 2));
        let stick = |n: i64| Stack { id: "minecraft:stick".into(), n, ..Default::default() };
        let notes = Arc::new(Notes { luck: true, ..Default::default() });
        let drawn = || vec![(vec![stick(2), stick(3)], Some(notes.clone())), (vec![stick(1)], None)];
        assert!(!c.draw_in(key, (1, None), drawn()), "drawn for the file as it was before");
        assert!(c.draw_in(key, undrawn[1].1, drawn()));
        assert!(!c.draw_in(key, undrawn[1].1, drawn()), "once");
        let p = &c.parts[&key];
        assert_eq!(p.entries.iter().map(|e| (e.holder, e.n, e.coming)).collect::<Vec<_>>(), [(0, 5, true), (1, 1, true)]);
        assert!(p.drawn && p.unopened[0].notes.is_some() && p.unopened[1].notes.is_none() && c.undrawn().len() == 1);
        assert!(!c.put(all(&dim, key, false)), "read again as it was: the same, drawn");
        assert_eq!(c.parts[&key].entries.len(), 2);
        std::fs::write(dim.join("region/r.0.0.mca"), region(&[(0, 2, zlib(&land(8)), 1)])).unwrap();
        assert!(c.put(all(&dim, key, false)));
        assert!(!c.parts[&key].drawn && c.parts[&key].entries.is_empty(), "another number: drawn anew");
    }

    /// A broken region, a chunk that is not one: nothing of them, and no harm.
    #[test]
    fn broken() {
        let dim = crate::testkit::temp("census-broken");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        std::fs::write(dim.join("region/r.0.0.mca"), b"not a region").unwrap();
        std::fs::write(dim.join("region/r.1.0.mca"), region(&[(0, 2, zlib(b"not nbt"), 1), (1, 2, zlib(&file(V::C(vec![("block_entities", V::List(10, vec![V::C(vec![("id", V::S("x"))])]))]))), 1)])).unwrap();
        for k in [Key::Land(0, 0, 0), Key::Land(0, 1, 0), Key::Land(0, 7, 7)] {
            assert!(all(&dim, k, true).part.holders.is_empty());
        }
        assert!(read(&dim, Key::Land(0, 1, 0), false, &AtomicBool::new(true)).is_none(), "told to stop");
    }

    /// The reader in the background: it lists the files, reads them, reads again only one written since.
    #[test]
    fn in_the_background() {
        let world = crate::testkit::temp("census-reader");
        for d in ["region", "entities"] {
            std::fs::create_dir_all(world.join(d)).unwrap();
            for x in 0..3 {
                std::fs::write(world.join(d).join(format!("r.{x}.0.mca")), region(&[])).unwrap();
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let r = Reader::start(world.clone(), vec![world.clone()], 0, true, move |t| {
            let _ = tx.send(t);
        });
        r.list(true);
        r.list(false);
        r.players(Vec::new());
        r.game(false);
        let mut c = Census::default();
        let (mut listed, mut left) = (Vec::new(), 9);
        while left > 0 {
            match rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap() {
                Told::Listed { land, files, old } => listed.push((land, files, old)),
                Told::Read(r) => drop(c.put(*r)),
            }
            left -= 1;
        }
        listed.sort();
        assert_eq!((listed, c.parts.len()), (vec![(false, 3, false), (true, 3, false)], 7));
        // Only the one written since is read again.
        std::fs::write(world.join("region/r.1.0.mca"), region(&[(0, 2, zlib(b"x"), 1)])).unwrap();
        r.again(c.files());
        let Told::Read(again) = rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap() else { panic!("a file") };
        assert_eq!(again.key, Key::Land(0, 1, 0));
        assert!(rx.recv_timeout(std::time::Duration::from_millis(200)).is_err());
    }
}
