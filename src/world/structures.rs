//! What the blueprint of a structure put in a world: a block of diamond in a mod's tower, a chest of things in a
//! crypt. Such a find comes back by itself when the land is made anew, so it is no reason to keep a chunk.
//!
//! A chunk names the structures over it (`structures.References`: the chunk where each one starts); that chunk
//! lists the structure's pieces (`structures.starts.<id>.Children`): each one's box and, for a piece built from a
//! blueprint, the blueprint's name, its place, turn and mirror. Blueprints (the game's "templates") are `.nbt`
//! files under `data/<namespace>/structure/` (`structures/` before 1.21) in the game's jar, the mods' jars, the
//! world's datapacks and its `generated` folder.
//!
//! Only what lies exactly where the blueprint puts it, and is the same, is left out: the same block; the same kind
//! of chest with the same things in it, or as empty as the blueprint leaves it. A chest the blueprint fills from a
//! loot table and that a player opened since is a sign they were there (`chunk::OPENED`, kept by a trim unless
//! asked not to) while nothing in it is something the table could not have given; with such a thing in it, it is a
//! find. Pieces laid on the ground (village streets) have each column moved up or down to the land, so there only
//! the column must match. Pieces the game builds by code — mineshafts, strongholds, fortresses — have no blueprint:
//! what is in them stays a find, as does anything when the blueprint is not found. So does what a mod's code adds to
//! a loot table: only the tables' files are read.

use crate::world::chunk::{self, Find};
use crate::world::nbt::Tag;
use crate::world::region;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Where blueprints are, and the ones read so far with the loot tables they name.
pub struct Blueprints {
    world: PathBuf,
    game: Option<PathBuf>,
    mods: HashMap<String, Vec<PathBuf>>, // namespace -> the mod files that have it
    store: Mutex<Store>,
    jars: Mutex<Vec<Listing>>,
}

/// What was read of blueprints and loot tables, as numbers in a few long lists made at once. A small piece of memory
/// of its own for each would hold the heap's pages around it, full of what was read and dropped in between (the
/// world's chunks): the window kept 27 MB more after reading a world that way.
struct Store {
    known: HashMap<u64, Option<Blueprint>>, // by the id's `chunk::block_sign`; None: not found
    finds: Vec<([i32; 3], u64)>,             // (place, `chunk::block_sign` or `chunk::entity_sign`)
    loot: Vec<([i32; 3], u64, u64)>,         // (place, `chunk::entity_kind`, loot table)
    tables: HashMap<u64, Range<u32>>,        // a loot table -> its items in `items`
    items: Vec<u64>,                         // the items each table can give (`chunk::block_sign`), sorted
}

/// The finds a blueprint puts, by their place in it, and the containers it fills from a loot table: its parts of
/// the store's lists.
#[derive(Clone, Copy)]
struct Blueprint {
    size: [i32; 3],
    finds: (u32, u32),
    loot: (u32, u32),
}

/// A blueprint as read, before it goes to the store.
struct Parsed {
    size: [i32; 3],
    finds: Vec<([i32; 3], u64)>,
    loot: Vec<([i32; 3], u64, String)>,
}

/// A blueprint is read for its blocks, their kinds and block entities, not for the creatures in it.
fn blueprint_names(n: &[u8]) -> bool {
    matches!(n, b"" | b"size" | b"palette" | b"palettes" | b"blocks" | b"pos" | b"state" | b"nbt" | b"Name" | b"id" | b"Items" | b"Slot" | b"count" | b"Count" | b"LootTable")
}

/// Kinds of data files: their folders in `data/<namespace>/` (the newer name first) and their ending.
type Kind = (&'static [&'static str], &'static str);
const STRUCTURE: Kind = (&["structure", "structures"], "nbt");
const LOOT: Kind = (&["loot_table", "loot_tables"], "json");
const ITEM_TAG: Kind = (&["tags/item", "tags/items"], "json");

/// "bread" -> "minecraft:bread".
fn full_id(id: &str) -> String {
    if id.contains(':') { id.to_string() } else { format!("minecraft:{id}") }
}

fn three(t: Option<&Tag>) -> Option<[i32; 3]> {
    let v: Vec<i32> = t?.items().iter().filter_map(Tag::int).map(|v| v as i32).collect();
    v.try_into().ok()
}

impl Parsed {
    fn of(b: &[u8]) -> Option<Parsed> {
        // The blocks one at a time; which kinds they are is known only after the palette, which may come later in
        // the file: (place, kind) kept in one list meanwhile.
        let (mut cells, mut finds, mut loot) = (Vec::new(), Vec::new(), Vec::new());
        let t = crate::world::nbt::read_each(b, blueprint_names, b"blocks", |b| {
            let Some(at) = three(b.get("pos")) else { return };
            cells.push((at, b.get("state").and_then(Tag::int).and_then(|s| u32::try_from(s).ok()).unwrap_or(u32::MAX)));
            let Some(e) = b.get("nbt") else { return };
            if chunk::entity_finds(e) != 0 {
                finds.push((at, chunk::entity_sign(e)));
            }
            if let Some(table) = e.get("LootTable").and_then(Tag::text) {
                loot.push((at, chunk::entity_kind(e), table.into_owned()));
            }
        })?;
        let size = three(t.get("size"))?;
        // A blueprint with several palettes (a shipwreck's woods) uses one of them each time: any one will do.
        let palettes: Vec<&[Tag]> = match t.get("palettes") {
            Some(p) => p.items().iter().map(Tag::items).collect(),
            None => vec![t.get("palette").map_or(&[][..], Tag::items)],
        };
        // For each kind of block: the finds it is in any palette.
        let kinds = palettes.iter().map(|p| p.len()).max().unwrap_or(0);
        let found: Vec<Vec<u64>> = (0..kinds)
            .map(|s| {
                let names = palettes.iter().map(|p| p.get(s).and_then(chunk::entry_name).unwrap_or_default());
                names.filter_map(|name| chunk::FOUND_BLOCKS.iter().find(|(_, n)| *n == name).map(|(_, n)| chunk::block_sign(n))).collect()
            })
            .collect();
        for (at, state) in cells {
            finds.extend(found.get(state as usize).into_iter().flatten().map(|&sign| (at, sign)));
        }
        Some(Parsed { size, finds, loot })
    }
}

/// A piece of a structure built from a blueprint (a list of them, from a "list" element, at the same place).
struct Piece {
    bb: [i32; 6], // its box: lowest x, y, z, highest x, y, z
    at: Option<[i32; 3]>,
    turn: u8,     // 0 none, 1 clockwise, 2 half round, 3 counterclockwise
    mirror: u8,   // 0 none, 1 left to right (z), 2 front to back (x)
    ground: bool, // laid on the ground: each column moved up or down to the land
    blueprints: Vec<String>,
}

fn piece(c: &Tag) -> Option<Piece> {
    let bb: [i32; 6] = c.get("BB")?.ints()?.try_into().ok()?;
    let (mut blueprints, mut ground) = (Vec::new(), false);
    if let Some(e) = c.get("pool_element") {
        // A jigsaw piece (villages, most mods' structures): one blueprint, or a list of them.
        for e in std::iter::once(e).chain(e.get("elements").map_or(&[][..], Tag::items)) {
            if let Some(l) = e.get("location").and_then(Tag::text) {
                blueprints.push(l.into_owned());
            }
            ground |= e.get("projection").and_then(Tag::text).is_some_and(|p| p.eq_ignore_ascii_case("terrain_matching"));
        }
    } else if let Some(t) = c.get("Template").and_then(Tag::text) {
        // The game's igloos, shipwrecks, ruins, portals; end cities and mansions save the name inside their folder.
        let kind = c.get("id").and_then(Tag::text).unwrap_or_default().to_ascii_lowercase();
        blueprints.push(match kind.rsplit(':').next().unwrap_or("") {
            _ if t.contains(':') => t.into_owned(),
            "ecp" => format!("minecraft:end_city/{t}"),
            "wmp" => format!("minecraft:woodland_mansion/{t}"),
            _ => format!("minecraft:{t}"),
        });
    }
    if blueprints.is_empty() {
        return None; // built by code
    }
    let word = |names: &[&str]| c.any(names).and_then(Tag::text).unwrap_or_default().to_ascii_uppercase();
    let (turn, mirror) = (word(&["rotation", "Rotation", "Rot"]), word(&["mirror", "Mirror", "Mi"]));
    let turn = ["NONE", "CLOCKWISE_90", "CLOCKWISE_180", "COUNTERCLOCKWISE_90"].iter().position(|w| *w == turn).unwrap_or(0) as u8;
    let mirror = ["NONE", "LEFT_RIGHT", "FRONT_BACK"].iter().position(|w| *w == mirror).unwrap_or(0) as u8;
    let xyz = |a: &str, b: &str, z: &str| Some([c.get(a)?.int()? as i32, c.get(b)?.int()? as i32, c.get(z)?.int()? as i32]);
    Some(Piece { bb, at: xyz("PosX", "PosY", "PosZ").or_else(|| xyz("TPX", "TPY", "TPZ")), turn, mirror, ground, blueprints })
}

impl Piece {
    /// A place of the blueprint, mirrored and turned as the game does it (`StructureTemplate.transform`) around the
    /// blueprint's corner.
    fn turned(&self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        let (x, z) = match self.mirror {
            1 => (x, -z),
            2 => (-x, z),
            _ => (x, z),
        };
        match self.turn {
            1 => [-z, y, x],
            2 => [-x, y, -z],
            3 => [z, y, -x],
            _ => [x, y, z],
        }
    }

    /// The way back: a place from the blueprint's corner in the world, in the blueprint.
    fn back(&self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        let [x, y, z] = match self.turn {
            1 => [z, y, -x],
            2 => [-x, y, -z],
            3 => [-z, y, x],
            _ => [x, y, z],
        };
        match self.mirror {
            1 => [x, y, -z],
            2 => [-x, y, z],
            _ => [x, y, z],
        }
    }

    fn holds(&self, p: [i32; 3]) -> bool {
        (0..3).all(|k| (k == 1 && self.ground) || (self.bb[k]..=self.bb[k + 3]).contains(&p[k]))
    }

    /// Where the blueprint's corner is in the world: the place saved with the piece, and the one its box gives (the
    /// game turns some of its own blueprints around another point, which moves them: igloos, shipwrecks).
    fn corners(&self, size: [i32; 3]) -> [[i32; 3]; 2] {
        let far = self.turned([size[0] - 1, size[1] - 1, size[2] - 1]);
        let by_box = [self.bb[0] - far[0].min(0), self.bb[1], self.bb[2] - far[2].min(0)];
        [self.at.unwrap_or(by_box), by_box]
    }
}

/// What the chunk where structures start is read for.
fn start_names(n: &[u8]) -> bool {
    matches!(
        n,
        b"" | b"Level" | b"structures" | b"Structures" | b"starts" | b"Starts" | b"id" | b"Children" | b"BB" | b"PosX" | b"PosY" | b"PosZ" | b"pool_element" | b"elements" | b"location" | b"projection" | b"Template" | b"TPX" | b"TPY" | b"TPZ" | b"rotation" | b"Rotation" | b"Rot" | b"mirror" | b"Mirror" | b"Mi"
    ) || n.contains(&b':')
}

/// The structures that start in one chunk: (structure, its pieces built from blueprints).
type Starts = Vec<(String, Vec<Piece>)>;

/// The structures near the region being read: their pieces, read once from the chunks where they start (in this
/// region file or another), and those files' headers. It goes with the region, with what was read for it.
#[derive(Default)]
pub struct Nearby {
    starts: HashMap<(i32, i32), Starts>,
    heads: HashMap<(i32, i32), Vec<region::Slot>>,
    bytes: Vec<u8>,
}

impl Nearby {
    fn starts_at(&mut self, dim: &Path, at: (i32, i32)) -> &Starts {
        if !self.starts.contains_key(&at) {
            let s = self.read_starts(dim, at).unwrap_or_default();
            self.starts.insert(at, s);
        }
        &self.starts[&at]
    }

    fn read_starts(&mut self, dim: &Path, (cx, cz): (i32, i32)) -> Option<Starts> {
        let dir = dim.join("region");
        let path = dir.join(format!("r.{}.{}.mca", cx >> 5, cz >> 5));
        let head = self.heads.entry((cx >> 5, cz >> 5)).or_insert_with(|| region::read_slots(&path).unwrap_or_default());
        let slot = *head.get((cx & 31) as usize + 32 * (cz & 31) as usize)?;
        let mut w = region::Window::sized(&path, Vec::new(), 64 << 10).ok()?;
        region::unpack_into(&region::read_raw(&mut w, slot, &dir, cx, cz).ok()?, &mut self.bytes).ok()?;
        let t = crate::world::nbt::read_some(&self.bytes, start_names)?;
        let t = t.get("Level").unwrap_or(&t);
        let Some(Tag::Compound(starts)) = t.any(&["structures", "Structures"]).and_then(|s| s.any(&["starts", "Starts"])) else { return None };
        let pieces = |s: &Tag| -> Vec<Piece> { s.get("Children").map_or(&[][..], Tag::items).iter().filter_map(piece).collect() };
        Some(starts.iter().map(|(name, s)| (String::from_utf8_lossy(name).into_owned(), pieces(s))).filter(|(_, p)| !p.is_empty()).collect())
    }
}

/// The structures over a chunk: (structure, the chunk where it starts).
fn references<'b>(c: &'b Tag) -> Vec<(&'b [u8], (i32, i32))> {
    let l = c.get("Level").unwrap_or(c);
    let mut out = Vec::new();
    if let Some(Tag::Compound(r)) = l.any(&["structures", "Structures"]).and_then(|s| s.get("References")) {
        for (name, v) in r {
            let Some(longs) = v.longs() else { continue };
            for k in 0..longs.len() {
                let p = longs.get(k);
                out.push((*name, (p as u32 as i32, (p >> 32) as u32 as i32)));
            }
        }
    }
    out
}

impl Blueprints {
    /// `world`: its datapacks and `generated` folder; `game`: the game's jar; `mods`: namespace -> mod files.
    pub fn new(world: &Path, game: Option<PathBuf>, mods: HashMap<String, Vec<PathBuf>>) -> Blueprints {
        // The lists made big enough at once for a world with many structures: grown from small, their old parts
        // would be small pieces of memory of their own too.
        let store = Store { known: HashMap::with_capacity(1024), finds: Vec::with_capacity(2048), loot: Vec::with_capacity(1024), tables: HashMap::with_capacity(1024), items: Vec::with_capacity(4096) };
        Blueprints { world: world.to_path_buf(), game, mods, store: Mutex::new(store), jars: Mutex::new(Vec::with_capacity(256)) }
    }

    /// The kinds of finds (`chunk::BEACON`…) among `found` (of chunk `c`), once what the blueprint of a structure
    /// over the chunk put there is left out, and its chests a player looted count as `chunk::OPENED`.
    pub fn left(&self, c: &Tag, found: &[Find], dim: &Path, near: &mut Nearby) -> u8 {
        let refs = references(c);
        let mut kinds = 0;
        for f in found {
            if kinds & f.kind != f.kind {
                kinds |= self.counts_as(f, &refs, dim, near);
            }
        }
        kinds
    }

    /// What find `f` counts as: its own kinds; nothing when the blueprint puts it so; `chunk::OPENED` for a chest the
    /// blueprint fills from a loot table, opened since with nothing in it the table could not have given.
    fn counts_as(&self, f: &Find, refs: &[(&[u8], (i32, i32))], dim: &Path, near: &mut Nearby) -> u8 {
        for &(key, start) in refs {
            let Some((_, pieces)) = near.starts_at(dim, start).iter().find(|(k, _)| k.as_bytes() == key) else { continue };
            for p in pieces.iter().filter(|p| p.holds(f.at)) {
                for b in p.blueprints.iter().filter_map(|name| self.blueprint(name)) {
                    let Ok(s) = self.store.lock() else { return f.kind };
                    let range = |(from, to): (u32, u32)| from as usize..to as usize;
                    for c in p.corners(b.size) {
                        let r = p.back([f.at[0] - c[0], f.at[1] - c[1], f.at[2] - c[2]]);
                        let here = |q: &[i32; 3]| q[0] == r[0] && q[2] == r[2] && (p.ground || q[1] == r[1]);
                        if s.finds[range(b.finds)].iter().any(|(q, sign)| *sign == f.sign && here(q)) {
                            return 0;
                        }
                        // Filled from a loot table and opened since: nothing in it the table could not have given.
                        let from_loot = |(q, what, table): &([i32; 3], u64, u64)| {
                            let can = s.tables.get(table).map_or(&[][..], |t| &s.items[t.start as usize..t.end as usize]);
                            *what == f.what && here(q) && f.items.iter().all(|i| can.binary_search(i).is_ok())
                        };
                        if f.kind & (chunk::ITEMS | chunk::OPENED) != 0 && s.loot[range(b.loot)].iter().any(from_loot) {
                            return chunk::OPENED;
                        }
                    }
                }
            }
        }
        f.kind
    }

    /// A blueprint by its id, read once with the loot tables it names; None when it is not found (or broken). The
    /// files are read outside the store's lock: the other reader goes on meanwhile.
    fn blueprint(&self, id: &str) -> Option<Blueprint> {
        let key = chunk::block_sign(id);
        if let Some(b) = self.store.lock().ok()?.known.get(&key) {
            return *b;
        }
        let read = self.file(id, STRUCTURE).and_then(|f| Parsed::of(&gunzip(&f)?));
        let mut tables: Vec<(u64, Vec<u64>)> = Vec::new();
        for (_, _, t) in read.as_ref().map_or(&[][..], |r| &r.loot[..]) {
            let k = chunk::block_sign(t);
            if !tables.iter().any(|x| x.0 == k) && !self.store.lock().ok()?.tables.contains_key(&k) {
                tables.push((k, self.loot(t)));
            }
        }
        let mut s = self.store.lock().ok()?;
        for (k, items) in tables {
            let at = s.items.len() as u32;
            s.items.extend(items);
            let end = s.items.len() as u32;
            s.tables.entry(k).or_insert(at..end);
        }
        let b = read.map(|r| {
            let finds = (s.finds.len() as u32, (s.finds.len() + r.finds.len()) as u32);
            s.finds.extend(r.finds);
            let loot = (s.loot.len() as u32, (s.loot.len() + r.loot.len()) as u32);
            s.loot.extend(r.loot.into_iter().map(|(at, what, t)| (at, what, chunk::block_sign(&t))));
            Blueprint { size: r.size, finds, loot }
        });
        s.known.insert(key, b);
        b
    }

    /// The items a loot table can give (`chunk::block_sign` of their ids, sorted): the ones it names, and those of
    /// the tables and item tags it takes from.
    fn loot(&self, id: &str) -> Vec<u64> {
        let (mut items, mut seen) = (HashSet::new(), HashSet::new());
        self.table(id, &mut items, &mut seen);
        let mut out: Vec<u64> = items.iter().map(|i| chunk::block_sign(i)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// `seen`: the tables and tags read already (they may name each other).
    fn table(&self, id: &str, items: &mut HashSet<String>, seen: &mut HashSet<String>) {
        if seen.insert(format!("loot {id}"))
            && let Some(j) = self.file(id, LOOT).and_then(|b| crate::game::jar::json(&b))
        {
            self.pools(&j, items, seen);
        }
    }

    fn pools(&self, table: &Value, items: &mut HashSet<String>, seen: &mut HashSet<String>) {
        for pool in table["pools"].as_array().into_iter().flatten() {
            for e in pool["entries"].as_array().into_iter().flatten() {
                self.entry(e, items, seen);
            }
        }
    }

    fn entry(&self, e: &Value, items: &mut HashSet<String>, seen: &mut HashSet<String>) {
        let name = e["name"].as_str();
        match e["type"].as_str().unwrap_or("").trim_start_matches("minecraft:") {
            "item" => items.extend(name.map(full_id)),
            "tag" => {
                if let Some(t) = name {
                    self.tag(t, items, seen);
                }
            }
            "loot_table" => match (&e["value"], name) {
                (Value::String(v), _) => self.table(v, items, seen),
                (v @ Value::Object(_), _) => self.pools(v, items, seen),
                (_, Some(n)) => self.table(n, items, seen),
                _ => {}
            },
            // Choices and groups of entries; "empty" and "dynamic" give nothing known.
            _ => {
                for c in e["children"].as_array().into_iter().flatten() {
                    self.entry(c, items, seen);
                }
            }
        }
    }

    /// An item tag's items (the tag's own file: what other mods add to it is not looked for).
    fn tag(&self, id: &str, items: &mut HashSet<String>, seen: &mut HashSet<String>) {
        if !seen.insert(format!("tag {id}")) {
            return;
        }
        let Some(j) = self.file(id, ITEM_TAG).and_then(|b| crate::game::jar::json(&b)) else { return };
        for v in j["values"].as_array().into_iter().flatten() {
            match v.as_str().or_else(|| v["id"].as_str()).unwrap_or("") {
                "" => {}
                n => match n.strip_prefix('#') {
                    Some(t) => self.tag(t, items, seen),
                    None => {
                        items.insert(full_id(n));
                    }
                },
            }
        }
    }

    /// A data file (a blueprint, a loot table, an item tag), where the game looks for it: for a blueprint the world's
    /// own first (saved with a structure block); the world's datapacks, the mods, the game. (When two of them have
    /// it, which one wins is the game's order of packs; here the first found. Another one's finds just do not match,
    /// and stay finds.)
    fn file(&self, id: &str, (folders, ext): Kind) -> Option<Vec<u8>> {
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
        // No way out of the folders: no "..", and no disk ("C:x", which `join` puts in place of the whole path on Windows).
        if !path.split('/').all(crate::game::scan::plain_name) || ns.contains(['/', '\\', '.']) {
            return None;
        }
        let inside: Vec<String> = folders.iter().map(|d| format!("data/{ns}/{d}/{path}.{ext}")).collect();
        if ext == "nbt" {
            for d in folders {
                if let Ok(b) = std::fs::read(self.world.join("generated").join(ns).join(d).join(format!("{path}.nbt"))) {
                    return Some(b);
                }
            }
        }
        for pack in std::fs::read_dir(self.world.join("datapacks")).into_iter().flatten().flatten().map(|e| e.path()) {
            let got = if pack.is_dir() { inside.iter().find_map(|n| std::fs::read(pack.join(n)).ok()) } else { self.zipped(&pack, &inside) };
            if got.is_some() {
                return got;
            }
        }
        let jars = self.mods.get(ns).into_iter().flatten().chain(self.game.as_ref().filter(|_| ns == "minecraft"));
        jars.into_iter().find_map(|j| self.zipped(j, &inside))
    }

    /// A file of a jar or zip, from its listing (made the first time; the game's jar lists tens of thousands of
    /// files, and opening it for each blueprint would read all of them every time).
    fn zipped(&self, path: &Path, names: &[String]) -> Option<Vec<u8>> {
        let have = self.jars.lock().ok()?.iter().any(|l| l.path == path);
        if !have {
            let l = Listing::of(path);
            self.jars.lock().ok()?.push(l);
        }
        let jars = self.jars.lock().ok()?;
        let l = jars.iter().find(|l| l.path == path)?;
        let at = names.iter().find_map(|n| l.entries.binary_search_by_key(&chunk::block_sign(n), |e| e.0).ok())?;
        let stored = l.entries[at].1;
        drop(jars);
        crate::game::jar::read_stored(path, &stored)
    }
}

/// Where the data files a blueprint check reads (blueprints, loot tables, item tags) lie in one jar or zip: the name's
/// `chunk::block_sign` and where its bytes are, by name.
struct Listing {
    path: PathBuf,
    entries: Vec<(u64, crate::game::jar::Stored)>,
}

impl Listing {
    fn of(path: &Path) -> Listing {
        let wanted = ["/structure/", "/structures/", "/loot_table/", "/loot_tables/", "/tags/item/", "/tags/items/"];
        let found = crate::game::jar::stored(path, 64 << 20, |name| name.starts_with("data/") && wanted.iter().any(|w| name.contains(w)));
        let mut entries: Vec<(u64, crate::game::jar::Stored)> = found.into_iter().map(|(name, s)| (chunk::block_sign(&name), s)).collect();
        entries.sort_unstable_by_key(|e| e.0);
        entries.shrink_to_fit();
        Listing { path: path.to_path_buf(), entries }
    }
}

/// Blueprints are gzipped NBT (a few are saved plain).
fn gunzip(b: &[u8]) -> Option<Vec<u8>> {
    if !b.starts_with(&[0x1f, 0x8b]) {
        return Some(b.to_vec());
    }
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(b).take((64 << 20) + 1).read_to_end(&mut out).ok()?;
    (out.len() <= 64 << 20).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file, gzip};

    #[test]
    fn turns_and_mirrors() {
        for turn in 0..4 {
            for mirror in 0..3 {
                let p = Piece { bb: [0; 6], at: None, turn, mirror, ground: false, blueprints: Vec::new() };
                for q in [[1, 2, 3], [-4, 0, 7], [0, 0, 0]] {
                    assert_eq!(p.back(p.turned(q)), q, "{turn} {mirror}");
                }
            }
        }
        // Clockwise, as the game does it: +x goes to +z, +z to -x.
        let p = Piece { bb: [0; 6], at: None, turn: 1, mirror: 0, ground: false, blueprints: Vec::new() };
        assert_eq!((p.turned([1, 0, 0]), p.turned([0, 0, 1])), ([0, 0, 1], [-1, 0, 0]));
    }

    /// A chunk at (0, 0) as the game writes it (`chunk::tests::chunk_118`: a block of diamond at (3, 10, 4)), with
    /// block entities and the structures over it; players spent a minute near it (where nobody came, a player's traces
    /// do not count at all: `chunk::by_players`).
    fn chunk(entities: Vec<V<'static>>, refs: Vec<(&'static str, V<'static>)>) -> Vec<u8> {
        chunk_with(1200, entities, refs)
    }

    fn chunk_with(ticks: i64, entities: Vec<V<'static>>, refs: Vec<(&'static str, V<'static>)>) -> Vec<u8> {
        let structures = V::C(vec![("References", V::C(refs)), ("starts", V::C(vec![]))]);
        crate::world::chunk::tests::chunk_118(ticks, "minecraft:full", true, vec![("block_entities", V::List(10, entities)), ("structures", structures)])
    }

    fn container(id: &'static str, [x, y, z]: [i32; 3], things: &[(&'static str, i32)]) -> V<'static> {
        let items = things.iter().enumerate().map(|(k, (id, n))| V::C(vec![("Slot", V::B(k as i8)), ("id", V::S(id)), ("count", V::I(*n))])).collect();
        V::C(vec![("id", V::S(id)), ("x", V::I(x)), ("y", V::I(y)), ("z", V::I(z)), ("Items", V::List(10, items))])
    }

    fn chest(at: [i32; 3], bread: i32) -> V<'static> {
        container("minecraft:chest", at, &[("minecraft:bread", bread)])
    }

    /// The game's own blueprints since 26.3 name their blocks by `id` (`{id, properties}`), the older ones by `Name`:
    /// the diamond each puts is known either way.
    #[test]
    fn blueprints_of_both_palettes() {
        for (key, props) in [("id", "properties"), ("Name", "Properties")] {
            let pos = |x: i32, y: i32, z: i32| ("pos", V::List(3, vec![V::I(x), V::I(y), V::I(z)]));
            let blocks = V::List(10, vec![V::C(vec![pos(0, 0, 0), ("state", V::I(0))]), V::C(vec![pos(1, 2, 3), ("state", V::I(1))])]);
            let palette = V::List(10, vec![V::C(vec![(key, V::S("minecraft:grass_block")), (props, V::C(vec![("snowy", V::S("false"))]))]), V::C(vec![(key, V::S("minecraft:diamond_block"))])]);
            let p = Parsed::of(&file(V::C(vec![("size", V::List(3, vec![V::I(2), V::I(3), V::I(4)])), ("palette", palette), ("blocks", blocks)]))).unwrap();
            assert_eq!(p.finds, vec![([1, 2, 3], chunk::block_sign("minecraft:diamond_block"))], "{key}");
        }
    }

    /// A tower of a made-up mod in a made-up world: its blueprint (in the mod's jar) puts a block of diamond, a
    /// chest of bread and a barrel filled from a loot table; the tower stands turned clockwise and starts in a chunk
    /// of another region file. What lies where the blueprint puts it is no find; the barrel opened with only what its
    /// table gives, or emptied, is a sign a player was there; the chest with other things in it, the barrel with a
    /// sword in it, a chest in another place, or the tower's blueprint not found, are finds.
    #[test]
    fn what_a_blueprint_puts_is_no_find() {
        let w = crate::testkit::temp("blueprints");
        let dim = w.join("dimensions/minecraft/overworld");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        // The blueprint, 4 × 5 × 8: the diamond at (1, 2, 6), the chest at (1, 1, 4) with three bread, the barrel at
        // (2, 1, 4).
        let pos = |x: i32, y: i32, z: i32| ("pos", V::List(3, vec![V::I(x), V::I(y), V::I(z)]));
        let barrel = V::C(vec![("id", V::S("minecraft:barrel")), ("LootTable", V::S("towers:chests/tower"))]);
        let blocks = V::List(10, vec![
            V::C(vec![pos(1, 2, 6), ("state", V::I(1))]),
            V::C(vec![pos(1, 1, 4), ("state", V::I(2)), ("nbt", chest([0, 0, 0], 3))]),
            V::C(vec![pos(2, 1, 4), ("state", V::I(3)), ("nbt", barrel)]),
            V::C(vec![pos(0, 0, 0), ("state", V::I(0))]),
        ]);
        let palette = V::List(10, ["minecraft:stone", "minecraft:diamond_block", "minecraft:chest", "minecraft:barrel"].into_iter().map(|n| V::C(vec![("Name", V::S(n))])).collect());
        let blueprint = gzip(&file(V::C(vec![("size", V::List(3, vec![V::I(4), V::I(5), V::I(8)])), ("palette", palette), ("blocks", blocks), ("DataVersion", V::I(5023))])));
        // Its loot table: bread, the items of a tag (with a tag in it), and another table (a stick) that names the
        // first one again.
        let jar = w.join("tower.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
        for (name, bytes) in [
            ("data/towers/structure/tower.nbt", blueprint),
            ("data/towers/loot_table/chests/tower.json", br#"{"pools": [{"rolls": 2, "entries": [{"type": "minecraft:item", "name": "minecraft:bread"}, {"type": "minecraft:tag", "name": "towers:food", "expand": true}, {"type": "minecraft:alternatives", "children": [{"type": "minecraft:loot_table", "value": "towers:chests/more"}]}]}]}"#.to_vec()),
            ("data/towers/loot_table/chests/more.json", br#"{"pools": [{"entries": [{"type": "item", "name": "stick"}, {"type": "minecraft:loot_table", "value": "towers:chests/tower"}]}]}"#.to_vec()),
            ("data/towers/tags/item/food.json", br##"{"values": ["minecraft:apple", "#towers:sweets"]}"##.to_vec()),
            ("data/towers/tags/item/sweets.json", br#"{"values": [{"id": "minecraft:cookie", "required": false}]}"#.to_vec()),
        ] {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut z, &bytes).unwrap();
        }
        z.finish().unwrap();
        let bp = Blueprints::new(&w, None, [("towers".to_string(), vec![jar])].into());
        // Turned clockwise, the blueprint's (x, y, z) is at corner + (-z, y, x): the diamond's (1, 2, 6) at
        // (3, 10, 4) puts the corner at (9, 8, 3), the chest's (1, 1, 4) at (5, 9, 4), the barrel's (2, 1, 4) at
        // (5, 9, 5). The box: x 2..=9, y 8..=12, z 3..=6.
        let tower = |template: &'static str, at: [i32; 3], ground: bool| {
            let element = vec![("element_type", V::S("minecraft:single_pool_element")), ("location", V::S(template)), ("projection", V::S(if ground { "terrain_matching" } else { "rigid" }))];
            let piece = V::C(vec![
                ("id", V::S("minecraft:jigsaw")),
                ("BB", V::Ints(vec![2, 8, 3, 9, 12, 6])),
                ("PosX", V::I(at[0])),
                ("PosY", V::I(at[1])),
                ("PosZ", V::I(at[2])),
                ("rotation", V::S("clockwise_90")),
                ("pool_element", V::C(element)),
            ]);
            let start = V::C(vec![("id", V::S("towers:tower")), ("Children", V::List(10, vec![piece]))]);
            let c = file(V::C(vec![("DataVersion", V::I(5023)), ("structures", V::C(vec![("starts", V::C(vec![("towers:tower", start)])), ("References", V::C(vec![]))]))]));
            // It starts in chunk (-1, 0): the last chunk of the first row of region (-1, 0).
            std::fs::write(dim.join("region/r.-1.0.mca"), crate::world::region::tests::region(&[(31, 2, crate::world::region::tests::zlib(&c), 1)])).unwrap();
        };
        let here = || vec![("towers:tower", V::Longs(vec![(-1i32 as u32) as i64]))];
        let finds = |c: Vec<u8>| {
            std::fs::write(dim.join("region/r.0.0.mca"), crate::world::region::tests::region(&[(0, 2, crate::world::region::tests::zlib(&c), 1)])).unwrap();
            let a = crate::world::cut::Area::scan(&dim, 0, 0, Some(&bp), |_, _, _, _| {});
            let without = crate::world::cut::Area::scan(&dim, 0, 0, None, |_, _, _, _| {});
            let items = if without.inhabited[0] > 0 { chunk::ITEMS } else { 0 };
            assert_eq!(without.finds[0] & !chunk::OPENED, chunk::DIAMOND | items, "not looked at: every find counts");
            a.finds[0]
        };
        tower("towers:tower", [9, 8, 3], false);
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 3)], here())), 0, "both as the blueprint puts them");
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 2)], here())), chunk::ITEMS, "a bread taken: other things");
        assert_eq!(finds(chunk(vec![chest([5, 9, 5], 3)], here())), chunk::ITEMS, "another place: a barrel's");
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 3)], vec![])), chunk::DIAMOND | chunk::ITEMS, "no structure over it");
        let loot = container("minecraft:barrel", [5, 9, 5], &[("minecraft:bread", 2), ("minecraft:apple", 1), ("minecraft:cookie", 5), ("minecraft:stick", 1)]);
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 3), loot], here())), chunk::OPENED, "looted: only what its table gives");
        let emptied = container("minecraft:barrel", [5, 9, 5], &[]);
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 3), emptied], here())), chunk::OPENED, "looted to the last thing");
        let sword = container("minecraft:barrel", [5, 9, 5], &[("minecraft:bread", 2), ("minecraft:diamond_sword", 1)]);
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 3), sword], here())), chunk::ITEMS, "a player's sword in it");
        // Where nobody came near, the barrel filled from its table (as some mods do when they build) is no trace, nor is
        // one with things the table does not give: a player could not have put them there.
        let loot = container("minecraft:barrel", [5, 9, 5], &[("minecraft:bread", 2), ("minecraft:apple", 1)]);
        let sword = container("minecraft:barrel", [5, 9, 5], &[("minecraft:diamond_sword", 1)]);
        assert_eq!(finds(chunk_with(0, vec![chest([5, 9, 4], 3), loot], here())), 0);
        assert_eq!(finds(chunk_with(0, vec![chest([5, 9, 4], 3), sword], vec![])), chunk::DIAMOND, "nor without a structure: the diamond stays a find");
        // The place saved with the piece off (turned around another point): its box still puts it right.
        tower("towers:tower", [7, 8, 1], false);
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 3)], here())), 0);
        // Laid on the ground, a column may be higher or lower than in the blueprint: only x and z must match.
        assert_eq!(finds(chunk(vec![chest([5, 11, 4], 3)], here())), chunk::ITEMS, "a fixed piece: not there");
        tower("towers:tower", [9, 8, 3], true);
        assert_eq!(finds(chunk(vec![chest([5, 11, 4], 3)], here())), 0, "on the ground: the same column");
        // A blueprint that is not there: everything counts.
        tower("towers:gone", [9, 8, 3], false);
        assert_eq!(finds(chunk(vec![chest([5, 9, 4], 3)], here())), chunk::DIAMOND | chunk::ITEMS);
        let _ = std::fs::remove_dir_all(&w);
    }
}
