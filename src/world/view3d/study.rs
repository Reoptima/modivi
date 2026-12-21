//! «Изучить» in 3D (`study_view.rs` draws it): the ruler's two points, and the frame, a box of the world's blocks, with
//! what is in it as the game would count it — the things one would need to build the same (a door or a bed is one thing
//! for two cells, a wall torch is a torch), what its containers hold, its ore and at which heights, its animals and how
//! much of its crops is ripe. Read from the world's files in the background, as at the last save.

use crate::world::chunk::{self, Names};
use crate::world::draw::Colors;
use crate::world::item_icon;
use crate::world::solid::{self, Square};
use crate::world::stack::{self, Stack, most};
use crate::world::tags::Tags;
use crate::world::textures::Pictures;
use eframe::egui;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// No more ore blocks are shown alone (8 bytes each on the card); the count goes on.
const MOST_ORE: usize = 50_000;
/// No more pictures of things in one texture.
const MOST_ICONS: usize = 160;
/// Pictures a row in it.
pub(super) const ROW: usize = 16;
/// An inventory's slots, a shulker box's.
pub(super) const INVENTORY: u64 = 36;
pub(super) const BOX: u64 = 27;

/// A box of the world's blocks, both corners in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Frame {
    pub lo: [i32; 3],
    pub hi: [i32; 3],
}

impl Frame {
    pub(super) fn of(a: [i32; 3], b: [i32; 3]) -> Frame {
        Frame { lo: [0, 1, 2].map(|k| a[k].min(b[k])), hi: [0, 1, 2].map(|k| a[k].max(b[k])) }
    }

    /// Blocks along each axis (east, up, south).
    pub(super) fn size(&self) -> [i32; 3] {
        [0, 1, 2].map(|k| self.hi[k] - self.lo[k] + 1)
    }

    pub(super) fn cells(&self) -> u64 {
        self.size().iter().map(|&v| v as u64).product()
    }

    pub(super) fn has(&self, p: [i32; 3]) -> bool {
        (0..3).all(|k| (self.lo[k]..=self.hi[k]).contains(&p[k]))
    }

    /// Inside `room` (its own lowest and highest blocks); whether it had to be made smaller for that.
    pub(super) fn within(self, room: Frame) -> (Frame, bool) {
        let lo = [0, 1, 2].map(|k| self.lo[k].clamp(room.lo[k], room.hi[k]));
        let hi = [0, 1, 2].map(|k| self.hi[k].clamp(lo[k], room.hi[k]));
        let f = Frame { lo, hi };
        (f, f != self)
    }
}

/// The ruler's two points: how far apart along each axis, with both ends (blocks one counts), and straight between
/// their middles.
pub(super) fn apart(a: [i32; 3], b: [i32; 3]) -> ([i32; 3], [i32; 3], f64) {
    let d = [0, 1, 2].map(|k| b[k] - a[k]);
    let line = d.iter().map(|&v| (v as f64).powi(2)).sum::<f64>().sqrt();
    (d, d.map(|v| v.abs() + 1), (line * 10.0).round() / 10.0)
}

/// Of `n` things of one kind: whole stacks and what is left.
pub(super) fn stacks(id: &str, n: u64) -> (u64, u64) {
    let s = most(id) as u64;
    (n / s, n % s)
}

/// The slots all of them take, and the shulker boxes those fill.
pub(super) fn room_for(list: &[(String, u64)]) -> (u64, u64) {
    let slots: u64 = list.iter().map(|(id, n)| n.div_ceil(most(id) as u64)).sum();
    (slots, slots.div_ceil(BOX))
}

/// What blocks are not counted as things to build with: air, water, lava, fire, portals, and what is only a part of
/// another (a piston's head).
fn not_a_thing(path: &str) -> bool {
    matches!(path, "air" | "cave_air" | "void_air" | "water" | "lava" | "fire" | "soul_fire" | "nether_portal" | "end_portal" | "end_gateway" | "bubble_column" | "moving_piston" | "piston_head" | "light" | "structure_void" | "frosted_ice" | "big_dripleaf_stem")
}

/// The thing a block is placed with, where it is not the block's own: a wall torch is a torch, a planted carrot a carrot.
fn item_of(path: &str) -> Option<&'static str> {
    Some(match path {
        "wheat" => "wheat_seeds",
        "carrots" => "carrot",
        "potatoes" => "potato",
        "beetroots" => "beetroot_seeds",
        "cocoa" => "cocoa_beans",
        "sweet_berry_bush" => "sweet_berries",
        "melon_stem" | "attached_melon_stem" => "melon_seeds",
        "pumpkin_stem" | "attached_pumpkin_stem" => "pumpkin_seeds",
        "torchflower_crop" => "torchflower_seeds",
        "pitcher_crop" => "pitcher_pod",
        "redstone_wire" => "redstone",
        "tripwire" => "string",
        "cave_vines" | "cave_vines_plant" => "glow_berries",
        "kelp_plant" => "kelp",
        "weeping_vines_plant" => "weeping_vines",
        "twisting_vines_plant" => "twisting_vines",
        "bamboo_sapling" => "bamboo",
        "tall_seagrass" => "seagrass",
        "farmland" | "dirt_path" => "dirt",
        "water_cauldron" | "lava_cauldron" | "powder_snow_cauldron" => "cauldron",
        _ => return None,
    })
}

/// The things block `name` in `state` ("half=lower,facing=east") is, as one would need them to place it: none, one, or
/// more (a flower pot with its flower, a double slab, four candles).
pub(super) fn things_of(name: &str, state: &str) -> Vec<(String, u64)> {
    let (ns, path) = name.split_once(':').unwrap_or(("minecraft", name));
    if not_a_thing(path) {
        return Vec::new();
    }
    let has = |k: &str, v: &str| state.split(',').any(|p| p == format!("{k}={v}"));
    let value = |k: &str| state.split(',').find_map(|p| p.strip_prefix(k)?.strip_prefix('=')?.parse::<u64>().ok());
    // The upper half of a door or a tall flower, a bed's head: one thing for both.
    if has("half", "upper") || has("part", "head") {
        return Vec::new();
    }
    let id = |p: &str| format!("{ns}:{p}");
    if let Some(flower) = path.strip_prefix("potted_") {
        return vec![(id("flower_pot"), 1), (id(flower), 1)];
    }
    if let Some(color) = path.strip_suffix("candle_cake") {
        return vec![(id("cake"), 1), (id(&format!("{color}candle")), 1)];
    }
    // Wall torches, signs, banners, heads and coral fans are the things one places on the floor too.
    for kind in ["torch", "sign", "hanging_sign", "banner", "head", "skull", "fan"] {
        if let Some(before) = path.strip_suffix(&format!("wall_{kind}")) {
            return vec![(id(&format!("{before}{kind}")), 1)];
        }
    }
    let n = if path.ends_with("_slab") && has("type", "double") {
        2
    } else {
        ["candles", "pickles", "eggs", "layers", "flower_amount", "segment_amount"].iter().find_map(|k| value(k)).unwrap_or(1)
    };
    let path = item_of(path).unwrap_or(path);
    vec![(id(if path == "snow" { "snow" } else { path }), n)]
}

/// The ore an ore block is counted as: the deepslate one is the same ore. Whether it is the deepslate one.
pub(super) fn ore_of(name: &str) -> (String, bool) {
    let (ns, path) = name.split_once(':').unwrap_or(("minecraft", name));
    match path.strip_prefix("deepslate_") {
        Some(p) => (format!("{ns}:{p}"), true),
        None => (name.to_string(), false),
    }
}

/// An ore in the frame: how much (of it deepslate), how much at each four blocks of height (their lowest), highest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Ore {
    pub id: String,
    pub n: u64,
    pub deep: u64,
    pub heights: Vec<(i32, u64)>,
}

impl Ore {
    /// The four blocks of height it is most at.
    pub(super) fn most(&self) -> Option<i32> {
        self.heights.iter().max_by_key(|(y, n)| (*n, -*y)).map(|h| h.0)
    }
}

/// A container in the frame and what it holds (what is in its shulker boxes too).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Holder {
    pub at: [i32; 3],
    pub items: Vec<(String, u64)>,
}

/// A crop: how much of it is planted, how much is ripe.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Crop {
    pub id: String, // the thing it grows from
    pub n: u64,
    pub ripe: u64,
}

/// What to read: a frame of a dimension.
pub(crate) struct Ask {
    pub(super) dim: PathBuf,
    pub(super) frame: Frame,
}

/// What was read.
pub(crate) struct Found {
    pub(super) dim: PathBuf, // of which dimension
    pub(super) frame: Frame,
    pub(super) things: Vec<(String, u64)>, // to build it, most first
    pub(super) ores: Vec<Ore>,
    pub(super) ore_at: Vec<([i32; 3], u16)>, // each ore block (at most `MOST_ORE`) and its ore's number in `ores`
    pub(super) holders: Vec<Holder>,
    pub(super) held: Vec<(String, u64)>, // all they hold, most first
    pub(super) crops: Vec<Crop>,
    pub(super) names: HashMap<String, String>, // mods' own names of things
    pub(super) icons: HashMap<String, usize>,  // the things' pictures in `image`
    pub(super) image: Option<egui::ColorImage>,
}

/// Each chunk of the frame read, its blocks and its names, and where it is (chunk x, z).
fn each_chunk(dim: &Path, f: Frame, names: &mut Names, mut each: impl FnMut((i32, i32), &crate::world::nbt::Tag, &chunk::Blocks, &Names)) {
    let (cx0, cz0, cx1, cz1) = (f.lo[0] >> 4, f.lo[2] >> 4, f.hi[0] >> 4, f.hi[2] >> 4);
    // Squares as wide as the narrower side, one after another along the longer: not a square of the longer side.
    let side = (cx1 - cx0 + 1).min(cz1 - cz0 + 1);
    let (mut x0, mut z0) = (cx0, cz0);
    while x0 <= cx1 && z0 <= cz1 {
        solid::each_raw(&dim.join("region"), Square { x0, z0, n: side }, |at, bytes| {
            if at.0 > cx1 || at.1 > cz1 {
                return;
            }
            // As the 3D view reads a chunk (`chunk::tree_3d`), but with its block entities: what containers hold.
            let Some(tag) = crate::world::nbt::read_some(bytes, |n| {
                !matches!(n, b"Entities" | b"structures" | b"Structures" | b"Heightmaps" | b"block_ticks" | b"fluid_ticks" | b"TileTicks" | b"LiquidTicks" | b"PostProcessing" | b"blending_data" | b"CarvingMasks")
            }) else {
                return;
            };
            let Some(b) = chunk::Blocks::with(&tag, &mut |n, e| match e.map(chunk::state).filter(|s| !s.is_empty()) {
                Some(s) => names.id(&format!("{n}[{s}]")),
                None => names.id(n),
            }) else {
                return;
            };
            each(at, &tag, &b, names);
        });
        if cx1 - cx0 >= cz1 - cz0 { x0 += side } else { z0 += side }
    }
}

/// The blocks of the frame by their names (with their states), counted; and the frame's block entities that hold things.
fn count(dim: &Path, f: Frame, names: &mut Names) -> (Vec<u64>, Vec<Holder>) {
    let mut counts: Vec<u64> = Vec::new();
    let mut holders = Vec::new();
    each_chunk(dim, f, names, |(cx, cz), tag, b, names| {
        counts.resize(names.list.len(), 0);
        let (lo, hi) = (f.lo[1].max(b.min_y()), f.hi[1].min(b.max_y()));
        for z in (cz * 16).max(f.lo[2])..=(cz * 16 + 15).min(f.hi[2]) {
            for x in (cx * 16).max(f.lo[0])..=(cx * 16 + 15).min(f.hi[0]) {
                for y in lo..=hi {
                    if let Some(id) = b.block((x & 15) as usize, y, (z & 15) as usize) {
                        counts[id as usize] += 1;
                    }
                }
            }
        }
        for e in chunk::entities(tag) {
            let at = ["x", "y", "z"].map(|k| e.get(k).and_then(crate::world::nbt::Tag::int).unwrap_or(i64::MIN) as i32);
            if !f.has(at) || e.get("Items").is_none() {
                continue;
            }
            let (items, kept) = stack::held(e);
            let mut all = HashMap::new();
            items.iter().chain(kept.iter().flat_map(|s| &s.items)).for_each(|s| add(s, &mut all));
            holders.push(Holder { at, items: most_first(all) });
        }
    });
    counts.resize(names.list.len(), 0);
    (counts, holders)
}

/// A thing and what is in it, into the counts.
fn add(s: &Stack, to: &mut HashMap<String, u64>) {
    *to.entry(s.id.clone()).or_default() += s.n.max(0) as u64;
    s.inside.iter().flat_map(|i| &i.items).for_each(|i| add(i, to));
}

fn most_first(m: HashMap<String, u64>) -> Vec<(String, u64)> {
    let mut v: Vec<(String, u64)> = m.into_iter().filter(|e| e.1 > 0).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}

/// How far a block grows (its `age` at the last stage), from its states' file; None where it has none.
fn last_age(jars: &mut HashMap<PathBuf, Option<crate::game::jar::Jar>>, paths: &[PathBuf], name: &str) -> Option<u64> {
    let (ns, path) = name.split_once(':')?;
    let file = format!("assets/{ns}/blockstates/{path}.json");
    let text = paths.iter().find_map(|p| crate::game::jar::entry(jars.entry(p.clone()).or_insert_with(|| crate::game::jar::open_jar(p)).as_mut()?, &file))?;
    let text = String::from_utf8_lossy(&text);
    // "age=7" in the variants' names, or "age": "7" in a multipart's conditions.
    let after = |k: &str| text.match_indices(k).filter_map(|(i, _)| text[i + k.len()..].chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u64>().ok()).max();
    after("age=").max(after("\"age\": \"")).max(after("\"age\":\""))
}

impl Ask {
    pub(crate) fn make(self, colors: &Colors) -> Found {
        let mut names = Names::default();
        let (counts, holders) = count(&self.dim, self.frame, &mut names);
        // The jars to read tags and states from: the game's, and those of the mods whose blocks are here.
        let jars = crate::world::tags::jars_of(colors, &names.list);
        let tags = Tags::read(&jars, &colors.tags);
        let mut things: HashMap<String, u64> = HashMap::new();
        let mut ores: Vec<Ore> = Vec::new();
        let mut ore_ids: HashMap<u16, u16> = HashMap::new(); // a name's number -> its ore's
        let mut crops: HashMap<String, Crop> = HashMap::new();
        let mut open = HashMap::new();
        let mut ages: HashMap<&str, Option<u64>> = HashMap::new();
        for (k, &n) in counts.iter().enumerate().filter(|(_, n)| **n > 0) {
            let key = &names.list[k];
            let (name, state) = key.strip_suffix(']').and_then(|k| k.split_once('[')).unwrap_or((key, ""));
            for (id, many) in things_of(name, state) {
                *things.entry(id).or_default() += many * n;
            }
            if tags.ore(name) {
                let (ore, deep) = ore_of(name);
                let at = ores.iter().position(|o| o.id == ore).unwrap_or_else(|| {
                    ores.push(Ore { id: ore, ..Default::default() });
                    ores.len() - 1
                });
                ores[at].n += n;
                ores[at].deep += if deep { n } else { 0 };
                ore_ids.insert(k as u16, at as u16);
            }
            if tags.crop(name) {
                let last = *ages.entry(name).or_insert_with(|| last_age(&mut open, &jars, name));
                let age = state.split(',').find_map(|p| p.strip_prefix("age=")?.parse::<u64>().ok());
                let ripe = last.is_some_and(|l| age == Some(l));
                let seed = things_of(name, state).into_iter().next().map_or(name.to_string(), |t| t.0);
                let c = crops.entry(seed.clone()).or_insert(Crop { id: seed, n: 0, ripe: 0 });
                c.n += n;
                c.ripe += if ripe { n } else { 0 };
            }
        }
        drop(open);
        // Where the ore is: the frame read again, only when there is some.
        let mut ore_at = Vec::new();
        if !ores.is_empty() {
            let mut heights: Vec<HashMap<i32, u64>> = vec![HashMap::new(); ores.len()];
            let f = self.frame;
            let mut again = Names::default();
            // The same names in the same order: the numbers agree.
            for n in &names.list {
                again.id(n);
            }
            each_chunk(&self.dim, f, &mut again, |(cx, cz), _, b, _| {
                let (lo, hi) = (f.lo[1].max(b.min_y()), f.hi[1].min(b.max_y()));
                for z in (cz * 16).max(f.lo[2])..=(cz * 16 + 15).min(f.hi[2]) {
                    for x in (cx * 16).max(f.lo[0])..=(cx * 16 + 15).min(f.hi[0]) {
                        for y in lo..=hi {
                            let Some(ore) = b.block((x & 15) as usize, y, (z & 15) as usize).and_then(|id| ore_ids.get(&id)) else { continue };
                            *heights[*ore as usize].entry(y.div_euclid(4) * 4).or_default() += 1;
                            if ore_at.len() < MOST_ORE {
                                ore_at.push(([x, y, z], *ore));
                            }
                        }
                    }
                }
            });
            for (o, h) in ores.iter_mut().zip(heights) {
                o.heights = h.into_iter().collect();
                o.heights.sort_by_key(|h| std::cmp::Reverse(h.0));
            }
        }
        // Most first, and the blocks' numbers of their ores as they are now.
        let mut order: Vec<usize> = (0..ores.len()).collect();
        order.sort_by(|&a, &b| ores[b].n.cmp(&ores[a].n).then_with(|| ores[a].id.cmp(&ores[b].id)));
        let mut now = vec![0u16; ores.len()];
        for (k, &was) in order.iter().enumerate() {
            now[was] = k as u16;
        }
        ore_at.iter_mut().for_each(|o| o.1 = now[o.1 as usize]);
        let mut ores: Vec<Option<Ore>> = ores.into_iter().map(Some).collect();
        let ores: Vec<Ore> = order.iter().filter_map(|&k| ores[k].take()).collect();
        let held = most_first(holders.iter().flat_map(|h| h.items.iter().cloned()).fold(HashMap::new(), |mut m, (id, n)| {
            *m.entry(id).or_default() += n;
            m
        }));
        let mut crops: Vec<Crop> = crops.into_values().collect();
        crops.sort_by(|a, b| b.n.cmp(&a.n).then_with(|| a.id.cmp(&b.id)));
        let things = most_first(things);
        let ids: Vec<String> = things.iter().map(|t| t.0.clone()).chain(held.iter().map(|t| t.0.clone())).chain(ores.iter().map(|o| o.id.clone())).chain(crops.iter().map(|c| c.id.clone())).collect();
        let (icons, image) = pictures(colors, &ids);
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let names = colors.mod_names(crate::i18n::game_code(), &refs);
        Found { dim: self.dim, frame: self.frame, things, ores, ore_at, holders, held, crops, names, icons, image }
    }
}

/// The things' pictures, each once, in one texture (`ROW` a row).
fn pictures(colors: &Colors, ids: &[String]) -> (HashMap<String, usize>, Option<egui::ColorImage>) {
    let (game, mods) = colors.jars();
    let mut p = Pictures::new(game, mods);
    let mut icons = HashMap::new();
    let mut made: Vec<Vec<u8>> = Vec::new();
    for id in ids {
        if made.len() >= MOST_ICONS || icons.contains_key(id) {
            continue;
        }
        if let Some(px) = item_icon::icon(&mut p, &Stack { id: id.clone(), n: 1, ..Default::default() }) {
            icons.insert(id.clone(), made.len());
            made.push(px);
        }
    }
    if made.is_empty() {
        return (icons, None);
    }
    let side = item_icon::SIDE;
    let rows = made.len().div_ceil(ROW);
    let (wide, high) = (ROW * side, rows * side);
    let mut px = vec![0u8; wide * high * 4];
    for (n, icon) in made.iter().enumerate() {
        for y in 0..side {
            let from = ((n / ROW * side + y) * wide + n % ROW * side) * 4;
            px[from..from + side * 4].copy_from_slice(&icon[y * side * 4..(y + 1) * side * 4]);
        }
    }
    (icons, Some(egui::ColorImage::from_rgba_unmultiplied([wide, high], &px)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_and_ruler() {
        let f = Frame::of([5, 70, -3], [1, 64, 2]);
        assert_eq!((f.lo, f.hi, f.size(), f.cells()), ([1, 64, -3], [5, 70, 2], [5, 7, 6], 210));
        assert!(f.has([1, 64, -3]) && f.has([5, 70, 2]) && !f.has([6, 70, 2]));
        let (inside, cut) = f.within(Frame { lo: [0, 60, -10], hi: [3, 100, 10] });
        assert_eq!((inside, cut), (Frame { lo: [1, 64, -3], hi: [3, 70, 2] }, true));
        assert!(!f.within(Frame { lo: [-9; 3], hi: [99; 3] }).1);
        assert_eq!(apart([128, 64, -13], [118, 71, -35]), ([-10, 7, -22], [11, 8, 23], 25.2));
    }

    #[test]
    fn counted_as_the_game_has_it() {
        let one = |name: &str, state: &str| things_of(name, state);
        assert_eq!(one("minecraft:oak_door", "facing=east,half=upper"), vec![]);
        assert_eq!(one("minecraft:oak_door", "facing=east,half=lower"), vec![("minecraft:oak_door".into(), 1)]);
        assert_eq!(one("minecraft:red_bed", "part=head"), vec![]);
        assert_eq!(one("minecraft:oak_slab", "type=double,waterlogged=false"), vec![("minecraft:oak_slab".into(), 2)]);
        assert_eq!(one("minecraft:oak_slab", "type=top"), vec![("minecraft:oak_slab".into(), 1)]);
        assert_eq!(one("minecraft:wall_torch", "facing=north"), vec![("minecraft:torch".into(), 1)]);
        assert_eq!(one("minecraft:soul_wall_torch", ""), vec![("minecraft:soul_torch".into(), 1)]);
        assert_eq!(one("minecraft:oak_wall_sign", ""), vec![("minecraft:oak_sign".into(), 1)]);
        assert_eq!(one("minecraft:oak_wall_hanging_sign", ""), vec![("minecraft:oak_hanging_sign".into(), 1)]);
        assert_eq!(one("minecraft:tube_coral_wall_fan", ""), vec![("minecraft:tube_coral_fan".into(), 1)]);
        assert_eq!(one("minecraft:cobblestone_wall", ""), vec![("minecraft:cobblestone_wall".into(), 1)]);
        assert_eq!(one("minecraft:potted_poppy", ""), vec![("minecraft:flower_pot".into(), 1), ("minecraft:poppy".into(), 1)]);
        assert_eq!(one("minecraft:candle", "candles=3,lit=false"), vec![("minecraft:candle".into(), 3)]);
        assert_eq!(one("minecraft:carrots", "age=7"), vec![("minecraft:carrot".into(), 1)]);
        for gone in ["minecraft:air", "minecraft:water", "minecraft:lava", "minecraft:fire", "minecraft:nether_portal"] {
            assert!(one(gone, "").is_empty(), "{gone}");
        }
        assert_eq!(one("somemod:copper_lamp", ""), vec![("somemod:copper_lamp".into(), 1)]);
    }

    #[test]
    fn stacks_and_room() {
        assert_eq!(stacks("minecraft:oak_planks", 150), (2, 22));
        assert_eq!(stacks("minecraft:oak_sign", 20), (1, 4));
        assert_eq!(stacks("minecraft:red_bed", 2), (2, 0));
        assert_eq!(stacks("minecraft:totem_of_undying", 200), (200, 0), "a totem a slot");
        let list = vec![("minecraft:oak_planks".to_string(), 150), ("minecraft:torch".to_string(), 1), ("minecraft:red_bed".to_string(), 2)];
        assert_eq!(room_for(&list), (3 + 1 + 2, 1));
        let many = vec![("minecraft:stone".to_string(), 64 * 28)];
        assert_eq!(room_for(&many), (28, 2));
    }

    #[test]
    fn ore_by_names() {
        assert_eq!(ore_of("minecraft:deepslate_iron_ore"), ("minecraft:iron_ore".to_string(), true));
        assert_eq!(ore_of("minecraft:iron_ore"), ("minecraft:iron_ore".to_string(), false));
        let o = Ore { id: "minecraft:iron_ore".into(), n: 30, deep: 2, heights: vec![(8, 6), (4, 15), (0, 15), (-4, 9)] };
        assert_eq!(o.most(), Some(0), "of two as many, the lower: there one digs");
    }

    /// A chest in the frame: what it holds, with what is in a shulker box in it; a chest outside is not counted.
    #[test]
    fn what_chests_hold() {
        use crate::world::nbt::write::{V, file};
        let mut idx = vec![0u16; 4096];
        idx[..256].fill(1); // stone at y 0
        idx[256 + 2 * 16 + 2] = 2; // the chest at 2, 1, 2
        let palette = V::List(10, ["minecraft:air", "minecraft:stone", "minecraft:chest"].into_iter().map(|n| V::C(vec![("Name", V::S(n))])).collect());
        let section = V::C(vec![("Y", V::B(0)), ("block_states", V::C(vec![("palette", palette), ("data", V::Longs(crate::world::chunk::tests::pack(&idx, 4, false)))]))]);
        let item = |slot: i8, id: &'static str, n: i32| V::C(vec![("Slot", V::B(slot)), ("id", V::S(id)), ("count", V::I(n))]);
        let inside = |slot: i32, id: &'static str, n: i32| V::C(vec![("slot", V::I(slot)), ("item", V::C(vec![("id", V::S(id)), ("count", V::I(n))]))]);
        let boxed = V::C(vec![("Slot", V::B(1)), ("id", V::S("minecraft:red_shulker_box")), ("count", V::I(1)), ("components", V::C(vec![("minecraft:container", V::List(10, vec![inside(0, "minecraft:coal", 9), inside(1, "minecraft:iron_ingot", 5)]))]))]);
        let chest = |x: i32, items: Vec<V<'static>>| V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(x)), ("y", V::I(1)), ("z", V::I(x)), ("Items", V::List(10, items))]);
        let entities = V::List(10, vec![chest(2, vec![item(0, "minecraft:coal", 10), boxed]), chest(10, vec![item(0, "minecraft:diamond", 3)])]);
        let bytes = file(V::C(vec![("DataVersion", V::I(3953)), ("xPos", V::I(0)), ("zPos", V::I(0)), ("Status", V::S("minecraft:full")), ("sections", V::List(10, vec![section])), ("block_entities", entities)]));
        let dir = crate::testkit::temp("study-chests");
        std::fs::create_dir_all(dir.join("region")).unwrap();
        let list = vec![(0, 2, crate::world::region::tests::zlib(&bytes), 1)];
        std::fs::write(dir.join("region").join("r.0.0.mca"), crate::world::region::tests::region(&list)).unwrap();
        let mut names = Names::default();
        let (counts, holders) = count(&dir, Frame::of([0, 0, 0], [5, 3, 5]), &mut names);
        assert_eq!(holders.len(), 1, "the chest at 10, 1, 10 is outside");
        assert_eq!(holders[0].at, [2, 1, 2]);
        assert_eq!(holders[0].items, vec![("minecraft:coal".to_string(), 19), ("minecraft:iron_ingot".to_string(), 5), ("minecraft:red_shulker_box".to_string(), 1)]);
        let chests = names.list.iter().position(|n| n == "minecraft:chest").map(|k| counts[k]);
        assert_eq!(chests, Some(1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A frame over a made-up chunk: blocks counted the game's way, ore with its deepslate kind and its heights, crops
    /// ripe by the last age in the jar's blockstate; what is outside the frame is not counted.
    #[test]
    fn a_frame_read() {
        let base = crate::testkit::temp("study-jar");
        let jar = base.join("game.jar");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
            for (name, text) in [("assets/minecraft/blockstates/wheat.json", r#"{"variants": {"age=0": {}, "age=3": {}, "age=7": {}}}"#), ("data/minecraft/tags/block/crops.json", r#"{"values": ["minecraft:wheat"]}"#)] {
                z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut z, text.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        let mut blocks: Vec<crate::world::solid::tests::Block> = (0..4).flat_map(|x| (0..4).map(move |z| (x, 0, z, "minecraft:stone"))).collect();
        blocks.extend([
            (1, 1, 1, "minecraft:iron_ore"),
            (2, 1, 1, "minecraft:deepslate_iron_ore"),
            (1, 5, 1, "minecraft:iron_ore"),
            (0, 1, 3, "minecraft:oak_door[half=lower]"),
            (0, 2, 3, "minecraft:oak_door[half=upper]"),
            (3, 1, 3, "minecraft:stone_slab[type=double]"),
            (2, 1, 2, "minecraft:wheat[age=7]"),
            (3, 1, 2, "minecraft:wheat[age=3]"),
            (9, 1, 9, "minecraft:diamond_ore"), // outside
        ]);
        let dir = crate::world::solid::tests::dim("study-frame", &[(0, 0, blocks)]);
        let colors = crate::world::draw::Colors::new(Some(jar), Vec::new(), &dir);
        let f = Ask { dim: dir.clone(), frame: Frame::of([0, 0, 0], [3, 6, 3]) }.make(&colors);
        let has = |id: &str| f.things.iter().find(|t| t.0 == id).map_or(0, |t| t.1);
        assert_eq!((has("minecraft:stone"), has("minecraft:oak_door"), has("minecraft:stone_slab")), (16, 1, 2));
        assert_eq!(has("minecraft:wheat_seeds"), 2);
        assert_eq!(f.ores.len(), 1, "diamond ore is outside");
        let iron = &f.ores[0];
        assert_eq!((iron.id.as_str(), iron.n, iron.deep), ("minecraft:iron_ore", 3, 1));
        assert_eq!(iron.heights, vec![(4, 1), (0, 2)], "every 4 blocks, high first");
        assert_eq!(f.ore_at.len(), 3);
        assert_eq!(f.crops.len(), 1);
        assert_eq!((f.crops[0].n, f.crops[0].ripe), (2, 1));
        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
