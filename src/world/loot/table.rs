//! A loot table of 26.3 as the game reads and draws it (`LootTable`, `LootPool`, the entries, conditions, item functions
//! and numbers its tables use): what comes out, in the game's order, and what may make the game's differ.
//!
//! The game reads only what it knows, and strictly: keys of old versions (`functions`, `conditions`) it passes over, but a
//! file lacking what it needs, with a number where a flag goes (or the other way round), naming a kind of the game's own
//! that is not there, or a tag or file no pack has, it does not read at all. Since 26.3 loot tables load as a registry, and
//! one file it cannot read stops all data from loading: in a world that opens, every table reads. One Modivi cannot read
//! is one it reads unlike the game, and what it gives is not known. Only a table no pack has gives nothing (`LootTable.EMPTY`).
//! A container is filled with no one's luck here: so it is when a hopper or an explosion opens it, or a player without the
//! Luck effect.

use super::enchant::{self, BOOK, Enchant, ease};
use super::fill::in_slots;
use super::random::{Random, between, between_f};
use crate::world::stack::Stack;
use serde_json::{Number, Value};
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

/// The packs' files, the game's first and the world's last, as the game puts them together.
pub trait Data: Send + Sync {
    /// A file of a kind (`loot_table`, `predicate`, `item_modifier`, `enchantment`, ...): the topmost pack's.
    fn json(&self, kind: &str, id: &str) -> Option<Value>;
    /// The ids of a tag, in the game's order; none where no pack has it.
    fn tag(&self, kind: &str, id: &str) -> Option<Arc<Vec<String>>>;
    /// All ids of a kind, in any order.
    fn all(&self, kind: &str) -> Vec<String>;
}

impl<T: Data + ?Sized> Data for Arc<T> {
    fn json(&self, kind: &str, id: &str) -> Option<Value> {
        (**self).json(kind, id)
    }

    fn tag(&self, kind: &str, id: &str) -> Option<Arc<Vec<String>>> {
        (**self).tag(kind, id)
    }

    fn all(&self, kind: &str) -> Vec<String> {
        (**self).all(kind)
    }
}

/// How the game counts what a container gets, and what makes the game's differ from what is told.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes {
    pub missing: BTreeSet<String>, // the container's table, in no pack: the game gives nothing
    pub broken: BTreeSet<String>,  // tables read here unlike the game: what they give is not known
    pub old: BTreeSet<String>,     // tables written for old versions: the game passes over part of them
    pub mods: BTreeSet<String>,    // namespaces of mods' rules not known here: conditions taken as so, functions as doing nothing
    pub luck: bool,                // weights or rolls that a player's luck changes
    pub map: bool,                 // a map to a place the game looks for when it is opened
    pub biome: bool,               // a place's biome asked for and not known
    pub opener: bool,              // what depends on who opens it
    pub world: bool,               // what depends on the world when it is opened: weather, time, scores, buildings
    pub items: bool,               // a mod's thing: how it wears or takes enchanting is in its code
    pub odd: bool,                 // something of the game's not drawn here as it is: what comes after may differ
    pub lost: usize,               // stacks the container has no room for: the game leaves them out
    pub tables: BTreeSet<String>,  // the tables drawn from, those in others too
    pub code: BTreeSet<String>,    // mods whose code names one of them: they may add to it
    pub code_any: BTreeSet<String>, // mods whose code changes loot, and names no table
}

impl Notes {
    /// What another half of a container adds to what is told of it.
    pub fn add(&mut self, o: Notes) {
        for (to, from) in [(&mut self.missing, o.missing), (&mut self.broken, o.broken), (&mut self.old, o.old), (&mut self.mods, o.mods), (&mut self.tables, o.tables), (&mut self.code, o.code), (&mut self.code_any, o.code_any)] {
            to.extend(from);
        }
        for (to, from) in [(&mut self.luck, o.luck), (&mut self.map, o.map), (&mut self.biome, o.biome), (&mut self.opener, o.opener), (&mut self.world, o.world), (&mut self.items, o.items), (&mut self.odd, o.odd)] {
            *to |= from;
        }
        self.lost += o.lost;
    }
}

/// What a container's table gives, in the game's order, each stack no bigger than a slot holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub items: Vec<Stack>,
    pub notes: Notes,
}

/// Where and how it is opened: what conditions ask of the moment.
pub struct Opening<'a> {
    pub at: [i32; 3],
    pub dimension: &'a str,
    /// The biome of a place, as the game takes it there; none, not known.
    pub biome: &'a dyn Fn([i32; 3]) -> Option<String>,
    /// A player opens it (a chest, a cart, a brushed block); not a pot.
    pub opener: bool,
    /// What it is opened with: a brush.
    pub tool: Option<&'a str>,
    /// Made for a trade: what functions add to the price is counted (`ADDITIONAL_COST_COMPONENT_ALLOWED`); who it is for
    /// is the trader, not known.
    pub trade: bool,
}

/// Why there is no table to draw from.
#[derive(Clone, Debug, PartialEq)]
pub enum Lack {
    Missing,
    Broken(String),
}

// ---------- what the files say ----------

/// A number as tables and trades give it (`ContextIntProvider`): drawn when it is needed.
#[derive(Clone, Debug, PartialEq)]
pub enum Int {
    Is(i32),
    Uniform(Box<Int>, Box<Int>),
    Binomial(Box<Int>, Box<Float>),
    Sum(Vec<Int>),
    Ref(String),
    Odd, // of a kind not drawn here
}

impl Int {
    /// The least it may be, where that is plain: one number, or the least of a span.
    pub fn least(&self) -> Option<i32> {
        match self {
            Int::Is(v) => Some(*v),
            Int::Uniform(min, _) => min.least(),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Float {
    Is(f32),
    Uniform(Box<Float>, Box<Float>),
    Ref(String),
    Odd,
}

#[derive(Clone, Debug, PartialEq)]
enum Cond {
    Not(Box<Cond>),
    Any(Vec<Cond>),
    All(Vec<Cond>),
    Chance(Float),
    Below(f32),     // random_chance_with_enchanted_bonus: nobody attacks a container
    Bonus(Vec<f32>), // table_bonus: by the level of the tool's enchantment
    Is(bool),       // what a container has no part in: a player's kill (no), an explosion (survived)
    Tool(Filter),
    Entity { this: bool, any: bool }, // entity_properties, entity_scores: of who opens it (`this`), or of none
    Place(Place),
    World,
    Ints(Int, Range<Int>),       // int_value_check: a number drawn and held against the test
    Floats(Float, Range<Float>), // float_value_check
    Ref(String),
    Mod(String),
    Odd,
}

/// The test of a value check (`IntRangePredicate`, `FloatRangePredicate`): one number to be, or bounds.
#[derive(Clone, Debug, PartialEq)]
enum Range<N> {
    Is(N),
    Within(Option<N>, Option<N>),
}

/// What a `location_check` asks of the place.
#[derive(Clone, Debug, Default, PartialEq)]
struct Place {
    offset: [i32; 3],
    dimension: Option<String>,
    biomes: Option<Arc<Vec<String>>>,
    other: bool, // buildings, light, blocks, the place itself: not known here
}

/// What an item predicate asks of a thing.
#[derive(Clone, Debug, Default, PartialEq)]
struct Filter {
    items: Option<Arc<Vec<String>>>,
    count: (Option<i32>, Option<i32>),
    map: bool,                         // that a map leads somewhere
    dyed: bool,                        // that it is dyed
    enchants: Vec<(bool, Vec<Wants>)>, // its enchantments (`minecraft:enchantments`), or a book's (`stored_enchantments`)
    other: bool,                       // what else: not known here
}

/// One `EnchantmentPredicate`: one of these enchantments, or any, at these levels.
#[derive(Clone, Debug, Default, PartialEq)]
struct Wants {
    of: Option<Arc<Vec<String>>>,
    levels: (Option<i32>, Option<i32>),
}

/// An item function and its condition: read from a table, or for a trade (`Tables::modifier`).
#[derive(Clone, Debug, PartialEq)]
pub struct Fun {
    when: Option<Cond>,
    does: Does,
}

#[derive(Clone, Debug, PartialEq)]
enum Does {
    Count(Int, bool),
    Damage(Float, bool),
    Randomly(Option<Arc<Vec<String>>>, bool, bool), // options, only_compatible, a trade's price added
    Levels(Int, Option<Arc<Vec<String>>>, bool),
    Enchantments(Vec<(String, Int)>, bool),
    Item(String),
    Name(Option<String>, bool), // the words or their key; as the thing's own name, not one given
    Potion(String),
    RandomPotion(Option<Arc<Vec<String>>>),
    Stew(Vec<Int>),
    Instrument(Arc<Vec<String>>),
    Ominous(Int),
    Dyes(Int),
    Limit(Option<Int>, Option<Int>),
    Map,
    Filtered(Filter, Option<Box<Fun>>, Option<Box<Fun>>),
    Discard,
    All(Vec<Fun>),
    Ref(String),
    Tool,   // apply_bonus: draws only with a tool
    Plain,  // only how it looks, or of what a container has no part in
    Opener, // from who opens it
    Mod(String),
    Odd,
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    when: Option<Cond>,
    modifier: Option<Fun>,
    weight: i32,
    quality: i32,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Item(String),
    Tag(Arc<Vec<String>>, bool),
    Tables(Vec<Tab>, bool),
    Empty,
    Dynamic, // what breaking a block gives: nothing in a container
    Slots,
    Alternatives(Vec<Entry>),
    Sequence(Vec<Entry>),
    Group(Vec<Entry>),
    Mod(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Tab {
    Id(String),
    Inline(Arc<Table>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pools: Vec<Pool>,
    modifier: Option<Fun>,
    luck: bool,
    old: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Pool {
    entries: Vec<Entry>,
    when: Option<Cond>,
    modifier: Option<Fun>,
    rolls: Int,
    bonus: Float,
}

const AIR: &str = "minecraft:air";
const ENCHANTED_BOOK: &str = "minecraft:enchanted_book";
/// No more rolls, things and references followed for one container: files may ask for endless ones.
const WORK: usize = 100_000;
const DEEP: usize = 64;
/// How much wear a mod's thing is told to bear: its share is what the table gives.
pub const WEAR: i64 = 1000;

/// The tables, predicates, item modifiers, numbers and enchantments of the packs, each read once.
pub struct Tables {
    data: Box<dyn Data>,
    tables: Mutex<HashMap<String, Result<Arc<Table>, Lack>>>,
    conds: Cache<Cond>,
    funs: Cache<Fun>,
    ints: Cache<Int>,
    floats: Cache<Float>,
    enchants: Cache<Enchant>,
    registry: OnceLock<Vec<String>>, // all enchantments, in the registry's order
}

/// Read once; the lock is not held while a file is read, which may read others.
type Cache<T> = Mutex<HashMap<String, Option<Arc<T>>>>;

fn cached<T>(cache: &Cache<T>, id: &str, make: impl FnOnce() -> Option<T>) -> Option<Arc<T>> {
    if let Some(v) = cache.lock().ok().and_then(|c| c.get(id).cloned()) {
        return v;
    }
    let v = make().map(Arc::new);
    if let Ok(mut c) = cache.lock() {
        c.insert(id.to_string(), v.clone());
    }
    v
}

impl Tables {
    pub fn new(data: Box<dyn Data>) -> Tables {
        Tables {
            data,
            tables: Mutex::default(),
            conds: Mutex::default(),
            funs: Mutex::default(),
            ints: Mutex::default(),
            floats: Mutex::default(),
            enchants: Mutex::default(),
            registry: OnceLock::new(),
        }
    }

    /// All enchantments as the game's registry has them: by path, then namespace (`Identifier.compareTo`), so that
    /// `test:able` comes before `minecraft:aqua_affinity`, and `minecraft:mending` before `test:mending`.
    fn registry(&self) -> &[String] {
        self.registry.get_or_init(|| {
            let mut all = self.data.all("enchantment");
            all.sort_by(|a, b| {
                let by_path = |id: &str| id.split_once(':').map(|(ns, path)| (path.to_string(), ns.to_string()));
                by_path(a).cmp(&by_path(b))
            });
            all.dedup();
            all
        })
    }

    pub fn table(&self, id: &str) -> Result<Arc<Table>, Lack> {
        if let Some(t) = self.tables.lock().ok().and_then(|t| t.get(id).cloned()) {
            return t;
        }
        let t = match self.data.json("loot_table", id) {
            None => Err(Lack::Missing),
            Some(v) => Reader::new(self).table(&v).map(Arc::new).map_err(Lack::Broken),
        };
        if let Ok(mut all) = self.tables.lock() {
            all.insert(id.to_string(), t.clone());
        }
        t
    }

    fn cond(&self, id: &str) -> Option<Arc<Cond>> {
        cached(&self.conds, id, || Reader::new(self).cond(&self.data.json("predicate", id)?).ok())
    }

    fn fun(&self, id: &str) -> Option<Arc<Fun>> {
        cached(&self.funs, id, || Reader::new(self).fun(&self.data.json("item_modifier", id)?).ok())
    }

    fn int(&self, id: &str) -> Option<Arc<Int>> {
        cached(&self.ints, id, || Reader::new(self).int(&self.data.json("context_int_provider", id)?).ok())
    }

    fn float(&self, id: &str) -> Option<Arc<Float>> {
        cached(&self.floats, id, || Reader::new(self).float(&self.data.json("context_float_provider", id)?).ok())
    }

    /// An enchantment the game has loaded: its file read as the game reads it.
    fn enchant(&self, id: &str) -> Option<Arc<Enchant>> {
        cached(&self.enchants, id, || {
            let v = self.data.json("enchantment", id)?;
            let int = |k: &str| v.get(k).and_then(Value::as_number).map(java_int);
            let cost = |k: &str| Some((v.get(k)?.get("base").and_then(Value::as_number).map(java_int)?, v[k].get("per_level_above_first").and_then(Value::as_number).map(java_int)?));
            let r = Reader::new(self);
            Some(Enchant {
                id: id.to_string(),
                most: int("max_level").filter(|l| (1..=255).contains(l))?,
                weight: int("weight").filter(|w| (1..=1024).contains(w))?,
                min: cost("min_cost")?,
                max: cost("max_cost")?,
                supported: r.set("item", v.get("supported_items")?).ok()?.to_vec(),
                primary: match v.get("primary_items") {
                    Some(p) => Some(r.set("item", p).ok()?.to_vec()),
                    None => None,
                },
                against: v.get("exclusive_set").map_or(Ok(Arc::default()), |e| r.set("enchantment", e)).ok()?.to_vec(),
            })
        })
    }

    /// The packs' files.
    pub fn data(&self) -> &dyn Data {
        &*self.data
    }

    /// A number as a file has it; Err, why the game would not read it.
    pub fn number(&self, v: &Value) -> Result<Int, String> {
        Reader::new(self).int(v)
    }

    pub fn fraction(&self, v: &Value) -> Result<Float, String> {
        Reader::new(self).float(v)
    }

    /// An item modifier as a file has it: one function, a list, a reference.
    pub fn modifier(&self, v: &Value) -> Result<Fun, String> {
        Reader::new(self).fun(v)
    }

    /// Ids of a kind, as a holder set names them: one, a list, a tag.
    pub fn ids(&self, kind: &str, v: &Value) -> Result<Arc<Vec<String>>, String> {
        Reader::new(self).set(kind, v)
    }

    /// To draw as a trade does: its numbers, and what it gives through its item modifier (`VillagerTrade.getOffer`).
    pub fn trading<'a>(&'a self, r: &'a mut dyn Random, at: &'a Opening<'a>) -> Trading<'a> {
        Trading { roll: Roll { tables: self, r, at, notes: Notes::default(), visited: Vec::new(), work: 0, deep: 0, out: Vec::new() } }
    }

    /// What table `id` gives a container opened `at`, drawn by `r` as the game draws it.
    pub fn draw(&self, id: &str, r: &mut dyn Random, at: &Opening) -> Drawn {
        let mut roll = Roll { tables: self, r, at, notes: Notes::default(), visited: Vec::new(), work: 0, deep: 0, out: Vec::new() };
        match self.table(id) {
            Ok(t) => roll.table(id, &t, &[]),
            Err(Lack::Missing) => {
                roll.notes.missing.insert(id.to_string());
            }
            Err(Lack::Broken(_)) => {
                roll.notes.broken.insert(id.to_string());
            }
        }
        Drawn { items: roll.out, notes: roll.notes }
    }

    /// The things table `id` may give, each once, as its files name them: told where what it gives is not known.
    pub fn could(&self, id: &str) -> Vec<String> {
        fn table(t: &Tables, id: &str, out: &mut Vec<String>, read: &mut Vec<String>) {
            if read.len() < DEEP && !read.iter().any(|r| r == id) {
                read.push(id.to_string());
                if let Ok(tab) = t.table(id) {
                    pools(t, &tab, out, read);
                }
            }
        }
        fn pools(t: &Tables, tab: &Table, out: &mut Vec<String>, read: &mut Vec<String>) {
            for p in &tab.pools {
                entries(t, &p.entries, out, read);
            }
        }
        fn entries(t: &Tables, all: &[Entry], out: &mut Vec<String>, read: &mut Vec<String>) {
            for e in all {
                match &e.kind {
                    Kind::Item(i) => out.push(i.clone()),
                    Kind::Tag(items, _) => out.extend(items.iter().cloned()),
                    Kind::Tables(tabs, _) => {
                        for tab in tabs {
                            match tab {
                                Tab::Id(id) => table(t, id, out, read),
                                Tab::Inline(inner) => pools(t, inner, out, read),
                            }
                        }
                    }
                    Kind::Alternatives(all) | Kind::Sequence(all) | Kind::Group(all) => entries(t, all, out, read),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        table(self, id, &mut out, &mut Vec::new());
        let mut once = std::collections::HashSet::new();
        out.retain(|i| i != AIR && once.insert(i.clone()));
        out
    }
}

impl Fun {
    /// How it enchants: 2, one enchantment of a list (`enchant_randomly`); 1, as at a table; 0, not, as far as it says.
    pub fn enchanting(&self) -> u8 {
        match &self.does {
            Does::Randomly(..) => 2,
            Does::Levels(..) => 1,
            Does::All(all) => all.iter().map(Fun::enchanting).max().unwrap_or(0),
            Does::Filtered(_, pass, fail) => pass.iter().chain(fail).map(|f| f.enchanting()).max().unwrap_or(0),
            _ => 0,
        }
    }
}

/// Draws for a trade, by the same code as for a container.
pub struct Trading<'a> {
    roll: Roll<'a>,
}

impl Trading<'_> {
    /// `getInt`.
    pub fn int(&mut self, n: &Int) -> i32 {
        self.roll.int(n)
    }

    /// `getFloat`.
    pub fn float(&mut self, f: &Float) -> f32 {
        self.roll.float(f)
    }

    /// What `f` makes of a thing, and what it adds to the price; none: nothing is left (`ItemStack.isEmpty`).
    pub fn modify(&mut self, f: &Fun, s: Stack) -> (Option<Stack>, i32) {
        let m = self.roll.apply(f, Made { s, map: false, cost: 0 });
        if m.map {
            self.roll.notes.map = true;
        }
        if m.empty() { (None, 0) } else { (Some(m.s), m.cost) }
    }

    /// What may make the game's differ.
    pub fn notes(&self) -> &Notes {
        &self.roll.notes
    }
}

/// Reads files as the game does; an error says why the game would not load the file.
struct Reader<'a> {
    tables: &'a Tables,
    luck: bool,
    old: bool,
}

type Read<T> = Result<T, String>;

/// An id as the game reads one: without a namespace, the game's. None: not an id.
pub fn id(s: &str) -> Option<String> {
    let (ns, path) = s.split_once(':').unwrap_or(("", s));
    let ns = if ns.is_empty() { "minecraft" } else { ns };
    let ok = |t: &str, slash: bool| t.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.') || (slash && b == b'/'));
    (ok(ns, false) && ok(path, true)).then(|| format!("{ns}:{path}"))
}

/// A whole number as the game reads one from a file (`Number.intValue`).
fn java_int(n: &Number) -> i32 {
    match (n.as_i64(), n.as_u64()) {
        (Some(i), _) => i as i32,
        (_, Some(u)) => u as i32,
        _ => n.as_f64().map_or(0, |f| f.trunc() as i64 as i32),
    }
}

fn java_float(n: &Number) -> f32 {
    n.as_f64().unwrap_or(0.0) as f32
}

fn field<'v>(v: &'v Value, k: &str) -> Read<&'v Value> {
    v.get(k).ok_or_else(|| format!("no {k}"))
}

fn flag(v: &Value, k: &str, or: bool) -> Read<bool> {
    match v.get(k) {
        None => Ok(or),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("{k} is not true or false")),
    }
}

fn whole(v: &Value, k: &str, or: i32) -> Read<i32> {
    match v.get(k) {
        None => Ok(or),
        Some(Value::Number(n)) => Ok(java_int(n)),
        Some(_) => Err(format!("{k} is not a number")),
    }
}

fn kind(v: &Value) -> Read<String> {
    v.get("type").and_then(Value::as_str).and_then(id).ok_or_else(|| "no type".to_string())
}

/// The game's kinds of things not followed here: known, so the table loads.
const OTHER_INTS: [&str; 19] = [
    "abs", "avg", "conditional", "sub", "environment_attribute", "from_float", "max", "min", "floor_mod", "floor_div", "mod", "div", "negate",
    "number_dispatcher", "pow", "mul", "score", "storage", "weighted_list",
];
const OTHER_FLOATS: [&str; 26] = [
    "abs", "avg", "ceil", "conditional", "cos", "sub", "enchantment_level", "environment_attribute", "floor", "from_int", "length", "max", "min",
    "mod", "negate", "number_dispatcher", "pow", "mul", "div", "round", "sin", "sqrt", "storage", "add", "truncate", "weighted_list",
];
/// Functions that change only how a thing looks, or ask what a container has no part in (a tool, an explosion, a killer,
/// a broken block): nothing drawn, nothing to tell.
const PLAIN: [&str; 19] = [
    "set_custom_data", "set_components", "set_lore", "set_custom_model_data", "toggle_tooltips", "set_book_cover", "set_written_book_pages",
    "set_writable_book_pages", "set_fireworks", "set_firework_explosion", "set_banner_pattern", "set_loot_table", "modify_contents",
    "explosion_decay", "enchanted_count_increase", "copy_name", "copy_custom_data", "copy_state", "copy_components",
];

impl<'a> Reader<'a> {
    fn new(tables: &'a Tables) -> Reader<'a> {
        Reader { tables, luck: false, old: false }
    }

    /// The game's kind of a thing; a mod's is told by its namespace.
    fn game(t: &str) -> Option<&str> {
        t.strip_prefix("minecraft:")
    }

    fn table(&mut self, v: &Value) -> Read<Table> {
        if !v.is_object() {
            return Err("not a table".into());
        }
        self.old |= v.get("functions").is_some();
        let pools = match v.get("pools") {
            None => Vec::new(),
            Some(p) => p.as_array().ok_or("pools is not a list")?.iter().map(|p| self.pool(p)).collect::<Read<_>>()?,
        };
        let modifier = v.get("modifier").map(|m| self.fun(m)).transpose()?;
        if let Some(s) = v.get("random_sequence") {
            s.as_str().and_then(id).ok_or("random_sequence is not an id")?;
        }
        Ok(Table { pools, modifier, luck: self.luck, old: self.old })
    }

    fn pool(&mut self, v: &Value) -> Read<Pool> {
        self.old |= v.get("functions").is_some() || v.get("conditions").is_some();
        let entries = field(v, "entries")?.as_array().ok_or("entries is not a list")?.iter().map(|e| self.entry(e)).collect::<Read<_>>()?;
        let when = v.get("condition").map(|c| self.cond(c)).transpose()?;
        let modifier = v.get("modifier").map(|m| self.fun(m)).transpose()?;
        let rolls = self.int(field(v, "rolls")?)?;
        let bonus = v.get("bonus_rolls").map(|b| self.float(b)).transpose()?.unwrap_or(Float::Is(0.0));
        self.luck |= bonus != Float::Is(0.0);
        Ok(Pool { entries, when, modifier, rolls, bonus })
    }

    fn entry(&mut self, v: &Value) -> Read<Entry> {
        let t = kind(v)?;
        self.old |= v.get("functions").is_some() || v.get("conditions").is_some();
        let when = v.get("condition").map(|c| self.cond(c)).transpose()?;
        let modifier = v.get("modifier").map(|m| self.fun(m)).transpose()?;
        let (weight, quality) = (whole(v, "weight", 1)?, whole(v, "quality", 0)?);
        let children = |r: &mut Reader| -> Read<Vec<Entry>> {
            match v.get("children") {
                None => Ok(Vec::new()),
                Some(c) => c.as_array().ok_or("children is not a list")?.iter().map(|e| r.entry(e)).collect(),
            }
        };
        let kind = match Reader::game(&t) {
            Some("item") => Kind::Item(field(v, "name")?.as_str().and_then(id).ok_or("name is not an id")?),
            Some("tag") => Kind::Tag(self.set("item", field(v, "items")?)?, flag(v, "expand", false)?),
            Some("loot_table") => Kind::Tables(self.tabs(field(v, "value")?)?, flag(v, "expand", false)?),
            Some("empty") => Kind::Empty,
            Some("dynamic") => {
                field(v, "name")?;
                Kind::Dynamic
            }
            Some("slots") => {
                field(v, "slot_source")?;
                Kind::Slots
            }
            Some("alternatives") => Kind::Alternatives(children(self)?),
            Some("sequence") => Kind::Sequence(children(self)?),
            Some("group") => Kind::Group(children(self)?),
            Some(_) => return Err(format!("no entry of type {t}")),
            None => Kind::Mod(t.split(':').next().unwrap_or("").to_string()),
        };
        self.luck |= quality != 0 && matches!(kind, Kind::Item(_) | Kind::Tag(..) | Kind::Tables(..) | Kind::Empty | Kind::Dynamic | Kind::Slots | Kind::Mod(_));
        Ok(Entry { when, modifier, weight, quality, kind })
    }

    fn tabs(&mut self, v: &Value) -> Read<Vec<Tab>> {
        match v {
            Value::String(s) => match s.strip_prefix('#') {
                Some(t) => Ok(self.tag("loot_table", t)?.iter().map(|t| Tab::Id(t.clone())).collect()),
                None => Ok(vec![Tab::Id(id(s).ok_or("value is not an id")?)]),
            },
            Value::Object(_) => Ok(vec![Tab::Inline(Arc::new(self.table(v)?))]),
            Value::Array(a) => {
                let mut out = Vec::new();
                for t in a {
                    match t {
                        Value::String(s) if !s.starts_with('#') => out.push(Tab::Id(id(s).ok_or("value is not an id")?)),
                        Value::Object(_) => out.push(Tab::Inline(Arc::new(self.table(t)?))),
                        _ => return Err("value is not a table".into()),
                    }
                }
                Ok(out)
            }
            _ => Err("value is not a table".into()),
        }
    }

    /// A tag's ids: a tag no pack has, the game does not read the file (`Missing tag`).
    fn tag(&self, kind: &str, t: &str) -> Read<Arc<Vec<String>>> {
        let t = id(t).ok_or("not a tag")?;
        self.tables.data.tag(kind, &t).ok_or_else(|| format!("no tag #{t}"))
    }

    /// Ids of a kind, as a holder set names them: one, a list, or a tag (`#`).
    fn set(&self, kind: &str, v: &Value) -> Read<Arc<Vec<String>>> {
        match v {
            Value::String(s) => match s.strip_prefix('#') {
                Some(t) => self.tag(kind, t),
                None => Ok(Arc::new(vec![id(s).ok_or("not an id")?])),
            },
            Value::Array(a) => a.iter().map(|s| s.as_str().filter(|s| !s.starts_with('#')).and_then(id).ok_or_else(|| "not an id".to_string())).collect::<Read<_>>().map(Arc::new),
            _ => Err("not ids".into()),
        }
    }

    fn int(&mut self, v: &Value) -> Read<Int> {
        match v {
            Value::Number(n) => Ok(Int::Is(java_int(n))),
            Value::String(s) => Ok(Int::Ref(id(s).ok_or("not a number")?)),
            Value::Object(_) => {
                let t = kind(v)?;
                Ok(match Reader::game(&t) {
                    Some("constant") => Int::Is(field(v, "value")?.as_number().map(java_int).ok_or("value is not a number")?),
                    Some("uniform") => Int::Uniform(Box::new(self.int(field(v, "min")?)?), Box::new(self.int(field(v, "max")?)?)),
                    Some("binomial") => Int::Binomial(Box::new(self.int(field(v, "n")?)?), Box::new(self.float(field(v, "p")?)?)),
                    Some("add") => Int::Sum(self.ints(field(v, "inputs")?)?),
                    Some(o) if OTHER_INTS.contains(&o) => Int::Odd,
                    _ => return Err(format!("no number of type {t}")),
                })
            }
            _ => Err("not a number".into()),
        }
    }

    /// Numbers as a holder set names them (`Sum.inputs`): a list, one, or a tag's.
    fn ints(&mut self, v: &Value) -> Read<Vec<Int>> {
        match v {
            Value::String(s) if s.starts_with('#') => Ok(self.tag("context_int_provider", &s[1..])?.iter().map(|i| Int::Ref(i.clone())).collect()),
            Value::Array(a) => a.iter().map(|n| self.int(n)).collect(),
            _ => Ok(vec![self.int(v)?]),
        }
    }

    fn float(&mut self, v: &Value) -> Read<Float> {
        match v {
            Value::Number(n) => Ok(Float::Is(java_float(n))),
            Value::String(s) => Ok(Float::Ref(id(s).ok_or("not a number")?)),
            Value::Object(_) => {
                let t = kind(v)?;
                Ok(match Reader::game(&t) {
                    Some("constant") => Float::Is(field(v, "value")?.as_number().map(java_float).ok_or("value is not a number")?),
                    Some("uniform") => Float::Uniform(Box::new(self.float(field(v, "min")?)?), Box::new(self.float(field(v, "max")?)?)),
                    Some(o) if OTHER_FLOATS.contains(&o) => Float::Odd,
                    _ => return Err(format!("no number of type {t}")),
                })
            }
            _ => Err("not a number".into()),
        }
    }

    /// Several conditions, as a holder set names them.
    fn conds(&mut self, v: &Value) -> Read<Vec<Cond>> {
        match v {
            Value::String(s) if s.starts_with('#') => {
                Ok(self.tag("predicate", &s[1..])?.iter().map(|p| Cond::Ref(p.clone())).collect())
            }
            Value::Array(a) => a.iter().map(|c| self.cond(c)).collect(),
            _ => Ok(vec![self.cond(v)?]),
        }
    }

    fn cond(&mut self, v: &Value) -> Read<Cond> {
        if let Value::String(s) = v {
            return Ok(Cond::Ref(id(s).ok_or("not a condition")?));
        }
        self.old |= v.get("conditions").is_some();
        let t = kind(v)?;
        Ok(match Reader::game(&t) {
            Some("inverted") => Cond::Not(Box::new(self.cond(field(v, "term")?)?)),
            Some("any_of") => Cond::Any(self.conds(field(v, "terms")?)?),
            Some("all_of") => Cond::All(self.conds(field(v, "terms")?)?),
            Some("random_chance") => Cond::Chance(self.float(field(v, "chance")?)?),
            Some("random_chance_with_enchanted_bonus") => {
                field(v, "enchanted_chance")?;
                field(v, "enchantment")?;
                let p = field(v, "unenchanted_chance")?.as_number().map(java_float).ok_or("unenchanted_chance is not a number")?;
                if !(0.0..=1.0).contains(&p) {
                    return Err(format!("unenchanted_chance {p} is not from 0 to 1"));
                }
                Cond::Below(p)
            }
            Some("table_bonus") => {
                field(v, "enchantment")?;
                let all: Vec<f32> = field(v, "chances")?.as_array().ok_or("chances is not a list")?.iter().map(|c| c.as_number().map(java_float)).collect::<Option<_>>().ok_or("chances are not numbers")?;
                if all.is_empty() {
                    return Err("no chances".into());
                }
                Cond::Bonus(all)
            }
            Some("killed_by_player" | "damage_source_properties" | "match_block") => Cond::Is(false),
            Some("survives_explosion") => Cond::Is(true),
            Some("match_tool") => Cond::Tool(v.get("predicate").map(|p| self.filter(p)).transpose()?.unwrap_or_default()),
            Some("entity_properties" | "entity_scores") => {
                let who = field(v, "entity")?.as_str().ok_or("entity is not a name")?;
                if !["this", "attacker", "direct_attacker", "attacking_player", "target_entity", "interacting_entity"].contains(&who) {
                    return Err(format!("no entity {who}"));
                }
                Cond::Entity { this: who == "this", any: t == "minecraft:entity_properties" && v.get("predicate").is_none() }
            }
            Some("location_check") => Cond::Place(self.place(v)?),
            Some("weather_check" | "time_check" | "environment_attribute_check") => Cond::World,
            Some("int_value_check") => {
                let value = self.int(field(v, "value")?)?;
                Cond::Ints(value, self.range(field(v, "test")?, Reader::int)?)
            }
            Some("float_value_check") => {
                let value = self.float(field(v, "value")?)?;
                Cond::Floats(value, self.range(field(v, "test")?, Reader::float)?)
            }
            Some("enchantment_active_check") => Cond::Odd,
            Some(_) => return Err(format!("no condition of type {t}")),
            None => Cond::Mod(t.split(':').next().unwrap_or("").to_string()),
        })
    }

    /// A number (a reference, or one written out with its type), or bounds without a type: as the game tries them.
    fn range<N>(&mut self, v: &Value, read: fn(&mut Self, &Value) -> Read<N>) -> Read<Range<N>> {
        match v {
            Value::Object(o) if !o.contains_key("type") => {
                let min = o.get("min").map(|m| read(self, m)).transpose()?;
                Ok(Range::Within(min, o.get("max").map(|m| read(self, m)).transpose()?))
            }
            _ => Ok(Range::Is(read(self, v)?)),
        }
    }

    fn place(&mut self, v: &Value) -> Read<Place> {
        let mut p = Place { offset: [whole(v, "offsetX", 0)?, whole(v, "offsetY", 0)?, whole(v, "offsetZ", 0)?], ..Default::default() };
        let Some(l) = v.get("predicate") else { return Ok(p) };
        let l = l.as_object().ok_or("predicate is not a place")?;
        for (k, x) in l {
            match k.as_str() {
                "biomes" => p.biomes = Some(self.set("worldgen/biome", x)?),
                "dimension" => p.dimension = Some(x.as_str().and_then(id).ok_or("dimension is not an id")?),
                "position" | "structures" | "smokey" | "light" | "block" | "fluid" | "can_see_sky" => p.other = true,
                _ => {}
            }
        }
        Ok(p)
    }

    fn filter(&mut self, v: &Value) -> Read<Filter> {
        let mut f = Filter::default();
        let v = v.as_object().ok_or("not an item predicate")?;
        if let Some(i) = v.get("items") {
            f.items = Some(self.set("item", i)?);
        }
        match v.get("count") {
            None => {}
            Some(Value::Number(n)) => f.count = (Some(java_int(n)), Some(java_int(n))),
            Some(c) => f.count = (c.get("min").and_then(Value::as_number).map(java_int), c.get("max").and_then(Value::as_number).map(java_int)),
        }
        if let Some(p) = v.get("predicates") {
            for (k, x) in p.as_object().ok_or("predicates is not a map")? {
                match id(k).as_deref() {
                    // A part named with nothing more asked of it: that the thing has it (`DataComponentPredicate.AnyValueType`).
                    Some("minecraft:map_id") => f.map = true,
                    Some("minecraft:dyed_color") => f.dyed = true,
                    Some(e @ ("minecraft:enchantments" | "minecraft:stored_enchantments")) => {
                        let all = x.as_array().ok_or("enchantments is not a list")?.iter().map(|w| self.wants(w)).collect::<Read<_>>()?;
                        f.enchants.push((e == "minecraft:stored_enchantments", all));
                    }
                    _ => f.other = true,
                }
            }
        }
        f.other |= v.get("components").is_some_and(|c| c.as_object().is_none_or(|c| !c.is_empty()));
        Ok(f)
    }

    /// `EnchantmentPredicate`: `enchantments` (a holder set), `levels` (a number or bounds).
    fn wants(&mut self, v: &Value) -> Read<Wants> {
        let v = v.as_object().ok_or("not an enchantment predicate")?;
        let of = v.get("enchantments").map(|e| self.set("enchantment", e)).transpose()?;
        let bound = |k: &str, l: &Value| -> Read<Option<i32>> { l.get(k).map(|n| n.as_number().map(java_int).ok_or_else(|| format!("{k} is not a number"))).transpose() };
        let levels = match v.get("levels") {
            None => (None, None),
            Some(Value::Number(n)) => (Some(java_int(n)), Some(java_int(n))),
            Some(l) => (bound("min", l)?, bound("max", l)?),
        };
        Ok(Wants { of, levels })
    }

    /// A list of functions, or one, or a reference to an item modifier file.
    fn fun(&mut self, v: &Value) -> Read<Fun> {
        let all = |r: &mut Reader, a: &[Value]| -> Read<Fun> { Ok(Fun { when: None, does: Does::All(a.iter().map(|f| r.typed(f)).collect::<Read<_>>()?) }) };
        match v {
            Value::String(s) => match s.strip_prefix('#') {
                Some(t) => {
                    let ids = self.tag("item_modifier", t)?;
                    Ok(Fun { when: None, does: Does::All(ids.iter().map(|i| Fun { when: None, does: Does::Ref(i.clone()) }).collect()) })
                }
                None => Ok(Fun { when: None, does: Does::Ref(id(s).ok_or("not a function")?) }),
            },
            Value::Array(a) => all(self, a),
            _ => self.typed(v),
        }
    }

    /// One function: written out, or a reference.
    fn typed(&mut self, v: &Value) -> Read<Fun> {
        if let Value::String(s) = v {
            return Ok(Fun { when: None, does: Does::Ref(id(s).ok_or("not a function")?) });
        }
        self.old |= v.get("conditions").is_some();
        let t = kind(v)?;
        let when = v.get("condition").map(|c| self.cond(c)).transpose()?;
        let options = |r: &mut Reader, kind: &str| v.get("options").map(|o| r.set(kind, o)).transpose();
        let does = match Reader::game(&t) {
            Some("set_count") => Does::Count(self.int(field(v, "count")?)?, flag(v, "add", false)?),
            Some("set_damage") => Does::Damage(self.float(field(v, "damage")?)?, flag(v, "add", false)?),
            Some("enchant_randomly") => Does::Randomly(options(self, "enchantment")?, flag(v, "only_compatible", true)?, flag(v, "include_additional_cost_component", false)?),
            Some("enchant_with_levels") => Does::Levels(self.int(field(v, "levels")?)?, options(self, "enchantment")?, flag(v, "include_additional_cost_component", false)?),
            Some("set_enchantments") => {
                let mut all = Vec::new();
                for (k, n) in v.get("enchantments").and_then(Value::as_object).into_iter().flatten() {
                    all.push((id(k).ok_or("not an enchantment")?, self.int(n)?));
                }
                Does::Enchantments(all, flag(v, "add", false)?)
            }
            Some("set_item") => Does::Item(field(v, "item")?.as_str().and_then(id).ok_or("item is not an id")?),
            Some("set_name") => Does::Name(v.get("name").and_then(words), v.get("target").and_then(Value::as_str) == Some("item_name")),
            Some("set_potion") => Does::Potion(field(v, "id")?.as_str().and_then(id).ok_or("id is not an id")?),
            Some("set_random_potion") => Does::RandomPotion(options(self, "potion")?),
            Some("set_stew_effect") => {
                let mut all = Vec::new();
                for e in v.get("effects").and_then(Value::as_array).into_iter().flatten() {
                    field(e, "type")?;
                    all.push(self.int(field(e, "duration")?)?);
                }
                Does::Stew(all)
            }
            Some("set_instrument") => Does::Instrument(self.set("instrument", field(v, "options")?)?),
            Some("set_ominous_bottle_amplifier") => Does::Ominous(self.int(field(v, "amplifier")?)?),
            Some("set_random_dyes") => Does::Dyes(self.int(field(v, "number_of_dyes")?)?),
            Some("limit_count") => {
                let l = field(v, "limit")?;
                Does::Limit(l.get("min").map(|n| self.int(n)).transpose()?, l.get("max").map(|n| self.int(n)).transpose()?)
            }
            Some("exploration_map") => {
                field(v, "destination")?;
                Does::Map
            }
            Some("filtered") => {
                let f = self.filter(field(v, "item_filter")?)?;
                let pass = v.get("on_pass").map(|f| self.fun(f)).transpose()?.map(Box::new);
                let fail = v.get("on_fail").map(|f| self.fun(f)).transpose()?.map(Box::new);
                Does::Filtered(f, pass, fail)
            }
            Some("discard") => Does::Discard,
            Some("sequence") => match field(v, "functions")? {
                Value::Array(a) => Does::All(a.iter().map(|f| self.typed(f)).collect::<Read<_>>()?),
                f => self.fun(f)?.does,
            },
            Some("apply_bonus") => Does::Tool,
            Some("fill_player_head") => Does::Opener,
            Some("set_attributes" | "set_contents" | "furnace_smelt") => Does::Odd,
            Some(p) if PLAIN.contains(&p) => Does::Plain,
            Some(_) => return Err(format!("no function of type {t}")),
            None => Does::Mod(t.split(':').next().unwrap_or("").to_string()),
        };
        Ok(Fun { when, does })
    }
}

/// The words of a text, or their key in language files.
fn words(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Array(a) => a.first().and_then(words),
        _ => v.get("text").or_else(|| v.get("translate")).and_then(Value::as_str).map(str::to_string),
    }
}

// ---------- drawing ----------

/// A thing on its way out, whether a map was drawn to somewhere, and what it adds to a trade's price
/// (`ADDITIONAL_TRADE_COST`).
#[derive(Clone, Debug)]
struct Made {
    s: Stack,
    map: bool,
    cost: i32,
}

impl Made {
    fn of(id: &str) -> Made {
        Made { s: Stack { id: id.to_string(), n: 1, durability: durability(id), ..Default::default() }, map: false, cost: 0 }
    }

    fn empty(&self) -> bool {
        self.s.id == AIR || self.s.n <= 0
    }

    /// `ItemStack.getCount`.
    fn count(&self) -> i32 {
        if self.empty() { 0 } else { self.s.n as i32 }
    }
}

fn durability(id: &str) -> Option<i64> {
    crate::world::stack::durability(id)
}

fn vanilla(id: &str) -> bool {
    id.starts_with("minecraft:")
}

/// A pool's choice: an entry that came out of expanding, with the functions of the entries it is in.
struct Leaf<'t> {
    weight: i32,
    kind: &'t Kind,
    one: Option<usize>, // of an expanded tag or list of tables
    mods: Vec<&'t Fun>,
}

struct Roll<'a> {
    tables: &'a Tables,
    r: &'a mut dyn Random,
    at: &'a Opening<'a>,
    notes: Notes,
    visited: Vec<usize>,
    work: usize,
    deep: usize,
    out: Vec<Stack>,
}

impl Roll<'_> {
    /// No endless work: false, stop.
    fn busy(&mut self) -> bool {
        self.work += 1;
        if self.work > WORK {
            self.notes.odd = true;
            return false;
        }
        true
    }

    /// `LootTable.getRandomItemsRaw`: each pool in turn, what it gives through the table's function and then `outer`.
    fn table(&mut self, id: &str, t: &Table, outer: &[&Fun]) {
        let key = t as *const Table as usize;
        if self.visited.contains(&key) || self.deep > DEEP {
            return;
        }
        self.visited.push(key);
        if !id.is_empty() {
            self.notes.tables.insert(id.to_string());
        }
        self.notes.luck |= t.luck;
        if t.old && !id.is_empty() {
            self.notes.old.insert(id.to_string());
        }
        let mut chain: Vec<&Fun> = Vec::with_capacity(outer.len() + 1);
        chain.extend(t.modifier.as_ref());
        chain.extend_from_slice(outer);
        for p in &t.pools {
            self.pool(p, &chain);
        }
        self.visited.retain(|k| *k != key);
    }

    /// `LootPool.addRandomItems`: its rolls, each one entry by weight.
    fn pool(&mut self, p: &Pool, outer: &[&Fun]) {
        if p.when.as_ref().is_some_and(|c| !self.test(c)) {
            return;
        }
        let mut chain: Vec<&Fun> = Vec::with_capacity(outer.len() + 1);
        chain.extend(p.modifier.as_ref());
        chain.extend_from_slice(outer);
        let rolls = self.int(&p.rolls);
        // Luck is none here, yet the bonus is drawn as the game draws it.
        let bonus = self.float(&p.bonus);
        let rolls = rolls.wrapping_add((bonus * 0.0).floor() as i32);
        for _ in 0..rolls.max(0) {
            if !self.busy() {
                return;
            }
            self.one(p, &chain);
        }
    }

    /// `LootPool.addRandomItem`.
    fn one(&mut self, p: &Pool, chain: &[&Fun]) {
        let mut leaves: Vec<Leaf> = Vec::new();
        for e in &p.entries {
            self.expand(e, &[], &mut leaves);
        }
        leaves.retain(|l| l.weight > 0);
        let total = leaves.iter().fold(0i32, |t, l| t.wrapping_add(l.weight));
        if total == 0 || leaves.is_empty() {
            return;
        }
        let at = if leaves.len() == 1 {
            0
        } else if total < 0 {
            // The game fails here: nothing more is known.
            self.notes.odd = true;
            return;
        } else {
            let mut at = self.r.int(total);
            let Some(n) = leaves.iter().position(|l| {
                at -= l.weight;
                at < 0
            }) else { return };
            n
        };
        let leaf = leaves.swap_remove(at);
        let mut all = leaf.mods;
        all.extend_from_slice(chain);
        self.make(leaf.kind, leaf.one, &all);
    }

    /// `LootPoolEntryContainer.expand`: whether it may give; what it may give goes to `out`, with its functions inner first.
    fn expand<'t>(&mut self, e: &'t Entry, outer: &[&'t Fun], out: &mut Vec<Leaf<'t>>) -> bool {
        if e.when.as_ref().is_some_and(|c| !self.test(c)) {
            return false;
        }
        let mut mods: Vec<&Fun> = Vec::with_capacity(outer.len() + 1);
        mods.extend(e.modifier.as_ref());
        mods.extend_from_slice(outer);
        // `UniformContainerBase.getWeight`, with no luck.
        let weight = ((e.weight as f32 + e.quality as f32 * 0.0).floor() as i32).max(0);
        match &e.kind {
            Kind::Alternatives(c) => c.iter().any(|c| self.expand(c, &mods, out)),
            Kind::Sequence(c) => c.iter().all(|c| self.expand(c, &mods, out)),
            Kind::Group(c) => {
                for c in c {
                    self.expand(c, &mods, out);
                }
                true
            }
            Kind::Tag(items, true) => {
                out.extend((0..items.len()).map(|i| Leaf { weight, kind: &e.kind, one: Some(i), mods: mods.clone() }));
                true
            }
            Kind::Tables(t, true) => {
                out.extend((0..t.len()).map(|i| Leaf { weight, kind: &e.kind, one: Some(i), mods: mods.clone() }));
                true
            }
            kind => {
                out.push(Leaf { weight, kind, one: None, mods });
                true
            }
        }
    }

    /// What an entry gives, through `chain`.
    fn make(&mut self, kind: &Kind, one: Option<usize>, chain: &[&Fun]) {
        match kind {
            Kind::Item(id) => self.give(Made::of(id), chain),
            Kind::Tag(items, _) => match one {
                Some(i) => self.give(Made::of(&items[i]), chain),
                None => {
                    for i in items.iter() {
                        if !self.busy() {
                            return;
                        }
                        self.give(Made::of(i), chain);
                    }
                }
            },
            Kind::Tables(all, _) => {
                for (n, t) in all.iter().enumerate() {
                    if one.is_some_and(|o| o != n) {
                        continue;
                    }
                    match t {
                        Tab::Inline(t) => self.nested("", t, chain),
                        Tab::Id(id) => match self.tables.table(id) {
                            Ok(t) => self.nested(id, &t, chain),
                            // The game reads none it lacks: here it is not found.
                            Err(Lack::Missing) => self.notes.odd = true,
                            Err(Lack::Broken(_)) => {
                                self.notes.broken.insert(id.clone());
                            }
                        },
                    }
                }
            }
            Kind::Empty | Kind::Dynamic => {}
            Kind::Slots => self.notes.odd = true,
            Kind::Mod(ns) => {
                self.notes.mods.insert(ns.clone());
            }
            Kind::Alternatives(_) | Kind::Sequence(_) | Kind::Group(_) => {}
        }
    }

    fn nested(&mut self, id: &str, t: &Table, chain: &[&Fun]) {
        self.deep += 1;
        self.table(id, t, chain);
        self.deep -= 1;
    }

    /// A thing through its functions, then out, in whole slots (`LootTable.createStackSplitter`).
    fn give(&mut self, mut m: Made, chain: &[&Fun]) {
        for f in chain {
            m = self.apply(f, m);
        }
        if m.empty() {
            return;
        }
        if m.map {
            self.notes.map = true;
        }
        let most = crate::world::stack::most(&m.s.id).max(1) as i64;
        if m.s.n > most * 64 {
            // More than a big chest holds, from a number gone wild: the game would hand over all of it, to no use.
            m.s.n = most * 64;
            self.notes.odd = true;
        }
        in_slots(m.s, &mut self.out);
    }

    // ---------- numbers ----------

    /// `getInt`: what the game cannot count is 0.
    fn int(&mut self, n: &Int) -> i32 {
        self.int_raw(n).unwrap_or(0)
    }

    /// `getIntUnsafe`: Err where the game's counting fails.
    fn int_raw(&mut self, n: &Int) -> Result<i32, ()> {
        Ok(match n {
            Int::Is(v) => *v,
            Int::Uniform(min, max) => {
                let (min, max) = (self.int_raw(min)?, self.int_raw(max)?);
                match between(&mut *self.r, min, max) {
                    Some(v) => v,
                    None => {
                        self.notes.odd = true;
                        min
                    }
                }
            }
            // Counted as a `long`, then as an `int` again: past one, the game's counting fails.
            Int::Sum(all) => {
                let mut sum = 0i64;
                for n in all {
                    sum += self.int_raw(n)? as i64;
                }
                i32::try_from(sum).map_err(|_| ())?
            }
            Int::Binomial(n, p) => {
                let n = self.int_raw(n)?;
                let p = self.float_raw(p)?;
                if !p.is_finite() {
                    return Err(());
                }
                let mut got = 0;
                for _ in 0..n.max(0) {
                    if !self.busy() {
                        break;
                    }
                    if self.r.float() < p {
                        got += 1;
                    }
                }
                got
            }
            Int::Ref(id) => match self.reference(|t| t.int(id)) {
                Some(n) => {
                    let v = self.int_raw(&n);
                    self.deep -= 1;
                    v?
                }
                None => 1,
            },
            Int::Odd => {
                self.notes.odd = true;
                1
            }
        })
    }

    /// `getFloat`: what is not a number is 0.
    fn float(&mut self, f: &Float) -> f32 {
        self.float_raw(f).ok().filter(|f| f.is_finite()).unwrap_or(0.0)
    }

    fn float_raw(&mut self, f: &Float) -> Result<f32, ()> {
        Ok(match f {
            Float::Is(v) => *v,
            Float::Uniform(min, max) => {
                let (min, max) = (self.float_raw(min)?, self.float_raw(max)?);
                between_f(&mut *self.r, min, max)
            }
            Float::Ref(id) => match self.reference(|t| t.float(id)) {
                Some(f) => {
                    let v = self.float_raw(&f);
                    self.deep -= 1;
                    v?
                }
                None => 1.0,
            },
            Float::Odd => {
                self.notes.odd = true;
                1.0
            }
        })
    }

    /// A file another names: one level deeper while it is followed (the caller comes back up). None: it is not there, or
    /// the references go round.
    fn reference<T>(&mut self, get: impl FnOnce(&Tables) -> Option<Arc<T>>) -> Option<Arc<T>> {
        if self.deep > DEEP || !self.busy() {
            self.notes.odd = true;
            return None;
        }
        let Some(v) = get(self.tables) else {
            self.notes.odd = true;
            return None;
        };
        self.deep += 1;
        Some(v)
    }

    // ---------- conditions ----------

    fn test(&mut self, c: &Cond) -> bool {
        match c {
            Cond::Not(c) => !self.test(c),
            Cond::Any(all) => all.iter().any(|c| self.test(c)),
            Cond::All(all) => all.iter().all(|c| self.test(c)),
            Cond::Chance(p) => {
                let p = self.float(p);
                self.r.float() < p
            }
            Cond::Below(p) => self.r.float() < *p,
            Cond::Bonus(all) => self.r.float() < all[0],
            Cond::Is(b) => *b,
            Cond::Tool(f) => match self.at.tool {
                Some(t) => self.fits(f, &Made::of(t)),
                None => false,
            },
            Cond::Entity { this, any } => {
                if *any {
                    true
                } else if *this && self.at.trade {
                    // The trader: what it is and has is not known here.
                    self.notes.odd = true;
                    true
                } else if !*this || !self.at.opener {
                    false
                } else {
                    self.notes.opener = true;
                    true
                }
            }
            Cond::Place(p) => self.place(p),
            Cond::World => {
                self.notes.world = true;
                true
            }
            // The value is drawn first; bounds as `&&` has them; no bounds, nothing drawn.
            Cond::Ints(_, Range::Within(None, None)) | Cond::Floats(_, Range::Within(None, None)) => true,
            Cond::Ints(value, Range::Is(n)) => {
                let v = self.int(value);
                v == self.int(n)
            }
            Cond::Ints(value, Range::Within(min, max)) => {
                let v = self.int(value);
                min.as_ref().is_none_or(|m| v >= self.int(m)) && max.as_ref().is_none_or(|m| v <= self.int(m))
            }
            Cond::Floats(value, Range::Is(n)) => {
                let v = self.float(value);
                v == self.float(n)
            }
            Cond::Floats(value, Range::Within(min, max)) => {
                let v = self.float(value);
                min.as_ref().is_none_or(|m| v >= self.float(m)) && max.as_ref().is_none_or(|m| v <= self.float(m))
            }
            Cond::Ref(id) => match self.reference(|t| t.cond(id)) {
                Some(c) => {
                    let b = self.test(&c);
                    self.deep -= 1;
                    b
                }
                None => true,
            },
            Cond::Mod(ns) => {
                self.notes.mods.insert(ns.clone());
                true
            }
            Cond::Odd => {
                self.notes.odd = true;
                true
            }
        }
    }

    /// `LocationCheck`: the container's place, moved by the offset.
    fn place(&mut self, p: &Place) -> bool {
        if p.dimension.as_ref().is_some_and(|d| d != self.at.dimension) {
            return false;
        }
        if let Some(biomes) = &p.biomes {
            let at = [0, 1, 2].map(|i| self.at.at[i].wrapping_add(p.offset[i]));
            match (self.at.biome)(at) {
                Some(b) if biomes.contains(&b) => {}
                Some(_) => return false,
                None => {
                    self.notes.biome = true;
                    return false;
                }
            }
        }
        if p.other {
            self.notes.world = true;
        }
        true
    }

    /// `ItemPredicate.test`.
    fn fits(&mut self, f: &Filter, m: &Made) -> bool {
        if f.items.as_ref().is_some_and(|i| !i.contains(&m.s.id)) {
            return false;
        }
        let n = m.count();
        if f.count.0.is_some_and(|min| n < min) || f.count.1.is_some_and(|max| n > max) {
            return false;
        }
        if f.map && !m.map || f.dyed && m.s.dye.is_none() {
            return false;
        }
        // All items have their enchantments (none, maybe), as the game gives each its parts; only an enchanted book keeps
        // its own apart (`EnchantmentHelper.getComponentType`).
        let book = m.s.id == ENCHANTED_BOOK;
        for (stored, all) in &f.enchants {
            if *stored != book {
                if *stored {
                    return false;
                }
                if all.iter().any(|w| !contained(w, &[])) {
                    return false;
                }
                continue;
            }
            if all.iter().any(|w| !contained(w, &m.s.enchants)) {
                return false;
            }
        }
        if f.other {
            self.notes.odd = true;
        }
        true
    }

    // ---------- item functions ----------

    /// `LootItemConditionalFunction.apply`.
    fn apply(&mut self, f: &Fun, mut m: Made) -> Made {
        if f.when.as_ref().is_some_and(|c| !self.test(c)) {
            return m;
        }
        match &f.does {
            Does::Count(n, add) => {
                let base = if *add { m.count() } else { 0 };
                m.s.n = base.wrapping_add(self.int(n)) as i64;
            }
            Does::Damage(d, add) => self.damage(&mut m, d, *add),
            Does::Randomly(options, compatible, cost) => {
                let options = self.enchants(options.as_deref());
                let all: Vec<&Enchant> = options.iter().map(|e| &**e).collect();
                if let Some((e, level)) = enchant::randomly(&m.s.id, &all, *compatible, &mut *self.r) {
                    if m.s.id == BOOK {
                        m = Made::of(ENCHANTED_BOOK);
                    }
                    enchanted(&mut m.s, &e, level);
                    if *cost && self.at.trade {
                        let more = self.r.int(level.wrapping_mul(10).wrapping_add(5));
                        m.cost = more.wrapping_add(2).wrapping_add(level.wrapping_mul(3));
                    }
                }
            }
            Does::Levels(levels, options, cost) => {
                let levels = self.int(levels);
                let ease = match ease(&m.s.id) {
                    Some(e) => Some(e),
                    None if !vanilla(&m.s.id) => {
                        self.notes.items = true;
                        None
                    }
                    None => None,
                };
                let options = self.enchants(options.as_deref());
                let all: Vec<&Enchant> = options.iter().map(|e| &**e).collect();
                let got = enchant::at_table(&m.s.id, ease, levels, &all, &mut *self.r);
                if m.s.id == BOOK {
                    m = Made::of(ENCHANTED_BOOK);
                }
                for (e, level) in got {
                    enchanted(&mut m.s, &e, level);
                }
                if *cost && self.at.trade && !m.empty() && levels > 0 {
                    m.cost = levels;
                }
            }
            Does::Enchantments(all, add) => {
                if m.s.id == BOOK {
                    m.s.id = ENCHANTED_BOOK.to_string();
                }
                for (e, n) in all {
                    let was = if *add { m.s.enchants.iter().find(|x| &x.0 == e).map_or(0, |x| x.1 as i32) } else { 0 };
                    let level = was.wrapping_add(self.int(n)).clamp(0, 255) as i64;
                    m.s.enchants.retain(|x| &x.0 != e);
                    if level > 0 {
                        m.s.enchants.push((e.clone(), level));
                    }
                }
            }
            Does::Item(id) => {
                if !m.empty() {
                    m.s.id = id.clone();
                    m.s.durability = durability(id);
                }
            }
            Does::Name(Some(words), own) => {
                if *own {
                    m.s.own = Some(words.clone());
                } else {
                    m.s.name = Some(words.clone());
                }
            }
            Does::Name(None, _) => {}
            Does::Potion(p) => m.s.potion = Some(p.clone()),
            Does::RandomPotion(options) => match options {
                Some(all) if !all.is_empty() => m.s.potion = Some(all[self.r.int(all.len() as i32) as usize].clone()),
                Some(_) => {}
                // One of all the game's potions, in the order of its code: not known here.
                None => self.notes.odd = true,
            },
            Does::Stew(all) => {
                if m.s.id == "minecraft:suspicious_stew" && !all.is_empty() {
                    let one = self.r.int(all.len() as i32) as usize;
                    self.int(&all[one]);
                }
            }
            Does::Instrument(all) => {
                if !all.is_empty() {
                    self.r.int(all.len() as i32);
                }
            }
            Does::Ominous(n) => {
                self.int(n);
            }
            Does::Dyes(n) => {
                let n = self.int(n);
                let mut dyes = Vec::new();
                for _ in 0..n.max(0) {
                    if !self.busy() {
                        break;
                    }
                    dyes.push(DYES[self.r.int(16) as usize]);
                }
                // `DyedItemColor.applyDyes`: one of it, of the colours mixed.
                if n > 0 && !m.empty() {
                    m.s.dye = Some(mixed(m.s.dye, &dyes));
                    m.s.n = 1;
                }
            }
            Does::Limit(min, max) => {
                let n = m.count();
                m.s.n = match (min, max) {
                    (None, None) => n,
                    (Some(min), None) => self.int(min).max(n),
                    (None, Some(max)) => self.int(max).min(n),
                    (Some(min), Some(max)) => {
                        let (min, max) = (self.int(min), self.int(max));
                        if n < min { min } else { n.min(max) }
                    }
                } as i64;
            }
            Does::Map => {
                if !m.empty() {
                    m.map = true;
                }
            }
            Does::Filtered(filter, pass, fail) => {
                let next = if self.fits(filter, &m) { pass } else { fail };
                if let Some(f) = next {
                    m = self.apply(f, m);
                }
            }
            Does::Discard => m = Made::of(AIR),
            Does::All(all) => {
                for f in all {
                    m = self.apply(f, m);
                }
            }
            Does::Ref(id) => {
                if let Some(f) = self.reference(|t| t.fun(id)) {
                    m = self.apply(&f, m);
                    self.deep -= 1;
                }
            }
            Does::Tool => {
                if self.at.tool.is_some() {
                    self.notes.odd = true;
                }
            }
            Does::Plain => {}
            Does::Opener => {
                if self.at.opener && m.s.id == "minecraft:player_head" {
                    self.notes.opener = true;
                }
            }
            Does::Mod(ns) => {
                self.notes.mods.insert(ns.clone());
            }
            Does::Odd => self.notes.odd = true,
        }
        m
    }

    /// `SetItemDamageFunction`: only a thing that wears is drawn for. A mod's that a table wears is taken to wear.
    fn damage(&mut self, m: &mut Made, d: &Float, add: bool) {
        let most = match durability(&m.s.id) {
            Some(most) => most,
            None if !vanilla(&m.s.id) && !m.empty() => {
                self.notes.items = true;
                WEAR
            }
            None => return,
        };
        let base = if add { 1.0 - m.s.damage as f32 / most as f32 } else { 0.0 };
        let left = 1.0 - (self.float(d) + base).clamp(0.0, 1.0);
        m.s.damage = (floor(left * most as f32) as i64).clamp(0, most);
        m.s.durability = Some(most);
    }

    /// The enchantments a function names, or all the game has; those it has not loaded left out.
    fn enchants(&mut self, ids: Option<&Vec<String>>) -> Vec<Arc<Enchant>> {
        let ids = match ids {
            Some(ids) => ids.as_slice(),
            None => self.tables.registry(),
        };
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            match self.tables.enchant(id) {
                Some(e) => out.push(e),
                None => self.notes.odd = true,
            }
        }
        out
    }
}

/// What each dye colours, in the game's order (`DyeColor.getTextureDiffuseColor`).
const DYES: [u32; 16] = [
    0xF9FFFE, 0xF9801D, 0xC74EBD, 0x3AB3DA, 0xFED83D, 0x80C71F, 0xF38BAA, 0x474F52, 0x9D9D97, 0x169C9C, 0x8932B8, 0x3C44AA, 0x835432,
    0x5E7C16, 0xB02E26, 0x1D1D21,
];

/// A colour and dyes mixed, as `DyedItemColor.applyDyes` mixes them: the mean, as bright as the brightest parts are on the mean.
fn mixed(was: Option<u32>, dyes: &[u32]) -> u32 {
    let (mut sum, mut bright, mut n) = ([0i32; 3], 0i32, 0i32);
    for c in was.iter().chain(dyes) {
        let p = [(c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32];
        bright += p[0].max(p[1]).max(p[2]);
        (0..3).for_each(|k| sum[k] += p[k]);
        n += 1;
    }
    if n == 0 {
        return 0;
    }
    let mean = sum.map(|v| v / n);
    let (bright, top) = (bright as f32 / n as f32, mean[0].max(mean[1]).max(mean[2]) as f32);
    let [r, g, b] = mean.map(|v| (v as f32 * bright / top) as i32 as u32 & 255);
    r << 16 | g << 8 | b
}

/// `EnchantmentPredicate.containedIn`.
fn contained(w: &Wants, on: &[(String, i64)]) -> bool {
    let fits = |level: i64| w.levels.0.is_none_or(|min| level >= min as i64) && w.levels.1.is_none_or(|max| level <= max as i64);
    let any_level = w.levels == (None, None);
    match &w.of {
        Some(of) => of.iter().any(|e| on.iter().any(|(id, l)| id == e && *l != 0 && (any_level || fits(*l)))),
        None if !any_level => on.iter().any(|(_, l)| fits(*l)),
        None => !on.is_empty(),
    }
}

/// `ItemStack.enchant`: the higher level stays.
fn enchanted(s: &mut Stack, id: &str, level: i32) {
    let level = level.clamp(0, 255) as i64;
    match s.enchants.iter_mut().find(|e| e.0 == id) {
        Some(e) => e.1 = e.1.max(level),
        None => s.enchants.push((id.to_string(), level)),
    }
}

/// `Mth.floor`.
fn floor(v: f32) -> i32 {
    let i = v as i32;
    if v < i as f32 { i - 1 } else { i }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::random::Java;
    use super::*;

    /// Packs made up for a test: files by their place under `data/`, tags already put together.
    #[derive(Default)]
    pub(crate) struct Pack {
        pub files: HashMap<String, String>,
        pub tags: HashMap<String, Vec<String>>,
    }

    impl Data for Pack {
        fn json(&self, kind: &str, id: &str) -> Option<Value> {
            let (ns, path) = id.split_once(':')?;
            serde_json::from_str(self.files.get(&format!("{ns}/{kind}/{path}"))?).ok()
        }

        fn tag(&self, kind: &str, id: &str) -> Option<Arc<Vec<String>>> {
            self.tags.get(&format!("{kind}/{id}")).cloned().map(Arc::new)
        }

        fn all(&self, kind: &str) -> Vec<String> {
            self.files.keys().filter_map(|k| k.split_once(&format!("/{kind}/")).map(|(ns, p)| format!("{ns}:{p}"))).collect()
        }
    }

    pub(crate) fn tables(files: &[(&str, &str)]) -> Tables {
        let mut p = Pack::default();
        for (k, v) in files {
            p.files.insert(k.to_string(), v.to_string());
        }
        Tables::new(Box::new(p))
    }

    fn nowhere(_: [i32; 3]) -> Option<String> {
        None
    }

    pub(crate) fn chest() -> Opening<'static> {
        Opening { at: [10, 64, -20], dimension: "minecraft:overworld", biome: &nowhere, opener: true, tool: None, trade: false }
    }

    fn told(d: &Drawn) -> Vec<(String, i64)> {
        d.items.iter().map(|s| (s.id.trim_start_matches("minecraft:").to_string(), s.n)).collect()
    }

    /// The game reads what it knows (jar 26.3, tables of its own refused or read): not a table lacking what it needs, with
    /// a flag for a number or a number for a flag, a chance above 1, a kind of the game's that is not there, or a tag no pack
    /// has. Keys of old versions are passed over; a mod's kinds are taken as they come.
    #[test]
    fn read_as_the_game_reads() {
        let t = tables(&[
            ("a/loot_table/no_rolls", r#"{"pools":[{"entries":[]}]}"#),
            ("a/loot_table/no_name", r#"{"pools":[{"rolls":1,"entries":[{"type":"minecraft:item"}]}]}"#),
            ("a/loot_table/odd_type", r#"{"pools":[{"rolls":1,"entries":[{"type":"minecraft:nothing_such"}]}]}"#),
            ("a/loot_table/untyped", r#"{"pools":[{"rolls":{"min":1,"max":2},"entries":[]}]}"#),
            ("a/loot_table/old", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","functions":[{"function":"set_count","count":5}]}]}]}"#),
            ("a/loot_table/modded", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","condition":{"type":"graveyard:pages_in_loot"}}]}]}"#),
            ("a/loot_table/empty", r#"{}"#),
            ("a/loot_table/flag_rolls", r#"{"pools":[{"rolls":true,"entries":[]}]}"#),
            ("a/loot_table/flag_chance", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","condition":{"type":"random_chance","chance":true}}]}]}"#),
            ("a/loot_table/number_flag", r##"{"pools":[{"rolls":1,"entries":[{"type":"tag","items":"#a:t","expand":1}]}]}"##),
            ("a/loot_table/above_one", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","condition":{"type":"random_chance_with_enchanted_bonus","unenchanted_chance":1.5,"enchanted_chance":0.5,"enchantment":"a:e"}}]}]}"#),
            ("a/loot_table/no_tag", r##"{"pools":[{"rolls":1,"entries":[{"type":"tag","items":"#a:none"}]}]}"##),
            ("a/loot_table/untold_type", r#"{"type":"minecraft:nothing","pools":[{"rolls":2.7,"entries":[{"type":"item","name":"bone","weight":-1},{"type":"item","name":"coal"}]}]}"#),
        ]);
        for id in ["a:no_rolls", "a:no_name", "a:odd_type", "a:untyped", "a:flag_rolls", "a:flag_chance", "a:number_flag", "a:above_one", "a:no_tag"] {
            assert!(matches!(t.table(id), Err(Lack::Broken(_))), "{id}");
            assert!(t.draw(id, &mut Java::new(1), &chest()).notes.broken.contains(id));
        }
        assert_eq!(t.table("a:none"), Err(Lack::Missing));
        let old = t.draw("a:old", &mut Java::new(1), &chest());
        assert_eq!((told(&old), old.notes.old.contains("a:old")), (vec![("bone".to_string(), 1)], true));
        let modded = t.draw("a:modded", &mut Java::new(1), &chest());
        assert_eq!((told(&modded), modded.notes.mods.iter().map(String::as_str).collect::<Vec<_>>()), (vec![("bone".to_string(), 1)], vec!["graveyard"]));
        let empty = t.draw("a:empty", &mut Java::new(1), &chest());
        assert_eq!((empty.items.len(), empty.notes.tables.iter().map(String::as_str).collect::<Vec<_>>()), (0, vec!["a:empty"]));
        // A kind of table not known is read; 2.7 rolls are 2; what weighs less than nothing is not drawn.
        assert_eq!(told(&t.draw("a:untold_type", &mut Java::new(1), &chest())), [("coal".to_string(), 1), ("coal".to_string(), 1)]);
    }

    /// One entry and none weighed: nothing drawn; a table in itself is not followed round; a table no pack has.
    #[test]
    fn what_is_not_drawn() {
        let t = tables(&[
            ("a/loot_table/one", r#"{"pools":[{"rolls":2,"entries":[{"type":"item","name":"bone","weight":7}]}]}"#),
            ("a/loot_table/weightless", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","weight":0},{"type":"item","name":"coal","weight":-3}]}]}"#),
            ("a/loot_table/round", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"stick"},{"type":"loot_table","value":"a:round","weight":3}]}]}"#),
            ("a/loot_table/lacks", r#"{"pools":[{"rolls":1,"entries":[{"type":"loot_table","value":"a:gone"}]}]}"#),
        ]);
        // A table no pack has gives nothing; one that names a table no pack has is read unlike the game's, which has it.
        assert_eq!(t.draw("a:gone", &mut Java::new(5), &chest()).notes.missing.iter().collect::<Vec<_>>(), ["a:gone"]);
        let lacks = t.draw("a:lacks", &mut Java::new(5), &chest());
        assert!(lacks.items.is_empty() && lacks.notes.missing.is_empty() && lacks.notes.odd);
        let mut r = Java::new(5);
        let before = r;
        assert_eq!(told(&t.draw("a:one", &mut r, &chest())), [("bone".to_string(), 1), ("bone".to_string(), 1)]);
        assert!(t.draw("a:weightless", &mut r, &chest()).items.is_empty());
        assert_eq!(r, before);
        for seed in 0..50 {
            let got = t.draw("a:round", &mut Java::new(seed), &chest());
            assert!(got.items.iter().all(|s| s.id == "minecraft:stick") && got.items.len() <= 1, "{got:?}");
        }
    }

    /// Alternatives give the first that may, a sequence until one may not, a group all; a tag all its things, or one of them
    /// when expanded; the functions of entries around one apply after its own.
    #[test]
    fn entries_in_entries() {
        let t = tables(&[
            (
                "a/loot_table/alt",
                r#"{"pools":[{"rolls":1,"entries":[{"type":"alternatives","children":[
                    {"type":"item","name":"bone","condition":{"type":"killed_by_player"}},
                    {"type":"item","name":"coal","modifier":{"type":"set_count","count":3}}],
                    "modifier":{"type":"set_count","count":2,"add":true}}]}]}"#,
            ),
            (
                "a/loot_table/seq",
                r#"{"pools":[{"rolls":1,"entries":[{"type":"group","children":[
                    {"type":"sequence","children":[{"type":"item","name":"stick"},{"type":"empty","condition":{"type":"killed_by_player"}},{"type":"item","name":"bone"}]}]}]}]}"#,
            ),
        ]);
        assert_eq!(told(&t.draw("a:alt", &mut Java::new(1), &chest())), [("coal".to_string(), 5)]);
        // The sequence stops at the entry that may not give: the stick alone is left, and one is no choice.
        assert_eq!(told(&t.draw("a:seq", &mut Java::new(1), &chest())), [("stick".to_string(), 1)]);
        let mut p = Pack::default();
        p.files.insert("a/loot_table/tag".into(), r##"{"pools":[{"rolls":1,"entries":[{"type":"tag","items":"#a:things"}]}]}"##.into());
        p.files.insert("a/loot_table/one_of".into(), r##"{"pools":[{"rolls":1,"entries":[{"type":"tag","items":"#a:things","expand":true}]}]}"##.into());
        p.tags.insert("item/a:things".into(), vec!["minecraft:bone".into(), "minecraft:coal".into()]);
        let t = Tables::new(Box::new(p));
        assert_eq!(told(&t.draw("a:tag", &mut Java::new(1), &chest())), [("bone".to_string(), 1), ("coal".to_string(), 1)]);
        assert_eq!(t.draw("a:one_of", &mut Java::new(1), &chest()).items.len(), 1);
    }

    /// The opener, the place, the moment: what a container is opened by and where.
    #[test]
    fn who_and_where() {
        let t = tables(&[
            ("a/loot_table/player", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","condition":{"type":"entity_properties","entity":"this","predicate":{}}}]}]}"#),
            ("a/loot_table/biome", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","condition":{"type":"location_check","predicate":{"biomes":"minecraft:desert"}}}]}]}"#),
            ("a/loot_table/night", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"bone","condition":{"type":"time_check","value":1}}]}]}"#),
        ]);
        let player = t.draw("a:player", &mut Java::new(1), &chest());
        assert!(player.items.len() == 1 && player.notes.opener);
        let pot = Opening { opener: false, ..chest() };
        assert!(t.draw("a:player", &mut Java::new(1), &pot).items.is_empty());
        let unknown = t.draw("a:biome", &mut Java::new(1), &chest());
        assert!(unknown.items.is_empty() && unknown.notes.biome);
        let desert = |_: [i32; 3]| Some("minecraft:desert".to_string());
        assert_eq!(t.draw("a:biome", &mut Java::new(1), &Opening { biome: &desert, ..chest() }).items.len(), 1);
        assert!(t.draw("a:night", &mut Java::new(1), &chest()).notes.world);
    }

    /// A map that leads nowhere is not given: the filter after it lets it through only when the game finds a place.
    #[test]
    fn maps() {
        let t = tables(&[(
            "a/loot_table/map",
            r##"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"buried_treasure_map","modifier":[
                {"type":"exploration_map","destination":"#minecraft:on_treasure_maps"},
                {"type":"filtered","item_filter":{"predicates":{"minecraft:map_id":{}}},"on_fail":{"type":"discard"}}]}]}]}"##,
        )]);
        let got = t.draw("a:map", &mut Java::new(1), &chest());
        assert_eq!((told(&got), got.notes.map), (vec![("buried_treasure_map".to_string(), 1)], true));
    }

    /// Wear of the game's things as its code has it, of a mod's as a share; nothing drawn for what does not wear.
    #[test]
    fn wear() {
        let t = tables(&[
            ("a/loot_table/sword", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"iron_sword","modifier":{"type":"set_damage","damage":0.25}}]}]}"#),
            ("a/loot_table/stick", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"stick","modifier":{"type":"set_damage","damage":{"type":"uniform","min":0.1,"max":0.9}}}]}]}"#),
            ("a/loot_table/blade", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"m:blade","modifier":{"type":"set_damage","damage":0.5}}]}]}"#),
        ]);
        let sword = &t.draw("a:sword", &mut Java::new(1), &chest()).items[0];
        assert_eq!((sword.damage, sword.durability), (187, Some(250)));
        let mut r = Java::new(1);
        let before = r;
        t.draw("a:stick", &mut r, &chest());
        assert_eq!(r, before);
        let blade = t.draw("a:blade", &mut Java::new(1), &chest());
        assert_eq!((blade.items[0].damage, blade.items[0].durability, blade.notes.items), (500, Some(WEAR), true));
    }

    /// Books become enchanted books with one of the options; a book at a table takes any enchantment it may have.
    #[test]
    fn enchanted_books() {
        let mending = r#"{"max_level":1,"weight":2,"min_cost":{"base":25,"per_level_above_first":25},"max_cost":{"base":75,"per_level_above_first":25},"supported_items":["minecraft:iron_sword"],"description":"","anvil_cost":4,"slots":["any"]}"#;
        let sharp = r#"{"max_level":5,"weight":10,"min_cost":{"base":1,"per_level_above_first":11},"max_cost":{"base":21,"per_level_above_first":11},"supported_items":["minecraft:iron_sword"],"description":"","anvil_cost":1,"slots":["mainhand"]}"#;
        let t = tables(&[
            ("minecraft/enchantment/mending", mending),
            ("minecraft/enchantment/sharpness", sharp),
            ("a/loot_table/book", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"book","modifier":[{"type":"set_count","count":3},{"type":"enchant_randomly","options":["minecraft:mending","minecraft:sharpness","minecraft:gone"]}]}]}]}"#),
            ("a/loot_table/levels", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"book","modifier":{"type":"enchant_with_levels","levels":30}}]}]}"#),
        ]);
        let book = t.draw("a:book", &mut Java::new(4), &chest());
        assert_eq!((book.items[0].id.as_str(), book.items[0].n, book.items[0].enchants.len(), book.notes.odd), ("minecraft:enchanted_book", 1, 1, true));
        let levels = t.draw("a:levels", &mut Java::new(4), &chest());
        assert_eq!(levels.items[0].id, "minecraft:enchanted_book");
        assert!(!levels.items[0].enchants.is_empty());
    }

    /// All enchantments, where a table names none, in the order of the game's registry (jar 26.3, with a pack of the
    /// namespace `test`): by path, then namespace.
    #[test]
    fn all_enchantments() {
        let e = r#"{"max_level":1,"weight":1,"min_cost":{"base":1,"per_level_above_first":1},"max_cost":{"base":9,"per_level_above_first":1},"supported_items":[]}"#;
        let t = tables(&[
            ("test/enchantment/mending", e),
            ("minecraft/enchantment/mending", e),
            ("minecraft/enchantment/aqua_affinity", e),
            ("test/enchantment/able", e),
            ("a/loot_table/book", r#"{"pools":[{"rolls":1,"entries":[{"type":"item","name":"book","modifier":{"type":"enchant_randomly"}}]}]}"#),
        ]);
        assert_eq!(t.registry(), ["test:able", "minecraft:aqua_affinity", "minecraft:mending", "test:mending"]);
        for seed in 0..8 {
            let mut r = Java::new(seed);
            let book = t.draw("a:book", &mut Java::new(seed), &chest());
            assert_eq!(book.items[0].enchants[0].0, t.registry()[r.int(4) as usize]);
        }
    }
}
