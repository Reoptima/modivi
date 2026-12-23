//! A world's data packs as the game stacks them (26.3, `PackRepository`, `MultiPackResourceManager`): the game's own, the
//! feature packs the world turned on, each mod's (a jar's own and those packed in it), the packs mods carry for the player
//! to turn on, and the world's own `datapacks`, in the order the world keeps (`level.dat`, `DataPacks.Enabled`, the first
//! at the bottom). A file is the topmost pack's; a tag is put together from the bottom up. Only the kinds loot, trades and
//! enchanting read are listed, and a file is read when it is asked for.

use super::table::Data;
use crate::game::jar::{self, Stored};
use crate::world::nbt::{self, Tag};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A mod as packs know it: its id names its pack.
#[derive(Clone, Debug, PartialEq)]
pub struct Mod {
    pub id: String,
    pub path: PathBuf,
}

/// The kinds of files read, under `data/<namespace>/`; and of tags, under `data/<namespace>/tags/`.
const KINDS: [&str; 11] = [
    "loot_table", "predicate", "item_modifier", "context_int_provider", "context_float_provider", "enchantment", "instrument", "trade_set",
    "villager_trade", "worldgen/biome", "loot_modifiers",
];
const TAG_KINDS: [&str; 11] = [
    "item", "enchantment", "instrument", "potion", "villager_trade", "loot_table", "predicate", "item_modifier", "context_int_provider",
    "context_float_provider", "worldgen/biome",
];
/// Kinds whose every id is a file of the packs: a tag's entry of none of them is not there.
const IN_FILES: [&str; 9] = ["enchantment", "instrument", "villager_trade", "trade_set", "loot_table", "predicate", "item_modifier", "worldgen/biome", "context_int_provider"];
/// No file read is near this big, nor a jar packed in another; nor do all of those, kept whole, come to more.
const FILE: u64 = 4 << 20;
const NESTED: u64 = 16 << 20;
const KEPT: usize = 32 << 20;
/// Nor are tags deeper, nor longer.
const DEEP: usize = 64;
const ENTRIES: usize = 8192;

/// Whether a file under `data/` is one that is read: `<namespace>/<kind>/<path>.json`.
fn wanted(rest: &str) -> bool {
    let Some((ns, path)) = rest.split_once('/') else { return false };
    if ns.is_empty() || !rest.ends_with(".json") {
        return false;
    }
    let (path, kinds) = match path.strip_prefix("tags/") {
        Some(t) => (t, &TAG_KINDS[..]),
        None => (path, &KINDS[..]),
    };
    kinds.iter().any(|k| path.strip_prefix(k).is_some_and(|r| r.starts_with('/')))
}

/// Where a pack's files are.
enum From {
    Zip(PathBuf),
    Dir(PathBuf), // the folder `data/` is in
    Kept,         // read already: a jar packed in another
}

enum Spot {
    Zip(Stored),
    File,
    Kept(Arc<[u8]>),
}

/// One pack: its files by their names under `data/` (`minecraft/loot_table/chests/igloo_chest.json`).
/// A pack's files: each path in it, and where its bytes are.
type Files = Vec<(Box<str>, Spot)>;

struct Layer {
    name: String,
    from: From,
    files: Files,
}

impl Layer {
    fn new(name: &str, from: From, mut files: Files) -> Layer {
        files.sort_by(|a, b| a.0.cmp(&b.0));
        files.dedup_by(|a, b| a.0 == b.0);
        files.shrink_to_fit();
        Layer { name: name.to_string(), from, files }
    }

    fn find(&self, name: &str) -> Option<&Spot> {
        self.files.binary_search_by(|f| (*f.0).cmp(name)).ok().map(|i| &self.files[i].1)
    }

    fn read(&self, name: &str) -> Option<Vec<u8>> {
        match (&self.from, self.find(name)?) {
            (From::Zip(p), Spot::Zip(s)) => jar::read_stored(p, s),
            (From::Dir(d), Spot::File) => {
                let path = d.join("data").join(name);
                std::fs::metadata(&path).ok().filter(|m| m.len() <= FILE)?;
                std::fs::read(path).ok()
            }
            (_, Spot::Kept(b)) => Some(b.to_vec()),
            _ => None,
        }
    }
}

/// What one jar holds that packs are made of: its packs' files by where `data/` is in it (`""`, `resourcepacks/<name>/`,
/// `data/minecraft/datapacks/<name>/`), the jars packed in it, and the things it has (`assets/<ns>/items/`).
#[derive(Default)]
struct Listed {
    packs: HashMap<String, Files>,
    nested: Vec<(String, Stored)>,
    items: Vec<String>,
}

fn list(path: &Path) -> Listed {
    let mut out = Listed::default();
    let found = jar::stored(path, NESTED, |n| {
        n.ends_with(".json") && (n.starts_with("data/") || n.starts_with("resourcepacks/") || n.starts_with("assets/") && n.contains("/items/"))
            || (n.starts_with("META-INF/jars/") || n.starts_with("META-INF/jarjar/")) && n.ends_with(".jar")
    });
    for (n, s) in found {
        if n.starts_with("META-INF/") {
            out.nested.push((n, s));
        } else if let Some(item) = n.strip_prefix("assets/").and_then(|r| r.strip_suffix(".json")).and_then(|r| r.split_once("/items/")) {
            out.items.push(format!("{}:{}", item.0, item.1));
        } else if let Some((prefix, rest)) = split(&n)
            && s.size as u64 <= FILE
            && wanted(rest)
        {
            out.packs.entry(prefix.to_string()).or_default().push((rest.into(), Spot::Zip(s)));
        }
    }
    out
}

/// A name in a jar: where its pack's `data/` is, and the name under it.
fn split(n: &str) -> Option<(&str, &str)> {
    if (n.starts_with("resourcepacks/") || n.starts_with("data/minecraft/datapacks/")) && let Some(at) = n.find("/data/") {
        return Some((&n[..at + 1], &n[at + 6..]));
    }
    n.strip_prefix("data/").map(|r| ("", r))
}

/// A jar packed in another, read whole: its mod's id and its pack's files.
fn nested(outer: &Path, s: &Stored, kept: &mut usize) -> Option<(String, Files)> {
    let bytes = jar::read_stored(outer, s)?;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let names: Vec<String> = z.file_names().flatten().filter(|n| n.strip_prefix("data/").is_some_and(wanted)).map(|n| n.into_owned()).collect();
    if names.is_empty() {
        return None;
    }
    let mut l = crate::game::model::Local::default();
    jar::read_mod(&mut z, &mut l, 0, 0, "");
    let mut files = Vec::new();
    for n in names {
        let Some(b) = jar::entry(&mut z, &n).filter(|b| b.len() as u64 <= FILE) else { continue };
        *kept += b.len();
        if *kept > KEPT {
            break;
        }
        files.push((n["data/".len()..].into(), Spot::Kept(b.into())));
    }
    (!l.id.is_empty() && !files.is_empty()).then_some((l.id, files))
}

/// A world's own data pack: a folder or a zip.
fn own(path: &Path) -> Option<(From, Files)> {
    if path.is_dir() {
        let mut files = Vec::new();
        walk(&path.join("data"), "", &mut files, 0);
        return Some((From::Dir(path.to_path_buf()), files));
    }
    let mut l = list(path);
    Some((From::Zip(path.to_path_buf()), l.packs.remove("")?))
}

fn walk(dir: &Path, at: &str, out: &mut Files, deep: usize) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(kind) = e.file_type() else { continue };
        let name = format!("{at}{}", e.file_name().to_string_lossy());
        if kind.is_dir() && deep < 16 {
            walk(&e.path(), &format!("{name}/"), out, deep + 1);
        } else if kind.is_file() && wanted(&name) && out.len() < 200_000 {
            out.push((name.into(), Spot::File));
        }
    }
}

/// The packs a world turned on, in their order, and those it turned off; none, it has no `level.dat`.
pub fn enabled(world: &Path) -> Option<(Vec<String>, Vec<String>)> {
    let b = nbt::gunzip_file(&world.join("level.dat"), 64 << 20)?;
    let t = nbt::read(&b)?;
    let packs = t.get("Data").and_then(|d| d.any(&["DataPacks", "data_packs"]));
    let ids = |k: &[&str]| -> Vec<String> { packs.and_then(|p| p.any(k)).map_or(&[][..], Tag::items).iter().filter_map(Tag::text).map(|t| t.into_owned()).collect() };
    Some((ids(&["Enabled", "enabled"]), ids(&["Disabled", "disabled"])))
}

/// Tags put together: being put together still (met in itself), or done (none: no pack has it).
enum Made {
    Busy,
    Done(Option<Arc<Vec<String>>>),
}

pub struct Packs {
    layers: Vec<Layer>,
    items: Vec<String>, // all things there are, by their models (`assets/<ns>/items/`), sorted
    tags: Mutex<HashMap<(String, String), Made>>,
    known: Mutex<HashMap<String, Arc<HashSet<String>>>>,
}

impl Packs {
    /// The packs of `world`, stacked as the game stacks them. None without the game's jar.
    pub fn new(game: &Path, mods: &[Mod], world: &Path) -> Option<Packs> {
        let mut g = list(game);
        let mut layers = vec![Layer::new("vanilla", From::Zip(game.to_path_buf()), g.packs.remove("")?)];
        let mut items = std::mem::take(&mut g.items);
        // Each mod's pack, by its id: a jar's own, those packed in it.
        let mut by_id: HashMap<String, (From, Files)> = HashMap::new();
        let mut carried: HashMap<String, (PathBuf, HashMap<String, Files>)> = HashMap::new();
        let mut kept = 0;
        for m in mods {
            let mut l = list(&m.path);
            items.append(&mut l.items);
            for (_, s) in &l.nested {
                if let Some((id, files)) = nested(&m.path, s, &mut kept) {
                    by_id.entry(id).or_insert((From::Kept, files));
                }
            }
            if let Some(files) = l.packs.remove("") {
                by_id.insert(m.id.clone(), (From::Zip(m.path.clone()), files));
            }
            carried.insert(m.id.clone(), (m.path.clone(), l.packs));
        }
        items.sort();
        items.dedup();
        let (on, off) = enabled(world).unwrap_or_default();
        let mut placed: HashSet<String> = HashSet::new();
        let put = |layers: &mut Vec<Layer>, name: &str, from: From, files: Files| {
            if !files.is_empty() {
                layers.push(Layer::new(name, from, files));
            }
        };
        // The mods' packs the world's lists do not name, by their ids.
        let rest = |by_id: &mut HashMap<String, (From, Files)>, layers: &mut Vec<Layer>| {
            let mut ids: Vec<String> = by_id.keys().filter(|id| !on.contains(id) && !off.contains(id)).cloned().collect();
            ids.sort();
            for id in ids {
                if let Some((from, files)) = by_id.remove(&id) {
                    put(layers, &id, from, files);
                }
            }
        };
        for id in &on {
            if id == "vanilla" || !placed.insert(id.clone()) {
                continue;
            }
            let mod_id = id.strip_prefix("mod/").unwrap_or(id);
            if let Some(f) = id.strip_prefix("file/") {
                // A name in the world's folder, none elsewhere: on Windows `join("C:x")` puts the whole path aside.
                if !crate::game::scan::plain_name(f) {
                    continue;
                }
                if let Some((from, files)) = own(&world.join("datapacks").join(f)) {
                    put(&mut layers, id, from, files);
                }
            } else if let Some(files) = g.packs.remove(&format!("data/minecraft/datapacks/{id}/")) {
                put(&mut layers, id, From::Zip(game.to_path_buf()), files);
            } else if let Some((from, files)) = by_id.remove(mod_id) {
                put(&mut layers, id, from, files);
            } else if let Some((ns, path)) = id.split_once(':')
                && let Some((jar, packs)) = carried.get_mut(ns)
                && let Some(files) = packs.remove(&format!("resourcepacks/{path}/"))
            {
                put(&mut layers, id, From::Zip(jar.clone()), files);
            } else if id == "fabric" || id == "mod_resources" {
                // All mods in one pack, as loaders before had it.
                rest(&mut by_id, &mut layers);
            }
        }
        // Mods come since the world was last played: on, after the others.
        rest(&mut by_id, &mut layers);
        Some(Packs { layers, items, tags: Mutex::default(), known: Mutex::default() })
    }

    /// Whether the game's own pack has files of a kind.
    pub fn game_has(&self, kind: &str) -> bool {
        let at = format!("minecraft/{kind}/");
        self.layers.first().is_some_and(|l| l.files.iter().any(|f| f.0.starts_with(&at)))
    }

    /// The ids of a kind one pack has.
    pub fn own(&self, pack: &str, kind: &str) -> Vec<String> {
        self.layers.iter().filter(|l| l.name == pack).flat_map(|l| l.files.iter().filter_map(|f| id_of(&f.0, kind))).collect()
    }

    /// Every file of a kind in every pack, with the pack's name: what is read of each, not only the topmost.
    pub fn each(&self, kind: &str) -> Vec<(&str, String, Value)> {
        let mut out = Vec::new();
        for l in &self.layers {
            for (n, _) in &l.files {
                if let Some(id) = id_of(n, kind)
                    && let Some(v) = l.read(n).and_then(|b| serde_json::from_slice(&b).ok())
                {
                    out.push((l.name.as_str(), id, v));
                }
            }
        }
        out
    }

    /// The packs, from the bottom: their names.
    #[cfg(test)]
    pub fn names(&self) -> Vec<&str> {
        self.layers.iter().map(|l| l.name.as_str()).collect()
    }

    /// The topmost pack that has a file, and its bytes.
    pub fn bytes(&self, kind: &str, id: &str) -> Option<(&str, Vec<u8>)> {
        let name = file_name(kind, id)?;
        self.layers.iter().rev().find(|l| l.find(&name).is_some()).and_then(|l| Some((l.name.as_str(), l.read(&name)?)))
    }

    /// The ids of a kind that are files of the packs.
    fn known(&self, kind: &str) -> Arc<HashSet<String>> {
        if let Some(k) = self.known.lock().ok().and_then(|k| k.get(kind).cloned()) {
            return k;
        }
        let all: Arc<HashSet<String>> = Arc::new(self.all(kind).into_iter().collect());
        if let Ok(mut k) = self.known.lock() {
            k.insert(kind.to_string(), all.clone());
        }
        all
    }

    /// Whether a pack has a file of a kind.
    pub fn has(&self, kind: &str, id: &str) -> bool {
        self.known(kind).contains(id)
    }

    /// Whether an entry of a tag is there: a file of a kind that is all files, a thing there is a model of. `required`: the
    /// game would not load the tag without it; where it is not known, it is taken to be there.
    fn there(&self, kind: &str, id: &str, required: bool) -> bool {
        if IN_FILES.contains(&kind) {
            self.known(kind).contains(id)
        } else if kind == "item" && !required {
            self.items.binary_search_by(|i| i.as_str().cmp(id)).is_ok()
        } else {
            true
        }
    }

    fn tag_in(&self, made: &mut HashMap<(String, String), Made>, kind: &str, id: &str, deep: usize) -> Option<Arc<Vec<String>>> {
        let key = (kind.to_string(), id.to_string());
        match made.get(&key) {
            Some(Made::Done(t)) => return t.clone(),
            Some(Made::Busy) => return None, // in itself: the game does not load it
            None if deep > DEEP => return None,
            None => {}
        }
        made.insert(key.clone(), Made::Busy);
        let name = file_name(&format!("tags/{kind}"), id);
        let mut out: Option<(Vec<String>, HashSet<String>)> = None;
        for l in &self.layers {
            let Some(b) = name.as_deref().and_then(|n| l.read(n)) else { continue };
            let Some(v) = serde_json::from_slice::<Value>(&b).ok() else { continue };
            let (list, seen) = out.get_or_insert_default();
            if v["replace"].as_bool() == Some(true) {
                list.clear();
                seen.clear();
            }
            for e in v["values"].as_array().into_iter().flatten().take(ENTRIES) {
                let (Some(e), required) = (e.as_str().or_else(|| e["id"].as_str()), e["required"].as_bool().unwrap_or(true)) else { continue };
                let ids: Vec<String> = match e.strip_prefix('#') {
                    Some(t) => super::table::id(t).and_then(|t| self.tag_in(made, kind, &t, deep + 1)).map(|t| t.to_vec()).unwrap_or_default(),
                    None => super::table::id(e).filter(|e| self.there(kind, e, required)).into_iter().collect(),
                };
                for id in ids {
                    if list.len() < ENTRIES && seen.insert(id.clone()) {
                        list.push(id);
                    }
                }
            }
        }
        let t = out.map(|o| Arc::new(o.0));
        made.insert(key, Made::Done(t.clone()));
        t
    }
}

/// The id of a file under `data/`, if it is of a kind.
fn id_of(name: &str, kind: &str) -> Option<String> {
    let (ns, rest) = name.split_once('/')?;
    let path = rest.strip_prefix(kind)?.strip_prefix('/')?.strip_suffix(".json")?;
    Some(format!("{ns}:{path}"))
}

/// A file's name under `data/`: `<namespace>/<kind>/<path>.json`.
fn file_name(kind: &str, id: &str) -> Option<String> {
    let (ns, path) = id.split_once(':')?;
    Some(format!("{ns}/{kind}/{path}.json"))
}

impl Data for Packs {
    /// A file the topmost pack has; one that is not JSON is read as `null`, which no kind is.
    fn json(&self, kind: &str, id: &str) -> Option<Value> {
        let (_, b) = self.bytes(kind, id)?;
        let s = String::from_utf8_lossy(&b);
        Some(serde_json::from_str(s.trim_start_matches('\u{feff}')).unwrap_or(Value::Null))
    }

    fn tag(&self, kind: &str, id: &str) -> Option<Arc<Vec<String>>> {
        let mut made = self.tags.lock().ok()?;
        self.tag_in(&mut made, kind, id, 0)
    }

    fn all(&self, kind: &str) -> Vec<String> {
        let mut out: Vec<String> = self.layers.iter().flat_map(|l| l.files.iter().filter_map(|f| id_of(&f.0, kind))).collect();
        out.sort();
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::zip;
    use crate::world::nbt::write::{V, file, gzip};

    /// A level.dat with only the packs turned on and off.
    pub(crate) fn level_dat(world: &Path, on: &[&str], off: &[&str]) {
        let list = |l: &[&str]| -> V<'static> { V::List(8, l.iter().map(|s| V::S(Box::leak(s.to_string().into_boxed_str()))).collect()) };
        let packs = V::C(vec![("Enabled", list(on)), ("Disabled", list(off))]);
        std::fs::create_dir_all(world).unwrap();
        std::fs::write(world.join("level.dat"), gzip(&file(V::C(vec![("Data", V::C(vec![("DataPacks", packs)]))])))).unwrap();
    }

    fn ids(t: Option<Arc<Vec<String>>>) -> Vec<String> {
        t.map_or_else(Vec::new, |t| t.to_vec())
    }

    /// The order a world keeps: the game, its feature pack, mods by the world's list, a mod's own pack the player turned on,
    /// the world's; a mod come since, last; one turned off, nowhere. A tag from the bottom up, `replace` and all.
    #[test]
    fn stacked_as_the_game_stacks() {
        let dir = crate::testkit::temp("loot-packs");
        let game = dir.join("game.jar");
        let table = |s: &str| format!(r#"{{"type":"minecraft:chest","pools":[],"random_sequence":"{s}"}}"#);
        zip(
            &game,
            &[
                ("data/minecraft/loot_table/chests/a.json", &table("game")),
                ("data/minecraft/loot_table/chests/b.json", &table("game")),
                ("data/minecraft/datapacks/trade_rebalance/data/minecraft/loot_table/chests/b.json", &table("rebalance")),
                ("data/minecraft/tags/enchantment/t.json", r#"{"values":["minecraft:e","minecraft:gone"]}"#),
                ("data/minecraft/enchantment/e.json", "{}"),
                ("data/minecraft/structure/x.nbt", ""),
                ("assets/minecraft/items/stick.json", "{}"),
            ],
        );
        let a = dir.join("a.jar");
        zip(
            &a,
            &[
                ("fabric.mod.json", r#"{"id":"a"}"#),
                ("data/minecraft/loot_table/chests/a.json", &table("a")),
                ("data/minecraft/tags/enchantment/t.json", r#"{"values":["a:e",{"id":"z:e","required":false}]}"#),
                ("data/a/enchantment/e.json", "{}"),
                ("data/minecraft/tags/item/i.json", r#"{"values":["minecraft:stick",{"id":"a:none","required":false},{"id":"minecraft:stick","required":false}]}"#),
                ("resourcepacks/extra/data/minecraft/loot_table/chests/b.json", &table("a extra")),
                ("resourcepacks/off/data/minecraft/loot_table/chests/a.json", &table("a off")),
            ],
        );
        let b = dir.join("b.jar");
        zip(&b, &[("fabric.mod.json", r#"{"id":"b"}"#), ("data/minecraft/loot_table/chests/a.json", &table("b")), ("data/minecraft/tags/enchantment/t.json", r##"{"replace":true,"values":["#minecraft:u","minecraft:e"]}"##), ("data/minecraft/tags/enchantment/u.json", r#"{"values":["a:e"]}"#)]);
        let c = dir.join("c.jar");
        zip(&c, &[("fabric.mod.json", r#"{"id":"c"}"#), ("data/minecraft/loot_table/chests/c.json", &table("c"))]);
        let world = dir.join("world");
        std::fs::create_dir_all(world.join("datapacks/mine/data/minecraft/loot_table/chests")).unwrap();
        std::fs::write(world.join("datapacks/mine/data/minecraft/loot_table/chests/c.json"), table("mine")).unwrap();
        std::fs::write(world.join("datapacks/mine/data/minecraft/loot_table/chests/bad.json"), "{ not json").unwrap();
        level_dat(&world, &["vanilla", "trade_rebalance", "b", "a", "a:extra", "file/mine"], &["a:off", "gone"]);
        let mods = [Mod { id: "a".into(), path: a }, Mod { id: "b".into(), path: b }, Mod { id: "c".into(), path: c }];
        let p = Packs::new(&game, &mods, &world).unwrap();
        assert_eq!(p.names(), ["vanilla", "trade_rebalance", "b", "a", "a:extra", "file/mine", "c"]);
        let by = |id: &str| p.json("loot_table", id).map(|v| v["random_sequence"].as_str().unwrap_or("").to_string());
        assert_eq!(
            [by("minecraft:chests/a"), by("minecraft:chests/b"), by("minecraft:chests/c"), by("minecraft:chests/none")],
            [Some("a".into()), Some("a extra".into()), Some("c".into()), None]
        );
        assert_eq!(p.json("loot_table", "minecraft:chests/bad"), Some(Value::Null));
        // b replaces the game's tag, a adds to it; an enchantment no pack has is not in it, a thing without a model only
        // where it may be left out.
        assert_eq!(ids(p.tag("enchantment", "minecraft:t")), ["a:e", "minecraft:e"]);
        assert_eq!(ids(p.tag("item", "minecraft:i")), ["minecraft:stick"]);
        assert_eq!(p.tag("item", "minecraft:none"), None);
        assert_eq!(p.all("enchantment"), ["a:e", "minecraft:e"]);
        // No level.dat: the mods by their ids, nothing turned on besides.
        let bare = dir.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        assert_eq!(Packs::new(&game, &mods, &bare).unwrap().names(), ["vanilla", "a", "b", "c"]);
    }

    /// A tag in itself, a long chain of them: no endless work, nothing from the loop.
    #[test]
    fn endless_tags() {
        let dir = crate::testkit::temp("loot-packs-loop");
        let game = dir.join("game.jar");
        let mut files: Vec<(String, String)> = vec![
            ("data/minecraft/tags/item/loop.json".into(), r##"{"values":["#minecraft:loop","minecraft:x"]}"##.into()),
            ("data/minecraft/tags/item/a.json".into(), r##"{"values":["#minecraft:b","minecraft:y"]}"##.into()),
            ("data/minecraft/tags/item/b.json".into(), r##"{"values":["#minecraft:a","minecraft:z"]}"##.into()),
        ];
        files.extend((0..300).map(|k| (format!("data/m/tags/item/t{k}.json"), format!(r##"{{"values":["#m:t{}","m:e{k}"]}}"##, k + 1))));
        zip(&game, &files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>());
        let p = Packs::new(&game, &[], &dir).unwrap();
        assert_eq!(ids(p.tag("item", "minecraft:loop")), ["minecraft:x"]);
        assert_eq!(ids(p.tag("item", "minecraft:a")), ["minecraft:z", "minecraft:y"]);
        assert_eq!(ids(p.tag("item", "m:t0")).len(), DEEP + 1);
    }
}
