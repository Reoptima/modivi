//! The game's tags of blocks, from the game's and the mods' jars (`data/<ns>/tags/block(s)/…json`): which blocks are
//! ore and crops («Изучить»), and which x-ray hides: the natural ground (`#minecraft:sculk_replaceable`: stone, earth,
//! sand, the Nether's rock; and the infested stone of the mountains) and what lies loose on it, which would hang in the
//! air without it (`#minecraft:replaceable`, `#minecraft:replaceable_by_trees`: grass, flowers, a layer of snow,
//! lichen; not leaves, water or air). Each jar's tags are read once and kept while its file stays the same, a square
//! being made again and again; by the world's window (`Kept` in `draw::Colors`), let go with it: all the tags of 135
//! mods are about a megabyte.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// What x-ray hides whatever the tags say, as the game has it now: an older game or a jar that cannot be read still has
/// its stone and its grass hidden ("grass" is the grass plant's name before 1.20.3).
const LOOSE: [&str; 13] = ["short_grass", "grass", "fern", "tall_grass", "large_fern", "dead_bush", "snow", "vine", "glow_lichen", "seagrass", "tall_seagrass", "hanging_roots", "leaf_litter"];
const GROUND: [&str; 36] = [
    "stone", "granite", "diorite", "andesite", "tuff", "deepslate", "calcite", "dripstone_block", "smooth_basalt", "dirt", "coarse_dirt", "rooted_dirt", "grass_block", "podzol",
    "mycelium", "mud", "muddy_mangrove_roots", "moss_block", "pale_moss_block", "clay", "sand", "red_sand", "gravel", "sandstone", "red_sandstone", "terracotta", "netherrack",
    "basalt", "blackstone", "crimson_nylium", "warped_nylium", "soul_sand", "soul_soil", "end_stone", "infested_stone", "infested_deepslate",
];

/// Blocks by what they are to «Изучить» and to x-ray.
#[derive(Default)]
pub(super) struct Tags {
    ores: HashSet<String>,
    crops: HashSet<String>,
    ground: HashSet<String>,
}

/// What a tag is about.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    Ore,
    Crop,
    Ground,
}

/// A jar's tags: each tag's values as written (`#` before another tag).
type Raw = HashMap<String, Vec<String>>;

/// A jar's file as it is: its path, size and time.
type Key = (PathBuf, u64, Option<std::time::SystemTime>);

/// The jars' tags read so far, each while its file stays the same.
#[derive(Default)]
pub(super) struct Kept(Mutex<HashMap<Key, Arc<Raw>>>);

impl Tags {
    /// Of these jars: ore — `#c:ores` (and `#c:ores/…`, Forge's the same), the game's `#minecraft:*_ores`; crops —
    /// `#minecraft:crops`, `#c:crops`; ground — `#minecraft:sculk_replaceable`, and what lies loose on it. Each jar adds
    /// to what the others say. Read once while kept in `kept`.
    pub(super) fn read(jars: &[PathBuf], kept: &Kept) -> Tags {
        let mut all: Raw = HashMap::new();
        for raw in jars.iter().filter_map(|p| raw(p, kept)) {
            for (tag, values) in raw.iter() {
                all.entry(tag.clone()).or_default().extend(values.iter().cloned());
            }
        }
        let mut t = Tags::default();
        for tag in all.keys() {
            let into = match wanted(tag) {
                Some(Of::Ore) => &mut t.ores,
                Some(Of::Crop) => &mut t.crops,
                Some(Of::Ground) => &mut t.ground,
                None => continue,
            };
            expand(&all, tag, into, 0);
        }
        t.ground.extend(GROUND.iter().chain(&LOOSE).map(|g| format!("minecraft:{g}")));
        t.ground.extend((0..16).map(|c| format!("minecraft:{}_terracotta", super::mob::DYES[c])));
        // Trees stand on the ground, they do not lie on it; water and lava are shown pale; air (in `replaceable` too) is
        // what the ground's glass walls are drawn against.
        let mut kept = HashSet::from(["minecraft:air", "minecraft:cave_air", "minecraft:void_air"].map(String::from));
        expand(&all, "minecraft:leaves", &mut kept, 0);
        expand(&all, "minecraft:air", &mut kept, 0);
        t.ground.retain(|n| !kept.contains(n) && !matches!(n.as_str(), "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column"));
        t
    }

    pub(super) fn ore(&self, name: &str) -> bool {
        let path = name.rsplit(':').next().unwrap_or(name);
        path.ends_with("_ore") || path == "ancient_debris" || self.ores.contains(name)
    }

    pub(super) fn crop(&self, name: &str) -> bool {
        let path = name.rsplit(':').next().unwrap_or(name);
        !path.ends_with("_stem") && (self.crops.contains(name) || matches!(name, "minecraft:nether_wart" | "minecraft:cocoa" | "minecraft:sweet_berry_bush"))
    }

    /// Natural ground and what lies loose on it, hidden by x-ray. An ore is not, though a mod would have it there.
    pub(super) fn ground(&self, name: &str) -> bool {
        self.ground.contains(name) && !self.ore(name)
    }
}

/// The jars whose tags tell of these blocks (`names`: "create:zinc_ore[...]"): the game's, and those of the mods whose
/// blocks are among them.
pub(super) fn jars_of(colors: &crate::world::draw::Colors, names: &[String]) -> Vec<PathBuf> {
    let (game, mods) = colors.jars();
    let spaces: HashSet<&str> = names.iter().filter_map(|n| n.split_once(':').map(|s| s.0)).filter(|ns| *ns != "minecraft").collect();
    game.map(Path::to_path_buf).into_iter().chain(spaces.iter().flat_map(|ns| mods.get(*ns).cloned().unwrap_or_default())).collect()
}

/// A jar's tags of blocks, read once while its file stays the same (its size and time).
fn raw(path: &Path, kept: &Kept) -> Option<Arc<Raw>> {
    let meta = std::fs::metadata(path).ok()?;
    let key = (path.to_path_buf(), meta.len(), meta.modified().ok());
    if let Some(r) = kept.0.lock().ok()?.get(&key) {
        return Some(r.clone());
    }
    let mut jar = crate::game::jar::open_jar(path)?;
    let files: Vec<String> = jar.file_names().flatten().filter(|n| n.starts_with("data/") && n.ends_with(".json") && (n.contains("/tags/block/") || n.contains("/tags/blocks/"))).map(|n| n.into_owned()).collect();
    let mut out: Raw = HashMap::new();
    for file in files {
        let Some(tag) = tag_of(&file) else { continue };
        let Some(v) = crate::game::jar::entry(&mut jar, &file).and_then(|b| crate::game::jar::json(&b)) else { continue };
        let values = v.get("values").and_then(|v| v.as_array()).map_or(&[][..], Vec::as_slice);
        out.entry(tag).or_default().extend(values.iter().filter_map(|e| e.as_str().or_else(|| e.get("id")?.as_str())).map(str::to_string));
    }
    let out = Arc::new(out);
    let mut kept = kept.0.lock().ok()?;
    kept.retain(|k, _| k.0 != key.0); // the jar's file before it changed
    kept.insert(key, out.clone());
    Some(out)
}

/// The tag a file is ("data/c/tags/block/ores/iron.json" -> "c:ores/iron").
fn tag_of(file: &str) -> Option<String> {
    let rest = file.strip_prefix("data/")?.strip_suffix(".json")?;
    let (ns, rest) = rest.split_once("/tags/")?;
    let path = rest.strip_prefix("block/").or_else(|| rest.strip_prefix("blocks/"))?;
    Some(format!("{ns}:{path}"))
}

/// Whether a tag is of ore, of crops or of natural ground (and what lies on it), or of none.
fn wanted(tag: &str) -> Option<Of> {
    let (ns, path) = tag.split_once(':')?;
    match ns {
        "c" | "forge" if path == "ores" || path.starts_with("ores/") => Some(Of::Ore),
        "minecraft" if path.ends_with("_ores") => Some(Of::Ore),
        "minecraft" | "c" if path == "crops" => Some(Of::Crop),
        "minecraft" if matches!(path, "sculk_replaceable" | "replaceable" | "replaceable_by_trees") => Some(Of::Ground),
        _ => None,
    }
}

/// A tag's blocks, the tags in it opened too.
fn expand(all: &Raw, tag: &str, into: &mut HashSet<String>, depth: u8) {
    for v in all.get(tag).into_iter().flatten() {
        match v.strip_prefix('#') {
            Some(inner) if depth < 8 => expand(all, inner, into, depth + 1),
            Some(_) => {}
            None => {
                into.insert(v.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ore, crops and ground (with what lies loose on it, not leaves, water nor air) by the jars' tags (a tag in another
    /// opened, a mod's file adding to the game's tag) and by their names; a tag about something else is not any of them.
    #[test]
    fn by_names_and_tags() {
        let dir = crate::testkit::temp("tags");
        let jar = dir.join("mod.jar");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            for (name, text) in [
                ("data/c/tags/block/ores.json", r##"{"values": ["#c:ores/tin", {"id": "gems:raw_ruby", "required": false}]}"##),
                ("data/c/tags/block/ores/tin.json", r#"{"values": ["metals:tin_rock"]}"#),
                ("data/minecraft/tags/block/crops.json", r#"{"values": ["farm:rice"]}"#),
                ("data/minecraft/tags/block/logs.json", r#"{"values": ["minecraft:oak_log"]}"#),
                ("data/minecraft/tags/block/sculk_replaceable.json", r##"{"values": ["#minecraft:base_stone_overworld", "rocks:slate", "metals:tin_rock"]}"##),
                ("data/minecraft/tags/block/base_stone_overworld.json", r#"{"values": ["minecraft:stone", "rocks:marble"]}"#),
                ("data/minecraft/tags/block/replaceable.json", r##"{"values": ["#minecraft:air", "minecraft:water", "minecraft:short_grass", "flora:clover"]}"##),
                ("data/minecraft/tags/block/air.json", r#"{"values": ["minecraft:air", "minecraft:cave_air", "space:vacuum"]}"#),
                ("data/minecraft/tags/block/replaceable_by_trees.json", r##"{"values": ["#minecraft:leaves", "minecraft:poppy"]}"##),
                ("data/minecraft/tags/block/leaves.json", r#"{"values": ["minecraft:oak_leaves"]}"#),
            ] {
                z.start_file(name, o).unwrap();
                std::io::Write::write_all(&mut z, text.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        let kept = Kept::default();
        let t = Tags::read(std::slice::from_ref(&jar), &kept);
        assert!(t.ore("metals:tin_rock") && t.ore("gems:raw_ruby") && t.ore("minecraft:coal_ore") && t.ore("minecraft:ancient_debris"));
        assert!(!t.ore("minecraft:oak_log") && !t.ore("minecraft:raw_iron_block"));
        assert!(t.crop("farm:rice") && t.crop("minecraft:nether_wart") && !t.crop("minecraft:melon_stem"));
        assert!(t.ground("rocks:slate") && t.ground("rocks:marble") && t.ground("minecraft:stone"), "the tag, the one in it");
        assert!(t.ground("minecraft:netherrack") && t.ground("minecraft:infested_stone") && t.ground("minecraft:lime_terracotta"), "as the game has it, tags or not");
        assert!(!t.ground("metals:tin_rock") && !t.ground("minecraft:oak_log") && !t.ground("minecraft:bedrock"), "ore stays");
        assert!(t.ground("flora:clover") && t.ground("minecraft:poppy") && t.ground("minecraft:snow"), "what lies on the ground");
        assert!(!t.ground("minecraft:oak_leaves") && !t.ground("minecraft:water"), "not trees, not water");
        assert!(!t.ground("minecraft:cave_air") && !t.ground("space:vacuum"), "not air");
        // Read again: kept.
        let again = Tags::read(std::slice::from_ref(&jar), &kept);
        assert!(again.ground("rocks:marble") && kept.0.lock().unwrap().len() == 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
