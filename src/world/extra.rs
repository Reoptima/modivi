//! Slots that mods add to the player's own (Trinkets; Curios and Accessories by what they save): which there are, where on
//! the body each is, what it is called and looks like while empty. Trinkets has them in data files — its own, other mods' and
//! datapacks' (`data/trinkets/slots/<group>/<slot>.json`), and says who has them (`data/trinkets/entities/*.json`).

use super::draw::Colors;
use crate::game::jar::{self, entry, open_jar};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Where on the body a slot is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Head,
    Chest,
    Legs,
    Feet,
    Offhand,
    Hand,
    Other,
}

/// A slot (or a few alike) mods add to the player's.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub key: String, // "chest/necklace"
    pub place: Place,
    pub count: usize,
    pub icon: String, // its picture while empty ("trinkets:container/slots/necklace")
    pub name: Option<String>,
    order: (i64, i64),
}

/// The files of Trinkets' slots in a jar or a datapack: ("slots", "chest/necklace") of "data/trinkets/slots/chest/necklace.json"
/// (in a pack inside a jar, too).
fn file_of(path: &str) -> Option<(&str, &str)> {
    let at = path.find("data/trinkets/").filter(|&at| at == 0 || path[..at].ends_with('/'))?;
    let (kind, rest) = path[at + "data/trinkets/".len()..].split_once('/')?;
    let name = rest.strip_suffix(".json")?;
    matches!((kind, name.matches('/').count()), ("slots", 1) | ("entities", _)).then_some((kind, name))
}

/// The slots a player has, by these files (kind, name, what is in it), in the mod's order.
fn slots(files: &[(String, String, Value)]) -> Vec<Slot> {
    let mut groups: HashMap<&str, (i64, Option<i64>)> = HashMap::new();
    let mut all: BTreeMap<&str, (i64, i64, String)> = BTreeMap::new(); // order, amount, icon
    let mut has: HashSet<&str> = HashSet::new();
    for (kind, name, v) in files {
        let int = |k: &str| v[k].as_i64();
        match (kind.as_str(), name.split_once('/')) {
            ("slots", Some((group, "group"))) => {
                let g = groups.entry(group).or_default();
                (g.0, g.1) = (int("order").unwrap_or(g.0), int("slot_id").filter(|n| *n >= 0).or(g.1));
            }
            ("slots", Some(_)) => {
                let s = all.entry(name).or_insert((0, 1, String::new()));
                (s.0, s.1) = (int("order").unwrap_or(s.0), int("amount").unwrap_or(s.1).max(s.1));
                if let Some(i) = v["icon"].as_str() {
                    s.2 = i.to_string();
                }
            }
            _ => {
                let text = |k: &str| v[k].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();
                if text("entities").iter().any(|e| matches!(*e, "player" | "minecraft:player")) {
                    has.extend(text("slots"));
                }
            }
        }
    }
    let mut out: Vec<Slot> = all
        .into_iter()
        .filter(|(key, _)| has.contains(key))
        .map(|(key, (order, count, icon))| {
            let group = key.split('/').next().unwrap_or("");
            let (first, at) = groups.get(group).copied().unwrap_or_default();
            let place = match at {
                Some(5) => Place::Head,
                Some(6) => Place::Chest,
                Some(7) => Place::Legs,
                Some(8) => Place::Feet,
                Some(45) => Place::Offhand,
                _ => place(key),
            };
            Slot { key: key.to_string(), place, count: count.clamp(0, 64) as usize, icon, name: None, order: (first, order) }
        })
        .collect();
    out.sort_by(|a, b| (a.order, &a.key).cmp(&(b.order, &b.key)));
    out
}

/// Where a slot is, by its name: "chest/necklace" of Trinkets, "ring" of Curios.
pub fn place(key: &str) -> Place {
    let by = |n: &str| match n {
        "head" | "hat" | "face" | "helmet" | "mask" | "eyes" => Some(Place::Head),
        "chest" | "necklace" | "back" | "cape" | "body" | "torso" | "shoulder" => Some(Place::Chest),
        "legs" | "belt" | "waist" => Some(Place::Legs),
        "feet" | "shoes" | "aglet" | "anklet" | "boots" => Some(Place::Feet),
        "offhand" => Some(Place::Offhand),
        "hand" | "hands" | "ring" | "bracelet" | "glove" | "gloves" | "wrist" => Some(Place::Hand),
        _ => None,
    };
    key.split('/').find_map(by).unwrap_or(Place::Other)
}

/// The slots mods and the world's datapacks give the player, with their names in the game's language `code`.
pub fn read(colors: &Colors, world: &Path, code: &str) -> Vec<Slot> {
    let mods = colors.jars().1;
    if !mods.contains_key("trinkets") && !world.join("datapacks").is_dir() {
        return Vec::new();
    }
    let mut jars: Vec<&PathBuf> = mods.values().flatten().collect();
    jars.sort();
    jars.dedup();
    let packs: Vec<PathBuf> = std::fs::read_dir(world.join("datapacks")).into_iter().flatten().flatten().map(|e| e.path()).collect();
    let mut files = Vec::new();
    for path in jars.into_iter().chain(&packs) {
        if path.is_dir() {
            of_folder(&path.join("data/trinkets"), &mut files);
        } else if let Some(mut zip) = open_jar(path) {
            let had = files.len();
            of_zip(&mut zip, &mut files);
            // Trinkets itself may be packed in a mod that needs it.
            if files.len() == had && mods.get("trinkets").is_some_and(|l| l.contains(path)) {
                jar::packed(&mut zip, &|n| file_of(n).is_some(), 0).iter_mut().for_each(|z| of_zip(z, &mut files));
            }
        }
    }
    let mut out = slots(&files);
    let keys: HashSet<String> = out.iter().map(|s| word(&s.key)).collect();
    let words = colors.words_of_any(code, &keys);
    for s in &mut out {
        s.name = words.get(&word(&s.key)).cloned();
    }
    out
}

/// The files of slots in a jar or a datapack's zip.
fn of_zip<R: std::io::Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, files: &mut Vec<(String, String, Value)>) {
    let names: Vec<(String, String, String)> = zip.file_names().flatten().filter_map(|n| file_of(&n).map(|(k, name)| (n.to_string(), k.to_string(), name.to_string()))).collect();
    files.extend(names.into_iter().filter_map(|(path, kind, name)| Some((kind, name, jar::json(&entry(zip, &path)?)?))));
}

/// The same files of a datapack that is a folder.
fn of_folder(dir: &Path, files: &mut Vec<(String, String, Value)>) {
    let mut left = vec![dir.to_path_buf()];
    while let Some(d) = left.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten().take(512) {
            let p = e.path();
            // Not into a link: it may lead back here.
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                left.push(p);
            } else if let Ok(rel) = p.strip_prefix(dir)
                && let Some((kind, name)) = file_of(&format!("data/trinkets/{}", rel.to_string_lossy().replace('\\', "/")))
                && let Some(v) = std::fs::read(&p).ok().and_then(|b| jar::json(&b))
            {
                files.push((kind.to_string(), name.to_string(), v));
            }
        }
    }
}

/// The word Trinkets names a slot by in language files.
fn word(key: &str) -> String {
    format!("trinkets.slot.{}", key.replace('/', "."))
}

/// What the other mods with slots name one by, and its picture while empty.
pub fn other(of: &str, key: &str) -> Option<(String, String)> {
    let last = key.rsplit('/').next().unwrap_or(key);
    match of {
        "trinkets" => Some((word(key), format!("trinkets:container/slots/{last}"))),
        "curios" => Some((format!("curios.identifier.{last}"), format!("curios:slot/empty_{last}_slot"))),
        "accessories" => Some((format!("accessories.slot.{last}"), format!("accessories:gui/slot/{last}"))),
        _ => None,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn slot(key: &str, place: Place, count: usize) -> Slot {
        Slot { key: key.into(), place, count, icon: String::new(), name: None, order: (0, 0) }
    }

    /// Trinkets' slots: those the player has, in order, each by its group's place; a file of a pack inside a jar.
    #[test]
    fn slots_of_trinkets() {
        let at = |p: &str, v: Value| file_of(p).map(|(k, n)| (k.to_string(), n.to_string(), v));
        let files: Vec<_> = [
            at("data/trinkets/slots/chest/group.json", json!({"slot_id": 6, "order": -1300})),
            at("data/trinkets/slots/head/group.json", json!({"slot_id": 5, "order": -1400})),
            at("data/trinkets/slots/chest/cape.json", json!({"icon": "trinkets:container/slots/cape", "order": -256})),
            at("data/trinkets/slots/chest/necklace.json", json!({"icon": "trinkets:container/slots/necklace", "order": -1024})),
            at("data/trinkets/slots/head/hat.json", json!({"order": 0})),
            at("data/trinkets/slots/legs/belt.json", json!({})),
            at("resourcepacks/compat/data/trinkets/slots/spell/book.json", json!({"icon": "m:book", "amount": 2})),
            at("resourcepacks/compat/data/trinkets/entities/m.json", json!({"entities": ["player"], "slots": ["spell/book", "chest/necklace", "chest/cape"]})),
            at("data/trinkets/entities/pigs.json", json!({"entities": ["pig"], "slots": ["head/hat"]})),
        ]
        .into_iter()
        .flatten()
        .collect();
        assert_eq!(files.len(), 9);
        let l = slots(&files);
        assert_eq!(l.iter().map(|s| (s.key.as_str(), s.place, s.count)).collect::<Vec<_>>(), [("chest/necklace", Place::Chest, 1), ("chest/cape", Place::Chest, 1), ("spell/book", Place::Other, 2)]);
        assert!(file_of("data/trinkets/tags/item/hand/ring.json").is_none() && file_of("mydata/trinkets/slots/a/b.json").is_none());
        assert_eq!((place("hand/ring"), place("charm"), place("belt")), (Place::Hand, Place::Other, Place::Legs));
    }
}
