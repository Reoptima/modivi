//! Mods that change loot by their code, not their files: they call the loaders' ways of doing it (Fabric
//! `LootTableEvents`, Forge and NeoForge `LootTableLoadEvent` and global loot modifiers) or libraries' that pass those on
//! (Architectury `LootEvent`, Balm `BalmLootModifier`, Puzzles Lib `LootTableLoadCallback`). Found in the constant pools of
//! their classes, once for each jar and kept by its size and time; what such a mod changes is told by the tables its code
//! names (texts like `minecraft:chests/simple_dungeon`, fields of `BuiltInLootTables`) or its own tables named after the
//! game's (`farmersdelight:chests/fd_simple_dungeon`, `endrem:minecraft/chests/jungle_temple`). NeoForge keeps its global
//! modifiers in data, with the tables they change.
//! What such a mod adds is not known; that something may be added is.

use super::packs::{Mod, Packs};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::io::Read;
use std::path::Path;

/// The loaders' ways of changing loot: a jar that has such a class is the loader's, and does not change loot by calling it.
const WAYS: [&str; 5] = [
    "net/fabricmc/fabric/api/loot/v3/LootTableEvents",
    "net/fabricmc/fabric/api/loot/v2/LootTableEvents",
    "net/neoforged/neoforge/event/LootTableLoadEvent",
    "net/minecraftforge/event/LootTableLoadEvent",
    "/common/loot/IGlobalLootModifier",
];
/// Libraries' ways: a jar that has one is the library, which only passes it on to the mods that call it.
const LIBRARIES: [&str; 3] = [
    "dev/architectury/event/events/common/LootEvent",
    "balm/world/level/storage/loot/BalmLootModifier",
    "puzzleslib/common/api/event/v1/server/LootTableLoadCallback",
];
const BUILT_IN: &str = "net/minecraft/world/level/storage/loot/BuiltInLootTables";
/// Where what was found is kept, in Modivi's folder of the game.
const KEPT: &str = "loot-code-v1.json";
/// The kinds of tables a container or a block draws from, as code names them.
const KINDS: [&str; 6] = ["chests/", "archaeology/", "pots/", "dispensers/", "spawners/", "gameplay/"];
/// No class is near this big, nor a jar packed in another; jars in jars are opened two deep.
const CLASS: u64 = 8 << 20;
const NESTED: u64 = 64 << 20;
const DEEP: usize = 2;

/// What one jar's code says (its own classes and those of the jars packed in it), kept by its size and time.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Code {
    size: u64,
    mtime: u64,
    changes: bool,       // calls a way of changing loot
    tables: Vec<String>, // the tables it names
    fields: Vec<String>, // the fields of `BuiltInLootTables` it reads
}

/// The mods that change loot by code: the tables each names, and those that name none (may change any).
#[derive(Debug, Default)]
pub struct Hooks {
    named: HashMap<String, BTreeSet<String>>,
    anywhere: BTreeSet<String>,
}

impl Hooks {
    /// The mods that may change a table by their code: those that name it, and those that name none.
    pub fn of(&self, table: &str) -> (Option<&BTreeSet<String>>, &BTreeSet<String>) {
        (self.named.get(table), &self.anywhere)
    }

    /// Found in the mods' jars (kept in `home` between openings) and in the packs. `game_open`: read by one thread, out of
    /// the game's way.
    pub fn new(game: Option<&Path>, mods: &[Mod], packs: Option<&Packs>, home: Option<&Path>, game_open: bool) -> Hooks {
        let file = home.map(|h| h.join(KEPT));
        let mut kept: HashMap<String, Code> = file.as_deref().and_then(crate::game::scan::read_json).unwrap_or_default();
        let stamp = |p: &Path| std::fs::metadata(p).ok().map(|m| (m.len(), m.modified().map_or(0, crate::time::secs)));
        let mut codes: Vec<Option<Code>> = vec![None; mods.len()];
        let mut todo: Vec<(usize, &Mod, (u64, u64))> = Vec::new();
        for (i, m) in mods.iter().enumerate() {
            let Some((size, mtime)) = stamp(&m.path) else { continue };
            match kept.get(m.path.to_string_lossy().as_ref()) {
                Some(c) if c.size == size && c.mtime == mtime => codes[i] = Some(c.clone()),
                _ => todo.push((i, m, (size, mtime))),
            }
        }
        // Each jar's classes are read once: a few threads, the big jars first; while the game is open, one that gives way
        // (as the census and the map), so the game keeps its cores.
        todo.sort_by_key(|t| std::cmp::Reverse(t.2.0));
        let threads = if game_open { 1 } else { std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 4) };
        let next = std::sync::atomic::AtomicUsize::new(0);
        let found: Vec<(usize, Code)> = std::thread::scope(|s| {
            let all: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        if game_open {
                            crate::os::give_way(true);
                        }
                        let mut out = Vec::new();
                        while let Some((i, m, (size, mtime))) = todo.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                            let mut c = read_jar(&m.path);
                            (c.size, c.mtime) = (*size, *mtime);
                            out.push((*i, c));
                        }
                        out
                    })
                })
                .collect();
            all.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        });
        let changed = !found.is_empty();
        for (i, c) in found {
            kept.insert(mods[i].path.to_string_lossy().into_owned(), c.clone());
            codes[i] = Some(c);
        }
        if changed && let Some(f) = &file {
            kept.retain(|p, _| mods.iter().any(|m| m.path.to_string_lossy() == p.as_str()));
            let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new(".")));
            let _ = std::fs::write(f, serde_json::to_vec(&kept).unwrap_or_default());
        }
        let fields = game.map(built_in).unwrap_or_default();
        let mut h = Hooks::default();
        for (m, c) in mods.iter().zip(&codes) {
            let Some(c) = c.as_ref().filter(|c| c.changes) else { continue };
            // A name without a namespace is the game's, or the mod's own; one no pack has is not a table.
            let named = c.tables.iter().filter_map(|t| match t.contains(':') {
                true => super::table::id(t),
                false => [format!("minecraft:{t}"), format!("{}:{t}", m.id)].into_iter().find(|t| packs.is_none_or(|p| p.has("loot_table", t))),
            });
            let mut tables: BTreeSet<String> = named.filter(|t| packs.is_none_or(|p| p.has("loot_table", t))).collect();
            tables.extend(c.fields.iter().filter_map(|f| fields.get(f).cloned()));
            if let Some(p) = packs {
                tables.extend(mirrored(p, &m.id));
            }
            if tables.is_empty() {
                h.anywhere.insert(m.id.clone());
            }
            for t in tables {
                h.named.entry(t).or_default().insert(m.id.clone());
            }
        }
        if let Some(p) = packs {
            for (pack, id, v) in p.each("loot_modifiers") {
                if id == "neoforge:global_loot_modifiers" {
                    continue;
                }
                let mut tables = Vec::new();
                table_ids(&v, &mut tables, 0);
                if tables.is_empty() {
                    h.anywhere.insert(pack.to_string());
                }
                for t in tables {
                    h.named.entry(t).or_default().insert(pack.to_string());
                }
            }
        }
        h
    }
}

/// The `loot_table_id` conditions of a NeoForge loot modifier, wherever they are in it.
fn table_ids(v: &serde_json::Value, out: &mut Vec<String>, deep: usize) {
    if deep > 16 {
        return;
    }
    match v {
        serde_json::Value::Object(o) => {
            if let Some(t) = o.get("loot_table_id").and_then(|t| t.as_str()).and_then(super::table::id) {
                out.push(t);
            }
            o.values().for_each(|x| table_ids(x, out, deep + 1));
        }
        serde_json::Value::Array(a) => a.iter().for_each(|x| table_ids(x, out, deep + 1)),
        _ => {}
    }
}

/// A mod's own tables named after the game's, which its code puts into those: `fd_simple_dungeon` into `simple_dungeon`,
/// `minecraft/chests/igloo_chest` into `chests/igloo_chest`.
fn mirrored(p: &Packs, pack: &str) -> Vec<String> {
    let game: BTreeSet<String> = p.own("vanilla", "loot_table").into_iter().collect();
    let mut out = Vec::new();
    for own in p.own(pack, "loot_table") {
        let Some((ns, path)) = own.split_once(':') else { continue };
        if ns == "minecraft" {
            continue;
        }
        if let Some(rest) = path.strip_prefix("minecraft/") {
            let t = format!("minecraft:{rest}");
            if game.contains(&t) {
                out.push(t);
            }
            continue;
        }
        let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
        for g in &game {
            let Some(gp) = g.strip_prefix("minecraft:") else { continue };
            let (gdir, gname) = gp.rsplit_once('/').unwrap_or(("", gp));
            if gdir == dir && name.len() > gname.len() && name.ends_with(gname) && name.as_bytes()[name.len() - gname.len() - 1] == b'_' {
                out.push(g.clone());
            }
        }
    }
    out
}

/// The fields of `BuiltInLootTables` and the tables they are, as the game's jar sets them: `ldc "chests/…"`,
/// `invokestatic register`, `putstatic FIELD`.
fn built_in(game: &Path) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(mut z) = crate::game::jar::open_jar(game) else { return out };
    let Some(b) = crate::game::jar::entry(&mut z, &format!("{BUILT_IN}.class")) else { return out };
    let Some(pool) = pool(&b) else { return out };
    let text = |i: usize| match pool.get(i) {
        Some(C::Utf(t)) => Some(String::from_utf8_lossy(t).into_owned()),
        _ => None,
    };
    let string = |i: usize| match pool.get(i) {
        Some(C::Str(t)) => text(*t as usize),
        _ => None,
    };
    let field = |i: usize| match pool.get(i) {
        Some(C::Field(nt)) => match pool.get(*nt as usize) {
            Some(C::NameType(n)) => text(*n as usize),
            _ => None,
        },
        _ => None,
    };
    let at = |k: usize| u16::from_be_bytes([b[k], b[k + 1]]) as usize;
    let mut k = 0;
    while k + 8 < b.len() {
        let (s, rest) = match b[k] {
            0x12 => (b[k + 1] as usize, k + 2),
            0x13 => (at(k + 1), k + 3),
            _ => {
                k += 1;
                continue;
            }
        };
        if rest + 6 <= b.len() && b[rest] == 0xB8 && b[rest + 3] == 0xB3
            && let (Some(s), Some(f)) = (string(s), field(at(rest + 4)))
            && KINDS.iter().any(|kind| s.starts_with(kind))
        {
            out.insert(f, format!("minecraft:{s}"));
        }
        k += 1;
    }
    out
}

/// A class file's constants: what matters here of them.
enum C<'a> {
    Utf(&'a [u8]),
    Str(u16),
    Field(u16),    // its name and type
    NameType(u16), // its name
    Other,
}

fn pool(b: &[u8]) -> Option<Vec<C<'_>>> {
    if b.get(..4)? != [0xCA, 0xFE, 0xBA, 0xBE] {
        return None;
    }
    let u16_at = |k: usize| -> Option<u16> { Some(u16::from_be_bytes([*b.get(k)?, *b.get(k + 1)?])) };
    let n = u16_at(8)? as usize;
    let mut out = Vec::with_capacity(n);
    out.push(C::Other);
    let (mut p, mut i) = (10, 1);
    while i < n {
        match *b.get(p)? {
            1 => {
                let l = u16_at(p + 1)? as usize;
                out.push(C::Utf(b.get(p + 3..p + 3 + l)?));
                p += 3 + l;
            }
            8 => {
                out.push(C::Str(u16_at(p + 1)?));
                p += 3;
            }
            9 => {
                out.push(C::Field(u16_at(p + 3)?));
                p += 5;
            }
            12 => {
                out.push(C::NameType(u16_at(p + 1)?));
                p += 5;
            }
            7 | 16 | 19 | 20 => {
                out.push(C::Other);
                p += 3;
            }
            15 => {
                out.push(C::Other);
                p += 4;
            }
            3 | 4 | 10 | 11 | 17 | 18 => {
                out.push(C::Other);
                p += 5;
            }
            5 | 6 => {
                out.push(C::Other);
                out.push(C::Other);
                p += 9;
                i += 1;
            }
            _ => return None,
        }
        i += 1;
    }
    Some(out)
}

/// What one jar's own classes say; a library or a loader's own part says nothing.
#[derive(Default)]
struct Part {
    defines: Vec<&'static str>, // ways it has the class of
    library: bool,
    calls: Vec<&'static str>,
    tables: BTreeSet<String>,
    fields: BTreeSet<String>,
}

fn read_jar(path: &Path) -> Code {
    let mut parts = Vec::new();
    if let Ok(f) = std::fs::File::open(path)
        && let Ok(mut z) = zip::ZipArchive::new(std::io::BufReader::new(f))
    {
        read_zip(&mut z, &mut parts, 0);
    }
    let mut c = Code::default();
    let mut tables = BTreeSet::new();
    let mut fields = BTreeSet::new();
    for p in parts.into_iter().filter(|p| !p.library) {
        if p.calls.iter().any(|w| !p.defines.contains(w)) {
            c.changes = true;
            tables.extend(p.tables);
            fields.extend(p.fields);
        }
    }
    (c.tables, c.fields) = (tables.into_iter().collect(), fields.into_iter().collect());
    c
}

fn read_zip<R: Read + std::io::Seek>(z: &mut zip::ZipArchive<R>, parts: &mut Vec<Part>, deep: usize) {
    let mut part = Part::default();
    let mut nested = Vec::new();
    let mut b = Vec::new();
    for i in 0..z.len() {
        let Ok(mut e) = z.by_index(i) else { continue };
        let Ok(name) = e.name().map(|n| n.into_owned()) else { continue };
        if name.ends_with(".jar") && deep < DEEP && e.size() <= NESTED {
            nested.push(i);
            continue;
        }
        let Some(class) = name.strip_suffix(".class") else { continue };
        part.defines.extend(WAYS.iter().filter(|w| class.ends_with(*w)));
        part.library |= LIBRARIES.iter().any(|l| class.ends_with(l));
        if e.size() > CLASS {
            continue;
        }
        b.clear();
        if e.read_to_end(&mut b).is_err() {
            continue;
        }
        look(&b, &mut part);
    }
    parts.push(part);
    for i in nested {
        let mut bytes = Vec::new();
        let Ok(mut e) = z.by_index(i) else { continue };
        if e.read_to_end(&mut bytes).is_err() {
            continue;
        }
        if let Ok(mut inner) = zip::ZipArchive::new(std::io::Cursor::new(bytes)) {
            read_zip(&mut inner, parts, deep + 1);
        }
    }
}

/// One class: the ways it calls, the tables it names.
fn look(b: &[u8], part: &mut Part) {
    let Some(pool) = pool(b) else { return };
    let texts = pool.iter().filter_map(|c| match c {
        C::Utf(t) => std::str::from_utf8(t).ok(),
        _ => None,
    });
    let mut built_in = false;
    let mut upper = Vec::new();
    for t in texts {
        if t.len() > 6 {
            part.calls.extend(WAYS.iter().chain(&LIBRARIES).filter(|w| t.contains(*w)));
        }
        if t == BUILT_IN {
            built_in = true;
        } else if t.len() < 120 && is_table(t) {
            part.tables.insert(t.to_string());
        } else if t.len() > 2 && t.len() < 80 && t.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_') {
            upper.push(t);
        }
    }
    if built_in {
        part.fields.extend(upper.into_iter().map(str::to_string));
    }
    part.calls.sort_unstable();
    part.calls.dedup();
}

/// `minecraft:chests/simple_dungeon`, `chests/simple_dungeon`: a table of the kinds a container draws from.
fn is_table(t: &str) -> bool {
    let path = match t.split_once(':') {
        Some((ns, p)) if !ns.is_empty() && ns.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c)) => p,
        Some(_) => return false,
        None => t,
    };
    KINDS.iter().any(|k| path.len() > k.len() && path.starts_with(k)) && path.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-/".contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf(t: &str) -> Vec<u8> {
        let mut b = vec![1];
        b.extend((t.len() as u16).to_be_bytes());
        b.extend(t.as_bytes());
        b
    }

    /// A class file with these constants, then these bytes.
    fn class_of(constants: &[Vec<u8>], rest: &[u8]) -> Vec<u8> {
        let mut b = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65];
        b.extend(((constants.len() + 1) as u16).to_be_bytes());
        constants.iter().for_each(|c| b.extend(c));
        b.extend(rest);
        b.extend([0; 8]);
        b
    }

    /// A class file with these texts in its constant pool, and nothing else.
    fn class(texts: &[&str]) -> Vec<u8> {
        class_of(&texts.iter().map(|t| utf(t)).collect::<Vec<_>>(), &[])
    }

    /// Who calls a way of changing loot and which tables it names; the library that passes it on and the loader that has
    /// it change nothing; a mod's own table named after the game's, not after a table of another namespace in its jar; a
    /// jar read once, then kept.
    #[test]
    fn found_in_code() {
        let dir = crate::testkit::temp("loot-hooks");
        let jar = |name: &str, files: Vec<(String, Vec<u8>)>| {
            let path = dir.join(name);
            let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
            for (n, b) in files {
                z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut z, &b).unwrap();
            }
            z.finish().unwrap();
            path
        };
        let fabric = "net/fabricmc/fabric/api/loot/v3/LootTableEvents";
        let arch = "dev/architectury/event/events/common/LootEvent";
        let game = jar(
            "game.jar",
            vec![
                ("data/minecraft/loot_table/chests/simple_dungeon.json".into(), b"{}".to_vec()),
                ("data/minecraft/loot_table/chests/igloo_chest.json".into(), b"{}".to_vec()),
                ("data/minecraft/loot_table/chests/trial_chambers/reward.json".into(), b"{}".to_vec()),
                // Not the game's namespace, and shorter than its name: no mod's table is named after it.
                ("data/a/loot_table/x.json".into(), b"{}".to_vec()),
            ],
        );
        let loader = jar("loader.jar", vec![(format!("{fabric}.class"), class(&[])), ("a/Impl.class".into(), class(&[fabric]))]);
        let named = jar("named.jar", vec![("n/A.class".into(), class(&[fabric, "minecraft:chests/simple_dungeon", "chests/trial_chambers/reward", "chests/"]))]);
        let any = jar("any.jar", vec![("y/A.class".into(), class(&[arch]))]);
        let library = jar("library.jar", vec![(format!("{arch}.class"), class(&[fabric])), ("l/B.class".into(), class(&[fabric]))]);
        let own = jar(
            "own.jar",
            vec![
                ("o/A.class".into(), class(&[fabric])),
                ("data/own/loot_table/chests/own_simple_dungeon.json".into(), b"{}".to_vec()),
                ("data/own/loot_table/minecraft/chests/igloo_chest.json".into(), b"{}".to_vec()),
                ("data/own/loot_table/chests/other.json".into(), b"{}".to_vec()),
            ],
        );
        let plain = jar("plain.jar", vec![("p/A.class".into(), class(&["minecraft:chests/igloo_chest"]))]);
        let mods: Vec<Mod> = [("loader", loader), ("named", named), ("any", any), ("library", library), ("own", own), ("plain", plain)]
            .into_iter()
            .map(|(id, path)| Mod { id: id.into(), path })
            .collect();
        let packs = Packs::new(&game, None, &mods, &dir).unwrap();
        let home = dir.join("home");
        let h = Hooks::new(Some(&game), &mods, Some(&packs), Some(&home), false);
        let of = |t: &str| h.of(t).0.map(|m| m.iter().cloned().collect::<Vec<_>>()).unwrap_or_default();
        assert_eq!(of("minecraft:chests/simple_dungeon"), ["named", "own"]);
        assert_eq!(of("minecraft:chests/trial_chambers/reward"), ["named"]);
        assert_eq!(of("minecraft:chests/igloo_chest"), ["own"]);
        assert_eq!(h.anywhere.iter().collect::<Vec<_>>(), ["any"]);
        // Kept: read again from the file, not the jars.
        let kept: HashMap<String, Code> = crate::game::scan::read_json(&home.join(KEPT)).unwrap();
        assert_eq!(kept.len(), 6);
        std::fs::write(&mods[1].path, b"no longer a jar, but kept").unwrap();
        let again = Hooks::new(Some(&game), &mods, Some(&packs), Some(&home), true);
        assert!(again.of("minecraft:chests/simple_dungeon").0.is_none_or(|m| !m.contains("named")), "the jar changed: read again");
    }

    /// The game's own fields: `ldc`, `invokestatic`, `putstatic`, as its class sets them. What a table's name looks like.
    #[test]
    fn tables_by_field() {
        let dir = crate::testkit::temp("loot-hooks-fields");
        let constants = [
            utf("chests/simple_dungeon"),
            vec![8, 0, 1],
            utf("SIMPLE_DUNGEON"),
            utf("Lnet/minecraft/resources/ResourceKey;"),
            vec![12, 0, 3, 0, 4],
            utf(BUILT_IN),
            vec![7, 0, 6],
            vec![9, 0, 7, 0, 5],
            utf("entities/zombie"),
            vec![8, 0, 9],
            utf("ZOMBIE"),
            vec![12, 0, 11, 0, 4],
            vec![9, 0, 7, 0, 12],
        ];
        let code = [0x12, 2, 0xB8, 0, 9, 0xB3, 0, 8, 0x13, 0, 10, 0xB8, 0, 9, 0xB3, 0, 13];
        let b = class_of(&constants, &code);
        let game = dir.join("game.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&game).unwrap());
        z.start_file(format!("{BUILT_IN}.class"), zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut z, &b).unwrap();
        z.finish().unwrap();
        let got = built_in(&game);
        assert_eq!(got.into_iter().collect::<Vec<_>>(), [("SIMPLE_DUNGEON".to_string(), "minecraft:chests/simple_dungeon".to_string())]);
        assert!(is_table("minecraft:chests/simple_dungeon") && is_table("chests/trial_chambers/reward") && !is_table("chests/") && !is_table("blocks/stone") && !is_table("Chests/x"));
    }
}
