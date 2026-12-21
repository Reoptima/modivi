//! The containers of a world the game has not filled yet, as they are saved: a block's (a chest's half, a barrel, a pot, a
//! brushable block, a mod's) or a cart's or boat's (`RandomizableContainer`, `BrushableBlockEntity`, `ContainerEntity`, 26.3).

use super::table;
use crate::world::nbt::Tag;

/// A container with a loot table: the table, the number it keeps (0: none of its own), the block its loot is drawn at
/// (`BlockPos.containing` of `ORIGIN`: a block's centre, a cart's place) and how it is filled.
#[derive(Clone, Debug, PartialEq)]
pub struct Sealed {
    pub table: String,
    pub seed: i64,
    pub at: [i32; 3],
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// `LootTable.fill` into so many slots, as a player opens it: a chest's half, a barrel, a dispenser, a cart, a boat.
    Slots(u16),
    /// A pot: one slot; nobody opens it, it is broken (`DecoratedPotBlockEntity`).
    Pot,
    /// Suspicious sand or gravel: the first thing given, to a player with a brush.
    Brushed,
    /// A mod's: how many slots and how it is filled are in its code.
    Mod,
}

/// What a block's own data `e` keeps of its loot; none without a table. `id`: the block's, or its data's own
/// (`brushable_block` for both suspicious blocks).
pub fn of_block(id: &str, e: &Tag, at: [i32; 3]) -> Option<Sealed> {
    let (table, seed) = keeps(e)?;
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let kind = match path {
        _ if ns != "minecraft" => Kind::Mod,
        "decorated_pot" => Kind::Pot,
        "suspicious_sand" | "suspicious_gravel" | "brushable_block" => Kind::Brushed,
        p => match crate::world::stack::room(p, &[]).1 {
            0 => Kind::Mod,
            n => Kind::Slots(n as u16),
        },
    };
    Some(Sealed { table, seed, at, kind })
}

/// What a saved cart's or boat's data `e` keeps of its loot, at its place `pos`; none without a table.
pub fn of_entity(id: &str, e: &Tag, pos: [f64; 3]) -> Option<Sealed> {
    let (table, seed) = keeps(e)?;
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let kind = match path {
        _ if ns != "minecraft" => Kind::Mod,
        "hopper_minecart" => Kind::Slots(5),
        p if p == "chest_minecart" || p.ends_with("_chest_boat") || p.ends_with("_chest_raft") => Kind::Slots(27),
        _ => Kind::Mod,
    };
    Some(Sealed { table, seed, at: pos.map(|v| v.floor() as i32), kind })
}

/// The table and number kept: as `RandomizableContainer.tryLoadLootTable` reads them (an id it cannot read is no table).
fn keeps(e: &Tag) -> Option<(String, i64)> {
    let table = table::id(&e.any(&["LootTable", "loot_table"])?.text()?)?;
    Some((table, e.any(&["LootTableSeed", "loot_table_seed"]).and_then(Tag::int).unwrap_or(0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file};

    fn read(v: V<'static>, f: impl FnOnce(&Tag)) {
        let b = file(v);
        f(&crate::world::nbt::read(&b).unwrap());
    }

    /// Each kind as the game fills it; the number of its own, or none; no table, no loot.
    #[test]
    fn kept_as_saved() {
        let block = |id: &'static str, seed: Option<i64>| {
            let mut e = vec![("id", V::S(id)), ("LootTable", V::S("chests/simple_dungeon"))];
            e.extend(seed.map(|s| ("LootTableSeed", V::L(s))));
            V::C(e)
        };
        let at = [1, 2, -3];
        let table = "minecraft:chests/simple_dungeon".to_string();
        for (id, kind) in [
            ("minecraft:chest", Kind::Slots(27)),
            ("minecraft:barrel", Kind::Slots(27)),
            ("minecraft:dispenser", Kind::Slots(9)),
            ("minecraft:hopper", Kind::Slots(5)),
            ("minecraft:decorated_pot", Kind::Pot),
            ("minecraft:suspicious_gravel", Kind::Brushed),
            ("minecraft:brushable_block", Kind::Brushed),
            ("graveyard:sarcophagus", Kind::Mod),
        ] {
            read(block(id, Some(-7)), |t| assert_eq!(of_block(id, t, at), Some(Sealed { table: table.clone(), seed: -7, at, kind }), "{id}"));
        }
        read(block("minecraft:chest", None), |t| assert_eq!(of_block("minecraft:chest", t, at).map(|s| s.seed), Some(0)));
        read(V::C(vec![("Items", V::List(0, vec![]))]), |t| assert_eq!(of_block("minecraft:chest", t, at), None));
        read(V::C(vec![("LootTable", V::S("Not An Id"))]), |t| assert_eq!(of_block("minecraft:chest", t, at), None));
        let pos = [10.5, 64.0, -0.25];
        for (id, kind) in [("minecraft:chest_minecart", Kind::Slots(27)), ("minecraft:hopper_minecart", Kind::Slots(5)), ("minecraft:bamboo_chest_raft", Kind::Slots(27)), ("minecraft:oak_chest_boat", Kind::Slots(27))] {
            read(block(id, Some(5)), |t| assert_eq!(of_entity(id, t, pos), Some(Sealed { table: table.clone(), seed: 5, at: [10, 64, -1], kind }), "{id}"));
        }
    }
}
