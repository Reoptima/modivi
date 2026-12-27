//! The world's map: the dimensions of a world, block colours from the textures of the game and of the mods (read
//! from their jars), region tiles drawn in background threads, and the visible part put together into one picture.
//!
//! Light on memory: a region's tile is kept at five sizes (32 to 512 pixels); the smallest of every region read
//! stays while the window is open (4 KB each), the bigger ones only for what was looked at last, within a budget.
//! Nothing is written to the disk, and everything is let go when the window closes.

use crate::world::chunk;
use crate::world::structures::Blueprints;
use crate::world::cut::{self, Area};
use eframe::egui::Color32;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// A dimension with land: its id and its folder (with `region`, and maybe `entities` and `poi`).
#[derive(Clone, Debug, PartialEq)]
pub struct Dim {
    pub id: String,
    pub dir: PathBuf,
    pub regions: Vec<(i32, i32)>,
    pub bytes: u64, // of its land (`land_bytes`)
}

/// A dimension's land on the disk, as the world's window and «Место на диске» count it: all in its `region`,
/// `entities` and `poi` folders (`cut::FOLDERS`, the three a trim changes).
pub fn land_bytes(dir: &Path) -> u64 {
    cut::FOLDERS.iter().map(|f| crate::game::changes::size_of(&dir.join(f)).0).sum()
}

/// The dimensions of a world, the Overworld first: the 26.1+ layout (`dimensions/<namespace>/<path>/region`),
/// and the one before (`region`, `DIM-1/region`, `DIM1/region`, mods' `DIM<n>` and `dimensions/…`).
pub fn dims(world: &Path) -> Vec<Dim> {
    let mut out = Vec::new();
    let mut add = |id: String, dir: PathBuf| {
        let files = crate::world::region::files(&dir.join("region"));
        if !files.is_empty() && !out.iter().any(|d: &Dim| d.dir == dir) {
            let bytes = land_bytes(&dir);
            out.push(Dim { id, dir, regions: files.iter().map(|f| (f.0, f.1)).collect(), bytes });
        }
    };
    add(crate::world::marks::OVERWORLD.into(), world.to_path_buf());
    // dimensions/<namespace>/<path…>/region: the path may have folders of its own.
    fn walk(base: &Path, dir: &Path, depth: u8, add: &mut dyn FnMut(String, PathBuf)) {
        if depth > 4 {
            return;
        }
        if dir.join("region").is_dir()
            && let Ok(rel) = dir.strip_prefix(base)
        {
            let parts: Vec<String> = rel.iter().map(|p| p.to_string_lossy().into_owned()).collect();
            if parts.len() >= 2 {
                add(format!("{}:{}", parts[0], parts[1..].join("/")), dir.to_path_buf());
            }
        }
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) && e.file_name() != "region" {
                walk(base, &e.path(), depth + 1, add);
            }
        }
    }
    let base = world.join("dimensions");
    walk(&base, &base, 0, &mut add);
    for e in std::fs::read_dir(world).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(n) = name.strip_prefix("DIM").and_then(|n| n.parse::<i32>().ok()) else { continue };
        let id = match n {
            -1 => crate::world::marks::NETHER.to_string(),
            1 => crate::world::marks::END.to_string(),
            n => format!("dim{n}"),
        };
        add(id, e.path());
    }
    sort(&mut out);
    out
}

/// The dimensions of a server's world. Bukkit's servers (Spigot, Paper before 26.1) keep the Nether and the End in folders
/// of their own beside it, each with its part inside as a world would have it; one that changed hands may have both, and
/// then the one written last is played.
pub fn server_dims(world: &Path) -> Vec<Dim> {
    use crate::world::marks::{END, NETHER};
    let mut out = dims(world);
    let written = |d: &Dim| crate::world::region::files(&d.dir.join("region")).iter().filter_map(|f| crate::time::modified(&f.2)).max();
    for (id, end) in [(NETHER, "_nether"), (END, "_the_end")] {
        let mut name = world.file_name().unwrap_or_default().to_os_string();
        name.push(end);
        let Some(beside) = dims(&world.with_file_name(name)).into_iter().find(|d| d.id == id) else { continue };
        match out.iter_mut().find(|d| d.id == id) {
            Some(d) if written(d) >= written(&beside) => {}
            Some(d) => *d = beside,
            None => out.push(beside),
        }
    }
    sort(&mut out);
    out
}

/// The Overworld, the Nether and the End, then the mods' own by their ids.
fn sort(dims: &mut [Dim]) {
    let rank = |id: &str| [crate::world::marks::OVERWORLD, crate::world::marks::NETHER, crate::world::marks::END].iter().position(|d| *d == id).unwrap_or(3);
    dims.sort_by(|a, b| rank(&a.id).cmp(&rank(&b.id)).then_with(|| a.id.cmp(&b.id)));
}

/// Whether a world's land is kept only as the games before 1.2 kept it (McRegion: `region/r.<x>.<z>.mcr`), which the
/// map does not read: asked of a world that has no dimension the map can show.
pub fn old_format(world: &Path) -> bool {
    std::fs::read_dir(world.join("region")).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".mcr"))
}

/// Whether a player at block (x, y, z) is under the land, as minimap mods tell a cave: then the map starts cut at
/// their height, else on the land's top. A roof alone is not enough — in a house the sky is open a few steps away,
/// in a cave there is rock over every side. So the columns around are asked too (12 blocks off, 8 of them): their
/// own column and two in three of those that could be read must have something solid over the player's head.
pub fn underground(dim: &Path, x: i32, y: i32, z: i32) -> bool {
    const OFF: i32 = 12;
    if covered(dim, x, y, z) != Some(true) {
        return false;
    }
    let around: Vec<bool> = [(-OFF, -OFF), (0, -OFF), (OFF, -OFF), (-OFF, 0), (OFF, 0), (-OFF, OFF), (0, OFF), (OFF, OFF)].iter().filter_map(|&(dx, dz)| covered(dim, x + dx, y, z + dz)).collect();
    around.iter().filter(|&&c| c).count() * 3 >= around.len() * 2
}

/// Whether something solid is over block (x, y, z), leaves aside; None when its chunk cannot be read.
fn covered(dim: &Path, x: i32, y: i32, z: i32) -> Option<bool> {
    let (cx, cz) = (x >> 4, z >> 4);
    let dir = dim.join("region");
    let path = dir.join(format!("r.{}.{}.mca", cx >> 5, cz >> 5));
    let (Ok(slots), Ok(mut w)) = (crate::world::region::read_slots(&path), crate::world::region::Window::open(&path, Vec::new())) else { return None };
    let i = (cx & 31) as usize + 32 * (cz & 31) as usize;
    let bytes = crate::world::region::read_raw(&mut w, slots[i], &dir, cx, cz).ok().and_then(|r| crate::world::region::unpack(&r).ok())?;
    let tag = chunk::tree(&bytes)?;
    let mut names = chunk::Names::default();
    let b = chunk::read(&tag, &mut names).blocks?;
    Some((y + 2..=b.max_y()).any(|yy| {
        b.block((x & 15) as usize, yy, (z & 15) as usize).is_some_and(|id| {
            let n = &names.list[id as usize];
            let path = n.rsplit(':').next().unwrap_or("");
            !n.is_empty() && !AIR.contains(&path) && !path.contains("leaves")
        })
    }))
}

// ---------- block colours ----------

/// How a block shows on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Air,          // seen through
    Water(Color32),
    Solid(Color32),
}

/// The colours of blocks: from their top texture in the game's jar and in the mods' jars (blockstate, then model,
/// then texture, as the game finds it). Read once per block, kept while the window is open. With them, the
/// blueprints of structures from the same jars (`structures`).
pub struct Colors {
    game: Option<PathBuf>,
    mods: HashMap<String, Vec<PathBuf>>, // namespace -> the mod files that have it
    known: Mutex<HashMap<String, Look>>,
    vanilla: std::sync::OnceLock<Vanilla>,
    pub blueprints: Blueprints,
    pub biomes: Mutex<chunk::Names>,     // the biomes met, numbered (`Area::biome`)
    pub structures: Mutex<chunk::Names>, // the structures met, numbered (`Area::starts`)
    pub extras: std::sync::OnceLock<Vec<super::extra::Slot>>, // the slots mods add to a player's, read when first asked
    pub(super) tags: super::tags::Kept,                       // the jars' tags read so far (`tags.rs`)
}

/// What is read from the game's own jar, once: its blocks' models, its models, its textures' colours (mods' models
/// often build on the game's, and use its textures).
#[derive(Default)]
struct Vanilla {
    states: HashMap<String, String>, // block -> its first model
    models: HashMap<String, Value>,
    textures: HashMap<String, Color32>,
}

/// Grass, leaves and water have grey textures that the game colours by the biome: the colours of plains, the most
/// common ones.
pub(super) const GRASS: [u8; 3] = [0x91, 0xBD, 0x59];
pub(super) const FOLIAGE: [u8; 3] = [0x77, 0xAB, 0x2F];
pub(super) const WATER: [u8; 3] = [0x3F, 0x76, 0xE4];

/// How the game colours a block by its biome (its code says so, not the block's model): as grass, as leaves, as
/// water, or in a colour of its own wherever it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    Grass,
    Foliage,
    Water,
    Fixed([u8; 3]),
}

/// The game's blocks it colours by the biome.
pub fn tint_kind(name: &str) -> Option<Tint> {
    let n = name.strip_prefix("minecraft:").unwrap_or(name);
    Some(match n {
        "grass_block" | "short_grass" | "grass" | "tall_grass" | "fern" | "large_fern" | "potted_fern" | "sugar_cane" | "bush" => Tint::Grass,
        "oak_leaves" | "jungle_leaves" | "acacia_leaves" | "dark_oak_leaves" | "mangrove_leaves" | "vine" => Tint::Foliage,
        "spruce_leaves" => Tint::Fixed([0x61, 0x99, 0x61]),
        "birch_leaves" => Tint::Fixed([0x80, 0xA7, 0x55]),
        "lily_pad" => Tint::Fixed([0x20, 0x80, 0x30]),
        "water" | "bubble_column" | "water_cauldron" => Tint::Water,
        _ => return None,
    })
}

/// The colour a tinted block has in plains.
fn tint_of(name: &str) -> Option<[u8; 3]> {
    tint_kind(name).map(|t| match t {
        Tint::Grass => GRASS,
        Tint::Foliage => FOLIAGE,
        Tint::Water => WATER,
        Tint::Fixed(c) => c,
    })
}

const AIR: &[&str] = &["air", "cave_air", "void_air", "light", "barrier", "structure_void"];
const WATERY: &[&str] = &["water", "bubble_column", "kelp", "kelp_plant", "seagrass", "tall_seagrass"];

impl Colors {
    /// `game`: the game's jar; `mods`: (mod file, the namespaces it has); `world`: the world shown (its own
    /// blueprints).
    pub fn new(game: Option<PathBuf>, mods: Vec<(PathBuf, Vec<String>)>, world: &Path) -> Colors {
        let mut by_ns: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for (path, spaces) in mods {
            for ns in spaces {
                by_ns.entry(ns).or_default().push(path.clone());
            }
        }
        let blueprints = Blueprints::new(world, game.clone(), by_ns.clone());
        Colors { game, mods: by_ns, known: Mutex::default(), vanilla: std::sync::OnceLock::new(), blueprints, biomes: Mutex::default(), structures: Mutex::default(), extras: std::sync::OnceLock::new(), tags: Default::default() }
    }

    fn vanilla(&self) -> &Vanilla {
        self.vanilla.get_or_init(|| self.game.as_deref().map(read_vanilla).unwrap_or_default())
    }

    pub fn look(&self, name: &str) -> Look {
        if let Some(base) = name.strip_suffix(chunk::FALLING) {
            return self.look(base); // a waterfall is water on the map
        }
        if let Some(l) = self.known.lock().ok().and_then(|k| k.get(name).copied()) {
            return l;
        }
        if let Some(own) = super::stands_for(name) {
            return self.look(&own); // a mod's block that stands for the game's
        }
        let (ns, path) = name.split_once(':').unwrap_or(("minecraft", name));
        let look = if name.is_empty() {
            Look::Solid(Color32::from_gray(110)) // a numbered block of an old world that is not in the list
        } else if ns == "minecraft" && AIR.contains(&path) {
            Look::Air
        } else {
            let color = if ns == "minecraft" { self.vanilla_color(path) } else { self.mod_color(ns, path) };
            let mut c = color.unwrap_or(Color32::from_gray(128));
            let (mx, mn) = (c.r().max(c.g()).max(c.b()), c.r().min(c.g()).min(c.b()));
            let grey = mx as i32 - mn as i32 <= 24;
            // A mod's grey leaves, grass or water are coloured by the biome too.
            let tint = tint_of(name).or_else(|| match () {
                _ if ns == "minecraft" || !grey => None,
                _ if path.contains("leaves") => Some(FOLIAGE),
                _ if path.contains("grass") => Some(GRASS),
                _ if path.contains("water") => Some(WATER),
                _ => None,
            });
            if let Some(t) = tint {
                let m = |a: u8, b: u8| (a as u16 * b as u16 / 255) as u8;
                c = Color32::from_rgb(m(c.r(), t[0]), m(c.g(), t[1]), m(c.b(), t[2]));
            }
            if ns == "minecraft" && WATERY.contains(&path) { Look::Water(c) } else { Look::Solid(c) }
        };
        if let Ok(mut k) = self.known.lock() {
            k.insert(name.to_string(), look);
        }
        look
    }

    /// The game's jar and the mods' jars by their namespaces, where blocks' models and pictures are.
    pub fn jars(&self) -> (Option<&Path>, &HashMap<String, Vec<PathBuf>>) {
        (self.game.as_deref(), &self.mods)
    }

    /// The names mods give their own blocks and items (`ids`: "mcwfurnitures:oak_drawer"), in the game's language
    /// `code` ("ru_ru"), else in English: from each mod's language file, read for these alone (the window keeps only
    /// the game's own names). The game's own ids are left to those.
    pub fn mod_names(&self, code: &str, ids: &[&str]) -> HashMap<String, String> {
        let mut out = HashMap::new();
        let mut by_ns: HashMap<&str, Vec<&str>> = HashMap::new();
        for id in ids {
            if let Some((ns, _)) = id.split_once(':').filter(|(ns, _)| *ns != "minecraft") {
                by_ns.entry(ns).or_default().push(id);
            }
        }
        for (ns, ids) in by_ns {
            for path in self.mods.get(ns).into_iter().flatten() {
                let Some(mut jar) = crate::game::jar::open_jar(path) else { continue };
                for lang in [code, "en_us"] {
                    let Some(words) = crate::game::jar::entry(&mut jar, &format!("assets/{ns}/lang/{lang}.json")).map(|b| crate::game::jar::lang_map(&b)) else { continue };
                    for id in &ids {
                        let p = id.split_once(':').map_or(*id, |x| x.1);
                        if !out.contains_key(*id)
                            && let Some(n) = words.get(&format!("block.{ns}.{p}")).or_else(|| words.get(&format!("item.{ns}.{p}")))
                        {
                            out.insert(id.to_string(), n.clone());
                        }
                    }
                }
            }
        }
        out
    }

    /// Mods' own words by their keys (each with the namespace of the mod it is of), in the game's language, else English.
    pub fn mod_words(&self, code: &str, keys: &[(String, String)]) -> HashMap<String, String> {
        let mut out = HashMap::new();
        let mut spaces: Vec<&str> = keys.iter().map(|k| k.0.as_str()).filter(|ns| *ns != "minecraft").collect();
        spaces.sort_unstable();
        spaces.dedup();
        for ns in spaces {
            for path in self.mods.get(ns).into_iter().flatten() {
                let Some(mut jar) = crate::game::jar::open_jar(path) else { continue };
                for lang in [code, "en_us"] {
                    let Some(words) = crate::game::jar::entry(&mut jar, &format!("assets/{ns}/lang/{lang}.json")).map(|b| crate::game::jar::lang_map(&b)) else { continue };
                    for (_, key) in keys.iter().filter(|k| k.0 == ns) {
                        if let Some(w) = words.get(key) {
                            out.entry(key.clone()).or_insert_with(|| w.clone());
                        }
                    }
                }
            }
        }
        out
    }

    /// The same of whichever mod has them: looked for in every mod's language files.
    pub fn words_of_any(&self, code: &str, keys: &std::collections::HashSet<String>) -> HashMap<String, String> {
        let (mut own, mut english) = (HashMap::new(), HashMap::new());
        let mut jars: Vec<&PathBuf> = self.mods.values().flatten().collect();
        jars.sort();
        jars.dedup();
        for path in jars {
            if own.len() >= keys.len() {
                break;
            }
            let Some(mut jar) = crate::game::jar::open_jar(path) else { continue };
            for (lang, out) in [(code, &mut own), ("en_us", &mut english)] {
                let files: Vec<String> = jar.file_names().flatten().filter(|n| n.starts_with("assets/") && n.ends_with(&format!("/lang/{lang}.json"))).map(|n| n.into_owned()).collect();
                for b in files.iter().filter_map(|n| crate::game::jar::entry(&mut jar, n)) {
                    // Most have none of them: not worth reading as JSON.
                    let text = String::from_utf8_lossy(&b);
                    if keys.iter().any(|k| text.contains(k.as_str())) {
                        out.extend(crate::game::jar::lang_map(&b).into_iter().filter(|(k, _)| keys.contains(k)));
                    }
                }
            }
        }
        english.into_iter().chain(own).collect()
    }

    fn vanilla_color(&self, block: &str) -> Option<Color32> {
        let v = self.vanilla();
        let model = v.states.get(block)?;
        let tex = texture_of(model, &|id| v.models.get(id).cloned())?;
        v.textures.get(&tex).copied()
    }

    /// A mod's block: its files are opened once for it; models and textures of the game it builds on come from
    /// what was read of the game's jar.
    fn mod_color(&self, ns: &str, block: &str) -> Option<Color32> {
        let v = self.vanilla();
        for path in self.mods.get(ns)? {
            let Some(jar) = crate::game::jar::open_jar(path) else { continue };
            let jar = std::cell::RefCell::new(jar);
            let read = |name: &str| crate::game::jar::entry(&mut jar.borrow_mut(), name);
            let Some(model) = read(&format!("assets/{ns}/blockstates/{block}.json")).and_then(|b| crate::game::jar::json(&b)).as_ref().and_then(first_model) else { continue };
            let models = |id: &str| -> Option<Value> {
                let (mns, mpath) = id.split_once(':').unwrap_or(("minecraft", id));
                read(&format!("assets/{mns}/models/{mpath}.json")).and_then(|b| crate::game::jar::json(&b)).or_else(|| v.models.get(id).cloned())
            };
            let Some(tex) = texture_of(&model, &models) else { continue };
            let (tns, tpath) = tex.split_once(':').unwrap_or(("minecraft", &tex));
            let c = read(&format!("assets/{tns}/textures/{tpath}.png")).and_then(|b| average(&b)).or_else(|| v.textures.get(&tex).copied());
            if c.is_some() {
                return c;
            }
        }
        None
    }
}

/// Every blockstate, block model and block texture colour of the game's jar.
fn read_vanilla(game: &Path) -> Vanilla {
    let mut v = Vanilla::default();
    let Some(mut jar) = crate::game::jar::open_jar(game) else { return v };
    let wanted = |n: &str| ["blockstates/", "models/block/", "textures/block/"].iter().any(|d| n.strip_prefix("assets/minecraft/").is_some_and(|r| r.starts_with(d)));
    let names: Vec<String> = jar.file_names().flatten().filter(|n| wanted(n)).map(|n| n.into_owned()).collect();
    for n in names {
        let Some(bytes) = crate::game::jar::entry(&mut jar, &n) else { continue };
        let rel = &n["assets/minecraft/".len()..];
        if let Some(b) = rel.strip_prefix("blockstates/").and_then(|b| b.strip_suffix(".json")) {
            if let Some(m) = crate::game::jar::json(&bytes).as_ref().and_then(first_model) {
                v.states.insert(b.to_string(), m);
            }
        } else if let Some(m) = rel.strip_prefix("models/").and_then(|m| m.strip_suffix(".json")) {
            // Only what finds a texture: a model's shape (its elements) is most of its file and is not needed.
            if let Some(j) = crate::game::jar::json(&bytes) {
                v.models.insert(format!("minecraft:{m}"), serde_json::json!({ "parent": j["parent"], "textures": j["textures"] }));
            }
        } else if let Some(t) = rel.strip_prefix("textures/").and_then(|t| t.strip_suffix(".png"))
            && let Some(c) = average(&bytes)
        {
            v.textures.insert(format!("minecraft:{t}"), c);
        }
    }
    v
}

/// The first model a blockstate file names: from `variants` (one or a list of choices) or from `multipart`.
pub(super) fn first_model(state: &Value) -> Option<String> {
    let pick = |v: &Value| match v {
        Value::Array(a) => a.first().and_then(|m| m["model"].as_str()).map(String::from),
        _ => v["model"].as_str().map(String::from),
    };
    let found = match &state["variants"] {
        Value::Object(m) => m.get("").or_else(|| m.values().next()).and_then(pick),
        _ => state["multipart"].as_array().and_then(|parts| parts.iter().find_map(|p| pick(&p["apply"]))),
    };
    found.map(|m| if m.contains(':') { m } else { format!("minecraft:{m}") })
}

/// The texture a model shows on top: its textures merged up its parents, then the first of the usual names for a
/// top (`top`, `end`, `all`, …), with `#name` references followed.
fn texture_of(model: &str, models: &dyn Fn(&str) -> Option<Value>) -> Option<String> {
    let mut tex: HashMap<String, String> = HashMap::new();
    let mut at = model.to_string();
    for _ in 0..10 {
        let Some(m) = models(&at) else { break };
        if let Some(t) = m["textures"].as_object() {
            for (k, v) in t {
                if let Some(s) = v.as_str() {
                    tex.entry(k.clone()).or_insert_with(|| s.to_string());
                }
            }
        }
        match m["parent"].as_str() {
            Some(p) => at = if p.contains(':') { p.to_string() } else { format!("minecraft:{p}") },
            None => break,
        }
    }
    let resolve = |mut v: String| {
        for _ in 0..6 {
            match v.strip_prefix('#') {
                Some(k) => v = tex.get(k)?.clone(),
                None => return Some(if v.contains(':') { v } else { format!("minecraft:{v}") }),
            }
        }
        None
    };
    const KEYS: [&str; 15] = ["top", "end", "up", "all", "texture", "cross", "plant", "crop", "flower", "pattern", "torch", "fan", "side", "front", "particle"];
    KEYS.iter().filter_map(|k| tex.get(*k).cloned()).chain(tex.values().cloned()).find_map(resolve)
}

/// The average colour of a texture's visible pixels (the first frame of an animated one).
fn average(png: &[u8]) -> Option<Color32> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(png)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(1024), Some(16384));
    r.limits(limits);
    let img = r.decode().ok()?.to_rgba8();
    let side = img.width().min(img.height());
    // The solid pixels; a texture with hardly any (glass) by all it shows.
    for least in [128, 1] {
        let (mut sum, mut n) = ([0u64; 3], 0u64);
        for y in 0..side {
            for x in 0..img.width() {
                let p = img.get_pixel(x, y).0;
                if p[3] >= least {
                    for k in 0..3 {
                        sum[k] += p[k] as u64;
                    }
                    n += 1;
                }
            }
        }
        if n * 8 >= (side * img.width()) as u64 || (least == 1 && n > 0) {
            return Some(Color32::from_rgb((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8));
        }
    }
    None
}

// ---------- tiles ----------

/// Tile sizes: level k has `32 << k` pixels a side, so `16 >> k` blocks a pixel.
pub const LEVELS: usize = 5;

/// Tiles up to this level (4 blocks a pixel) keep the land's height too: the 3D view's far land is made of them
/// (`world/far.rs`). Finer ones are for the map alone.
pub const HIGH: usize = 2;

pub struct Tile {
    pub side: usize,
    pub px: Vec<Color32>,   // TRANSPARENT where there is no chunk
    pub heights: Vec<i16>,  // the top block's height of each pixel (i16::MIN: none); empty past `HIGH`
    pub gaps: Vec<(u32, Gap)>, // the pixels with air under their top (`chunk::gap`), in order; empty past `HIGH`
}

/// Air under a pixel's top (`chunk::gap`): the land's lowest block over it, the top one under it (i16::MIN: none), and
/// that land's colour as the map would draw it (the sea under an island).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    pub under: i16,
    pub ground: i16,
    pub color: [u8; 3],
}

impl Tile {
    /// The air under pixel `at`'s top.
    pub fn gap(&self, at: usize) -> Option<Gap> {
        let k = self.gaps.binary_search_by_key(&(at as u32), |g| g.0).ok()?;
        Some(self.gaps[k].1)
    }
}

/// A region's tiles as they came from one reading.
pub struct Drawn {
    pub key: (i32, i32),
    pub slice: Option<i32>,
    pub depth: Option<i32>, // how far under the slice floors are looked for (`chunk::columns`)
    pub tiles: Vec<Arc<Tile>>, // levels 0..=up to what was asked
    pub area: Option<Box<Area>>, // what the trim needs, on the first reading
    pub span: (i32, i32),      // the lowest and highest block of the region's chunks
    pub seen: bool,            // asked for the screen (else for the rest of the world)
}

/// Reads one region file and draws it: every chunk's top block (at `slice`, if given) with light and shade by
/// height, water darker where it is deep. Sizes 0..=`level` are made; with `area`, the trim's facts too (they come
/// from the same reading). For the smallest size alone (a pixel a chunk: the rest of the world, read for the trim)
/// only every fourth column each way is looked down, a sixteenth of the work.
pub fn draw(dim: &Path, key: (i32, i32), (slice, depth): (Option<i32>, Option<i32>), level: usize, colors: &Colors, area: bool) -> Drawn {
    SCRATCH.with_borrow_mut(|s| draw_in(dim, key, (slice, depth), level, colors, area, s))
}

/// Reads several regions, each to its own level, by so many threads that give way to the game; what is told to stop returns
/// what it has.
pub fn draw_all(dim: &Path, regions: &[((i32, i32), usize)], cut: (Option<i32>, Option<i32>), colors: &Colors, area: bool, threads: usize, stop: &AtomicBool) -> Vec<Drawn> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let read = std::sync::Mutex::new(Vec::with_capacity(regions.len()));
    std::thread::scope(|s| {
        for _ in 0..threads.clamp(1, regions.len().max(1)) {
            s.spawn(|| {
                crate::os::give_way(true);
                while let Some(&(key, level)) = regions.get(next.fetch_add(1, Ordering::Relaxed)).filter(|_| !stop.load(Ordering::Relaxed)) {
                    let one = draw(dim, key, cut, level, colors, area);
                    if let Ok(mut read) = read.lock() {
                        read.push(one);
                    }
                }
            });
        }
    });
    read.into_inner().unwrap_or_default()
}

/// A reader's picture of the region it draws: its colours, heights, water and air under the top, kept for the next
/// region (1.8 MB made and dropped for each of hundreds of regions only churns the memory). It goes with the reader.
type Scratch = (Vec<Color32>, Vec<i16>, Vec<bool>, Vec<(u32, Gap)>);

thread_local! {
    static SCRATCH: std::cell::RefCell<Scratch> = Default::default();
}

fn draw_in(dim: &Path, key: (i32, i32), (slice, depth): (Option<i32>, Option<i32>), level: usize, colors: &Colors, area: bool, (color, height, water, gaps): &mut Scratch) -> Drawn {
    let (side, step) = if level == 0 { (128, 4) } else { (512, 1) };
    color.clear();
    color.resize(side * side, Color32::TRANSPARENT);
    height.clear();
    height.resize(side * side, i16::MIN);
    water.clear();
    water.resize(side * side, false);
    gaps.clear();
    let mut span = (i32::MAX, i32::MIN);
    let mut looks: Vec<(Look, bool)> = Vec::new(); // each block's look, and whether it falls (`chunk::FALLING`)
    // With the trim's facts, for the map's other layers: each chunk's biome, the structures and spawners.
    let (mut biomes, mut starts, mut spawners) = ([0u8; 1024], Vec::new(), Vec::new());
    let mut known: Vec<(String, u8)> = Vec::new(); // this region's biomes, to ask the window's list only once
    let mut a = Area::scan(dim, key.0, key.1, area.then_some(&colors.blueprints), |i, tag, read, names| {
        if area {
            for (id, bb) in chunk::starts(tag) {
                starts.push((colors.structures.lock().map_or(0, |mut s| s.id(&id)), bb));
            }
            spawners.extend(chunk::spawners(tag));
        }
        let Some(b) = &read.blocks else { return };
        span = (span.0.min(b.min_y()), span.1.max(b.max_y()));
        while looks.len() < names.list.len() {
            let name = &names.list[looks.len()];
            looks.push((colors.look(name), name.ends_with(chunk::FALLING)));
        }
        let lk = &looks;
        let air = |id: u16| matches!(lk.get(id as usize), Some((Look::Air, _)) | None);
        let wet = |id: u16| matches!(lk.get(id as usize), Some((Look::Water(_), _)));
        let open = |id: u16| air(id) || lk.get(id as usize).is_some_and(|l| l.1);
        let (cx, cz) = (i % 32, i / 32);
        let hits = chunk::columns(b, slice, depth, &air, &wet, step, Some(&open));
        // The biome where the land is seen, at a column read either way (every fourth one far away).
        let middle = hits[6 * 16 + 6];
        if area && let Some(name) = chunk::biome(tag, 6, if middle.found { middle.y as i32 } else { b.max_y() }, 6) {
            biomes[i] = match known.iter().find(|k| k.0 == name) {
                Some(k) => k.1,
                None => {
                    let id = colors.biomes.lock().map_or(u16::MAX, |mut l| l.id(&name));
                    let id = if id < 255 { id as u8 + 1 } else { 0 };
                    known.push((name.into_owned(), id));
                    id
                }
            };
        }
        for (k, hit) in hits.iter().enumerate() {
            let (x, z) = (k % 16, k / 16);
            if step > 1 && (x % step != step / 2 || z % step != step / 2) {
                continue;
            }
            let at = (cz * 16 + z) / step * side + (cx * 16 + x) / step;
            if !hit.found {
                color[at] = Color32::from_rgb(18, 18, 22); // under the height chosen, no floor: rock
                continue;
            }
            height[at] = hit.y;
            if let Some((under, ground, block)) = hit.gap {
                // The land under the air as the map would draw it, in the shadow of what is over it (the sea as dark
                // as a deep one, a little darker).
                let shade = |c: &Color32, f: f32| [c.r(), c.g(), c.b()].map(|v| (v as f32 * f) as u8);
                let color = match lk.get(block as usize).map(|l| &l.0) {
                    Some(Look::Water(c)) => shade(c, 0.4),
                    Some(Look::Solid(c)) => shade(c, 0.75),
                    _ => [96, 96, 96],
                };
                gaps.push((at as u32, Gap { under, ground, color }));
            }
            color[at] = match lk.get(hit.block as usize).map(|l| &l.0) {
                Some(Look::Water(c)) => {
                    water[at] = true;
                    let d = 1.0 - (hit.depth.min(12) as f32) * 0.045;
                    Color32::from_rgb((c.r() as f32 * d) as u8, (c.g() as f32 * d) as u8, (c.b() as f32 * d) as u8)
                }
                Some(Look::Solid(c)) => *c,
                _ => Color32::from_gray(128),
            };
        }
    });
    // Light from the north: a block higher than the one north of it is lighter, a lower one darker. The first row
    // has no northern neighbour here: it takes the slope of the row after it.
    for z in 0..side {
        for x in 0..side {
            let k = z * side + x;
            let h = height[k];
            if h == i16::MIN || water[k] {
                continue;
            }
            let other = if z > 0 { height[k - side] } else { height[k + side] };
            if other == i16::MIN {
                continue;
            }
            let rise = if z > 0 { h - other } else { other - h };
            let f = 1.0 + (rise as f32 / step as f32).clamp(-4.0, 4.0) * 0.07;
            let c = color[k];
            let s = |v: u8| (v as f32 * f).clamp(0.0, 255.0) as u8;
            color[k] = Color32::from_rgb(s(c.r()), s(c.g()), s(c.b()));
        }
    }
    gaps.sort_unstable_by_key(|g| g.0);
    // The heights of the tiles that keep them: each smaller one's of the one before.
    let mut tall: Vec<Vec<i16>> = Vec::new();
    for k in (0..=level.min(HIGH)).rev() {
        let next = match tall.last() {
            Some(t) => lower(t, 64 << k, 32 << k),
            None => lower(height, side, 32 << k),
        };
        tall.push(next);
    }
    tall.reverse();
    let tiles = (0..=level.min(LEVELS - 1)).map(|k| Arc::new(shrink(&color[..], (&height[..], &gaps[..]), side, 32 << k, tall.get_mut(k).map(std::mem::take)))).collect();
    (a.biome, a.starts, a.spawners) = (biomes, starts, spawners);
    Drawn { key, slice, depth, tiles, area: area.then(|| Box::new(a)), span, seen: false }
}

/// The heights made smaller: each the middle one of those it is made of, not their mean — a peak on a small part of a pixel
/// does not lift all of it (in 3D a coarse cell would stand up as a pillar). None where most have none.
fn lower(heights: &[i16], from: usize, to: usize) -> Vec<i16> {
    if to >= from {
        return heights.to_vec();
    }
    let k = from / to;
    let mut out = vec![i16::MIN; to * to];
    let mut of: Vec<i16> = Vec::with_capacity(k * k);
    for (n, o) in out.iter_mut().enumerate() {
        let (tx, ty) = (n % to * k, n / to * k);
        of.clear();
        for row in heights[ty * from..(ty + k) * from].chunks_exact(from) {
            of.extend(row[tx..tx + k].iter().filter(|h| **h != i16::MIN));
        }
        if of.len() * 2 >= k * k {
            let mid = of.len() / 2;
            *o = *of.select_nth_unstable(mid).1;
        }
    }
    out
}

/// A tile made smaller by averaging (the visible pixels only); with its heights (`tall`) and the air under the top, if it
/// keeps them.
fn shrink(px: &[Color32], (heights, gaps): (&[i16], &[(u32, Gap)]), from: usize, to: usize, tall: Option<Vec<i16>>) -> Tile {
    if to >= from {
        let gaps = if tall.is_some() { gaps.to_vec() } else { Vec::new() };
        return Tile { side: from, px: px.to_vec(), heights: tall.unwrap_or_default(), gaps };
    }
    let k = from / to;
    let mut out = vec![Color32::TRANSPARENT; to * to];
    for ty in 0..to {
        for tx in 0..to {
            let (mut s, mut n) = ([0u32; 3], 0u32);
            for y in ty * k..ty * k + k {
                for x in tx * k..tx * k + k {
                    let c = px[y * from + x];
                    if c.a() > 0 {
                        s[0] += c.r() as u32;
                        s[1] += c.g() as u32;
                        s[2] += c.b() as u32;
                        n += 1;
                    }
                }
            }
            if n * 2 >= (k * k) as u32 {
                out[ty * to + tx] = Color32::from_rgb((s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8);
            }
        }
    }
    let gaps = tall.as_ref().filter(|_| !gaps.is_empty()).map_or(Vec::new(), |t| shrink_gaps(t, (heights, gaps), from, to));
    Tile { side: to, px: out, heights: tall.unwrap_or_default(), gaps }
}

/// The air under the top of a smaller tile's pixels. A pixel's top is the middle one of its land's; what is under it
/// is told by the land as high as that (within `chunk::GAP`): where most of it has air under, the pixel has, at the
/// middle heights of their undersides and of the land under them, that land's colour their mean. So an island's edge,
/// half sea, half island, with the island's top, hangs as the island does.
fn shrink_gaps(tall: &[i16], (heights, gaps): (&[i16], &[(u32, Gap)]), from: usize, to: usize) -> Vec<(u32, Gap)> {
    let k = from / to;
    let mut by: Vec<(u32, u32, Gap)> = gaps.iter().map(|&(i, g)| (((i as usize / from / k) * to + i as usize % from / k) as u32, i, g)).collect();
    by.sort_unstable_by_key(|g| g.0);
    let mut out = Vec::new();
    for group in by.chunk_by(|a, b| a.0 == b.0) {
        let p = group[0].0 as usize;
        let Some(high) = tall.get(p).filter(|&&t| t != i16::MIN).map(|&t| t - chunk::GAP as i16) else { continue };
        let (tx, ty) = (p % to, p / to);
        // Of the columns that were looked under: where every block's is read, one of four (`chunk::looked`).
        let level = (ty * k..ty * k + k).flat_map(|y| (tx * k..tx * k + k).map(move |x| (x, y))).filter(|&(x, y)| from < 512 || chunk::looked(x, y)).map(|(x, y)| heights[y * from + x]).filter(|h| *h != i16::MIN && *h >= high).count();
        let mut over: Vec<Gap> = group.iter().filter(|g| heights[g.1 as usize] >= high).map(|g| g.2).collect();
        if over.is_empty() || over.len() * 2 < level {
            continue;
        }
        let n = over.len() as u32;
        let color = [0, 1, 2].map(|c| (over.iter().map(|g| g.color[c] as u32).sum::<u32>() / n) as u8);
        let m = over.len() / 2;
        let under = over.select_nth_unstable_by_key(m, |g| g.under).1.under;
        let ground = over.select_nth_unstable_by_key(m, |g| g.ground).1.ground;
        out.push((p as u32, Gap { under, ground, color }));
    }
    out
}

// ---------- the visible part ----------

/// A region's tiles kept by the window: of one height, at the sizes read so far.
#[derive(Clone, Default)]
pub struct Kept {
    pub levels: [Option<Arc<Tile>>; LEVELS],
    pub slice: Option<i32>,
    pub depth: Option<i32>,
    pub used: f64, // when it was last shown
}

impl Kept {
    /// The tile to show at level `want`: that one, else the nearest finer, else the nearest coarser.
    fn best(&self, want: usize) -> Option<&Tile> {
        (want..LEVELS).chain((0..want).rev()).find_map(|k| self.levels[k].as_deref())
    }

    pub fn bytes(&self) -> usize {
        self.levels.iter().flatten().map(|t| t.px.len() * 4 + t.heights.len() * 2 + t.gaps.len() * size_of::<(u32, Gap)>()).sum()
    }
}

/// How the map is coloured.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Paint {
    #[default]
    Blocks,
    Time,  // where players spent time
    Age,   // when the game last saved each chunk: when someone was near
    Size,  // how much of the disk each chunk takes
    Edges, // the chunks the game only began to make
    Biome,
}

/// The colour of a chunk the game only began to make («Недостроенные края»).
pub const UNFINISHED: Color32 = Color32::from_rgb(240, 140, 40);

/// "When someone was here last": today bright, then a week, a month, half a year, a year and more ever darker.
pub fn age_color(days: u32) -> Color32 {
    const STOPS: [(f32, [u8; 3]); 5] = [(0.0, [250, 235, 120]), (0.3, [120, 210, 110]), (0.5, [60, 160, 190]), (0.75, [90, 90, 190]), (1.0, [60, 45, 85])];
    ramp(&STOPS, ((1.0 + days as f32).log10() / 366f32.log10()).clamp(0.0, 1.0))
}

/// "How much of the disk": a chunk of one sector (4 KB) dark, of 256 (1 MB) bright.
/// A chunk's size in its region file's 4 KB sectors; one too big for a region file (in a .mcc file of its own,
/// `cut::BIG`) has only a sector there, and is more than the most a region file holds: as the heaviest.
pub fn sectors_of(a: &crate::world::cut::Area, i: usize) -> u8 {
    if a.state[i] & crate::world::cut::BIG != 0 { u8::MAX } else { a.sectors[i] }
}

pub fn size_color(sectors: u8) -> Color32 {
    const STOPS: [(f32, [u8; 3]); 4] = [(0.0, [40, 50, 90]), (0.4, [60, 150, 170]), (0.7, [235, 200, 70]), (1.0, [235, 70, 50])];
    ramp(&STOPS, ((sectors.max(1) as f32).log2() / 8.0).clamp(0.0, 1.0))
}

/// A biome's colour on the map: by the words of its name (the kinds of land the game has), else one of its own.
pub fn biome_color(name: &str) -> Color32 {
    let n = name.rsplit(':').next().unwrap_or(name);
    let has = |words: &[&str]| words.iter().any(|w| n.contains(w));
    let rgb = match () {
        _ if has(&["nether", "crimson", "warped", "soul", "basalt"]) => [150, 50, 45],
        _ if has(&["end", "void"]) => [215, 210, 150],
        _ if has(&["cave", "cavern", "deep_dark", "underground"]) => [95, 75, 100],
        _ if has(&["frozen", "snow", "ice", "grove", "jagged", "peaks"]) => [225, 235, 245],
        _ if has(&["deep"]) && has(&["ocean", "sea"]) => [30, 50, 140],
        _ if has(&["ocean", "sea"]) => [50, 90, 200],
        _ if has(&["river", "lake"]) => [70, 130, 230],
        _ if has(&["beach", "shore"]) => [230, 215, 150],
        _ if has(&["desert", "dune", "sand"]) => [225, 200, 120],
        _ if has(&["badlands", "mesa", "canyon"]) => [205, 110, 60],
        _ if has(&["savanna", "shrub"]) => [175, 170, 80],
        _ if has(&["jungle", "bamboo", "tropic"]) => [60, 175, 50],
        _ if has(&["swamp", "mangrove", "marsh", "bog"]) => [85, 105, 60],
        _ if has(&["mushroom"]) => [160, 100, 160],
        _ if has(&["taiga", "spruce", "pine", "conifer"]) => [55, 105, 75],
        _ if has(&["dark_forest", "roofed"]) => [40, 85, 35],
        _ if has(&["cherry", "blossom", "sakura"]) => [235, 160, 200],
        _ if has(&["forest", "wood", "birch", "grove"]) => [70, 140, 55],
        _ if has(&["meadow", "plain", "field", "prairie", "steppe", "sunflower"]) => [140, 195, 90],
        // Warmer than plain grey: grey is what the map shows for a chunk whose biome is not known.
        _ if has(&["hill", "mountain", "slope", "stony", "windswept", "cliff", "highland"]) => [165, 145, 115],
        _ => {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            n.hash(&mut h);
            let v = h.finish();
            [(v & 0x7f) as u8 + 80, (v >> 8 & 0x7f) as u8 + 80, (v >> 16 & 0x7f) as u8 + 80]
        }
    };
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// The colour at `v` (0..=1) of a ramp through these stops.
fn ramp(stops: &[(f32, [u8; 3])], v: f32) -> Color32 {
    let k = stops.iter().position(|s| s.0 >= v).unwrap_or(stops.len() - 1).max(1);
    let ((a, ca), (b, cb)) = (stops[k - 1], stops[k]);
    let t = ((v - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(m(ca[0], cb[0]), m(ca[1], cb[1]), m(ca[2], cb[2]))
}

/// Today, as `Area::saved` counts days.
pub fn today() -> u16 {
    (crate::time::now() / 86_400).min(u16::MAX as u64) as u16
}

/// What a trim does with each chunk, for the map (`Scene::codes`).
pub const GOES: u8 = 1;
pub const PINNED: u8 = 2; // kept by hand
pub const PICKED: u8 = 3; // taken by hand
pub const GUARDED: u8 = 4; // kept for something near it
pub const IMPORTANT: u8 = 5; // taken by hand, though something there speaks against it (`cut::Plan::important`)

/// What the trim does with each chunk, region by region (`GOES` and the rest).
pub type Codes = HashMap<(i32, i32), Box<[u8; 1024]>>;

pub struct Scene<'a> {
    pub tiles: &'a HashMap<(i32, i32), Kept>,
    pub areas: &'a HashMap<(i32, i32), Box<Area>>,
    pub present: &'a HashSet<(i32, i32)>, // the regions the dimension has
    pub outline: &'a HashMap<(i32, i32), cut::Bits>, // the chunks of the regions not read yet
    pub codes: Option<&'a Codes>,
    pub paint: Paint,
    pub back: Color32,
    pub today: u16,                // for `Paint::Age`
    pub biomes: &'a [Color32],     // for `Paint::Biome`: each biome's colour, by `Area::biome` (0: not known)
    // Each of the three below belongs to one part of the world's window, with its own function under `compose`.
    pub recent: u32,               // «Слои»: only where someone was in the last this many days; older in grey (0: all)
    pub lit_biome: Option<u8>,     // «Поиск»: the biome lit (by `Area::biome`); the rest of the map fades
    pub after: bool,               // «Обрезка»: the world as the trim leaves it, by its plan (`codes`, `taken`)
    pub fog: Option<&'a crate::world::fair::Near>, // fair play: land farther than players could see, under a fog
}

/// The tile size for `bpp` blocks a pixel: the coarsest that is at most twice as coarse as the screen, so a
/// pixel of a tile is never shown bigger than 2 × 2 (and few tiles are needed whatever the zoom).
pub fn level_for(bpp: f64) -> usize {
    (8.0 / bpp.max(1e-6)).log2().ceil().clamp(0.0, (LEVELS - 1) as f64) as usize
}

/// A colour for the time players spent near a chunk: none grey, then blue, green, yellow, orange, red (about ten
/// hours and more).
pub fn heat(ticks: u32) -> Color32 {
    if ticks == 0 {
        return Color32::from_rgb(70, 72, 78);
    }
    const STOPS: [(f32, [u8; 3]); 5] = [(0.0, [43, 76, 155]), (0.35, [47, 163, 107]), (0.6, [227, 195, 65]), (0.8, [232, 135, 58]), (1.0, [215, 68, 62])];
    let minutes = ticks as f32 / 1200.0;
    let v = ((1.0 + minutes).log10() / 601f32.log10()).clamp(0.0, 1.0);
    let k = STOPS.iter().position(|s| s.0 >= v).unwrap_or(4).max(1);
    let ((a, ca), (b, cb)) = (STOPS[k - 1], STOPS[k]);
    let t = ((v - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(m(ca[0], cb[0]), m(ca[1], cb[1]), m(ca[2], cb[2]))
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// The visible part of the map, `w` × `h` texels from block (`x0`, `z0`) at `bpp` blocks a texel, from the tiles of
/// level `want` (or the nearest there are).
pub fn compose(s: &Scene, x0: f64, z0: f64, bpp: f64, want: usize, w: usize, h: usize) -> eframe::egui::ColorImage {
    let mut img = eframe::egui::ColorImage::filled([w, h], s.back);
    let pending = blend(s.back, Color32::from_gray(128), 0.12);
    for py in 0..h {
        let bz = z0 + (py as f64 + 0.5) * bpp;
        let rz = (bz / 512.0).floor() as i32;
        let lz = bz - rz as f64 * 512.0;
        let cz = ((lz as usize) >> 4).min(31);
        let mut at = (i32::MIN, i32::MIN);
        let (mut tile, mut area, mut code, mut here, mut outline, mut fog) = (None, None, None, false, None, None);
        for px in 0..w {
            let bx = x0 + (px as f64 + 0.5) * bpp;
            let rx = (bx / 512.0).floor() as i32;
            if (rx, rz) != at {
                at = (rx, rz);
                tile = s.tiles.get(&at).and_then(|k| k.best(want));
                area = s.areas.get(&at);
                code = s.codes.and_then(|c| c.get(&at));
                here = s.present.contains(&at);
                outline = s.outline.get(&at);
                fog = s.fog.and_then(|f| f.region_fog(at));
            }
            // Fair play: where there is no land (or no land seen) the fog goes on, so the world's shape is not told.
            let cloud = || s.fog.map(|_| paper(s.back, bx, bz));
            if !here {
                if let Some(c) = cloud() {
                    img.pixels[py * w + px] = c;
                }
                continue;
            }
            let lx = bx - rx as f64 * 512.0;
            let i = ((lx as usize) >> 4).min(31) + 32 * cz;
            let mut c = match tile {
                Some(t) => {
                    let (tx, tz) = (((lx * t.side as f64 / 512.0) as usize).min(t.side - 1), ((lz * t.side as f64 / 512.0) as usize).min(t.side - 1));
                    t.px[tz * t.side + tx]
                }
                // Not read yet: where its file has chunks (the outline), or all of it before that is known.
                None if outline.is_some_and(|b: &cut::Bits| !b.get(i)) => Color32::TRANSPARENT,
                None => pending,
            };
            // No chunk there; in fair play also one the game only began to make: it never shows it.
            if c == Color32::TRANSPARENT || (s.fog.is_some() && area.is_some_and(|a| a.state[i] & cut::FULL == 0)) {
                if let Some(c) = cloud() {
                    img.pixels[py * w + px] = c;
                }
                continue;
            }
            if s.paint != Paint::Blocks {
                // The land in grey, under the colour of what is shown.
                let grey = Color32::from_gray(((c.r() as u16 + c.g() as u16 + c.b() as u16) / 3) as u8);
                c = match area.filter(|a| a.state[i] & cut::HERE != 0) {
                    Some(a) => match s.paint {
                        Paint::Time => blend(grey, heat(a.inhabited[i]), 0.62),
                        // Only where players stayed (as «Где были игроки» shows it): the game saves the chunks
                        // nobody came near too (land a mod makes ahead, the view's distance), and those keep the
                        // grey of nobody.
                        Paint::Age if a.inhabited[i] > 0 => blend(grey, age_color(s.today.saturating_sub(a.saved[i]) as u32), 0.62),
                        Paint::Age => blend(grey, heat(0), 0.62),
                        Paint::Size => blend(grey, size_color(sectors_of(a, i)), 0.62),
                        Paint::Edges if a.state[i] & cut::FULL == 0 => blend(grey, UNFINISHED, 0.75),
                        Paint::Edges => blend(grey, s.back, 0.35),
                        Paint::Biome => blend(grey, s.biomes.get(a.biome[i] as usize).copied().unwrap_or(grey), 0.7),
                        Paint::Blocks => c,
                    },
                    None => blend(grey, s.back, 0.5),
                };
            }
            c = taken(s, code.map(|c| &**c), i, c);
            if area.is_some_and(|a| stale(s, a, i)) || unlit(s, area.map(|a| &**a), i) {
                c = faded(c, s.back);
            }
            if s.fog.is_some() {
                // A region the fog was not made for (read since) is thick: nothing shown by chance.
                let k = fog.map_or(255, |f: &crate::world::fair::Fog| f.at(i));
                if k > 0 {
                    c = fog_edge(c, s.back, bx, bz, k);
                }
            }
            img.pixels[py * w + px] = c;
        }
    }
    img
}

/// Fair play's fog at block (`bx`, `bz`): the paper of the game's own map where nothing is drawn yet — aged, a little
/// blotchy, with fibres; darker on the dark page. Made as the picture is (no texture).
fn paper(back: Color32, bx: f64, bz: f64) -> Color32 {
    let n = noise(bx, bz, 420.0, 11) * 0.7 + noise(bx, bz, 90.0, 12) * 0.3;
    let fibre = hash01((bx / 6.0).floor() as i64, (bz / 6.0).floor() as i64, 13) - 0.5;
    let (r, g, b) = if back.r() < 128 { (112.0, 98.0, 74.0) } else { (222.0, 206.0, 164.0) };
    let k = (n - 0.5) * 26.0 + fibre * 7.0;
    Color32::from_rgb((r + k) as u8, (g + k * 0.9) as u8, (b + k * 0.7) as u8)
}

/// Land at the fog's edge (`k`: how thick, of 255): ragged by the paper's own noise, with an inked line where the drawn
/// map ends, as on a map drawn by hand; past it, the paper.
fn fog_edge(c: Color32, back: Color32, bx: f64, bz: f64, k: u8) -> Color32 {
    let a = if k == 255 { 1.0 } else { (k as f32 / 255.0 + (noise(bx, bz, 30.0, 7) - 0.5) * 0.5).clamp(0.0, 1.0) };
    match a {
        a if a >= 0.52 => paper(back, bx, bz),
        a if a >= 0.42 => if back.r() < 128 { Color32::from_rgb(52, 40, 28) } else { Color32::from_rgb(92, 70, 44) },
        _ => c,
    }
}

/// A number of 0..1 for a cell of the grid: the same each time.
fn hash01(x: i64, z: i64, seed: u64) -> f32 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (z as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h & 0xFFFF) as f32 / 65535.0
}

/// Smooth noise of 0..1 at block (`x`, `z`), patches about `size` blocks across: a value at each corner of a grid
/// (`seed` makes another), blended between them.
fn noise(x: f64, z: f64, size: f64, seed: u32) -> f32 {
    let (gx, gz) = (x / size, z / size);
    let (ix, iz) = (gx.floor(), gz.floor());
    let (fx, fz) = ((gx - ix) as f32, (gz - iz) as f32);
    let corner = |dx: i64, dz: i64| hash01(ix as i64 + dx, iz as i64 + dz, seed as u64);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sz) = (smooth(fx), smooth(fz));
    let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * sx;
    let bottom = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * sx;
    top + (bottom - top) * sz
}

/// A chunk shown only faintly: in grey, half into the background.
fn faded(c: Color32, back: Color32) -> Color32 {
    blend(Color32::from_gray(((c.r() as u16 + c.g() as u16 + c.b() as u16) / 3) as u8), back, 0.55)
}

/// «Слои» (`Scene::recent`): no player stayed near this chunk in the last days asked for, or ever.
fn stale(s: &Scene, a: &Area, i: usize) -> bool {
    s.recent > 0 && a.state[i] & cut::HERE != 0 && (a.inhabited[i] == 0 || s.today.saturating_sub(a.saved[i]) as u32 > s.recent)
}

/// «Поиск» (`Scene::lit_biome`): a biome is lit and this chunk is not of it (or its biome is not known).
fn unlit(s: &Scene, a: Option<&Area>, i: usize) -> bool {
    s.lit_biome.is_some_and(|b| a.is_none_or(|a| a.biome[i] != b))
}

/// «Обрезка» (`Scene::after`): the chunk as the trim leaves it, by its plan (`trim_look`); the map shows the plan this
/// way instead of a switch between now and after.
fn taken(s: &Scene, code: Option<&[u8; 1024]>, i: usize, c: Color32) -> Color32 {
    match code.filter(|_| s.after) {
        Some(k) => trim_look(k[i], c, s.back),
        None => c,
    }
}

/// How the trim's plan shows on land of colour `c` (also in the trim's legend). What stays is as it is. What goes
/// keeps its own colours, but greyed far into the background with a little red: the land shows, and that it will
/// not be there. What is kept by hand or for something near it is lightly tinted, over its own colours too.
pub fn trim_look(code: u8, c: Color32, back: Color32) -> Color32 {
    match code {
        GOES => gone(c, back, Color32::from_rgb(222, 62, 52), 0.18),
        PICKED => gone(c, back, Color32::from_rgb(200, 30, 120), 0.4),
        IMPORTANT => gone(c, back, Color32::from_rgb(240, 150, 30), 0.55), // the orange of the trim's warning
        PINNED => blend(c, Color32::from_rgb(60, 130, 240), 0.35),
        GUARDED => blend(c, Color32::from_rgb(120, 220, 140), 0.3),
        _ => c,
    }
}

/// Land the trim takes: greyed far into the background, with a little of `tint`. Water (blue well over red and green:
/// `WATER`, darker where deep) keeps much of its blue and takes less of the tint, so the shore still shows there.
fn gone(c: Color32, back: Color32, tint: Color32, k: f32) -> Color32 {
    let (r, g, b) = (c.r() as i32, c.g() as i32, c.b() as i32);
    if b < r + 30 || b < g + 20 {
        return blend(faded(c, back), tint, k);
    }
    let grey = Color32::from_gray(((r + g + b) / 3) as u8);
    blend(blend(blend(grey, c, 0.75), back, 0.45), tint, k * 0.4)
}

// ---------- the background readers ----------

/// One region to read: at which height and up to which size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Job {
    pub key: (i32, i32),
    pub slice: Option<i32>,
    pub depth: Option<i32>,
    pub level: usize,
    pub area: bool, // the trim's facts are wanted too
    pub seen: bool, // on the screen
}

/// The list of what to read next, which the window replaces whenever it looks elsewhere, and the readers' state.
#[derive(Default)]
pub struct Queue {
    todo: Vec<Job>, // the first is read first
    busy: HashSet<(i32, i32)>,
}

pub struct Readers {
    queue: Arc<(Mutex<Queue>, Condvar)>,
    stop: Arc<AtomicBool>,
    game: Arc<AtomicBool>, // the game is open
}

/// How many read while the game is closed: enough to keep a fast disk busy (eight read the files of a world of 4 GB
/// in 2 s), few enough for the memory: each keeps about 5 MB while it reads.
fn readers() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(2, 8)
}

impl Readers {
    /// Starts the readers of dimension folder `dim`; each finished region goes to `send`. `game`: whether the game is
    /// open now (`Readers::game` tells them later).
    pub fn start(dim: PathBuf, colors: Arc<Colors>, game: bool, send: impl Fn(Drawn) + Clone + Send + 'static) -> Readers {
        let queue: Arc<(Mutex<Queue>, Condvar)> = Arc::default();
        let stop = Arc::new(AtomicBool::new(false));
        let open = Arc::new(AtomicBool::new(game));
        for k in 0..readers() {
            let (queue, stop, open, dim, colors, send) = (queue.clone(), stop.clone(), open.clone(), dim.clone(), colors.clone(), send.clone());
            std::thread::spawn(move || {
                let mut mode = None;
                loop {
                    let (job, game) = {
                        let (lock, wake) = &*queue;
                        let Ok(mut q) = lock.lock() else { return };
                        loop {
                            if stop.load(Ordering::Relaxed) {
                                return;
                            }
                            // While the game is open, one reader alone goes through the rest of the world and a second
                            // helps with the finer tiles of what is on the screen, so the game keeps its cores (zoomed far
                            // out, the screen needs only the small ones: the first does those too). Closed, all of them.
                            let game = open.load(Ordering::Relaxed);
                            let (any, fine) = (k == 0 || !game, k <= 1 || !game);
                            if let Some(i) = q.todo.iter().position(|j| (any || (fine && j.seen && j.level > 0)) && !q.busy.contains(&j.key)) {
                                let j = q.todo.remove(i);
                                q.busy.insert(j.key);
                                break (j, game);
                            }
                            // Asleep until there is something to read, the game opens or closes, or the window closes;
                            // its buffers let go meanwhile (several readers keep a few megabytes each).
                            SCRATCH.with_borrow_mut(|s| *s = Scratch::default());
                            cut::let_go();
                            q = match wake.wait(q) {
                                Ok(q) => q,
                                Err(_) => return,
                            };
                        }
                    };
                    if mode != Some(game) {
                        crate::os::give_way(game);
                        mode = Some(game);
                    }
                    let drawn = Drawn { seen: job.seen, ..draw(&dim, job.key, (job.slice, job.depth), job.level, &colors, job.area) };
                    if let Ok(mut q) = queue.0.lock() {
                        q.busy.remove(&job.key);
                        // What was just read is not read again for a list that was made before it came.
                        q.todo.retain(|j| !(j.key == job.key && (j.slice, j.depth) == (job.slice, job.depth) && j.level <= job.level && (job.area || !j.area)));
                    }
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    send(drawn);
                }
            });
        }
        Readers { queue, stop, game: open }
    }

    /// The game opened or closed: the readers read accordingly from their next region on.
    pub fn game(&self, open: bool) {
        if self.game.swap(open, Ordering::Relaxed) != open {
            let _q = self.queue.0.lock(); // under the lock, so a reader about to fall asleep sees it first
            self.queue.1.notify_all();
        }
    }

    /// What to read now, the most wanted first (what is being read stays being read).
    pub fn want(&self, jobs: Vec<Job>) {
        let (lock, wake) = &*self.queue;
        if let Ok(mut q) = lock.lock()
            && q.todo != jobs
        {
            q.todo = jobs;
            wake.notify_all();
        }
    }
}

impl Drop for Readers {
    fn drop(&mut self) {
        // Under the lock, so a reader about to fall asleep sees it first.
        let _q = self.queue.0.lock();
        self.stop.store(true, Ordering::Relaxed);
        self.queue.1.notify_all();
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// A chunk too big for its region file has one sector there, and its own .mcc: told as more than a megabyte and
    /// painted as the heaviest, not as the lightest of all.
    #[test]
    fn a_big_chunk_is_the_heaviest() {
        crate::i18n::set("ru");
        let mut a = crate::world::cut::Area::default();
        (a.sectors[0], a.state[0]) = (3, crate::world::cut::HERE);
        (a.sectors[1], a.state[1]) = (1, crate::world::cut::HERE | crate::world::cut::BIG);
        assert_eq!((sectors_of(&a, 0), sectors_of(&a, 1)), (3, u8::MAX));
        assert_eq!(size_color(sectors_of(&a, 1)), size_color(u8::MAX));
        assert_eq!(super::super::size_words(&a, 0), super::super::size_words(&a, 0).replace("1\u{a0}МБ", "-"), "a small one by its sectors");
        assert_ne!(super::super::size_words(&a, 0), super::super::size_words(&a, 1));
    }

    /// A server for plugins keeps the Nether and the End in folders beside its world; a world with both is played in the one
    /// written last. A world of the game has nothing beside it, whatever lies there.
    #[test]
    fn dimensions_beside_a_servers_world() {
        let root = crate::testkit::temp("server-dims");
        let start = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let put = |dir: &str, day: u64| {
            let path = root.join(dir).join("region/r.0.0.mca");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, vec![0u8; 8192]).unwrap();
            std::fs::File::options().write(true).open(&path).unwrap().set_modified(start + std::time::Duration::from_secs(day * 86_400)).unwrap();
        };
        let world = root.join("Our world");
        let told = |all: Vec<Dim>| all.into_iter().map(|d| (d.id, d.dir.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"))).collect::<Vec<_>>();
        let (over, nether, end) = ("minecraft:overworld", "minecraft:the_nether", "minecraft:the_end");
        put("Our world", 1);
        put("Our world_nether/DIM-1", 1);
        put("Our world_the_end/dimensions/minecraft/the_end", 1);
        let of = |all: &[(&str, &str)]| all.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        assert_eq!(told(server_dims(&world)), of(&[(over, "Our world"), (nether, "Our world_nether/DIM-1"), (end, "Our world_the_end/dimensions/minecraft/the_end")]));
        assert_eq!(told(dims(&world)), of(&[(over, "Our world")]));
        // Taken to Fabric later, which keeps all in the one folder; and the other way.
        put("Our world/DIM-1", 2);
        assert_eq!(told(server_dims(&world))[1].1, "Our world/DIM-1");
        put("Our world_nether/DIM-1", 3);
        assert_eq!(told(server_dims(&world))[1].1, "Our world_nether/DIM-1");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A mod's own names of its blocks and things, in the game's language, else in English; the game's own ids are
    /// not looked up there.
    #[test]
    fn mods_name_their_blocks() {
        let dir = crate::testkit::temp("draw-mod-names");
        let jar = dir.join("m.jar");
        crate::testkit::zip(&jar, &[("assets/m/lang/ru_ru.json", r#"{"block.m.chair": "Стул"}"#), ("assets/m/lang/en_us.json", r#"{"block.m.chair": "Chair", "item.m.gem": "Gem"}"#)]);
        let c = Colors::new(None, vec![(jar, vec!["m".to_string()])], &dir);
        let n = c.mod_names("ru_ru", &["m:chair", "m:gem", "m:none", "minecraft:stone"]);
        assert_eq!((n.get("m:chair").map(String::as_str), n.get("m:gem").map(String::as_str), n.len()), (Some("Стул"), Some("Gem"), 2));
    }

    #[test]
    fn models_and_textures() {
        let models: HashMap<&str, Value> = [
            ("minecraft:block/oak_stairs", serde_json::json!({"parent": "minecraft:block/stairs", "textures": {"bottom": "minecraft:block/oak_planks", "side": "minecraft:block/oak_planks", "top": "minecraft:block/oak_planks"}})),
            ("minecraft:block/stairs", serde_json::json!({"parent": "block/block"})),
            ("minecraft:block/grass_block", serde_json::json!({"parent": "block/block", "textures": {"particle": "block/dirt", "top": "block/grass_block_top", "side": "block/grass_block_side"}})),
            ("minecraft:block/cube_all", serde_json::json!({"parent": "block/cube", "textures": {"particle": "#all", "up": "#all"}})),
            ("minecraft:block/stone", serde_json::json!({"parent": "minecraft:block/cube_all", "textures": {"all": "minecraft:block/stone"}})),
        ]
        .into();
        let get = |id: &str| models.get(id).cloned();
        assert_eq!(texture_of("minecraft:block/oak_stairs", &get).as_deref(), Some("minecraft:block/oak_planks"));
        assert_eq!(texture_of("minecraft:block/grass_block", &get).as_deref(), Some("minecraft:block/grass_block_top"));
        assert_eq!(texture_of("minecraft:block/stone", &get).as_deref(), Some("minecraft:block/stone"));
        let state = serde_json::json!({"variants": {"snowy=false": [{"model": "minecraft:block/grass_block"}, {"model": "minecraft:block/grass_block", "y": 90}]}});
        assert_eq!(first_model(&state).as_deref(), Some("minecraft:block/grass_block"));
        let parts = serde_json::json!({"multipart": [{"apply": {"model": "block/redstone_dust_dot"}}]});
        assert_eq!(first_model(&parts).as_deref(), Some("minecraft:block/redstone_dust_dot"));
    }

    /// Colours from a made-up game jar: a texture's visible pixels averaged, grass coloured as in plains, air seen
    /// through, water as water.
    #[test]
    fn block_colors_from_a_jar() {
        let dir = crate::testkit::temp("colors");
        let png = |rgba: [u8; 4]| {
            let mut out = Vec::new();
            image::RgbaImage::from_pixel(16, 16, image::Rgba(rgba)).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
            out
        };
        let jar = dir.join("game.jar");
        let (red, grey) = (png([200, 10, 10, 255]), png([255, 255, 255, 255]));
        let f = std::fs::File::create(&jar).unwrap();
        let mut z = zip::ZipWriter::new(f);
        let opts = zip::write::SimpleFileOptions::default();
        for (name, bytes) in [
            ("assets/minecraft/blockstates/red_wool.json", br#"{"variants": {"": {"model": "minecraft:block/red_wool"}}}"#.to_vec()),
            ("assets/minecraft/models/block/red_wool.json", br#"{"parent": "minecraft:block/cube_all", "textures": {"all": "minecraft:block/red_wool"}}"#.to_vec()),
            ("assets/minecraft/textures/block/red_wool.png", red),
            ("assets/minecraft/blockstates/grass_block.json", br#"{"variants": {"": {"model": "minecraft:block/grass_block"}}}"#.to_vec()),
            ("assets/minecraft/models/block/grass_block.json", br#"{"textures": {"top": "block/grass_block_top"}}"#.to_vec()),
            ("assets/minecraft/textures/block/grass_block_top.png", grey),
        ] {
            z.start_file(name, opts).unwrap();
            std::io::Write::write_all(&mut z, &bytes).unwrap();
        }
        z.finish().unwrap();
        let c = Colors::new(Some(jar), Vec::new(), &dir);
        assert_eq!(c.look("minecraft:red_wool"), Look::Solid(Color32::from_rgb(200, 10, 10)));
        assert_eq!(c.look("minecraft:grass_block"), Look::Solid(Color32::from_rgb(GRASS[0], GRASS[1], GRASS[2])));
        assert_eq!(c.look("minecraft:cave_air"), Look::Air);
        assert!(matches!(c.look("minecraft:water"), Look::Water(_)));
        assert_eq!(c.look("minecraft:nothing_like_it"), Look::Solid(Color32::from_gray(128)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Biomes by the words of their names: the deep dark and mods' deep caves are caves, not deep sea; land of hills
    /// is not the grey of a biome not known.
    #[test]
    fn biome_colors_by_name() {
        let deep_sea = biome_color("minecraft:deep_ocean");
        assert_eq!(biome_color("minecraft:deep_cold_ocean"), deep_sea);
        assert_eq!(biome_color("minecraft:deep_dark"), biome_color("terralith:cave/deep_caves"));
        assert_ne!(biome_color("minecraft:deep_dark"), deep_sea);
        assert_ne!(biome_color("terralith:highlands"), Color32::GRAY);
        assert_eq!(biome_color("mymod:unheard_of"), biome_color("mymod:unheard_of"), "a name of its own: one colour every time");
    }

    /// A player in a house (a roof over them, the sky open a few steps away) and one under the open sky see the land
    /// from above; one in a cave (rock over every side) starts the map at their height, also at the world's edge.
    #[test]
    fn caves_and_houses() {
        use crate::world::nbt::write::{V, file};
        let dim = crate::testkit::temp("underground");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        // Stone up to y 63 everywhere; in chunk (1, 1) a stone roof at y 70 over 6 × 6 blocks: a house.
        let chunk = |cx: i32, cz: i32| {
            let solid = |x: i32, y: i32, z: i32| y < 64 || ((cx, cz) == (1, 1) && y == 70 && (5..11).contains(&x) && (5..11).contains(&z));
            let name = |n: &'static str| V::C(vec![("Name", V::S(n))]);
            let sections = (-4..20i32)
                .map(|sy| {
                    let idx: Vec<u16> = (0..4096).map(|i| u16::from(solid(i % 16, sy * 16 + i / 256, (i / 16) % 16))).collect();
                    let states = V::C(vec![("palette", V::List(10, vec![name("minecraft:air"), name("minecraft:stone")])), ("data", V::Longs(crate::world::chunk::tests::pack(&idx, 4, false)))]);
                    V::C(vec![("Y", V::B(sy as i8)), ("block_states", states)])
                })
                .collect();
            file(V::C(vec![("DataVersion", V::I(3953)), ("xPos", V::I(cx)), ("zPos", V::I(cz)), ("yPos", V::I(-4)), ("Status", V::S("minecraft:full")), ("sections", V::List(10, sections))]))
        };
        let mut chunks = Vec::new();
        for cz in 0..3 {
            for cx in 0..3 {
                chunks.push(((cx + 32 * cz) as usize, 2, crate::world::region::tests::zlib(&chunk(cx, cz)), 1));
            }
        }
        std::fs::write(dim.join("region/r.0.0.mca"), crate::world::region::tests::region(&chunks)).unwrap();
        assert!(!underground(&dim, 23, 64, 23), "in the house");
        assert!(!underground(&dim, 40, 64, 40), "under the sky");
        assert!(underground(&dim, 23, 40, 23), "in a cave");
        assert!(underground(&dim, 4, 40, 4), "in a cave by the edge of what was made: the missing side does not count");
        let _ = std::fs::remove_dir_all(&dim);
    }

    #[test]
    fn dimensions_old_and_new() {
        let w = crate::testkit::temp("dims");
        let file = crate::world::region::tests::region(&[(0, 2, crate::world::region::tests::zlib(b"x"), 1)]);
        for d in ["dimensions/minecraft/overworld", "dimensions/minecraft/the_nether", "dimensions/mymod/deep/caves", "DIM1", "DIM7"] {
            std::fs::create_dir_all(w.join(d).join("region")).unwrap();
            std::fs::write(w.join(d).join("region/r.0.0.mca"), &file).unwrap();
        }
        let ids: Vec<String> = dims(&w).into_iter().map(|d| d.id).collect();
        assert_eq!(ids, ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end", "dim7", "mymod:deep/caves"]);
        assert!(!old_format(&w));
        // A world of the games before 1.2 (McRegion) has no dimension the map reads, and is told apart from one with
        // no land at all.
        let old = crate::testkit::temp("dims-old");
        std::fs::create_dir_all(old.join("region")).unwrap();
        std::fs::write(old.join("level.dat"), b"x").unwrap();
        assert!(dims(&old).is_empty() && !old_format(&old), "no land at all");
        std::fs::write(old.join("region/r.0.0.mcr"), &file).unwrap();
        assert!(dims(&old).is_empty() && old_format(&old));
        let _ = std::fs::remove_dir_all(&w);
        let _ = std::fs::remove_dir_all(&old);
    }

    /// The parts' conditions in `compose`: a chunk nobody was near lately in grey, one of another biome than the one
    /// lit faded, one the trim takes greyed with a little red while the map shows the world as the trim leaves it.
    #[test]
    fn recent_lit_and_after() {
        let back = Color32::from_rgb(20, 20, 20);
        let green = Color32::from_rgb(40, 200, 40);
        let tile = Tile { side: 32, px: vec![green; 32 * 32], heights: Vec::new(), gaps: Vec::new() };
        let tiles: HashMap<(i32, i32), Kept> = [((0, 0), Kept { levels: [Some(Arc::new(tile)), None, None, None, None], slice: None, depth: None, used: 0.0 })].into();
        let mut a = Area { state: [cut::HERE; 1024], ..Default::default() };
        (a.saved[0], a.saved[1]) = (100, 10); // chunk 0 saved 0 days before day 100, chunk 1 ninety days before
        (a.inhabited[0], a.inhabited[1]) = (1200, 1200); // players were in both
        (a.biome[0], a.biome[1]) = (1, 2);
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::new(a))].into();
        let present: HashSet<(i32, i32)> = [(0, 0)].into();
        let outline = HashMap::new();
        let mut code = Box::new([0u8; 1024]);
        code[1] = GOES;
        let codes: Codes = [((0, 0), code)].into();
        let scene = |recent, lit_biome, after| Scene { tiles: &tiles, areas: &areas, present: &present, outline: &outline, codes: Some(&codes), paint: Paint::Blocks, back, today: 100, biomes: &[], recent, lit_biome, after, fog: None };
        // Two texels a chunk across the first two chunks of the region's top row.
        let px = |s: &Scene| {
            let img = compose(s, 0.0, 0.0, 8.0, 0, 4, 1);
            (img.pixels[0], img.pixels[2])
        };
        let goes = trim_look(GOES, green, back);
        assert_eq!(px(&scene(0, None, false)), (green, green), "nothing asked: as it is");
        assert_eq!(px(&scene(30, None, false)), (green, faded(green, back)), "only the last month: the old chunk in grey");
        assert_eq!(px(&scene(0, Some(1), false)), (green, faded(green, back)), "biome 1 lit: the other fades");
        assert_eq!(px(&scene(0, None, true)), (green, goes), "as the trim leaves it: what it takes greyed with a little red");
        assert_ne!(goes, green);
    }

    /// «Когда были»: in the colour of its day only a chunk players stayed in; one only saved (a mod made it ahead, it
    /// was in sight) is grey as «nobody», and with «only the last days» it fades whatever its day.
    #[test]
    fn age_only_where_players_were() {
        let back = Color32::from_rgb(20, 20, 20);
        let green = Color32::from_rgb(40, 200, 40);
        let tile = Tile { side: 32, px: vec![green; 32 * 32], heights: Vec::new(), gaps: Vec::new() };
        let tiles: HashMap<(i32, i32), Kept> = [((0, 0), Kept { levels: [Some(Arc::new(tile)), None, None, None, None], slice: None, depth: None, used: 0.0 })].into();
        let mut a = Area { state: [cut::HERE; 1024], saved: [100; 1024], ..Default::default() }; // all saved today
        a.inhabited[0] = 20 * 1200; // players stayed in chunk 0 only
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::new(a))].into();
        let present: HashSet<(i32, i32)> = [(0, 0)].into();
        let outline = HashMap::new();
        let scene = |recent| Scene { tiles: &tiles, areas: &areas, present: &present, outline: &outline, codes: None, paint: Paint::Age, back, today: 100, biomes: &[], recent, lit_biome: None, after: false, fog: None };
        let px = |s: &Scene| {
            let img = compose(s, 0.0, 0.0, 8.0, 0, 4, 1);
            (img.pixels[0], img.pixels[2])
        };
        let grey = Color32::from_gray(((40u16 + 200 + 40) / 3) as u8);
        let (been, nobody) = (blend(grey, age_color(0), 0.62), blend(grey, heat(0), 0.62));
        assert_eq!(px(&scene(0)), (been, nobody), "saved today, but only one had players");
        assert_eq!(px(&scene(7)), (been, faded(nobody, back)), "only the last week: the one nobody stayed in fades");
    }

    #[test]
    fn tiles_shrink() {
        let mut px = vec![Color32::TRANSPARENT; 4 * 4];
        px[0] = Color32::from_rgb(100, 0, 0);
        px[1] = Color32::from_rgb(200, 0, 0);
        px[4] = Color32::from_rgb(0, 0, 0);
        let mut heights = vec![i16::MIN; 4 * 4];
        (heights[0], heights[1], heights[4]) = (60, 70, 65);
        let t = shrink(&px, (&heights, &[]), 4, 2, Some(lower(&heights, 4, 2)));
        assert_eq!(t.px[0], Color32::from_rgb(100, 0, 0)); // three of four pixels: shown
        assert_eq!(t.px[1], Color32::TRANSPARENT);
        // Heights: the visible pixels' middle one; none where the colour is not shown; none kept past `HIGH`.
        assert_eq!((t.heights[0], t.heights[1]), (65, i16::MIN));
        assert!(shrink(&px, (&heights, &[]), 4, 2, None).heights.is_empty());
        // Air under the top: kept where most of the land as high as the pixel's top has it (here three of the four are
        // an island over the sea), the middle heights.
        (heights[2], heights[3], heights[6], heights[7]) = (300, 302, 304, 70);
        for i in [2, 3, 6, 7] {
            px[i] = Color32::WHITE;
        }
        let gap = |under, ground, blue| Gap { under, ground, color: [0, 0, blue] };
        let gaps = [(2, gap(280, 62, 200)), (3, gap(284, 63, 100)), (6, gap(270, 60, 150))];
        let t = shrink(&px, (&heights, &gaps), 4, 2, Some(lower(&heights, 4, 2)));
        assert_eq!(t.gaps, [(1, gap(280, 62, 150))]);
        assert_eq!((t.gap(1), t.gap(0)), (Some(gap(280, 62, 150)), None));
        let t = shrink(&px, (&heights, &gaps[..1]), 4, 2, Some(lower(&heights, 4, 2)));
        assert!(t.gaps.is_empty(), "one of the island's three: not most");
    }
}
