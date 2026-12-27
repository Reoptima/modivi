//! The pictures of blocks for the 3D view (`solid.rs`, a pilot): each side's texture as the block's model names it,
//! from the game's jar and the mods' jars. They are the player's own files, read into memory while a square is made and
//! gone with the view: nothing is written or handed on. A picture is 16 × 16 (an animated one's first frame, a bigger
//! one made smaller) with its smaller levels down to one pixel. With them, the colours the game gives grass, leaves and
//! water in each biome, from the biome's file and `colormap/*.png` in the same jar.
//!
//! Only what the square needs is read: its blocks' blockstates, models and pictures, its biomes.

use super::draw::{FOLIAGE, GRASS, Tint, WATER, tint_kind};
use super::foreign;
use super::model::{self, Face, SIDES, Span, turned};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A picture's side in pixels, and its levels: 16, 8, 4, 2 and 1.
pub const TILE: usize = 16;
pub const LEVELS: usize = 5;

/// A pixel this transparent or more is a hole: leaves and glass are cut there, and what is behind shows.
pub const HOLE: u8 = 25;

/// Models whose blocks the game draws as crossed pictures (grass, flowers, saplings): two faces instead of four.
const CROSS: [&str; 2] = ["minecraft:block/cross", "minecraft:block/tinted_cross"];

/// How the 3D view draws a block.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Shape {
    /// A box as wide as a block: each side's picture (None: its colour only), whether the biome colours it, how many
    /// quarter turns clockwise its picture is turned, and its bottom and top in sixteenths of a block (a slab: 0, 8; a
    /// layer of snow: 0, 2).
    Cube { sides: [Option<u16>; 6], tinted: [bool; 6], turns: [u8; 6], bounds: [u8; 2] },
    /// Any other model: its faces where it has them (a stair, a fence with its arms, a door, a lantern, a chest).
    Model(Vec<Face>),
    /// Crossed pictures: a plant (a tall one's upper half has its own).
    Plant(u16),
    /// Not drawn.
    Skip,
    /// Nothing known of it: a cube of its colour.
    #[default]
    Plain,
}

/// No more faces than this a block.
const MOST_FACES: usize = 1000;

/// No more boxes of a block are walked into and pointed at; none is farther than this out of its block.
const MOST_BOXES: usize = 256;
const OUT_OF: [f32; 2] = [-2.0, 3.0];

/// A block's look in 3D: its shape, how the biome colours it, whether what is behind it shows (its pictures have holes,
/// or it is smaller than a block), and where it is in its block (None: a whole one).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub shape: Shape,
    pub tint: Option<Tint>,
    pub holes: bool,
    pub part: Option<Part>,
}

/// Where a block that is not a whole one is in its block, in blocks: the boxes one walks into (a fence's are as high as
/// the game has them) and those one points at (a torch, a vine have these alone).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub solid: Vec<Span>,
    pub aim: Vec<Span>,
}

/// Where a crossed plant is pointed at.
const PLANT: Span = [[0.15, 0.0, 0.15], [0.85, 0.8, 0.85]];

/// Blocks one walks through though their models have boxes: the game says so in its code, not in the models.
const WALKED_THROUGH: [&str; 10] = ["torch", "button", "lever", "pressure_plate", "_sign", "_banner", "rail", "tripwire", "tripwire_hook", "redstone_wire"];

/// The boxes of a model one walks into and points at. What one walks into is in the game's code, so this is the
/// model's boxes but those too thin to stand in the way (a vine, a ladder, a lily pad) or leaning (a lantern's chain),
/// with a fence, a wall and a closed gate as high as there: one and a half blocks.
fn part(name: &str, props: &[(&str, &str)], boxes: &[(Span, bool)]) -> Part {
    let has = |k: &str, v: &str| props.contains(&(k, v));
    let through = WALKED_THROUGH.iter().any(|w| name.ends_with(w)) || (name.ends_with("_gate") && has("open", "true"));
    let high = name.ends_with("_fence") || name.ends_with("_wall") || name.ends_with("_gate");
    let thick = |s: &Span| (0..3).all(|k| s[1][k] - s[0][k] > 0.04);
    // Of a broken model: where there is no number, the block's edge (`max` and `min` leave it out).
    #[allow(clippy::manual_clamp)] // `clamp` keeps what is no number
    let kept = |p: [f32; 3]| p.map(|v| v.max(OUT_OF[0]).min(OUT_OF[1]));
    let boxes: Vec<(Span, bool)> = boxes.iter().take(MOST_BOXES).map(|&([lo, hi], leans)| ([kept(lo), kept(hi)], leans)).collect();
    let walls = boxes.iter().filter(|(s, leans)| !through && !leans && thick(s));
    let solid = walls.map(|&([lo, hi], _)| if high { [[lo[0], 0.0, lo[2]], [hi[0], 1.5, hi[2]]] } else { [lo, hi] }).collect();
    // A plane is a sixteenth thick to point at.
    let aim = boxes.iter().map(|&([lo, hi], _)| [lo.map(|v| v - 1.0 / 32.0), hi.map(|v| v + 1.0 / 32.0)]).collect();
    Part { solid, aim }
}

/// The colours of grass, leaves and water in a biome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Biome {
    pub grass: [u8; 3],
    pub foliage: [u8; 3],
    pub water: [u8; 3],
}

impl Default for Biome {
    fn default() -> Biome {
        Biome { grass: GRASS, foliage: FOLIAGE, water: WATER }
    }
}

impl Biome {
    pub fn of(&self, t: Tint) -> [u8; 3] {
        match t {
            Tint::Grass => self.grass,
            Tint::Foliage => self.foliage,
            Tint::Water => self.water,
            Tint::Fixed(c) => c,
        }
    }
}

/// A picture that moves (water, fire, a portal): its frames (each with its smaller levels, one after another, RGBA), and
/// which frame follows which and for how many of the game's ticks (a twentieth of a second).
pub struct Moving {
    pub layer: u16,
    pub frames: Vec<Vec<u8>>,
    pub order: Vec<(u16, u16)>,
}

impl Moving {
    /// The frame shown at a tick.
    pub fn at(&self, tick: u64) -> usize {
        let all: u64 = self.order.iter().map(|o| o.1 as u64).sum();
        let mut t = tick % all.max(1);
        for &(frame, ticks) in &self.order {
            if t < ticks as u64 {
                return frame as usize;
            }
            t -= ticks as u64;
        }
        0
    }
}

/// No more mods' jars are kept open, models and blockstates read, textures bigger than a picture whole.
const OPEN: usize = 6;
const MODELS: usize = 400;
const BIG: usize = 24;

/// The files of models and pictures in the libraries packed in a jar, by the library.
fn libraries(jar: &mut Jar) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let names: Vec<String> = jar.file_names().flatten().filter(|n| n.starts_with("META-INF/") && n.ends_with(".jar")).map(|n| n.into_owned()).collect();
    for n in names {
        let Some(mut z) = crate::game::jar::entry(jar, &n).and_then(|b| zip::ZipArchive::new(std::io::Cursor::new(b)).ok()) else { continue };
        let wanted = |f: &str| f.starts_with("assets/") && ["/models/", "/textures/", "/blockstates/", "/items/"].iter().any(|d| f.contains(d)) && !f.ends_with('/');
        out.extend(z.file_names().flatten().filter(|f| wanted(f)).map(|f| (f.into_owned(), n.clone())));
        // A library in a library: by the one it is in.
        let deeper: Vec<String> = z.file_names().flatten().filter(|f| f.starts_with("META-INF/") && f.ends_with(".jar")).map(|f| f.into_owned()).collect();
        for d in deeper {
            let Some(y) = crate::game::jar::entry(&mut z, &d).and_then(|b| zip::ZipArchive::new(std::io::Cursor::new(b)).ok()) else { continue };
            out.extend(y.file_names().flatten().filter(|f| wanted(f)).map(|f| (f.into_owned(), format!("{n}!{d}"))));
        }
    }
    out
}

/// A file of a library packed in a jar ("a.jar", or "a.jar!b.jar").
fn of_library(jar: &mut Jar, library: &str, rel: &str) -> Option<Vec<u8>> {
    let open = |b: Vec<u8>| zip::ZipArchive::new(std::io::Cursor::new(b)).ok();
    let (first, then) = library.split_once('!').map_or((library, None), |(a, b)| (a, Some(b)));
    let mut z = open(crate::game::jar::entry(jar, first)?)?;
    match then {
        Some(d) => crate::game::jar::entry(&mut open(crate::game::jar::entry(&mut z, d)?)?, rel),
        None => crate::game::jar::entry(&mut z, rel),
    }
}

type Jar = zip::ZipArchive<std::io::BufReader<std::fs::File>>;

/// The pictures of a square's blocks as they are read.
pub struct Pictures {
    game: Option<Jar>,
    game_at: Option<PathBuf>, // the game's jar, to open again (`rest`)
    mods: HashMap<String, Vec<PathBuf>>, // a namespace -> the mods' jars that have it
    open: Vec<(PathBuf, Option<Jar>)>, // the mods' jars read last, the latest at the end (`OPEN` of them)
    inner: HashMap<PathBuf, HashMap<String, String>>, // what is in the libraries packed in a mod's jar: a file -> its library
    models: HashMap<String, Option<Value>>,
    states: HashMap<String, Option<std::sync::Arc<Value>>>, // a block's blockstate file: read once for all its states
    found: HashMap<String, Option<u16>>, // a texture's id -> its picture
    big: HashMap<String, Option<std::sync::Arc<image::RgbaImage>>>, // the textures bigger than a picture: cut to pieces
    pieces: HashMap<String, (u16, [f32; 2])>, // a piece of one ("id#x,y,w,h") -> its picture and place there
    room: Vec<(u16, model::Shelves)>,    // the pictures pieces are put on, and what is taken of them
    tiles: Vec<Vec<u8>>,                 // 16 × 16 RGBA each; the first is plain white (for blocks of a colour)
    holes: Vec<bool>,
    sheer: Vec<bool>, // a picture one sees through as a whole (stained glass, ice, a portal)
    moving: Vec<Moving>,
    maps: Option<[Option<image::RgbaImage>; 2]>, // the grass and foliage colour maps, read when a biome first asks
    biomes: HashMap<String, Biome>,
}

impl Pictures {
    /// `game`: the game's jar; `mods`: the mods' jars by their namespaces (`draw::Colors::jars`).
    pub fn new(game: Option<&Path>, mods: &HashMap<String, Vec<PathBuf>>) -> Pictures {
        Pictures {
            game: None,
            game_at: game.map(Path::to_path_buf),
            mods: mods.clone(),
            open: Vec::new(),
            inner: HashMap::new(),
            models: HashMap::new(),
            states: HashMap::new(),
            found: HashMap::new(),
            big: HashMap::new(),
            pieces: HashMap::new(),
            room: Vec::new(),
            tiles: vec![vec![255; TILE * TILE * 4]],
            holes: vec![false],
            sheer: vec![false],
            moving: Vec::new(),
            maps: None,
            biomes: HashMap::new(),
        }
    }

    /// Lets the files go till something is read again: the pictures and what is known of the blocks stay.
    pub fn rest(&mut self) {
        self.game = None;
        self.open = Vec::new();
        self.models = HashMap::new();
        self.states = HashMap::new();
        self.big = HashMap::new();
        self.moving = Vec::new();
    }

    /// A file of namespace `ns` (`rel` from the jar's root): the mods that have the namespace first (they may change
    /// the game's own), then the game's jar.
    pub(super) fn read(&mut self, ns: &str, rel: &str) -> Option<Vec<u8>> {
        for path in self.mods.get(ns).cloned().unwrap_or_default() {
            let Some(jar) = self.jar(&path) else { continue };
            if let Some(b) = crate::game::jar::entry(jar, rel) {
                return Some(b);
            }
            // It may be of a library packed in it.
            if !self.inner.contains_key(&path) {
                let files = self.jar(&path).map(libraries).unwrap_or_default();
                self.inner.insert(path.clone(), files);
            }
            if let Some(library) = self.inner[&path].get(rel).cloned()
                && let Some(b) = self.jar(&path).and_then(|j| of_library(j, &library, rel))
            {
                return Some(b);
            }
        }
        if self.game.is_none()
            && let Some(p) = &self.game_at
        {
            self.game = crate::game::jar::open_jar(p);
            if self.game.is_none() {
                self.game_at = None; // none there: not asked again
            }
        }
        crate::game::jar::entry(self.game.as_mut()?, rel)
    }

    /// The files of namespace `ns` whose names start with `with`: of its mods' jars, of the game's where it is the game's own.
    pub(super) fn files(&mut self, ns: &str, with: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut list = |jar: &Jar| out.extend(jar.file_names().flatten().filter(|n| n.starts_with(with)).map(|n| n.into_owned()));
        for path in self.mods.get(ns).cloned().unwrap_or_default() {
            if let Some(jar) = self.jar(&path) {
                list(jar);
            }
        }
        if ns == "minecraft" {
            self.read(ns, ""); // opens it
            if let Some(jar) = &self.game {
                list(jar);
            }
        }
        out
    }

    /// Whether there is such a file (`read`).
    pub(super) fn has(&mut self, ns: &str, rel: &str) -> bool {
        self.read(ns, rel).is_some()
    }

    /// Texture `id` whole, whatever its size; one that moves, its first frame.
    pub(super) fn any_image(&mut self, id: &str) -> Option<image::RgbaImage> {
        let (ns, path) = split(id);
        let file = format!("assets/{ns}/textures/{path}.png");
        let img = self.read(ns, &file).and_then(|b| picture_of(&b))?;
        if img.height() > img.width() && self.read(ns, &format!("{file}.mcmeta")).is_some() {
            return Some(image::imageops::crop_imm(&img, 0, 0, img.width(), img.width()).to_image());
        }
        Some(img)
    }

    /// A painting's picture and size in blocks, as the game's data has it: its namespace, its name.
    pub(super) fn painting(&mut self, id: &str) -> Option<(String, String, u32, u32)> {
        let (ns, name) = split(id);
        let j: Value = serde_json::from_slice(&self.read(ns, &format!("data/{ns}/painting_variant/{name}.json"))?).ok()?;
        let (ans, asset) = split(j["asset_id"].as_str()?);
        let size = |k: &str| j[k].as_u64().unwrap_or(1).clamp(1, 16) as u32;
        Some((ans.to_string(), asset.to_string(), size("width"), size("height")))
    }

    /// A mod's jar, open: the few read last stay so (what is in each takes memory: a pack has hundreds).
    fn jar(&mut self, path: &Path) -> Option<&mut Jar> {
        match self.open.iter().position(|o| o.0 == path) {
            Some(k) => {
                let o = self.open.remove(k);
                self.open.push(o);
            }
            None => {
                if self.open.len() >= OPEN {
                    self.open.remove(0);
                }
                self.open.push((path.to_path_buf(), crate::game::jar::open_jar(path)));
            }
        }
        self.open.last_mut()?.1.as_mut()
    }

    pub(super) fn model(&mut self, id: &str) -> Option<Value> {
        if let Some(m) = self.models.get(id) {
            return m.clone();
        }
        if self.models.len() >= MODELS {
            self.models.clear(); // only a store: read again
        }
        let (ns, path) = split(id);
        let m = self.read(ns, &format!("assets/{ns}/models/{path}.json")).and_then(|b| crate::game::jar::json(&b));
        self.models.insert(id.to_string(), m.clone());
        m
    }

    /// A model up its parents: its textures merged (the nearer ones win), the elements of the nearest that has them,
    /// and the ids of all of them.
    pub(super) fn chain(&mut self, id: &str) -> (HashMap<String, String>, Option<Value>, Vec<String>) {
        const BACKPACK: &str = "travelersbackpack:block/backpack_base";
        let (mut textures, mut elements, mut ids) = (HashMap::new(), None, Vec::new());
        let mut at = id.to_string();
        for _ in 0..12 {
            ids.push(at.clone());
            let Some(m) = self.model(&at) else { break };
            // Traveler's Backpack puts its blocks together by its own loader: its one shape with the block's picture.
            if let Some(tex) = m["backpackTexture"].as_str().filter(|_| !ids.iter().any(|i| i == BACKPACK)) {
                let (mut own, shape, _) = self.chain(BACKPACK);
                own.values_mut().for_each(|v| *v = tex.to_string());
                return (own, shape, ids);
            }
            for (k, v) in m["textures"].as_object().into_iter().flatten() {
                // A picture's name, or (since 26) the name with how it is drawn.
                if let Some(s) = v.as_str().or_else(|| v["sprite"].as_str()) {
                    textures.entry(k.clone()).or_insert_with(|| s.to_string());
                }
            }
            if elements.is_none() && m["elements"].is_array() {
                elements = Some(m["elements"].clone());
            }
            match m["parent"].as_str() {
                Some(p) => at = full(p),
                None => break,
            }
        }
        (textures, elements, ids)
    }

    /// How a block (`minecraft:stone`) in a state ("axis=x,waterlogged=false", from `chunk::state`) is drawn: the
    /// blockstate's variant for the state (its first choice where there are several), turned as the variant says. Of a
    /// model of several boxes, each side from the biggest box that has it.
    pub fn block(&mut self, name: &str, state: &str) -> Block {
        let block = self.block_as(name, state);
        // A mod's block that stands for one of the game's, with no files of its own ("easyanvils:minecraft/anvil").
        match super::stands_for(name).filter(|_| block == Block::default()) {
            Some(own) => self.block_as(&own, state),
            None => block,
        }
    }

    fn block_as(&mut self, name: &str, state: &str) -> Block {
        let (ns, path) = split(name);
        let file = match self.states.get(name) {
            Some(f) => f.clone(),
            None => {
                let f = self.read(ns, &format!("assets/{ns}/blockstates/{path}.json")).and_then(|b| crate::game::jar::json(&b)).map(std::sync::Arc::new);
                if self.states.len() >= MODELS {
                    self.states.clear();
                }
                self.states.insert(name.to_string(), f.clone());
                f
            }
        };
        let Some(file) = file else { return self.by_name(name) };
        // The game (26) writes a block in its usual state without it.
        let usual = if state.is_empty() { usual_state(path, &file) } else { String::new() };
        let props: Vec<(&str, &str)> = if state.is_empty() { &usual } else { state }.split(',').filter_map(|kv| kv.split_once('=')).collect();
        let Some(variant) = variant(&file, &props) else { return Block::default() };
        let applied = applied(&file, &props);
        let Some(model) = variant["model"].as_str().map(full) else { return Block::default() };
        let quarter = |v: &Value, k: &str| (v[k].as_u64().unwrap_or(0) / 90 % 4) as u8;
        let locked = |v: &Value| v["uvlock"].as_bool().unwrap_or(false);
        let (x, y) = (quarter(variant, "x"), quarter(variant, "y"));
        if model == "minecraft:block/air" {
            return Block { shape: Shape::Skip, ..Default::default() }; // a state that shows nothing (blinds pulled up)
        }
        let (textures, elements, ids) = self.chain(&model);
        // A block the game draws as a thing, with no model of its own (a chest, a shulker box).
        if elements.is_none()
            && let Some(block) = self.thing(name, &props, &textures)
        {
            return block;
        }
        // Or a mod draws it by a model of another format, or by code.
        if elements.is_none()
            && let Some(block) = self.other(name, &props, &model, &textures, (x, y))
        {
            return block;
        }
        let elements: Vec<Value> = elements.as_ref().and_then(Value::as_array).cloned().unwrap_or_default();
        let coloured; // whether a face of it is coloured by the biome
        let mut part_of = None;
        let shape = if ids.iter().any(|i| CROSS.contains(&i.as_str())) {
            let face = elements.first().and_then(|e| e["faces"].as_object()?.values().next().cloned());
            coloured = face.as_ref().is_some_and(|f| f.get("tintindex").is_some());
            let id = face.as_ref().and_then(|f| f["texture"].as_str().map(String::from)).or_else(|| textures.get("particle").cloned());
            part_of = Some(Part { solid: Vec::new(), aim: vec![PLANT] });
            match id.and_then(|id| resolve(&textures, &id)).and_then(|tex| self.picture(&tex)) {
                Some(l) => Shape::Plant(l),
                None => Shape::Skip, // a plant with no picture: as before pictures, not drawn
            }
        } else if applied.len() == 1 && (elements.is_empty() || cube(&elements, x)) {
            let (mut sides, mut turns, mut tinted) = ([None; 6], [0u8; 6], [false; 6]);
            let particle = textures.get("particle").and_then(|p| resolve(&textures, p));
            for (k, side) in SIDES.iter().enumerate() {
                // Of boxes as big, the first: a grass block's second box only lays the grass over its sides.
                let face = elements.iter().map(|e| &e["faces"][*side]).find(|f| f.is_object());
                let tex = face.and_then(|f| f["texture"].as_str()).and_then(|t| resolve(&textures, t)).or_else(|| particle.clone());
                // The side goes where the variant turns it; its picture turns with it, unless the variant keeps the
                // pictures as they lie ("uvlock"), and as the face itself says ("rotation").
                let (to, turn) = turned(k, x, y);
                let own = face.and_then(|f| f["rotation"].as_u64()).unwrap_or(0) / 90;
                sides[to] = tex.and_then(|t| self.picture(&t));
                tinted[to] = face.is_some_and(|f| f.get("tintindex").is_some());
                turns[to] = ((if locked(variant) { 0 } else { turn }) as u64 + own) as u8 % 4;
            }
            // A box as wide as the block keeps its own height (layers of snow, slabs, paths).
            let bounds = elements.first().map_or([0, 16], |b| [b["from"][1].as_f64().unwrap_or(0.0) as u8, b["to"][1].as_f64().unwrap_or(16.0) as u8]);
            if bounds != [0, 16] {
                let span = [[0.0, bounds[0] as f32 / 16.0, 0.0], [1.0, bounds[1] as f32 / 16.0, 1.0]];
                part_of = Some(Part { solid: vec![span], aim: vec![span] });
            }
            coloured = tinted.iter().any(|&t| t);
            Shape::Cube { sides, tinted, turns, bounds }
        } else {
            // Every box of every part applied (a fence's post and the arms the state names).
            let (mut faces, mut boxes) = (Vec::new(), Vec::new());
            for v in &applied {
                let Some(model) = v["model"].as_str().map(full) else { continue };
                let (textures, elements, _) = self.chain(&model);
                for e in elements.as_ref().and_then(Value::as_array).into_iter().flatten().take(MOST_FACES) {
                    let b = model::boxed(e, (quarter(v, "x"), quarter(v, "y"), locked(v)), |t, part| self.named_piece(&textures, t, part, !locked(v)));
                    faces.extend(b.faces);
                    boxes.push((b.span, b.leans));
                }
            }
            faces.truncate(MOST_FACES);
            coloured = faces.iter().any(|f| f.tinted);
            if !model::closed(&faces) {
                part_of = Some(part(name, &props, &boxes));
            }
            if faces.is_empty() { Shape::Skip } else { Shape::Model(faces) }
        };
        let holes = match &shape {
            Shape::Cube { sides, .. } => sides.iter().flatten().any(|&l| self.holes[l as usize] || self.sheer[l as usize]),
            Shape::Model(faces) => part_of.is_some() || faces.iter().any(|f| f.edge.is_some() && self.holes[f.layer as usize]),
            Shape::Plant(_) => true,
            _ => false,
        };
        // The game's own list says how the biome colours a block; a mod's coloured face goes by its name. The game's
        // other coloured faces keep their grey: their colour is not the biome's.
        let own = if ns == "minecraft" { state_tint(path, &props) } else { None };
        let tint = tint_kind(name).or(own).or_else(|| {
            (ns != "minecraft" && coloured).then(|| if path.contains("leaves") { Tint::Foliage } else if path.contains("water") { Tint::Water } else { Tint::Grass })
        });
        // Water's own sides are not marked as coloured in its model (it has none): all of them are.
        let shape = match shape {
            Shape::Cube { sides, turns, bounds, .. } if tint == Some(Tint::Water) => Shape::Cube { sides, tinted: [true; 6], turns, bounds },
            s => s,
        };
        Block { shape, tint, holes, part: part_of }
    }

    /// A block with no blockstate file (made by its mod as it runs): the model of its name if there is one, else its picture
    /// on every side.
    fn by_name(&mut self, name: &str) -> Block {
        let (ns, path) = split(name);
        for id in [format!("{ns}:block/{path}"), format!("{ns}:item/{path}")] {
            if self.model(&id).is_some() {
                let file = serde_json::json!({"variants": {"": {"model": id}}});
                self.states.insert(name.to_string(), Some(std::sync::Arc::new(file)));
                let block = self.block_as(name, "");
                if block != Block::default() && block.shape != Shape::Skip {
                    return block;
                }
            }
        }
        match ["block", "blocks"].iter().find_map(|d| self.picture(&format!("{ns}:{d}/{path}"))) {
            Some(l) => Block { holes: self.holes[l as usize], shape: Shape::Cube { sides: [Some(l); 6], tinted: [false; 6], turns: [0; 6], bounds: [0, 16] }, tint: None, part: None },
            None => Block::default(),
        }
    }

    /// A block whose model has no boxes of its own: a model put together of others, a Wavefront or a Bedrock one (GeckoLib),
    /// the model its thing has in the hand, or its thing's flat picture, crossed as a plant's: better known by it than by
    /// a cube of its particles. None: none of these (a liquid: a cube of its particles is right).
    fn other(&mut self, name: &str, props: &[(&str, &str)], model: &str, textures: &HashMap<String, String>, (x, y): (u8, u8)) -> Option<Block> {
        let (ns, path) = split(name);
        let file = self.model(model).unwrap_or(Value::Null);
        // Parts of one: each a model of its own, or one named.
        let mut sources = Vec::new();
        self.parts_of(&file, textures, &mut sources, 0);
        let (mut faces, mut boxes) = (Vec::new(), Vec::new());
        for (textures, elements) in &sources {
            for e in elements.iter().take(MOST_FACES) {
                let b = model::boxed(e, (x, y, false), |t, part| self.named_piece(textures, t, part, true));
                faces.extend(b.faces);
                boxes.push((b.span, b.leans));
            }
        }
        if !faces.is_empty() {
            faces.truncate(MOST_FACES);
            let part_of = (!model::closed(&faces)).then(|| part(name, props, &boxes));
            return Some(Block { shape: Shape::Model(faces), tint: None, holes: true, part: part_of });
        }
        let whole = |faces: Vec<Face>, spans: Vec<Span>| {
            let boxes: Vec<(Span, bool)> = spans.into_iter().map(|s| (s, false)).collect();
            Some(Block { shape: Shape::Model(faces.into_iter().take(MOST_FACES).collect()), tint: None, holes: true, part: Some(part(name, props, &boxes)) })
        };
        if let Some((faces, span)) = self.wavefront(&file, textures) {
            return whole(model::turned_faces(&faces, x, y), vec![model::turned_span(&span, x, y)]);
        }
        if let Some((faces, spans)) = self.bedrock(ns, path, textures) {
            let y = match props.iter().find(|p| p.0 == "facing").map_or("north", |p| p.1) {
                "east" => 1,
                "south" => 2,
                "west" => 3,
                _ => 0,
            };
            return whole(model::turned_faces(&faces, 0, y), spans.iter().map(|s| model::turned_span(s, 0, y)).collect());
        }
        // Its thing: in the hand as a model, or flat.
        let item = self.item_model(name)?;
        let (textures, elements, _) = self.chain(&item);
        if let Some(elements) = elements.as_ref().and_then(Value::as_array) {
            let boxed: Vec<model::Boxed> = elements.iter().take(MOST_FACES).map(|e| model::boxed(e, (x, y, false), |t, part| self.named_piece(&textures, t, part, true))).collect();
            let boxes: Vec<(Span, bool)> = boxed.iter().map(|b| (b.span, b.leans)).collect();
            let faces: Vec<Face> = boxed.into_iter().flat_map(|b| b.faces).take(MOST_FACES).collect();
            return (!faces.is_empty()).then(|| Block { shape: Shape::Model(faces), tint: None, holes: true, part: Some(part(name, props, &boxes)) });
        }
        let flat = resolve(&textures, "#layer0").filter(|t| t.contains("item/")).and_then(|t| self.picture(&t))?;
        Some(Block { shape: Shape::Plant(flat), tint: None, holes: true, part: Some(Part { solid: Vec::new(), aim: vec![PLANT] }) })
    }

    /// The models a model is put together of (NeoForge's and Forge's composite, by perspective, by layer; a mod's own
    /// loader that names a model): each one's textures and boxes.
    fn parts_of(&mut self, file: &Value, textures: &HashMap<String, String>, out: &mut Vec<(HashMap<String, String>, Vec<Value>)>, deep: usize) {
        if deep > 4 || out.len() > 32 {
            return;
        }
        let mut own = textures.clone();
        for (k, v) in file["textures"].as_object().into_iter().flatten() {
            if let Some(s) = v.as_str() {
                own.insert(k.clone(), s.to_string());
            }
        }
        if let Some(e) = file["elements"].as_array().filter(|_| deep > 0) {
            out.push((own, e.clone()));
            return;
        }
        let mut each = |me: &mut Pictures, v: &Value| match v {
            Value::String(id) => me.named(id, &own, out),
            v if v.is_object() => me.parts_of(v, &own, out, deep + 1),
            _ => {}
        };
        for key in ["children", "layers", "parts", "models"] {
            match &file[key] {
                Value::Object(m) => m.values().take(64).for_each(|v| each(self, v)),
                Value::Array(a) => a.iter().take(64).for_each(|v| each(self, v)),
                _ => {}
            }
        }
        for key in ["base", "base_model", "model"] {
            each(self, &file[key]);
        }
        if let (Some(p), true) = (file["parent"].as_str(), deep > 0) {
            self.named(p, &own, out);
        }
    }

    /// Model `id` as one of those another is put together of, with that one's textures over its own.
    fn named(&mut self, id: &str, over: &HashMap<String, String>, out: &mut Vec<(HashMap<String, String>, Vec<Value>)>) {
        let (mut textures, elements, _) = self.chain(&full(id));
        if let Some(e) = elements.as_ref().and_then(Value::as_array) {
            textures.extend(over.iter().filter(|(k, _)| *k != "particle").map(|(k, v)| (k.clone(), v.clone())));
            out.push((textures, e.clone()));
        }
    }

    /// A model of NeoForge's or Forge's Wavefront loader ("model": "ns:models/block/x.obj").
    fn wavefront(&mut self, file: &Value, textures: &HashMap<String, String>) -> Option<(Vec<Face>, Span)> {
        let id = file["model"].as_str().filter(|m| m.ends_with(".obj"))?;
        let (ns, path) = split(id);
        let read = |me: &mut Pictures, p: &str| me.read(ns, &format!("assets/{ns}/{p}")).map(|b| String::from_utf8_lossy(&b).into_owned());
        let text = read(self, path)?;
        let beside = |name: &str| format!("{}{name}", path.rsplit_once('/').map_or(String::new(), |d| format!("{}/", d.0)));
        let named = text.lines().find_map(|l| l.strip_prefix("mtllib "));
        let library = file["mtl_override"].as_str().map(|m| split(m).1.to_string()).or(named.map(|m| beside(m.trim())));
        let materials = library.and_then(|l| read(self, &l)).map(|t| foreign::materials(&t)).unwrap_or_default();
        let flip = file["flip_v"].as_bool().or(file["flip-v"].as_bool()).unwrap_or(false);
        foreign::obj(&text, flip, |m, part| {
            let tex = materials.get(m).map(String::as_str).unwrap_or("#particle");
            self.named_piece(textures, tex, part, true)
        })
    }

    /// A Bedrock model of block `path` (GeckoLib, AzureLib): where those keep them, by the block's name or by its picture's
    /// (a soul brazier's is the brazier's).
    fn bedrock(&mut self, ns: &str, path: &str, textures: &HashMap<String, String>) -> Option<(Vec<Face>, Vec<Span>)> {
        let mut pictures: Vec<String> = textures.iter().filter(|(k, _)| *k != "particle").filter_map(|(_, v)| resolve(textures, v)).collect();
        pictures.sort();
        pictures.push(format!("{ns}:block/{path}"));
        let mut names = vec![path.to_string()];
        names.extend(pictures.iter().map(|p| p.rsplit('/').next().unwrap_or(p).to_string()));
        names.extend(path.split_once('_').map(|(_, rest)| rest.to_string()));
        let json = names.iter().find_map(|n| {
            ["geckolib/models/block", "geckolib/models", "geo/block", "geo", "azurelib/models/block"].iter().find_map(|d| self.read(ns, &format!("assets/{ns}/{d}/{n}.geo.json"))).and_then(|b| crate::game::jar::json(&b))
        })?;
        let tex = pictures.into_iter().chain(names.iter().map(|n| format!("{ns}:entity/{n}"))).find(|t| self.picture(t).is_some())?;
        foreign::bedrock(&json, &mut |part| self.piece(&tex, part, true))
    }

    /// The model a block's thing has in the hand.
    pub(super) fn item_model(&mut self, name: &str) -> Option<String> {
        self.item_models(name).into_iter().next().map(|m| m.0)
    }

    /// The models a thing has in the hand, each moved by so many blocks: named by its item file (since 1.21.4: the first of
    /// those it picks from, all of those it is put together of: a bed's two halves), else `models/item`.
    pub(super) fn item_models(&mut self, name: &str) -> Vec<(String, [f32; 3])> {
        let (ns, path) = split(name);
        fn all(v: &Value) -> Vec<(String, [f32; 3])> {
            let Value::Object(m) = v else { return Vec::new() };
            let by = [0, 1, 2].map(|k| v["transformation"]["translation"][k].as_f64().unwrap_or(0.0) as f32);
            let each = |l: &Value| l.as_array().into_iter().flatten().map(all).collect::<Vec<_>>();
            // By where it is shown: as in a slot.
            if m.get("property").and_then(Value::as_str).is_some_and(|p| p.ends_with("display_context")) {
                let gui = |c: &&Value| c["when"] == "gui" || c["when"].as_array().is_some_and(|w| w.iter().any(|w| w == "gui"));
                let case = v["cases"].as_array().into_iter().flatten().find(gui).map(|c| all(&c["model"]));
                if let Some(l) = case.filter(|l| !l.is_empty()) {
                    return l;
                }
            }
            if let Some(Value::String(s)) = m.get("model") {
                return vec![(s.clone(), by)];
            }
            if m.get("type").and_then(Value::as_str).is_some_and(|t| t.ends_with("composite")) {
                return each(&v["models"]).concat();
            }
            let inner = m.get("model").map(all).unwrap_or_default();
            if !inner.is_empty() {
                return inner;
            }
            // Drawn by the game's code: what it stands on ("base").
            if let Some(Value::String(s)) = m.get("base") {
                return vec![(s.clone(), [0.0; 3])];
            }
            let one = ["fallback", "on_false"].iter().filter_map(|k| m.get(*k)).map(all);
            let many = ["models", "entries", "cases"].iter().filter_map(|k| m.get(*k)).flat_map(each);
            one.chain(many).find(|l| !l.is_empty()).unwrap_or_default()
        }
        let named = self.read(ns, &format!("assets/{ns}/items/{path}.json")).and_then(|b| crate::game::jar::json(&b)).map(|f| all(&f["model"])).unwrap_or_default();
        let ids = if named.is_empty() { vec![(format!("{ns}:item/{path}"), [0.0; 3])] } else { named.into_iter().map(|(m, by)| (full(&m), by)).collect() };
        ids.into_iter().filter(|(id, _)| self.model(id).is_some()).collect()
    }

    /// A thing the game draws by its code (`entity.rs`) in its place.
    pub(super) fn drawn(&mut self, t: &super::entity::Thing) -> Option<Block> {
        let mut textures = HashMap::new();
        for (n, names) in t.textures.iter().enumerate() {
            textures.insert(n.to_string(), names.iter().find(|id| self.picture(id).is_some())?.clone());
        }
        let boxed: Vec<model::Boxed> = t.boxes.iter().map(|e| model::boxed(e, (0, t.y, false), |name, part| self.named_piece(&textures, name, part, true))).collect();
        let aim: Vec<Span> = boxed.iter().map(|b| b.span).collect();
        let solid = if t.solid { aim.clone() } else { Vec::new() };
        let faces = boxed.into_iter().flat_map(|b| b.faces).collect();
        Some(Block { shape: Shape::Model(faces), tint: t.tint.map(Tint::Fixed), holes: true, part: Some(Part { solid, aim }) })
    }

    /// A chest, a shulker box or a head: the game draws them by an entity model with one picture of all its parts
    /// (`textures/entity/chest/normal.png`, 64 × 64), not by a block model. Its boxes are the game's own (`ChestModel`,
    /// `ShulkerModel`, `SkullModel`), each side's part of the picture put on pictures of 16 × 16. Others: None (drawn by their colour).
    fn thing(&mut self, name: &str, props: &[(&str, &str)], textures: &HashMap<String, String>) -> Option<Block> {
        let (ns, path) = split(name);
        let game = ns == "minecraft";
        let prop = |k: &str| props.iter().find(|p| p.0 == k).map_or("", |p| p.1);
        let copper = |p: &str| ["exposed", "weathered", "oxidized"].iter().find(|w| p.contains(*w)).map_or("copper".to_string(), |w| format!("copper_{w}"));
        let chest = match path {
            "chest" => Some("normal".to_string()),
            "trapped_chest" => Some("trapped".to_string()),
            "ender_chest" => Some("ender".to_string()),
            p if p.ends_with("copper_chest") && game => Some(copper(p)),
            // A mod's: its own picture, kept as the game keeps its, else the game's.
            p if !game && (p.ends_with("_chest") || p.starts_with("chest_")) => Some(String::new()),
            _ => None,
        };
        let facing = prop("facing");
        let part = model::Part::new;
        let skull = ["skull", "head"].iter().filter(|_| game).find_map(|w| path.strip_suffix(w)).map(|mob| mob.trim_end_matches("wall_").trim_end_matches('_'));
        if let Some(atlas) = skull.and_then(|mob| match mob {
            "skeleton" | "wither_skeleton" => Some(format!("skeleton/{mob}")),
            "zombie" | "creeper" => Some(format!("{mob}/{mob}")),
            "player" => Some("player/wide/steve".to_string()),
            "piglin" => Some("piglin/piglin".to_string()),
            _ => None,
        }) {
            // A head: standing, turned by sixteenths of a circle; on a wall, a quarter up it and against it.
            let mut parts = vec![part([0, 0], [-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], vec![])];
            if path.starts_with("piglin") {
                parts = vec![
                    part([0, 0], [-5.0, -8.0, -4.0], [10.0, 8.0, 8.0], vec![]),
                    part([31, 1], [-2.0, -4.0, -5.0], [4.0, 4.0, 1.0], vec![]),
                    part([2, 4], [2.0, -2.0, -5.0], [1.0, 2.0, 1.0], vec![]),
                    part([2, 0], [-3.0, -2.0, -5.0], [1.0, 2.0, 1.0], vec![]),
                    part([51, 6], [4.5, -6.0, -2.0], [1.0, 5.0, 4.0], vec![]),
                    part([39, 6], [-5.5, -6.0, -2.0], [1.0, 5.0, 4.0], vec![]),
                ];
            }
            let pictures = self.cut("minecraft", &atlas, &model::rects(&parts))?;
            let wall = path.contains("_wall_");
            let (degrees, [sx, sz]) = match facing {
                "south" => (180.0, [0.0, 1.0]),
                "west" => (270.0, [-1.0, 0.0]),
                "east" => (90.0, [1.0, 0.0]),
                _ => (0.0f32, [0.0, -1.0]),
            };
            let degrees = if wall { degrees } else { prop("rotation").parse::<f32>().unwrap_or(0.0) * 22.5 };
            let at = if wall { [8.0 - sx * 4.0, 4.0, 8.0 - sz * 4.0] } else { [8.0, 0.0, 8.0] };
            let (sin, cos) = (-degrees).to_radians().sin_cos();
            let (faces, spans) = model::thing(&parts, |[x, y, z]| [at[0] - x * cos + z * sin, at[1] - y, at[2] + x * sin + z * cos], &pictures);
            return Some(Block { shape: Shape::Model(faces), tint: None, holes: true, part: Some(Part { solid: spans.clone(), aim: spans }) });
        }
        if let Some(b) = super::entity::of(ns, path, &prop).and_then(|t| self.drawn(&t)) {
            return Some(b);
        }
        // A sign of an older game or a mod: a board (and a post) of its planks, its particles' picture.
        if path.ends_with("_sign") && !path.contains("hanging") {
            let wall = path.ends_with("_wall_sign");
            let y = match facing {
                "south" => 2,
                "west" => 3,
                "east" => 1,
                _ => prop("rotation").parse::<f32>().map_or(0, |r| ((r / 4.0).round() as u8 + 2) % 4),
            };
            let layer = textures.get("particle").and_then(|p| resolve(textures, p)).and_then(|t| self.picture(&t)).unwrap_or(0);
            let parts = foreign::sign(wall);
            let pictures: Vec<(u16, [u32; 2])> = model::rects(&parts).iter().map(|r| (layer, [(16 - r[2].min(16)) / 2, (16 - r[3].min(16)) / 2])).collect();
            let (faces, aim) = model::thing(&parts, |p| model::spin(p, 0, y), &pictures);
            return Some(Block { shape: Shape::Model(faces), tint: None, holes: true, part: Some(Part { solid: Vec::new(), aim }) });
        }
        // Mods' hanging signs, a head of which nothing is known: thin things on a post or a wall, not a block of planks: left out.
        if ["_sign", "_banner", "_head", "_skull"].iter().any(|e| path.ends_with(e)) && (game || path.ends_with("_sign")) {
            return Some(Block { shape: Shape::Skip, ..Default::default() });
        }
        // An older game's bed: as low as it is, of its colour.
        if path.ends_with("_bed") && game {
            let span = [[0.0; 3], [1.0, 9.0 / 16.0, 1.0]];
            return Some(Block { shape: Shape::Cube { sides: [None; 6], tinted: [false; 6], turns: [0; 6], bounds: [0, 9] }, tint: None, holes: false, part: Some(Part { solid: vec![span], aim: vec![span] }) });
        }
        if let Some(kind) = chest {
            // A double chest is two halves, each a little wider, open where they meet (west of the left one, east of
            // the right); the sides between the box and the lid are never seen. The model looks south.
            let (half, x, wide, lock, open) = match prop("type") {
                "left" => ("_left", 0.0, 15.0, (0.0, 1.0), Some(3)),
                "right" => ("_right", 1.0, 15.0, (15.0, 1.0), Some(2)),
                _ => ("", 1.0, 14.0, (7.0, 2.0), None),
            };
            let without = |k: usize| [Some(k), open].into_iter().flatten().collect();
            let parts = [
                part([0, 19], [x, 0.0, 1.0], [wide, 10.0, 14.0], without(0)),
                part([0, 0], [x, 9.0, 1.0], [wide, 5.0, 14.0], without(1)),
                part([0, 0], [lock.0, 7.0, 15.0], [lock.1, 4.0, 1.0], without(5)),
            ];
            let rects = model::rects(&parts);
            let own = match game {
                true => self.cut("minecraft", &format!("chest/{kind}{half}"), &rects),
                false => ["", "normal_"].iter().flat_map(|a| [path, path.trim_end_matches("_chest")].map(|p| format!("{a}{p}"))).find_map(|p| self.cut(ns, &format!("chest/{p}{half}"), &rects)),
            };
            let pictures = own.or_else(|| self.cut("minecraft", &format!("chest/normal{half}"), &rects))?;
            let y = match facing {
                "south" => 0,
                "west" => 1,
                "east" => 3,
                _ => 2,
            };
            let (faces, spans) = model::thing(&parts, |p| model::spin(p, 0, y), &pictures);
            return Some(Block { shape: Shape::Model(faces), tint: None, holes: true, part: Some(Part { solid: spans[..2].to_vec(), aim: spans }) });
        }
        let kind = match path {
            "shulker_box" if game => "shulker".to_string(),
            p => format!("shulker_{}", p.strip_suffix("_shulker_box").filter(|_| game)?),
        };
        // The model stands on its head, its top where the box faces; the lid lies over the box's upper half.
        let parts = [part([0, 0], [-8.0, 8.0, -8.0], [16.0, 12.0, 16.0], vec![]), part([0, 28], [-8.0, 16.0, -8.0], [16.0, 8.0, 16.0], vec![])];
        let pictures = self.cut("minecraft", &format!("shulker/{kind}"), &model::rects(&parts))?;
        let turn = |[x, y, z]: [f32; 3]| match facing {
            "down" => [x, -y, -z],
            "north" => [-x, -z, -y],
            "south" => [x, -z, y],
            "west" => [-y, -z, x],
            "east" => [y, -z, -x],
            _ => [x, y, z],
        };
        let (faces, _) = model::thing(&parts, |[x, y, z]| turn([x, 16.0 - y, -z]).map(|c| c + 8.0), &pictures);
        Some(Block { shape: Shape::Model(faces), tint: None, holes: true, part: None })
    }

    /// Parts of a big picture (`textures/entity/…`, 64 wide or as many times bigger) put on pictures of 16 × 16: each
    /// part's (x, y, width, height, in its 64ths) picture and place there.
    fn cut(&mut self, ns: &str, atlas: &str, rects: &[[u32; 4]]) -> Option<Vec<(u16, [u32; 2])>> {
        let (places, count) = model::pack(&rects.iter().map(|r| [r[2], r[3]]).collect::<Vec<_>>());
        let key = |n: usize| format!("{ns}:{atlas}#{n}");
        if !self.found.contains_key(&key(0)) {
            let png = self.read(ns, &format!("assets/{ns}/textures/entity/{atlas}.png"))?;
            let img = image::load_from_memory(&png).ok()?.to_rgba8();
            let k = img.width() / 64;
            if k == 0 || rects.iter().any(|r| (r[1] + r[3]) * k > img.height()) {
                return None;
            }
            let mut tiles = vec![vec![0u8; TILE * TILE * 4]; count];
            for (&[x, y, w, h], &(n, [tx, ty])) in rects.iter().zip(&places) {
                for (dx, dy) in (0..h).flat_map(|dy| (0..w).map(move |dx| (dx, dy))) {
                    let (px, py) = ((x + dx) * k, (y + dy) * k);
                    if px < img.width() && py < img.height() && tx + dx < 16 && ty + dy < 16 {
                        let o = ((ty + dy) as usize * TILE + (tx + dx) as usize) * 4;
                        tiles[n][o..o + 4].copy_from_slice(&img.get_pixel(px, py).0);
                    }
                }
            }
            for (n, t) in tiles.into_iter().enumerate() {
                let layer = self.add(t);
                self.found.insert(key(n), layer);
            }
        }
        places.iter().map(|&(n, at)| Some((self.found.get(&key(n)).copied().flatten()?, at))).collect()
    }

    /// A picture made here (`tile`'s size): its number, if the graphics card's array has room.
    fn add(&mut self, t: Vec<u8>) -> Option<u16> {
        if self.tiles.len() >= crate::os::PICTURES {
            return None;
        }
        self.holes.push(t.chunks(4).any(|p| p[3] < HOLE));
        self.sheer.push(t.chunks(4).filter(|p| (HOLE..230).contains(&p[3])).count() * 4 > TILE * TILE);
        self.tiles.push(t);
        Some((self.tiles.len() - 1) as u16)
    }

    /// The picture of texture `id` ("minecraft:block/stone"): its number, read the first time it is asked for. A texture
    /// that moves (a strip of frames with its `.mcmeta`) keeps its frames too.
    pub(super) fn picture(&mut self, id: &str) -> Option<u16> {
        if let Some(l) = self.found.get(id) {
            return *l;
        }
        let (ns, path) = split(id);
        let file = format!("assets/{ns}/textures/{path}.png");
        let png = self.read(ns, &file);
        // No more than one scene holds (`os::PICTURES`): past it, blocks keep their colour.
        let layer = png.as_deref().and_then(|b| tile(b, 0)).and_then(|t| self.add(t));
        if let (Some(layer), Some(png)) = (layer, png)
            && let Some(meta) = self.read(ns, &format!("{file}.mcmeta")).and_then(|b| crate::game::jar::json(&b))
            && let Some((frames, order)) = frames(&png, &meta["animation"])
        {
            let holes = self.holes[layer as usize];
            self.moving.push(Moving { layer, frames: frames.iter().map(|t| all_levels(t, holes).concat()).collect(), order });
        }
        self.found.insert(id.to_string(), layer);
        layer
    }

    /// The part `r` (its corners, sixteenths) of texture `id`: its picture's number and where the part is on it. Of a
    /// texture bigger than a picture (a mod's model with one picture of all its parts) the part alone is kept, as fine as
    /// it is, several small ones on one picture — made 16 × 16 as a whole, its details would be lost. `apart`: it may be.
    fn piece(&mut self, id: &str, r: [f32; 4], apart: bool) -> (u16, [f32; 4]) {
        if apart
            && let Some(img) = self.image(id)
            && let Some(p) = self.cut_out(id, &img, r)
        {
            return p;
        }
        (self.picture(id).unwrap_or(0), r)
    }

    /// A part of the texture a face names ("#side"), else of the model's particles' (a mod's own mistake: the game shows its
    /// black and pink there).
    pub(super) fn named_piece(&mut self, textures: &HashMap<String, String>, name: &str, part: [f32; 4], apart: bool) -> (u16, [f32; 4]) {
        let found = [name, "#particle"].into_iter().filter_map(|n| resolve(textures, n)).map(|id| self.piece(&id, part, apart)).find(|p| p.0 != 0);
        found.unwrap_or((0, part))
    }

    /// Texture `id` whole, where it is bigger than a picture (and does not move).
    fn image(&mut self, id: &str) -> Option<std::sync::Arc<image::RgbaImage>> {
        if let Some(i) = self.big.get(id) {
            return i.clone();
        }
        let (ns, path) = split(id);
        let file = format!("assets/{ns}/textures/{path}.png");
        let img = self.read(ns, &file).and_then(|b| picture_of(&b)).filter(|i| i.width() > TILE as u32 && i.height() >= TILE as u32).map(std::sync::Arc::new);
        let img = img.filter(|_| self.read(ns, &format!("{file}.mcmeta")).is_none());
        if self.big.len() >= BIG {
            self.big.clear();
        }
        self.big.insert(id.to_string(), img.clone());
        img
    }

    fn cut_out(&mut self, id: &str, img: &image::RgbaImage, r: [f32; 4]) -> Option<(u16, [f32; 4])> {
        let (kx, ky) = (img.width() as f32 / 16.0, img.height() as f32 / 16.0);
        let (u0, v0, u1, v1) = (r[0].min(r[2]).max(0.0) * kx, r[1].min(r[3]).max(0.0) * ky, r[0].max(r[2]).min(16.0) * kx, r[1].max(r[3]).min(16.0) * ky);
        let (x, y) = (u0.floor() as u32, v0.floor() as u32);
        let (w, h) = (((u1.ceil() as u32).min(img.width())).checked_sub(x)?.max(1), ((v1.ceil() as u32).min(img.height())).checked_sub(y)?.max(1));
        // Bigger than a picture: made as small.
        let (sx, sy) = ((16.0 / w as f32).min(1.0), (16.0 / h as f32).min(1.0));
        let (pw, ph) = (w.min(16), h.min(16));
        let key = format!("{id}#{x},{y},{w},{h}");
        let (layer, [tx, ty]) = match self.pieces.get(&key) {
            Some(p) => *p,
            None => {
                let part = image::imageops::crop_imm(img, x, y, w, h).to_image();
                let part = if (pw, ph) == (w, h) { part } else { image::imageops::resize(&part, pw, ph, image::imageops::FilterType::Triangle) };
                let free = self.room.iter_mut().find_map(|(layer, shelves)| shelves.put([pw, ph]).map(|at| (*layer, at)));
                let (layer, at) = match free {
                    Some(p) => p,
                    None => {
                        let layer = self.add(vec![0; TILE * TILE * 4])?;
                        let mut shelves = model::Shelves::default();
                        let at = shelves.put([pw, ph])?;
                        self.room.push((layer, shelves));
                        (layer, at)
                    }
                };
                for (dx, dy, p) in part.enumerate_pixels() {
                    let o = ((at[1] + dy) as usize * TILE + (at[0] + dx) as usize) * 4;
                    self.tiles[layer as usize][o..o + 4].copy_from_slice(&p.0);
                }
                let place = (layer, at.map(|v| v as f32));
                self.pieces.insert(key, place);
                place
            }
        };
        let (px, py) = (|u: f32| tx + (u * kx - x as f32) * sx, |v: f32| ty + (v * ky - y as f32) * sy);
        Some((layer, [px(r[0]), py(r[1]), px(r[2]), py(r[3])]))
    }

    /// A picture's pixels, 16 × 16 RGBA.
    pub(super) fn tile(&self, layer: u16) -> &[u8] {
        &self.tiles[layer as usize]
    }

    /// Whether one sees through picture `layer` as a whole.
    pub fn sheer(&self, layer: u16) -> bool {
        self.sheer[layer as usize]
    }

    /// The pictures that move.
    pub fn moving(&mut self) -> Vec<Moving> {
        std::mem::take(&mut self.moving)
    }

    /// How many pictures there are (the white one too).
    pub fn count(&self) -> usize {
        self.tiles.len()
    }

    /// Every level of every picture, ready for the graphics card: level after level, in each the pictures one after
    /// another. A smaller level averages the visible pixels; a picture with holes keeps hard holes (a pixel is solid
    /// where most of the four under it are), so leaves stay leaves far away.
    pub fn levels(&self) -> Vec<Vec<u8>> {
        self.levels_from(0)
    }

    /// The same of the pictures from number `from` on.
    pub fn levels_from(&self, from: usize) -> Vec<Vec<u8>> {
        let each: Vec<Vec<Vec<u8>>> = self.tiles.iter().zip(&self.holes).skip(from).map(|(t, &h)| all_levels(t, h)).collect();
        (0..LEVELS).map(|k| each.iter().flat_map(|l| l[k].iter().copied()).collect()).collect()
    }

    /// The colours of grass, leaves and water in a biome ("minecraft:plains"): from its file, else as in plains.
    pub fn biome(&mut self, id: &str) -> Biome {
        if let Some(b) = self.biomes.get(id) {
            return *b;
        }
        let (ns, path) = split(id);
        let file = self.read(ns, &format!("data/{ns}/worldgen/biome/{path}.json")).and_then(|b| crate::game::jar::json(&b));
        let b = match file {
            Some(f) => {
                if self.maps.is_none() {
                    let map = |me: &mut Pictures, name: &str| me.read("minecraft", &format!("assets/minecraft/textures/colormap/{name}.png")).and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.to_rgba8());
                    self.maps = Some([map(self, "grass"), map(self, "foliage")]);
                }
                let maps = self.maps.as_ref().map_or([None, None], |m| [m[0].as_ref(), m[1].as_ref()]);
                biome_colors(&f, maps)
            }
            None => Biome::default(),
        };
        self.biomes.insert(id.to_string(), b);
        b
    }
}

/// A biome's colours from its file: the colours it names, else the place its warmth and rain give on the colour maps;
/// swamps and dark forests change their grass as the game does.
fn biome_colors(f: &Value, [grass, foliage]: [Option<&image::RgbaImage>; 2]) -> Biome {
    let effects = &f["effects"];
    let (t, rain) = (f["temperature"].as_f64().unwrap_or(0.8), f["downfall"].as_f64().unwrap_or(0.4));
    let on = |map: Option<&image::RgbaImage>, or: [u8; 3]| {
        let Some(m) = map.filter(|m| m.width() >= 256 && m.height() >= 256) else { return or };
        let t = t.clamp(0.0, 1.0);
        let rain = rain.clamp(0.0, 1.0) * t;
        let p = m.get_pixel(((1.0 - t) * 255.0) as u32, ((1.0 - rain) * 255.0) as u32).0;
        [p[0], p[1], p[2]]
    };
    let mut grass = color(&effects["grass_color"]).unwrap_or_else(|| on(grass, GRASS));
    match effects["grass_color_modifier"].as_str() {
        Some("swamp") => grass = [0x4C, 0x76, 0x3C],
        Some("dark_forest") => {
            let v = (u32::from_be_bytes([0, grass[0], grass[1], grass[2]]) & 0xFEFEFE).wrapping_add(0x28340A) >> 1;
            grass = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
        }
        _ => {}
    }
    Biome { grass, foliage: color(&effects["foliage_color"]).unwrap_or_else(|| on(foliage, FOLIAGE)), water: color(&effects["water_color"]).unwrap_or(WATER) }
}

/// A colour as biome files write it: "#3f76e4" (since 26.1) or a number (before).
fn color(v: &Value) -> Option<[u8; 3]> {
    let n = match v {
        Value::String(s) => u32::from_str_radix(s.strip_prefix('#')?, 16).ok()?,
        Value::Number(n) => n.as_u64()? as u32,
        _ => return None,
    };
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// A picture's PNG, no bigger than a texture ever is.
fn picture_of(png: &[u8]) -> Option<image::RgbaImage> {
    // A texture of 1024 pixels a side, four such frames; a strip of small ones is as long as it likes. No bigger: a few are in
    // memory at once, and a file of a few kilobytes may say it is of any size.
    const MOST: u64 = 4 << 20;
    let open = || image::ImageReader::new(std::io::Cursor::new(png)).with_guessed_format().ok();
    let (w, h) = open()?.into_dimensions().ok()?;
    if w > 1024 || h > 16384 || w as u64 * h as u64 > MOST {
        return None;
    }
    let mut r = open()?;
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height, limits.max_alloc) = (Some(1024), Some(16384), Some(64 << 20));
    r.limits(limits);
    Some(r.decode().ok()?.to_rgba8())
}

/// A moving texture: its frames, 16 × 16 each, and their order with how many ticks each is shown.
type Frames = (Vec<Vec<u8>>, Vec<(u16, u16)>);

/// A texture's frames by its `.mcmeta`; None where it does not move.
fn frames(png: &[u8], animation: &Value) -> Option<Frames> {
    const MOST: u32 = 64;
    let img = picture_of(png)?;
    let side = img.width();
    let count = (img.height() / side.max(1)).min(MOST);
    if !animation.is_object() || count < 2 {
        return None;
    }
    let ticks = |v: &Value| v.as_u64().map(|t| t.clamp(1, 10_000) as u16);
    let each = ticks(&animation["frametime"]).unwrap_or(1);
    let order: Vec<(u16, u16)> = match animation["frames"].as_array() {
        Some(list) => list
            .iter()
            .filter_map(|f| match f.as_u64() {
                Some(n) => Some((n as u16, each)),
                None => Some((f["index"].as_u64()? as u16, ticks(&f["time"]).unwrap_or(each))),
            })
            .filter(|f| (f.0 as u32) < count)
            .collect(),
        None => (0..count as u16).map(|n| (n, each)).collect(),
    };
    let frames = (0..count).map(|n| square(&img, n * side, side)).collect();
    (!order.is_empty()).then_some((frames, order))
}

/// A picture's levels, one after another: 16 × 16 and down to one pixel. A hole has the colour of what is seen of it (and is
/// a hole all the same): between two levels the card mixes them, and a black hole would darken a blade of grass.
fn all_levels(t: &[u8], holes: bool) -> Vec<Vec<u8>> {
    let mut out = vec![t.to_vec()];
    for k in 1..LEVELS {
        out.push(shrink(&out[k - 1], (TILE >> k) * 2, holes));
    }
    if holes {
        let seen: Vec<&[u8; 4]> = t.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).collect();
        let mean: [u8; 3] = std::array::from_fn(|c| (seen.iter().map(|p| p[c] as u32).sum::<u32>() / (seen.len() as u32).max(1)) as u8);
        for p in out.iter_mut().flat_map(|l| l.as_chunks_mut::<4>().0.iter_mut()).filter(|p| p[3] == 0) {
            p[..3].copy_from_slice(&mean);
        }
    }
    out
}

/// A picture from its PNG: frame `n` of a strip (the square so many down), 16 × 16.
fn tile(png: &[u8], n: u32) -> Option<Vec<u8>> {
    let img = picture_of(png)?;
    let side = img.width().min(img.height());
    (side > 0).then(|| square(&img, n * side, side))
}

/// The square of `side` pixels of a texture at height `y`, 16 × 16.
fn square(img: &image::RgbaImage, y: u32, side: u32) -> Vec<u8> {
    let frame = image::imageops::crop_imm(img, 0, y, side, side).to_image();
    let frame = if side as usize == TILE {
        frame
    } else {
        let filter = if (side as usize) < TILE { image::imageops::FilterType::Nearest } else { image::imageops::FilterType::Triangle };
        image::imageops::resize(&frame, TILE as u32, TILE as u32, filter)
    };
    frame.into_raw()
}

/// A picture half the size of `t` (`side` pixels a side): each pixel from the four under it.
fn shrink(t: &[u8], side: usize, holes: bool) -> Vec<u8> {
    let half = side / 2;
    let mut out = vec![0; half * half * 4];
    for y in 0..half {
        for x in 0..half {
            let px = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| ((y * 2 + dy) * side + x * 2 + dx) * 4);
            let weight: u32 = px.iter().map(|&i| t[i + 3] as u32).sum();
            let o = (y * half + x) * 4;
            for c in 0..3 {
                // Weighted by how visible each is: no dark edges from the colour of the holes.
                let sum: u32 = px.iter().map(|&i| t[i + c] as u32 * t[i + 3] as u32).sum();
                out[o + c] = sum.checked_div(weight).unwrap_or(0) as u8;
            }
            out[o + 3] = if holes {
                if px.iter().filter(|&&i| t[i + 3] >= HOLE).count() * 2 >= 4 { 255 } else { 0 }
            } else {
                (weight / 4) as u8
            };
        }
    }
    out
}

/// The blockstate's variant for a block's state: the first whose conditions the state meets (an older world's block,
/// with no state, takes the first). Of `multipart`, the first part that applies. Of several choices, the first.
fn variant<'v>(file: &'v Value, props: &[(&str, &str)]) -> Option<&'v Value> {
    let first = |v: &'v Value| match v {
        Value::Array(a) => a.first(),
        v => Some(v),
    };
    let has = |k: &str, v: &str| props.iter().any(|&(pk, pv)| pk == k && pv == v);
    if let Some(vars) = file["variants"].as_object() {
        let fits = |key: &str| key.split(',').filter(|c| !c.is_empty()).all(|c| c.split_once('=').is_some_and(|(k, v)| has(k, v)));
        return vars.iter().find(|(k, _)| fits(k)).or_else(|| vars.iter().next()).and_then(|(_, v)| first(v));
    }
    let parts = file["multipart"].as_array()?;
    parts.iter().find(|p| p.get("when").is_none_or(|w| when(w, &has))).or_else(|| parts.first()).and_then(|p| first(&p["apply"]))
}

/// The state a block has by itself, as a palette writes one, of the properties its blockstate file knows. Which it is is
/// in the game's code only; these are its rules for its own blocks, and mods follow them: a block looks north, a log
/// stands, a slab is the lower one, nothing is lit, open or joined.
fn usual_state(path: &str, file: &Value) -> String {
    let mut known: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    let mut learn = |k: &str, v: &str| {
        let values = known.entry(k.to_string()).or_default();
        v.split('|').filter(|v| !values.iter().any(|x| x == v)).map(String::from).collect::<Vec<_>>().into_iter().for_each(|v| values.push(v));
    };
    for key in file["variants"].as_object().into_iter().flat_map(|v| v.keys()) {
        key.split(',').filter_map(|c| c.split_once('=')).for_each(|(k, v)| learn(k, v));
    }
    fn conditions(w: &Value, learn: &mut dyn FnMut(&str, &str)) {
        for (k, v) in w.as_object().into_iter().flatten() {
            match v {
                Value::Array(a) => a.iter().for_each(|w| conditions(w, learn)),
                Value::String(s) => learn(k, s),
                v => learn(k, &v.to_string()),
            }
        }
    }
    file["multipart"].as_array().into_iter().flatten().for_each(|p| conditions(&p["when"], &mut learn));
    let state: Vec<String> = known.iter().map(|(k, values)| format!("{k}={}", usual(path, k, values))).collect();
    state.join(",")
}

/// What a property of block `path` is by itself, of the values its blockstate file names.
fn usual(path: &str, property: &str, values: &[String]) -> String {
    let has = |v: &str| values.iter().any(|x| x == v);
    let pick = |list: &[&str]| list.iter().find(|v| has(v)).map(|v| v.to_string());
    if values.iter().all(|v| v == "true" || v == "false") {
        let on = match property {
            "lit" => path.ends_with("campfire"),
            "up" | "down" | "north" | "south" | "east" | "west" => path.contains("mushroom") || (property == "up" && path.ends_with("_wall")),
            "enabled" | "bottom" if path == "hopper" || path == "pale_moss_carpet" => true,
            _ => false,
        };
        return on.to_string();
    }
    if let Some(least) = values.iter().map(|v| v.parse::<i32>().ok()).collect::<Option<Vec<_>>>().and_then(|n| n.into_iter().min()) {
        return least.to_string();
    }
    let usual = match property {
        "facing" if path == "hopper" => pick(&["down"]),
        "facing" if path == "observer" => pick(&["south"]),
        "facing" if ["shulker_box", "end_rod", "lightning_rod", "_bud", "amethyst_cluster"].iter().any(|e| path.ends_with(e)) => pick(&["up"]),
        "facing" => pick(&["north"]),
        "axis" => pick(&["y", "x"]),
        // A wall's and redstone's sides: joined to nothing.
        "north" | "south" | "east" | "west" => Some("none".into()),
        _ => None,
    };
    // What the game's own properties are: a door's lower half, a stair's lower half and straight, a rail north to
    // south, a button on a wall, a bell on the floor, dripstone's tip.
    const USUAL: [&str; 20] = ["none", "single", "lower", "bottom", "straight", "north_south", "foot", "left", "wall", "floor", "north_up", "compare", "tip", "up", "normal", "inactive", "unconnected", "standing", "uprooted", "base"];
    usual.or_else(|| pick(&USUAL)).or_else(|| values.first().cloned()).unwrap_or_default()
}

/// What a blockstate puts in a block: its variant for the state, or every part of a `multipart` that applies (a
/// fence's post and the arms the state names); the first choice of each.
fn applied<'v>(file: &'v Value, props: &[(&str, &str)]) -> Vec<&'v Value> {
    let has = |k: &str, v: &str| props.iter().any(|&(pk, pv)| pk == k && pv == v);
    let parts: Vec<&Value> = file["multipart"].as_array().into_iter().flatten().filter(|p| p.get("when").is_none_or(|w| when(w, &has))).filter_map(|p| match &p["apply"] {
        Value::Array(a) => a.first(),
        v => Some(v),
    }).collect();
    if parts.is_empty() { variant(file, props).into_iter().collect() } else { parts }
}

/// Whether a `multipart` condition holds: every property one of its values ("north|south"), or OR / AND of them.
fn when(w: &Value, has: &dyn Fn(&str, &str) -> bool) -> bool {
    if let Some(any) = w["OR"].as_array() {
        return any.iter().any(|c| when(c, has));
    }
    if let Some(all) = w["AND"].as_array() {
        return all.iter().all(|c| when(c, has));
    }
    w.as_object().is_some_and(|m| {
        m.iter().all(|(k, v)| {
            let want = v.as_str().map_or_else(|| v.to_string(), String::from);
            want.split('|').any(|x| has(k, x))
        })
    })
}

/// A model's or texture's id with its namespace.
fn full(id: &str) -> String {
    if id.contains(':') { id.to_string() } else { format!("minecraft:{id}") }
}

fn split(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or(("minecraft", id))
}

/// A texture named in a model ("#side", "block/stone"), its `#` references followed; with its namespace.
pub(super) fn resolve(textures: &HashMap<String, String>, name: &str) -> Option<String> {
    let mut v = name.to_string();
    for _ in 0..8 {
        match v.strip_prefix('#') {
            Some(k) => v = textures.get(k)?.clone(),
            None => return Some(full(&v)),
        }
    }
    None
}

/// Whether a model is one box as wide as the block, its pictures as the world would lay them, each side there: such
/// blocks side by side can share faces. More boxes of the same size lay pictures over it (a grass block's sides).
fn cube(elements: &[Value], x: u8) -> bool {
    let first = &elements[0];
    let wide = [0, 2].iter().all(|&a| first["from"][a].as_f64() == Some(0.0) && first["to"][a].as_f64() == Some(16.0));
    let (low, high) = (first["from"][1].as_f64().unwrap_or(-1.0), first["to"][1].as_f64().unwrap_or(-1.0));
    let side = |k: usize| elements.iter().find(|e| e["faces"][SIDES[k]].is_object());
    wide && low.fract() == 0.0
        && high.fract() == 0.0
        && (0.0..high).contains(&low)
        && high <= 16.0
        && (x == 0 || (low, high) == (0.0, 16.0))
        && elements.iter().all(|e| e.get("rotation").is_none() && e["from"] == first["from"] && e["to"] == first["to"])
        && (0..6).all(|k| side(k).is_some_and(|e| model::plain_uv(k, e, &e["faces"][SIDES[k]])))
}

/// The colour the game gives a block by its state: redstone by its power, a stem by its age.
fn state_tint(path: &str, props: &[(&str, &str)]) -> Option<Tint> {
    let n = |k: &str| props.iter().find(|p| p.0 == k).and_then(|p| p.1.parse::<f32>().ok());
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    match path {
        "redstone_wire" => {
            let f = n("power").unwrap_or(0.0) / 15.0;
            Some(Tint::Fixed([byte(f * 0.6 + if f > 0.0 { 0.4 } else { 0.3 }), byte(f * f * 0.7 - 0.5), byte(f * f * 0.6 - 0.7)]))
        }
        "melon_stem" | "pumpkin_stem" => {
            let age = n("age").unwrap_or(7.0);
            Some(Tint::Fixed([byte(age * 32.0 / 255.0), byte(1.0 - age * 8.0 / 255.0), byte(age * 4.0 / 255.0)]))
        }
        "attached_melon_stem" | "attached_pumpkin_stem" => Some(Tint::Fixed([0xE0, 0xC7, 0x1C])),
        // Their stems and leaves; the petals are not coloured.
        "pink_petals" | "wildflowers" => Some(Tint::Grass),
        _ => None,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::io::Write as _;

    pub(in crate::world) fn png(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        image::RgbaImage::from_fn(w, h, |x, y| image::Rgba(f(x, y))).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
        out
    }

    /// A made-up game jar: stone, oak leaves (holes, coloured), grass (crossed, coloured), tall grass (two halves),
    /// a torch, water (an animated strip), a grass block whose top is coloured, a lamp with a 32-pixel picture; plains
    /// and a swamp, and the colour maps.
    pub(in crate::world) fn jar(dir: &Path) -> PathBuf {
        let path = dir.join("game.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        let cube = r##"{"elements": [{"from": [0,0,0], "to": [16,16,16], "faces": {"down": {"texture": "#down"}, "up": {"texture": "#up"}, "north": {"texture": "#north"}, "south": {"texture": "#south"}, "west": {"texture": "#west"}, "east": {"texture": "#east"}}}]}"##;
        let cross = r##"{"elements": [{"from": [0.8,0,8], "to": [15.2,16,8], "faces": {"north": {"texture": "#cross", "tintindex": 0}, "south": {"texture": "#cross", "tintindex": 0}}}]}"##;
        let state = |m: &str| format!(r#"{{"variants": {{"": {{"model": "minecraft:block/{m}"}}}}}}"#);
        let files: Vec<(String, Vec<u8>)> = vec![
            ("assets/minecraft/models/block/cube.json".into(), cube.into()),
            ("assets/minecraft/models/block/cube_all.json".into(), br##"{"parent": "block/cube", "textures": {"particle": "#all", "down": "#all", "up": "#all", "north": "#all", "east": "#all", "south": "#all", "west": "#all"}}"##.to_vec()),
            ("assets/minecraft/models/block/leaves.json".into(), br##"{"elements": [{"from": [0,0,0], "to": [16,16,16], "faces": {"down": {"texture": "#all", "tintindex": 0}, "up": {"texture": "#all", "tintindex": 0}, "north": {"texture": "#all", "tintindex": 0}, "south": {"texture": "#all", "tintindex": 0}, "west": {"texture": "#all", "tintindex": 0}, "east": {"texture": "#all", "tintindex": 0}}}]}"##.to_vec()),
            ("assets/minecraft/models/block/tinted_cross.json".into(), cross.into()),
            ("assets/minecraft/models/block/template_torch.json".into(), br##"{"elements": [{"from": [7,0,7], "to": [9,10,9], "faces": {"up": {"texture": "#torch"}}}]}"##.to_vec()),
            ("assets/minecraft/blockstates/stone.json".into(), state("stone").into()),
            ("assets/minecraft/models/block/stone.json".into(), br#"{"parent": "minecraft:block/cube_all", "textures": {"all": "minecraft:block/stone"}}"#.to_vec()),
            ("assets/minecraft/textures/block/stone.png".into(), png(16, 16, |_, _| [120, 120, 120, 255])),
            ("assets/minecraft/blockstates/oak_leaves.json".into(), state("oak_leaves").into()),
            ("assets/minecraft/models/block/oak_leaves.json".into(), br#"{"parent": "minecraft:block/leaves", "textures": {"all": "minecraft:block/oak_leaves"}}"#.to_vec()),
            ("assets/minecraft/textures/block/oak_leaves.png".into(), png(16, 16, |x, y| if (x + y) % 3 == 0 { [0, 0, 0, 0] } else { [150, 150, 150, 255] })),
            ("assets/minecraft/blockstates/short_grass.json".into(), state("short_grass").into()),
            ("assets/minecraft/models/block/short_grass.json".into(), br#"{"parent": "minecraft:block/tinted_cross", "textures": {"cross": "minecraft:block/short_grass"}}"#.to_vec()),
            ("assets/minecraft/textures/block/short_grass.png".into(), png(16, 16, |x, _| if x < 8 { [0, 0, 0, 0] } else { [140, 140, 140, 255] })),
            ("assets/minecraft/blockstates/tall_grass.json".into(), br#"{"variants": {"half=lower": {"model": "minecraft:block/tall_grass_bottom"}, "half=upper": {"model": "minecraft:block/tall_grass_top"}}}"#.to_vec()),
            ("assets/minecraft/models/block/tall_grass_bottom.json".into(), br#"{"parent": "minecraft:block/tinted_cross", "textures": {"cross": "minecraft:block/tall_grass_bottom"}}"#.to_vec()),
            ("assets/minecraft/models/block/tall_grass_top.json".into(), br#"{"parent": "minecraft:block/tinted_cross", "textures": {"cross": "minecraft:block/tall_grass_top"}}"#.to_vec()),
            ("assets/minecraft/textures/block/tall_grass_bottom.png".into(), png(16, 16, |_, _| [100, 100, 100, 255])),
            ("assets/minecraft/textures/block/tall_grass_top.png".into(), png(16, 16, |_, _| [110, 110, 110, 255])),
            ("assets/minecraft/blockstates/torch.json".into(), state("torch").into()),
            ("assets/minecraft/models/block/torch.json".into(), br#"{"parent": "minecraft:block/template_torch", "textures": {"torch": "minecraft:block/torch"}}"#.to_vec()),
            ("assets/minecraft/blockstates/water.json".into(), state("water").into()),
            ("assets/minecraft/models/block/water.json".into(), br#"{"textures": {"particle": "block/water_still"}}"#.to_vec()),
            ("assets/minecraft/textures/block/water_still.png".into(), png(16, 64, |_, y| if y < 16 { [200, 200, 200, 180] } else { [0, 0, 255, 255] })),
            ("assets/minecraft/blockstates/grass_block.json".into(), state("grass_block").into()),
            ("assets/minecraft/models/block/grass_block.json".into(), br##"{"textures": {"particle": "block/dirt", "top": "block/grass_block_top", "side": "block/dirt", "overlay": "block/oak_leaves"}, "elements": [{"from": [0,0,0], "to": [16,16,16], "faces": {"up": {"texture": "#top", "tintindex": 0}, "down": {"texture": "#side"}, "north": {"texture": "#side"}, "south": {"texture": "#side"}, "west": {"texture": "#side"}, "east": {"texture": "#side"}}}, {"from": [0,0,0], "to": [16,16,16], "faces": {"north": {"texture": "#overlay", "tintindex": 0}, "south": {"texture": "#overlay", "tintindex": 0}}}]}"##.to_vec()),
            ("assets/minecraft/textures/block/grass_block_top.png".into(), png(16, 16, |_, _| [150, 150, 150, 255])),
            ("assets/minecraft/textures/block/dirt.png".into(), png(16, 16, |_, _| [120, 80, 50, 255])),
            ("assets/minecraft/blockstates/lamp.json".into(), state("lamp").into()),
            ("assets/minecraft/models/block/lamp.json".into(), br#"{"parent": "block/cube_all", "textures": {"all": "block/lamp"}}"#.to_vec()),
            ("assets/minecraft/textures/block/lamp.png".into(), png(32, 32, |x, _| if x < 16 { [255, 0, 0, 255] } else { [0, 0, 255, 255] })),
            ("assets/minecraft/models/block/cube_column.json".into(), br##"{"parent": "block/cube", "textures": {"particle": "#side", "down": "#end", "up": "#end", "north": "#side", "east": "#side", "south": "#side", "west": "#side"}}"##.to_vec()),
            ("assets/minecraft/blockstates/oak_log.json".into(), br#"{"variants": {"axis=x": {"model": "minecraft:block/oak_log", "x": 90, "y": 90}, "axis=y": {"model": "minecraft:block/oak_log"}, "axis=z": {"model": "minecraft:block/oak_log", "x": 90}}}"#.to_vec()),
            ("assets/minecraft/models/block/oak_log.json".into(), br#"{"parent": "minecraft:block/cube_column", "textures": {"end": "minecraft:block/oak_log_top", "side": "minecraft:block/oak_log"}}"#.to_vec()),
            ("assets/minecraft/textures/block/oak_log_top.png".into(), png(16, 16, |_, _| [180, 150, 90, 255])),
            ("assets/minecraft/textures/block/oak_log.png".into(), png(16, 16, |_, _| [90, 70, 40, 255])),
            ("assets/minecraft/models/block/orientable.json".into(), br##"{"parent": "block/cube", "textures": {"particle": "#front", "down": "#top", "up": "#top", "north": "#front", "east": "#side", "south": "#side", "west": "#side"}}"##.to_vec()),
            ("assets/minecraft/blockstates/furnace.json".into(), br#"{"variants": {"facing=east,lit=false": {"model": "minecraft:block/furnace", "y": 90}, "facing=north,lit=false": {"model": "minecraft:block/furnace"}}}"#.to_vec()),
            ("assets/minecraft/models/block/furnace.json".into(), br#"{"parent": "minecraft:block/orientable", "textures": {"front": "minecraft:block/furnace_front", "side": "minecraft:block/furnace_side", "top": "minecraft:block/furnace_top"}}"#.to_vec()),
            ("assets/minecraft/textures/block/furnace_front.png".into(), png(16, 16, |_, _| [60, 60, 60, 255])),
            ("assets/minecraft/textures/block/furnace_side.png".into(), png(16, 16, |_, _| [130, 130, 130, 255])),
            ("assets/minecraft/textures/block/furnace_top.png".into(), png(16, 16, |_, _| [100, 100, 100, 255])),
            ("assets/minecraft/blockstates/snow.json".into(), br#"{"variants": {"layers=1": {"model": "minecraft:block/snow_height2"}, "layers=8": {"model": "minecraft:block/snow_block"}}}"#.to_vec()),
            ("assets/minecraft/models/block/snow_height2.json".into(), br##"{"textures": {"particle": "block/snow", "texture": "block/snow"}, "elements": [{"from": [0,0,0], "to": [16,2,16], "faces": {"down": {"texture": "#texture"}, "up": {"texture": "#texture"}, "north": {"texture": "#texture"}, "south": {"texture": "#texture"}, "west": {"texture": "#texture"}, "east": {"texture": "#texture"}}}]}"##.to_vec()),
            ("assets/minecraft/models/block/snow_block.json".into(), br#"{"parent": "block/cube_all", "textures": {"all": "block/snow"}}"#.to_vec()),
            ("assets/minecraft/textures/block/snow.png".into(), png(16, 16, |_, _| [250, 250, 250, 255])),
            ("assets/minecraft/blockstates/oak_slab.json".into(), br#"{"variants": {"type=bottom": {"model": "minecraft:block/oak_slab"}, "type=top": {"model": "minecraft:block/oak_slab_top"}}}"#.to_vec()),
            ("assets/minecraft/models/block/oak_slab.json".into(), br##"{"textures": {"t": "block/oak_planks"}, "elements": [{"from": [0,0,0], "to": [16,8,16], "faces": {"up": {"texture": "#t"}, "down": {"texture": "#t"}, "north": {"texture": "#t"}, "south": {"texture": "#t"}, "west": {"texture": "#t"}, "east": {"texture": "#t"}}}]}"##.to_vec()),
            ("assets/minecraft/models/block/oak_slab_top.json".into(), br##"{"textures": {"t": "block/oak_planks"}, "elements": [{"from": [0,8,0], "to": [16,16,16], "faces": {"up": {"texture": "#t"}, "down": {"texture": "#t"}, "north": {"texture": "#t"}, "south": {"texture": "#t"}, "west": {"texture": "#t"}, "east": {"texture": "#t"}}}]}"##.to_vec()),
            ("assets/minecraft/textures/block/oak_planks.png".into(), png(16, 16, |_, _| [160, 130, 80, 255])),
            // A stair: a slab and a step on its north half; facing east, turned a quarter. A fence: a post, and an arm
            // north where the state says so.
            ("assets/minecraft/blockstates/oak_stairs.json".into(), br#"{"variants": {"facing=north,half=bottom": {"model": "minecraft:block/oak_stairs", "uvlock": true}, "facing=east,half=bottom": {"model": "minecraft:block/oak_stairs", "y": 90, "uvlock": true}}}"#.to_vec()),
            ("assets/minecraft/models/block/oak_stairs.json".into(), br##"{"textures": {"t": "block/oak_planks"}, "elements": [{"from": [0,0,0], "to": [16,8,16], "faces": {"up": {"texture": "#t"}, "down": {"texture": "#t"}, "north": {"texture": "#t"}, "south": {"texture": "#t"}, "west": {"texture": "#t"}, "east": {"texture": "#t"}}}, {"from": [0,8,0], "to": [16,16,8], "faces": {"up": {"texture": "#t"}, "north": {"texture": "#t"}, "south": {"texture": "#t"}, "west": {"texture": "#t"}, "east": {"texture": "#t"}}}]}"##.to_vec()),
            ("assets/minecraft/blockstates/oak_fence.json".into(), br#"{"multipart": [{"apply": {"model": "minecraft:block/oak_fence_post"}}, {"when": {"north": "true"}, "apply": {"model": "minecraft:block/oak_fence_side", "uvlock": true}}, {"when": {"east": "true"}, "apply": {"model": "minecraft:block/oak_fence_side", "y": 90, "uvlock": true}}]}"#.to_vec()),
            ("assets/minecraft/models/block/oak_fence_post.json".into(), br##"{"textures": {"t": "block/oak_planks"}, "elements": [{"from": [6,0,6], "to": [10,16,10], "faces": {"up": {"texture": "#t"}, "north": {"texture": "#t"}, "south": {"texture": "#t"}, "west": {"texture": "#t"}, "east": {"texture": "#t"}}}]}"##.to_vec()),
            ("assets/minecraft/models/block/oak_fence_side.json".into(), br##"{"textures": {"t": "block/oak_planks"}, "elements": [{"from": [7,12,0], "to": [9,15,9], "faces": {"up": {"texture": "#t"}, "north": {"texture": "#t"}, "west": {"texture": "#t"}, "east": {"texture": "#t"}}}]}"##.to_vec()),
            // A chest and a shulker box: no model, their things' pictures (each part a colour of its own).
            ("assets/minecraft/blockstates/chest.json".into(), br#"{"variants": {"facing=east,type=single": {"model": "minecraft:block/chest"}, "facing=north,type=single": {"model": "minecraft:block/chest"}}}"#.to_vec()),
            ("assets/minecraft/models/block/chest.json".into(), br#"{"textures": {"particle": "minecraft:block/oak_planks"}}"#.to_vec()),
            ("assets/minecraft/textures/entity/chest/normal.png".into(), png(64, 64, |x, y| [x as u8 * 4, y as u8 * 4, 50, 255])),
            ("assets/minecraft/textures/entity/chest/normal_left.png".into(), png(64, 64, |x, y| [x as u8 * 4, y as u8 * 4, 51, 255])),
            ("assets/minecraft/textures/entity/chest/normal_right.png".into(), png(64, 64, |x, y| [x as u8 * 4, y as u8 * 4, 52, 255])),
            ("assets/minecraft/blockstates/oak_wall_sign.json".into(), br#"{"variants": {"facing=north": {"model": "minecraft:block/oak_sign"}}}"#.to_vec()),
            ("assets/minecraft/models/block/oak_sign.json".into(), br#"{"textures": {"particle": "minecraft:block/oak_planks"}}"#.to_vec()),
            ("assets/minecraft/blockstates/red_shulker_box.json".into(), br#"{"variants": {"": {"model": "minecraft:block/red_shulker_box"}}}"#.to_vec()),
            ("assets/minecraft/models/block/red_shulker_box.json".into(), br#"{"textures": {"particle": "minecraft:block/oak_planks"}}"#.to_vec()),
            ("assets/minecraft/textures/entity/shulker/shulker_red.png".into(), png(64, 64, |x, y| [x as u8 * 4, y as u8 * 4, 90, 255])),
            ("data/minecraft/worldgen/biome/plains.json".into(), br##"{"temperature": 0.8, "downfall": 0.4, "effects": {"water_color": "#3f76e4"}}"##.to_vec()),
            ("data/minecraft/worldgen/biome/swamp.json".into(), br##"{"temperature": 0.8, "downfall": 0.9, "effects": {"foliage_color": "#6a7039", "grass_color_modifier": "swamp", "water_color": 6388580}}"##.to_vec()),
            ("assets/minecraft/textures/colormap/grass.png".into(), png(256, 256, |x, y| [x as u8, y as u8, 7, 255])),
            ("assets/minecraft/textures/colormap/foliage.png".into(), png(256, 256, |x, y| [y as u8, x as u8, 9, 255])),
        ];
        for (name, bytes) in files {
            z.start_file(name, opts).unwrap();
            z.write_all(&bytes).unwrap();
        }
        z.finish().unwrap();
        path
    }

    /// Models' faces: a stair's slab and step, turned with the stair; a fence's post and only the arms its state names,
    /// one and a half blocks high to walk into; whole blocks stay one box.
    #[test]
    fn stairs_and_fences_by_their_models() {
        let dir = std::env::temp_dir().join(format!("modivi-boxes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Pictures::new(Some(&jar(&dir)), &HashMap::new());
        let aim = |b: &Block| b.part.as_ref().unwrap().aim.iter().map(|[lo, hi]| [lo.map(|v| ((v + 1.0 / 32.0) * 16.0).round() as i32), hi.map(|v| ((v - 1.0 / 32.0) * 16.0).round() as i32)]).collect::<Vec<_>>();
        let faces = |b: &Block| if let Shape::Model(f) = &b.shape { f.len() } else { 0 };
        let north = p.block("minecraft:oak_stairs", "facing=north,half=bottom");
        assert_eq!((aim(&north), faces(&north)), (vec![[[0, 0, 0], [16, 8, 16]], [[0, 8, 0], [16, 16, 8]]], 11));
        // Facing east, the step is on the east half.
        assert_eq!(aim(&p.block("minecraft:oak_stairs", "facing=east,half=bottom")), [[[0, 0, 0], [16, 8, 16]], [[8, 8, 0], [16, 16, 16]]]);
        assert!(north.holes);
        assert_eq!(aim(&p.block("minecraft:oak_fence", "east=false,north=true")), [[[6, 0, 6], [10, 16, 10]], [[7, 12, 0], [9, 15, 9]]]);
        let east = p.block("minecraft:oak_fence", "east=true,north=false");
        assert_eq!(aim(&east), [[[6, 0, 6], [10, 16, 10]], [[7, 12, 7], [16, 15, 9]]]);
        assert!(east.part.unwrap().solid.iter().all(|s| s[0][1] == 0.0 && s[1][1] == 1.5));
        assert_eq!(aim(&p.block("minecraft:oak_fence", "east=false,north=false")).len(), 1, "the post alone");
        assert!(matches!(p.block("minecraft:oak_slab", "type=bottom").shape, Shape::Cube { bounds: [0, 8], .. }), "a slab is still one box");
        // A torch: pointed at, walked through.
        let torch = p.block("minecraft:torch", "").part.unwrap();
        assert_eq!((torch.solid.len(), torch.aim.len()), (0, 1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A chest: the game's own boxes (a box, a lid, a lock) where it faces, with the parts of its thing's picture as
    /// the game lays them: the lock's keyhole up, not upside down. A double one's halves meet. A shulker box: whole.
    #[test]
    fn chests_and_shulker_boxes() {
        let dir = std::env::temp_dir().join(format!("modivi-chests-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Pictures::new(Some(&jar(&dir)), &HashMap::new());
        let model = |b: &Block| if let Shape::Model(f) = &b.shape { f.clone() } else { panic!("{b:?}") };
        let chest = p.block("minecraft:chest", "facing=east,type=single");
        let spans = chest.part.as_ref().unwrap().aim.iter().map(|s| s.map(|c| c.map(|v| (v * 16.0).round() as i32))).collect::<Vec<_>>();
        assert_eq!(spans, [[[1, 0, 1], [15, 10, 15]], [[1, 9, 1], [15, 14, 15]], [[15, 7, 7], [16, 11, 9]]], "the lock where it faces");
        assert_eq!(chest.part.as_ref().unwrap().solid.len(), 2);
        // Every corner of a face: the pixel of the big picture it shows (this jar's picture: red 4x, green 4y).
        let faces = model(&chest);
        assert_eq!(faces.len(), 5 + 5 + 5);
        let front = faces.iter().find(|f| f.light == 2 && (0..4).all(|i| f.quad.at(i)[0] == 15.0 && f.quad.at(i)[1] <= 10.0)).unwrap();
        for i in 0..4 {
            let (at, uv) = (front.quad.at(i), front.quad.uv(i));
            let px = |v: f32, towards: f32| (v + (towards - v).signum() * 0.5).floor() as usize;
            let (cu, cv) = ((0..4).map(|k| front.quad.uv(k)[0]).sum::<f32>() / 4.0, (0..4).map(|k| front.quad.uv(k)[1]).sum::<f32>() / 4.0);
            let o = (px(uv[1], cv) * TILE + px(uv[0], cu)) * 4;
            let (x, y) = (p.tiles[front.layer as usize][o] / 4, p.tiles[front.layer as usize][o + 1] / 4);
            // The box's front on the picture: x 42..56, y 33..43, turned half round, as the game has it: its first row
            // (33) is the box's bottom, its first column (42) the right end. Facing east, north is on the right.
            assert_eq!(y, if at[1] == 0.0 { 33 } else { 42 }, "corner {at:?}");
            assert_eq!(x, if at[2] == 15.0 { 55 } else { 42 }, "corner {at:?}");
        }
        // The same pictures for another chest: made once.
        let before = p.count();
        let north = p.block("minecraft:chest", "facing=north,type=single");
        assert_eq!((p.count(), model(&north).len()), (before, 15));
        let sign = p.block("minecraft:oak_wall_sign", "facing=north");
        assert_eq!((model(&sign).len(), sign.part.as_ref().unwrap().solid.len()), (6, 0), "a board, not a block of planks; walked through");
        // Halves of a double chest facing south: the left one reaches its west side, the right one its east side.
        let reach = |p: &mut Pictures, half: &str| p.block("minecraft:chest", &format!("facing=south,type={half}")).part.unwrap().solid[0];
        let (left, right) = (reach(&mut p, "left"), reach(&mut p, "right"));
        assert_eq!((left[0][0], left[1][0], right[0][0], right[1][0]), (0.0, 15.0 / 16.0, 1.0 / 16.0, 1.0));
        let shulker = p.block("minecraft:red_shulker_box", "facing=up");
        assert!(shulker.part.is_none() && model(&shulker).iter().any(|f| f.edge == Some(0)) && model(&shulker).iter().any(|f| f.edge == Some(1)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A mod's model that builds on a library's packed in its jar.
    #[test]
    fn libraries_packed_in_mods() {
        let dir = crate::testkit::temp("packed-library");
        let lib = dir.join("lib.jar");
        crate::testkit::zip(&lib, &[("assets/lib/models/block/low.json", r##"{"elements": [{"from": [0,0,0], "to": [16,8,16], "faces": {"up": {"texture": "#a"}}}]}"##)]);
        let path = dir.join("mod.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let files: [(&str, Vec<u8>); 4] = [
            ("META-INF/jars/lib.jar", std::fs::read(&lib).unwrap()),
            ("assets/m/blockstates/b.json", br#"{"variants": {"": {"model": "m:block/b"}}}"#.to_vec()),
            ("assets/m/models/block/b.json", br#"{"parent": "lib:block/low", "textures": {"a": "m:block/a"}}"#.to_vec()),
            ("assets/m/textures/block/a.png", png(16, 16, |_, _| [9, 8, 7, 255])),
        ];
        for (name, bytes) in files {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(&bytes).unwrap();
        }
        z.finish().unwrap();
        let mods = HashMap::from([("m".to_string(), vec![path.clone()]), ("lib".to_string(), vec![path])]);
        let mut p = Pictures::new(None, &mods);
        let b = p.block("m:b", "");
        assert!(matches!(b.shape, Shape::Cube { bounds: [0, 8], .. } | Shape::Model(_)) && p.found.get("m:block/a").is_some_and(Option::is_some), "{b:?}");
    }

    /// The models a thing is shown by: all it is put together of, the one for a slot, what a thing drawn by code stands on.
    #[test]
    fn models_of_things() {
        let dir = crate::testkit::temp("item-models");
        let jar = dir.join("game.jar");
        let m = |name: &str| (format!("assets/minecraft/models/{name}.json"), "{}".to_string());
        let files = [
            ("assets/minecraft/items/red_bed.json".to_string(), r#"{"model": {"type": "minecraft:composite", "models": [{"model": "minecraft:block/bed_head"}, {"model": "minecraft:block/bed_foot", "transformation": {"translation": [0.0, 0.0, 1.0]}}]}}"#.to_string()),
            ("assets/minecraft/items/trident.json".to_string(), r#"{"model": {"type": "minecraft:select", "property": "minecraft:display_context", "cases": [{"model": {"model": "item/trident"}, "when": ["gui", "fixed"]}], "fallback": {"type": "minecraft:special", "base": "item/in_hand", "model": {"type": "minecraft:trident"}}}}"#.to_string()),
            ("assets/minecraft/items/player_head.json".to_string(), r#"{"model": {"type": "minecraft:special", "base": "minecraft:item/template_skull", "model": {"type": "minecraft:player_head"}}}"#.to_string()),
            m("block/bed_head"),
            m("block/bed_foot"),
            m("item/trident"),
            m("item/in_hand"),
            m("item/template_skull"),
        ];
        crate::testkit::zip(&jar, &files.each_ref().map(|(n, t)| (n.as_str(), t.as_str())));
        let mut p = Pictures::new(Some(&jar), &HashMap::new());
        let mut ids = |n: &str| p.item_models(&format!("minecraft:{n}")).into_iter().map(|(m, by)| (m.rsplit('/').next().unwrap().to_string(), by[2])).collect::<Vec<_>>();
        assert_eq!(ids("red_bed"), [("bed_head".to_string(), 0.0), ("bed_foot".to_string(), 1.0)]);
        assert_eq!((ids("trident"), ids("player_head")), (vec![("trident".to_string(), 0.0)], vec![("template_skull".to_string(), 0.0)]));
    }

    /// Blocks of mods whose models are not the game's: one put together of others, a Wavefront one, GeckoLib's, a thing's
    /// model, a thing's flat picture, a chest with its own picture; a liquid stays a cube of its particles; one with no
    /// files at all goes by the game's block it stands for.
    #[test]
    fn mods_models_of_other_kinds() {
        let dir = std::env::temp_dir().join(format!("modivi-foreign-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("mod.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let red = || png(16, 16, |_, _| [200, 0, 0, 255]);
        let boxy = r##"{"elements": [{"from": [4,0,4], "to": [12,8,12], "faces": {"up": {"texture": "#a"}, "north": {"texture": "#a"}}}], "textures": {"a": "m:block/red"}}"##;
        let state = |m: &str| format!(r#"{{"variants": {{"": {{"model": "m:block/{m}"}}}}}}"#).into_bytes();
        let files: Vec<(&str, Vec<u8>)> = vec![
            ("textures/block/red.png", red()),
            ("textures/block/vase.png", red()),
            ("textures/block/odd.png", red()),
            ("textures/item/jar.png", red()),
            ("textures/entity/chest/plum_chest.png", png(64, 64, |x, y| [x as u8 * 4, y as u8 * 4, 9, 255])),
            ("models/block/boxy.json", boxy.into()),
            ("blockstates/both.json", state("both")),
            ("models/block/both.json", br#"{"loader": "neoforge:composite", "children": {"one": {"parent": "m:block/boxy"}, "two": {"elements": [{"from": [0,8,0], "to": [16,9,16], "faces": {"up": {"texture": "m:block/red"}}}]}}}"#.to_vec()),
            ("blockstates/ball.json", state("ball")),
            ("models/block/ball.json", br#"{"loader": "neoforge:obj", "model": "m:models/block/ball.obj", "textures": {"skin": "m:block/red"}}"#.to_vec()),
            ("models/block/ball.obj", b"mtllib ball.mtl\nv 0 0 0\nv 1 0 0\nv 1 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nusemtl s\nf 1/1 3/3 2/2\n".to_vec()),
            ("models/block/ball.mtl", b"newmtl s\nmap_Kd #skin\n".to_vec()),
            ("blockstates/vase.json", state("vase")),
            ("models/block/vase.json", br#"{"textures": {"particle": "m:block/red"}}"#.to_vec()),
            ("geckolib/models/block/vase.geo.json", br#"{"minecraft:geometry": [{"description": {"texture_width": 16, "texture_height": 16}, "bones": [{"name": "b", "cubes": [{"origin": [-2, 0, -2], "size": [4, 6, 4], "uv": [0, 0]}]}]}]}"#.to_vec()),
            ("blockstates/jar.json", state("jar")),
            ("models/block/jar.json", br#"{"textures": {"particle": "m:block/red"}}"#.to_vec()),
            ("items/jar.json", br#"{"model": {"type": "minecraft:condition", "on_false": {"type": "minecraft:model", "model": "m:item/jar"}}}"#.to_vec()),
            ("models/item/jar.json", br#"{"parent": "minecraft:item/generated", "textures": {"layer0": "m:item/jar"}}"#.to_vec()),
            ("blockstates/oil.json", state("oil")),
            ("models/block/oil.json", br#"{"textures": {"particle": "m:block/red"}}"#.to_vec()),
            ("blockstates/plum_chest.json", state("plum_chest")),
            ("models/block/plum_chest.json", br#"{"textures": {"particle": "m:block/red"}}"#.to_vec()),
        ];
        for (name, bytes) in files {
            z.start_file(format!("assets/m/{name}"), zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(&bytes).unwrap();
        }
        z.finish().unwrap();
        let mods = HashMap::from([("m".to_string(), vec![path])]);
        let mut p = Pictures::new(Some(&jar(&dir)), &mods);
        let faces = |b: &Block| if let Shape::Model(f) = &b.shape { f.clone() } else { panic!("{b:?}") };
        let both = p.block("m:both", "");
        assert_eq!(faces(&both).len(), 3, "both parts of it");
        assert!(faces(&both)[..2].iter().all(|f| f.layer != 0));
        assert_eq!((faces(&p.block("m:ball", "")).len(), faces(&p.block("m:ball", ""))[0].light), (1, 5));
        let vase = p.block("m:vase", "facing=east");
        assert!(faces(&vase).len() == 6 && vase.part.unwrap().solid == [[[0.375, 0.0, 0.375], [0.625, 0.375, 0.625]]]);
        assert!(matches!(p.block("m:jar", "").shape, Shape::Plant(l) if l != 0));
        assert!(matches!(p.block("m:oil", "level=0").shape, Shape::Cube { sides: [Some(_), ..], .. }));
        assert_eq!(faces(&p.block("m:plum_chest", "facing=north,type=single")).len(), 15);
        assert!(matches!(p.block("m:odd", "").shape, Shape::Cube { sides: [Some(_), ..], .. }), "no files but a picture of its name");
        assert_eq!(p.block("m:minecraft/stone", ""), p.block("minecraft:stone", ""), "it stands for the game's");
        assert_eq!(p.block("m:nothing", ""), Block::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A model with more boxes than any block, some of them nowhere: no more of them are kept than a block may have, all of them
    /// about the block.
    #[test]
    fn boxes_without_an_end() {
        let dir = crate::testkit::temp("model-boxes");
        let path = dir.join("mod.jar");
        let one = r##"{"from": [0,0,0], "to": [4,1e300,4], "rotation": {"origin": [8,8,8], "axis": "x", "angle": 1e300}, "faces": {"up": {"texture": "#a"}, "east": {"texture": "#a"}}}"##;
        let files = [
            ("assets/m/blockstates/many.json".to_string(), r#"{"variants": {"": {"model": "m:block/many"}}}"#.to_string()),
            ("assets/m/models/block/many.json".to_string(), format!(r#"{{"elements": [{}]}}"#, vec![one; 3000].join(","))),
        ];
        crate::testkit::zip(&path, &files.each_ref().map(|(n, t)| (n.as_str(), t.as_str())));
        let mut p = Pictures::new(None, &HashMap::from([("m".to_string(), vec![path])]));
        let b = p.block("m:many", "");
        let part = part("m:many", &[], &vec![([[f32::NAN, f32::NEG_INFINITY, 0.0], [1e30, f32::INFINITY, f32::INFINITY]], false); 3000]);
        assert_eq!((part.solid.len(), part.aim.len()), (MOST_BOXES, MOST_BOXES));
        assert!(part.solid.iter().chain(&part.aim).flatten().flatten().all(|v| (-2.1..=3.1).contains(v)), "{:?}", part.solid[0]);
        match &b.shape {
            Shape::Model(f) => assert!(f.len() <= MOST_FACES),
            s => assert!(matches!(s, Shape::Skip | Shape::Plain), "{s:?}"),
        }
        let icon = crate::world::item_icon::icon(&mut p, &crate::world::stack::Stack { id: "m:many".into(), n: 1, ..Default::default() });
        assert!(icon.is_none_or(|i| i.len() == crate::world::item_icon::SIDE.pow(2) * 4));
    }

    /// Traveler's Backpack's base that is a backpack itself, parents of one another: no going round. A picture bigger than any
    /// honestly is: not read.
    #[test]
    fn models_of_themselves() {
        let dir = crate::testkit::temp("model-loops");
        let path = dir.join("mod.jar");
        let m = |name: &str, text: &str| (format!("assets/travelersbackpack/models/block/{name}.json"), text.to_string());
        let files = [
            m("backpack_base", r#"{"parent": "travelersbackpack:block/cow", "backpackTexture": "travelersbackpack:block/base", "textures": {"a": "x:y"}}"#),
            m("cow", r#"{"parent": "travelersbackpack:block/backpack_base", "backpackTexture": "travelersbackpack:block/cow"}"#),
        ];
        crate::testkit::zip(&path, &files.each_ref().map(|(n, t)| (n.as_str(), t.as_str())));
        let mut p = Pictures::new(None, &HashMap::from([("travelersbackpack".to_string(), vec![path])]));
        let (textures, _, ids) = p.chain("travelersbackpack:block/cow");
        assert_eq!((textures["a"].as_str(), ids.len()), ("travelersbackpack:block/cow", 1));
        assert!(p.chain("travelersbackpack:block/backpack_base").2.len() > 1);
        assert!(picture_of(&png(1024, 4096, |_, _| [0; 4])).is_some() && picture_of(&png(1024, 4097, |_, _| [0; 4])).is_none());
    }

    /// A texture that moves keeps its frames and their order; a piece of a big one is kept as fine as it is.
    #[test]
    fn moving_and_big_pictures() {
        let strip = png(16, 48, |_, y| [(y / 16 * 100) as u8, 0, 0, 255]);
        let (f, order) = frames(&strip, &serde_json::json!({"frametime": 2, "frames": [0, 1, {"index": 2, "time": 5}]})).unwrap();
        assert_eq!((f.len(), f[2][0], order.clone()), (3, 200, vec![(0, 2), (1, 2), (2, 5)]));
        let m = Moving { layer: 1, frames: f, order };
        assert_eq!([0, 1, 2, 4, 8, 9].map(|t| m.at(t)), [0, 0, 1, 2, 2, 0]);
        assert!(frames(&strip, &Value::Null).is_none() && frames(&png(16, 16, |_, _| [0; 4]), &serde_json::json!({})).is_none());
        let mut p = Pictures::new(None, &HashMap::new());
        let img = picture_of(&png(64, 64, |x, y| [x as u8, y as u8, 0, 255])).unwrap();
        // The part of 8 × 4 pixels at (20, 12): kept pixel by pixel; another goes on the same picture.
        let (layer, r) = p.cut_out("m:big", &img, [5.0, 3.0, 7.0, 4.0]).unwrap();
        assert_eq!((r, p.tiles[layer as usize][..2].to_vec()), ([0.0, 0.0, 8.0, 4.0], vec![20, 12]));
        let (again, other) = (p.cut_out("m:big", &img, [5.0, 3.0, 7.0, 4.0]).unwrap(), p.cut_out("m:big", &img, [7.0, 4.0, 5.0, 3.0]).unwrap());
        assert_eq!((again, other), ((layer, r), (layer, [8.0, 4.0, 0.0, 0.0])), "turned over: the same piece");
        assert_eq!(p.cut_out("m:big", &img, [0.0, 0.0, 1.0, 1.0]).unwrap().0, layer);
    }

    /// A block's side drawn joined (`Shape::Cube`) and by its model's own faces show the same: every way a blockstate
    /// turns a model, each corner has the same point of the picture.
    #[test]
    fn turned_cubes_and_models_agree() {
        let e = serde_json::json!({"from": [0, 0, 0], "to": [16, 16, 16], "faces": {"up": {"texture": "a"}, "down": {"texture": "a"}, "east": {"texture": "a"}, "west": {"texture": "a"}, "south": {"texture": "a", "rotation": 90}, "north": {"texture": "a"}}});
        for (x, y, locked) in (0..4).flat_map(|x| (0..4).flat_map(move |y| [(x, y, false), (x, y, true)])) {
            let b = model::boxed(&e, (x, y, locked), |_, r| (1, r));
            for (k, f) in SIDES.iter().enumerate().zip(&b.faces).map(|((k, _), f)| (k, f)) {
                let (to, quarter) = turned(k, x, y);
                assert_eq!(f.edge, Some(to as u8));
                let turns = (if locked { 0 } else { quarter } + (k == 4) as u8) % 4;
                for i in 0..4 {
                    let at = f.quad.at(i).map(|v| v / 16.0 - 0.5);
                    let on = |w: [i32; 3]| (0..3).map(|a| w[a] as f32 * at[a]).sum::<f32>();
                    // As the graphics card has a joined face (`os::Scene3d`): the picture over the world, then turned.
                    let (u, v) = (on(model::ALONG[to]), on(model::DOWN[to]));
                    let (u, v) = match turns {
                        1 => (v, -u),
                        2 => (-u, -v),
                        3 => (-v, u),
                        _ => (u, v),
                    };
                    assert_eq!(f.quad.uv(i), [(u + 0.5) * 16.0, (v + 0.5) * 16.0], "side {k} turned {x} {y} {locked}, corner {i}");
                }
            }
        }
    }

    #[test]
    fn blocks_their_pictures_and_shapes() {
        let dir = crate::testkit::temp("textures");
        let mut p = Pictures::new(Some(&jar(&dir)), &HashMap::new());
        // A cube: the same picture on every side, nothing coloured by the biome, no holes.
        let stone = p.block("minecraft:stone", "");
        let Shape::Cube { sides, tinted, turns, bounds } = stone.shape.clone() else { panic!("{stone:?}") };
        assert!(sides.iter().all(|s| s.is_some() && *s == sides[0]) && tinted == [false; 6] && !stone.holes && stone.tint.is_none());
        assert_eq!((turns, bounds), ([0; 6], [0, 16]));
        assert_eq!(p.block("stone", ""), stone, "the namespace may be left out");
        // Leaves: coloured as leaves, with holes; grass block: only its top coloured, its sides another picture.
        let leaves = p.block("minecraft:oak_leaves", "");
        assert!(leaves.holes && leaves.tint == Some(Tint::Foliage) && matches!(leaves.shape, Shape::Cube { tinted, .. } if tinted == [true; 6]));
        // The grass block's top is its grass, not the dirt its other box (laid over two sides) would leave there.
        let Shape::Cube { sides, tinted, .. } = p.block("minecraft:grass_block", "snowy=false").shape else { panic!() };
        assert_eq!(tinted, [true, false, false, false, false, false]);
        assert_ne!(sides[0], sides[2]);
        assert_eq!(sides[2], sides[4], "the sides from the first box too");
        // Plants: crossed, coloured as grass; a tall one has its upper half's picture.
        let grass = p.block("minecraft:short_grass", "");
        assert!(matches!(grass.shape, Shape::Plant(_)) && grass.tint == Some(Tint::Grass) && grass.holes);
        let (Shape::Plant(low), Shape::Plant(high)) = (p.block("minecraft:tall_grass", "half=lower").shape, p.block("minecraft:tall_grass", "half=upper").shape) else { panic!() };
        assert_ne!(low, high);
        // Water: its one picture on every side, all of them coloured; a block not in any jar: its colour only.
        let water = p.block("minecraft:water", "level=0");
        assert!(water.tint == Some(Tint::Water) && matches!(water.shape, Shape::Cube { sides: [Some(_), ..], tinted, .. } if tinted == [true; 6]));
        assert_eq!(p.block("somemod:thing", ""), Block::default());
        // Pictures: read once each, the white one first; the animated strip's first frame; a bigger one made smaller.
        let lamp = p.block("minecraft:lamp", "");
        let levels = p.levels();
        assert_eq!(levels.len(), LEVELS);
        let count = p.count();
        assert_eq!(levels[0].len(), count * TILE * TILE * 4);
        assert_eq!(levels[LEVELS - 1].len(), count * 4);
        assert!(levels[0][..1024].iter().all(|&v| v == 255));
        let Shape::Cube { sides: [Some(w), ..], .. } = water.shape else { panic!() };
        assert_eq!(&levels[0][w as usize * 1024..w as usize * 1024 + 4], &[200, 200, 200, 180]);
        let Shape::Cube { sides: [Some(l), ..], .. } = lamp.shape else { panic!() };
        let lamp = &levels[0][l as usize * 1024..(l as usize + 1) * 1024];
        assert_eq!((lamp[0], lamp[2], lamp[15 * 4 + 2], lamp[15 * 4]), (255, 0, 255, 0), "red on the left, blue on the right");
        // The smallest level of leaves stays solid: most of the picture is.
        let Shape::Cube { sides: [Some(lv), ..], .. } = leaves.shape else { panic!() };
        assert_eq!(levels[LEVELS - 1][lv as usize * 4 + 3], 255);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Where a model's sides go as a blockstate turns it, and how their pictures turn: a furnace facing east has its
    /// front there, upright; a log lying along x has its ends east and west, its bark turned a quarter.
    #[test]
    fn turned_sides_and_pictures() {
        const UP: usize = 0;
        const DOWN: usize = 1;
        const EAST: usize = 2;
        const WEST: usize = 3;
        const SOUTH: usize = 4;
        const NORTH: usize = 5;
        assert_eq!(turned(NORTH, 0, 1), (EAST, 0));
        assert_eq!(turned(NORTH, 0, 2), (SOUTH, 0));
        assert_eq!(turned(UP, 0, 1), (UP, 1), "the top turns with the block");
        assert_eq!(turned(UP, 1, 0), (NORTH, 2));
        assert_eq!(turned(NORTH, 1, 0), (DOWN, 2));
        assert_eq!(turned(EAST, 1, 0), (EAST, 1), "a side lying down turns a quarter");
        assert_eq!(turned(UP, 1, 1).0, EAST);
        assert_eq!(turned(DOWN, 1, 1).0, WEST);
        for k in 0..6 {
            assert_eq!(turned(k, 0, 0), (k, 0));
        }

        let dir = crate::testkit::temp("textures-states");
        let mut p = Pictures::new(Some(&jar(&dir)), &HashMap::new());
        let cube = |b: Block| match b.shape {
            Shape::Cube { sides, turns, bounds, .. } => (sides, turns, bounds),
            s => panic!("{s:?}"),
        };
        // A log: standing, its ends up and down; lying along x, east and west; along z, north and south.
        let (stand, ..) = cube(p.block("minecraft:oak_log", "axis=y"));
        let (end, bark) = (stand[UP], stand[EAST]);
        assert!(end != bark && stand[DOWN] == end && stand[NORTH] == bark);
        let (along_x, turns, _) = cube(p.block("minecraft:oak_log", "axis=x"));
        assert!(along_x[EAST] == end && along_x[WEST] == end && along_x[UP] == bark && along_x[NORTH] == bark);
        assert!(turns[UP] % 2 == 1 && turns[NORTH] % 2 == 1, "the bark runs along the log: {turns:?}");
        let (along_z, ..) = cube(p.block("minecraft:oak_log", "axis=z"));
        assert!(along_z[NORTH] == end && along_z[SOUTH] == end && along_z[UP] == bark && along_z[EAST] == bark);
        // A furnace facing east: its front east and upright; north, the model as it is. Other properties (lit) and
        // their order do not matter.
        let (north, ..) = cube(p.block("minecraft:furnace", "facing=north,lit=false"));
        let (east, turns, _) = cube(p.block("minecraft:furnace", "facing=east,lit=false"));
        assert!(east[EAST] == north[NORTH] && east[NORTH] == north[EAST] && east[NORTH] != east[EAST] && turns[EAST] == 0);
        // Snow: one layer is 2 sixteenths high; eight are a block. Slabs: the lower half and the upper one.
        assert_eq!(cube(p.block("minecraft:snow", "layers=1")).2, [0, 2]);
        assert_eq!(cube(p.block("minecraft:snow", "layers=8")).2, [0, 16]);
        assert_eq!(cube(p.block("minecraft:oak_slab", "type=bottom,waterlogged=false")).2, [0, 8]);
        assert_eq!(cube(p.block("minecraft:oak_slab", "type=top,waterlogged=false")).2, [8, 16]);
        // No state (the game writes a block in its usual state without it): a log stands, a furnace looks north, a slab is
        // the lower one, one layer of snow.
        assert_eq!(cube(p.block("minecraft:oak_log", "")).0, stand);
        assert_eq!(cube(p.block("minecraft:furnace", "")).0, north);
        assert_eq!((cube(p.block("minecraft:oak_slab", "")).2, cube(p.block("minecraft:snow", "")).2), ([0, 8], [0, 2]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The state a block has by itself, by its blockstate file's properties.
    #[test]
    fn usual_states() {
        let of = |path: &str, json: serde_json::Value| usual_state(path, &json);
        let vars = |keys: &[&str]| serde_json::json!({"variants": keys.iter().map(|k| (k.to_string(), serde_json::json!({}))).collect::<serde_json::Map<_, _>>()});
        assert_eq!(of("oak_stairs", vars(&["facing=east,half=bottom,shape=inner_left", "facing=north,half=top,shape=straight"])), "facing=north,half=bottom,shape=straight");
        assert_eq!(of("oak_door", vars(&["facing=east,half=lower,hinge=left,open=false", "facing=north,half=upper,hinge=right,open=true"])), "facing=north,half=lower,hinge=left,open=false");
        assert_eq!(of("hopper", vars(&["enabled=false,facing=down", "enabled=true,facing=north"])), "enabled=true,facing=down");
        assert_eq!(of("campfire", vars(&["facing=east,lit=false", "facing=north,lit=true"])), "facing=north,lit=true");
        assert_eq!(of("candle", vars(&["candles=4,lit=true", "candles=1,lit=false"])), "candles=1,lit=false");
        assert_eq!(of("rail", vars(&["shape=ascending_east", "shape=north_south"])), "shape=north_south");
        // A fence joins nothing, a wall has its post, a mushroom block its skin on every side.
        let fence = serde_json::json!({"multipart": [{"apply": {}}, {"when": {"north": "true"}, "apply": {}}, {"when": {"OR": [{"east": "true"}, {"west": "true"}]}, "apply": {}}]});
        assert_eq!(of("oak_fence", fence), "east=false,north=false,west=false");
        let wall = serde_json::json!({"multipart": [{"when": {"up": "true"}, "apply": {}}, {"when": {"north": "low"}, "apply": {}}, {"when": {"north": "tall"}, "apply": {}}]});
        assert_eq!(of("cobblestone_wall", wall), "north=none,up=true");
        assert_eq!(of("red_mushroom_block", serde_json::json!({"multipart": [{"when": {"north": "true"}, "apply": {}}, {"when": {"north": "false"}, "apply": {}}]})), "north=true");
    }

    #[test]
    fn biomes_colour_grass_leaves_and_water() {
        let dir = crate::testkit::temp("biomes");
        let mut p = Pictures::new(Some(&jar(&dir)), &HashMap::new());
        // Plains: the colour maps at warmth 0.8 and rain 0.4 × 0.8, rounded down as the game does (0.2 × 255 is just
        // under 51 there too).
        let plains = p.biome("minecraft:plains");
        assert_eq!(plains.grass, [50, 173, 7]);
        assert_eq!(plains.foliage, [173, 50, 9]);
        assert_eq!(plains.water, [0x3f, 0x76, 0xe4]);
        // A swamp: its own grass and leaves, water as an old-style number.
        let swamp = p.biome("minecraft:swamp");
        assert_eq!((swamp.grass, swamp.foliage, swamp.water), ([0x4C, 0x76, 0x3C], [0x6a, 0x70, 0x39], [0x61, 0x7b, 0x64]));
        // A biome no jar has: as in plains of the game.
        assert_eq!(p.biome("somemod:nowhere"), Biome::default());
        assert_eq!(plains.of(Tint::Fixed([1, 2, 3])), [1, 2, 3]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
