//! Things as they lie in containers and with players: each in its slot, with what makes it its own — its name, its
//! enchantments, its wear, what is in it (a shulker box, a bundle, a mod's backpack) — in the forms the game has saved them
//! since 1.13. Mods keep things under names of their own: there, whatever looks like a list of things is one (`found`).

use super::nbt::Tag;
use super::solid;
use std::path::Path;

/// A stack of things in a slot.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Stack {
    pub slot: i32,
    pub id: String,
    pub n: i64,
    pub name: Option<String>, // given by a player
    pub own: Option<String>,  // its own, not its kind's (a spell book): words, or their key in language files
    pub model: Option<String>, // and its own look
    pub lore: Vec<String>,
    pub enchants: Vec<(String, i64)>, // of a book too
    pub damage: i64,
    pub durability: Option<i64>, // how much wear it bears, if known
    pub potion: Option<String>,
    pub dye: Option<u32>,
    pub trim: Option<[String; 2]>, // an armour's: its material and pattern
    pub asset: Option<String>, // how it looks when worn, where it is not as its kind
    pub inside: Vec<Store>,
}

/// Things kept together: a chest's, a backpack's, its tools apart.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Store {
    pub key: String, // where in its owner's data: the names on the way
    pub items: Vec<Stack>,
}

/// No deeper than this in one another: shulker boxes in bundles in shulker boxes.
const DEEP: usize = 4;

/// No more stacks of one list, lines told of a thing and letters of a text are kept; no id is longer.
const MOST: usize = 1024;
const LINES: usize = 64;
const LETTERS: usize = 400;
const ID: usize = 256;

/// The stacks of a list (`Items`, `Inventory`).
pub fn list(t: Option<&Tag>) -> Vec<Stack> {
    within(t, 0)
}

/// Whether this is a stack as the game saves one: its id, and nothing that is not a stack's. `bare`: an id alone will do.
fn like_stack(t: &Tag, bare: bool) -> bool {
    const OWN: [&[u8]; 10] = [b"Slot", b"slot", b"id", b"count", b"Count", b"components", b"tag", b"ForgeCaps", b"neoforge:attachments", b"fabric:attachments"];
    let Tag::Compound(all) = t else { return false };
    if let Some(it) = t.get("item") {
        return all.len() <= 2 && like_stack(it, true);
    }
    t.get("id").and_then(Tag::text).is_some_and(|id| id.contains(':')) && all.iter().all(|(k, _)| OWN.contains(k)) && (bare || all.len() > 1)
}

/// Names on the way to a list of things that only say it is one.
const PLAIN: [&str; 20] = ["items", "stacks", "stackshandler", "curios", "accessories_containers", "accessories", "inventory", "contents", "content", "container", "storage", "value", "data", "main", "cardinal_components", "fabric:attachments", "neoforge:attachments", "forgecaps", "components", "parent"];

/// Never what something holds: how it is set up, what it makes or is made of.
const NOT_HELD: [&str; 14] = ["config", "shared_data", "server_data", "normal_config", "ominous_config", "recipe", "recipes", "filter", "filters", "filter_items", "ghost_items", "Enchantments", "StoredEnchantments", "ChargedProjectiles"];

/// What is kept anywhere in `t`, a mod's own data: every list of stacks, and every stack by itself, with the names to it.
fn found(t: &Tag, path: &str, deep: usize, level: usize, out: &mut Vec<Store>) {
    if level > 12 || out.len() >= 64 {
        return;
    }
    let last = path.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
    let bare = ["content", "item", "inventor", "stack", "storage", "bundle"].iter().any(|w| last.contains(w));
    match t {
        Tag::List(l) => {
            let none = |t: &Tag| matches!(t, Tag::Compound(all) if all.is_empty());
            if l.iter().any(|t| like_stack(t, bare)) && l.iter().all(|t| none(t) || like_stack(t, bare)) {
                out.push(Store { key: path.to_string(), items: within(Some(t), deep) });
            } else {
                l.iter().for_each(|t| found(t, path, deep, level + 1, out));
            }
        }
        t if like_stack(t, bare) => out.extend(stack(t, 0, deep).map(|s| Store { key: path.to_string(), items: vec![s] })),
        Tag::Compound(all) => {
            // One of a list of many slots, named inside.
            let named = t.get("Identifier").and_then(Tag::text).map(|i| format!("{path}/{i}"));
            let path = named.as_deref().unwrap_or(path);
            for (k, v) in all {
                let k = String::from_utf8_lossy(k);
                if matches!(v, Tag::List(_) | Tag::Compound(_)) && !NOT_HELD.contains(&k.as_ref()) {
                    let to = if path.is_empty() { k.into_owned() } else { format!("{path}/{k}") };
                    found(v, &to, deep, level + 1, out);
                }
            }
        }
        _ => {}
    }
}

/// The names to a list of things without those that only say it is one: ("trinkets", "chest/necklace").
fn told(path: &str) -> (String, String) {
    let mut names = path.split('/').filter(|n| !PLAIN.contains(&n.to_ascii_lowercase().as_str()));
    (names.next().unwrap_or("").to_string(), names.collect::<Vec<_>>().join("/"))
}

/// What a block's own data keeps, however its mod names it: (what is in it) — a thing put down as a block (a backpack) is
/// opened itself.
fn kept(e: &Tag) -> Vec<Store> {
    let mut out = Vec::new();
    if let Tag::Compound(all) = e {
        for (k, v) in all {
            let k = String::from_utf8_lossy(k);
            if matches!(v, Tag::List(_) | Tag::Compound(_)) && !NOT_HELD.contains(&k.as_ref()) && !k.starts_with("spawn_") && k != "SpawnData" && k != "SpawnPotentials" {
                found(v, &k, 0, 0, &mut out);
            }
        }
    }
    match &mut out[..] {
        [Store { items, .. }] if items.len() == 1 && !items[0].inside.is_empty() && e.get("Items").is_none() => std::mem::take(&mut items[0].inside),
        _ => out,
    }
}

/// What a block's own data holds: its slots, and what its mod keeps apart.
pub fn held(e: &Tag) -> (Vec<Stack>, Vec<Store>) {
    let items = list(e.get("Items"));
    if !items.is_empty() {
        return (items, Vec::new());
    }
    // What holds one thing keeps it by another name (a lectern, a jukebox), and mods name theirs as they like.
    let mut all = kept(e).into_iter();
    (all.next().map(|s| s.items).unwrap_or_default(), all.collect())
}

/// Whether a block's own data keeps things.
pub fn holds(e: &Tag) -> bool {
    e.get("Items").is_some() || e.any(&["LootTable", "loot_table"]).is_some() || !kept(e).is_empty()
}

fn within(t: Option<&Tag>, deep: usize) -> Vec<Stack> {
    t.map_or(&[][..], Tag::items).iter().enumerate().take(MOST).filter_map(|(k, t)| stack(t, k, deep)).collect()
}

/// One stack: a container's own ("Slot", "id", "count"), or of the container component ("slot", "item").
pub fn stack(t: &Tag, at: usize, deep: usize) -> Option<Stack> {
    let it = t.get("item").unwrap_or(t);
    let id = it.get("id").and_then(Tag::text).filter(|i| i.len() <= ID)?.into_owned();
    let int = |t: &Tag, k: &[&str]| t.any(k).and_then(Tag::int);
    let mut s = Stack { slot: int(t, &["Slot", "slot"]).unwrap_or(at as i64) as i32, n: int(it, &["count", "Count"]).unwrap_or(1), ..Default::default() };
    if let Some(c) = it.get("components") {
        let of = |k: &str| c.get(&format!("minecraft:{k}")).or_else(|| c.get(k));
        s.name = of("custom_name").map(words).filter(|n| !n.is_empty());
        s.own = of("item_name").map(words).filter(|n| !n.is_empty());
        s.model = of("item_model").and_then(Tag::text).map(|m| m.into_owned());
        s.lore = of("lore").map_or(&[][..], Tag::items).iter().take(LINES).map(words).collect();
        s.enchants = [of("enchantments"), of("stored_enchantments")].into_iter().flatten().flat_map(levels).take(LINES).collect();
        s.damage = of("damage").and_then(Tag::int).unwrap_or(0);
        s.durability = of("max_damage").and_then(Tag::int);
        s.potion = of("potion_contents").and_then(|p| p.get("potion").and_then(Tag::text).or_else(|| p.text())).map(|p| p.into_owned());
        s.dye = of("dyed_color").and_then(|d| d.get("rgb").unwrap_or(d).int()).map(|v| v as u32 & 0xFF_FFFF);
        s.trim = of("trim").and_then(trim);
        s.asset = of("equippable").and_then(|e| e.any(&["asset_id", "model"])).and_then(Tag::text).filter(|a| a.len() <= ID).map(|a| a.into_owned());
        if deep < DEEP {
            for k in ["container", "bundle_contents"] {
                let items = within(of(k), deep + 1);
                if !items.is_empty() {
                    s.inside.push(Store { key: k.to_string(), items });
                }
            }
            // Mods' own, and what a block kept of itself.
            if let Tag::Compound(all) = c {
                for (k, v) in all {
                    let k = String::from_utf8_lossy(k);
                    if !k.starts_with("minecraft:") && k.contains(':') || matches!(k.as_ref(), "minecraft:block_entity_data" | "minecraft:custom_data") {
                        found(v, &k, deep + 1, 0, &mut s.inside);
                    }
                }
            }
        }
    }
    if let Some(c) = it.get("tag") {
        let display = c.get("display");
        s.name = display.and_then(|d| d.get("Name")).map(words).filter(|n| !n.is_empty());
        s.lore = display.and_then(|d| d.get("Lore")).map_or(&[][..], Tag::items).iter().take(LINES).map(words).collect();
        let old = ["Enchantments", "StoredEnchantments"].into_iter().filter_map(|k| c.get(k)).flat_map(Tag::items);
        s.enchants = old.filter_map(|e| Some((e.get("id")?.text()?.into_owned(), e.get("lvl").and_then(Tag::int).unwrap_or(1)))).take(LINES).collect();
        s.damage = int(c, &["Damage"]).unwrap_or(0);
        s.potion = c.get("Potion").and_then(Tag::text).map(|p| p.into_owned());
        s.dye = display.and_then(|d| d.get("color")).and_then(Tag::int).map(|v| v as u32 & 0xFF_FFFF);
        s.trim = c.get("Trim").and_then(trim);
        if deep < DEEP {
            found(c, "", deep + 1, 0, &mut s.inside);
        }
    }
    s.durability = s.durability.or_else(|| durability(&id));
    s.id = id;
    Some(s)
}

/// An armour's trim: the ids of its material and pattern (one written out in place of its id is not known by name).
fn trim(t: &Tag) -> Option<[String; 2]> {
    let id = |k: &str| t.get(k).and_then(Tag::text).filter(|i| i.len() <= ID).map(|i| i.into_owned());
    Some([id("material")?, id("pattern")?])
}

/// Enchantments with their levels: a compound of them, or one inside it.
fn levels(t: &Tag) -> Vec<(String, i64)> {
    match t.get("levels").unwrap_or(t) {
        Tag::Compound(all) => all.iter().filter_map(|(k, v)| Some((String::from_utf8_lossy(k).into_owned(), v.int()?))).collect(),
        _ => Vec::new(),
    }
}

/// A text of the game's: plain, or put together of parts (as JSON before 1.21.5). A very long one, its beginning.
pub fn words(t: &Tag) -> String {
    let mut s = all_words(t);
    if let Some((end, _)) = s.char_indices().nth(LETTERS) {
        s.truncate(end);
        s.push('…');
    }
    s
}

fn all_words(t: &Tag) -> String {
    match t {
        Tag::Str(_) => {
            let s = t.text().unwrap_or_default().into_owned();
            match serde_json::from_str::<serde_json::Value>(&s) {
                Ok(v) if s.starts_with(['{', '[', '"']) => of_json(&v),
                _ => s,
            }
        }
        Tag::List(l) => l.iter().map(all_words).collect(),
        t => {
            let own = t.any(&["text", "", "fallback", "translate"]).map(all_words).unwrap_or_default();
            own + &t.get("extra").map(all_words).unwrap_or_default()
        }
    }
}

fn of_json(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(a) => a.iter().map(of_json).collect(),
        v => {
            let own = ["text", "fallback", "translate"].iter().find_map(|k| v[*k].as_str()).unwrap_or("").to_string();
            own + &if v["extra"].is_array() { of_json(&v["extra"]) } else { String::new() }
        }
    }
}

/// How much wear the game's own things bear (it is in its code, not in what it saves).
pub(super) fn durability(id: &str) -> Option<i64> {
    let path = id.strip_prefix("minecraft:")?;
    let one = match path {
        "bow" => 384,
        "crossbow" => 465,
        "shield" => 336,
        "trident" => 250,
        "elytra" => 432,
        "fishing_rod" | "flint_and_steel" | "brush" => 64,
        "shears" => 238,
        "mace" => 500,
        "carrot_on_a_stick" => 25,
        "warped_fungus_on_a_stick" => 100,
        "turtle_helmet" => 275,
        "wolf_armor" => 64,
        _ => 0,
    };
    if one > 0 {
        return Some(one);
    }
    let (of, kind) = path.rsplit_once('_')?;
    Some(match (of, kind) {
        (m, "sword" | "pickaxe" | "axe" | "shovel" | "hoe" | "spear") => match m {
            "wooden" => 59,
            "stone" => 131,
            "copper" => 190,
            "iron" => 250,
            "golden" => 32,
            "diamond" => 1561,
            "netherite" => 2031,
            _ => return None,
        },
        (m, "helmet" | "chestplate" | "leggings" | "boots") => {
            let of = match m {
                "leather" => 5,
                "copper" => 11,
                "chainmail" | "iron" => 15,
                "golden" => 7,
                "diamond" => 33,
                "netherite" => 37,
                _ => return None,
            };
            of * match kind {
                "helmet" => 11,
                "chestplate" => 16,
                "leggings" => 15,
                _ => 13,
            }
        }
        _ => return None,
    })
}

/// What a container of the world holds: its block, the name a player gave it, its slots and how many are in a row, whether
/// the game has not filled it yet (a structure's chest, filled when first opened).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holder {
    pub id: String,
    pub name: Option<String>,
    pub cols: usize,
    pub slots: usize,
    pub items: Vec<Stack>,
    pub more: Vec<Store>, // a mod's, kept apart: a backpack's tools
    pub loot: bool,
    /// What the game has not filled yet, half by half (a double chest's): the first slot of the half here, and its loot.
    pub sealed: Vec<(usize, crate::world::loot::sealed::Sealed)>,
}

/// The container at world block `at` of a dimension's folder; None where there is none. A double chest whole, as the game
/// opens it: its right half's slots first.
pub fn holder(dim: &Path, at: [i32; 3]) -> Option<Holder> {
    let (mut h, state) = half(dim, at)?;
    let prop = |k: &str| state.split(',').filter_map(|kv| kv.split_once('=')).find(|p| p.0 == k).map(|p| p.1.to_string());
    if h.id.ends_with("chest")
        && let Some(side) = prop("type").filter(|t| t == "left" || t == "right")
    {
        // The other half: a left one's is clockwise of the way it looks, a right one's the other way round.
        let [x, z] = match prop("facing").as_deref() {
            Some("east") => [0, 1],
            Some("south") => [-1, 0],
            Some("west") => [0, -1],
            _ => [1, 0],
        };
        let k = if side == "left" { 1 } else { -1 };
        if let Some((other, _)) = half(dim, [at[0] + x * k, at[1], at[2] + z * k]).filter(|(o, _)| o.id == h.id) {
            let (mut first, second) = if side == "right" { (h, other) } else { (other, h) };
            let from = first.slots as i32;
            first.items.extend(second.items.into_iter().map(|s| Stack { slot: s.slot.saturating_add(from), ..s }));
            first.slots += second.slots;
            first.loot |= second.loot;
            first.sealed.extend(second.sealed.into_iter().map(|(at, s)| (at + from as usize, s)));
            first.name = first.name.or(second.name);
            h = first;
        }
    }
    Some(h)
}

fn half(dim: &Path, at: [i32; 3]) -> Option<(Holder, String)> {
    solid::at_block(dim, at, |tag, name, state| {
        let e = super::chunk::entity_at(tag, at)?;
        let (items, more) = held(e);
        let loot = e.any(&["LootTable", "loot_table"]).is_some();
        let sealed = crate::world::loot::sealed::of_block(name, e, at).into_iter().map(|s| (0, s)).collect();
        let path = name.rsplit([':', '/']).next().unwrap_or(name);
        let (cols, slots) = room(path, &items);
        if slots == 0 && !loot {
            return None;
        }
        let name_of = e.any(&["CustomName", "custom_name"]).map(words).filter(|n| !n.is_empty());
        Some((Holder { id: name.to_string(), name: name_of, cols, slots, items, more, loot, sealed }, state.to_string()))
    })?
}

/// How a thing's own slots lie (`Stack::inside`): a shulker box's as it is put down, a bundle's as many as it holds.
pub fn room_in(s: &Stack, store: &Store) -> (usize, usize) {
    if store.key.ends_with("bundle_contents") {
        return (9, store.items.len());
    }
    room(s.id.rsplit([':', '/']).next().unwrap_or(""), &store.items)
}

/// How a container's slots lie: how many in a row, how many in all.
pub fn room(path: &str, items: &[Stack]) -> (usize, usize) {
    let (cols, slots) = match path {
        "hopper" => (5, 5),
        "dispenser" | "dropper" | "crafter" => (3, 9),
        "furnace" | "blast_furnace" | "smoker" => (3, 3),
        "brewing_stand" => (5, 5),
        "chiseled_bookshelf" => (3, 6),
        "campfire" | "soul_campfire" => (4, 4),
        "lectern" | "jukebox" | "decorated_pot" => (1, 1),
        p if p.ends_with("_shelf") => (3, 3),
        p if p.ends_with("chest") || p.ends_with("barrel") || p.ends_with("shulker_box") => (9, 27),
        _ => (9, 0),
    };
    let most = items.iter().map(|s| s.slot.saturating_add(1)).max().unwrap_or(0).clamp(0, 512) as usize;
    (cols, if most > slots { most.next_multiple_of(cols) } else { slots })
}

/// What a player carries: what they wear (head to feet), what is in their other hand, their slots (the hotbar the first
/// nine), their ender chest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kit {
    pub worn: [Option<Stack>; 4],
    pub hand: Option<Stack>,
    pub extra: Vec<Extra>,
    pub items: Vec<Stack>,
    pub ender: Vec<Stack>,
}

/// What is in a slot (or a few) a mod adds to the player's: whose, its name with the mod ("chest/necklace"), whether it is only
/// to be seen (a cosmetic one).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extra {
    pub of: String,
    pub key: String,
    pub look: bool,
    pub items: Vec<Stack>,
}

/// What of a player's file is the game's own, or not what they carry.
const NOT_EXTRA: [&str; 12] = ["Inventory", "EnderItems", "equipment", "SelectedItem", "RootVehicle", "ShoulderEntityLeft", "ShoulderEntityRight", "Brain", "recipeBook", "warden_spawn_tracker", "attributes", "Attributes"];

/// What lies in slots mods add: Trinkets' ("trinkets"; in `cardinal_components` before 1.21.5), Curios' and Accessories'
/// (attachments, capabilities), a backpack worn, whatever mods keep of things in the player's file.
fn extra(t: &Tag) -> Vec<Extra> {
    let Tag::Compound(all) = t else { return Vec::new() };
    let mut stores = Vec::new();
    for (k, v) in all {
        let k = String::from_utf8_lossy(k);
        if matches!(v, Tag::List(_) | Tag::Compound(_)) && !NOT_EXTRA.contains(&k.as_ref()) {
            found(v, &k, 0, 0, &mut stores);
        }
    }
    stores
        .into_iter()
        .map(|s| {
            let (of, key) = told(&s.key);
            let cosmetic = |n: &&str| n.to_ascii_lowercase().starts_with("cosmetic");
            let look = key.split('/').any(|n| cosmetic(&n));
            Extra { of: of.split(':').next().unwrap_or("").to_string(), key: key.split('/').filter(|n| !cosmetic(n)).collect::<Vec<_>>().join("/"), look, items: s.items }
        })
        .collect()
}

pub fn kit(world: &Path, p: &super::marks::Player) -> Option<Kit> {
    super::marks::saved(world, p, |t| Kit { ender: list(t.get("EnderItems")), extra: extra(t), ..carried(t) })
}

/// What they wear and have in their slots, of a player's own data.
pub fn carried(t: &Tag) -> Kit {
    let mut k = Kit::default();
    for s in list(t.get("Inventory")) {
        match s.slot {
            n @ 100..=103 => k.worn[103 - n as usize] = Some(s), // before 1.21.5 with the rest
            -106 => k.hand = Some(s),
            0..=35 => k.items.push(s),
            _ => {}
        }
    }
    if let Some(e) = t.get("equipment") {
        for (n, key) in ["head", "chest", "legs", "feet"].iter().enumerate() {
            k.worn[n] = e.get(key).and_then(|t| stack(t, 0, 0)).or(k.worn[n].take());
        }
        k.hand = e.get("offhand").and_then(|t| stack(t, 0, 0)).or(k.hand.take());
    }
    k
}

/// How many things of a kind lie in one slot, as Minecraft 26.3 has it (its `Items`, `stacksTo` and what has wear); by
/// the name's ending for mods' things of the same sorts (a sword, a boat), else 64.
pub fn most(id: &str) -> u32 {
    let p = id.rsplit(':').next().unwrap_or(id);
    const SIXTEEN: [&str; 10] = ["bucket", "snowball", "egg", "blue_egg", "brown_egg", "ender_pearl", "written_book", "armor_stand", "honey_bottle", "straw_bed"];
    const ONE: [&str; 25] = [
        "minecart", "saddle", "carrot_on_a_stick", "warped_fungus_on_a_stick", "elytra", "wolf_armor", "flint_and_steel", "bow", "bundle", "fishing_rod",
        "spyglass", "cake", "shears", "potion", "splash_potion", "lingering_potion", "writable_book", "mace", "enchanted_book", "shield", "totem_of_undying",
        "knowledge_book", "debug_stick", "trident", "crossbow",
    ];
    const ONE_ENDS: [&str; 23] = [
        "_sword", "_shovel", "_pickaxe", "_axe", "_hoe", "_spear", "_helmet", "_chestplate", "_leggings", "_boots", "_horse_armor", "_nautilus_armor", "_boat",
        "_raft", "_minecart", "_bucket", "_bed", "shulker_box", "_bundle", "_harness", "_banner_pattern", "_stew", "_soup",
    ];
    if SIXTEEN.contains(&p) || p.ends_with("_sign") || p.ends_with("_banner") {
        16
    } else if ONE.contains(&p) || matches!(p, "goat_horn" | "brush") || p.starts_with("music_disc_") || ONE_ENDS.iter().any(|e| p.ends_with(e)) {
        1
    } else {
        64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt;
    use crate::world::nbt::write::{V, file, gzip};

    fn read(v: V) -> Vec<u8> {
        file(v)
    }

    /// The game's own stack sizes (26.3), not 64 for all: tools, armour, potions, books, totems, saddles, discs, boats and
    /// carts one; honey, signed books, empty buckets, signs and banners 16.
    #[test]
    fn slot_sizes() {
        let of = |ids: &[&str]| ids.iter().map(|i| most(&format!("minecraft:{i}"))).collect::<Vec<_>>();
        let one = ["iron_sword", "netherite_pickaxe", "diamond_axe", "stone_spear", "leather_boots", "turtle_helmet", "potion", "lingering_potion",
            "enchanted_book", "writable_book", "totem_of_undying", "saddle", "music_disc_cat", "oak_boat", "bamboo_chest_raft", "minecart", "tnt_minecart",
            "water_bucket", "axolotl_bucket", "red_bed", "blue_shulker_box", "shulker_box", "mushroom_stew", "flower_banner_pattern", "white_harness", "cake"];
        assert!(of(&one).iter().all(|&n| n == 1), "{:?}", one.iter().zip(of(&one)).filter(|p| p.1 != 1).collect::<Vec<_>>());
        let sixteen = ["honey_bottle", "written_book", "bucket", "ender_pearl", "egg", "oak_sign", "bamboo_hanging_sign", "white_banner", "armor_stand", "straw_bed"];
        assert!(of(&sixteen).iter().all(|&n| n == 16), "{:?}", sixteen.iter().zip(of(&sixteen)).filter(|p| p.1 != 16).collect::<Vec<_>>());
        assert_eq!(of(&["stone", "torch", "diamond", "white_candle", "ominous_bottle", "wind_charge"]), [64; 6]);
        assert_eq!((most("somemod:ruby_sword"), most("somemod:ruby")), (1, 64));
    }

    /// A thing as the game saves it now: its name, enchantments, wear, what is in it; and as before 1.20.5.
    #[test]
    fn things_of_both_forms() {
        let sword = V::C(vec![
            ("Slot", V::B(4)),
            ("id", V::S("minecraft:diamond_sword")),
            ("count", V::I(1)),
            ("components", V::C(vec![
                ("minecraft:custom_name", V::S(r#"{"text":"Old ","extra":[{"text":"Friend"}]}"#)),
                ("minecraft:enchantments", V::C(vec![("minecraft:sharpness", V::I(5))])),
                ("minecraft:damage", V::I(61)),
                ("minecraft:item_name", V::C(vec![("translate", V::S("item.m.blade"))])),
                ("minecraft:item_model", V::S("m:blade")),
                ("minecraft:lore", V::List(8, vec![V::S("plain")])),
            ])),
        ]);
        let boxed = V::C(vec![("Slot", V::B(5)), ("id", V::S("minecraft:red_shulker_box")), ("components", V::C(vec![("minecraft:container", V::List(10, vec![V::C(vec![("slot", V::I(3)), ("item", V::C(vec![("id", V::S("minecraft:coal")), ("count", V::I(9))]))])]))]))]);
        let old = V::C(vec![
            ("Slot", V::B(0)),
            ("id", V::S("minecraft:iron_boots")),
            ("Count", V::B(1)),
            ("tag", V::C(vec![("Damage", V::I(5)), ("Enchantments", V::List(10, vec![V::C(vec![("id", V::S("minecraft:feather_falling")), ("lvl", V::I(3))])])), ("display", V::C(vec![("Name", V::S(r#""Boots""#))]))])),
        ]);
        let bytes = read(V::C(vec![("Items", V::List(10, vec![sword, boxed, old]))]));
        let t = nbt::read(&bytes).unwrap();
        let l = list(t.get("Items"));
        assert_eq!((l[0].slot, l[0].name.as_deref(), l[0].damage, l[0].durability), (4, Some("Old Friend"), 61, Some(1561)));
        assert_eq!((l[0].own.as_deref(), l[0].model.as_deref()), (Some("item.m.blade"), Some("m:blade")));
        assert_eq!((l[0].enchants.clone(), l[0].lore.clone()), (vec![("minecraft:sharpness".to_string(), 5)], vec!["plain".to_string()]));
        let coal = &l[1].inside[0].items[0];
        assert_eq!((coal.id.as_str(), coal.n, coal.slot, room_in(&l[1], &l[1].inside[0])), ("minecraft:coal", 9, 3, (9, 27)));
        assert_eq!((l[2].name.as_deref(), l[2].enchants[0].1, l[2].durability), (Some("Boots"), 3, Some(195)));
    }

    /// Broken or endless: a text as long as a book, a list as long as a world, a slot past all numbers.
    #[test]
    fn endless_things() {
        let long = "я".repeat(5000);
        let long: &'static str = Box::leak(long.into_boxed_str());
        let it = |slot: i32| V::C(vec![("Slot", V::I(slot)), ("id", V::S("minecraft:stone")), ("components", V::C(vec![("minecraft:custom_name", V::S(long)), ("minecraft:lore", V::List(8, (0..500).map(|_| V::S("x")).collect()))]))]);
        let nameless = V::C(vec![("Slot", V::I(0)), ("id", V::S(long))]);
        let bytes = read(V::C(vec![("Items", V::List(10, vec![nameless].into_iter().chain((0..2000).map(|k| it(i32::MAX - k))).collect()))]));
        let t = nbt::read(&bytes).unwrap();
        let l = list(t.get("Items"));
        assert_eq!((l.len(), l[0].slot), (MOST - 1, i32::MAX), "the one with no honest id left out");
        assert_eq!((l[0].name.as_ref().unwrap().chars().count(), l[0].lore.len()), (LETTERS + 1, LINES));
        assert_eq!(room("chest", &l), (9, 513));
        assert_eq!(room("stone", &[]), (9, 0));
    }

    /// What mods keep by names of their own: a backpack's things and its tools, a bundle's without counts; not recipes, not
    /// what only looks like a thing.
    #[test]
    fn things_mods_keep() {
        let it = |id: &'static str| V::C(vec![("id", V::S(id)), ("count", V::I(1))]);
        let at = |slot: i32, id: &'static str| V::C(vec![("slot", V::I(slot)), ("item", it(id))]);
        let pack = || {
            V::C(vec![
                ("id", V::S("travelersbackpack:standard")),
                ("count", V::I(1)),
                ("components", V::C(vec![
                    ("travelersbackpack:backpack_container", V::List(10, vec![at(0, "minecraft:bread"), at(30, "minecraft:apple")])),
                    ("travelersbackpack:tools_container", V::C(vec![("items", V::List(10, vec![V::C(vec![]), it("minecraft:iron_axe")]))])),
                    ("travelersbackpack:filter_settings", V::List(3, vec![V::I(1)])),
                    ("minecraft:use_remainder", it("minecraft:bowl")),
                    ("m:spell", V::C(vec![("id", V::S("m:fire"))])),
                ])),
            ])
        };
        let quiver = V::C(vec![("id", V::S("archers:quiver")), ("count", V::I(1)), ("components", V::C(vec![("bundleapi:custom_bundle_contents", V::C(vec![("size_multiplier", V::I(12)), ("content", V::List(10, vec![V::C(vec![("id", V::S("minecraft:arrow"))])]))]))]))]);
        let bytes = read(V::C(vec![("Backpack", pack()), ("q", V::List(10, vec![quiver]))]));
        let t = nbt::read(&bytes).unwrap();
        let b = stack(t.get("Backpack").unwrap(), 0, 0).unwrap();
        assert_eq!(b.inside.iter().map(|s| (s.items.len(), s.items.last().unwrap().slot)).collect::<Vec<_>>(), [(2, 30), (1, 1)], "{:?}", b.inside);
        assert_eq!(room_in(&b, &b.inside[0]), (9, 36));
        let q = &list(t.get("q"))[0];
        assert_eq!((q.inside[0].items[0].id.as_str(), q.inside[0].items[0].n), ("minecraft:arrow", 1));
        // Put down as a block: opened itself.
        let bytes = read(V::C(vec![("id", V::S("travelersbackpack:travelers_backpack")), ("Backpack", pack()), ("x", V::I(1))]));
        let t = nbt::read(&bytes).unwrap();
        assert!(holds(&t) && kept(&t).len() == 2);
        let bytes = read(V::C(vec![("id", V::S("minecraft:vault")), ("config", V::C(vec![("key_item", it("minecraft:trial_key"))]))]));
        assert!(!holds(&nbt::read(&bytes).unwrap()));
    }

    /// Slots mods add to the player's, as each saves them.
    #[test]
    fn extra_slots() {
        let items = |id: &'static str| V::List(10, vec![V::C(vec![("Slot", V::B(0)), ("id", V::S(id)), ("count", V::I(1))])]);
        let bytes = read(V::C(vec![
            ("Inventory", items("minecraft:stone")),
            ("trinkets", V::C(vec![("__version", V::I(1)), ("chest/necklace", V::C(vec![("cosmetic", items("m:seen")), ("Items", items("m:chain"))])), ("hand/ring", V::C(vec![("cosmetic", V::List(0, vec![])), ("Items", items("m:ring"))]))])),
            ("cardinal_components", V::C(vec![("trinkets:trinkets", V::C(vec![("legs", V::C(vec![("belt", V::C(vec![("Items", items("m:belt"))]))]))]))])),
            ("neoforge:attachments", V::C(vec![("curios:inventory", V::C(vec![("Curios", V::List(10, vec![V::C(vec![("Identifier", V::S("charm")), ("StacksHandler", V::C(vec![("Stacks", V::C(vec![("Size", V::I(2)), ("Items", items("m:charm"))]))]))])]))]))])),
            ("fabric:attachments", V::C(vec![("travelersbackpack:travelers_backpack", V::C(vec![("id", V::S("travelersbackpack:gold")), ("count", V::I(1))]))])),
        ]));
        let all: Vec<_> = extra(&nbt::read(&bytes).unwrap()).into_iter().map(|e| (e.of, e.key, e.look, e.items[0].id.clone())).collect();
        let want = [("trinkets", "chest/necklace", true, "m:seen"), ("trinkets", "chest/necklace", false, "m:chain"), ("trinkets", "hand/ring", false, "m:ring"), ("trinkets", "legs/belt", false, "m:belt"), ("curios", "charm", false, "m:charm"), ("travelersbackpack", "", false, "travelersbackpack:gold")];
        assert_eq!(all, want.map(|(a, b, c, d)| (a.to_string(), b.to_string(), c, d.to_string())));
    }

    /// How containers' slots lie; a mod's container as many as its things need.
    #[test]
    fn slots_of_containers() {
        let at = |slot| Stack { slot, ..Default::default() };
        assert_eq!((room("chest", &[]), room("hopper", &[]), room("copper_chest", &[])), ((9, 27), (5, 5), (9, 27)));
        assert_eq!((room("odd_crate", &[at(12)]), room("barrel", &[at(40)])), ((9, 18), (9, 45)));
        assert_eq!(room("stone", &[]), (9, 0));
    }

    /// What a player carries, as the game saves it now and as it did.
    #[test]
    fn a_players_kit() {
        let dir = crate::testkit::temp("player-kit");
        std::fs::create_dir_all(dir.join("players/data")).unwrap();
        let item = |slot: i8, id: &'static str| V::C(vec![("Slot", V::B(slot)), ("id", V::S(id)), ("count", V::I(2))]);
        let now = file(V::C(vec![
            ("Inventory", V::List(10, vec![item(0, "minecraft:torch"), item(35, "minecraft:bread")])),
            ("equipment", V::C(vec![("head", V::C(vec![("id", V::S("minecraft:iron_helmet"))])), ("offhand", V::C(vec![("id", V::S("minecraft:shield"))]))])),
            ("EnderItems", V::List(10, vec![item(2, "minecraft:diamond")])),
        ]));
        std::fs::write(dir.join("players/data/a.dat"), gzip(&now)).unwrap();
        let kit = |uuid: &str| kit(&dir, &crate::world::marks::Player { uuid: uuid.into(), ..Default::default() });
        let k = kit("a").unwrap();
        assert_eq!((k.items.len(), k.ender.len(), k.hand.as_ref().unwrap().id.as_str()), (2, 1, "minecraft:shield"));
        assert!(k.worn[0].as_ref().is_some_and(|s| s.id == "minecraft:iron_helmet") && k.worn[1].is_none());
        let old = file(V::C(vec![("Inventory", V::List(10, vec![item(103, "minecraft:leather_helmet"), item(100, "minecraft:leather_boots"), item(-106, "minecraft:map"), item(8, "minecraft:bow")]))]));
        std::fs::write(dir.join("players/data/b.dat"), gzip(&old)).unwrap();
        let k = kit("b").unwrap();
        assert!(k.worn[0].is_some() && k.worn[3].as_ref().is_some_and(|s| s.id == "minecraft:leather_boots") && k.hand.is_some() && k.items.len() == 1);
        assert!(kit("nobody").is_none());
    }
}
