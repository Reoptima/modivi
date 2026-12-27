//! A world's data packs as the game stacks them (26.3, `PackRepository`, `MultiPackResourceManager`): the game's own, the
//! feature packs the world turned on, each mod's (a jar's own and those packed in it), the packs mods carry for the player
//! to turn on, and the world's own `datapacks`, in the order the world keeps (`level.dat`, `DataPacks.Enabled`, the first
//! at the bottom). A file is the topmost pack's; a tag is put together from the bottom up. Only the kinds asked for (`Kinds`)
//! are listed, and a file is read when it is asked for.

use super::table::Data;
use crate::game::jar::{self, Format, Stored};
use crate::world::nbt::{self, Tag};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A mod as packs know it: its id names its pack.
#[derive(Clone, Debug, PartialEq)]
pub struct Mod {
    pub id: String,
    pub path: PathBuf,
}

/// The kinds of files listed, under `data/<namespace>/`; and of tags, under `data/<namespace>/tags/`. `format`: the game's
/// format of data packs, for the parts of a pack that are for some games alone (its overlays); none, they are left out.
#[derive(Clone, Copy)]
pub struct Kinds {
    pub files: &'static [&'static str],
    pub tags: &'static [&'static str],
    pub format: Option<Format>,
}

/// What loot, trades and enchanting read; the format is the game's (`Packs::new`).
const LOOT: Kinds = Kinds {
    files: &[
        "loot_table", "predicate", "item_modifier", "context_int_provider", "context_float_provider", "enchantment", "instrument", "trade_set",
        "villager_trade", "worldgen/biome", "loot_modifiers",
    ],
    tags: &[
        "item", "enchantment", "instrument", "potion", "villager_trade", "loot_table", "predicate", "item_modifier", "context_int_provider",
        "context_float_provider", "worldgen/biome",
    ],
    format: None,
};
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
fn wanted(rest: &str, kinds: Kinds) -> bool {
    let Some((ns, path)) = rest.split_once('/') else { return false };
    if ns.is_empty() || !rest.ends_with(".json") {
        return false;
    }
    let (path, kinds) = match path.strip_prefix("tags/") {
        Some(t) => (t, kinds.tags),
        None => (path, kinds.files),
    };
    kinds.iter().any(|k| path.strip_prefix(k).is_some_and(|r| r.starts_with('/')))
}

/// Where a pack's files are.
enum From {
    Zip(PathBuf),
    Dir(PathBuf), // the pack's folder
    Kept,         // read already: a jar packed in another
}

enum Spot {
    Zip(Stored),
    File(Arc<str>), // the folder of the pack `data/` is in ("", an overlay's "new/")
    Kept(Arc<[u8]>),
}

/// One pack: its files by their names under `data/` (`minecraft/loot_table/chests/igloo_chest.json`).
/// A pack's files: each path in it, and where its bytes are.
type Files = Vec<(Box<str>, Spot)>;

struct Layer {
    name: String,
    of: String, // the mod whose jar it is in (of one packed in another, the outer's), else its own name
    from: From,
    files: Files,
}

impl Layer {
    fn new(name: &str, of: &str, from: From, mut files: Files) -> Layer {
        files.sort_by(|a, b| a.0.cmp(&b.0));
        files.dedup_by(|a, b| a.0 == b.0);
        files.shrink_to_fit();
        Layer { name: name.to_string(), of: of.to_string(), from, files }
    }

    fn find(&self, name: &str) -> Option<&Spot> {
        self.files.binary_search_by(|f| (*f.0).cmp(name)).ok().map(|i| &self.files[i].1)
    }

    fn read(&self, name: &str) -> Option<Vec<u8>> {
        match (&self.from, self.find(name)?) {
            (From::Zip(p), Spot::Zip(s)) => jar::read_stored(p, s),
            (From::Dir(d), Spot::File(part)) => {
                let path = d.join(format!("{part}data")).join(name);
                std::fs::metadata(&path).ok().filter(|m| m.len() <= FILE)?;
                std::fs::read(path).ok()
            }
            (_, Spot::Kept(b)) => Some(b.to_vec()),
            _ => None,
        }
    }
}

/// The parts of a pack for a game with data packs of format `game` (`overlays` in its `pack.mcmeta`): folders beside its
/// `data/`, each over what is before it. 1.20.2 was the first to read them, 1.21.9 to read them by the first and last format.
fn overlays(meta: &[u8], game: Format) -> Vec<String> {
    const FIRST: u32 = 18;
    const BOUNDS: u32 = 82;
    let Some(j) = jar::json(meta).filter(|_| game.0 >= FIRST) else { return Vec::new() };
    let entries = j["overlays"]["entries"].as_array().map_or(&[][..], Vec::as_slice);
    let here = |e: &&Value| {
        let f = jar::formats(e);
        let bounds = f.least.zip(f.most).filter(|_| game.0 >= BOUNDS);
        bounds.or(f.many).is_some_and(|(least, most)| least <= game && game <= most)
    };
    entries.iter().filter(here).filter_map(|e| e["directory"].as_str()).filter(|d| part(d)).map(|d| format!("{d}/")).collect()
}

/// Whether an overlay's folder is named as the game lets it be: one name, no way out of the pack.
fn part(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

/// A pack's files with those of its parts for this game over them, each over the one before (`overlays`).
fn laid(mut files: Files, parts: impl Iterator<Item = Files>) -> Files {
    for top in parts {
        let names: HashSet<&str> = top.iter().map(|f| &*f.0).collect();
        files.retain(|f| !names.contains(&*f.0));
        files.extend(top);
    }
    files
}

/// What one jar holds that packs are made of: its packs' files by where `data/` is in it (`""`, `resourcepacks/<name>/`,
/// `data/minecraft/datapacks/<name>/`; and `<part>/` after any of these: a part not for this game), the jars packed in it,
/// and the things it has (`assets/<ns>/items/`).
#[derive(Default)]
struct Listed {
    packs: HashMap<String, Files>,
    nested: Vec<(String, Stored)>,
    items: Vec<String>,
}

fn list(path: &Path, kinds: Kinds) -> Listed {
    let mut out = Listed::default();
    let mut metas = Vec::new();
    let found = jar::stored(path, NESTED, |n| {
        n.ends_with(".json") && (n.starts_with("assets/") && n.contains("/items/") || split(n).is_some_and(|(_, rest)| wanted(rest, kinds)))
            || (n.starts_with("META-INF/jars/") || n.starts_with("META-INF/jarjar/")) && n.ends_with(".jar")
            || n.strip_suffix(META).is_some_and(|at| at.is_empty() || carried(at))
    });
    for (n, s) in found {
        if n.starts_with("META-INF/") {
            out.nested.push((n, s));
        } else if let Some(at) = n.strip_suffix(META) {
            metas.push((at.to_string(), s));
        } else if let Some(item) = n.strip_prefix("assets/").and_then(|r| r.strip_suffix(".json")).and_then(|r| r.split_once("/items/")) {
            out.items.push(format!("{}:{}", item.0, item.1));
        } else if let Some((prefix, rest)) = split(&n)
            && s.size as u64 <= FILE
            && wanted(rest, kinds)
        {
            out.packs.entry(prefix.to_string()).or_default().push((rest.into(), Spot::Zip(s)));
        }
    }
    for (at, s) in metas {
        // Read only for a pack with a folder beside its `data/`.
        let more = out.packs.keys().any(|k| k.strip_prefix(&at).and_then(|r| r.strip_suffix('/')).is_some_and(part));
        let Some(meta) = kinds.format.filter(|_| more && s.size as u64 <= FILE).zip(jar::read_stored(path, &s)) else { continue };
        let own = out.packs.remove(&at).unwrap_or_default();
        let files = laid(own, overlays(&meta.1, meta.0).iter().filter_map(|o| out.packs.remove(&format!("{at}{o}"))));
        out.packs.insert(at, files);
    }
    out
}

const META: &str = "pack.mcmeta";

/// Where 1.12, the first with advancements, keeps them: beside the pictures, `assets/<namespace>/advancements/`.
const OLD: &str = "/advancements/";

/// Whether a name in a jar is in a pack it carries: a mod's for the player to turn on, a feature pack of the game.
fn carried(n: &str) -> bool {
    n.starts_with("resourcepacks/") || n.starts_with("data/minecraft/datapacks/")
}

/// A name in a jar: where the `data/` it is in is (a pack's, or a part's of one), and the name under it.
fn split(n: &str) -> Option<(&str, &str)> {
    if carried(n) && let Some(at) = n.find("/data/") {
        return Some((&n[..at + 1], &n[at + 6..]));
    }
    let own = n.strip_prefix("data/").or_else(|| n.strip_prefix("assets/").filter(|r| r.contains(OLD))).map(|r| ("", r));
    own.or_else(|| n.split_once("/data/").filter(|(d, _)| part(d)).map(|(d, rest)| (&n[..d.len() + 1], rest)))
}

/// A jar packed in another, read whole: its mod's id and its pack's files.
fn nested(outer: &Path, s: &Stored, kinds: Kinds, kept: &mut usize) -> Option<(String, Files)> {
    let bytes = jar::read_stored(outer, s)?;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let all: Vec<String> = z.file_names().flatten().filter(|n| split(n).is_some_and(|(_, r)| wanted(r, kinds))).map(|n| n.into_owned()).collect();
    if all.is_empty() {
        return None;
    }
    let over = kinds.format.zip(jar::entry(&mut z, META)).map(|(game, b)| overlays(&b, game)).unwrap_or_default();
    // Each file of the pack, and its name in the jar: a part's over what is before it.
    let mut names: BTreeMap<&str, &str> = BTreeMap::new();
    for at in std::iter::once("").chain(over.iter().map(String::as_str)) {
        names.extend(all.iter().filter_map(|n| split(n).filter(|s| s.0 == at).map(|(_, rest)| (rest, n.as_str()))));
    }
    let mut l = crate::game::model::Local::default();
    jar::read_mod(&mut z, &mut l, 0, 0, "");
    let mut files = Vec::new();
    for (rest, n) in names {
        let Some(b) = jar::entry(&mut z, n).filter(|b| b.len() as u64 <= FILE) else { continue };
        *kept += b.len();
        if *kept > KEPT {
            break;
        }
        files.push((rest.into(), Spot::Kept(b.into())));
    }
    (!l.id.is_empty() && !files.is_empty()).then_some((l.id, files))
}

/// A world's own data pack: a folder or a zip.
fn own(path: &Path, kinds: Kinds) -> Option<(From, Files)> {
    if path.is_dir() {
        let part = |part: &str| {
            let mut files = Vec::new();
            walk(&path.join(format!("{part}data")), "", (&part.into(), kinds), &mut files, 0);
            files
        };
        // The small file of its name and formats: read whole.
        let meta = kinds.format.zip(std::fs::File::open(path.join(META)).ok().and_then(|f| {
            let mut b = Vec::new();
            std::io::Read::read_to_end(&mut std::io::Read::take(f, 1 << 20), &mut b).ok().map(|_| b)
        }));
        let over = meta.map(|(game, b)| overlays(&b, game)).unwrap_or_default();
        return Some((From::Dir(path.to_path_buf()), laid(part(""), over.iter().map(|o| part(o)))));
    }
    let mut l = list(path, kinds);
    Some((From::Zip(path.to_path_buf()), l.packs.remove("")?))
}

fn walk(dir: &Path, at: &str, (part, kinds): (&Arc<str>, Kinds), out: &mut Files, deep: usize) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(kind) = e.file_type() else { continue };
        let name = format!("{at}{}", e.file_name().to_string_lossy());
        if kind.is_dir() && deep < 16 {
            walk(&e.path(), &format!("{name}/"), (part, kinds), out, deep + 1);
        } else if kind.is_file() && wanted(&name, kinds) && out.len() < 200_000 {
            out.push((name.into(), Spot::File(part.clone())));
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
    /// The packs of `world`, stacked as the game stacks them, for loot, trades and enchanting; `format`: of the game's data
    /// packs (`Kinds`). None without the game's jar.
    pub fn new(game: &Path, format: Option<Format>, mods: &[Mod], world: &Path) -> Option<Packs> {
        Packs::of(game, mods, world, Kinds { format, ..LOOT })
    }

    /// The same for the kinds of files asked for.
    pub fn of(game: &Path, mods: &[Mod], world: &Path, kinds: Kinds) -> Option<Packs> {
        let mut g = list(game, kinds);
        let mut layers = vec![Layer::new("vanilla", "vanilla", From::Zip(game.to_path_buf()), g.packs.remove("")?)];
        let mut items = std::mem::take(&mut g.items);
        // Each mod's pack, by its id: a jar's own, those packed in it.
        let mut by_id: HashMap<String, (String, From, Files)> = HashMap::new();
        let mut carried: HashMap<String, (PathBuf, HashMap<String, Files>)> = HashMap::new();
        let mut kept = 0;
        for m in mods {
            let mut l = list(&m.path, kinds);
            items.append(&mut l.items);
            for (_, s) in &l.nested {
                if let Some((id, files)) = nested(&m.path, s, kinds, &mut kept) {
                    by_id.entry(id).or_insert((m.id.clone(), From::Kept, files));
                }
            }
            if let Some(files) = l.packs.remove("") {
                by_id.insert(m.id.clone(), (m.id.clone(), From::Zip(m.path.clone()), files));
            }
            carried.insert(m.id.clone(), (m.path.clone(), l.packs));
        }
        items.sort();
        items.dedup();
        let (on, off) = enabled(world).unwrap_or_default();
        let mut placed: HashSet<String> = HashSet::new();
        let put = |layers: &mut Vec<Layer>, name: &str, of: &str, from: From, files: Files| {
            if !files.is_empty() {
                layers.push(Layer::new(name, of, from, files));
            }
        };
        // The mods' packs the world's lists do not name, by their ids.
        let rest = |by_id: &mut HashMap<String, (String, From, Files)>, layers: &mut Vec<Layer>| {
            let mut ids: Vec<String> = by_id.keys().filter(|id| !on.contains(id) && !off.contains(id)).cloned().collect();
            ids.sort();
            for id in ids {
                if let Some((of, from, files)) = by_id.remove(&id) {
                    put(layers, &id, &of, from, files);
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
                if let Some((from, files)) = own(&world.join("datapacks").join(f), kinds) {
                    put(&mut layers, id, id, from, files);
                }
            } else if let Some(files) = g.packs.remove(&format!("data/minecraft/datapacks/{id}/")) {
                put(&mut layers, id, id, From::Zip(game.to_path_buf()), files);
            } else if let Some((of, from, files)) = by_id.remove(mod_id) {
                put(&mut layers, id, &of, from, files);
            } else if let Some((ns, path)) = id.split_once(':')
                && let Some((jar, packs)) = carried.get_mut(ns)
                && let Some(files) = packs.remove(&format!("resourcepacks/{path}/"))
            {
                put(&mut layers, id, ns, From::Zip(jar.clone()), files);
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

    /// Every id of a kind, each with whose it is: the mod's (or the pack's) that has it lowest, what is over it only changes it.
    pub fn whose(&self, kind: &str) -> Vec<(String, &str)> {
        let mut seen = HashMap::new();
        for l in &self.layers {
            for f in &l.files {
                if let Some(id) = id_of(&f.0, kind) {
                    seen.entry(id).or_insert(l.of.as_str());
                }
            }
        }
        let mut out: Vec<(String, &str)> = seen.into_iter().collect();
        out.sort();
        out
    }

    /// Whether there is a thing of this id: a model of it in the game or a mod.
    pub fn is_thing(&self, id: &str) -> bool {
        self.items.binary_search_by(|i| i.as_str().cmp(id)).is_ok()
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
            self.is_thing(id)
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
pub(crate) mod tests {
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

    /// The parts of a pack for the game's format lie over the rest of it, each over the one before; those for others are not
    /// there. By the range before 1.21.9, by the first and last format since; none before 1.20.2.
    #[test]
    fn parts_of_a_pack_by_format() {
        let dir = crate::testkit::temp("loot-overlays");
        let (game, m) = (dir.join("game.jar"), dir.join("m.jar"));
        zip(&game, &[("data/minecraft/advancement/x.json", "0")]);
        let meta = r#"{"pack":{"pack_format":1,"description":""},"overlays":{"entries":[
            {"directory":"old","formats":[18,47]},
            {"directory":"wide","formats":{"min_inclusive":40,"max_inclusive":99},"min_format":40,"max_format":[99,1]},
            {"directory":"new","formats":[90,120],"min_format":90,"max_format":120},
            {"directory":"../out","formats":[1,200],"min_format":1,"max_format":200}]}}"#;
        let one = |d: &'static str| (format!("{d}data/m/advancement/a.json"), format!("\"{d}\""));
        let files: Vec<(String, String)> = ["", "old/", "wide/", "new/", "../out/"].map(one).into();
        let all: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).chain([("pack.mcmeta", meta), ("wide/data/m/advancement/b.json", "1")]).collect();
        zip(&m, &all);
        let mods = [Mod { id: "m".into(), path: m }];
        level_dat(&dir.join("world"), &["vanilla", "m"], &[]);
        let a = |format: Option<Format>| {
            let p = Packs::of(&game, &mods, &dir.join("world"), Kinds { files: &["advancement"], tags: &[], format }).unwrap();
            let text = String::from_utf8(p.bytes("advancement", "m:a").unwrap().1).unwrap();
            (text, p.bytes("advancement", "m:b").is_some())
        };
        assert_eq!(a(None), ("\"\"".into(), false), "the format is not known: the pack alone");
        assert_eq!(a(Some((15, 0))), ("\"\"".into(), false), "1.20.1 knows no parts");
        assert_eq!(a(Some((26, 0))), ("\"old/\"".into(), false));
        assert_eq!(a(Some((45, 0))), ("\"wide/\"".into(), true), "the later over the earlier");
        assert_eq!(a(Some((94, 1))), ("\"new/\"".into(), true));
        assert_eq!(a(Some((99, 1))), ("\"new/\"".into(), true));
        assert_eq!(a(Some((99, 2))), ("\"new/\"".into(), false), "past the last format, its second number told too");
    }

    /// Parts are read wherever a pack is: a mod's jar, a pack it carries for the player to turn on, a jar packed in it, a
    /// world's zip and folder. A file only a part has is there with the part alone.
    #[test]
    fn parts_in_every_kind_of_pack() {
        let dir = crate::testkit::temp("loot-parts");
        let game = dir.join("game.jar");
        zip(&game, &[("data/minecraft/loot_table/x.json", "0")]);
        let meta = r#"{"pack":{"description":""},"overlays":{"entries":[
            {"directory":"past","min_format":90,"max_format":100},
            {"directory":"now","min_format":100,"max_format":[121,0]},
            {"directory":"next","min_format":[121,1],"max_format":130}]}}"#;
        // One pack's files: a table in it and in every part, another in the parts alone.
        let pack = |at: &str, ns: &str| -> Vec<(String, String)> {
            let table = |part: &str, id: &str| (format!("{at}{part}data/{ns}/loot_table/{id}.json"), format!("\"{part}\""));
            let mut all = vec![(format!("{at}pack.mcmeta"), meta.to_string()), table("", "a")];
            all.extend(["past/", "now/", "next/"].iter().flat_map(|p| [table(p, "a"), table(p, "b")]));
            all
        };
        let write = |to: &Path, files: &[(String, String)]| zip(to, &files.iter().map(|(n, b)| (n.as_str(), b.as_str())).collect::<Vec<_>>());
        let inner = dir.join("inner.jar");
        write(&inner, &[pack("", "inner"), vec![("fabric.mod.json".into(), r#"{"id":"inner"}"#.into())]].concat());
        let m = dir.join("m.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&m).unwrap());
        let texts = [pack("", "m"), pack("resourcepacks/extra/", "extra")].concat().into_iter().map(|(n, b)| (n, b.into_bytes()));
        for (n, b) in texts.chain([("META-INF/jars/inner.jar".to_string(), std::fs::read(&inner).unwrap())]) {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut z, &b).unwrap();
        }
        z.finish().unwrap();
        let world = dir.join("world");
        level_dat(&world, &["vanilla", "m", "inner", "m:extra", "file/z.zip", "file/folder"], &[]);
        std::fs::create_dir_all(world.join("datapacks")).unwrap();
        write(&world.join("datapacks/z.zip"), &pack("", "z"));
        for (n, b) in pack("", "folder") {
            let to = world.join("datapacks/folder").join(n);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, b).unwrap();
        }
        let mods = [Mod { id: "m".into(), path: m }];
        let read = |format: Option<Format>| {
            let p = Packs::new(&game, format, &mods, &world).unwrap();
            assert_eq!(p.names(), ["vanilla", "m", "inner", "m:extra", "file/z.zip", "file/folder"]);
            let mut all: Vec<[Option<String>; 2]> = ["m", "inner", "extra", "z", "folder"]
                .map(|ns| ["a", "b"].map(|id| p.bytes("loot_table", &format!("{ns}:{id}")).map(|b| String::from_utf8(b.1).unwrap())))
                .into();
            all.dedup();
            assert_eq!(all.len(), 1, "every pack alike: {all:?}");
            all.remove(0)
        };
        let some = |s: &str| Some(format!("\"{s}\""));
        assert_eq!(read(Some((121, 0))), [some("now/"), some("now/")]);
        assert_eq!(read(Some((100, 1))), [some("now/"), some("now/")], "two are for it: the later lies over the earlier");
        assert_eq!(read(Some((95, 0))), [some("past/"), some("past/")]);
        assert_eq!(read(Some((140, 0))), [some(""), None], "none is for it: a table of the parts alone is not there");
        assert_eq!(read(None), [some(""), None]);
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
        let p = Packs::new(&game, None, &mods, &world).unwrap();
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
        assert_eq!(Packs::new(&game, None, &mods, &bare).unwrap().names(), ["vanilla", "a", "b", "c"]);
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
        let p = Packs::new(&game, None, &[], &dir).unwrap();
        assert_eq!(ids(p.tag("item", "minecraft:loop")), ["minecraft:x"]);
        assert_eq!(ids(p.tag("item", "minecraft:a")), ["minecraft:z", "minecraft:y"]);
        assert_eq!(ids(p.tag("item", "m:t0")).len(), DEEP + 1);
    }
}
