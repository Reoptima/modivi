//! What lives and lies in a square of the world, as the game saved it: mobs, armor stands, frames, paintings, carts, things on
//! the ground. Since 1.17 they have files of their own (`entities`); before, they are in their chunks.

use crate::world::marks;
use crate::world::nbt::{self, Tag};
use crate::world::solid::{self, Square};
use crate::world::stack::{self, Stack};
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Being {
    pub id: String, // "minecraft:cow"
    pub at: [f64; 3],
    pub yaw: f32, // degrees, as the game has them
    pub pitch: f32,
    pub baby: bool,
    pub name: Option<String>, // given by a player
    pub player: Option<String>, // a player's UUID
    pub health: Option<f32>,
    /// Which of its kind: words ("cold", "red") of what it keeps.
    pub looks: Vec<String>,
    pub number: Option<i64>, // `Variant`, `RabbitType`…
    pub color: Option<u8>,   // a dye
    pub size: i64,
    pub is: Is,
    pub worn: Vec<(String, Stack)>, // "head", "chest", "legs", "feet", "mainhand", "offhand", "body", "saddle"
    pub item: Option<Stack>,
    pub turn: u8,          // a frame's thing's
    pub facing: Option<u8>, // which side of a block it hangs on
    pub block: Option<[i32; 3]>,
    pub state: Option<(String, String)>, // a falling block's, a block's one carries
    pub pose: Vec<(String, [f32; 3])>,   // an armor stand's
    pub trade: Option<(String, String, i64)>, // a villager's land, work and level
    pub inside: Vec<Stack>,
    pub sealed: Option<Box<crate::world::loot::sealed::Sealed>>, // a cart's or boat's loot, not drawn yet
}

impl Being {
    /// The ids it is told by: its own, and those of the things it has.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        let things = self.worn.iter().map(|w| &w.1).chain(&self.item).chain(&self.inside);
        std::iter::once(&*self.id).chain(things.map(|s| &*s.id))
    }
}

/// What is so of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Is {
    pub sheared: bool,
    pub chested: bool,
    pub tame: bool,
    pub angry: bool,
    pub sitting: bool,
    pub small: bool,
    pub arms: bool,
    pub plateless: bool,
    pub invisible: bool,
    pub marker: bool,
    pub loot: bool, // a chest of a structure (in a cart): filled when first opened
}

/// No more than this in one square: a farm has hundreds, and each costs.
const MOST: usize = 3000;

/// All of a square, those that ride too.
pub fn read(dim: &Path, sq: Square) -> Vec<Being> {
    let mut out = Vec::new();
    let want = |n: &[u8]| !matches!(n, b"Brain" | b"attributes" | b"Attributes" | b"Gossips" | b"memories" | b"active_effects" | b"Motion" | b"UUID");
    let mut take = |bytes: &[u8]| {
        let Some(t) = nbt::read_some(bytes, want) else { return };
        let at = t.get("Level").unwrap_or(&t);
        for e in at.get("Entities").map_or(&[][..], Tag::items) {
            being(e, &mut out, 0);
        }
    };
    if dim.join("entities").is_dir() {
        solid::each_raw(&dim.join("entities"), sq, |_, b| take(b));
    } else {
        solid::each_raw(&dim.join("region"), sq, |_, b| take(b));
    }
    // One whose chunk is here but who is out of the square is another square's.
    let inside = |b: &Being| {
        let (x, z) = ((b.at[0].floor() as i32) >> 4, (b.at[2].floor() as i32) >> 4);
        (sq.x0..sq.x0 + sq.n).contains(&x) && (sq.z0..sq.z0 + sq.n).contains(&z)
    };
    out.retain(inside);
    out
}

/// A saved mob or thing, and those that ride it.
pub fn being(e: &Tag, out: &mut Vec<Being>, deep: usize) {
    if out.len() >= MOST || deep > 8 {
        return;
    }
    let Some(id) = e.get("id").and_then(Tag::text) else { return };
    let nums = |t: Option<&Tag>| -> Vec<f64> { t.map_or(Vec::new(), |t| t.items().iter().filter_map(Tag::num).collect()) };
    let pos = nums(e.get("Pos"));
    let [x, y, z] = pos[..] else { return };
    if id.len() > 256 || !pos.iter().all(|v| v.abs() < 1e8) {
        return; // a broken one: nowhere
    }
    let int = |k: &str| e.get(k).and_then(Tag::int);
    let yes = |k: &str| int(k).is_some_and(|v| v != 0);
    let text = |k: &str| e.get(k).and_then(Tag::text).map(|t| t.into_owned());
    let short = |s: String| s.rsplit(':').next().unwrap_or(&s).to_string();
    let turn = nums(e.get("Rotation"));
    let mut b = Being {
        id: if id.contains(':') { id.into_owned() } else { format!("minecraft:{id}") },
        at: [x, y, z],
        yaw: turn.first().copied().unwrap_or(0.0) as f32,
        pitch: turn.get(1).copied().unwrap_or(0.0) as f32,
        baby: int("Age").is_some_and(|a| a < 0) || yes("IsBaby") || yes("Baby"),
        name: e.get("CustomName").map(stack::words).filter(|n| !n.trim().is_empty()),
        health: e.get("Health").and_then(Tag::num).map(|h| h as f32),
        number: ["Variant", "RabbitType", "Skin"].iter().find_map(|k| int(k)),
        color: ["Color", "CollarColor"].iter().find_map(|k| int(k)).map(|c| c as u8 & 15),
        size: ["Size", "PuffState", "size"].iter().find_map(|k| int(k)).unwrap_or(0),
        is: Is {
            sheared: yes("Sheared"),
            chested: yes("ChestedHorse"),
            tame: yes("Tame") || e.get("Owner").is_some_and(|o| o.text().is_none_or(|t| !t.is_empty())),
            angry: int("AngerTime").is_some_and(|t| t > 0),
            sitting: yes("Sitting"),
            small: yes("Small"),
            arms: yes("ShowArms"),
            plateless: yes("NoBasePlate"),
            invisible: yes("Invisible"),
            marker: yes("Marker"),
            loot: e.get("LootTable").is_some(),
        },
        ..Default::default()
    };
    b.sealed = crate::world::loot::sealed::of_entity(&b.id, e, b.at).map(Box::new);
    // An item lying there: its age is how long it has.
    if matches!(&*b.id, "minecraft:item" | "minecraft:experience_orb") {
        b.baby = false;
    }
    for k in ["variant", "Type", "type", "MainGene", "weather_state", "species", "breed", "color", "Species", "Breed", "Variant"] {
        b.looks.extend(text(k).map(short));
    }
    if let Some(c) = e.get("cushion_color").or(e.get("dye_color")).and_then(Tag::text) {
        b.looks.push(c.into_owned());
    }
    if let Some(v) = e.get("VillagerData") {
        let word = |k: &str| v.get(k).and_then(Tag::text).map(|t| short(t.into_owned())).unwrap_or_default();
        b.trade = Some((word("type"), word("profession"), v.get("level").and_then(Tag::int).unwrap_or(1)));
    }
    if let Some(Tag::Compound(all)) = e.get("equipment") {
        for (k, t) in all {
            b.worn.extend(stack::stack(t, 0, 0).map(|s| (String::from_utf8_lossy(k).into_owned(), s)));
        }
    }
    for (list, names) in [("ArmorItems", ["feet", "legs", "chest", "head"].as_slice()), ("HandItems", &["mainhand", "offhand"])] {
        for (t, n) in e.get(list).map_or(&[][..], Tag::items).iter().zip(names) {
            b.worn.extend(stack::stack(t, 0, 0).map(|s| (n.to_string(), s)));
        }
    }
    for (k, n) in [("SaddleItem", "saddle"), ("ArmorItem", "body"), ("DecorItem", "body"), ("body_armor_item", "body")] {
        b.worn.extend(e.get(k).and_then(|t| stack::stack(t, 0, 0)).map(|s| (n.to_string(), s)));
    }
    b.item = e.get("Item").or(e.get("item")).and_then(|t| stack::stack(t, 0, 0));
    b.turn = int("ItemRotation").unwrap_or(0) as u8;
    b.facing = ["Facing", "facing", "AttachFace"].iter().find_map(|k| int(k)).map(|f| f as u8);
    b.block = e.get("block_pos").and_then(Tag::ints).filter(|p| p.len() == 3).map(|p| [p[0], p[1], p[2]]);
    if let (None, Some(x), Some(y), Some(z)) = (b.block, int("TileX"), int("TileY"), int("TileZ")) {
        b.block = Some([x as i32, y as i32, z as i32]);
    }
    // Written as a chunk's palette writes a block (since 26.3 a plain name, or `{id, properties}`).
    b.state = e.any(&["BlockState", "block_state", "DisplayState", "carriedBlockState"]).and_then(|s| {
        let name = crate::world::chunk::entry_name(s).or_else(|| Some(s.get("name")?.text()?.into_owned()))?;
        Some((name, crate::world::chunk::state(s)))
    });
    if let Some(Tag::Compound(all)) = e.get("Pose") {
        for (k, t) in all {
            if let [x, y, z] = nums(Some(t))[..] {
                b.pose.push((String::from_utf8_lossy(k).to_lowercase(), [x as f32, y as f32, z as f32]));
            }
        }
    }
    b.inside = stack::list(e.any(&["Items", "Inventory"]));
    out.push(b);
    for p in e.get("Passengers").map_or(&[][..], Tag::items) {
        being(p, out, deep + 1);
    }
}

/// A player where the game saved them, turned as they looked, in what they wear, with what is in their hands; none who only
/// watches (spectators are not seen).
pub fn player(world: &Path, p: &marks::Player) -> Option<Being> {
    marks::saved(world, p, |t| {
        if t.get("playerGameType").and_then(Tag::int) == Some(3) {
            return None;
        }
        let turn: Vec<f32> = t.get("Rotation").map_or(&[][..], Tag::items).iter().filter_map(Tag::num).map(|v| v as f32).collect();
        let picked = t.get("SelectedItemSlot").and_then(Tag::int).unwrap_or(0);
        let kit = stack::carried(t);
        let main = kit.items.into_iter().find(|s| i64::from(s.slot) == picked);
        let slots = ["head", "chest", "legs", "feet", "mainhand", "offhand"];
        let worn = slots.into_iter().zip(kit.worn.into_iter().chain([main, kit.hand])).filter_map(|(n, s)| Some((n.to_string(), s?))).collect();
        Some(Being {
            id: "minecraft:player".into(),
            at: p.pos,
            yaw: turn.first().copied().unwrap_or(0.0),
            pitch: turn.get(1).copied().unwrap_or(0.0),
            name: Some(p.name.clone()).filter(|n| !n.is_empty()),
            player: Some(p.uuid.clone()),
            worn,
            ..Default::default()
        })
    })?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file};

    /// A cow with a rider, an item, an old frame: as the game keeps them.
    #[test]
    fn as_saved() {
        let pos = |x: f64| V::List(6, vec![V::D(x), V::D(64.0), V::D(8.5)]);
        let bytes = file(V::C(vec![(
            "Entities",
            V::List(10, vec![
                V::C(vec![
                    ("id", V::S("minecraft:cow")),
                    ("Pos", pos(1.5)),
                    ("Rotation", V::List(6, vec![V::D(90.0), V::D(5.0)])),
                    ("Age", V::I(-100)),
                    ("variant", V::S("minecraft:cold")),
                    ("Passengers", V::List(10, vec![V::C(vec![("id", V::S("chicken")), ("Pos", pos(1.5)), ("Color", V::B(3))])])),
                ]),
                V::C(vec![("id", V::S("minecraft:item")), ("Pos", pos(2.5)), ("Age", V::I(-32768)), ("Item", V::C(vec![("id", V::S("minecraft:apple")), ("count", V::I(5))]))]),
                V::C(vec![("id", V::S("minecraft:item_frame")), ("Pos", pos(3.0)), ("Facing", V::B(2)), ("TileX", V::I(3)), ("TileY", V::I(64)), ("TileZ", V::I(8))]),
                V::C(vec![("id", V::S("no place"))]),
                V::C(vec![("id", V::S("minecraft:cow")), ("Pos", V::List(6, vec![V::D(f64::NAN), V::D(64.0), V::D(8.5)]))]),
                V::C(vec![("id", V::S("minecraft:cow")), ("Pos", V::List(6, vec![V::D(1.0), V::D(f64::INFINITY), V::D(8.5)]))]),
            ]),
        )]));
        let t = nbt::read(&bytes).unwrap();
        let mut out = Vec::new();
        for e in t.get("Entities").unwrap().items() {
            being(e, &mut out, 0);
        }
        assert_eq!(out.iter().map(|b| (b.id.as_str(), b.baby)).collect::<Vec<_>>(), [("minecraft:cow", true), ("minecraft:chicken", false), ("minecraft:item", false), ("minecraft:item_frame", false)]);
        assert_eq!((out[0].yaw, out[0].pitch, out[0].looks.as_slice()), (90.0, 5.0, &["cold".to_string()][..]));
        assert_eq!((out[1].color, out[2].item.as_ref().map(|s| s.n), out[3].facing, out[3].block), (Some(3), Some(5), Some(2), Some([3, 64, 8])));
    }

    /// The block a falling block or an enderman has, in each way the game wrote it: `{Name, Properties}` before 26.3,
    /// then a plain name or `{id, properties}`.
    #[test]
    fn the_block_it_has() {
        let one = |id: &'static str, key: &'static str, state: V<'static>| V::C(vec![("id", V::S(id)), ("Pos", V::List(6, vec![V::D(0.5), V::D(64.0), V::D(0.5)])), (key, state)]);
        let bytes = file(V::C(vec![(
            "Entities",
            V::List(10, vec![
                one("minecraft:falling_block", "BlockState", V::C(vec![("Name", V::S("minecraft:anvil")), ("Properties", V::C(vec![("facing", V::S("north"))]))])),
                one("minecraft:falling_block", "BlockState", V::S("minecraft:gravel")),
                one("minecraft:enderman", "carriedBlockState", V::C(vec![("id", V::S("minecraft:grass_block")), ("properties", V::C(vec![("snowy", V::S("false"))]))])),
            ]),
        )]));
        let t = nbt::read(&bytes).unwrap();
        let mut out = Vec::new();
        for e in t.get("Entities").unwrap().items() {
            being(e, &mut out, 0);
        }
        let states: Vec<Option<(&str, &str)>> = out.iter().map(|b| b.state.as_ref().map(|(n, s)| (n.as_str(), s.as_str()))).collect();
        assert_eq!(states, [Some(("minecraft:anvil", "facing=north")), Some(("minecraft:gravel", "")), Some(("minecraft:grass_block", "snowy=false"))]);
    }

    /// Players of the newest and of older games: how they are turned, what is on them and in their hands; who only watches is
    /// not there. The host of an older world is in level.dat.
    #[test]
    fn players() {
        use crate::world::nbt::write::gzip;
        let dir = crate::testkit::temp("mob-players");
        std::fs::create_dir_all(dir.join("players/data")).unwrap();
        let [new, watches, host] = ["00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002", "00000000-0000-0000-0000-000000000003"];
        let turned = || V::List(6, vec![V::D(90.0), V::D(-20.0)]);
        let trim = || V::C(vec![("material", V::S("minecraft:gold")), ("pattern", V::S("minecraft:coast"))]);
        let write = |uuid: &str, t: V| std::fs::write(dir.join(format!("players/data/{uuid}.dat")), gzip(&file(t))).unwrap();
        write(new, V::C(vec![
            ("Rotation", turned()),
            ("playerGameType", V::I(1)),
            ("SelectedItemSlot", V::I(4)),
            ("Inventory", V::List(10, vec![
                V::C(vec![("Slot", V::B(0)), ("id", V::S("minecraft:dirt")), ("count", V::I(1))]),
                V::C(vec![("Slot", V::B(4)), ("id", V::S("minecraft:diamond_sword")), ("count", V::I(1))]),
            ])),
            ("equipment", V::C(vec![
                ("chest", V::C(vec![("id", V::S("minecraft:elytra"))])),
                ("legs", V::C(vec![("id", V::S("minecraft:diamond_leggings")), ("components", V::C(vec![("minecraft:trim", trim())]))])),
                ("offhand", V::C(vec![("id", V::S("minecraft:shield"))])),
            ])),
        ]));
        write(watches, V::C(vec![("playerGameType", V::I(3))]));
        let old = |slot: i8, id: &'static str| V::C(vec![("Slot", V::B(slot)), ("id", V::S(id)), ("Count", V::B(1)), ("tag", V::C(vec![("Trim", trim())]))]);
        let level = V::C(vec![("Data", V::C(vec![("Player", V::C(vec![
            ("UUID", V::Ints(vec![0, 0, 0, 3])),
            ("Inventory", V::List(10, vec![old(0, "minecraft:bow"), old(103, "minecraft:iron_helmet"), old(100, "minecraft:iron_boots"), old(-106, "minecraft:torch")])),
        ]))]))]);
        std::fs::write(dir.join("level.dat"), gzip(&file(level))).unwrap();
        let of = |uuid: &str| player(&dir, &marks::Player { uuid: uuid.into(), name: "Ann".into(), pos: [1.5, 64.0, -2.5], in_level: uuid == host, ..Default::default() });
        let worn = |b: &Being| b.worn.iter().map(|(slot, s)| format!("{slot} {}", s.id.trim_start_matches("minecraft:"))).collect::<Vec<_>>();
        let gold = Some(["minecraft:gold".to_string(), "minecraft:coast".to_string()]);

        let b = of(new).unwrap();
        assert_eq!((b.at, b.yaw, b.pitch, b.name.as_deref(), b.player.as_deref()), ([1.5, 64.0, -2.5], 90.0, -20.0, Some("Ann"), Some(new)));
        assert_eq!(worn(&b), ["chest elytra", "legs diamond_leggings", "mainhand diamond_sword", "offhand shield"]);
        assert_eq!((&b.worn[0].1.trim, &b.worn[1].1.trim), (&None, &gold));
        let b = of(host).unwrap();
        assert_eq!(worn(&b), ["head iron_helmet", "feet iron_boots", "mainhand bow", "offhand torch"]);
        assert_eq!((b.yaw, &b.worn[0].1.trim), (0.0, &gold));
        assert!(of(watches).is_none() && of("00000000-0000-0000-0000-000000000009").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
