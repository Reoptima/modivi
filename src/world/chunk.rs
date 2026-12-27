//! What a chunk's NBT tells the world's window, in every layout the game has used (minecraft.wiki, "Chunk format"):
//! - before 1.13: everything under `Level`; sections hold `Blocks` (a byte per block, numeric ids), `Add`, `Data`;
//! - 1.13 to 1.17: under `Level` too; sections hold a `Palette` of `{Name, Properties}` and `BlockStates`;
//! - since 1.18 (21w43a): no `Level`; `sections` hold `block_states: {palette, data}`; `TileEntities` became
//!   `block_entities`;
//! - since 26.3 (snapshot 7): a palette entry is a plain name, or `{id, properties}`; a list of both is written as
//!   compounds with one entry named "" (the game's lists of mixed types); `Status` is `status` since 26.4.
//!
//! Block indices are packed in longs, `y * 256 + z * 16 + x`, at least 4 bits each. Since 1.16 (20w17a) an index
//! never runs over into the next long; before, they ran on. Both are told apart by the array's length.

use crate::world::nbt::Tag;

/// Things in a chunk that do not appear by themselves: the reasons to keep it.
pub const BEACON: u8 = 1;
pub const DIAMOND: u8 = 2; // a block of diamond
pub const NETHERITE: u8 = 4; // a block of netherite
pub const SHULKER: u8 = 8; // a shulker box
pub const ITEMS: u8 = 16; // a chest, barrel or other container with things in it
pub const PORTAL: u8 = 32; // a lit Nether portal
/// Not something worth keeping, but a sign a player was there: a chest or barrel opened since the game put it
/// (looted: only what its loot table gives, or nothing), or one a player put empty. Kept by a trim unless asked not to.
pub const OPENED: u8 = 64;

/// The finds that are signs of a player's hands rather than things kept: a container with things in it, one opened.
/// Mods' buildings bring both by themselves (chests filled as they are made, empty barrels to look at), and a mod
/// that makes the land ahead of the player (Chunky, Voxy) saves a great deal of it.
pub const TRACES: u8 = ITEMS | OPENED;

/// The finds of a chunk players spent `inhabited` ticks near, as they count: without `TRACES` where nobody came. The
/// game counts the time only in the chunks a player is within 128 blocks of (spectators aside), and a chest is filled
/// or opened from a few blocks away, so its chunk always has some: where it has none, the game or a mod put it. Any
/// time at all counts — a stop to open a chest can be shorter than a flight past it, so no threshold tells them apart.
/// The finds that do not appear by themselves (`BEACON`… `PORTAL`) always count.
pub fn by_players(finds: u8, inhabited: u64) -> u8 {
    if inhabited == 0 { finds & !TRACES } else { finds }
}

/// What a trim needs to know about a chunk.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facts {
    pub inhabited: u64, // ticks players spent near it (20 a second)
    pub full: bool,     // finished; else the game only began to make it (at the edge of what was explored)
    pub finds: u8,      // the flags above
}

/// The compound with the chunk's data: the root since 1.18, `Level` before.
fn level<'a, 'b>(c: &'b Tag<'a>) -> &'b Tag<'a> {
    c.get("Level").unwrap_or(c)
}

/// The names a chunk's blocks are read by, in every layout: its sections, their palettes and indices. A palette
/// entry names its block by `Name`, or by `id` since 26.3 (`entry_name`).
pub fn block_names(n: &[u8]) -> bool {
    matches!(n, b"" | b"Level" | b"sections" | b"Sections" | b"Y" | b"block_states" | b"palette" | b"data" | b"Palette" | b"BlockStates" | b"Blocks" | b"Add" | b"Name" | b"id")
}

/// The names of what a chunk is read for (`read`, `biome`, `starts`, `spawners`): everything else in it — light,
/// ticks, heightmaps, the structures over it — is stepped over unbuilt. Light alone is most of a chunk. The
/// structures that start in it are named by their ids, "minecraft:village_plains": names with a colon are kept.
fn wanted(n: &[u8]) -> bool {
    block_names(n)
        || matches!(
            n,
            b"block_entities" | b"TileEntities" | b"Items" | b"LootTable" | b"x" | b"y" | b"z" | b"InhabitedTime" | b"Status" | b"status" | b"TerrainPopulated" | b"biomes" | b"structures" | b"starts" | b"Children" | b"BB" | b"Properties" | b"properties" | b"level"
        )
        || n.contains(&b':')
}

/// The biome at block (`x`, `y`, `z`) of the chunk; since 1.18 a section keeps one for each 4 × 4 × 4 blocks.
/// None for older chunks.
pub fn biome<'a>(c: &Tag<'a>, x: usize, y: i32, z: usize) -> Option<std::borrow::Cow<'a, str>> {
    let sections = level(c).get("sections")?.items();
    let s = sections.iter().find(|s| s.get("Y").and_then(Tag::int) == Some(y.div_euclid(16) as i64))?;
    let b = s.get("biomes")?;
    let palette = b.get("palette")?.items();
    let k = if palette.len() <= 1 {
        0
    } else {
        let bits = (usize::BITS - (palette.len() - 1).leading_zeros()) as usize;
        let i = ((y.rem_euclid(16) as usize / 4) * 4 + z / 4) * 4 + x / 4;
        let (longs, per) = (b.get("data")?.longs()?, 64 / bits);
        if i / per >= longs.len() {
            return None; // a broken chunk
        }
        (longs.get(i / per) >> (i % per * bits) & ((1 << bits) - 1)) as usize
    };
    palette.get(k)?.unwrap().text()
}

/// The structures that start in the chunk: (its id, its box in blocks: lowest x, z, highest x, z).
/// Each one's box: `[x0, z0, x1, z1, y0, y1]` (the height last: most uses look at the land from above).
pub fn starts<'a>(c: &Tag<'a>) -> Vec<(std::borrow::Cow<'a, str>, [i32; 6])> {
    let l = level(c);
    let Some(Tag::Compound(starts)) = l.any(&["structures", "Structures"]).and_then(|s| s.any(&["starts", "Starts"])) else { return Vec::new() };
    let mut out = Vec::new();
    for (_, s) in starts {
        let Some(id) = s.get("id").and_then(Tag::text).filter(|id| id != "INVALID") else { continue };
        let mut bb = [i32::MAX, i32::MAX, i32::MIN, i32::MIN, i32::MAX, i32::MIN];
        for b in s.get("Children").map_or(&[][..], Tag::items).iter().filter_map(|p| p.get("BB")?.ints()) {
            if let [x0, y0, z0, x1, y1, z1] = b[..] {
                bb = [bb[0].min(x0), bb[1].min(z0), bb[2].max(x1), bb[3].max(z1), bb[4].min(y0), bb[5].max(y1)];
            }
        }
        if bb[0] <= bb[2] {
            out.push((id, bb));
        }
    }
    out
}

/// The monster spawners in the chunk (dungeons, trial chambers, mods' ones): where each is.
pub fn spawners(c: &Tag) -> Vec<[i32; 3]> {
    let at = |e: &Tag, k: &str| e.get(k).and_then(Tag::int).unwrap_or(0) as i32;
    let spawner = |e: &&Tag| e.get("id").and_then(Tag::text).is_some_and(|id| id.to_ascii_lowercase().ends_with("spawner"));
    entities(c).iter().filter(spawner).map(|e| [at(e, "x"), at(e, "y"), at(e, "z")]).collect()
}

/// A chunk's NBT (unpacked), with only what `read` looks at.
pub fn tree(b: &[u8]) -> Option<Tag<'_>> {
    crate::world::nbt::read_some(b, wanted)
}

/// What a chunk with finds is read for once more (one in fifty): its block entities' places and things, and the
/// structures over it (`References`, named by their ids, "minecraft:village_plains": names with a colon are kept).
fn wanted_for_finds(n: &[u8]) -> bool {
    matches!(n, b"" | b"Level" | b"id" | b"block_entities" | b"TileEntities" | b"Items" | b"LootTable" | b"Slot" | b"count" | b"Count" | b"x" | b"y" | b"z" | b"structures" | b"Structures" | b"References") || n.contains(&b':')
}

/// A chunk's NBT with what `finds` and the structures over it need.
pub fn finds_tree(b: &[u8]) -> Option<Tag<'_>> {
    crate::world::nbt::read_some(b, wanted_for_finds)
}

/// A chunk, read once for both the trim and the map: its facts and its blocks (named in `names`).
pub struct Read<'a> {
    pub facts: Facts,
    pub blocks: Option<Blocks<'a>>,
}

/// What falling water and lava are named in `read`'s list (the name and this): seen as water and lava on the map, as
/// air where the land's underside is looked for (`gap`): a waterfall off an island does not hold it up.
pub const FALLING: &str = "[falling]";

pub fn read<'a>(c: &Tag<'a>, names: &mut Names) -> Read<'a> {
    let blocks = Blocks::with(c, &mut |n, e| {
        let falls = matches!(n, "minecraft:water" | "minecraft:lava")
            && e.and_then(|e| e.unwrap().any(&["Properties", "properties"])).and_then(|p| p.get("level")).and_then(Tag::text).and_then(|l| l.parse::<u8>().ok()).is_some_and(|l| l >= 8);
        if falls { names.id(&format!("{n}{FALLING}")) } else { names.id(n) }
    });
    Read { facts: facts(c, blocks.as_ref(), names), blocks }
}

fn facts(c: &Tag, blocks: Option<&Blocks>, names: &Names) -> Facts {
    let l = level(c);
    let inhabited = l.get("InhabitedTime").and_then(Tag::int).unwrap_or(0).max(0) as u64;
    let full = match l.any(&["Status", "status"]).and_then(Tag::text) {
        Some(s) => s.ends_with("full"),
        // Before 1.13: a chunk the game finished has its trees and ores ("populated").
        None => l.get("TerrainPopulated").and_then(Tag::int).is_none_or(|v| v != 0),
    };
    let mut finds = 0;
    for e in entities(c) {
        finds |= entity_finds(e);
    }
    finds = by_players(finds, inhabited);
    if let Some(b) = blocks {
        for s in &b.sections {
            for (flag, name) in FOUND_BLOCKS {
                if finds & flag == 0 && names.find(name).is_some_and(|id| s.has(id)) {
                    finds |= flag;
                }
            }
        }
    }
    Facts { inhabited, full, finds }
}

/// Blocks that are finds by themselves.
pub const FOUND_BLOCKS: [(u8, &str); 4] = [(BEACON, "minecraft:beacon"), (DIAMOND, "minecraft:diamond_block"), (NETHERITE, "minecraft:netherite_block"), (PORTAL, "minecraft:nether_portal")];

/// A chunk's block entities: chests, signs, beds.
pub fn entities<'b, 'a>(c: &'b Tag<'a>) -> &'b [Tag<'a>] {
    level(c).any(&["block_entities", "TileEntities"]).map_or(&[][..], Tag::items)
}

/// The block entity of a chunk at world block `at` (a chest, a bed, a sign), if it has one.
pub fn entity_at<'b, 'a>(c: &'b Tag<'a>, at: [i32; 3]) -> Option<&'b Tag<'a>> {
    entities(c).iter().find(|e| ["x", "y", "z"].iter().zip(at).all(|(k, v)| e.get(k).and_then(Tag::int) == Some(v as i64)))
}

/// What a container holds (`Items`): each item once, its counts summed (`count`, `Count` before 1.20.5), most first.
pub fn items(e: &Tag) -> Vec<(String, i64)> {
    let mut out: Vec<(String, i64)> = Vec::new();
    for it in e.get("Items").map_or(&[][..], Tag::items) {
        let id = it.get("id").and_then(Tag::text).unwrap_or_default().to_string();
        let n = it.any(&["count", "Count"]).and_then(Tag::int).unwrap_or(1);
        match out.iter_mut().find(|(i, _)| *i == id) {
            Some(o) => o.1 = o.1.saturating_add(n),
            None => out.push((id, n)),
        }
    }
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

/// What a block entity (of a chunk, or of a structure's blueprint) is as a find.
pub fn entity_finds(e: &Tag) -> u8 {
    let id = e.get("id").and_then(Tag::text).unwrap_or_default();
    let name = id.rsplit(':').next().unwrap_or("").to_ascii_lowercase();
    let mut finds = 0;
    if name == "beacon" {
        finds |= BEACON;
    }
    if name.ends_with("shulker_box") || name == "shulkerbox" {
        finds |= SHULKER;
    }
    if !e.get("Items").map_or(&[][..], Tag::items).is_empty() {
        finds |= ITEMS;
    } else if (name.ends_with("chest") || name.ends_with("barrel")) && e.get("LootTable").is_none() {
        // The game puts its chests with a loot table, and fills them from it only when one is opened.
        finds |= OPENED;
    }
    finds
}

/// One find of a chunk: where it is, what kind (`BEACON`…) and what exactly (`block_sign`, `entity_sign`), to be
/// compared with what the blueprint of a structure puts there.
#[derive(Clone, Debug, PartialEq)]
pub struct Find {
    pub at: [i32; 3],
    pub kind: u8,
    pub sign: u64,          // what it is, with what is in it
    pub what: u64,       // only what it is: `entity_kind`, or the block's `block_sign`
    pub items: Vec<u64>, // the things in it: `block_sign` of their ids
}

/// The finds of chunk (`cx`, `cz`) one by one (`read` only says which kinds it has).
pub fn finds(c: &Tag, blocks: Option<&Blocks>, names: &Names, (cx, cz): (i32, i32)) -> Vec<Find> {
    let mut out = Vec::new();
    for e in entities(c) {
        let kind = entity_finds(e);
        let at = |k: &str| e.get(k).and_then(Tag::int).unwrap_or(0) as i32;
        if kind != 0 {
            let items = e.get("Items").map_or(&[][..], Tag::items).iter().map(|it| block_sign(&it.get("id").and_then(Tag::text).unwrap_or_default())).collect();
            out.push(Find { at: [at("x"), at("y"), at("z")], kind, sign: entity_sign(e), what: entity_kind(e), items });
        }
    }
    for s in blocks.map_or(&[][..], |b| &b.sections[..]) {
        for (kind, name) in FOUND_BLOCKS {
            let Some(id) = names.find(name).filter(|&id| s.palette.contains(&id)) else { continue };
            for i in (0..4096).filter(|&i| s.at(i) == id) {
                let at = [cx * 16 + (i % 16) as i32, s.y * 16 + (i / 256) as i32, cz * 16 + (i / 16 % 16) as i32];
                out.push(Find { at, kind, sign: block_sign(name), what: block_sign(name), items: Vec::new() });
            }
        }
    }
    out
}

/// A block entity's kind alone (a chest, a barrel), as a number to compare.
pub fn entity_kind(e: &Tag) -> u64 {
    block_sign(&e.get("id").and_then(Tag::text).unwrap_or_default().to_ascii_lowercase())
}

/// A block (or a block entity's kind, an item, any name), as a number to compare.
pub fn block_sign(name: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (0u8, name).hash(&mut h);
    h.finish()
}

/// A block entity with what is in it, as a number to compare: its kind and its things (slot, item, how many; the
/// count was `Count` before 1.20.5). What else an item has (enchantments, names) is not compared.
pub fn entity_sign(e: &Tag) -> u64 {
    use std::hash::{Hash, Hasher};
    let id = e.get("id").and_then(Tag::text).unwrap_or_default();
    let mut items: Vec<(i64, std::borrow::Cow<str>, i64)> = e
        .get("Items")
        .map_or(&[][..], Tag::items)
        .iter()
        .map(|it| (it.get("Slot").and_then(Tag::int).unwrap_or(-1), it.get("id").and_then(Tag::text).unwrap_or_default(), it.any(&["count", "Count"]).and_then(Tag::int).unwrap_or(1)))
        .collect();
    items.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (1u8, id.to_ascii_lowercase(), items).hash(&mut h);
    h.finish()
}

/// Block names numbered as they are met, so a section's palette is a list of small numbers.
#[derive(Default)]
pub struct Names {
    pub list: Vec<String>,
    index: std::collections::HashMap<String, u16>,
}

impl Names {
    pub fn id(&mut self, name: &str) -> u16 {
        if let Some(&k) = self.index.get(name) {
            return k;
        }
        let k = self.list.len().min(u16::MAX as usize) as u16;
        self.list.push(name.to_string());
        self.index.insert(name.to_string(), k);
        k
    }

    pub fn find(&self, name: &str) -> Option<u16> {
        self.index.get(name).copied()
    }
}

/// How a section's block indices are stored.
enum Data<'a> {
    One,                                                  // the whole section is its palette's only block
    Packed { longs: crate::world::nbt::Longs<'a>, bits: u32, span: bool },
    Numeric,                                              // before 1.13: the palette is the 4096 blocks
}

pub struct Section<'a> {
    pub y: i32, // its index: blocks y * 16 ..= y * 16 + 15
    palette: Vec<u16>,
    data: Data<'a>,
}

impl Section<'_> {
    /// The block at `i` (y * 256 + z * 16 + x inside the section).
    pub fn at(&self, i: usize) -> u16 {
        match &self.data {
            Data::One => self.palette[0],
            Data::Packed { longs, bits, span } => {
                let (bits, mask) = (*bits as usize, (1u64 << bits) - 1);
                let k = if *span {
                    let (bit, long) = (i * bits % 64, i * bits / 64);
                    let mut v = longs.get(long) >> bit;
                    if bit + bits > 64 && long + 1 < longs.len() {
                        v |= longs.get(long + 1) << (64 - bit);
                    }
                    v & mask
                } else {
                    let per = 64 / bits;
                    (longs.get(i / per) >> (i % per * bits)) & mask
                };
                self.palette.get(k as usize).copied().unwrap_or(self.palette[0])
            }
            Data::Numeric => self.palette[i],
        }
    }

    /// Whether its palette has `id`: without it the section has none (with it, it may still have none: the palette
    /// keeps what was there once).
    pub fn may_have(&self, id: u16) -> bool {
        self.palette.contains(&id)
    }

    /// Whether its palette has any block but `id` (with `id` 0 for the blocks not looked for: whether it may have any
    /// that are).
    pub fn may_have_other(&self, id: u16) -> bool {
        self.palette.iter().any(|&p| p != id)
    }

    /// Whether block `id` is anywhere in the section (not only in its palette: a palette may keep a block that
    /// was broken since).
    pub fn has(&self, id: u16) -> bool {
        self.palette.contains(&id) && (matches!(self.data, Data::One) || (0..4096).any(|i| self.at(i) == id))
    }
}

/// The blocks of a chunk, section by section, the lowest first.
pub struct Blocks<'a> {
    pub sections: Vec<Section<'a>>,
}

/// Bits per index and whether they run over into the next long, from the array's length: since 1.16 an index
/// never runs over (`ceil(4096 / (64 / bits))` longs), before it did (`64 * bits` longs).
fn layout(len: usize, palette: usize, min: u32) -> Option<(u32, bool)> {
    let need = (usize::BITS - (palette.max(2) - 1).leading_zeros()).max(min);
    (need..=16).find_map(|b| {
        if len == 4096usize.div_ceil(64 / b as usize) {
            Some((b, false))
        } else if b == need && len == 64 * b as usize {
            Some((b, true))
        } else {
            None
        }
    })
}

/// The block of a block state — a palette entry, a blueprint's, the one a falling block or an enderman has: a plain
/// name, `{Name}`, `{id}` or a name wrapped as `{"": name}`.
pub fn entry_name(e: &Tag) -> Option<String> {
    let e = e.unwrap();
    e.text().or_else(|| e.any(&["Name", "id"]).and_then(Tag::text)).map(|s| s.into_owned())
}

/// A palette entry's state: its properties as "key=value" by their keys, joined with commas ("axis=x,waterlogged=false");
/// "" for a block without them (and before 1.13).
pub fn state(e: &Tag) -> String {
    let Some(Tag::Compound(props)) = e.unwrap().any(&["Properties", "properties"]) else { return String::new() };
    let mut kv: Vec<String> = props.iter().filter_map(|(k, v)| Some(format!("{}={}", String::from_utf8_lossy(k), v.text()?))).collect();
    kv.sort();
    kv.join(",")
}

/// What the 3D view reads of a chunk: all but what is big and not about blocks (block entities, entities, structures,
/// heightmaps, ticks), so that the palette's states are there too.
pub fn tree_3d(b: &[u8]) -> Option<Tag<'_>> {
    crate::world::nbt::read_some(b, |n| {
        !matches!(n, b"block_entities" | b"TileEntities" | b"Entities" | b"structures" | b"Structures" | b"Heightmaps" | b"block_ticks" | b"fluid_ticks" | b"TileTicks" | b"LiquidTicks" | b"PostProcessing" | b"blending_data" | b"CarvingMasks")
    })
}

/// Whether the game has lit the chunk: its saved light can be trusted (`isLightOn` since 1.14, `LightPopulated` before).
pub fn lit(c: &Tag) -> bool {
    level(c).any(&["isLightOn", "LightPopulated"]).and_then(Tag::int).is_some_and(|v| v != 0)
}

/// The cells of 4 × 4 × 4 blocks whose biome passes `test`, by section: its height and a bit for each cell
/// (`(y / 4 * 4 + z / 4) * 4 + x / 4`, within the section). Only since 1.18; sections with none are left out.
pub fn biome_cells(c: &Tag, test: impl Fn(&str) -> bool) -> Vec<(i32, u64)> {
    let mut out = Vec::new();
    for s in level(c).get("sections").map_or(&[][..], Tag::items) {
        let (Some(y), Some(b)) = (s.get("Y").and_then(Tag::int), s.get("biomes")) else { continue };
        let palette: Vec<bool> = b.get("palette").map_or(&[][..], Tag::items).iter().map(|p| p.unwrap().text().is_some_and(|n| test(&n))).collect();
        if !palette.contains(&true) {
            continue;
        }
        let mut mask = 0u64;
        if palette.len() == 1 {
            mask = u64::MAX;
        } else if let Some(longs) = b.get("data").and_then(Tag::longs) {
            let bits = (usize::BITS - (palette.len() - 1).leading_zeros()) as usize;
            let per = 64 / bits;
            if longs.len() < 64usize.div_ceil(per) {
                continue;
            }
            for i in 0..64 {
                let k = (longs.get(i / per) >> (i % per * bits) & ((1 << bits) - 1)) as usize;
                if palette.get(k) == Some(&true) {
                    mask |= 1 << i;
                }
            }
        }
        out.push((y as i32, mask));
    }
    out
}

/// The light a chunk has saved, cell by cell from height `from` to `to` (both with it): x, height, z, and the sky's light in
/// the high half, blocks' in the low. A section without the sky's light has that of the one over it, at its bottom (full
/// when there is none), as the game reads it; `dark`: a world with no sky. A chunk never lit: the sky's everywhere.
pub fn light(c: &Tag, dark: bool, (from, to): (i32, i32), mut put: impl FnMut(usize, i32, usize, u8)) {
    let half = |t: Option<&Tag>| match t {
        Some(Tag::Bytes(b)) if b.len() == 2048 => Some(b.to_vec()),
        _ => None,
    };
    // Each section's height, its blocks' light, the sky's.
    type Section = (i32, Option<Vec<u8>>, Option<Vec<u8>>);
    let l = level(c);
    let sections: Vec<Section> = l
        .any(&["sections", "Sections"])
        .map_or(&[][..], Tag::items)
        .iter()
        .filter_map(|s| Some((s.get("Y").and_then(Tag::int)? as i32, half(s.get("BlockLight")), half(s.get("SkyLight")))))
        .collect();
    let lit = sections.iter().any(|s| s.1.is_some() || s.2.is_some());
    let at = |b: &[u8], i: usize| b[i / 2] >> (4 * (i % 2)) & 15;
    let mut above = [if dark { 0u8 } else { 15 }; 256]; // the sky's light at the bottom of the section over this
    for y in (from >> 4..=to >> 4).rev() {
        let s = sections.iter().find(|s| s.0 == y);
        let (block, sky) = s.map_or((None, None), |s| (s.1.as_deref(), s.2.as_deref()));
        for i in 0..4096 {
            let sky = if !lit { 15 } else { sky.map_or(above[i & 255], |b| at(b, i)) };
            let h = y * 16 + (i >> 8) as i32;
            if (from..=to).contains(&h) {
                put(i & 15, h, i >> 4 & 15, sky << 4 | block.map_or(0, |b| at(b, i)));
            }
        }
        if let Some(b) = sky {
            above = std::array::from_fn(|i| at(b, i));
        }
    }
}

impl<'a> Blocks<'a> {
    /// A chunk's blocks, each palette entry named by `names` (given the entry too, None before 1.13, for its state:
    /// `state`).
    pub fn with(c: &Tag<'a>, names: &mut impl FnMut(&str, Option<&Tag>) -> u16) -> Option<Blocks<'a>> {
        let l = level(c);
        let mut sections = Vec::new();
        for s in l.any(&["sections", "Sections"]).map_or(&[][..], Tag::items) {
            // The game keeps it as a byte; what is past one is a broken chunk's.
            let Some(y) = s.get("Y").and_then(Tag::int).filter(|y| (-128..128).contains(y)) else { continue };
            let (palette, data) = match s.get("block_states") {
                Some(bs) => (bs.get("palette").map_or(&[][..], Tag::items), bs.get("data")),
                None => (s.get("Palette").map_or(&[][..], Tag::items), s.get("BlockStates")),
            };
            let section = if !palette.is_empty() {
                let ids: Vec<u16> = palette.iter().map(|e| names(&entry_name(e).unwrap_or_default(), Some(e))).collect();
                match data.and_then(Tag::longs) {
                    Some(longs) => {
                        let Some((bits, span)) = layout(longs.len(), ids.len(), 4) else { continue }; // broken: skipped
                        Section { y: y as i32, palette: ids, data: Data::Packed { longs, bits, span } }
                    }
                    None => Section { y: y as i32, palette: ids, data: Data::One },
                }
            } else if let Some(Tag::Bytes(blocks)) = s.get("Blocks").filter(|b| matches!(b, Tag::Bytes(b) if b.len() == 4096)) {
                let add = match s.get("Add") {
                    Some(Tag::Bytes(a)) if a.len() == 2048 => Some(a),
                    _ => None,
                };
                let ids = (0..4096)
                    .map(|i| {
                        let hi = add.map_or(0, |a| (a[i / 2] >> (4 * (i % 2))) & 15) as u16;
                        names(numeric(blocks[i] as u16 | hi << 8), None)
                    })
                    .collect();
                Section { y: y as i32, palette: ids, data: Data::Numeric }
            } else {
                continue;
            };
            sections.push(section);
        }
        sections.sort_by_key(|s| s.y);
        (!sections.is_empty()).then_some(Blocks { sections })
    }

    pub fn min_y(&self) -> i32 {
        self.sections.first().map_or(0, |s| s.y * 16)
    }

    pub fn max_y(&self) -> i32 {
        self.sections.last().map_or(0, |s| s.y * 16 + 15)
    }

    /// The block at (x, y, z) of the chunk; None where there is no section (air).
    pub fn block(&self, x: usize, y: i32, z: usize) -> Option<u16> {
        let k = self.sections.binary_search_by_key(&y.div_euclid(16), |s| s.y).ok()?;
        Some(self.sections[k].at((y.rem_euclid(16) as usize) * 256 + z * 16 + x))
    }
}

/// What the map shows for one column of blocks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hit {
    pub block: u16, // the block seen from above
    pub y: i16,
    pub depth: u8, // of the water over it, when the block is water (0 for any other)
    pub found: bool,
    pub gap: Option<(i16, i16, u16)>, // under the land's top, air: the land's lowest block over it, the top one under, its block (`gap`)
}

/// Looks down the chunk's columns (`z * 16 + x`) for the block seen from above: all 256, or with `step` 4 only
/// every fourth in each direction (16, for a picture of a pixel a chunk). With a height (`slice`), as the minimap of
/// Xaero does in caves: from that height down, past the rock it starts in, to the first floor under air; without,
/// the top of the land. With `depth` too, no deeper than that many blocks under the height, as map mods' cave mode: a
/// floor farther down is not found. `air` says which blocks are seen through, `water` which are water (its depth is
/// counted). With `gaps` (what is seen through there: air, falling water), at the land's top only, the air under it
/// too (`gap`).
pub fn columns(b: &Blocks, slice: Option<i32>, depth: Option<i32>, air: &dyn Fn(u16) -> bool, water: &dyn Fn(u16) -> bool, step: usize, gaps: Option<&dyn Fn(u16) -> bool>) -> [Hit; 256] {
    let mut out = [Hit::default(); 256];
    let top = slice.map_or(b.max_y(), |s| s.min(b.max_y()));
    let bottom = match (slice, depth) {
        (Some(s), Some(d)) => b.min_y().max(s - d),
        _ => b.min_y(),
    };
    for (k, hit) in out.iter_mut().enumerate() {
        let (x, z) = (k % 16, k / 16);
        if step > 1 && (x % step != step / 2 || z % step != step / 2) {
            continue;
        }
        let mut open = slice.is_none() || slice.is_some_and(|s| s > b.max_y());
        let mut y = top;
        'down: while y >= bottom {
            let Ok(si) = b.sections.binary_search_by_key(&y.div_euclid(16), |s| s.y) else {
                open = true; // no section: air
                y = y.div_euclid(16) * 16 - 1;
                continue;
            };
            let s = &b.sections[si];
            if matches!(s.data, Data::One) && air(s.palette[0]) {
                open = true;
                y = s.y * 16 - 1;
                continue;
            }
            while y >= s.y * 16 {
                let id = s.at((y.rem_euclid(16) as usize) * 256 + z * 16 + x);
                if air(id) {
                    open = true;
                } else if open {
                    let mut depth = 0u8;
                    if water(id) {
                        while depth < 16 && b.block(x, y - depth as i32 - 1, z).is_some_and(water) {
                            depth += 1;
                        }
                        depth += 1;
                    }
                    let gap = gaps.filter(|_| slice.is_none() && (step > 1 || looked(x, z))).and_then(|open| gap(b, (x, z), y, open));
                    *hit = Hit { block: id, y: y as i16, depth, found: true, gap };
                    break 'down;
                }
                y -= 1;
            }
        }
    }
    out
}

/// How far under the land's top air is looked for, and how high it must be (blocks): a floating island's underside
/// (some float 150 blocks thick a dozen over the sea), an overhang, not the air under most trees' leaves.
const GAP_LOOK: i32 = 256;
pub const GAP: i32 = 8;
/// Air under the land is looked for down to this height only: lower down it is caves, which are not seen (an island's
/// underside and an overhang are over the sea or the land around). Most columns are looked at a few times only.
const GAP_FLOOR: i32 = 32;

/// Whether air is looked for under this column, where every one is read: under one of four, for tiles four blocks to a pixel.
pub fn looked(x: usize, z: usize) -> bool {
    x % 2 == 1 && z % 2 == 1
}

/// Under the top block at `y` of column (x, z): the highest air (at least `GAP` blocks) starting within `GAP_LOOK`, as
/// (the lowest block over it, the top block under it: i16::MIN where there is none, the void under an island of the
/// End, and that block). The highest, not the first: under an island that is the open air down to the sea, not a cave in the island.
/// `open`: what counts as air. Looked at every `GAP`th block: air that high always has one of them in it.
fn gap(b: &Blocks, (x, z): (usize, usize), y: i32, open: &dyn Fn(u16) -> bool) -> Option<(i16, i16, u16)> {
    // The block at a height: its section found straight away (they come one after another, nearly always), not
    // searched for — this runs for every column the map reads.
    let first = b.sections.first()?.y;
    let block = |y: i32| -> Option<u16> {
        let sy = y.div_euclid(16);
        let s = usize::try_from(sy - first).ok().and_then(|k| b.sections.get(k)).filter(|s| s.y == sy);
        let s = s.or_else(|| b.sections.binary_search_by_key(&sy, |s| s.y).ok().map(|k| &b.sections[k]))?;
        Some(s.at((y.rem_euclid(16) as usize) * 256 + z * 16 + x))
    };
    let low = b.min_y();
    let air = |y: i32| block(y).is_none_or(open);
    // A whole section of air (or none at all): the air under an island is mostly that.
    let empty = |sy: i32| match b.sections.binary_search_by_key(&sy, |s| s.y) {
        Ok(k) => matches!(b.sections[k].data, Data::One) && open(b.sections[k].palette[0]),
        Err(_) => true,
    };
    let mut best: Option<(i32, i16, i16, u16)> = None;
    let mut s = y - GAP;
    while s >= (y - GAP_LOOK).max(low).max(GAP_FLOOR) {
        if !air(s) {
            s -= GAP;
            continue;
        }
        // The air around it: up to the land over it (the sample before was land), down to the land under it, past
        // whole sections of air at once.
        let (mut top, mut bottom) = (s, s);
        while top < y && air(top + 1) {
            top += 1;
        }
        while bottom > low && air(bottom - 1) {
            bottom -= 1;
            while bottom.rem_euclid(16) == 0 && bottom - 16 >= low && empty(bottom.div_euclid(16) - 1) {
                bottom -= 16;
            }
        }
        let high = top - bottom + 1;
        if high >= GAP && best.is_none_or(|b| high > b.0) {
            let ground = if bottom > low { (bottom - 1) as i16 } else { i16::MIN };
            best = Some((high, (top + 1) as i16, ground, block(bottom - 1).unwrap_or(0)));
        }
        s = bottom - GAP;
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// The players' blocks before 1.13 were numbers: the common ones, by their names since. Others are left out of
/// the map (a mod's numbers were its own in each world).
fn numeric(id: u16) -> &'static str {
    match id {
        0 => "minecraft:air",
        1 => "minecraft:stone",
        2 => "minecraft:grass_block",
        3 => "minecraft:dirt",
        4 => "minecraft:cobblestone",
        5 => "minecraft:oak_planks",
        7 => "minecraft:bedrock",
        8 | 9 => "minecraft:water",
        10 | 11 => "minecraft:lava",
        12 => "minecraft:sand",
        13 => "minecraft:gravel",
        14 => "minecraft:gold_ore",
        15 => "minecraft:iron_ore",
        16 => "minecraft:coal_ore",
        17 => "minecraft:oak_log",
        18 => "minecraft:oak_leaves",
        20 => "minecraft:glass",
        24 => "minecraft:sandstone",
        31 => "minecraft:short_grass",
        35 => "minecraft:white_wool",
        41 => "minecraft:gold_block",
        42 => "minecraft:iron_block",
        43 | 44 => "minecraft:smooth_stone",
        45 => "minecraft:bricks",
        48 => "minecraft:mossy_cobblestone",
        49 => "minecraft:obsidian",
        53 => "minecraft:oak_stairs",
        54 => "minecraft:chest",
        56 => "minecraft:diamond_ore",
        57 => "minecraft:diamond_block",
        58 => "minecraft:crafting_table",
        60 => "minecraft:farmland",
        67 => "minecraft:cobblestone_stairs",
        78 => "minecraft:snow",
        79 => "minecraft:ice",
        80 => "minecraft:snow_block",
        81 => "minecraft:cactus",
        82 => "minecraft:clay",
        83 => "minecraft:sugar_cane",
        86 => "minecraft:pumpkin",
        87 => "minecraft:netherrack",
        88 => "minecraft:soul_sand",
        89 => "minecraft:glowstone",
        90 => "minecraft:nether_portal",
        98 => "minecraft:stone_bricks",
        103 => "minecraft:melon",
        106 => "minecraft:vine",
        110 => "minecraft:mycelium",
        111 => "minecraft:lily_pad",
        112 => "minecraft:nether_bricks",
        121 => "minecraft:end_stone",
        138 => "minecraft:beacon",
        159 | 172 => "minecraft:terracotta",
        161 => "minecraft:acacia_leaves",
        162 => "minecraft:acacia_log",
        174 => "minecraft:packed_ice",
        179 => "minecraft:red_sandstone",
        208 => "minecraft:dirt_path",
        219..=234 => "minecraft:shulker_box",
        _ => "",
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file};

    /// Packs palette indices as the game writes them: since 1.16 (`span` false) or before.
    pub(crate) fn pack(idx: &[u16], bits: u32, span: bool) -> Vec<i64> {
        let b = bits as usize;
        let n = if span { 64 * b } else { 4096usize.div_ceil(64 / b) };
        let mut longs = vec![0u64; n];
        for (i, &v) in idx.iter().enumerate() {
            let v = v as u64;
            if span {
                let (bit, long) = (i * b % 64, i * b / 64);
                longs[long] |= v << bit;
                if bit + b > 64 {
                    longs[long + 1] |= v >> (64 - bit);
                }
            } else {
                let per = 64 / b;
                longs[i / per] |= v << (i % per * b);
            }
        }
        longs.into_iter().map(|l| l as i64).collect()
    }

    /// A chunk as the game writes it since 1.18; the palettes in the 26.3 way when `new` (names, `id`, and the ""
    /// wrapper), else `{Name}`. Columns of stone up to y 63, grass on top, one block of diamond at (3, 10, 4).
    pub(crate) fn chunk_118(inhabited: i64, status: &'static str, new: bool, extra: Vec<(&'static str, V<'static>)>) -> Vec<u8> {
        let entry = |name: &'static str| if new { V::C(vec![("", V::S(name))]) } else { V::C(vec![("Name", V::S(name))]) };
        let mut sections = Vec::new();
        for y in -4..20i32 {
            let palette = if y < 3 {
                V::List(10, vec![entry("minecraft:stone"), entry("minecraft:diamond_block")])
            } else if y == 3 {
                V::List(10, vec![entry("minecraft:stone"), entry("minecraft:air"), if new { V::C(vec![("id", V::S("minecraft:grass_block")), ("properties", V::C(vec![("snowy", V::S("false"))]))]) } else { entry("minecraft:grass_block") }])
            } else {
                V::List(8, vec![V::S("minecraft:air")])
            };
            let mut bs = vec![("palette", palette)];
            if y <= 3 {
                let idx: Vec<u16> = (0..4096)
                    .map(|i| {
                        let (by, z, x) = (y * 16 + i / 256, (i / 16) % 16, i % 16);
                        if y < 3 {
                            u16::from((x, by, z) == (3, 10, 4))
                        } else if by < 63 {
                            0
                        } else if by == 63 {
                            2
                        } else {
                            1
                        }
                    })
                    .collect();
                bs.push(("data", V::Longs(pack(&idx, 4, false))));
            }
            sections.push(V::C(vec![("Y", V::B(y as i8)), ("block_states", V::C(bs))]));
        }
        let mut root = vec![
            ("DataVersion", V::I(if new { 5023 } else { 3953 })),
            ("xPos", V::I(0)),
            ("zPos", V::I(0)),
            ("yPos", V::I(-4)),
            (if new { "status" } else { "Status" }, V::S(status)),
            ("InhabitedTime", V::L(inhabited)),
            ("sections", V::List(10, sections)),
        ];
        root.extend(extra);
        file(V::C(root))
    }

    pub(crate) fn facts_of(c: &[u8]) -> Facts {
        read(&crate::world::nbt::read(c).unwrap(), &mut Names::default()).facts
    }

    fn top(c: &[u8], slice: Option<i32>) -> (Vec<String>, [Hit; 256]) {
        top_to(c, slice, None)
    }

    fn top_to(c: &[u8], slice: Option<i32>, depth: Option<i32>) -> (Vec<String>, [Hit; 256]) {
        let t = crate::world::nbt::read(c).unwrap();
        let mut names = Names::default();
        let b = read(&t, &mut names).blocks.unwrap();
        let list = names.list.clone();
        let air = |id: u16| list[id as usize].ends_with(":air") || list[id as usize].is_empty();
        let hits = columns(&b, slice, depth, &air, &|id| list[id as usize] == "minecraft:water", 1, Some(&air));
        (names.list, hits)
    }

    /// Palette entries' states, in both formats: sorted "key=value" pairs; none for a plain name.
    #[test]
    fn states_of_palette_entries() {
        let c = chunk_118(0, "minecraft:full", true, Vec::new());
        let t = tree_3d(&c).unwrap();
        let mut states = Vec::new();
        Blocks::with(&t, &mut |n, e| {
            states.push((n.to_string(), e.map(state).unwrap_or_default()));
            0
        });
        assert!(states.contains(&("minecraft:grass_block".to_string(), "snowy=false".to_string())));
        assert!(states.contains(&("minecraft:stone".to_string(), String::new())));
        let old = crate::world::nbt::write::file(crate::world::nbt::write::V::C(vec![("Name", crate::world::nbt::write::V::S("minecraft:oak_log")), ("Properties", crate::world::nbt::write::V::C(vec![("axis", crate::world::nbt::write::V::S("x")), ("a", crate::world::nbt::write::V::S("1"))]))]));
        assert_eq!(state(&crate::world::nbt::read(&old).unwrap()), "a=1,axis=x");
    }

    #[test]
    fn chunks_since_118_and_in_263() {
        for new in [false, true] {
            let c = chunk_118(7997, "minecraft:full", new, vec![]);
            let f = facts_of(&c);
            assert_eq!(f, Facts { inhabited: 7997, full: true, finds: DIAMOND });
            let (names, hits) = top(&c, None);
            assert!(hits.iter().all(|h| h.found && h.y == 63 && names[h.block as usize] == "minecraft:grass_block"), "{new}");
            assert!(hits.iter().all(|h| h.gap.is_none()), "rock all the way down");
            // Under the ground (a slice in the rock): down through it to air — there is none, so nothing.
            let (_, deep) = top(&c, Some(20));
            assert!(deep.iter().all(|h| !h.found));
            // A slice above the land is the land.
            assert!(top(&c, Some(100)).1.iter().all(|h| h.y == 63));
            // Looked at no deeper than a depth (fair play's Nether, as map mods' cave mode): the land 37 under the slice
            // is too far at 32, seen at 40.
            assert!(top_to(&c, Some(100), Some(32)).1.iter().all(|h| !h.found));
            assert!(top_to(&c, Some(100), Some(40)).1.iter().all(|h| h.found && h.y == 63));
            // Read with only what the window looks at: the same facts and blocks.
            let extra = chunk_118(7997, "minecraft:full", new, vec![("Heightmaps", V::C(vec![("WORLD_SURFACE", V::Longs(vec![1; 37]))])), ("structures", V::C(vec![("starts", V::C(vec![]))]))]);
            let (mut a, mut b) = (Names::default(), Names::default());
            let (whole, some) = (crate::world::nbt::read(&extra).unwrap(), tree(&extra).unwrap());
            let (ra, rb) = (read(&whole, &mut a), read(&some, &mut b));
            assert_eq!(ra.facts, rb.facts);
            assert!(some.get("Heightmaps").is_none() && some.get("structures").is_some_and(|s| s.get("References").is_none()), "of the structures, only the ones that start here");
            // Read again for its finds: of the structures, only which are over it.
            let again = finds_tree(&extra).unwrap();
            assert!(again.get("sections").is_none() && again.get("structures").is_some_and(|s| s.get("starts").is_none()));
            let (ba, bb) = (ra.blocks.unwrap(), rb.blocks.unwrap());
            assert!((0..4096).all(|i| a.list[ba.sections[7].at(i) as usize] == b.list[bb.sections[7].at(i) as usize]));
        }
        let proto = chunk_118(0, "minecraft:features", true, vec![]);
        assert!(!facts_of(&proto).full);
    }

    /// Block entities: a beacon, an empty shulker box (still a player's), a chest with things in it; a chest of a
    /// dungeon nobody opened (only its loot table) is not a find. Where players never came (`InhabitedTime` 0: the land
    /// a mod or the view's distance made ahead), a chest with things and an opened one are not a player's: a mod's
    /// building put them so. The beacon, the diamond and the shulker box still count there.
    #[test]
    fn finds_in_block_entities() {
        let be = |id: &'static str, items: bool| {
            let mut e = vec![("id", V::S(id))];
            if items {
                e.push(("Items", V::List(10, vec![V::C(vec![("id", V::S("minecraft:diamond")), ("count", V::I(3))])])));
            } else {
                e.push(("LootTable", V::S("minecraft:chests/simple_dungeon")));
            }
            V::C(e)
        };
        let barrel = || V::C(vec![("id", V::S("minecraft:barrel"))]);
        let f = |ticks: i64, list: Vec<V<'static>>| facts_of(&chunk_118(ticks, "minecraft:full", true, vec![("block_entities", V::List(10, list))])).finds;
        for ticks in [1, 20 * 60 * 30] {
            assert_eq!(f(ticks, vec![be("minecraft:chest", false)]), DIAMOND);
            assert_eq!(f(ticks, vec![be("minecraft:chest", true)]), DIAMOND | ITEMS);
            assert_eq!(f(ticks, vec![be("minecraft:beacon", false), be("minecraft:red_shulker_box", false)]), DIAMOND | BEACON | SHULKER);
            // Empty, without its loot table: someone opened it (or put it there).
            assert_eq!(f(ticks, vec![barrel()]), DIAMOND | OPENED);
        }
        // Nobody came near: what was found one by one is the same, but the traces do not count.
        let all = || vec![be("minecraft:chest", true), barrel(), be("minecraft:beacon", false), be("minecraft:red_shulker_box", false)];
        assert_eq!(all().into_iter().fold(0, |k, e| k | entity_finds(&crate::world::nbt::read(&file(e)).unwrap())), ITEMS | OPENED | BEACON | SHULKER);
        assert_eq!(f(0, all()), DIAMOND | BEACON | SHULKER);
        assert_eq!(by_players(ITEMS | OPENED | PORTAL | NETHERITE, 0), PORTAL | NETHERITE);
        assert_eq!(by_players(ITEMS | OPENED, 1), ITEMS | OPENED);
    }

    /// What the map's other layers read of a chunk: the biome where a column's land is (each 4 × 4 × 4 blocks have
    /// one: here the desert only from block x 8, y 4 of section 0), the structures that start in it with their whole
    /// box, its spawners.
    #[test]
    fn biomes_structures_spawners() {
        let mut idx = [0u16; 64];
        for (i, v) in idx.iter_mut().enumerate() {
            *v = u16::from(i % 4 >= 2 && i / 16 >= 1); // x of a cell 2..4 (blocks 8..16), y of a cell 1.. (blocks 4..)
        }
        let longs = pack(&idx[..], 1, false); // one bit each: 64 to a long
        let biomes = V::C(vec![("palette", V::List(8, vec![V::S("minecraft:plains"), V::S("minecraft:desert")])), ("data", V::Longs(longs[..1].to_vec()))]);
        let piece = |bb: Vec<i32>| V::C(vec![("id", V::S("minecraft:jigsaw")), ("BB", V::Ints(bb))]);
        let start = V::C(vec![("id", V::S("minecraft:village_plains")), ("Children", V::List(10, vec![piece(vec![0, 60, 0, 20, 70, 10]), piece(vec![-5, 60, 4, 8, 64, 30])]))]);
        let spawner = V::C(vec![("id", V::S("minecraft:mob_spawner")), ("x", V::I(3)), ("y", V::I(-20)), ("z", V::I(9))]);
        let c = file(V::C(vec![
            ("sections", V::List(10, vec![V::C(vec![("Y", V::B(0)), ("biomes", biomes)])])),
            ("structures", V::C(vec![("starts", V::C(vec![("minecraft:village_plains", start), ("minecraft:mineshaft", V::C(vec![("id", V::S("INVALID"))]))])), ("References", V::C(vec![]))])),
            ("block_entities", V::List(10, vec![spawner, V::C(vec![("id", V::S("minecraft:chest"))])])),
        ]));
        let t = tree(&c).unwrap();
        assert_eq!(biome(&t, 9, 5, 0).as_deref(), Some("minecraft:desert"));
        assert_eq!(biome(&t, 7, 5, 0).as_deref(), Some("minecraft:plains"));
        assert_eq!(biome(&t, 9, 3, 0).as_deref(), Some("minecraft:plains"));
        assert_eq!(biome(&t, 9, 40, 0), None, "no section there");
        let short = V::C(vec![("palette", V::List(8, vec![V::S("minecraft:plains"), V::S("minecraft:desert")])), ("data", V::Longs(Vec::new()))]);
        let short = file(V::C(vec![("sections", V::List(10, vec![V::C(vec![("Y", V::B(0)), ("biomes", short)])]))]));
        assert_eq!(biome(&tree(&short).unwrap(), 9, 5, 0), None, "a broken chunk does not close Modivi");
        let s = starts(&t);
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].0.as_ref(), s[0].1), ("minecraft:village_plains", [-5, 0, 20, 30, 60, 70]));
        assert_eq!(spawners(&t), vec![[3, -20, 9]]);
    }

    /// 1.13–1.15: under `Level`, `Palette` and `BlockStates` with indices running over into the next long (5 bits:
    /// 320 longs); 1.16–1.17: the same without (342 longs). Both read the same blocks.
    #[test]
    fn chunks_from_113_to_117() {
        let mut idx = vec![0u16; 4096];
        for (i, v) in idx.iter_mut().enumerate() {
            *v = (i % 17) as u16; // 17 blocks: 5 bits
        }
        const NAMES: [&str; 17] = ["minecraft:air", "minecraft:b1", "minecraft:b2", "minecraft:b3", "minecraft:b4", "minecraft:b5", "minecraft:b6", "minecraft:b7", "minecraft:b8", "minecraft:b9", "minecraft:b10", "minecraft:b11", "minecraft:b12", "minecraft:b13", "minecraft:b14", "minecraft:b15", "minecraft:b16"];
        for span in [true, false] {
            let longs = pack(&idx, 5, span);
            assert_eq!(longs.len(), if span { 320 } else { 342 });
            let palette = NAMES.iter().map(|n| V::C(vec![("Name", V::S(n))])).collect();
            let section = V::C(vec![("Y", V::B(0)), ("Palette", V::List(10, palette)), ("BlockStates", V::Longs(longs))]);
            let c = file(V::C(vec![("DataVersion", V::I(if span { 2230 } else { 2730 })), ("Level", V::C(vec![
                ("InhabitedTime", V::L(1200)),
                ("Status", V::S("full")),
                ("Sections", V::List(10, vec![section])),
            ]))]));
            let t = crate::world::nbt::read(&c).unwrap();
            let mut names = Names::default();
            let r = read(&t, &mut names);
            assert_eq!(r.facts, Facts { inhabited: 1200, full: true, finds: 0 });
            let b = r.blocks.unwrap();
            for i in [0, 1, 12, 13, 63, 64, 100, 4095] {
                assert_eq!(names.list[b.sections[0].at(i) as usize], if i % 17 == 0 { "minecraft:air".to_string() } else { format!("minecraft:b{}", i % 17) }, "{i} {span}");
            }
        }
    }

    /// Before 1.13: numeric ids in `Blocks`, a beacon among them; `TerrainPopulated` says whether it is finished.
    #[test]
    fn chunks_before_113() {
        let mut blocks = vec![1u8; 4096]; // stone
        blocks[5 * 256 + 2 * 16 + 1] = 138; // a beacon at (1, 5, 2)
        blocks[12 * 256..].fill(0);
        let c = file(V::C(vec![("Level", V::C(vec![
            ("InhabitedTime", V::L(99)),
            ("TerrainPopulated", V::B(1)),
            ("TileEntities", V::List(10, vec![V::C(vec![("id", V::S("Chest")), ("Items", V::List(10, vec![V::C(vec![("id", V::S("minecraft:stone"))])]))])])),
            ("Sections", V::List(10, vec![V::C(vec![("Y", V::B(0)), ("Blocks", V::Bytes(blocks))])])),
        ]))]));
        assert_eq!(facts_of(&c), Facts { inhabited: 99, full: true, finds: BEACON | ITEMS });
        let (names, hits) = top(&c, None);
        assert!(hits.iter().all(|h| h.y == 11 && names[h.block as usize] == "minecraft:stone"));
    }

    /// Land over air (a floating island): the air under the land's top is found, with the land under it; a short gap
    /// (under a tree's leaves) is not.
    #[test]
    fn air_under_the_top() {
        let section = |y: i8, from: usize, to: usize| {
            let mut blocks = vec![0u8; 4096];
            blocks[from * 256..to * 256].fill(1); // stone
            V::C(vec![("Y", V::B(y)), ("Blocks", V::Bytes(blocks))])
        };
        // Stone at 0..=3, none at 16..=31, stone at 40..=44: the island's underside at 40, the land under it at 3.
        let c = file(V::C(vec![("Level", V::C(vec![("Sections", V::List(10, vec![section(0, 0, 4), section(2, 8, 13)]))]))]));
        let (_, hits) = top(&c, None);
        assert!(hits.iter().enumerate().all(|(k, h)| h.y == 44 && h.gap.map(|g| (g.0, g.1)) == looked(k % 16, k / 16).then_some((40, 3))), "{:?}", hits[17]);
        // The island up to 63 with a cave in it (46..=54): the air under the island is higher, it is the one.
        let mut cave = section(3, 0, 16);
        let V::C(f) = &mut cave else { unreachable!() };
        let V::Bytes(blocks) = &mut f[1].1 else { unreachable!() };
        blocks[..7 * 256].fill(0); // 48..=54
        let mut low = section(2, 8, 16);
        let V::C(f) = &mut low else { unreachable!() };
        let V::Bytes(blocks) = &mut f[1].1 else { unreachable!() };
        blocks[14 * 256..].fill(0); // 46..=47
        let c = file(V::C(vec![("Level", V::C(vec![("Sections", V::List(10, vec![section(0, 0, 4), low, cave]))]))]));
        let (_, hits) = top(&c, None);
        assert!(hits.iter().enumerate().all(|(k, h)| h.y == 63 && h.gap.map(|g| (g.0, g.1)) == looked(k % 16, k / 16).then_some((40, 3))), "{:?}", hits[17]);
        assert!(top(&c, Some(30)).1.iter().all(|h| h.gap.is_none()), "only at the land's top");
        // Air 6 high (12..=17) under the top: not a gap.
        let c = file(V::C(vec![("Level", V::C(vec![("Sections", V::List(10, vec![section(0, 0, 12), section(1, 2, 9)]))]))]));
        assert!(top(&c, None).1.iter().all(|h| h.y == 24 && h.gap.is_none()));
    }

    /// Falling water is named apart (`FALLING`): a waterfall off an island is air where its underside is looked for.
    #[test]
    fn falling_water_under_an_island() {
        let water = || V::C(vec![("Name", V::S("minecraft:water")), ("Properties", V::C(vec![("level", V::S("8"))]))]);
        let section = |y: i8, from: i32, to: i32, over: u16| {
            // Stone from `from` to `to` (blocks of this section), falling water under it, `over` over it.
            let idx: Vec<u16> = (0..4096).map(|i| if (from..to).contains(&(i / 256)) { 0 } else if i / 256 < from { 2 } else { over }).collect();
            let palette = V::List(10, vec![V::C(vec![("Name", V::S("minecraft:stone"))]), V::C(vec![("Name", V::S("minecraft:air"))]), water()]);
            V::C(vec![("Y", V::B(y)), ("block_states", V::C(vec![("palette", palette), ("data", V::Longs(pack(&idx, 4, false)))]))])
        };
        // Stone at 0..=3, falling water 4..=39, stone 40..=44.
        let c = file(V::C(vec![("sections", V::List(10, vec![section(0, 0, 4, 2), section(1, 16, 16, 2), section(2, 8, 13, 1)]))]));
        let t = crate::world::nbt::read(&c).unwrap();
        let mut names = Names::default();
        let b = read(&t, &mut names).blocks.unwrap();
        assert!(names.list.iter().any(|n| n == "minecraft:water[falling]"));
        let list = names.list.clone();
        let air = |id: u16| list[id as usize].ends_with(":air");
        let open = |id: u16| air(id) || list[id as usize].ends_with(FALLING);
        let hits = columns(&b, None, None, &air, &|_| false, 1, Some(&open));
        assert!(hits.iter().enumerate().all(|(k, h)| h.y == 44 && h.gap.map(|g| (g.0, g.1)) == looked(k % 16, k / 16).then_some((40, 3))), "{:?}", hits[17]);
        assert!(columns(&b, None, None, &air, &|_| false, 1, Some(&air)).iter().all(|h| h.gap.is_none()), "as water: no air under");
    }

    #[test]
    fn layouts() {
        assert_eq!(layout(256, 16, 4), Some((4, false)));
        assert_eq!(layout(342, 17, 4), Some((5, false)));
        assert_eq!(layout(320, 17, 4), Some((5, true)));
        assert_eq!(layout(256, 2, 4), Some((4, false)), "at least 4 bits");
        assert_eq!(layout(100, 16, 4), None);
    }
}
