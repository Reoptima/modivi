//! Where monsters can appear, by the game's own rules (26.3, its code read with javap): a floor to stand on, room for
//! the body over it, and dark enough there. The layer «Где могут появиться монстры» shows it: in 3D with the box
//! (`solid.rs`), on the map up close (`spawn_view.rs`).
//!
//! - The floor (`SpawnPlacementTypes.ON_GROUND`): the block under the feet passes `isValidSpawn` — its top whole
//!   (`isFaceSturdy(UP)`) and its own light under 14 — but for the game's exceptions in `Blocks` (glass, leaves, ice,
//!   trapdoors never; soul sand, mud, a jack o'lantern always; magma for those fire does not harm).
//! - The body (`NaturalSpawner.isValidEmptySpawnBlock` at the feet and the head, then `noCollision` of a zombie,
//!   0.6 × 1.95): nothing in the column's middle, no redstone signal, no water or lava, no rails, nothing that harms.
//! - The light (`Monster.isDarkEnoughToSpawn` with the dimension's test and block light limit): in the Overworld since
//!   1.18 no light from blocks at all, then the sky's up to 7 by day, any at night and in a storm. Before 1.18 blocks'
//!   light up to 7 let them by too. In the Nether light hardly matters (zombified piglins, ghasts, magma cubes do not
//!   look at it). In the End no light from blocks, and an enderman needs three blocks of height.
//! - Nobody within 24 blocks of the world's spawn (in its own dimension), nor in mushroom fields and the deep dark.
//!
//! What the layer cannot know it says in words: players near (24 blocks), slimes' and drowned's own rules, mods that
//! change spawning.

use crate::world::model::Span;
use crate::world::textures::{Block, Shape};
use crate::world::nbt::{self, Tag};
use std::path::Path;

/// A cell's code in the layer: the kind, the sides where the next cell is of another kind (its border is drawn there),
/// how high the block at the feet lifts it (a layer of snow, sixteenths), whether the sky's air reaches it.
pub const ALWAYS: u16 = 1; // dark enough by day too (the Nether's and the End's one kind as well)
pub const NIGHT: u16 = 2; // only at night and in a storm
pub const KIND: u16 = 3;
pub const WEST: u16 = 1 << 2;
pub const EAST: u16 = 1 << 3;
pub const NORTH: u16 = 1 << 4;
pub const SOUTH: u16 = 1 << 5;
pub const LIFT: u16 = 6; // shift of the lift's four bits
pub const DEEP: u16 = 1 << 10;

/// The DataVersion of 1.18: from it on, any light from blocks keeps monsters away.
const NEW_LIGHT: i64 = 2860;

/// What a block is to a monster's spawning: as the floor under its feet, and as room for its body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Role {
    pub floor: Floor,
    pub body: Body,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Floor {
    #[default]
    No,
    Yes,
    Hot, // magma: only those fire does not harm stand on it (the Nether's)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Body {
    #[default]
    Free,
    Taken,
    Burns, // fire: in the way of those it harms
}

impl Role {
    pub const AIR: Role = Role { floor: Floor::No, body: Body::Free };
}

/// What the 3D look knows of a block's room (`textures::Block`): nothing, water, a whole block, or the boxes one walks
/// into (in blocks).
pub enum Form<'a> {
    Air,
    Water,
    Whole,
    Boxes(&'a [Span]),
}

impl<'a> Form<'a> {
    /// As the 3D look has a block.
    pub fn of(b: &'a Block) -> Form<'a> {
        match (&b.shape, &b.part) {
            (Shape::Skip, _) => Form::Air,
            (_, None) => Form::Whole,
            (_, Some(p)) => Form::Boxes(&p.solid),
        }
    }
}

/// Whether the boxes cover the block's top whole: its face a floor (`isFaceSturdy(UP)`), checked by sixteenths.
fn sturdy(boxes: &[Span]) -> bool {
    let mut covered = [false; 256];
    for [lo, hi] in boxes.iter().filter(|[lo, hi]| hi[1] >= 0.999 && lo[1] < 0.999) {
        for (i, c) in covered.iter_mut().enumerate() {
            let (x, z) = (((i % 16) as f32 + 0.5) / 16.0, ((i / 16) as f32 + 0.5) / 16.0);
            *c |= (lo[0]..=hi[0]).contains(&x) && (lo[2]..=hi[2]).contains(&z);
        }
    }
    covered.iter().all(|&c| c)
}

/// Whether a box stands where a zombie's body would be: the column's middle, 0.6 wide.
fn in_the_middle(boxes: &[Span]) -> bool {
    boxes.iter().any(|[lo, hi]| lo[0] < 0.8 && hi[0] > 0.2 && lo[2] < 0.8 && hi[2] > 0.2 && lo[1] < 1.0 && hi[1] > 0.0)
}

/// A redstone signal's source one walks through (the rest stand in the way anyway).
fn signal(path: &str) -> bool {
    path.ends_with("_button") || path.ends_with("_pressure_plate") || path.ends_with("redstone_torch") || path.ends_with("redstone_wall_torch") || matches!(path, "lever" | "redstone_wire" | "tripwire_hook")
}

/// A block's role from its name ("minecraft:oak_slab"), its state ("type=bottom,waterlogged=false") and its look. The
/// game's exceptions are known by name; a mod's block goes by its look: a whole top is a floor, a whole block no room.
pub fn role(name: &str, state: &str, form: Form) -> Role {
    let (ns, path) = name.split_once(':').unwrap_or(("minecraft", name));
    let is = |k: &str, v: &str| state.split(',').any(|p| p.split_once('=') == Some((k, v)));
    let has = |k: &str| state.split(',').any(|p| p.split_once('=').is_some_and(|(key, _)| key == k));
    let mut r = match form {
        Form::Air => Role::AIR,
        Form::Water => Role { floor: Floor::No, body: Body::Taken },
        // A mod's liquid has a level and no model: not a floor.
        Form::Whole if has("level") => Role { floor: Floor::No, body: Body::Taken },
        Form::Whole => Role { floor: Floor::Yes, body: Body::Taken },
        Form::Boxes(b) => Role { floor: if sturdy(b) { Floor::Yes } else { Floor::No }, body: if in_the_middle(b) { Body::Taken } else { Body::Free } },
    };
    // Water in it, rails, a redstone signal: in every monster's way, whosever block it is.
    if is("waterlogged", "true") || path.ends_with("rail") || signal(path) {
        r.body = Body::Taken;
    }
    if ns != "minecraft" {
        return r;
    }
    let never = matches!(path, "bedrock" | "glass" | "tinted_glass" | "barrier" | "moving_piston" | "scaffolding" | "chorus_flower" | "ice" | "frosted_ice" | "honey_block" | "end_gateway")
        || path.ends_with("_stained_glass")
        || path.ends_with("_trapdoor")
        || path.ends_with("copper_grate")
        || path.ends_with("_leaves")
        // Its own light 14 or more.
        || matches!(path, "glowstone" | "sea_lantern" | "shroomlight" | "beacon")
        || path.ends_with("_froglight")
        || (path.ends_with("copper_bulb") && !path.contains("exposed") && !path.contains("weathered") && !path.contains("oxidized") && is("lit", "true"))
        || (path == "respawn_anchor" && is("charges", "4"));
    if never {
        r.floor = Floor::No;
    }
    match path {
        "soul_sand" | "mud" | "carved_pumpkin" | "jack_o_lantern" | "redstone_lamp" => r.floor = Floor::Yes,
        "magma_block" => r.floor = Floor::Hot,
        "barrier" | "lava" | "powder_snow" => r = Role { floor: Floor::No, body: Body::Taken },
        "wither_rose" | "sweet_berry_bush" | "cactus" => r.body = Body::Taken,
        "fire" | "soul_fire" => r.body = Body::Burns,
        // Its collision is empty to a monster that is not on it yet.
        "scaffolding" => r.body = Body::Free,
        // One layer of snow is walked through.
        "snow" if is("layers", "1") => r.body = Body::Free,
        _ => {}
    }
    r
}

/// Whether a biome has no monsters at all.
pub fn barren(biome: &str) -> bool {
    matches!(biome, "minecraft:mushroom_fields" | "minecraft:deep_dark")
}

/// Whether block (`x`, `y`, `z`) of a chunk is in its cells of 4 × 4 × 4 blocks that `chunk::biome_cells` found.
pub fn in_cells(cells: &[(i32, u64)], x: usize, y: i32, z: usize) -> bool {
    cells.iter().find(|s| s.0 == y.div_euclid(16)).is_some_and(|s| s.1 >> ((y.rem_euclid(16) as usize / 4 * 4 + z / 4) * 4 + x / 4) & 1 != 0)
}

/// Which rule a dimension goes by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dim {
    #[default]
    Over,
    Nether,
    End,
    Other, // a mod's: its rules are not known, the Overworld's are shown
}

impl Dim {
    pub fn of(id: &str) -> Dim {
        match id {
            crate::world::marks::OVERWORLD => Dim::Over,
            crate::world::marks::NETHER => Dim::Nether,
            crate::world::marks::END => Dim::End,
            _ => Dim::Other,
        }
    }
}

/// What a world's `level.dat` and rules tell the layer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub version: i64,                       // the DataVersion of the game that saved it last (0: not known)
    pub peaceful: bool,                     // monsters do not appear now
    pub off: bool,                          // the game's rules keep them from appearing
    pub spawn: Option<(String, [i32; 3])>, // the world's spawn: its dimension, where
    pub saved: Option<u64>,                 // when it was saved last (seconds since 1970)
}

impl Facts {
    pub fn read(world: &Path) -> Facts {
        let path = world.join("level.dat");
        let mut f = Facts { saved: crate::time::modified(&path), ..Default::default() };
        let bytes = nbt::gunzip_file(&path, 64 << 20).unwrap_or_default();
        if let Some(d) = nbt::read(&bytes).as_ref().and_then(|r| r.get("Data")) {
            f.version = d.get("DataVersion").and_then(Tag::int).unwrap_or(0);
            // A name since 26.x, a number (0 peaceful) before.
            let named = d.get("difficulty_settings").and_then(|s| s.get("difficulty")).and_then(Tag::text);
            f.peaceful = named.map_or(d.get("Difficulty").and_then(Tag::int) == Some(0), |n| n == "peaceful");
            f.spawn = d.get("spawn").and_then(|s| Some((s.get("dimension")?.text()?.into_owned(), xyz(s.get("pos")?)?))).or_else(|| {
                let at = |k: &str| d.get(k).and_then(Tag::int).map(|v| v as i32);
                Some((crate::world::marks::OVERWORLD.to_string(), [at("SpawnX")?, at("SpawnY")?, at("SpawnZ")?]))
            });
            // Before 26.x the rules are words in level.dat.
            let rule = |k: &str| d.get("GameRules").and_then(|g| g.get(k)).and_then(|v| v.text().map(|t| t == "false").or_else(|| v.int().map(|n| n == 0)));
            f.off = rule("doMobSpawning") == Some(true) || rule("spawnMonsters") == Some(true);
        }
        let rules = nbt::gunzip_file(&world.join("data").join("minecraft").join("game_rules.dat"), 4 << 20).unwrap_or_default();
        if let Some(r) = nbt::read(&rules).as_ref().and_then(|r| r.get("data")) {
            let off = |k: &str| r.get(k).and_then(Tag::int) == Some(0);
            f.off |= off("minecraft:spawn_mobs") || off("minecraft:spawn_monsters");
        }
        f
    }

    /// Whether it was last saved by a game before 1.18.
    pub fn old(&self) -> bool {
        self.version > 0 && self.version < NEW_LIGHT
    }
}

fn xyz(t: &Tag) -> Option<[i32; 3]> {
    match t.ints()?[..] {
        [x, y, z] => Some([x, y, z]),
        _ => None,
    }
}

/// The rules of one dimension of a world.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rules {
    pub dim: Dim,
    pub old: bool,               // before 1.18: blocks' light up to 7 lets them by
    pub spawn: Option<[i32; 3]>, // the world's spawn, when it is in this dimension
}

impl Rules {
    pub fn of(facts: &Facts, dim_id: &str) -> Rules {
        Rules { dim: Dim::of(dim_id), old: facts.old(), spawn: facts.spawn.as_ref().filter(|(d, _)| d == dim_id).map(|(_, at)| *at) }
    }

    /// The kind of the cell with a monster's feet at world block `at` (0: none): the roles of the blocks under the
    /// feet, at them, at the head and over it; its light (the sky's in the high half); whether its biome has none.
    pub fn spot(&self, [under, feet, head, over]: [Role; 4], light: u8, barren: bool, at: [i32; 3]) -> u16 {
        let hot = self.dim == Dim::Nether; // its monsters are mostly ones fire does not harm
        let floor = match under.floor {
            Floor::Yes => true,
            Floor::Hot => hot,
            Floor::No => false,
        };
        let room = |r: Role| match r.body {
            Body::Free => true,
            Body::Burns => hot,
            Body::Taken => false,
        };
        if !floor || !room(feet) || !room(head) || (self.dim == Dim::End && !room(over)) || barren {
            return 0;
        }
        if let Some(s) = self.spawn {
            let d = [s[0] - at[0], s[1] - at[1], s[2] - at[2]].map(|v| v as f64);
            if d[0] * d[0] + (d[1] + 0.5) * (d[1] + 0.5) + d[2] * d[2] < 576.0 {
                return 0;
            }
        }
        let (sky, block) = (light >> 4, light & 15);
        match self.dim {
            Dim::Nether => ALWAYS,
            Dim::End if block == 0 || (self.old && block <= 7) => ALWAYS,
            Dim::End => 0,
            _ if self.old => match block {
                8.. => 0,
                _ if sky <= 7 => ALWAYS,
                _ => NIGHT,
            },
            _ if block > 0 => 0,
            _ if sky <= 7 => ALWAYS,
            _ => NIGHT,
        }
    }
}

/// The layer's cells of a 3D box: each (x, y, z in the box, code), in the box's order (by z, x, y): found by halving.
#[derive(Clone, Debug, Default)]
pub struct Areas {
    pub cells: Vec<[u16; 4]>,
    pub unlit: usize, // chunks the game has not lit yet: nothing on them
}

impl Areas {
    /// The kind at a cell of the box (0: none).
    pub fn at(&self, [x, y, z]: [i32; 3]) -> u16 {
        let Ok(key) = <[u16; 3]>::try_from([z, x, y].map(|v| u16::try_from(v).unwrap_or(u16::MAX)).as_slice()) else { return 0 };
        self.cells.binary_search_by(|c| [c[2], c[0], c[1]].cmp(&key)).map_or(0, |k| self.cells[k][3] & KIND)
    }

    /// How many cells of each kind (always, at night) are drawn: under the cut's height (in the box), and the deep ones
    /// only when they are.
    pub fn count(&self, cut: Option<i32>, deep: bool) -> [usize; 2] {
        let mut n = [0; 2];
        for c in self.cells.iter().filter(|c| (deep || c[3] & DEEP == 0) && cut.is_none_or(|t| (c[1] as i32) < t)) {
            match c[3] & KIND {
                ALWAYS => n[0] += 1,
                NIGHT => n[1] += 1,
                _ => {}
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file, gzip};

    const WHOLE: Role = Role { floor: Floor::Yes, body: Body::Taken };

    fn boxes(b: &[Span]) -> Role {
        role("mod:thing", "", Form::Boxes(b))
    }

    /// The game's exceptions by name, a mod's block by its look.
    #[test]
    fn roles_of_blocks() {
        fn r(name: &str, state: &str, form: Form) -> Role {
            role(&format!("minecraft:{name}"), state, form)
        }
        assert_eq!(r("stone", "", Form::Whole), WHOLE);
        assert_eq!(r("air", "", Form::Air), Role::AIR);
        for never in ["glass", "lime_stained_glass", "oak_leaves", "ice", "bedrock", "glowstone", "ochre_froglight", "waxed_copper_grate", "oak_trapdoor"] {
            assert_eq!(r(never, "", Form::Whole).floor, Floor::No, "{never}");
        }
        assert_eq!(r("packed_ice", "", Form::Whole).floor, Floor::Yes, "only plain ice is the polar bears'");
        assert_eq!(r("copper_bulb", "lit=true,powered=false", Form::Whole).floor, Floor::No);
        assert_eq!(r("exposed_copper_bulb", "lit=true,powered=false", Form::Whole).floor, Floor::Yes, "12: dim enough");
        assert_eq!(r("respawn_anchor", "charges=4", Form::Whole).floor, Floor::No);
        assert_eq!(r("respawn_anchor", "charges=3", Form::Whole).floor, Floor::Yes);
        assert_eq!(r("magma_block", "", Form::Whole).floor, Floor::Hot);
        assert_eq!(r("barrier", "", Form::Air), Role { floor: Floor::No, body: Body::Taken });
        assert_eq!(r("powder_snow", "", Form::Whole), Role { floor: Floor::No, body: Body::Taken });
        assert_eq!(r("fire", "age=0", Form::Boxes(&[])).body, Body::Burns);
        assert_eq!(r("kelp", "age=3", Form::Water).body, Body::Taken);
        // Slabs: the top one is a floor; any is in the way.
        let (low, high) = ([[0.0, 0.0, 0.0], [1.0, 0.5, 1.0]], [[0.0, 0.5, 0.0], [1.0, 1.0, 1.0]]);
        assert_eq!(boxes(&[low]), Role { floor: Floor::No, body: Body::Taken });
        assert_eq!(boxes(&[high]), WHOLE);
        // Stairs: upside down their top is whole.
        let quarter = [[0.0, 0.5, 0.5], [1.0, 1.0, 1.0]];
        assert_eq!(boxes(&[low, quarter]).floor, Floor::No);
        assert_eq!(boxes(&[high, [[0.0, 0.0, 0.5], [1.0, 0.5, 1.0]]]).floor, Floor::Yes);
        // Snow: one layer is walked through, eight are a floor, the rest neither.
        let snow = |n: f32| [[0.0, 0.0, 0.0], [1.0, n * 2.0 / 16.0, 1.0]];
        assert_eq!(r("snow", "layers=1", Form::Boxes(&[snow(1.0)])), Role::AIR);
        assert_eq!(r("snow", "layers=4", Form::Boxes(&[snow(4.0)])), Role { floor: Floor::No, body: Body::Taken });
        // A fence's post, a ladder against the wall, a torch, a button, a rail, a waterlogged sign.
        assert_eq!(boxes(&[[[0.375, 0.0, 0.375], [0.625, 1.5, 0.625]]]).body, Body::Taken);
        assert_eq!(boxes(&[[[0.0, 0.0, 0.8125], [1.0, 1.0, 1.0]]]), Role::AIR);
        assert_eq!(r("torch", "", Form::Boxes(&[])), Role::AIR);
        assert_eq!(r("stone_button", "face=floor", Form::Boxes(&[])).body, Body::Taken);
        assert_eq!(r("powered_rail", "shape=north_south", Form::Boxes(&[])).body, Body::Taken);
        assert_eq!(r("oak_sign", "waterlogged=true", Form::Boxes(&[])).body, Body::Taken);
        assert_eq!(r("oak_sign", "waterlogged=false", Form::Boxes(&[])), Role::AIR);
        // A mod's liquid: no floor.
        assert_eq!(role("mod:oil", "level=0", Form::Whole), Role { floor: Floor::No, body: Body::Taken });
    }

    fn at(rules: &Rules, light: u8) -> u16 {
        rules.spot([WHOLE, Role::AIR, Role::AIR, Role::AIR], light, false, [100, 64, 100])
    }

    /// The light: since 1.18 none from blocks; the sky's up to 7 by day too, more only at night.
    #[test]
    fn dark_enough() {
        let over = Rules::default();
        assert_eq!([at(&over, 0x00), at(&over, 0x70), at(&over, 0x80), at(&over, 0xF0), at(&over, 0x01), at(&over, 0xF1)], [ALWAYS, ALWAYS, NIGHT, NIGHT, 0, 0]);
        let old = Rules { old: true, ..over };
        assert_eq!([at(&old, 0x07), at(&old, 0x77), at(&old, 0x87), at(&old, 0x08)], [ALWAYS, ALWAYS, NIGHT, 0]);
        let nether = Rules { dim: Dim::Nether, ..over };
        assert_eq!(at(&nether, 0x0F), ALWAYS, "the Nether's monsters mostly do not look at the light");
        let end = Rules { dim: Dim::End, ..over };
        assert_eq!([at(&end, 0xF0), at(&end, 0x01)], [ALWAYS, 0]);
    }

    /// The floor, the room, the biome, the world's spawn.
    #[test]
    fn room_and_floor() {
        let (over, nether, end) = (Rules::default(), Rules { dim: Dim::Nether, ..Default::default() }, Rules { dim: Dim::End, ..Default::default() });
        let spot = |r: &Rules, roles: [Role; 4]| r.spot(roles, 0, false, [0, 64, 500]);
        let (air, hot, fire) = (Role::AIR, Role { floor: Floor::Hot, body: Body::Taken }, Role { floor: Floor::No, body: Body::Burns });
        assert_eq!(spot(&over, [air, air, air, air]), 0, "no floor");
        assert_eq!(spot(&over, [WHOLE, air, WHOLE, air]), 0, "one block high");
        assert_eq!(spot(&over, [hot, air, air, air]), 0);
        assert_eq!(spot(&nether, [hot, air, air, air]), ALWAYS, "magma: zombified piglins");
        assert_eq!([spot(&over, [WHOLE, fire, air, air]), spot(&nether, [WHOLE, fire, air, air])], [0, ALWAYS]);
        assert_eq!([spot(&end, [WHOLE, air, air, WHOLE]), spot(&end, [WHOLE, air, air, air])], [0, ALWAYS], "an enderman is three high");
        assert_eq!(over.spot([WHOLE, air, air, air], 0, true, [0, 64, 500]), 0, "a mushroom field");
        // 24 blocks round the world's spawn, from its middle.
        let near = Rules { spawn: Some([0, 64, 0]), ..over };
        assert_eq!(near.spot([WHOLE, air, air, air], 0, false, [23, 64, 0]), 0);
        assert_eq!(near.spot([WHOLE, air, air, air], 0, false, [24, 64, 0]), ALWAYS);
    }

    /// A world's facts: in 26.x and before; its rules in their file since 26.x.
    #[test]
    fn facts_of_worlds() {
        let dir = std::env::temp_dir().join(format!("modivi-spawn-{}", std::process::id()));
        let world = |name: &str, data: V, rules: Option<V>| {
            let w = dir.join(name);
            std::fs::create_dir_all(w.join("data/minecraft")).unwrap();
            std::fs::write(w.join("level.dat"), gzip(&file(V::C(vec![("Data", data)])))).unwrap();
            if let Some(r) = rules {
                std::fs::write(w.join("data/minecraft/game_rules.dat"), gzip(&file(V::C(vec![("data", r)])))).unwrap();
            }
            Facts::read(&w)
        };
        let new = world(
            "new",
            V::C(vec![("DataVersion", V::I(5023)), ("difficulty_settings", V::C(vec![("difficulty", V::S("peaceful"))])), ("spawn", V::C(vec![("pos", V::Ints(vec![10, 70, -5])), ("dimension", V::S("minecraft:overworld"))]))]),
            Some(V::C(vec![("minecraft:spawn_mobs", V::B(1)), ("minecraft:spawn_monsters", V::B(0))])),
        );
        assert!(new.peaceful && new.off && !new.old() && new.saved.is_some());
        assert_eq!(new.spawn, Some(("minecraft:overworld".into(), [10, 70, -5])));
        assert_eq!(Rules::of(&new, "minecraft:overworld").spawn, Some([10, 70, -5]));
        assert_eq!(Rules::of(&new, "minecraft:the_nether"), Rules { dim: Dim::Nether, old: false, spawn: None });
        let old = world("old", V::C(vec![("DataVersion", V::I(2730)), ("Difficulty", V::B(2)), ("SpawnX", V::I(1)), ("SpawnY", V::I(2)), ("SpawnZ", V::I(3)), ("GameRules", V::C(vec![("doMobSpawning", V::S("true"))]))]), None);
        assert!(old.old() && !old.peaceful && !old.off);
        assert_eq!(old.spawn.map(|s| s.1), Some([1, 2, 3]));
        assert_eq!(Facts::read(&dir.join("none")), Facts::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn areas_found() {
        let a = Areas { cells: vec![[1, 5, 0, ALWAYS], [0, 9, 2, NIGHT | DEEP], [3, 2, 2, NIGHT | WEST]], unlit: 0 };
        assert_eq!([a.at([1, 5, 0]), a.at([0, 9, 2]), a.at([3, 2, 2]), a.at([3, 3, 2]), a.at([-1, 0, 0])], [ALWAYS, NIGHT, NIGHT, 0, 0]);
        assert_eq!([a.count(None, true), a.count(None, false), a.count(Some(5), true)], [[1, 2], [1, 1], [0, 1]]);
    }
}
