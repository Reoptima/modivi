//! What traders will offer: since 26.1 the game keeps what may be offered in data files (`trade_set`, `villager_trade`) and picks
//! from them by sequences of random numbers that are the world's own, one for each level of each work; where each has come to
//! is saved with the world. So the next offers are known beforehand, when the same files are read and the same numbers drawn
//! (`AbstractVillager.addOffersFromTradeSet`, `VillagerTrade.getOffer`). What a trade does to the thing it gives (enchanting
//! it, a potion, a map) is the code of loot tables (`loot::table`), over the same packs.
//!
//! Mods change those files, and some change trading by their code: what was drawn since the world began is drawn again here and
//! held against what the world's villagers offer (`check`); where that is not the same, only what may come is told.

use super::find::fit_in;
use super::loot::random::{Random, Xoroshiro};
use super::loot::table::{self, Float, Fun, Int, Notes, Opening, Tables, Trading};
use super::nbt::{self, Tag};
use super::stack::Stack;
use super::things::{self, EMERALD};
use super::trade::{Offer, Trader, Who};
use super::{Win, census};
use crate::matching::{self, Whose, fold};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

// ---------- random numbers as the game draws them ----------

/// The sequence named `name` of a world, at its start (`RandomSequence`).
fn start(seed: i64, salt: i32, name: &str, world: bool, named: bool) -> Xoroshiro {
    let base = if world { seed as u64 } else { 0 } ^ salt as i64 as u64;
    let a = base ^ 0x6A09_E667_F3BC_C909;
    let (mut a, mut b) = (a, a.wrapping_add(0x9E37_79B9_7F4A_7C15));
    if named {
        let h = md5(name.as_bytes());
        let part = |k: usize| u64::from_be_bytes([h[k], h[k + 1], h[k + 2], h[k + 3], h[k + 4], h[k + 5], h[k + 6], h[k + 7]]);
        (a, b) = (a ^ part(0), b ^ part(8));
    }
    Xoroshiro { a: mixed(a), b: mixed(b) }
}

fn mixed(v: u64) -> u64 {
    let v = (v ^ (v >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let v = (v ^ (v >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    v ^ (v >> 31)
}

fn md5(b: &[u8]) -> [u8; 16] {
    const S: [[u32; 4]; 4] = [[7, 12, 17, 22], [5, 9, 14, 20], [4, 11, 16, 23], [6, 10, 15, 21]];
    let mut s: [u32; 4] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476];
    let mut m = b.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend((b.len() as u64 * 8).to_le_bytes());
    for part in m.as_chunks::<64>().0 {
        let w: Vec<u32> = part.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect();
        let [mut a, mut b, mut c, mut d] = s;
        for i in 0..64usize {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let k = (((i + 1) as f64).sin().abs() * 4_294_967_296.0) as u32;
            let turned = a.wrapping_add(f).wrapping_add(k).wrapping_add(w[g]).rotate_left(S[i / 16][i % 4]);
            (a, d, c, b) = (d, c, b, b.wrapping_add(turned));
        }
        for (o, v) in s.iter_mut().zip([a, b, c, d]) {
            *o = o.wrapping_add(v);
        }
    }
    let mut out = [0; 16];
    for (k, v) in s.iter().enumerate() {
        out[k * 4..k * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

// ---------- the files ----------

/// A thing and how many of it (`TradeCost`).
#[derive(Clone, Debug, PartialEq)]
struct Cost {
    id: String,
    n: Int,
}

#[derive(Clone, Debug, PartialEq)]
struct Trade {
    wants: Cost,
    also: Option<Cost>,
    gives: (String, i64),
    modifier: Option<Fun>,     // what is done to the thing given
    land: Option<Vec<String>>, // only to villagers of these lands
    chance: Option<f32>,       // only so often
    place: bool,               // only in some structure: few are there
    odd: bool,                 // read here unlike the game, or on what is not known here
    most: Int,
    xp: Int,
    by: Float,
    double: Vec<String>, // enchantments that make it twice as dear
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Set {
    amount: usize,
    sequence: Option<String>,
    trades: Vec<Trade>,
}

/// What traders may offer, as the packs' files have it: it does not change while the window is open.
#[derive(Default)]
struct Rules {
    tables: Option<Arc<Tables>>,
    sets: BTreeMap<(String, u8), Set>,
}

/// What they will: where the world's sequences have come to, how sure that is, what is sold next.
#[derive(Default)]
pub(crate) struct Book {
    rules: Arc<Rules>,
    now: HashMap<(String, u8), Xoroshiro>,
    starts: HashMap<(String, u8), Xoroshiro>,
    sure: HashMap<(String, u8), Sure>,
    ahead: Vec<Coming>,
    sold: Vec<Stack>, // what is sold in `ahead`, each thing once
}

/// What the next villagers of a work to come to a level sell for emeralds: to which of them, which thing (of `Book::sold`),
/// for how many.
struct Coming {
    work: String,
    level: u8,
    sells: Vec<(u16, u32, u8)>,
}

/// How sure the offers to come are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Sure {
    Wrong,   // the world's villagers offer something else: a mod's doing
    Likely,  // nobody of that level to ask yet; those of others offer what is drawn
    Checked, // the world's villagers offer what is drawn
}

/// No more trades of a set, offers of a level.
const ENTRIES: usize = 4096;
const OFFERS: usize = 64;

fn full(id: &str) -> String {
    if id.contains(':') { id.to_string() } else { format!("minecraft:{id}") }
}

/// A trade as its file has it; one the game would not read the same is odd: what it offers is not known.
fn trade(t: &Tables, id: &str) -> Option<Trade> {
    let v = t.data().json("villager_trade", id)?;
    let cost = |c: &Value| -> Option<Cost> {
        let n = c.get("count").map_or(Ok(Int::Is(1)), |n| t.number(n)).ok()?;
        Some(Cost { id: c.get("id")?.as_str().and_then(table::id)?, n })
    };
    let (wants, also) = (v.get("wants").and_then(cost), v.get("additional_wants").map(cost));
    let int = |k: &str, or: i32| v.get(k).map_or(Ok(Int::Is(or)), |n| t.number(n));
    let (most, xp) = (int("max_uses", 4), int("xp", 1));
    let by = v.get("reputation_discount").map_or(Ok(Float::Is(0.0)), |f| t.fraction(f));
    let modifier = v.get("given_item_modifier").map(|m| t.modifier(m)).transpose();
    let double = v.get("double_trade_price_enchantments").map(|d| t.ids("enchantment", d)).transpose();
    let gives = v["gives"]["id"].as_str().and_then(table::id);
    let count = v["gives"].get("count").map_or(Some(1), |c| c.as_i64().filter(|c| (1..=99).contains(c)));
    let odd = wants.is_none() || also == Some(None) || gives.is_none() || count.is_none() || most.is_err() || xp.is_err() || by.is_err() || modifier.is_err() || double.is_err();
    let mut t = Trade {
        wants: wants.unwrap_or(Cost { id: String::new(), n: Int::Is(1) }),
        also: also.flatten(),
        gives: (gives.unwrap_or_default(), count.unwrap_or(1)),
        modifier: modifier.ok().flatten(),
        land: None,
        chance: None,
        place: false,
        odd,
        most: most.unwrap_or(Int::Is(4)),
        xp: xp.unwrap_or(Int::Is(1)),
        by: by.unwrap_or(Float::Is(0.0)),
        double: double.ok().flatten().map_or_else(Vec::new, |d| d.to_vec()),
    };
    if let Some(p) = v.get("merchant_predicate") {
        match (p["type"].as_str().unwrap_or("").rsplit(':').next(), &p["predicate"]["minecraft:predicates"]["minecraft:villager/variant"]) {
            (_, Value::String(s)) => t.land = Some(vec![full(s)]),
            (_, Value::Array(a)) => t.land = Some(a.iter().take(ENTRIES).filter_map(Value::as_str).map(full).collect()),
            (Some("random_chance"), _) if p["chance"].is_number() => t.chance = p["chance"].as_f64().map(|c| c as f32),
            (Some("location_check"), _) => t.place = true,
            _ => t.odd = true,
        }
    }
    Some(t)
}

/// All of it read: what may be offered.
fn read(tables: Arc<Tables>) -> Rules {
    let mut sets = BTreeMap::new();
    let data = tables.data();
    let there: HashSet<String> = data.all("villager_trade").into_iter().collect();
    for id in data.all("trade_set") {
        // "minecraft:librarian/level_1": of which work, at which level.
        let Some((work, level)) = id.rsplit_once("/level_").and_then(|(w, l)| Some((w.to_string(), l.parse::<u8>().ok().filter(|l| (1..=5).contains(l))?))) else { continue };
        let Some(v) = data.json("trade_set", &id) else { continue };
        let Some(amount) = v["amount"].as_u64().map(|n| n.min(OFFERS as u64)) else { continue };
        let ids = v.get("trades").and_then(|t| tables.ids("villager_trade", t).ok()).unwrap_or_default();
        let trades = ids.iter().filter(|t| there.contains(*t)).take(ENTRIES).filter_map(|t| trade(&tables, t)).collect();
        sets.insert((work, level), Set { amount: amount as usize, sequence: v["random_sequence"].as_str().map(full), trades });
    }
    Rules { tables: Some(tables), sets }
}

// ---------- drawing ----------

/// One offer drawn: none, as the game has it (another is drawn then); not known.
enum One {
    Offer(Box<Offer>),
    None,
    Odd,
}

/// The offers of a level drawn; `odd`: what came after these is not known.
#[derive(Clone, Debug, Default, PartialEq)]
struct Drawn {
    offers: Vec<Offer>,
    odd: bool,
}

/// Whether what was drawn may not be what the game draws.
fn unsure(n: &Notes) -> bool {
    n.odd || n.biome || n.world || n.opener || n.items || !n.mods.is_empty() || !n.broken.is_empty() || !n.missing.is_empty()
}

fn nowhere(_: [i32; 3]) -> Option<String> {
    None
}

const ENCHANTED_BOOK: &str = "minecraft:enchanted_book";

impl Rules {
    fn draw(&self, set: &Set, d: &mut Xoroshiro, land: &str) -> Drawn {
        let mut left: Vec<&Trade> = set.trades.iter().collect();
        let mut out = Drawn::default();
        while out.offers.len() < set.amount && !left.is_empty() {
            let at = d.int(left.len() as i32) as usize;
            match self.one(left.remove(at), d, land) {
                One::Offer(o) => out.offers.push(*o),
                One::None => {}
                One::Odd => {
                    out.odd = true;
                    return out;
                }
            }
        }
        out
    }

    /// `VillagerTrade.getOffer`, drawn from `d`.
    fn one(&self, t: &Trade, d: &mut Xoroshiro, land: &str) -> One {
        if t.odd {
            return One::Odd;
        }
        if t.place || t.land.as_ref().is_some_and(|l| !l.iter().any(|l| l == land)) || t.chance.is_some_and(|c| d.float() >= c) {
            return One::None;
        }
        let Some(tables) = &self.tables else { return One::Odd };
        let at = Opening { at: [0, 0, 0], dimension: "minecraft:overworld", biome: &nowhere, opener: false, tool: None, trade: true };
        let mut tr = tables.trading(d, &at);
        let none = |tr: &Trading| if unsure(tr.notes()) { One::Odd } else { One::None };
        let mut sell = Stack { id: t.gives.0.clone(), n: t.gives.1, durability: super::stack::durability(&t.gives.0), ..Default::default() };
        let mut more = 0i32;
        if let Some(f) = &t.modifier {
            match tr.modify(f, sell) {
                (Some(s), cost) => (sell, more) = (s, cost),
                (None, _) => return none(&tr),
            }
        }
        // A map leads to a place the game looks for when the offer is made; with none near, it is dropped and another drawn.
        if tr.notes().map {
            return One::Odd;
        }
        if sell.id == ENCHANTED_BOOK && sell.enchants.iter().any(|e| t.double.contains(&e.0)) {
            more = more.wrapping_mul(2);
        }
        // `TradeCost.toItemCost`: no more than a stack of it.
        let of = |tr: &mut Trading, c: &Cost, more: i32| {
            let n = tr.int(&c.n).wrapping_add(more).clamp(0, super::stack::most(&c.id).min(i32::MAX as u32) as i32);
            (n >= 1).then(|| Stack { id: c.id.clone(), n: n as i64, ..Default::default() })
        };
        let Some(buy) = of(&mut tr, &t.wants, more) else { return none(&tr) };
        let also = match &t.also {
            Some(c) => match of(&mut tr, c, 0) {
                Some(s) => Some(s),
                None => return none(&tr),
            },
            None => None,
        };
        let most = tr.int(&t.most).max(1) as i64;
        tr.int(&t.xp);
        let by = tr.float(&t.by).max(0.0);
        if unsure(tr.notes()) {
            return One::Odd;
        }
        One::Offer(Box::new(Offer { buy, also, sell, most, by, ..Default::default() }))
    }

    /// How many offers a level brings a villager of that land.
    fn brings(&self, work: &str, level: u8, land: &str) -> Option<usize> {
        let s = self.sets.get(&(work.to_string(), level))?;
        Some(s.trades.iter().filter(|t| !t.place && t.land.as_ref().is_none_or(|l| l.iter().any(|l| l == land))).count().min(s.amount))
    }
}

/// Whether a set's offers depend on a villager's land: then what others drew is not known.
fn by_land(set: &Set) -> bool {
    set.trades.iter().any(|t| t.land.is_some() || t.odd)
}

impl Book {
    /// As the world is saved now, held against its traders.
    fn of(rules: Arc<Rules>, world: &Path, traders: &[Trader]) -> Book {
        let mut b = Book { rules, ..Default::default() };
        b.at(world);
        b.check(traders);
        b.look_ahead();
        b
    }

    /// Where the world's sequences have come to.
    fn at(&mut self, world: &Path) {
        let Some((seed, salts)) = saved(world) else { return };
        for (k, set) in &self.rules.sets {
            let Some(name) = &set.sequence else { continue };
            let start = start(seed, salts.salt, name, salts.world, salts.named);
            self.starts.insert(k.clone(), start);
            self.now.insert(k.clone(), salts.at.get(name).copied().unwrap_or(start));
        }
    }

    /// All that was drawn since the world began is drawn again, and held against what its villagers offer.
    fn check(&mut self, traders: &[Trader]) {
        let rules = self.rules.clone();
        let mut checked: HashMap<(String, u8), Sure> = HashMap::new();
        for (k, set) in &rules.sets {
            let (Some(start), Some(now)) = (self.starts.get(k), self.now.get(k)) else { continue };
            if by_land(set) || start == now {
                continue;
            }
            let of: Vec<&Trader> = traders.iter().filter(|t| t.work == k.0 && t.level >= k.1 && t.offers.is_some()).collect();
            if of.is_empty() {
                continue;
            }
            // And a few more: a world that was not closed well may have villagers of later draws than it remembers.
            const DRAWS: usize = 5000;
            const LATER: usize = 24;
            let (mut d, mut all) = (*start, Vec::new());
            let (mut there, mut left) = (false, DRAWS);
            while left > 0 {
                let one = rules.draw(set, &mut d, "");
                if one.odd {
                    break;
                }
                all.push(one.offers);
                left -= 1;
                if d == *now && !there {
                    (there, left) = (true, LATER);
                }
            }
            let (mut same, mut told) = (there, 0);
            for t in of {
                let Some(offers) = t.offers.as_ref() else { continue };
                let before: usize = (1..k.1).map(|l| rules.brings(&k.0, l, &t.land).unwrap_or(2)).sum();
                let n = rules.brings(&k.0, k.1, &t.land).unwrap_or(2);
                let Some(mine) = offers.get(before..before + n) else { continue };
                // One put into a structure with offers of its own says nothing.
                if !mine.iter().all(|o| set.trades.iter().any(|t| !t.place && t.wants.id == o.buy.id && t.gives.0 == o.sell.id)) {
                    continue;
                }
                told += 1;
                same &= all.iter().any(|a| a.len() == n && a.iter().zip(mine).all(|(a, b)| like(a, b)));
            }
            if told > 0 || !there {
                checked.insert(k.clone(), if same { Sure::Checked } else { Sure::Wrong });
            }
        }
        // Where there is nobody to ask: as the sets that choose the same way fared. Enchantments are chosen from lists all
        // share: one of them wrong, all are.
        let way = |s: &Set| {
            s.trades.iter().filter_map(|t| t.modifier.as_ref()).map(Fun::enchanting).max().unwrap_or(0) as usize
        };
        let fared = |w: usize| -> Vec<Sure> { checked.iter().filter(|(k, _)| rules.sets.get(*k).is_some_and(|s| way(s) == w)).map(|(_, s)| *s).collect() };
        let ways = [fared(0), fared(1), fared(2)];
        let mut sure = HashMap::new();
        for (k, s) in &rules.sets {
            let w = way(s);
            let (wrong, right) = (ways[w].contains(&Sure::Wrong), ways[w].contains(&Sure::Checked));
            let kin = if wrong && (w > 0 || !right) { Sure::Wrong } else { Sure::Likely };
            sure.insert(k.clone(), checked.get(k).copied().unwrap_or(kin));
        }
        self.sure = sure;
    }

    /// The offers the next villagers of a work to come to a level get, one after another (`land`: their land, where it matters).
    fn next(&self, k: &(String, u8), land: &str, n: usize) -> Vec<Drawn> {
        let rules = &self.rules;
        let (Some(set), Some(now)) = (rules.sets.get(k), self.now.get(k)) else { return Vec::new() };
        let mut d = *now;
        let mut out = Vec::new();
        for _ in 0..n {
            let one = rules.draw(set, &mut d, land);
            let odd = one.odd;
            out.push(one);
            if odd || by_land(set) {
                break; // who comes between is not known
            }
        }
        out
    }

    /// What the next villagers sell, of every set where that is known: found by words later.
    fn look_ahead(&mut self) {
        let mut at: HashMap<Stack, u32> = HashMap::new();
        let mut ahead = Vec::new();
        for k in self.rules.sets.iter().filter(|(k, s)| !by_land(s) && self.sure.get(*k).is_some_and(|s| *s != Sure::Wrong)).map(|x| x.0) {
            let mut sells = Vec::new();
            for (n, d) in self.next(k, "", AHEAD).into_iter().enumerate().take_while(|(_, d)| !d.odd) {
                for o in d.offers.iter().filter(|o| o.sell.id != EMERALD && o.buy.id == EMERALD) {
                    let s = census::plain(&o.sell);
                    let next = self.sold.len() as u32;
                    let i = *at.entry(s).or_insert_with_key(|s| {
                        self.sold.push(s.clone());
                        next
                    });
                    sells.push((n as u16, i, o.base() as u8));
                }
            }
            if !sells.is_empty() {
                ahead.push(Coming { work: k.0.clone(), level: k.1, sells });
            }
        }
        self.ahead = ahead;
    }
}

/// Whether an offer is the one drawn, as far as both are told.
fn like(a: &Offer, b: &Offer) -> bool {
    let same = |a: &Stack, b: &Stack| a.id == b.id && a.n == b.n;
    let mut e = [a.sell.enchants.clone(), b.sell.enchants.clone()];
    e.iter_mut().for_each(|e| e.sort());
    same(&a.buy, &b.buy) && same(&a.sell, &b.sell) && a.also.as_ref().map(|s| &s.id) == b.also.as_ref().map(|s| &s.id) && e[0] == e[1]
}

struct Salts {
    salt: i32,
    world: bool,
    named: bool,
    at: HashMap<String, Xoroshiro>,
}

/// The world's seed: where it is kept since 26.1, else in `level.dat`.
pub(super) fn seed(world: &Path) -> Option<i64> {
    let file = |name: &str| Some(world.join(name)).filter(|p| p.is_file()).and_then(|p| nbt::gunzip_file(&p, 64 << 20));
    match file("data/minecraft/world_gen_settings.dat") {
        Some(b) => nbt::read(&b)?.get("data")?.get("seed")?.int(),
        None => nbt::read(&file("level.dat")?)?.get("Data")?.get("WorldGenSettings")?.get("seed")?.int(),
    }
}

/// The world's seed, and where its sequences have come to.
fn saved(world: &Path) -> Option<(i64, Salts)> {
    let file = |names: &[&str]| names.iter().map(|n| world.join(n)).find(|p| p.is_file()).and_then(|p| nbt::gunzip_file(&p, 64 << 20));
    let seed = seed(world)?;
    let mut s = Salts { salt: 0, world: true, named: true, at: HashMap::new() };
    if let Some(b) = file(&["data/minecraft/random_sequences.dat", "data/random_sequences.dat"])
        && let Some(t) = nbt::read(&b)
        && let Some(d) = t.get("data")
    {
        let yes = |k: &str| d.get(k).and_then(Tag::int).is_none_or(|v| v != 0);
        s.salt = d.get("salt").and_then(Tag::int).unwrap_or(0) as i32;
        (s.world, s.named) = (yes("include_world_seed"), yes("include_sequence_id"));
        if let Some(Tag::Compound(all)) = d.get("sequences") {
            for (k, v) in all {
                if let Some(l) = v.get("source").and_then(Tag::longs).filter(|l| l.len() == 2) {
                    s.at.insert(String::from_utf8_lossy(k).into_owned(), Xoroshiro { a: l.get(0), b: l.get(1) });
                }
            }
        }
    }
    Some((seed, s))
}

// ---------- the window's part ----------

/// What is foreseen, once it is asked for.
#[derive(Default)]
pub(super) struct Foresee {
    wanted: bool,
    asked: bool,  // being read
    stale: bool,  // the world was written since: where its sequences have come to is read again
    book: Option<Box<Book>>,
    made: u32,    // so many times
    labels: Vec<(String, String)>, // the names of `Book::sold`, and folded
    labelled: Option<(u32, &'static str, u32)>, // what they are made of: `made`, the language, the words known
    pub at: Option<[f32; 3]>,                  // a trader's window to open there, once they are read
    pub shown: Option<super::trader_view::Next>, // what is ahead, listed
}

/// To be read in the background.
pub(super) struct Ask {
    rules: Option<Arc<Rules>>, // read already
    packs: Arc<super::loot::Engine>,
    world: PathBuf,
    traders: Vec<Trader>,
}

/// It is wanted: read once the traders are known.
pub(super) fn want(w: &mut Win) {
    w.foresee.wanted = true;
    things::want(w, false);
}

/// The world was written, or its traders read again.
pub(super) fn written(w: &mut Win) {
    w.foresee.stale = true;
}

/// To read it now, if it is wanted and not as the world is.
pub(super) fn ask(w: &mut Win) -> Option<Ask> {
    if !w.foresee.wanted || w.foresee.asked || (w.foresee.book.is_some() && !w.foresee.stale) || !things::traders_read(w) {
        return None;
    }
    (w.foresee.asked, w.foresee.stale) = (true, false);
    let rules = w.foresee.book.as_ref().map(|b| b.rules.clone());
    let traders: Vec<Trader> = w.things.census.mobs().filter_map(|(_, m)| m.trader.as_deref()).filter(|t| t.offers.is_some()).cloned().collect();
    Some(Ask { rules, packs: w.loot.clone(), world: w.dir.clone(), traders })
}

impl Ask {
    pub(super) fn make(self) -> Book {
        // A game before 26.1 (no trades in files): nothing is known beforehand.
        let rules = match self.rules {
            Some(r) => r,
            None => Arc::new(self.packs.tables().map(read).unwrap_or_default()),
        };
        Book::of(rules, &self.world, &self.traders)
    }
}

pub(super) fn arrived(w: &mut Win, book: Book) {
    w.foresee.asked = false;
    // Where nothing was drawn since, all stays as it is.
    if w.foresee.book.as_ref().is_some_and(|b| Arc::ptr_eq(&b.rules, &book.rules) && b.now == book.now && b.sure == book.sure) {
        return;
    }
    w.foresee.book = Some(Box::new(book));
    w.foresee.made += 1;
    w.things.seen += 1;
    super::trader_view::again(w); // the list of what is ahead, if it is open
}

/// Whether what can be foreseen is known.
pub(super) fn ready(w: &Win) -> bool {
    w.foresee.book.is_some()
}

/// The names of what is sold next, made again as that or the words change.
pub(super) fn label(w: &mut Win) {
    let key = (w.foresee.made, crate::i18n::current(), w.things.words_known());
    if w.foresee.labelled == Some(key) {
        return;
    }
    let names = w.things.names(&w.words);
    let sold = w.foresee.book.as_ref().map_or(&[][..], |b| &b.sold);
    let labels: Vec<(String, String)> = sold
        .iter()
        .map(|s| {
            let name = things::sold(&names, s);
            let folded = fold(&name);
            (name, folded)
        })
        .collect();
    (w.foresee.labels, w.foresee.labelled) = (labels, Some(key));
}

/// Whether the words find anything that is to come (`@` aside).
pub(super) fn any(w: &Win, q: &matching::Ask) -> bool {
    w.foresee.labels.iter().any(|l| fit_in(q, &l.1, "", Whose::Any).is_some())
}

/// Something to come that the words find.
#[derive(Clone, Debug)]
pub(super) struct Found {
    pub work: String,
    pub level: u8,
    pub count: usize, // the first, the second…
    pub name: String,
    pub face: Stack,
    pub price: i64,
}

/// What the words find of what is to come, of these works: the first two of each level. `@` takes a thing sold by whom it
/// comes from (`owners`).
pub(super) fn find(w: &Win, q: &matching::Ask, works: &HashSet<String>, owners: &mut super::owners::Owners) -> Vec<Found> {
    let Some(b) = w.foresee.book.as_ref() else { return Vec::new() };
    let fits: Vec<bool> = (w.foresee.labels.iter().enumerate())
        .map(|(i, l)| match b.sold.get(i).filter(|_| q.by_mods()) {
            Some(s) => {
                let k = owners.of_id(&s.id);
                fit_in(q, &l.1, "", owners.whose(k)).is_some()
            }
            None => fit_in(q, &l.1, "", Whose::Any).is_some(),
        })
        .collect();
    let mut out = Vec::new();
    if !fits.contains(&true) {
        return out;
    }
    for c in b.ahead.iter().filter(|c| works.contains(&c.work)) {
        for (n, i, price) in c.sells.iter().filter(|s| fits.get(s.1 as usize) == Some(&true)).take(2) {
            let (Some(face), Some(l)) = (b.sold.get(*i as usize), w.foresee.labels.get(*i as usize)) else { continue };
            out.push(Found { work: c.work.clone(), level: c.level, count: *n as usize + 1, name: l.0.clone(), face: face.clone(), price: *price as i64 });
        }
    }
    out
}

/// A level to come.
pub(super) struct Level {
    pub level: u8,
    pub offers: Option<Vec<Offer>>, // none: only what there may be is known
    pub vague: bool,                // one more offer there is not known
    pub sure: Sure,
    pub amount: usize,
    pub may: Vec<Offer>,
}

/// The levels to come of a trader, and its own if its offers are not chosen yet.
pub(super) fn of(w: &Win, t: &Trader) -> Vec<Level> {
    let Some(b) = w.foresee.book.as_ref().filter(|_| t.who != Who::Wandering) else { return Vec::new() };
    let from = if t.offers.is_some() { t.level + 1 } else { 1 };
    let land = full(&t.land);
    (from..=5)
        .filter_map(|level| {
            let k = (t.work.clone(), level);
            let set = b.rules.sets.get(&k)?;
            let sure = b.sure.get(&k).copied().unwrap_or(Sure::Wrong);
            let mut next = b.next(&k, &land, 1).into_iter().next().filter(|_| sure != Sure::Wrong);
            if next.as_ref().is_some_and(|n| n.odd && n.offers.is_empty()) {
                next = None;
            }
            let may = set
                .trades
                .iter()
                .filter(|t| t.land.as_ref().is_none_or(|l| l.contains(&land)))
                .map(|t| Offer { buy: Stack { id: t.wants.id.clone(), n: t.wants.n.least().unwrap_or(1).max(1) as i64, ..Default::default() }, sell: Stack { id: t.gives.0.clone(), n: t.gives.1, ..Default::default() }, ..Default::default() })
                .collect();
            Some(Level { level, vague: next.as_ref().is_some_and(|n| n.odd), offers: next.map(|n| n.offers), sure, amount: set.amount.min(set.trades.len()), may })
        })
        .collect()
}

/// A trader's offers by the level that brought them, where that is known; else all together.
pub(super) fn by_level<'a>(w: &Win, t: &Trader, all: &'a [Offer]) -> Vec<(Option<u8>, &'a [Offer])> {
    if all.is_empty() {
        return Vec::new();
    }
    let land = full(&t.land);
    let brings: Vec<usize> = (1..=t.level)
        .map(|l| w.foresee.book.as_ref().and_then(|b| b.rules.brings(&t.work, l, &land)).unwrap_or(2))
        .collect();
    if t.who == Who::Wandering || brings.iter().sum::<usize>() != all.len() {
        return vec![(None, all)];
    }
    let mut at = 0;
    brings
        .iter()
        .enumerate()
        .map(|(k, n)| {
            at += n;
            (Some(k as u8 + 1), &all[at - n..at])
        })
        .collect()
}

/// A work's level, and what the next to come to it get, one after another.
pub(super) struct Ahead {
    pub work: String,
    pub level: u8,
    pub next: Vec<Vec<Offer>>,
}

/// How many of the next are looked at.
const AHEAD: usize = 160;

/// What the next villagers of a work to come to a level get, where it is known, and how sure that is.
pub(super) fn ahead_of(w: &Win, work: &str, level: u8) -> Option<(Ahead, Sure)> {
    let k = (work.to_string(), level);
    let b = w.foresee.book.as_ref()?;
    let sure = b.sure.get(&k).copied().filter(|s| *s != Sure::Wrong)?;
    let next: Vec<Vec<Offer>> = b.next(&k, "", AHEAD).into_iter().take_while(|d| !d.odd).map(|d| d.offers).collect();
    if next.is_empty() || by_land(b.rules.sets.get(&k)?) {
        return None;
    }
    Some((Ahead { work: k.0, level, next }, sure))
}

#[cfg(test)]
mod tests {
    use super::super::loot::packs::Packs;
    use super::*;

    /// The numbers the game draws: MD5 of a name, the sequence's start, its draws (as a real world of 26.3 saved them).
    #[test]
    fn numbers_as_the_game_draws_them() {
        let hex = |b: [u8; 16]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex(md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex(md5(b"minecraft:trade_set/librarian/level_1")).len(), 32);
        assert_eq!(hex(md5(&[b'a'; 100])), "36a92cc94a9e0fa21f625f8bfb007adf");
        let mut d = Xoroshiro { a: 1, b: 2 };
        let first: Vec<u64> = (0..3).map(|_| d.next()).collect();
        let mut e = Xoroshiro { a: 1, b: 2 };
        assert_eq!(first[0], 3u64.rotate_left(17) + 1);
        assert_eq!((0..3).map(|_| e.next()).collect::<Vec<_>>(), first);
        let mut d = start(42, 0, "minecraft:trade_set/librarian/level_1", true, true);
        assert!((0..1000).all(|_| (0..7).contains(&d.int(7)) && (0.0..1.0).contains(&d.float())));
        assert_eq!(start(42, 0, "a", true, true), start(42, 0, "a", true, true));
        assert_ne!(start(42, 0, "a", true, true), start(42, 0, "b", true, true));
        assert_eq!(start(42, 0, "a", true, false), start(42, 0, "b", true, false));
    }

    /// The game's jar of a test, with these files under `data/`.
    fn tables(name: &str, files: &[(&str, &str)]) -> Arc<Tables> {
        let dir = crate::testkit::temp(name);
        let jar = dir.join("game.jar");
        let all: Vec<(String, &str)> = files.iter().map(|(n, b)| (format!("data/{n}.json"), *b)).collect();
        crate::testkit::zip(&jar, &all.iter().map(|(n, b)| (n.as_str(), *b)).collect::<Vec<_>>());
        Arc::new(Tables::new(Box::new(Packs::new(&jar, None, &[], &dir).unwrap())))
    }

    /// Made up, as the game's librarian's are written: a book enchanted at random and dearer for it, and twice as dear for
    /// mending; paper; a boat only for a swamp's villager.
    const SMALL: [(&str, &str); 9] = [
        ("minecraft/trade_set/librarian/level_1", r##"{"amount":2,"random_sequence":"minecraft:trade_set/librarian/level_1","trades":"#minecraft:librarian/level_1"}"##),
        ("minecraft/tags/villager_trade/librarian/level_1", r#"{"values":["minecraft:paper","minecraft:book","minecraft:boat","minecraft:gone"]}"#),
        ("minecraft/villager_trade/paper", r#"{"wants":{"id":"minecraft:paper","count":24},"gives":{"id":"minecraft:emerald"},"max_uses":16,"reputation_discount":0.05}"#),
        ("minecraft/villager_trade/boat", r#"{"wants":{"id":"minecraft:oak_boat"},"gives":{"id":"minecraft:emerald"},"merchant_predicate":{"type":"minecraft:entity_properties","entity":"this","predicate":{"minecraft:predicates":{"minecraft:villager/variant":"minecraft:swamp"}}}}"#),
        (
            "minecraft/villager_trade/book",
            r##"{"wants":{"id":"minecraft:emerald","count":0},"additional_wants":{"id":"minecraft:book"},"gives":{"id":"minecraft:enchanted_book"},"double_trade_price_enchantments":"#minecraft:double","given_item_modifier":[{"type":"minecraft:enchant_randomly","include_additional_cost_component":true,"only_compatible":false,"options":"#minecraft:tradeable"},{"type":"minecraft:filtered","item_filter":{"items":"minecraft:enchanted_book","predicates":{"minecraft:stored_enchantments":[{}]}},"on_fail":{"type":"minecraft:discard"}}],"max_uses":12,"reputation_discount":0.2}"##,
        ),
        ("minecraft/tags/enchantment/tradeable", r#"{"values":["minecraft:mending","minecraft:sharpness","minecraft:none_such"]}"#),
        ("minecraft/tags/enchantment/double", r#"{"values":["minecraft:mending"]}"#),
        ("minecraft/enchantment/mending", r#"{"max_level":1,"weight":2,"min_cost":{"base":25,"per_level_above_first":25},"max_cost":{"base":75,"per_level_above_first":25},"supported_items":["minecraft:iron_sword"]}"#),
        ("minecraft/enchantment/sharpness", r#"{"max_level":5,"weight":10,"min_cost":{"base":1,"per_level_above_first":11},"max_cost":{"base":21,"per_level_above_first":11},"supported_items":"minecraft:iron_sword"}"#),
    ];

    /// The files as the game has them: a tag's trades that there are, in its order; a boat only for a swamp's villager; a
    /// book's price as its enchantment adds to it.
    #[test]
    fn read_and_drawn() {
        let b = read(tables("foresee-read", &SMALL));
        let k = ("minecraft:librarian".to_string(), 1);
        let set = &b.sets[&k];
        assert_eq!((set.amount, set.trades.len()), (2, 3));
        assert_eq!(set.trades[1].modifier.as_ref().map(Fun::enchanting), Some(2));
        assert_eq!((b.brings("minecraft:librarian", 1, "minecraft:plains"), b.brings("minecraft:librarian", 2, "")), (Some(2), None));
        let mut d = start(5, 0, "x", true, true);
        for _ in 0..200 {
            let one = b.draw(set, &mut d, "minecraft:plains");
            assert!(!one.odd && one.offers.len() == 2 && one.offers.iter().all(|o| o.buy.id != "minecraft:oak_boat"), "{one:?}");
            let book = one.offers.iter().find(|o| o.sell.id == ENCHANTED_BOOK).unwrap();
            let (e, l) = &book.sell.enchants[0];
            let (least, most) = if e == "minecraft:mending" { (10, 38) } else { (2 + 3 * l, 2 + 4 + 10 * l + 3 * l) };
            assert!((least..=most).contains(&book.buy.n), "{book:?}");
            assert_eq!((book.also.as_ref().map(|a| a.id.as_str()), book.most, book.by), (Some("minecraft:book"), 12, 0.2));
        }
        assert!((0..200).any(|_| b.draw(set, &mut d, "minecraft:swamp").offers.iter().any(|o| o.buy.id == "minecraft:oak_boat")));
    }

    /// What the villagers of a world offer is what is drawn: checked; another offer among them: not believed.
    #[test]
    fn held_against_the_villagers() {
        let mut files = SMALL.to_vec();
        files[1].1 = r#"{"values":["minecraft:paper","minecraft:book"]}"#;
        let rules = Arc::new(read(tables("foresee-held", &files)));
        let k = ("minecraft:librarian".to_string(), 1);
        let book = || {
            let mut b = Book { rules: rules.clone(), ..Default::default() };
            let start = start(7, 0, "s", true, true);
            let mut now = start;
            let drawn: Vec<Drawn> = (0..5).map(|_| b.rules.draw(&b.rules.sets[&k], &mut now, "")).collect();
            b.starts.insert(k.clone(), start);
            b.now.insert(k.clone(), now);
            (b, drawn)
        };
        let villager = |o: Vec<Offer>| Trader { work: "minecraft:librarian".into(), land: "minecraft:snow".into(), level: 1, offers: Some(o), ..Default::default() };
        let (mut b, drawn) = book();
        b.check(&[villager(drawn[1].offers.clone()), villager(drawn[4].offers.clone())]);
        assert_eq!(b.sure[&k], Sure::Checked);
        let next = b.next(&k, "", 3);
        assert_eq!((next.len(), next[0].offers.len()), (3, 2));
        b.look_ahead();
        let sells = &b.ahead[0].sells;
        assert!(b.ahead.len() == 1 && sells.len() == AHEAD && b.sold.iter().all(|s| s.id == ENCHANTED_BOOK), "a book each, the paper is bought");
        assert_eq!(Some(sells[0].2 as i64), next[0].offers.iter().find(|o| o.sell.id != EMERALD).map(|o| o.buy.n));
        let (mut b, drawn) = book();
        let mut other = drawn[1].offers.clone();
        other[0].buy.n += 1;
        b.check(&[villager(other)]);
        assert_eq!(b.sure[&k], Sure::Wrong);
        let (mut b, _) = book();
        b.check(&[]);
        assert_eq!(b.sure[&k], Sure::Likely, "nobody to ask");
        b.now.insert(k.clone(), Xoroshiro { a: 1, b: 2 });
        b.check(&[villager(drawn[1].offers.clone())]);
        assert_eq!(b.sure[&k], Sure::Wrong, "never come to where the world is");
    }

    /// Files past all sense: an enchantment's levels, numbers wider than an `int`, levels without a kind. What is drawn
    /// stays within what the game would give, or is not told.
    #[test]
    fn files_past_sense() {
        let odd = r#"{"max_level":200000000,"weight":10,"min_cost":{"base":-9223372036854775808,"per_level_above_first":9223372036854775807},"max_cost":{"base":9223372036854775807,"per_level_above_first":9223372036854775807},"supported_items":"minecraft:iron_sword"}"#;
        let trade = |wants: &str, levels: &str| format!(r#"{{"wants":{{"id":"minecraft:emerald","count":{wants}}},"gives":{{"id":"minecraft:iron_sword"}},"max_uses":9223372036854775807,"given_item_modifier":{{"type":"enchant_with_levels","levels":{levels},"options":"minecraft:sharpness"}}}}"#);
        let cases = [
            ("{\"type\":\"uniform\",\"min\":-9223372036854775808,\"max\":5}", "3", false),
            ("9", "{\"min\":-9223372036854775808,\"max\":9223372036854775807}", true),
            ("9", "7", false),
            ("{\"type\":\"add\",\"inputs\":[2147483647,1]}", "7", false),
        ];
        for (n, (wants, levels, odd_file)) in cases.into_iter().enumerate() {
            let paper = trade(wants, levels);
            let mut files = SMALL.to_vec();
            files[2].1 = &paper;
            files[8].1 = odd;
            let r = read(tables(&format!("foresee-odd-{n}"), &files));
            let set = &r.sets[&("minecraft:librarian".to_string(), 1)];
            assert_eq!(set.trades[0].odd, odd_file, "{n}");
            let mut d = start(5, 0, "x", true, true);
            for _ in 0..50 {
                let one = r.draw(set, &mut d, "minecraft:plains");
                assert!(one.offers.iter().all(|o| (1..=64).contains(&o.buy.n) && o.sell.n <= 99 && o.most >= 1), "{n} {one:?}");
            }
        }
    }
}
