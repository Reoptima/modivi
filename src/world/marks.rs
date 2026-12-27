//! The layer of marks on the world's map: where each player stands, sleeps (their respawn point) and last died,
//! the world's spawn, and the waypoints of Xaero's Minimap. A mark may carry a time; a future timeline of the world
//! adds its events here (deaths from the logs, advancements, screenshots), and the map shows them like these.
//!
//! Where the game keeps it (minecraft.wiki, "Player.dat format", "Java Edition level format"):
//! - players: `players/data/<uuid>.dat` since 26.1 (snapshot 6), `playerdata/<uuid>.dat` before; the host of an
//!   older single-player world also in level.dat's `Data.Player`, which wins over the file;
//! - `Pos` (three doubles) and `Dimension` (a name; a number before 1.16);
//! - the respawn point: `respawn: {pos, dimension}` in new games, `SpawnX`/`SpawnY`/`SpawnZ` (+ `SpawnDimension`)
//!   before; `LastDeathLocation: {pos, dimension}` since 1.19 (22w14a);
//! - the world's spawn: level.dat's `Data.spawn: {pos, dimension}`, or `SpawnX`/`SpawnY`/`SpawnZ` before;
//! - names: the game folder's `usercache.json` (the files only know the player's UUID); a server's own, its lists of those
//!   let in and of operators, and what Bukkit's servers write in the player's file (`bukkit.lastKnownName`);
//! - who plays the world alone (the host, also of one opened to the network): level.dat's `Data.Player` before 26.1,
//!   `Data.singleplayer_uuid` since. A server has no host: a world played alone before it came there keeps both, as they were
//!   then, and the server reads the players' files alone.

use crate::world::nbt::{self, Tag};
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    #[default]
    Player, // where the player is now (when they left the game)
    Respawn, // their bed or respawn anchor
    Death,   // where they died last
    Spawn,   // the world's spawn
    Waypoint, // a waypoint of Xaero's Minimap
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mark {
    pub kind: Kind,
    pub dim: String, // "minecraft:overworld", "minecraft:the_nether", a mod's own
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub who: String,       // the player's name (empty if unknown), or the waypoint's
    pub when: Option<u64>, // seconds since 1970, if known
    pub color: u8,         // a waypoint's colour, numbered as Xaero numbers them (0..=15)
    pub death: bool,       // a waypoint Xaero put where the player died
    pub player: Option<usize>, // whose place it is (in `Layer::players`): a player's own mark
}

/// A player of the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub uuid: String,
    pub name: String, // empty if this game folder never saw them
    pub seen: u64,    // when their file was last saved
    pub dim: String,
    pub pos: [f64; 3],
    pub in_level: bool, // what is theirs is in level.dat, not in a file of their own: the host of a world before 26.1
}

#[derive(Clone, Debug, Default)]
pub struct Layer {
    pub players: Vec<Player>, // the last seen first
    pub marks: Vec<Mark>,
    pub time: Option<u16>, // of the day, in the game's ticks (0: sunrise)
    pub rains: bool,
    pub host: Option<String>,         // the UUID of the player the world is played by alone (`level.dat`)
    pub names: Vec<(String, String)>, // (uuid, name) of every player the game folder has seen (`usercache.json`)
    pub server: bool,                 // a server's world: no player of it is the one who looks
}

pub const OVERWORLD: &str = "minecraft:overworld";
pub const NETHER: &str = "minecraft:the_nether";
pub const END: &str = "minecraft:the_end";

/// No player file or level.dat is near this big unpacked.
const LIMIT: u64 = 64 << 20;

/// The time of day and whether it rains: in files of their own since 26.1, in level.dat before.
fn sky(world: &Path, level: Option<&Tag>) -> (Option<u16>, bool) {
    let file = |name: &str| nbt::gunzip_file(&world.join("data/minecraft").join(name), LIMIT);
    let (clocks, weather) = (file("world_clocks.dat"), file("weather.dat"));
    let of = |b: &Option<Vec<u8>>, get: &dyn Fn(&Tag) -> Option<i64>| b.as_deref().and_then(nbt::read).and_then(|t| get(t.get("data")?));
    let time = of(&clocks, &|d| d.get(OVERWORLD)?.get("total_ticks")?.int()).or_else(|| level?.get("DayTime")?.int());
    let rains = of(&weather, &|d| d.get("raining")?.int()).or_else(|| level?.get("raining")?.int());
    (time.map(|t| t.rem_euclid(24000) as u16), rains == Some(1))
}

/// The marks of the world in `world`; `game` is the game folder (names, Xaero's waypoints), or the folder of the server
/// whose world it is (`server`).
pub fn read(world: &Path, game: &Path, server: bool) -> Layer {
    let names = names(game);
    let mut layer = Layer { server, ..Layer::default() };
    let level = nbt::gunzip_file(&world.join("level.dat"), LIMIT);
    let level = level.as_deref().and_then(nbt::read);
    let data = level.as_ref().and_then(|l| l.get("Data"));
    let mut files: Vec<(String, std::path::PathBuf)> = ["players/data", "playerdata"]
        .iter()
        .flat_map(|d| fs::read_dir(world.join(d)).into_iter().flatten().flatten())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let uuid = n.strip_suffix(".dat")?.to_string();
            (uuid.len() == 36).then_some((uuid, e.path()))
        })
        .collect();
    files.sort();
    files.dedup_by(|a, b| a.0 == b.0); // the new folder's file comes first
    let host = data.filter(|_| !server).and_then(|d| d.get("Player"));
    let host_uuid = host.and_then(uuid_of);
    // Since 26.1 the host's own data is a file in players/data like the others': level.dat names them by UUID alone.
    let single = || data.filter(|_| !server)?.get("singleplayer_uuid")?.ints()?.try_into().ok().map(super::vault::text);
    layer.host = host_uuid.clone().or_else(single);
    if let Some(h) = host {
        let seen = crate::time::modified(&world.join("level.dat")).unwrap_or(0);
        add(&mut layer, h, host_uuid.clone().unwrap_or_default(), &names, seen);
        layer.players.iter_mut().for_each(|p| p.in_level = true); // only they are here yet
    }
    for (uuid, path) in files.iter().filter(|(u, _)| Some(u) != host_uuid.as_ref()) {
        let Some(bytes) = nbt::gunzip_file(path, LIMIT) else { continue };
        let Some(tag) = nbt::read(&bytes) else { continue };
        add(&mut layer, &tag, uuid.clone(), &names, crate::time::modified(path).unwrap_or(0));
    }
    layer.players.sort_by(|a, b| b.seen.cmp(&a.seen).then_with(|| a.name.cmp(&b.name)));
    let sign = |(k, p): (usize, &Player)| {
        let [x, y, z] = p.pos.map(|v| v.floor() as i32);
        Mark { kind: Kind::Player, dim: p.dim.clone(), x, y, z, who: p.name.clone(), when: Some(p.seen), player: Some(k), ..Default::default() }
    };
    layer.marks.extend(layer.players.iter().enumerate().map(sign));
    (layer.time, layer.rains) = sky(world, data);
    if let Some(d) = data {
        let spawn = d.get("spawn").and_then(|s| place(s, "pos", "dimension")).or_else(|| {
            let at = |k: &str| d.get(k).and_then(Tag::int).map(|v| v as i32);
            Some((OVERWORLD.to_string(), [at("SpawnX")?, at("SpawnY")?, at("SpawnZ")?]))
        });
        if let Some((dim, [x, y, z])) = spawn {
            layer.marks.push(Mark { kind: Kind::Spawn, dim, x, y, z, ..Default::default() });
        }
    }
    let folder = world.file_name().unwrap_or_default().to_string_lossy().into_owned();
    layer.marks.extend(waypoints(game, &folder));
    layer.names = names;
    layer
}

/// What a player's files tell beyond where they are: their game, what they carry, what they did (their file, and
/// `players/stats/<uuid>.json` — `stats/` before 26.1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Details {
    pub mode: Option<i64>,         // 0 survival, 1 creative, 2 adventure, 3 spectator
    pub level: i64,                // of experience
    pub items: Vec<(String, i64)>, // in the inventory: (item, how many), the most first
    pub ender: Vec<(String, i64)>, // in the ender chest
    pub played: u64,               // ticks in this world
    pub went: u64,                 // centimetres, any way: walking, swimming, flying, riding
    pub deaths: u64,
    pub kills: u64, // mobs
    pub mined: u64, // blocks
    pub diamonds: u64,
}

/// What the game saved of a player, from where `read` took it.
pub fn saved<T>(world: &Path, p: &Player, get: impl FnOnce(&Tag) -> T) -> Option<T> {
    if p.in_level {
        let level = nbt::gunzip_file(&world.join("level.dat"), LIMIT)?;
        return nbt::read(&level)?.get("Data")?.get("Player").map(get);
    }
    let file = ["players/data", "playerdata"].iter().map(|f| world.join(f).join(format!("{}.dat", p.uuid))).find(|p| p.is_file())?;
    let bytes = nbt::gunzip_file(&file, LIMIT)?;
    nbt::read(&bytes).map(|t| get(&t))
}

pub fn details(world: &Path, p: &Player) -> Details {
    let mut d = Details::default();
    saved(world, p, |t| {
        d.mode = t.get("playerGameType").and_then(Tag::int);
        d.level = t.get("XpLevel").and_then(Tag::int).unwrap_or(0);
        (d.items, d.ender) = (stacks(t.get("Inventory")), stacks(t.get("EnderItems")));
    });
    if let Some(j) = stats(world, &p.uuid) {
        let n = |v: &serde_json::Value| v.as_u64().unwrap_or(0);
        let (custom, mined) = (&j["stats"]["minecraft:custom"], &j["stats"]["minecraft:mined"]);
        d.played = ticks(&j);
        d.went = custom.as_object().map_or(0, |o| o.iter().filter(|(k, _)| k.ends_with("_one_cm") && !k.contains("fall")).map(|(_, v)| n(v)).sum());
        (d.deaths, d.kills) = (n(&custom["minecraft:deaths"]), n(&custom["minecraft:mob_kills"]));
        d.mined = mined.as_object().map_or(0, |o| o.values().map(n).sum());
        d.diamonds = n(&mined["minecraft:diamond_ore"]) + n(&mined["minecraft:deepslate_diamond_ore"]);
    }
    d
}

/// What the game counted of a player in this world: `{"stats": {"minecraft:custom": {"minecraft:jump": 3}, …}}`.
pub fn stats(world: &Path, uuid: &str) -> Option<serde_json::Value> {
    let file = ["players/stats", "stats"].iter().map(|f| world.join(f).join(format!("{uuid}.json"))).find(|p| p.is_file())?;
    let j: serde_json::Value = crate::game::scan::read_json(&file)?;
    Some(if j["stats"].is_object() { j } else { old_stats(&j) })
}

/// The same from before 1.13, one flat list: "stat.walkOneCm", "stat.mineBlock.minecraft.stone".
fn old_stats(j: &serde_json::Value) -> serde_json::Value {
    let (mut custom, mut mined) = (serde_json::Map::new(), serde_json::Map::new());
    for (k, v) in j.as_object().into_iter().flatten() {
        let Some(k) = k.strip_prefix("stat.") else { continue };
        match k.strip_prefix("mineBlock.") {
            Some(block) => mined.insert(block.replacen('.', ":", 1), v.clone()),
            None => {
                let snake: String = k.chars().flat_map(|c| c.is_uppercase().then_some('_').into_iter().chain(c.to_lowercase())).collect();
                custom.insert(format!("minecraft:{snake}"), v.clone())
            }
        };
    }
    serde_json::json!({ "stats": { "minecraft:custom": custom, "minecraft:mined": mined } })
}

/// How long they played, in ticks: named otherwise before 1.17.
fn ticks(stats: &serde_json::Value) -> u64 {
    let n = |k: &str| stats["stats"]["minecraft:custom"][k].as_u64().unwrap_or(0);
    n("minecraft:play_time").max(n("minecraft:play_one_minute"))
}

/// How long a player played in this world, in ticks.
pub fn played(world: &Path, uuid: &str) -> u64 {
    stats(world, uuid).map_or(0, |s| ticks(&s))
}

/// The things of a list of item stacks, summed by kind, the most first.
fn stacks(list: Option<&Tag>) -> Vec<(String, i64)> {
    let mut out: Vec<(String, i64)> = Vec::new();
    for it in list.map_or(&[][..], Tag::items) {
        let Some(id) = it.get("id").and_then(Tag::text) else { continue };
        let n = it.any(&["count", "Count"]).and_then(Tag::int).unwrap_or(1);
        match out.iter_mut().find(|(k, _)| *k == id) {
            Some(e) => e.1 += n,
            None => out.push((id.into_owned(), n)),
        }
    }
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// A player's marks from their NBT.
fn add(layer: &mut Layer, p: &Tag, uuid: String, names: &[(String, String)], seen: u64) {
    let known = names.iter().find(|(u, _)| u.eq_ignore_ascii_case(&uuid)).map(|(_, n)| n.clone());
    let name = known.or_else(|| Some(p.get("bukkit")?.get("lastKnownName")?.text()?.into_owned())).unwrap_or_default();
    let pos: Vec<f64> = p.get("Pos").map_or(&[][..], Tag::items).iter().filter_map(Tag::num).collect();
    let dim = p.get("Dimension").map_or_else(|| OVERWORLD.to_string(), dimension);
    let mark = |kind, dim: String, [x, y, z]: [i32; 3]| Mark { kind, dim, x, y, z, who: name.clone(), when: Some(seen), ..Default::default() };
    if let [x, y, z] = pos[..] {
        layer.players.push(Player { uuid, name: name.clone(), seen, dim, pos: [x, y, z], in_level: false });
    }
    if let Some((dim, at)) = respawn(p) {
        layer.marks.push(mark(Kind::Respawn, dim, at));
    }
    if let Some((dim, at)) = p.get("LastDeathLocation").and_then(|d| place(d, "pos", "dimension")) {
        layer.marks.push(mark(Kind::Death, dim, at));
    }
}

/// Where a player's bed or respawn anchor is, by their NBT.
pub fn respawn(p: &Tag) -> Option<(String, [i32; 3])> {
    p.get("respawn").and_then(|r| place(r, "pos", "dimension")).or_else(|| {
        let at = |k: &str| p.get(k).and_then(Tag::int).map(|v| v as i32);
        let dim = p.get("SpawnDimension").map_or_else(|| OVERWORLD.to_string(), dimension);
        Some((dim, [at("SpawnX")?, at("SpawnY")?, at("SpawnZ")?]))
    })
}

/// `{pos: [x, y, z], dimension: "…"}`.
fn place(t: &Tag, pos: &str, dim: &str) -> Option<(String, [i32; 3])> {
    let p = t.get(pos)?.ints()?;
    let d = t.get(dim).map_or_else(|| OVERWORLD.to_string(), dimension);
    match p[..] {
        [x, y, z] => Some((d, [x, y, z])),
        _ => None,
    }
}

/// A dimension as a name: "minecraft:the_nether"; the numbers of the games before 1.16 too.
fn dimension(t: &Tag) -> String {
    match (t.text(), t.int()) {
        (Some(s), _) => s.into_owned(),
        (_, Some(-1)) => NETHER.into(),
        (_, Some(1)) => END.into(),
        (_, Some(0)) | (None, None) => OVERWORLD.into(),
        (_, Some(n)) => format!("dim{n}"),
    }
}

/// The UUID of the host in level.dat, as the file names write it: an int array since 1.16, two longs before.
fn uuid_of(p: &Tag) -> Option<String> {
    let n: u128 = match p.get("UUID").and_then(Tag::ints) {
        Some(v) if v.len() == 4 => v.iter().fold(0u128, |a, &x| (a << 32) | x as u32 as u128),
        _ => ((p.get("UUIDMost")?.int()? as u64 as u128) << 64) | p.get("UUIDLeast")?.int()? as u64 as u128,
    };
    let h = format!("{n:032x}");
    Some(format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]))
}

/// (uuid, name) of every player this game folder, or server, has seen; a server's lists know those it has not for long.
fn names(game: &Path) -> Vec<(String, String)> {
    let list = |file: &str| crate::game::scan::read_json::<Vec<serde_json::Value>>(&game.join(file)).unwrap_or_default();
    let of = |e: &serde_json::Value| Some((e["uuid"].as_str()?.to_string(), e["name"].as_str()?.to_string()));
    ["usercache.json", "whitelist.json", "ops.json"].iter().flat_map(|f| list(f)).filter_map(|e| of(&e)).collect()
}

/// The waypoints Xaero's Minimap keeps for a single-player world: `xaero/minimap/<world folder>/dim%<id>/*.txt`
/// (older versions: `XaeroWaypoints/<world folder>/…`). A line: `waypoint:name:initials:x:y:z:color:disabled:type:…`,
/// with `~` for an unknown height and `§§` for a ':' in the name.
fn waypoints(game: &Path, world: &str) -> Vec<Mark> {
    let mut out = Vec::new();
    for base in [game.join("xaero").join("minimap").join(world), game.join("XaeroWaypoints").join(world)] {
        for d in fs::read_dir(&base).into_iter().flatten().flatten() {
            let folder = d.file_name().to_string_lossy().into_owned();
            let Some(id) = folder.strip_prefix("dim%") else { continue };
            let dim = match id {
                "0" => OVERWORLD.to_string(),
                "-1" => NETHER.to_string(),
                "1" => END.to_string(),
                other => other.replacen('$', ":", 1),
            };
            for f in fs::read_dir(d.path()).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().ends_with(".txt")) {
                let Ok(text) = fs::read_to_string(f.path()) else { continue };
                for line in text.lines() {
                    let Some(rest) = line.strip_prefix("waypoint:") else { continue };
                    let p: Vec<&str> = rest.split(':').collect();
                    let (Some(x), Some(z)) = (p.get(2).and_then(|v| v.parse().ok()), p.get(4).and_then(|v| v.parse().ok())) else { continue };
                    let y = p.get(3).and_then(|v| v.parse().ok()).unwrap_or(i32::MIN);
                    let name = p[0].replace("§§", ":");
                    let death = name.starts_with("gui.xaero_deathpoint") || p.get(7).is_some_and(|t| *t == "1" || *t == "2");
                    let color = p.get(5).and_then(|v| v.parse().ok()).unwrap_or(0u8) & 15;
                    out.push(Mark { kind: Kind::Waypoint, dim: dim.clone(), x, y, z, who: name, color, death, ..Default::default() });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file, gzip};

    /// Statistics from before 1.13 are read as the game's of today: one flat list then, its names in one word.
    #[test]
    fn statistics_of_an_old_world() {
        let world = crate::testkit::temp("old-stats");
        fs::create_dir_all(world.join("stats")).unwrap();
        let of = |name: &str, text: &str| {
            fs::write(world.join("stats").join(format!("{name}.json")), text).unwrap();
            stats(&world, name)
        };
        let s = of("a", r#"{"stat.playOneMinute": 72000, "stat.walkOneCm": 1200, "stat.mineBlock.minecraft.stone": 7, "stat.useItem.minecraft.bed": 1, "achievement.openInventory": 1}"#).unwrap();
        let custom = &s["stats"]["minecraft:custom"];
        assert_eq!((custom["minecraft:play_one_minute"].as_u64(), custom["minecraft:walk_one_cm"].as_u64()), (Some(72_000), Some(1200)));
        assert_eq!(s["stats"]["minecraft:mined"]["minecraft:stone"].as_u64(), Some(7));
        assert_eq!(played(&world, "a"), 72_000);
        assert!(of("b", "{ broken").is_none());
        fs::remove_dir_all(world).unwrap();
    }

    /// Two players as 26.3 writes them, one with the older spawn fields; the world's spawn; Xaero's waypoints.
    #[test]
    fn reads_the_marks_of_a_world() {
        let game = crate::testkit::temp("marks-of-a-world");
        let world = game.join("saves/W");
        fs::create_dir_all(world.join("players/data")).unwrap();
        let (s, a) = ("b23cca68-1546-4f77-8c1e-bfccdc195870", "eaee0f83-efba-4212-b1ff-cb6bf9b83ffc");
        let host = V::Ints(crate::world::trade::uuid(s).unwrap().to_vec());
        let level = file(V::C(vec![("Data", V::C(vec![("spawn", V::C(vec![("pos", V::Ints(vec![1360, 78, -144])), ("dimension", V::S(OVERWORLD))])), ("singleplayer_uuid", host)]))]));
        fs::write(world.join("level.dat"), gzip(&level)).unwrap();
        let steve = file(V::C(vec![
            ("Pos", V::List(6, vec![V::D(8857.3), V::D(99.0), V::D(-8617.5)])),
            ("Dimension", V::S(OVERWORLD)),
            ("respawn", V::C(vec![("pos", V::Ints(vec![8857, 95, -8615])), ("dimension", V::S(OVERWORLD))])),
            ("LastDeathLocation", V::C(vec![("pos", V::Ints(vec![8000, 24, -7259])), ("dimension", V::S(NETHER))])),
        ]));
        let alex = file(V::C(vec![
            ("Pos", V::List(6, vec![V::D(-0.5), V::D(70.0), V::D(3.2)])),
            ("Dimension", V::I(-1)),
            ("SpawnX", V::I(10)),
            ("SpawnY", V::I(64)),
            ("SpawnZ", V::I(-20)),
        ]));
        fs::write(world.join(format!("players/data/{s}.dat")), gzip(&steve)).unwrap();
        fs::write(world.join(format!("players/data/{a}.dat")), gzip(&alex)).unwrap();
        fs::write(world.join(format!("players/data/{s}.dat_old")), b"old").unwrap();
        fs::write(game.join("usercache.json"), format!(r#"[{{"uuid":"{s}","name":"Steve"}}]"#)).unwrap();
        let dir = game.join("xaero/minimap/W/dim%0");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("waypoints.txt"), "#\nwaypoint:Дом§§1:Д:100:~:-200:11:false:0:gui.xaero_default:false:0:0:false\nwaypoint:gui.xaero_deathpoint_old:D:5:6:7:0:false:2:gui.xaero_default:false:0:1:true\nbroken:line\n").unwrap();

        let l = read(&world, &game, false);
        assert_eq!(l.players.len(), 2);
        assert_eq!((l.host.as_deref(), l.names.len()), (Some(s), 1), "the host by its UUID in level.dat; every name the game folder knows");
        let steve = l.players.iter().find(|p| p.name == "Steve").unwrap();
        assert_eq!((steve.dim.as_str(), steve.pos[0]), (OVERWORLD, 8857.3));
        let alex = l.players.iter().find(|p| p.uuid == a).unwrap();
        assert_eq!((alex.name.as_str(), alex.dim.as_str()), ("", NETHER));
        let find = |k: Kind, who: &str| l.marks.iter().find(|m| m.kind == k && m.who == who).map(|m| (m.dim.as_str(), m.x, m.y, m.z));
        assert_eq!(find(Kind::Player, "Steve"), Some((OVERWORLD, 8857, 99, -8618)));
        assert_eq!(find(Kind::Respawn, "Steve"), Some((OVERWORLD, 8857, 95, -8615)));
        assert_eq!(find(Kind::Death, "Steve"), Some((NETHER, 8000, 24, -7259)));
        assert_eq!(find(Kind::Player, ""), Some((NETHER, -1, 70, 3)));
        assert_eq!(find(Kind::Respawn, ""), Some((OVERWORLD, 10, 64, -20)));
        assert_eq!(find(Kind::Spawn, ""), Some((OVERWORLD, 1360, 78, -144)));
        assert_eq!(find(Kind::Waypoint, "Дом:1"), Some((OVERWORLD, 100, i32::MIN, -200)));
        assert!(l.marks.iter().any(|m| m.kind == Kind::Waypoint && m.death && m.x == 5));
        let _ = fs::remove_dir_all(&game);
    }

    /// An older single-player world: the host is in level.dat (and wins over their own file), the spawn in
    /// `SpawnX`…, the UUID in two longs.
    #[test]
    fn the_host_of_an_older_world() {
        let game = crate::testkit::temp("marks-old");
        let world = game.join("saves/Old");
        fs::create_dir_all(world.join("playerdata")).unwrap();
        let host = V::C(vec![
            ("UUIDMost", V::L(0x0123_4567_89ab_cdef_u64 as i64)),
            ("UUIDLeast", V::L(0x0fed_cba9_8765_4321_u64 as i64)),
            ("Pos", V::List(6, vec![V::D(1.0), V::D(2.0), V::D(3.0)])),
            ("Dimension", V::I(0)),
        ]);
        let level = file(V::C(vec![("Data", V::C(vec![("SpawnX", V::I(5)), ("SpawnY", V::I(70)), ("SpawnZ", V::I(-5)), ("Player", host)]))]));
        fs::write(world.join("level.dat"), gzip(&level)).unwrap();
        let stale = file(V::C(vec![("Pos", V::List(6, vec![V::D(900.0), V::D(2.0), V::D(3.0)]))]));
        fs::write(world.join("playerdata/01234567-89ab-cdef-0fed-cba987654321.dat"), gzip(&stale)).unwrap();
        let l = read(&world, &game, false);
        assert_eq!(l.players.len(), 1);
        assert_eq!((l.players[0].uuid.as_str(), l.players[0].pos[0]), ("01234567-89ab-cdef-0fed-cba987654321", 1.0));
        assert_eq!(l.host.as_deref(), Some("01234567-89ab-cdef-0fed-cba987654321"));
        assert!(l.marks.iter().any(|m| m.kind == Kind::Spawn && (m.x, m.y, m.z) == (5, 70, -5)));
        let x = |p: &Player| saved(&world, p, |t| t.get("Pos").map_or(&[][..], Tag::items).first().and_then(Tag::num)).flatten();
        assert_eq!(x(&l.players[0]), Some(1.0));
        // The same world put on a server: it has no host, and the player's own file is what the server reads.
        let l = read(&world, &game, true);
        assert_eq!((l.players.len(), l.players[0].pos[0], x(&l.players[0])), (1, 900.0, Some(900.0)));
        assert_eq!((l.host, l.server), (None, true));
        let _ = fs::remove_dir_all(&game);
    }

    /// A server's players are named by its own files: those it saw, those let in, what Bukkit's servers write with them;
    /// the last seen come first.
    #[test]
    fn the_players_of_a_server() {
        let root = crate::testkit::temp("marks-server");
        let world = root.join("world");
        fs::create_dir_all(world.join("playerdata")).unwrap();
        let id = |k: u8| format!("00000000-0000-0000-0000-00000000000{k}");
        let start = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        for k in 1..=4u8 {
            let mut all = vec![("Pos", V::List(6, vec![V::D(k.into()), V::D(64.0), V::D(0.0)]))];
            if k == 3 {
                all.push(("bukkit", V::C(vec![("lastKnownName", V::S("Cleo"))])));
            }
            let path = world.join("playerdata").join(format!("{}.dat", id(k)));
            fs::write(&path, gzip(&file(V::C(all)))).unwrap();
            fs::File::options().write(true).open(&path).unwrap().set_modified(start + std::time::Duration::from_secs(k.into())).unwrap();
        }
        fs::write(root.join("usercache.json"), format!(r#"[{{"uuid":"{}","name":"Ada","expiresOn":"2026-12-01 10:00:00 +0000"}}]"#, id(1))).unwrap();
        fs::write(root.join("whitelist.json"), format!(r#"[{{"uuid":"{}","name":"Old Ada"}},{{"uuid":"{}","name":"Bo"}}]"#, id(1), id(2))).unwrap();
        fs::write(root.join("ops.json"), "broken").unwrap();
        let l = read(&world, &root, true);
        assert_eq!(l.players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["", "Cleo", "Bo", "Ada"]);
        assert!(l.host.is_none() && super::super::vault::me(&l).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    /// A player's card: the inventory summed by kind (the newer `count` and the older `Count`), the ender chest,
    /// the level and mode; from the stats the time, the way gone (without falling), fights and mined blocks.
    #[test]
    fn a_players_card() {
        let world = crate::testkit::temp("marks-card").join("saves/W");
        fs::create_dir_all(world.join("players/data")).unwrap();
        fs::create_dir_all(world.join("players/stats")).unwrap();
        let stack = |id, n| V::C(vec![("id", V::S(id)), ("count", V::I(n))]);
        let old = |id, n| V::C(vec![("id", V::S(id)), ("Count", V::B(n))]);
        let p = file(V::C(vec![
            ("playerGameType", V::I(0)),
            ("XpLevel", V::I(30)),
            ("Inventory", V::List(10, vec![stack("minecraft:torch", 64), stack("minecraft:diamond", 3), old("minecraft:diamond", 2)])),
            ("EnderItems", V::List(10, vec![stack("minecraft:elytra", 1)])),
        ]));
        let u = "b23cca68-1546-4f77-8c1e-bfccdc195870";
        fs::write(world.join(format!("players/data/{u}.dat")), gzip(&p)).unwrap();
        let stats = r#"{"stats":{"minecraft:custom":{"minecraft:play_time":72000,"minecraft:walk_one_cm":150000,
            "minecraft:fly_one_cm":50000,"minecraft:fall_one_cm":99999,"minecraft:deaths":4,"minecraft:mob_kills":120},
            "minecraft:mined":{"minecraft:stone":500,"minecraft:diamond_ore":3,"minecraft:deepslate_diamond_ore":7}}}"#;
        fs::write(world.join(format!("players/stats/{u}.json")), stats).unwrap();
        let who = |uuid: &str| Player { uuid: uuid.into(), ..Player::default() };
        let d = details(&world, &who(u));
        assert_eq!((d.mode, d.level), (Some(0), 30));
        assert_eq!(d.items, vec![("minecraft:torch".into(), 64), ("minecraft:diamond".into(), 5)]);
        assert_eq!(d.ender, vec![("minecraft:elytra".into(), 1)]);
        assert_eq!((d.played, d.went, d.deaths, d.kills), (72000, 200000, 4, 120));
        assert_eq!((d.mined, d.diamonds), (510, 10));
        assert_eq!(details(&world, &who("00000000-0000-0000-0000-000000000000")).mode, None, "no files: nothing known");
        let _ = fs::remove_dir_all(world.parent().unwrap().parent().unwrap());
    }
}
