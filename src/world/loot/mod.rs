//! What lies in a container the game has not filled yet. A structure's chest, barrel, pot or cart keeps the name of a loot
//! table and the number its loot is drawn from; the game fills it when it is first opened (`RandomizableContainer`,
//! `LootTable.fill`, 26.3). The same files read and the same numbers drawn give the same things in the same slots.

pub mod biome;
pub mod enchant;
pub mod fill;
pub mod hooks;
pub mod packs;
pub mod random;
pub mod sealed;
pub mod table;

use crate::game::model::Profile;
use crate::world::stack::Stack;
use random::{Java, Random};
use sealed::{Kind, Sealed};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use table::{Drawn, Notes, Opening, Tables};

/// What a world's window knows of its packs, read once when first asked for: by chests and traders alike.
pub struct Engine {
    rules: Option<(PathBuf, Profile)>, // the game the world is played in, its folder first
    game: Option<PathBuf>,             // its jar
    mods: Vec<packs::Mod>,
    world: PathBuf,
    home: Option<PathBuf>, // Modivi's folder of the game: what mods' code says is kept there
    made: OnceLock<Option<(Arc<packs::Packs>, Arc<Tables>)>>,
    hooks: OnceLock<hooks::Hooks>,
    seed: OnceLock<Option<i64>>, // the world's: how the game blurs where biomes meet
    game_open: AtomicBool,       // its mods' code is then read by one thread (`hooks`)
}

/// How a container is filled.
pub enum Lay<'a> {
    /// In its slots, as `LootTable.fill`: so many, these holding something already.
    Slots(usize, &'a [i32]),
    /// Only the first thing given: a block brushed (`BrushableBlockEntity.unpackLootTable`).
    First,
    /// A mod's, of slots not known: what is given, not where.
    All,
}

/// Why what a container holds is not told.
#[derive(Clone, Debug, PartialEq)]
pub enum Untold {
    Version, // the game's rules are not known here
    Seed,    // it has no number of its own: the game draws from the world's
}

impl Engine {
    pub fn new(rules: Option<(PathBuf, Profile)>, mods: Vec<packs::Mod>, world: PathBuf, home: Option<PathBuf>) -> Engine {
        let game = rules.as_ref().map(|(root, p)| p.game_jar(root));
        Engine { rules, game, mods, world, home, made: OnceLock::new(), hooks: OnceLock::new(), seed: OnceLock::new(), game_open: AtomicBool::new(false) }
    }

    /// The game opened or closed (`App::play`), told by the world's window.
    pub fn game(&self, open: bool) {
        self.game_open.store(open, Ordering::Relaxed);
    }

    /// The game's version, as its profile names it: told where its rules are not known.
    pub fn version(&self) -> &str {
        self.rules.as_ref().map_or("", |(_, p)| &p.mc)
    }

    fn made(&self) -> Option<&(Arc<packs::Packs>, Arc<Tables>)> {
        let make = || {
            let format = self.rules.as_ref().and_then(|(root, p)| crate::game::scan::game_info(root, p).1);
            let packs = Arc::new(packs::Packs::new(self.game.as_deref()?, format, &self.mods, &self.world)?);
            packs.game_has("trade_set").then(|| (packs.clone(), Arc::new(Tables::new(Box::new(packs)))))
        };
        self.made.get_or_init(make).as_ref()
    }

    /// The tables of the world's packs. None: no game, or one whose rules are not known here (before 26.1, trades are not
    /// in files).
    pub fn tables(&self) -> Option<Arc<Tables>> {
        self.made().map(|m| m.1.clone())
    }

    /// The mods that change loot by their code.
    pub fn hooks(&self) -> &hooks::Hooks {
        let open = self.game_open.load(Ordering::Relaxed);
        self.hooks.get_or_init(|| hooks::Hooks::new(self.game.as_deref(), &self.mods, self.made().map(|m| &*m.0), self.home.as_deref(), open))
    }

    /// What a container of the world will hold when the game fills it; `taken`: its slots that hold something already;
    /// `biome`: the biome of a block of its dimension, as the game takes it (`biome::Biomes`).
    pub fn open(&self, s: &Sealed, taken: &[i32], dimension: &str, biome: &dyn Fn([i32; 3]) -> Option<String>) -> Result<Drawn, Untold> {
        let tool = (s.kind == Kind::Brushed).then_some("minecraft:brush");
        let at = Opening { at: s.at, dimension, biome, opener: s.kind != Kind::Pot, tool, trade: false };
        let lay = match s.kind {
            Kind::Slots(n) => Lay::Slots(usize::from(n), taken),
            Kind::Pot => Lay::Slots(1, taken),
            Kind::Brushed => Lay::First,
            Kind::Mod => Lay::All,
        };
        self.fill(&s.table, s.seed, lay, &at)
    }

    /// The biomes of a dimension's folder, as the game takes them where loot is drawn.
    /// What the game will put in each of these containers of a dimension (`dim`: its folder, `id`: the game's id of it),
    /// and what may make the game's differ, the same notes shared (none: nothing); where it is not known, nothing.
    pub fn draw_all(&self, all: &[Sealed], dim: &Path, id: &str) -> Vec<(Vec<Stack>, Option<Arc<Notes>>)> {
        let biomes = std::cell::OnceCell::new();
        let biome = |at: [i32; 3]| biomes.get_or_init(|| self.biomes(dim)).at(at);
        let mut kept: Vec<Arc<Notes>> = Vec::new();
        let mut shared = |n: Notes| match kept.iter().find(|k| ***k == n) {
            Some(k) => k.clone(),
            None => {
                kept.push(Arc::new(n));
                kept[kept.len() - 1].clone()
            }
        };
        let quiet = |n: &Notes| Notes { tables: n.tables.clone(), ..Default::default() } == *n;
        let mut one = |s: &Sealed| match self.open(s, &[], id, &biome) {
            Ok(d) if quiet(&d.notes) => (d.items, None),
            Ok(d) => (d.items, Some(shared(d.notes))),
            Err(_) => (Vec::new(), None),
        };
        let mut out = Vec::with_capacity(all.len());
        for s in all {
            out.push(one(s));
        }
        out
    }

    pub fn biomes(&self, dim: &Path) -> biome::Biomes {
        biome::Biomes::new(dim, *self.seed.get_or_init(|| crate::world::foresee::seed(&self.world)))
    }

    /// The things table `id` may give, where what it gives is not known; none where its rules are not.
    pub fn could(&self, id: &str) -> Vec<String> {
        self.tables().map(|t| t.could(id)).unwrap_or_default()
    }

    /// What table `id` puts in a container when it is first opened, with the number it keeps (`LootTableSeed`).
    pub fn fill(&self, id: &str, seed: i64, lay: Lay, at: &Opening) -> Result<Drawn, Untold> {
        let tables = self.tables().ok_or(Untold::Version)?;
        if seed == 0 {
            return Err(Untold::Seed);
        }
        let mut d = match lay {
            Lay::Slots(size, taken) => filled_from(&tables, id, &mut Java::new(seed), size, taken, at),
            Lay::First => {
                let mut d = tables.draw(id, &mut Java::new(seed), at);
                d.items.truncate(1);
                d
            }
            Lay::All => tables.draw(id, &mut Java::new(seed), at),
        };
        let hooks = self.hooks();
        for t in &d.notes.tables {
            d.notes.code.extend(hooks.of(t).0.into_iter().flatten().cloned());
        }
        d.notes.code_any = hooks.of(id).1.clone();
        Ok(d)
    }
}

/// What table `id` puts in a container when it is first opened, slot by slot as the game lays it, drawn from `r`: the
/// table, then the slots (`size` of them; `taken`, those that hold something already).
fn filled_from(tables: &Tables, id: &str, r: &mut dyn Random, size: usize, taken: &[i32], at: &Opening) -> Drawn {
    let mut d = tables.draw(id, r, at);
    let (laid, lost) = fill::lay(std::mem::take(&mut d.items), size, taken, r);
    d.items = laid;
    d.notes.lost = lost;
    d
}

#[cfg(test)]
mod tests {
    use super::table::tests::Pack;
    use super::table::Notes;
    use super::*;

    /// Made up for the test, nothing of the game's: enchantments and tables of the namespace `test`.
    const FILES: [(&str, &str); 13] = [
        ("test/enchantment/able", r#"
            {"description":"able","supported_items":["minecraft:golden_sword"],"weight":3,"max_level":2,
             "min_cost":{"base":1,"per_level_above_first":10},"max_cost":{"base":30,"per_level_above_first":10},
             "anvil_cost":1,"slots":["mainhand"]}"#),
        ("test/enchantment/barbed", r##"
            {"description":"barbed","supported_items":"#test:blades","weight":5,"max_level":3,
             "min_cost":{"base":5,"per_level_above_first":8},"max_cost":{"base":25,"per_level_above_first":8},
             "anvil_cost":1,"slots":["mainhand"],"exclusive_set":"#test:edges"}"##),
        ("test/enchantment/keen", r##"
            {"description":"keen","supported_items":"#test:blades","weight":10,"max_level":5,
             "min_cost":{"base":1,"per_level_above_first":11},"max_cost":{"base":21,"per_level_above_first":11},
             "anvil_cost":1,"slots":["mainhand"],"primary_items":["minecraft:iron_sword"],
             "exclusive_set":"#test:edges"}"##),
        ("test/enchantment/light", r#"
            {"description":"light","supported_items":"minecraft:iron_boots","weight":2,"max_level":4,
             "min_cost":{"base":5,"per_level_above_first":6},"max_cost":{"base":11,"per_level_above_first":6},
             "anvil_cost":1,"slots":["mainhand"]}"#),
        ("test/enchantment/mending", r##"
            {"description":"mending","supported_items":"#test:blades","weight":2,"max_level":1,
             "min_cost":{"base":25,"per_level_above_first":25},"max_cost":{"base":75,"per_level_above_first":25},
             "anvil_cost":1,"slots":["mainhand"]}"##),
        ("test/enchantment/sturdy", r#"
            {"description":"sturdy",
             "supported_items":["minecraft:iron_sword","minecraft:golden_sword","minecraft:iron_boots"],"weight":5,
             "max_level":3,"min_cost":{"base":5,"per_level_above_first":8},
             "max_cost":{"base":55,"per_level_above_first":8},"anvil_cost":1,"slots":["mainhand"]}"#),
        ("test/loot_table/conditions", r#"
            {"type":"minecraft:chest",
             "pools":[{"rolls":8,"entries":[{"type":"minecraft:item","name":"minecraft:stick",
                 "condition":{"type":"minecraft:any_of","terms":[{"type":"minecraft:random_chance","chance":0.2},
                   {"type":"minecraft:random_chance","chance":{"type":"minecraft:uniform","min":0.1,"max":0.5}}]}},
                {"type":"minecraft:item","name":"minecraft:bone",
                 "condition":{"type":"minecraft:all_of","terms":[{"type":"minecraft:survives_explosion"},
                   {"type":"minecraft:inverted","term":{"type":"minecraft:killed_by_player"}},
                   {"type":"minecraft:table_bonus","enchantment":"test:keen","chances":[0.4,0.8]}]}},
                {"type":"minecraft:item","name":"minecraft:feather",
                 "condition":{"type":"minecraft:random_chance_with_enchanted_bonus","unenchanted_chance":0.35,
                  "enchanted_chance":0.9,"enchantment":"test:keen"}},
                {"type":"minecraft:item","name":"minecraft:string","condition":{"type":"minecraft:inverted",
                  "term":{"type":"minecraft:entity_properties","entity":"this","predicate":{}}}},
                {"type":"minecraft:item","name":"minecraft:flint",
                 "condition":{"type":"minecraft:match_tool","predicate":{"items":"minecraft:shears"}}},
                {"type":"minecraft:item","name":"minecraft:clay_ball",
                 "condition":{"type":"minecraft:int_value_check","value":{"type":"minecraft:uniform","min":1,"max":10},
                  "test":{"min":{"type":"minecraft:uniform","min":3,"max":5},
                   "max":{"type":"minecraft:uniform","min":6,"max":8}}}},
                {"type":"minecraft:item","name":"minecraft:slime_ball",
                 "condition":{"type":"minecraft:float_value_check","value":{"type":"minecraft:uniform","min":0.0,"max":1.0},
                  "test":{"max":0.25}}},
                {"type":"minecraft:item","name":"minecraft:egg",
                 "condition":{"type":"minecraft:int_value_check","value":{"type":"minecraft:uniform","min":1,"max":3},
                  "test":{"type":"minecraft:uniform","min":1,"max":3}}},
                {"type":"minecraft:item","name":"minecraft:snowball",
                 "condition":{"type":"minecraft:int_value_check","value":{"type":"minecraft:uniform","min":1,"max":3},"test":{}}},
                {"type":"minecraft:item","name":"minecraft:sugar",
                 "condition":{"type":"minecraft:inverted","term":{"type":"minecraft:damage_source_properties","predicate":{}}}}]}]}"#),
        ("test/loot_table/crowd", r#"
            {"type":"minecraft:chest",
             "pools":[{"rolls":20,"entries":[{"type":"minecraft:item","name":"minecraft:cobblestone",
                 "modifier":{"type":"minecraft:set_count","count":{"type":"minecraft:uniform","min":1,"max":130}}},
                {"type":"minecraft:item","name":"minecraft:diamond_sword",
                 "modifier":{"type":"minecraft:set_count","count":2}},
                {"type":"minecraft:item","name":"minecraft:ender_pearl",
                 "modifier":{"type":"minecraft:set_count","count":{"type":"minecraft:uniform","min":1,"max":40}}},
                {"type":"minecraft:item","name":"minecraft:torch"}]}]}"#),
        ("test/loot_table/dyes", r#"
            {"type":"minecraft:chest","pools":[{"rolls":5,"entries":[
              {"type":"minecraft:item","name":"minecraft:leather_chestplate","modifier":[
                {"type":"minecraft:set_random_dyes","number_of_dyes":{"type":"minecraft:add","inputs":[1,{"type":"minecraft:binomial","n":2,"p":0.75}]}},
                {"type":"minecraft:filtered","item_filter":{"predicates":{"minecraft:dyed_color":{}}},"on_fail":{"type":"minecraft:discard"}}]},
              {"type":"minecraft:item","name":"minecraft:stick","modifier":[{"type":"minecraft:set_count","count":5},
                {"type":"minecraft:set_random_dyes","number_of_dyes":2}]},
              {"type":"minecraft:item","name":"minecraft:leather_boots","modifier":[
                {"type":"minecraft:set_random_dyes","number_of_dyes":{"type":"minecraft:uniform","min":0,"max":3}},
                {"type":"minecraft:filtered","item_filter":{"predicates":{"minecraft:dyed_color":{}}},"on_fail":{"type":"minecraft:discard"}}]},
              {"type":"minecraft:item","name":"minecraft:leather_helmet","modifier":[
                {"type":"minecraft:filtered","item_filter":{"predicates":{"minecraft:dyed_color":{}}},"on_fail":{"type":"minecraft:discard"}}]},
              {"type":"minecraft:item","name":"minecraft:leather_leggings","modifier":[{"type":"minecraft:set_random_dyes","number_of_dyes":1},
                {"type":"minecraft:set_random_dyes","number_of_dyes":{"type":"minecraft:uniform","min":1,"max":8}}]}]}]}"#),
        ("test/loot_table/filters", r##"
            {"type":"minecraft:chest","pools":[{"rolls":5,"entries":[{"type":"minecraft:item","name":"minecraft:map",
                 "modifier":{"type":"minecraft:filtered","item_filter":{"predicates":{"minecraft:map_id":{}}},
                  "on_fail":{"type":"minecraft:discard"}}},
                {"type":"minecraft:item","name":"minecraft:coal",
                 "modifier":[{"type":"minecraft:set_count","count":{"type":"minecraft:uniform","min":1,"max":10}},
                  {"type":"minecraft:filtered","item_filter":{"items":"minecraft:coal","count":{"min":5}},
                   "on_pass":{"type":"minecraft:set_count","count":1,"add":true},
                   "on_fail":{"type":"minecraft:set_item","item":"minecraft:charcoal"}}]},
                {"type":"minecraft:item","name":"minecraft:gold_ingot",
                 "modifier":{"type":"minecraft:filtered","item_filter":{"items":"#test:shiny"},
                  "on_pass":{"type":"minecraft:discard","condition":{"type":"minecraft:random_chance","chance":0.5}}}},
                {"type":"minecraft:item","name":"minecraft:stone","modifier":{"type":"minecraft:sequence",
                  "functions":[{"type":"minecraft:set_count","count":{"type":"minecraft:uniform","min":30,"max":200}},
                   {"type":"minecraft:set_name","name":"Rock"}]}}]}]}"##),
        ("test/loot_table/functions", r##"
            {"type":"minecraft:chest",
             "pools":[{"rolls":6,"entries":[{"type":"minecraft:item","name":"minecraft:arrow",
                 "modifier":[{"type":"minecraft:set_count","count":{"type":"minecraft:binomial","n":10,"p":0.4}},
                  {"type":"minecraft:set_count","count":{"type":"minecraft:uniform","min":1,"max":20},"add":true},
                  {"type":"minecraft:limit_count",
                   "limit":{"min":4,"max":{"type":"minecraft:uniform","min":8,"max":16}}}]},
                {"type":"minecraft:item","name":"minecraft:iron_sword",
                 "modifier":[{"type":"minecraft:set_damage","damage":{"type":"minecraft:uniform","min":0.1,"max":0.9}},
                  {"type":"minecraft:set_damage","damage":-0.2,"add":true,
                   "condition":{"type":"minecraft:random_chance","chance":0.5}},
                  {"type":"minecraft:enchant_randomly","options":["test:keen","test:light","test:barbed"]}]},
                {"type":"minecraft:item","name":"minecraft:golden_sword",
                 "modifier":{"type":"minecraft:enchant_randomly","options":"#test:all","only_compatible":false}},
                {"type":"minecraft:item","name":"minecraft:book",
                 "modifier":{"type":"minecraft:enchant_with_levels","levels":{"type":"minecraft:uniform","min":5,"max":40},
                  "options":"#test:all"}},
                {"type":"minecraft:item","name":"minecraft:iron_sword",
                 "modifier":{"type":"minecraft:enchant_with_levels","levels":30,"options":"#test:all"}},
                {"type":"minecraft:item","name":"minecraft:golden_sword",
                 "modifier":{"type":"minecraft:enchant_with_levels","levels":{"type":"minecraft:uniform","min":10,"max":30},
                  "options":"#test:all"}},
                {"type":"minecraft:item","name":"minecraft:book",
                 "modifier":[{"type":"minecraft:set_count","count":3},{"type":"minecraft:set_enchantments",
                   "enchantments":{"test:sturdy":{"type":"minecraft:uniform","min":1,"max":3}}},
                  {"type":"minecraft:set_enchantments","enchantments":{"test:sturdy":2},"add":true}]},
                {"type":"minecraft:item","name":"minecraft:potion","modifier":{"type":"minecraft:set_random_potion",
                  "options":["minecraft:swiftness","minecraft:healing","minecraft:poison"]}},
                {"type":"minecraft:item","name":"minecraft:suspicious_stew",
                 "modifier":{"type":"minecraft:set_stew_effect",
                  "effects":[{"type":"minecraft:night_vision","duration":{"type":"minecraft:uniform","min":3,"max":7}},
                   {"type":"minecraft:blindness","duration":5}]}},
                {"type":"minecraft:item","name":"minecraft:goat_horn",
                 "modifier":{"type":"minecraft:set_instrument","options":"#test:horns"}},
                {"type":"minecraft:item","name":"minecraft:ominous_bottle",
                 "modifier":{"type":"minecraft:set_ominous_bottle_amplifier",
                  "amplifier":{"type":"minecraft:uniform","min":0,"max":4}}},
                {"type":"minecraft:item","name":"minecraft:leather_helmet",
                 "modifier":{"type":"minecraft:set_random_dyes","number_of_dyes":{"type":"minecraft:uniform","min":0,"max":3}}}]}]}"##),
        ("test/loot_table/nested", r#"
            {"type":"minecraft:chest","modifier":{"type":"minecraft:set_count","count":2,"add":true,
              "condition":{"type":"minecraft:random_chance","chance":0.5}},
             "pools":[{"rolls":2,
               "modifier":{"type":"minecraft:set_count","count":{"type":"minecraft:uniform","min":1,"max":3},"add":true},
               "entries":[{"type":"minecraft:loot_table","weight":3,
                 "value":{"type":"minecraft:chest","modifier":{"type":"minecraft:set_count","count":5,"add":true},
                  "pools":[{"rolls":{"type":"minecraft:uniform","min":1,"max":2},
                    "entries":[{"type":"minecraft:item","name":"minecraft:redstone",
                      "modifier":{"type":"minecraft:set_count","count":10}},
                     {"type":"minecraft:item","name":"minecraft:lapis_lazuli"}]}]},
                 "modifier":{"type":"minecraft:limit_count","limit":{"max":12}}},
                {"type":"minecraft:loot_table",
                 "value":[{"type":"minecraft:chest","modifier":{"type":"minecraft:set_count","count":5,"add":true},
                   "pools":[{"rolls":{"type":"minecraft:uniform","min":1,"max":2},
                     "entries":[{"type":"minecraft:item","name":"minecraft:redstone",
                       "modifier":{"type":"minecraft:set_count","count":10}},
                      {"type":"minecraft:item","name":"minecraft:lapis_lazuli"}]}]},
                  {"type":"minecraft:chest",
                   "pools":[{"rolls":1,"entries":[{"type":"minecraft:item","name":"minecraft:glowstone_dust"}]}]}]},
                {"type":"minecraft:item","name":"minecraft:quartz",
                 "modifier":{"type":"minecraft:set_count","count":7}}]}]}"#),
        ("test/loot_table/pools", r##"
            {"type":"minecraft:chest","pools":[{"rolls":{"type":"minecraft:uniform","min":2,"max":5},
               "bonus_rolls":{"type":"minecraft:uniform","min":1.0,"max":3.0},
               "entries":[{"type":"minecraft:item","name":"minecraft:stick","weight":3},
                {"type":"minecraft:item","name":"minecraft:bone","weight":1,"quality":5},
                {"type":"minecraft:empty","weight":2},{"type":"minecraft:item","name":"minecraft:coal","weight":0},
                {"type":"minecraft:dynamic","name":"minecraft:contents","weight":2}]},
              {"rolls":1,"condition":{"type":"minecraft:random_chance","chance":0.5},
               "entries":[{"type":"minecraft:alternatives","children":[{"type":"minecraft:item","name":"minecraft:diamond",
                   "condition":{"type":"minecraft:random_chance","chance":0.3}},
                  {"type":"minecraft:item","name":"minecraft:emerald"}]}]},
              {"rolls":{"type":"minecraft:binomial","n":4,"p":0.5},
               "entries":[{"type":"minecraft:tag","items":"#test:shiny","expand":true,"weight":2},
                {"type":"minecraft:tag","items":"#test:shiny","expand":false}]},
              {"rolls":{"type":"minecraft:uniform","min":3,"max":1},
               "entries":[{"type":"minecraft:group","children":[{"type":"minecraft:item","name":"minecraft:apple"},
                  {"type":"minecraft:sequence","children":[{"type":"minecraft:item","name":"minecraft:bread",
                     "condition":{"type":"minecraft:random_chance","chance":0.6}},
                    {"type":"minecraft:item","name":"minecraft:carrot"}]}]}]},
              {"rolls":{"type":"minecraft:binomial","n":{"type":"minecraft:uniform","min":1,"max":3},
                "p":{"type":"minecraft:uniform","min":0.2,"max":0.9}},
               "entries":[{"type":"minecraft:alternatives","children":[]},{"type":"minecraft:sequence","children":[]},
                {"type":"minecraft:item","name":"minecraft:melon_slice","weight":4}]}]}"##),
    ];

    /// Its tags, as the game puts them together: in order, each once.
    const TAGS: [(&str, &[&str]); 7] = [
        ("enchantment/test:all", &["test:keen", "test:barbed", "test:sturdy", "test:light", "test:mending", "test:able"]),
        ("enchantment/test:edges", &["test:keen", "test:barbed"]),
        ("enchantment/test:more", &["test:light", "test:mending", "test:sturdy"]),
        ("instrument/test:horns", &["minecraft:ponder_goat_horn", "minecraft:sing_goat_horn", "minecraft:seek_goat_horn"]),
        ("item/test:blades", &["minecraft:iron_sword", "minecraft:golden_sword", "minecraft:diamond_sword"]),
        ("item/test:more_shiny", &["minecraft:copper_ingot", "minecraft:gold_ingot"]),
        ("item/test:shiny", &["minecraft:gold_ingot", "minecraft:iron_ingot", "minecraft:copper_ingot"]),
    ];

    /// What the game's own `LootTable.fill` (jar 26.3, with the files above) laid in a chest of 27 slots opened by
    /// nobody, from the seeds `n * 0x9E3779B97F4A7C15`, n from 1: slot, thing and count, enchantments, wear, colour, potion;
    /// then the stacks that found no room, and the number drawn next.
    const FILLED: [(&str, [&str; 3]); 7] = [
        ("dyes", [
            "4=leather_chestplatex1~0#d79894 11=leather_chestplatex1~0#623bb1 8=leather_leggingsx1~0#a2a69f \
             9=leather_leggingsx1~0#deab63 lost=0 next=828",
            "25=leather_chestplatex1~0#c0908f 20=stickx1#759393 23=stickx1#be6a27 12=stickx1#743570 lost=0 next=144",
            "4=leather_chestplatex1~0#99e0b1 6=stickx1#d0e232 16=leather_chestplatex1~0#775caa 3=leather_chestplatex1~0#8a5566 \
             19=leather_leggingsx1~0#b6b670 lost=0 next=254",
        ]),
        ("pools", [
            "24=iron_ingotx1 9=applex1 20=gold_ingotx1 0=applex1 10=emeraldx1 18=copper_ingotx1 3=applex1 \
             16=copper_ingotx1 lost=0 next=965",
            "20=emeraldx1 11=stickx1 25=copper_ingotx1 5=applex1 15=applex1 6=iron_ingotx1 7=stickx1 8=applex1 \
             lost=0 next=314",
            "16=stickx1 0=carrotx1 13=melon_slicex1 22=stickx1 4=stickx1 9=breadx1 21=gold_ingotx1 15=stickx1 \
             18=carrotx1 17=stickx1 20=melon_slicex1 lost=0 next=964",
        ]),
        ("conditions", [
            "26=clay_ballx1 3=bonex1 21=sugarx1 19=snowballx1 12=stringx1 9=snowballx1 16=snowballx1 23=snowballx1 \
             lost=0 next=906",
            "4=stringx1 22=sugarx1 6=stickx1 14=sugarx1 21=snowballx1 11=stringx1 7=clay_ballx1 13=eggx1 lost=0 \
             next=617",
            "5=bonex1 19=stickx1 3=stickx1 1=clay_ballx1 2=sugarx1 6=sugarx1 23=sugarx1 18=stringx1 lost=0 next=881",
        ]),
        ("functions", [
            "8=iron_swordx1+test:keen/4+test:mending/1+test:sturdy/3~0 23=golden_swordx1+test:light/1~0 \
             25=ominous_bottlex1 2=leather_helmetx1~0 21=golden_swordx1+test:able/2~0 \
             7=golden_swordx1+test:able/2+test:barbed/3~0 lost=0 next=310",
            "25=enchanted_bookx1+test:sturdy/5 22=enchanted_bookx1+test:sturdy/5 12=arrowx5 \
             7=golden_swordx1+test:mending/1~0 13=arrowx1 10=goat_hornx1 1=arrowx10 9=suspicious_stewx1 4=arrowx1 \
             21=arrowx6 14=arrowx1 15=enchanted_bookx1+test:sturdy/5 24=arrowx1 17=arrowx2 lost=0 next=39",
            "23=enchanted_bookx1+test:sturdy/5 21=leather_helmetx1~0#c74ebd 17=enchanted_bookx1+test:sturdy/5 \
             20=iron_swordx1+test:barbed/3+test:sturdy/3~0 7=iron_swordx1+test:barbed/3~0 \
             8=enchanted_bookx1+test:keen/1 22=iron_swordx1+test:keen/3~250 5=enchanted_bookx1+test:sturdy/5 lost=0 \
             next=510",
        ]),
        ("filters", [
            "6=stonex23 19=stonex7 17=stonex1 16=stonex19 21=stonex19 5=stonex26 22=stonex19 14=stonex22 23=stonex1 \
             18=stonex32 15=stonex8 9=stonex45 12=gold_ingotx1 2=stonex29 0=stonex23 3=stonex4 11=stonex28 \
             20=stonex14 10=stonex16 8=stonex32 25=stonex19 7=stonex13 1=stonex10 4=stonex64 13=stonex57 24=stonex7 \
             26=stonex4 lost=0 next=939",
            "12=coalx1 3=coalx2 11=coalx1 9=coalx1 24=coalx1 lost=0 next=144",
            "9=stonex1 10=coalx8 8=stonex44 26=stonex1 23=coalx2 13=stonex1 19=stonex1 4=coalx1 7=stonex38 \
             24=stonex14 25=stonex1 21=stonex4 12=stonex10 11=stonex1 15=stonex1 18=coalx1 14=stonex1 17=stonex1 \
             16=coalx1 1=coalx4 3=stonex25 lost=0 next=630",
        ]),
        ("nested", [
            "25=lapis_lazulix1 3=redstonex1 11=redstonex1 2=redstonex13 5=lapis_lazulix1 13=lapis_lazulix1 \
             21=redstonex2 19=lapis_lazulix1 23=redstonex1 9=lapis_lazulix1 8=lapis_lazulix2 24=redstonex2 \
             12=redstonex2 17=redstonex7 20=lapis_lazulix1 0=redstonex3 lost=0 next=3",
            "12=quartzx1 22=quartzx1 6=quartzx5 1=redstonex2 18=redstonex1 15=redstonex9 7=redstonex1 13=quartzx1 \
             25=redstonex8 11=redstonex2 4=redstonex3 8=quartzx1 5=redstonex1 14=quartzx1 9=redstonex1 10=redstonex5 \
             lost=0 next=845",
            "18=redstonex11 20=quartzx1 13=quartzx2 26=quartzx3 9=quartzx2 15=redstonex3 2=redstonex2 lost=0 next=71",
        ]),
        ("crowd", [
            "20=torchx1 13=torchx1 19=torchx1 25=ender_pearlx16 3=ender_pearlx8 17=ender_pearlx9 \
             12=diamond_swordx1~0 14=torchx1 6=ender_pearlx13 23=cobblestonex21 11=cobblestonex64 15=ender_pearlx16 \
             8=cobblestonex38 2=ender_pearlx16 26=diamond_swordx1~0 0=torchx1 7=ender_pearlx12 16=cobblestonex64 \
             18=ender_pearlx10 4=diamond_swordx1~0 24=ender_pearlx16 21=torchx1 9=ender_pearlx7 5=cobblestonex44 \
             1=ender_pearlx15 10=cobblestonex5 22=cobblestonex5 lost=1 next=346",
            "23=cobblestonex64 4=torchx1 10=ender_pearlx4 16=diamond_swordx1~0 18=ender_pearlx2 17=cobblestonex24 \
             11=torchx1 2=diamond_swordx1~0 21=ender_pearlx16 13=cobblestonex20 3=cobblestonex15 1=torchx1 \
             14=diamond_swordx1~0 5=diamond_swordx1~0 25=ender_pearlx16 24=torchx1 19=ender_pearlx6 6=ender_pearlx8 \
             0=ender_pearlx16 7=ender_pearlx6 20=cobblestonex60 22=ender_pearlx15 15=ender_pearlx9 8=cobblestonex17 \
             9=torchx1 12=ender_pearlx16 26=cobblestonex3 lost=0 next=389",
            "13=torchx1 19=cobblestonex44 20=diamond_swordx1~0 18=ender_pearlx12 10=ender_pearlx16 \
             21=diamond_swordx1~0 26=diamond_swordx1~0 17=torchx1 9=diamond_swordx1~0 4=ender_pearlx2 \
             5=diamond_swordx1~0 22=diamond_swordx1~0 0=diamond_swordx1~0 24=diamond_swordx1~0 11=torchx1 1=torchx1 \
             2=ender_pearlx7 6=diamond_swordx1~0 8=diamond_swordx1~0 12=cobblestonex57 25=cobblestonex56 \
             7=cobblestonex61 3=cobblestonex61 23=cobblestonex64 16=cobblestonex60 15=ender_pearlx16 \
             14=diamond_swordx1~0 lost=5 next=168",
        ]),
    ];

    fn nowhere(_: [i32; 3]) -> Option<String> {
        None
    }

    /// A fill as the check tells it, ids without `minecraft:`; enchantments in the order of their full ids.
    fn told(d: &Drawn) -> Vec<String> {
        let short = |id: &str| id.trim_start_matches("minecraft:").to_string();
        let mut all = Vec::new();
        for s in &d.items {
            let mut b = format!("{}={}x{}", s.slot, short(&s.id), s.n);
            let mut e = s.enchants.clone();
            e.sort();
            for (id, level) in e {
                b += &format!("+{}/{level}", short(&id));
            }
            if s.durability.is_some() {
                b += &format!("~{}", s.damage);
            }
            if let Some(c) = s.dye {
                b += &format!("#{c:06x}");
            }
            if let Some(p) = &s.potion {
                b += &format!("!{}", short(p));
            }
            all.push(b);
        }
        all
    }

    /// Filled as the game fills them: the same things in the same slots, from as many numbers drawn. Nothing here may
    /// differ in the game but for luck, which the weights and rolls of `pools` ask for.
    #[test]
    fn as_the_game_fills() {
        let mut pack = Pack::default();
        for (k, v) in FILES {
            pack.files.insert(k.to_string(), v.to_string());
        }
        for (k, v) in TAGS {
            pack.tags.insert(k.to_string(), v.iter().map(|s| s.to_string()).collect());
        }
        let tables = Tables::new(Box::new(pack));
        let at = Opening { at: [10, 64, -20], dimension: "minecraft:overworld", biome: &nowhere, opener: false, tool: None, trade: false };
        for (name, want) in FILLED {
            let id = format!("test:{name}");
            for (n, want) in (1i64..).zip(want) {
                let seed = n.wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64);
                let mut r = Java::new(seed);
                let d = filled_from(&tables, &id, &mut r, 27, &[], &at);
                let mut got = told(&d);
                got.push(format!("lost={}", d.notes.lost));
                got.push(format!("next={}", r.int(1000)));
                assert_eq!(got.join(" "), want, "{name}, seed {n}");
                assert_eq!(Notes { lost: 0, tables: Default::default(), ..d.notes.clone() }, Notes { luck: name == "pools", ..Notes::default() }, "{name}");
            }
        }
    }

    /// A world's container: none without its own number, nor for a game whose rules are not known; a brushed block gets the
    /// first thing; a mod whose code names the table may add to it.
    #[test]
    fn a_worlds_container() {
        let dir = crate::testkit::temp("loot-engine");
        let game = dir.join("game.jar");
        let table = r#"{"type":"minecraft:chest","pools":[{"rolls":3,"entries":[{"type":"minecraft:item","name":"minecraft:stick"},{"type":"minecraft:item","name":"minecraft:bone"}]}]}"#;
        crate::testkit::zip(&game, &[("data/minecraft/loot_table/chests/a.json", table), ("data/minecraft/trade_set/x/level_1.json", "{}")]);
        let fabric = "net/fabricmc/fabric/api/loot/v3/LootTableEvents";
        let mut class = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65, 0, 3];
        for t in [fabric, "chests/a"] {
            class.push(1);
            class.extend((t.len() as u16).to_be_bytes());
            class.extend(t.as_bytes());
        }
        let m = dir.join("m.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&m).unwrap());
        z.start_file("m/A.class", zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut z, &class).unwrap();
        z.finish().unwrap();
        let world = dir.join("world");
        let rules = |mc: &str| Some((dir.clone(), Profile { mc: mc.into(), jar: Some(game.clone()), ..Default::default() }));
        let e = Engine::new(rules("26.3"), vec![packs::Mod { id: "m".into(), path: m }], world.clone(), Some(dir.join("home")));
        let at = Opening { at: [0, 64, 0], dimension: "minecraft:overworld", biome: &nowhere, opener: true, tool: None, trade: false };
        let sealed = |seed: i64, kind: Kind| Sealed { table: "minecraft:chests/a".into(), seed, at: [0, 64, 0], kind };
        let open = |s: Sealed| e.open(&s, &[0, 1], "minecraft:overworld", &nowhere);
        let d = open(sealed(7, Kind::Slots(27))).unwrap();
        assert_eq!(d, e.fill("minecraft:chests/a", 7, Lay::Slots(27, &[0, 1]), &at).unwrap());
        assert_eq!((d.items.len(), d.notes.code.iter().map(String::as_str).collect::<Vec<_>>()), (3, vec!["m"]));
        assert!(d.items.iter().all(|s| s.slot > 1), "slots taken stay as they are");
        assert_eq!(open(sealed(7, Kind::Brushed)).unwrap().items.len(), 1);
        let pot = open(sealed(7, Kind::Pot)).unwrap();
        assert_eq!((pot.items.len(), pot.notes.lost), (0, 3), "its one slot holds something already");
        let pot = e.open(&sealed(7, Kind::Pot), &[], "minecraft:overworld", &nowhere).unwrap();
        assert_eq!((pot.items.len(), pot.items[0].slot, pot.notes.lost), (1, 0, 2));
        assert_eq!(open(sealed(7, Kind::Mod)).unwrap().items.len(), 3);
        assert_eq!(open(sealed(0, Kind::Slots(27))), Err(Untold::Seed));
        assert_eq!(e.could("minecraft:chests/a"), ["minecraft:stick", "minecraft:bone"], "what may be in it, then");
        // Many at once, for finding: the same notes shared; none drawn where it is not known.
        let many = e.draw_all(&[sealed(7, Kind::Slots(27)), sealed(8, Kind::Slots(27)), sealed(0, Kind::Slots(27))], &world, "minecraft:overworld");
        assert_eq!(many.iter().map(|m| m.0.len()).collect::<Vec<_>>(), [3, 3, 0]);
        assert_eq!(many[0].0, e.open(&sealed(7, Kind::Slots(27)), &[], "minecraft:overworld", &nowhere).unwrap().items);
        let (a, b) = (many[0].1.as_ref().unwrap(), many[1].1.as_ref().unwrap());
        assert!(Arc::ptr_eq(a, b) && a.code.contains("m") && many[2].1.is_none());
        crate::testkit::zip(&game, &[("data/minecraft/loot_table/chests/a.json", table)]);
        let old = Engine::new(rules("1.21.4"), Vec::new(), world, None);
        assert_eq!(old.fill("minecraft:chests/a", 7, Lay::All, &at), Err(Untold::Version));
    }

    /// A chest is told by the part of a pack that is for the game the world is played in, as its jar says.
    #[test]
    fn a_pack_with_a_part_for_the_game() {
        let dir = crate::testkit::temp("loot-engine-part");
        let table = |thing: &str| format!(r#"{{"type":"minecraft:chest","pools":[{{"rolls":1,"entries":[{{"type":"minecraft:item","name":"minecraft:{thing}"}}]}}]}}"#);
        let world = dir.join("world");
        packs::tests::level_dat(&world, &["vanilla", "file/mine.zip"], &[]);
        std::fs::create_dir_all(world.join("datapacks")).unwrap();
        let meta = r#"{"pack":{"description":"","min_format":107,"max_format":121},"overlays":{"entries":[{"directory":"new","min_format":[121,1],"max_format":[121,9]}]}}"#;
        let (name, part) = ("data/minecraft/loot_table/chests/a.json", "new/data/minecraft/loot_table/chests/a.json");
        crate::testkit::zip(&world.join("datapacks/mine.zip"), &[("pack.mcmeta", meta), (name, &table("bone")), (part, &table("diamond"))]);
        let holds = |minor: u32| {
            let game = dir.join(format!("{minor}.jar"));
            let version = format!(r#"{{"pack_version":{{"resource_major":100,"resource_minor":0,"data_major":121,"data_minor":{minor}}}}}"#);
            crate::testkit::zip(&game, &[("version.json", &version), (name, &table("stick")), ("data/minecraft/trade_set/x/level_1.json", "{}")]);
            let e = Engine::new(Some((dir.clone(), Profile { jar: Some(game), ..Default::default() })), Vec::new(), world.clone(), None);
            let s = Sealed { table: "minecraft:chests/a".into(), seed: 7, at: [0, 64, 0], kind: Kind::Slots(27) };
            e.open(&s, &[], "minecraft:overworld", &nowhere).unwrap().items[0].id.clone()
        };
        assert_eq!([holds(0), holds(1)], ["minecraft:bone", "minecraft:diamond"]);
    }
}
