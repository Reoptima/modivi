//! What is drawn of a thing worn: its pictures, by the files the game and its mods keep them in. Since 1.21.2 a file in
//! "equipment" tells the pictures of a set; before, they are found by the set's name. Some mods give theirs a shape of their
//! own ("geo.json") and name it only in their code.

use super::java;
use crate::world::stack::Stack;
use crate::world::textures::Pictures;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// One picture over another: which, and its dye — none where it is not dyed, else its colour with no dye on it (with none
/// of that either, it is there only when dyed).
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub id: String,
    dye: Option<Option<u32>>,
}

/// The colour of leather with no dye.
const LEATHER: u32 = 0xA0_65_40;

impl Layer {
    /// Its colour on `what`, if it is there.
    pub fn color(&self, what: &Stack) -> Option<[u8; 4]> {
        let c = match self.dye {
            None => 0xFF_FFFF,
            Some(plain) => what.dye.or(plain)?,
        };
        Some([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255])
    }
}

/// A set with a shape of its own: its name, the picture's id, the shape's name.
pub struct Own {
    pub set: String,
    pub picture: String,
    pub shape: String,
}

/// What was found, each once.
#[derive(Default)]
pub struct Wear {
    layers: HashMap<String, Arc<Vec<Layer>>>,
    own: HashMap<String, Option<Arc<Own>>>,
    babies: Option<bool>,
}

/// The names a thing's set may have, the longest first: its own id, then less and less of its words.
fn names(path: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(path), |n| n.rsplit_once('_').map(|n| n.0).filter(|n| !n.is_empty()))
}

/// What the game calls a set whose things are named otherwise.
fn called(name: &str) -> &str {
    match name {
        "golden" => "gold",
        "turtle" => "turtle_scute",
        "wolf_armor" => "armadillo_scute",
        n => n,
    }
}

/// The set's name in what is called as the game calls the armour worn at `slot`: "iron" of "iron_helmet" on the head.
fn usual<'a>(path: &'a str, slot: &str) -> Option<&'a str> {
    path.strip_suffix(match slot {
        "head" => "_helmet",
        "chest" => "_chestplate",
        "legs" => "_leggings",
        "feet" => "_boots",
        _ => return None,
    })
}

/// Whether a mod's thing is a block: one on the head is drawn as it is, though a set has its name too.
fn block(p: &mut Pictures, ns: &str, path: &str) -> bool {
    p.has(ns, &format!("assets/{ns}/blockstates/{path}.json"))
}

impl Wear {
    /// The pictures of `what` where it is worn at `slot` as `kind` ("humanoid", "horse_body"), the lowest first.
    pub fn layers(&mut self, p: &mut Pictures, what: &Stack, kind: &str, slot: &str) -> Arc<Vec<Layer>> {
        let key = format!("{kind} {slot} {} {:?}", what.id, what.asset);
        if let Some(l) = self.layers.get(&key) {
            return l.clone();
        }
        let (ns, path) = what.id.split_once(':').unwrap_or(("minecraft", &what.id));
        let found = match &what.asset {
            Some(a) => {
                let (ns, name) = a.split_once(':').unwrap_or(("minecraft", a));
                told(p, ns, name, kind)
            }
            // Not all that has a set's name in its own is armour: a block of diamond, a sword.
            None if kind.starts_with("humanoid") && (if ns == "minecraft" { usual(path, slot).is_none() } else { block(p, ns, path) }) => None,
            None => names(path).find_map(|n| told(p, ns, called(n), kind).or_else(|| old(p, ns, n, kind, usual(path, slot) == Some(n)))),
        };
        let found = Arc::new(found.unwrap_or_default());
        self.layers.insert(key, found.clone());
        found
    }

    /// Whether the game has pictures of its own for what babies wear.
    pub fn babies(&mut self, p: &mut Pictures) -> bool {
        *self.babies.get_or_insert_with(|| told(p, "minecraft", "iron", "humanoid_baby").is_some_and(|l| !l.is_empty()))
    }

    /// The mod's set with a shape of its own that `id` is of.
    pub fn own(&mut self, p: &mut Pictures, id: &str) -> Option<Arc<Own>> {
        let (ns, path) = id.split_once(':').filter(|i| i.0 != "minecraft")?;
        let stem = path.rsplit_once('_')?.0; // all of a set at once
        let key = format!("{ns}:{stem}");
        // (Of the thing itself, not of its set: not kept with it.)
        if block(p, ns, path) {
            return None;
        }
        if let Some(o) = self.own.get(&key) {
            return o.clone();
        }
        let found = own(p, ns, stem).map(Arc::new);
        self.own.insert(key, found.clone());
        found
    }
}

/// What the file of set `name` tells (since 1.21.4; in 1.21.2 it lay with the models): `None` where there is no such file.
fn told(p: &mut Pictures, ns: &str, name: &str, kind: &str) -> Option<Vec<Layer>> {
    let file = ["equipment", "models/equipment"].iter().find_map(|d| p.read(ns, &format!("assets/{ns}/{d}/{name}.json")))?;
    let j: Value = serde_json::from_slice(&file).ok()?;
    let one = |l: &Value| {
        let t = l["texture"].as_str()?;
        let (ns, path) = t.split_once(':').unwrap_or(("minecraft", t));
        let dye = l["dyeable"].is_object().then(|| l["dyeable"]["color_when_undyed"].as_i64().map(|c| c as u32 & 0xFF_FFFF));
        Some(Layer { id: format!("{ns}:entity/equipment/{kind}/{path}"), dye })
    };
    Some(j["layers"][kind].as_array().into_iter().flatten().take(16).filter_map(one).collect())
}

/// The pictures of the games before those files, by the set's name. `usual`: the thing is named as the game's armour is.
fn old(p: &mut Pictures, ns: &str, name: &str, kind: &str, usual: bool) -> Option<Vec<Layer>> {
    let is = |p: &mut Pictures, id: &str| {
        let (ns, path) = id.split_once(':').unwrap_or_default();
        p.has(ns, &format!("assets/{ns}/textures/{path}.png"))
    };
    let set = match name {
        "golden" => "gold",
        n => n,
    };
    let plain = |id: String| Layer { id, dye: None };
    match kind {
        "humanoid" | "humanoid_leggings" => {
            let n = if kind == "humanoid" { 1 } else { 2 };
            let mut found = format!("{ns}:models/armor/{set}_layer_{n}");
            if ns == "minecraft" || !is(p, &found) {
                // The game's own, and those of mods that keep theirs among them: only what is named as armour is.
                found = format!("minecraft:models/armor/{set}_layer_{n}");
                if !usual || !is(p, &found) {
                    return None;
                }
            }
            // One with a second picture is dyed, all but that.
            let over = format!("{found}_overlay");
            Some(if is(p, &over) { vec![Layer { id: found, dye: Some(Some(LEATHER)) }, plain(over)] } else { vec![plain(found)] })
        }
        "horse_body" => {
            let id = format!("{ns}:entity/horse/armor/horse_armor_{set}");
            is(p, &id).then(|| vec![Layer { id, dye: (set == "leather").then_some(Some(LEATHER)) }])
        }
        "llama_body" => Some(format!("{ns}:entity/llama/decor/{set}")).filter(|id| is(p, id)).map(|id| vec![plain(id)]),
        "wolf_body" => {
            let id = format!("{ns}:entity/wolf/{set}");
            is(p, &id).then(|| vec![plain(id.clone()), Layer { id: format!("{id}_overlay"), dye: Some(None) }])
        }
        "wings" => Some(format!("{ns}:entity/{set}")).filter(|id| set.ends_with("elytra") && is(p, id)).map(|id| vec![plain(id)]),
        k => {
            let mob = k.strip_suffix("_saddle")?;
            Some(format!("{ns}:entity/{mob}/{mob}_saddle")).filter(|id| set == "saddle" && is(p, id)).map(|id| vec![plain(id)])
        }
    }
}

/// The picture and the shape of the set named `stem`: a picture among the mod's armour, and the shape named as it is or the
/// one its code names with it. Where that is not certain, none: another's shape would be worse than nothing.
fn own(p: &mut Pictures, ns: &str, stem: &str) -> Option<Own> {
    let (root, end) = (format!("assets/{ns}/"), ".geo.json");
    let files = p.files(ns, "");
    let last = |f: &str| f.rsplit('/').next().unwrap_or_default().to_string();
    let shapes: HashSet<String> = files.iter().filter(|f| f.starts_with(&root)).filter_map(|f| f.strip_suffix(end)).map(last).collect();
    if shapes.is_empty() {
        return None;
    }
    let pictures: Vec<&str> = files.iter().filter_map(|f| f.strip_prefix(&root)?.strip_prefix("textures/")?.strip_suffix(".png")).filter(|f| f.rsplit_once('/').is_some_and(|d| d.0.contains("armor") || d.0.contains("armour"))).collect();
    let (set, picture) = names(stem).flat_map(|n| [n.to_string(), format!("{n}_armor")]).find_map(|n| pictures.iter().find(|f| last(f) == n).map(|f| (n, f.to_string())))?;
    let shape = if shapes.contains(&set) {
        set.clone()
    } else {
        // Its code: of the classes that tell of armour, those that draw it first.
        let mut classes: Vec<&String> = files.iter().filter(|f| f.ends_with(".class") && f.to_ascii_lowercase().contains("armor")).collect();
        classes.sort_by_key(|f| !(f.contains("Render") || f.contains("Model")));
        classes.into_iter().take(400).find_map(|f| java::beside(&p.read(ns, f)?, &set, &shapes))?
    };
    Some(Own { set, picture: format!("{ns}:{picture}"), shape })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::mob::being::Being;
    use crate::world::mob::place::tests::shape;
    use crate::world::mob::place::{SHINES, Things, make};
    use crate::world::mob::shapes::Shapes;
    use crate::world::textures::tests::png;

    #[test]
    fn a_things_set() {
        assert_eq!(names("netherite_assassin_armor_head").collect::<Vec<_>>(), ["netherite_assassin_armor_head", "netherite_assassin_armor", "netherite_assassin", "netherite"]);
        assert_eq!(names("elytra").collect::<Vec<_>>(), ["elytra"]);
        let (dyed, plain) = (Stack { dye: Some(0x01_02_03), ..Default::default() }, Stack::default());
        let color = |dye, what| Layer { id: String::new(), dye }.color(what);
        assert_eq!([color(None, &dyed), color(Some(Some(LEATHER)), &plain), color(Some(Some(LEATHER)), &dyed), color(Some(None), &plain)], [Some([255; 4]), Some([0xA0, 0x65, 0x40, 255]), Some([1, 2, 3, 255]), None]);
    }

    /// A class file: its methods, each with the strings it says and the methods of the class it calls.
    fn class(methods: &[(&str, &[&str], &[&str])]) -> Vec<u8> {
        let mut pool: Vec<Vec<u8>> = Vec::new();
        let mut put = |c: Vec<u8>| {
            pool.push(c);
            pool.len() as u16
        };
        let text = |t: &str| [&[1u8][..], &(t.len() as u16).to_be_bytes(), t.as_bytes()].concat();
        let two = |tag: u8, a: u16, b: u16| [&[tag][..], &a.to_be_bytes(), &b.to_be_bytes()].concat();
        let one = |tag: u8, a: u16| [&[tag][..], &a.to_be_bytes()].concat();
        let t = put(text("T"));
        let (this, desc, code) = (put(one(7, t)), put(text("()V")), put(text("Code")));
        let mut body = Vec::new();
        for (name, says, calls) in methods {
            let mut ops = vec![0xaa, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 20]; // a switch of one: stepped over whole
            for s in *says {
                let s = put(text(s));
                ops.extend([&[0x13][..], &put(one(8, s)).to_be_bytes()].concat());
            }
            for c in *calls {
                let c = put(text(c));
                let named = put(two(12, c, desc));
                ops.extend([&[0xb8][..], &put(two(10, this, named)).to_be_bytes()].concat());
            }
            ops.push(0xb1);
            body.extend([&[0, 9][..], &put(text(name)).to_be_bytes(), &desc.to_be_bytes(), &[0, 1], &code.to_be_bytes()].concat());
            body.extend((ops.len() as u32 + 12).to_be_bytes());
            body.extend([0, 8, 0, 8]);
            body.extend((ops.len() as u32).to_be_bytes());
            body.extend(ops);
            body.extend([0; 4]);
        }
        let head = [&[0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65][..], &(pool.len() as u16 + 1).to_be_bytes(), &pool.concat(), &[0, 1], &this.to_be_bytes(), &[0; 6], &(methods.len() as u16).to_be_bytes()].concat();
        [head, body, vec![0, 0]].concat()
    }

    /// Which shape a set has, as mods' code tells it.
    #[test]
    fn what_the_code_names_beside_a_set() {
        let shapes: HashSet<String> = ["robes", "plate"].map(String::from).into();
        let of = |c: &[u8], set: &str| java::beside(c, set, &shapes);
        let one = class(&[("a", &["geo/robes.geo.json"], &[]), ("b", &["textures/armor/night.png"], &[])]);
        assert_eq!((of(&one, "night"), of(&one, "day")), (Some("robes".into()), None), "the only one it has");
        let many = class(&[("a", &["robes", "night"], &[]), ("b", &["plate", "day"], &[]), ("c", &["dusk"], &["d"]), ("d", &["plate"], &[]), ("e", &["dawn"], &[]), ("f", &["noon", "robes", "plate"], &[])]);
        assert_eq!(["night", "day", "dusk", "dawn", "noon"].map(|s| of(&many, s)), [Some("robes".into()), Some("plate".into()), Some("plate".into()), None, None]);
        assert_eq!(of(&many[..many.len() / 2], "night"), None, "broken");
    }

    const FACE: usize = 68; // as `place` writes them

    fn someone(id: &str, worn: &[(&str, Stack)]) -> Being {
        Being { id: id.into(), at: [8.0, 64.0, 8.0], player: Some("00000000-0000-0000-0000-000000000000".into()), worn: worn.iter().map(|(k, s)| (k.to_string(), s.clone())).collect(), ..Default::default() }
    }

    fn thing(id: &str) -> Stack {
        Stack { id: id.into(), ..Default::default() }
    }

    fn colors(t: &Things) -> Vec<[u8; 4]> {
        t.faces.chunks(FACE).map(|f| f[60..64].try_into().unwrap()).collect()
    }

    /// A mod's armour with a shape of its own: each piece on the part it goes with, turned as that is; glowing where its
    /// picture says so; one whose shape is not told is not drawn.
    #[test]
    fn shapes_of_their_own() {
        let person = shape(&[("head", [0.0; 3], [-4.0, -8.0, -4.0], [8.0; 3]), ("right_arm", [-5.0, 2.0, 0.0], [-3.0, -2.0, -2.0], [4.0, 12.0, 4.0]), ("right_leg", [-2.0, 12.0, 0.0], [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0])]);
        let shapes: Shapes = [("player_slim#main".to_string(), person.clone()), ("zombie_baby#main".to_string(), person)].into();
        let bone = |name: &str, on: &str, pivot: [i32; 3], at: [i32; 3]| format!(r#"{{"name":"biped{name}","pivot":{pivot:?}}},{{"name":"armor{on}","parent":"biped{name}","pivot":{pivot:?},"cubes":[{{"origin":{at:?},"size":[2,2,2],"uv":[0,0]}}]}}"#);
        let bones = [bone("Head", "Head", [0, 24, 0], [-1, 33, -1]), bone("RightArm", "RightArm", [-5, 22, 0], [-9, 11, -1]), bone("RightLeg", "RightBoot", [-2, 12, 0], [-3, -1, -1])].join(",");
        let geo = format!(r#"{{"minecraft:geometry":[{{"description":{{"texture_width":16,"texture_height":16}},"bones":[{bones}]}}]}}"#);
        let dir = crate::testkit::temp("mob-own-armour");
        let (game, m) = (dir.join("game.jar"), dir.join("m.jar"));
        let px = png(16, 16, |_, _| [9, 9, 9, 255]);
        std::fs::write(&game, crate::testkit::jar(&[("assets/minecraft/textures/entity/player/slim/alex.png", &px), ("assets/minecraft/textures/entity/zombie/zombie_baby.png", &px)])).unwrap();
        std::fs::write(&m, crate::testkit::jar(&[
            ("assets/m/geo/robes.geo.json", geo.as_bytes()), ("assets/m/geo/plate.geo.json", geo.as_bytes()),
            ("assets/m/textures/armor/night_robe.png", &px), ("assets/m/textures/armor/night_robe_glowmask.png", &px), ("assets/m/textures/armor/plate.png", &px), ("assets/m/textures/armor/odd_robe.png", &px),
            ("m/client/RobeArmorRenderer.class", &class(&[("night", &["robes", "night_robe"], &[])])),
        ])).unwrap();
        let mut p = Pictures::new(Some(&game), &HashMap::from([("m".to_string(), vec![m])]));
        let mut made = |b: Being| make(vec![b], &mut p, &shapes, &|_| 0xF0, [0.0; 3]);
        let bare = made(someone("minecraft:player", &[]));
        let mut with = |slot, id| made(someone("minecraft:player", &[(slot, thing(id))]));
        let more = |t: &Things| t.faces.len() / FACE - bare.faces.len() / FACE;
        let (was, hood, robe, shoes) = (&bare.list[0], with("head", "m:night_robe_hood"), with("chest", "m:night_robe_tunic"), with("feet", "m:night_robe_shoes"));
        assert_eq!([&hood, &robe, &shoes].map(more), [12, 12, 12], "a box each, and once more where it glows");
        assert!(hood.faces.chunks(FACE).filter(|f| f[66] == SHINES).count() == 6);
        // Over the head; beside the right arm, which is in the west of who looks south; under the foot.
        assert!((hood.list[0].hi[1] - was.hi[1] - 3.0 / 17.066).abs() < 0.01 && hood.list[0].lo == was.lo, "{:?} {:?}", hood.list[0].hi, was.hi);
        assert!(robe.list[0].lo[0] < was.lo[0] - 0.03 && robe.list[0].hi == was.hi, "{:?} {:?}", robe.list[0].lo, was.lo);
        assert!(shoes.list[0].lo[1] < was.lo[1] - 0.03 && shoes.list[0].hi == was.hi);
        assert_eq!([with("head", "m:plate_helm"), with("head", "m:odd_robe_hood"), with("head", "m:other_hood")].map(|t| more(&t)), [6, 0, 0], "named as its shape; told by nothing; not there");
        // With the head down it goes forward, to the south.
        let mut down = someone("minecraft:player", &[("head", thing("m:night_robe_hood"))]);
        down.pitch = 80.0;
        assert!(made(down).list[0].hi[2] > hood.list[0].hi[2] + 0.4);
        // It is made for the grown.
        let baby = |worn: &[(&str, Stack)]| Being { baby: true, ..someone("minecraft:zombie", worn) };
        assert_eq!(made(baby(&[("head", thing("m:night_robe_hood"))])).faces.len(), made(baby(&[])).faces.len());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// What a set's file tells: several pictures, one dyed; babies' own; the name a thing itself gives. A turtle's shell, in
    /// the new games and the old; animals' armour.
    #[test]
    fn sets_by_their_files() {
        let head = shape(&[("head", [0.0; 3], [-4.0, -8.0, -4.0], [8.0; 3])]);
        let names = ["player_slim#main", "player#helmet", "zombie_baby#main", "zombie_baby#helmet", "wolf#main", "wolf_armor#main", "happy_ghast#main", "happy_ghast_harness#main", "nautilus#main", "nautilus_armor#main", "nautilus#saddle", "llama#main", "llama#decor"];
        let shapes: Shapes = names.map(|n| (n.to_string(), head.clone())).into();
        let dir = crate::testkit::temp("mob-equipment");
        let (new, old, m) = (dir.join("new.jar"), dir.join("old.jar"), dir.join("m.jar"));
        let px = |n: u8| png(16, 16, move |_, _| [n, 9, 9, 255]);
        let set = |layers: &str| format!(r#"{{"layers":{{{layers}}}}}"#).into_bytes();
        let one = |kind: &str, name: &str| format!(r#""{kind}":[{{"texture":"minecraft:{name}"}}]"#);
        let whose = ["player/slim/alex", "zombie/zombie_baby", "wolf/wolf", "ghast/happy_ghast", "nautilus/nautilus", "llama/creamy"].map(|n| (format!("assets/minecraft/textures/entity/{n}.png"), px(1)));
        let write = |jar: &std::path::Path, more: Vec<(String, Vec<u8>)>| {
            let all: Vec<(&str, &[u8])> = whose.iter().chain(&more).map(|(n, b)| (n.as_str(), b.as_slice())).collect();
            std::fs::write(jar, crate::testkit::jar(&all)).unwrap();
        };
        let tex = |t: &str, n| (format!("assets/minecraft/textures/entity/equipment/{t}.png"), px(n));
        let eq = |t: &str, b| (format!("assets/minecraft/equipment/{t}.json"), b);
        write(&new, vec![
            eq("iron", set(&[one("humanoid", "iron"), one("humanoid_baby", "iron"), one("nautilus_body", "iron")].join(","))), tex("humanoid/iron", 2), tex("humanoid_baby/iron", 3), tex("nautilus_body/iron", 4),
            eq("turtle_scute", set(&one("humanoid", "turtle_scute"))), tex("humanoid/turtle_scute", 5),
            eq("armadillo_scute", set(r#""wolf_body":[{"texture":"minecraft:a"},{"dyeable":{},"texture":"minecraft:b"}]"#)), tex("wolf_body/a", 6), tex("wolf_body/b", 7),
            eq("red_harness", set(&one("happy_ghast_body", "red"))), tex("happy_ghast_body/red", 8),
            eq("saddle", set(&one("nautilus_saddle", "saddle"))), tex("nautilus_saddle/saddle", 9),
        ]);
        write(&old, ["turtle_layer_1", "leather_layer_1", "leather_layer_1_overlay", "moss_layer_1", "dragon_layer_1"].map(|n| (format!("assets/minecraft/textures/models/armor/{n}.png"), px(10))).into_iter().chain([("assets/minecraft/textures/entity/llama/decor/trader_llama.png".to_string(), px(11))]).collect());
        std::fs::write(&m, crate::testkit::jar(&[
            ("assets/m/equipment/silk.json", &set(r#""humanoid":[{"texture":"m:silk","dyeable":{"color_when_undyed":-16777215}},{"texture":"m:silk_trim"}]"#)),
            ("assets/m/blockstates/silk_block.json", b"{}"), ("assets/m/geo/silk.geo.json", b"{}"), ("assets/m/textures/armor/silk.png", &px(22)),
            ("assets/m/textures/entity/equipment/humanoid/silk.png", &px(20)), ("assets/m/textures/entity/equipment/humanoid/silk_trim.png", &px(21)),
        ])).unwrap();
        let mods = HashMap::from([("m".to_string(), vec![m])]);
        let (mut new, mut old) = (Pictures::new(Some(&new), &mods), Pictures::new(Some(&old), &mods));
        let run = |p: &mut Pictures, b: Being| {
            let bare = make(vec![Being { worn: Vec::new(), ..b.clone() }], p, &shapes, &|_| 0xF0, [0.0; 3]).faces.len() / FACE;
            let t = make(vec![b], p, &shapes, &|_| 0xF0, [0.0; 3]);
            let pictures: Vec<u8> = (2..30).filter(|n| t.sheet.as_chunks::<4>().0.contains(&[*n, 9, 9, 255])).collect();
            (pictures, colors(&t)[bare..].iter().step_by(6).copied().collect::<Vec<_>>())
        };
        let white = [255u8; 4];
        let on = |id: &str, slot: &str, s: Stack| someone(&format!("minecraft:{id}"), &[(slot, s)]);
        let dyed = |id: &str| Stack { dye: Some(0x0A_0B_0C), ..thing(id) };
        assert_eq!(run(&mut new, on("player", "head", thing("m:silk_hood"))), (vec![20, 21], vec![[0, 0, 1, 255], white]));
        assert_eq!(run(&mut new, on("player", "head", dyed("m:silk_hood"))), (vec![20, 21], vec![[10, 11, 12, 255], white]));
        assert_eq!(run(&mut new, on("player", "head", Stack { asset: Some("m:silk".into()), ..thing("minecraft:stick") })).0, [20, 21], "as the thing itself says");
        assert_eq!(run(&mut new, on("player", "head", thing("minecraft:turtle_helmet"))), (vec![5], vec![white]));
        assert_eq!(run(&mut new, on("player", "head", thing("minecraft:iron_helmet"))).0, [2]);
        // What only has a set's name in its own is not that set, nor is a piece for another place.
        for id in ["minecraft:iron_block", "minecraft:iron_sword", "minecraft:turtle_egg", "minecraft:iron_chestplate", "m:silk_block"] {
            let mut w = Wear::default();
            assert!(w.layers(&mut new, &thing(id), "humanoid", "head").is_empty() && w.own(&mut new, id).is_none(), "{id}");
        }
        assert_eq!(run(&mut new, Being { baby: true, ..on("zombie", "head", thing("minecraft:iron_helmet")) }).0, [3], "a baby's own");
        assert_eq!(run(&mut new, Being { baby: true, ..on("zombie", "head", thing("m:silk_hood")) }).0, [0u8; 0], "none for babies: as in the game");
        assert_eq!(run(&mut new, on("wolf", "body", thing("minecraft:wolf_armor"))), (vec![6], vec![white]));
        assert_eq!(run(&mut new, on("wolf", "body", dyed("minecraft:wolf_armor"))), (vec![6, 7], vec![white, [10, 11, 12, 255]]));
        assert_eq!(run(&mut new, on("happy_ghast", "body", thing("minecraft:red_harness"))).0, [8]);
        assert_eq!(run(&mut new, on("nautilus", "body", thing("minecraft:iron_nautilus_armor"))).0, [4]);
        assert_eq!(run(&mut new, on("nautilus", "saddle", thing("minecraft:saddle"))).0, [9]);
        // Before there were such files.
        let leather = run(&mut old, on("player", "head", thing("minecraft:leather_helmet"))).1;
        assert_eq!(leather, [[0xA0, 0x65, 0x40, 255], white]);
        for (id, n) in [("minecraft:turtle_helmet", 1), ("m:moss_helmet", 1), ("minecraft:dragon_head", 0), ("m:moss_hat", 0)] {
            assert_eq!(run(&mut old, on("player", "head", thing(id))).1.len(), n, "{id}");
        }
        assert_eq!(run(&mut old, Being { baby: true, ..on("zombie", "head", thing("minecraft:turtle_helmet")) }).1.len(), 1, "the same pictures");
        assert_eq!(run(&mut old, someone("minecraft:trader_llama", &[])).0, [11], "the traders' own rug");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// All that can be worn, on all that wear it: the real game's (`MODIVI_JAR`) and its mods' (`MODIVI_MODS`: a folder of
    /// them), as their tags list it. Prints what gives not one face.
    #[test]
    #[ignore]
    fn all_that_is_worn() {
        use crate::game::jar::{entry, json, open_jar};
        let game = std::path::PathBuf::from(std::env::var("MODIVI_JAR").unwrap());
        let shapes = crate::world::mob::shapes::read(&mut open_jar(&game).unwrap());
        let mut jars = vec![game.clone()];
        jars.extend(std::env::var("MODIVI_MODS").ok().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "jar")));
        let mut mods: HashMap<String, Vec<std::path::PathBuf>> = HashMap::new();
        let mut worn: std::collections::BTreeSet<(&str, String)> = Default::default();
        let mut gear: Vec<String> = Vec::new();
        for path in &jars {
            let Some(mut jar) = open_jar(path) else { continue };
            let names: Vec<String> = jar.file_names().flatten().map(|n| n.into_owned()).collect();
            if *path != game {
                let spaces: HashSet<&str> = names.iter().filter_map(|n| n.strip_prefix("assets/")?.split_once('/')).map(|n| n.0).collect();
                spaces.into_iter().for_each(|ns| mods.entry(ns.to_string()).or_default().push(path.clone()));
            } else {
                gear = names.iter().filter_map(|n| n.strip_prefix("assets/minecraft/items/")?.strip_suffix(".json")).map(str::to_string).collect();
            }
            for (slot, tag) in [("head", "head_armor"), ("chest", "chest_armor"), ("legs", "leg_armor"), ("feet", "foot_armor")] {
                for dir in ["item", "items"] {
                    let list = entry(&mut jar, &format!("data/minecraft/tags/{dir}/{tag}.json")).and_then(|b| json(&b));
                    for v in list.iter().flat_map(|j| j["values"].as_array().into_iter().flatten()) {
                        if let Some(id) = v.as_str().or(v["id"].as_str()).filter(|i| !i.starts_with('#')) {
                            worn.insert((slot, if id.contains(':') { id.to_string() } else { format!("minecraft:{id}") }));
                        }
                    }
                }
            }
        }
        let mut p = Pictures::new(Some(&game), &mods);
        // And what is not armour of a place is not drawn as armour there.
        let mut wear = Wear::default();
        let wrong: Vec<String> = gear.iter().flat_map(|g| ["head", "chest", "legs", "feet"].map(|slot| (slot, format!("minecraft:{g}")))).filter(|w| !worn.contains(w)).filter(|(slot, id)| ["humanoid", "humanoid_leggings", "humanoid_baby"].iter().any(|k| !wear.layers(&mut p, &thing(id), k, slot).is_empty())).map(|w| format!("{} at {}", w.1, w.0)).collect();
        println!("of the game's {} things, armour where it is not: {} {}", gear.len(), wrong.len(), wrong.join(", "));
        assert!(wrong.is_empty() && !gear.is_empty());
        let mut count = |b: &Being| make(vec![b.clone()], &mut p, &shapes, &|_| 0xF0, [0.0; 3]).faces.len() / FACE;
        let small = |mut b: Being| {
            (b.is.small, b.baby) = (b.id.ends_with("stand"), !b.id.ends_with("stand"));
            b
        };
        let who = [someone("minecraft:player", &[]), someone("minecraft:armor_stand", &[]), small(someone("minecraft:armor_stand", &[])), someone("minecraft:zombie", &[]), someone("minecraft:piglin", &[]), small(someone("minecraft:zombie", &[]))];
        for b in &who {
            let bare = count(b);
            let none: Vec<&str> = worn.iter().filter(|(slot, id)| count(&Being { worn: vec![(slot.to_string(), thing(id))], ..b.clone() }) <= bare).map(|w| w.1.as_str()).collect();
            println!("{} {}: {bare} faces bare; of {} worn not drawn {}: {}", b.id, if b.baby || b.is.small { "small" } else { "grown" }, worn.len(), none.len(), none.join(" "));
        }
        let block = ["carved_pumpkin", "skeleton_skull", "player_head", "dragon_head", "piglin_head"].map(|h| count(&someone("minecraft:player", &[("head", thing(&format!("minecraft:{h}")))])) - count(&who[0]));
        println!("on the head as blocks: {block:?}; elytra {}", count(&someone("minecraft:player", &[("chest", thing("minecraft:elytra"))])) - count(&who[0]));
        let mut all = 0;
        for (mob, slot, end) in [("horse", "body", "_horse_armor"), ("zombie_horse", "body", "_horse_armor"), ("wolf", "body", "wolf_armor"), ("happy_ghast", "body", "_harness"), ("nautilus", "body", "_nautilus_armor"), ("zombie_nautilus", "body", "_nautilus_armor"), ("llama", "body", "_carpet"), ("trader_llama", "body", "_carpet")].into_iter()
            .chain(["pig", "strider", "horse", "donkey", "mule", "zombie_horse", "skeleton_horse", "camel", "camel_husk", "nautilus", "zombie_nautilus"].map(|m| (m, "saddle", "saddle")))
        {
            let bare = Being { id: format!("minecraft:{mob}"), at: [8.0, 64.0, 8.0], ..Default::default() };
            let was = count(&bare);
            for id in gear.iter().filter(|g| g.ends_with(end) && !g.contains("moss")) {
                all += 1;
                let id = format!("minecraft:{id}");
                // The traders' has a rug as it is.
                let least = if mob == "trader_llama" { was } else { was + 1 };
                let n = count(&Being { worn: vec![(slot.into(), thing(&id))], ..bare.clone() });
                if was == 0 || n < least {
                    println!("not drawn: {id} on {mob} ({was} bare, {n} with it)");
                }
            }
        }
        println!("{all} things of animals");
    }
}
