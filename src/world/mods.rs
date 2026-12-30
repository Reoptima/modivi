//! What each world remembers about mods. Fabric API (on 26.3 and newer) writes into every world a list of
//! what mods added to the game: `<world>/data/fabric/registry_entries.dat`. Forge keeps such lists in the
//! world's `level.dat` (its `fml` part); NeoForge keeps there only which mods were loaded. They are written
//! anew each time the world is saved, with what the game had then. A world opened without a mod loses
//! everything of that mod in it, for good, and the list forgets the mod; so Modivi says so before that can happen.

use crate::game::changes::{Batch, Undo, What};
use crate::game::model::{Item, Kind, Report};
use crate::world::nbt::{self, Tag};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

/// The lists whose loss shows in a world: what is built, carried, and alive.
const THINGS: [&str; 3] = ["block", "item", "entity_type"];

/// The biggest unpacked level.dat or list that is read.
const LIMIT: u64 = 32 << 20;

/// Namespaces of the game and the loaders themselves: not mods that could be missing.
const GAME: &[&str] = &["minecraft", "forge", "neoforge"];

/// What the NeoForge worlds were found to hold, by world: (when it was last saved, the namespaces). A mod's
/// file that is gone can no longer be looked into, but its things stay in the world until it is played again.
type Memory = HashMap<String, (u64, Vec<String>)>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct World {
    pub name: String,      // its folder in saves/
    pub title: String,     // its name in the game (level.dat's `LevelName`); empty: none
    pub mods: Vec<String>, // namespaces with blocks, items or creatures in its list ("mcwfurnitures")
    pub known: bool,       // it keeps such a list, so `mods` can be trusted
    pub played: u64,       // when it was last saved (its level.dat), in seconds since 1970
    pub picture: Vec<[u8; 3]>, // its icon.png as BLOCKS × BLOCKS colours (only the last played); empty: none
}

impl World {
    /// Its name as the game's list shows it: the one in the game (renamed there or not), else its folder's.
    pub fn shown(&self) -> &str {
        if self.title.trim().is_empty() { &self.name } else { self.title.trim() }
    }
}

/// A world's name in the game, from its level.dat (unpacked): `Data.LevelName`.
pub(super) fn level_name(b: &[u8]) -> Option<String> {
    let root = nbt::read_some(b, |n| n == b"Data" || n == b"LevelName")?;
    root.get("Data")?.get("LevelName")?.text().map(|t| t.into_owned())
}

/// The world in folder `dir` for a question about it: its names, when it was played, its picture; not its mods.
pub fn face(dir: &Path) -> Option<World> {
    let played = crate::time::modified(&dir.join("level.dat"))?;
    let title = nbt::gunzip_file(&dir.join("level.dat"), LIMIT).as_deref().and_then(level_name).unwrap_or_default();
    Some(World { name: crate::game::changes::name(dir), title, played, picture: picture(&dir.join("icon.png")), ..Default::default() })
}

/// A world's picture on the first page is painted as squares of colour, like blocks: no texture needed, and a
/// texture of its own would cost the video driver about a megabyte.
pub const BLOCKS: usize = 18;

/// The worlds in `saves/`, the last played first, each with what it remembers about mods if it keeps a list.
/// `items` are the files in the game folder: what NeoForge worlds hold is told by them.
pub fn read(root: &Path, items: &[Item]) -> Vec<World> {
    let owners = Owners::new(items);
    let memory = crate::game::prefs::home(root).join("worlds.json");
    let before: Memory = crate::game::scan::read_json(&memory).unwrap_or_default();
    let mut now = Memory::new();
    let mut out: Vec<World> = fs::read_dir(root.join("saves"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let dir = e.path();
            let played = crate::time::modified(&dir.join("level.dat"))?;
            let name = e.file_name().to_string_lossy().into_owned();
            let level = nbt::gunzip_file(&dir.join("level.dat"), LIMIT);
            let title = level.as_deref().and_then(level_name).unwrap_or_default();
            // A save without Forge drops the `fml` part, so when it is there it is the newest word.
            let mods = match level.as_deref().and_then(fml) {
                Some((Some(things), _)) => Some(things),
                Some((None, loaded)) => {
                    // Of the mods it was played with, those whose files have blocks, items or creatures.
                    let mut m: Vec<String> = loaded.into_iter().filter(|id| owners.of(id).iter().any(|&j| items[j].local.things.contains(id))).collect();
                    if let Some((_, old)) = before.get(&name).filter(|(p, _)| *p == played) {
                        m.extend(old.iter().cloned());
                    }
                    m.sort();
                    m.dedup();
                    now.insert(name.clone(), (played, m.clone()));
                    Some(m)
                }
                None => nbt::gunzip_file(&dir.join("data").join("fabric").join("registry_entries.dat"), LIMIT).and_then(|b| namespaces(&b)),
            };
            Some(World { name, title, known: mods.is_some(), mods: mods.unwrap_or_default(), played, picture: Vec::new() })
        })
        .collect();
    if now != before && !crate::game::prefs::looks(root) {
        let _ = fs::create_dir_all(crate::game::prefs::home(root));
        let _ = crate::game::prefs::write_whole(&memory, &serde_json::to_vec(&now).unwrap_or_default());
    }
    out.sort_by(|a, b| b.played.cmp(&a.played).then_with(|| a.name.cmp(&b.name)));
    // The first page shows the last played four: their pictures are made small here, off the window's thread.
    for w in out.iter_mut().take(4) {
        w.picture = picture(&root.join("saves").join(&w.name).join("icon.png"));
    }
    out
}

/// The widest and tallest world icon that is read.
const PICTURE_MAX: u32 = 512;

/// A world's icon.png, made `BLOCKS` × `BLOCKS`; empty if there is none or it cannot be read.
fn picture(path: &Path) -> Vec<[u8; 3]> {
    let bytes = fs::metadata(path).ok().filter(|m| m.len() < 1 << 20).and_then(|_| fs::read(path).ok());
    // The game writes 64 × 64. A much bigger one (a friend's world may bring any) is not unpacked: a small file can
    // hold hundreds of megabytes of pixels.
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(PICTURE_MAX), Some(PICTURE_MAX));
    let read = |b: Vec<u8>| {
        let mut r = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?;
        r.limits(limits);
        r.decode().ok()
    };
    let Some(img) = bytes.and_then(read) else { return Vec::new() };
    let small = img.resize_exact(BLOCKS as u32, BLOCKS as u32, image::imageops::FilterType::Triangle).to_rgb8();
    small.pixels().map(|p| p.0).collect()
}

/// For each world, by its folder: the mods it needs that the game would not load now (names as shown in the window).
pub fn lacking_by_world(r: &Report) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for (ns, off, worlds) in lacking_in(r) {
        let name = off.map_or(ns, |i| r.items[i].name().to_string());
        for w in worlds {
            out.entry(w.name.clone()).or_default().push(name.clone());
        }
    }
    out
}

/// The namespaces in the block, item and creature lists of Fabric's file (unpacked NBT):
/// `{ format_version: 0, registries: { block: ["mcwfurnitures:oak_chair", …], … } }`.
fn namespaces(b: &[u8]) -> Option<Vec<String>> {
    let root = nbt::read_some(b, |n| n == b"registries" || thing(n))?;
    let registries = root.get("registries");
    Some(spaces(registries.into_iter().flat_map(|r| THINGS.iter().filter_map(|t| r.get(t))).flat_map(Tag::items)))
}

/// The `fml` part of a Forge or NeoForge world's level.dat (unpacked): the namespaces in its block, item and
/// creature lists, if it keeps them (Forge), and the mods it was played with (both).
/// `{ Data: {…}, fml: { LoadingModList: [{ModId: "create", …}], Registries: { "minecraft:block": { ids: [{K: "create:cogwheel", V: 1021}] } } } }`.
fn fml(b: &[u8]) -> Option<(Option<Vec<String>>, Vec<String>)> {
    let keep = |n: &[u8]| matches!(n, b"fml" | b"LoadingModList" | b"ModId" | b"Registries" | b"ids" | b"K") || n.strip_prefix(b"minecraft:").is_some_and(thing);
    let root = nbt::read_some(b, keep)?;
    let fml = root.get("fml").filter(|f| matches!(f, Tag::Compound(_)))?;
    let mods = fml.get("LoadingModList").map_or(&[][..], Tag::items).iter().filter_map(|m| m.get("ModId")?.text());
    let loaded = mods.filter(|id| !GAME.contains(&id.as_ref())).map(|id| id.into_owned()).collect();
    let things = fml.get("Registries").filter(|r| matches!(r, Tag::Compound(_))).map(|r| {
        let lists = THINGS.iter().filter_map(|t| r.get(&format!("minecraft:{t}")));
        spaces(lists.flat_map(|l| l.get("ids").map_or(&[][..], Tag::items)).filter_map(|id| id.get("K")))
    });
    Some((things, loaded))
}

/// Is this the name of one of the lists in `THINGS`?
fn thing(name: &[u8]) -> bool {
    THINGS.iter().any(|t| t.as_bytes() == name)
}

/// The namespaces of these ids ("create:cogwheel" is "create"), sorted, but the game's and the loaders' own.
fn spaces<'t, 'a: 't>(ids: impl Iterator<Item = &'t Tag<'a>>) -> Vec<String> {
    let found: BTreeSet<String> = ids
        .filter_map(|id| {
            let id = id.text()?;
            let ns = id.split_once(':')?.0;
            (!ns.is_empty() && !GAME.contains(&ns)).then(|| ns.to_string())
        })
        .collect();
    found.into_iter().collect()
}

/// Which mod files bring a namespace: those that have it as an id (their own or a part's inside), else
/// those with a folder of that name inside ("trinkets_updated" keeps its things under "trinkets").
pub(crate) struct Owners<'a> {
    ids: HashMap<&'a str, Vec<usize>>,
    folders: HashMap<&'a str, Vec<usize>>,
}

impl<'a> Owners<'a> {
    pub(crate) fn new(items: &'a [Item]) -> Self {
        let mut o = Owners { ids: HashMap::new(), folders: HashMap::new() };
        for (i, it) in items.iter().enumerate().filter(|(_, it)| it.kind == Kind::Mod) {
            for (id, _) in &it.local.provides {
                o.ids.entry(id.as_str()).or_default().push(i);
            }
            for ns in &it.local.content {
                o.folders.entry(ns.as_str()).or_default().push(i);
            }
        }
        o
    }

    pub(crate) fn of(&self, ns: &str) -> &[usize] {
        self.ids.get(ns).or_else(|| self.folders.get(ns)).map_or(&[], |v| v.as_slice())
    }
}

/// Mods about to go (`leaving`: files switched off or taken out) whose things are in worlds, with no other
/// switched-on file bringing them: (the mod's name, the worlds).
pub fn at_risk(r: &Report, leaving: &[usize]) -> Vec<(String, Vec<String>)> {
    risks(r, leaving).into_iter().map(|(i, worlds)| {
        (r.items[i].name().to_string(), worlds.iter().map(|w| w.shown().to_string()).collect())
    }).collect()
}

/// Keep folder identities even when two worlds have the same title.
pub(crate) fn risks<'a>(r: &'a Report, leaving: &[usize]) -> Vec<(usize, Vec<&'a World>)> {
    if leaving.is_empty() {
        return Vec::new();
    }
    let owners = Owners::new(&r.items);
    let stays = |j: usize| r.items[j].enabled && r.profile.accepts(&r.items[j]) && !leaving.contains(&j);
    leaving
        .iter()
        .filter(|&&i| r.items[i].kind == Kind::Mod)
        .filter_map(|&i| {
            let lost = |ns: &String| {
                let o = owners.of(ns);
                o.contains(&i) && !o.iter().any(|&j| stays(j))
            };
            let worlds: Vec<_> = r.worlds.iter().filter(|w| w.mods.iter().any(lost)).collect();
            (!worlds.is_empty()).then_some((i, worlds))
        })
        .collect()
}

/// The mods that go once these batches, the newest first, are undone, and those that go back to an earlier version, each
/// with the time of the first update undone. Each file is followed back through them all: one that came and was updated
/// since goes.
pub(crate) fn brought(r: &Report, undone: &[&Batch]) -> (Vec<usize>, Vec<(usize, u64)>) {
    let mut put: HashMap<&str, Vec<(usize, &Undo)>> = HashMap::new(); // by the file a step put there
    for (k, b) in undone.iter().enumerate() {
        for s in b.steps.iter().filter(|s| s.dir == Kind::Mod.dir() && s.base.is_none()) {
            if let Some(new) = &s.new {
                put.entry(new).or_default().push((k, s));
            }
        }
    }
    let (mut gone, mut older) = (Vec::new(), Vec::new());
    for (i, it) in r.items.iter().enumerate().filter(|(_, it)| it.kind == Kind::Mod && it.enabled) {
        let (mut file, mut from, mut back) = (Some(it.file.as_str()), 0, None);
        while let Some((k, s)) = file.and_then(|f| put.get(f)?.iter().find(|(k, _)| *k >= from)) {
            (file, from) = (s.old.as_deref(), k + 1);
            // Undoing an undo or a return to an older version brings the newer one.
            if !s.renamed && undone[*k].what == What::Change {
                back = Some(undone[*k].time);
            }
        }
        if file.is_none_or(|f| f.ends_with(".disabled")) {
            gone.push(i);
        } else if let Some(time) = back {
            older.push((i, time));
        }
    }
    (gone, older)
}

/// What worlds lose when the mods `gone` go and the mods `older` go back to an earlier version, in the window's words, and
/// these worlds. With the newer version (its time) they were only played from then on.
pub(crate) fn losses(r: &Report, gone: &[usize], older: &[(usize, u64)]) -> (Vec<String>, Vec<World>) {
    let (mut lines, mut names) = (Vec::new(), Vec::new());
    let back: Vec<usize> = older.iter().map(|o| o.0).collect();
    for (all, back) in [(risks(r, gone), false), (risks(r, &back), true)] {
        for (i, mut worlds) in all {
            let since = older.iter().find(|o| back && o.0 == i).map_or(0, |o| o.1);
            worlds.retain(|w| !back || w.played > since);
            if worlds.is_empty() {
                continue;
            }
            let shown: Vec<_> = worlds.iter().map(|w| w.shown().to_string()).collect();
            let (name, place) = (r.items[i].name(), place(&shown));
            lines.push(if back { t!("worlds-older", name = name, place = place) } else { t!("main-worlds-risk", name = name, place = place) });
            names.extend(worlds.into_iter().map(|w| w.name.clone()));
        }
    }
    (lines, r.worlds.iter().filter(|w| names.contains(&w.name)).cloned().collect())
}

/// Mods whose things are in worlds but which the game would not load now: (namespace, a switched-off file
/// that brings it, the worlds by the names the game shows).
pub fn lacking(r: &Report) -> Vec<(String, Option<usize>, Vec<String>)> {
    lacking_in(r).into_iter().map(|(ns, off, worlds)| (ns, off, worlds.into_iter().map(|w| w.shown().to_string()).collect())).collect()
}

/// `lacking`, with the worlds themselves.
fn lacking_in(r: &Report) -> Vec<(String, Option<usize>, Vec<&World>)> {
    // A game without a loader lacks them all: the first page says it of the world, not of each mod.
    if r.busy_mod().is_some() || r.ambiguous_loader() || r.profile.plain() {
        return Vec::new();
    }
    let owners = Owners::new(&r.items);
    let mut out: Vec<(String, Option<usize>, Vec<&World>)> = Vec::new();
    for w in &r.worlds {
        for ns in &w.mods {
            let o = owners.of(ns);
            if o.iter().any(|&j| r.items[j].enabled && r.profile.accepts(&r.items[j])) {
                continue;
            }
            match out.iter_mut().find(|x| &x.0 == ns) {
                Some(x) => x.2.push(w),
                None => out.push((ns.clone(), o.iter().copied().find(|&j| r.profile.accepts(&r.items[j])), vec![w])),
            }
        }
    }
    out
}

/// "мире «Остров»", "мирах «Остров», «Замок» и ещё 3": always said after "в" ("in").
pub fn place(worlds: &[String]) -> String {
    let names: Vec<String> = worlds.iter().take(3).map(|w| t!("common-quote", text = w)).collect();
    t!("worlds-place", count = worlds.len(), names = names.join(&t!("common-list-sep")), rest = worlds.len().saturating_sub(3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Local;

    use crate::world::nbt::write::{V, file as nbt_file, gzip};

    /// Several changes undone together: what is left of each mod in the end is what counts.
    #[test]
    fn what_undoing_several_changes_takes() {
        let r = Report { items: vec![jar("boats", &[], &[], true), jar("mill", &[], &[], true), jar("lamp", &[], &[], true), Item { file: "off.jar.disabled".into(), ..jar("off", &[], &[], false) }], ..Default::default() };
        let batch = |time, old: &str, new: &str| Batch {
            time,
            steps: vec![Undo { dir: "mods".into(), old: Some(old.into()).filter(|o: &String| !o.is_empty()), new: Some(new.into()), renamed: old.ends_with(".disabled") || new.ends_with(".disabled"), ..Default::default() }],
            ..Default::default()
        };
        let (came, first, last) = (batch(10, "", "boats-1.jar"), batch(20, "boats-1.jar", "boats-2.jar"), batch(30, "boats-2.jar", "boats.jar"));
        assert_eq!(brought(&r, &[&last]), (vec![], vec![(0, 30)]));
        assert_eq!(brought(&r, &[&last, &first]), (vec![], vec![(0, 20)]), "played with the first of them already");
        assert_eq!(brought(&r, &[&last, &first, &came]), (vec![0], vec![]), "it came and was updated: it goes");
        assert_eq!(brought(&r, &[&first, &came]), (vec![], vec![]), "a later update stays");
        let (on, off) = (batch(50, "mill.jar.disabled", "mill.jar"), batch(40, "mill.jar", "mill.jar.disabled"));
        assert_eq!(brought(&r, &[&on]), (vec![1], vec![]));
        assert_eq!(brought(&r, &[&on, &off]), (vec![], vec![]), "on as it was");
        assert_eq!(brought(&r, &[&batch(60, "off.jar", "off.jar.disabled")]), (vec![], vec![]), "it comes back");
        let back = Batch { what: What::Rollback, ..batch(70, "lamp-2.jar", "lamp.jar") };
        assert_eq!(brought(&r, &[&back]), (vec![], vec![]), "the newer version comes back");
    }

    fn jar(name: &str, ids: &[&str], folders: &[&str], enabled: bool) -> Item {
        let local = Local {
            name: name.into(),
            provides: ids.iter().map(|i| (i.to_string(), "1".to_string())).collect(),
            content: folders.iter().map(|f| f.to_string()).collect(),
            ..Default::default()
        };
        Item { enabled, ..crate::testkit::item(&format!("mods/{name}.jar"), local) }
    }

    /// A world's picture of the game's size is read; a huge one (a small file of many pixels, as a friend's world may
    /// bring) is left out rather than unpacked.
    #[test]
    fn a_huge_world_picture_is_not_read() {
        let dir = crate::testkit::temp("world-picture");
        for (side, read) in [(64u32, true), (1024, false)] {
            let path = dir.join(format!("{side}.png"));
            image::RgbImage::from_pixel(side, side, image::Rgb([40, 160, 60])).save(&path).unwrap();
            assert!(fs::metadata(&path).unwrap().len() < 1 << 20);
            assert_eq!(picture(&path).len() == BLOCKS * BLOCKS, read, "{side}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_what_a_world_remembers() {
        assert_eq!(namespaces(&file()).unwrap(), ["betterend", "mcwfurnitures", "trinkets"]);
        assert!(namespaces(&file()[..40]).is_none()); // cut short: nothing, not a part

        let root = crate::testkit::temp("worlds");
        let dir = root.join("saves").join("Остров").join("data").join("fabric");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(root.join("saves").join("Old world")).unwrap();
        fs::create_dir_all(root.join("saves").join("not a world")).unwrap();
        for w in ["Остров", "Old world"] {
            fs::write(root.join("saves").join(w).join("level.dat"), b"x").unwrap();
        }
        fs::write(dir.join("registry_entries.dat"), gzip(&file())).unwrap();
        let worlds = read(&root, &[]);
        let seen: Vec<(&str, bool, usize)> = worlds.iter().map(|w| (w.name.as_str(), w.known, w.mods.len())).collect();
        assert_eq!(seen.len(), 2); // a folder without level.dat is not a world
        assert!(seen.contains(&("Остров", true, 3)) && seen.contains(&("Old world", false, 0)), "{seen:?}");
        let _ = fs::remove_dir_all(&root);
    }

    fn ids<'a>(ids: &[&'a str]) -> V<'a> {
        V::List(8, ids.iter().map(|i| V::S(i)).collect())
    }

    /// A registry_entries.dat as Fabric writes it, unpacked.
    fn file() -> Vec<u8> {
        let lists = [("data_component_type", &["jewelry:cut"][..]), ("block", &["mcwfurnitures:oak_chair", "betterend:end_stone"]), ("item", &["mcwfurnitures:oak_chair", "trinkets:ring"]), ("worldgen/biome", &["terralith:alpine"])];
        nbt_file(V::C(vec![("format_version", V::I(0)), ("registries", V::C(lists.into_iter().map(|(name, l)| (name, ids(l))).collect()))]))
    }

    /// A level.dat's `fml` part as Forge (with its lists) or NeoForge (without) writes it, unpacked.
    fn level(lists: bool) -> Vec<u8> {
        let data = V::C(vec![("LevelName", V::S("Остров")), ("ServerBrands", ids(&["forge"]))]);
        let mods = ["minecraft", "neoforge", "create", "jei"].map(|m| V::C(vec![("ModId", V::S(m)), ("ModVersion", V::S("1.0"))]));
        let mut fml = vec![("LoadingModList", V::List(10, mods.into()))];
        if lists {
            let list = |l: &[&'static str]| V::C(vec![("ids", V::List(10, l.iter().zip(0..).map(|(id, v)| V::C(vec![("K", V::S(id)), ("V", V::I(v))])).collect())), ("aliases", ids(&[]))]);
            let regs = [("minecraft:block", &["minecraft:stone", "create:cogwheel"][..]), ("minecraft:item", &["mcwfurnitures:oak_chair"]), ("minecraft:worldgen/biome", &["terralith:alpine"])];
            fml.push(("Registries", V::C(regs.into_iter().map(|(name, l)| (name, list(l))).collect())));
        }
        nbt_file(V::C(vec![("Data", data), ("fml", V::C(fml))]))
    }

    #[test]
    fn reads_forge_and_neoforge_worlds() {
        let loaded = vec!["create".to_string(), "jei".to_string()];
        assert_eq!(fml(&level(true)), Some((Some(vec!["create".into(), "mcwfurnitures".into()]), loaded.clone())));
        assert_eq!(fml(&level(false)), Some((None, loaded)));
        assert_eq!(fml(&file()), None); // no `fml` part: not a Forge world

        let root = crate::testkit::temp("worlds-fml");
        let save = |world: &str, lists: bool| {
            let dir = root.join("saves").join(world);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("level.dat"), gzip(&level(lists))).unwrap();
        };
        save("Forge", true);
        save("Neo", false);
        let mods = |items: &[Item]| -> Vec<(String, Vec<String>)> {
            let mut w: Vec<_> = read(&root, items).into_iter().inspect(|w| assert!(w.known)).map(|w| (w.name, w.mods)).collect();
            w.sort();
            w
        };
        // NeoForge says only what was loaded: Create has blocks, JEI only shows them.
        let mut create = jar("Create", &["create"], &["create"], true);
        create.local.things = vec!["create".into()];
        let items = vec![create, jar("JEI", &["jei"], &["jei"], true)];
        let forge = ("Forge".to_string(), vec!["create".to_string(), "mcwfurnitures".to_string()]);
        assert_eq!(mods(&items), [forge.clone(), ("Neo".into(), vec!["create".into()])]);
        // Create's file is taken out: the world still holds its things until it is played again.
        assert_eq!(mods(&[]), [forge.clone(), ("Neo".into(), vec!["create".into()])]);
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        fs::File::options().write(true).open(root.join("saves").join("Neo").join("level.dat")).unwrap().set_modified(later).unwrap();
        assert_eq!(mods(&[]), [forge, ("Neo".into(), vec![])]);
        let _ = fs::remove_dir_all(&root);
    }

    /// A world renamed in the game is shown by that name; its folder stays its key (the first page's marks, packing).
    #[test]
    fn a_world_by_its_name_in_the_game() {
        let root = crate::testkit::temp("worlds-titles");
        for (folder, title) in [("Новый мир (1)", Some("Остров")), ("Замок", None)] {
            let dir = root.join("saves").join(folder);
            fs::create_dir_all(dir.join("data/fabric")).unwrap();
            let data = title.map_or_else(Vec::new, |t| vec![("LevelName", V::S(t))]);
            fs::write(dir.join("level.dat"), gzip(&nbt_file(V::C(vec![("Data", V::C(data))])))).unwrap();
            fs::write(dir.join("data/fabric/registry_entries.dat"), gzip(&file())).unwrap();
        }
        let mut worlds = read(&root, &[]);
        worlds.sort_by(|a, b| a.name.cmp(&b.name));
        let names: Vec<(&str, &str)> = worlds.iter().map(|w| (w.name.as_str(), w.shown())).collect();
        assert_eq!(names, [("Замок", "Замок"), ("Новый мир (1)", "Остров")]);
        // What the worlds lack is said by their names in the game, and kept by their folders.
        let r = Report { worlds, ..Default::default() };
        assert!(!lacking(&r).is_empty() && lacking(&r).iter().all(|(_, _, w)| w.contains(&"Остров".to_string()) && !w.contains(&"Новый мир (1)".to_string())));
        assert!(lacking_by_world(&r).contains_key("Новый мир (1)"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mods_that_worlds_need() {
        let items = vec![
            jar("Macaw's Furniture", &["mcwfurnitures"], &["mcwfurnitures", "minecraft"], true),
            jar("Better End", &["betterend"], &["betterend"], true),
            jar("Trinkets Updated", &["trinkets_updated"], &["trinkets"], false),
            jar("Sodium", &["sodium"], &["sodium"], true),
        ];
        let world = |name: &str| World { name: name.into(), mods: vec!["betterend".into(), "mcwfurnitures".into(), "trinkets".into()], known: true, ..Default::default() };
        let r = Report { items, worlds: vec![world("Остров"), world("Замок")], ..Default::default() };
        // Switching off furniture puts both worlds at risk; Sodium has nothing in them.
        assert_eq!(at_risk(&r, &[0, 3]), [("Macaw's Furniture".to_string(), vec!["Остров".to_string(), "Замок".to_string()])]);
        // Trinkets, found by its folder, is switched off: both worlds lack it, and the file can be switched on.
        assert_eq!(lacking(&r), [("trinkets".to_string(), Some(2), vec!["Остров".to_string(), "Замок".to_string()])]);
        assert_eq!(place(&["А".into()]), "мире «А»");
        assert_eq!(place(&["А".into(), "Б".into(), "В".into(), "Г".into()]), "мирах «А», «Б», «В» и ещё\u{a0}1");
    }
}
