//! What is what on the disk: the parts of a game folder and of a world, each rule with where it comes from.

use super::knobs::{far, hints};
use super::{Counted, DH_FILE, GIB, Job, LEDGER_FILE, Size, Tree, named, secs};
use crate::apply::Clean;
use crate::game::prefs;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// What a part of the disk is. The rules for mods' folders are in `game_parts` and `world_parts`, each with its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    World, // a world, without the mods' caches in it (they are parts of their own)
    Mods,
    Packs,
    Shaders,
    Config,
    Versions,
    Libraries,
    Assets,
    Runtime,
    Launcher, // the launcher's own files: bin, webcache2, launcher_*.json
    Screenshots,
    XaeroMap,
    XaeroPoints,
    JourneyMap,
    Logs,
    OldLogs,
    Crashes,
    OldCrashes,
    Backups,
    OldBackups,
    Icons,
    Downloads, // pieces of downloads that broke off, in Modivi's own folder
    Modivi,
    Voxy,
    VoxyServers,
    Vss,
    VssClient,
    Dh,
    DhServers,
    Bobby,
    FabricCopies,
    MixinOut,
    Recordings,   // replays and voice recordings one made: `Part::name` is the mod
    ReplayCache,  // ReplayMod's files to play a replay
    WorldBackups, // copies of worlds, by the game or a backup mod
    WebMap,       // a map drawn for the browser: `Part::name` is the mod
    VoxelMap,
    Schematics,
    Farsight,
    Essential,
    BlockLog, // Ledger's log of changed blocks in a world
    Other, // a folder nobody here knows: `Part::name` is its name
    Loose, // files right in the game folder: options.txt, servers.dat
    // A world's parts.
    Terrain,
    Players,
    WorldData,
    Datapacks,
    WorldRest,
}

/// The groups of the bar at the top, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Worlds,
    Caches,
    Build,
    Game,
    Yours,
    Logs,
    Modivi,
    Other,
}

pub const GROUPS: [Group; 8] = [Group::Worlds, Group::Caches, Group::Build, Group::Game, Group::Yours, Group::Logs, Group::Modivi, Group::Other];

/// The mark on a part: what one may do with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Needed,   // the game or its mods need it
    Regen,    // made again by itself when needed
    Leftover, // a mod's that is not in this game any more
    Old,
    Yours,   // the player's own: worlds, screenshots, maps
    Unknown, // nothing is said about it
}

impl What {
    pub(crate) fn group(self) -> Group {
        use What::*;
        match self {
            World | Terrain | Players | WorldData | Datapacks | WorldRest | WorldBackups | BlockLog => Group::Worlds,
            Voxy | VoxyServers | Vss | VssClient | Dh | DhServers | Bobby | FabricCopies | MixinOut | ReplayCache | WebMap | Farsight => Group::Caches,
            Mods | Packs | Shaders | Config => Group::Build,
            Versions | Libraries | Assets | Runtime | Launcher => Group::Game,
            Screenshots | XaeroMap | XaeroPoints | JourneyMap | Recordings | VoxelMap | Schematics => Group::Yours,
            Logs | OldLogs | Crashes | OldCrashes => Group::Logs,
            Backups | OldBackups | Icons | Downloads | Modivi => Group::Modivi,
            Other | Loose | Essential => Group::Other,
        }
    }

    /// The mark, given whether the mod it belongs to is in the game.
    fn label(self, installed: bool) -> Label {
        use What::*;
        match self {
            World | Screenshots | XaeroMap | XaeroPoints | JourneyMap | Terrain | Players | WorldData | WorldRest => Label::Yours,
            Recordings | WorldBackups | VoxelMap | Schematics | BlockLog => Label::Yours,
            // Drawn again by its mod, but that takes hours: not offered (`Part::new` gives it no way to delete).
            WebMap => Label::Regen,
            Mods | Packs | Shaders | Config | Versions | Libraries | Assets | Runtime | Datapacks => Label::Needed,
            OldLogs | OldCrashes | OldBackups => Label::Old,
            Icons | Downloads | FabricCopies | MixinOut => Label::Regen,
            Voxy | VoxyServers | Vss | Dh | DhServers | Bobby | ReplayCache | Farsight => {
                if installed {
                    Label::Regen
                } else {
                    Label::Leftover
                }
            }
            // While the mod is there, what of it comes back is not known; without it, nothing uses it.
            VssClient if !installed => Label::Leftover,
            _ => Label::Unknown,
        }
    }
}

/// A part of the disk: a folder, a few folders or files of one kind.
#[derive(Clone, Debug)]
pub struct Part {
    pub what: What,
    pub path: PathBuf, // shown in its folder
    pub size: Size,
    pub label: Label,
    pub name: String,  // a world's or an unknown folder's name; a mod's for its cache
    pub world: String, // the world it is in, or ""
    pub dim: String,   // a world's land: its dimension ("minecraft:overworld")
    pub clean: Option<Clean>, // how it is deleted, when it may be
}

impl Part {
    fn new(what: What, path: &Path, size: Size) -> Part {
        let clean = matches!(what, What::OldLogs | What::OldCrashes | What::OldBackups | What::Icons | What::Downloads).then_some(match what {
            What::OldLogs => Clean::OldLogs,
            What::OldCrashes => Clean::OldCrashes,
            What::OldBackups => Clean::OldBackups,
            What::Downloads => Clean::Downloads,
            _ => Clean::Icons,
        });
        Part { what, path: path.to_path_buf(), size, label: what.label(true), name: String::new(), world: String::new(), dim: String::new(), clean }
    }

    /// A mod's cache: deleted as these paths, when it comes back by itself or its mod is gone.
    fn cache(what: What, path: &Path, size: Size, installed: bool, remove: Vec<PathBuf>) -> Part {
        let label = what.label(installed);
        let clean = matches!(label, Label::Regen | Label::Leftover).then_some(Clean::Paths(remove));
        Part { label, clean, ..Part::new(what, path, size) }
    }

    pub fn freeable(&self) -> bool {
        self.clean.is_some() && self.size.bytes > 0
    }

    /// Ticked at first in «Можно освободить»: what comes back whole by itself, and what no mod uses. Far land that
    /// comes back only while one plays there, and the backups behind the history, wait for a tick.
    pub(crate) fn ticked(&self) -> bool {
        self.label == Label::Leftover || matches!(self.what, What::Vss | What::FabricCopies | What::MixinOut | What::OldLogs | What::OldCrashes)
    }
}

/// One world: its parts (the land of each dimension, players, data, the mods' caches).
#[derive(Clone, Debug, Default)]
pub struct WorldSpace {
    pub name: String,
    pub dir: PathBuf,
    pub total: Size,
    pub parts: Vec<Part>,
}

/// Another launcher (or the official launcher's folder, when another launcher's game is shown).
#[derive(Clone, Debug, Default)]
pub struct Other {
    pub title: String,
    pub dir: PathBuf,
    pub total: u64,
    pub shared: u64, // what is not in its games: game versions, libraries, Java
    pub games: Vec<(String, PathBuf, u64, bool)>, // name, folder, bytes, shown now
}

pub(super) fn classify(job: &Job, t: &Tree, now: u64) -> Counted {
    let root = &job.root;
    let has = |id: &str| job.mods.contains(id);
    let mut c = Counted { at: now, root: root.clone(), total: t.sum(root), ..Default::default() };
    let kept = backups(t, root);
    (c.parts, c.worlds) = game_parts(t, root, &has, kept);
    c.total.bytes -= kept.map_or(0, |k| k.twice); // one file with names in two backups is on the disk once
    c.far = far(root, &has);
    c.hints = hints(root, &c, &has, GIB);
    c.others = others(job, t);
    c
}

/// Modivi's backups as the disk holds them: all, and the batches older than a month as `clean` deletes them.
#[derive(Clone, Copy)]
struct Kept {
    all: Size,
    old: Size,
    twice: u64, // what the folders' count took twice: one file with names in two batches (`changes::share`)
}

/// Counts each file of the backups once (`changes::Room`); None without a backup folder.
fn backups(t: &Tree, root: &Path) -> Option<Kept> {
    let b = t.kid(t.kid(root, "modivi")?, "backup")?;
    let dirs = crate::game::changes::batch_dirs(root);
    let old: HashSet<PathBuf> = crate::game::changes::batches(root).into_iter().filter(|b| b.age > 30 * 86400).map(|b| b.path).collect();
    let room = crate::game::changes::Room::of(&dirs);
    let named: u64 = (0..dirs.len()).map(|k| room.size(k)).sum();
    let twice = named.saturating_sub(room.total());
    let mut aged = Size::default();
    old.iter().for_each(|p| aged.add(t.sum(p)));
    let all = Size { bytes: t.sum(b).bytes.saturating_sub(twice), ..t.sum(b) };
    Some(Kept { all, old: Size { bytes: room.freed(|k| old.contains(&dirs[k])), ..aged }, twice })
}

/// The parts of the game folder, the biggest first (worlds' caches among them), and its worlds. `kept`: the backups.
fn game_parts(t: &Tree, root: &Path, has: &dyn Fn(&str) -> bool, kept: Option<Kept>) -> (Vec<Part>, Vec<WorldSpace>) {
    let (mut parts, mut worlds): (Vec<Part>, Vec<WorldSpace>) = (Vec::new(), Vec::new());
    // The launcher's files, the settings and the maps of a mod come from several folders: one row each.
    fn put(parts: &mut Vec<Part>, p: Part) {
        if p.size.files == 0 && p.size.bytes == 0 {
            return;
        }
        let one = matches!(p.what, What::Launcher | What::Config | What::Loose | What::XaeroMap | What::XaeroPoints | What::WorldBackups);
        match parts.iter_mut().find(|q| q.what == p.what && (one || (p.what == What::Recordings && q.name == p.name))) {
            Some(q) => q.size.add(p.size),
            None => parts.push(p),
        }
    }
    for k in t.kids(root) {
        let name = named(k);
        let s = t.sum(k);
        let low = name.to_ascii_lowercase();
        let simple = |what: What| Part::new(what, k, s);
        match low.as_str() {
            "saves" => {
                for w in t.kids(k) {
                    let ws = world_parts(t, w, has);
                    let caches: Vec<&Part> = ws.parts.iter().filter(|p| p.what.group() == Group::Caches).collect();
                    let mut cached = Size::default();
                    caches.iter().for_each(|p| cached.add(p.size));
                    put(&mut parts, Part { name: ws.name.clone(), ..Part::new(What::World, w, ws.total.less(cached)) });
                    for p in caches {
                        put(&mut parts, p.clone());
                    }
                    worlds.push(ws);
                }
                let mut loose = Size::default();
                t.dirs.get(k).inspect(|d| loose = d.own);
                put(&mut parts, Part::new(What::Loose, k, loose));
            }
            "mods" => put(&mut parts, simple(What::Mods)),
            "resourcepacks" => put(&mut parts, simple(What::Packs)),
            "shaderpacks" => put(&mut parts, simple(What::Shaders)),
            "config" | "defaultconfigs" => put(&mut parts, simple(What::Config)),
            "versions" => put(&mut parts, simple(What::Versions)),
            "libraries" => put(&mut parts, simple(What::Libraries)),
            "assets" => put(&mut parts, simple(What::Assets)),
            "runtime" => put(&mut parts, simple(What::Runtime)),
            "bin" | "webcache" | "webcache2" => put(&mut parts, Part::new(What::Launcher, root, s)),
            "screenshots" => put(&mut parts, simple(What::Screenshots)),
            "logs" => {
                // As `clean` sees them: the packed logs of earlier sessions.
                let old = files_in(k).filter(|(n, _)| n.ends_with(".log.gz")).fold(Size::default(), |mut a, (_, b)| {
                    a.add(b);
                    a
                });
                put(&mut parts, Part::new(What::Logs, k, s.less(old)));
                put(&mut parts, Part::new(What::OldLogs, k, old));
            }
            "crash-reports" => {
                // All but the ten newest (the names carry the date), as `clean` sees them.
                let mut list: Vec<(String, Size)> = files_in(k).filter(|(name, _)| super::crash_report(name)).collect();
                list.sort_by(|a, b| a.0.cmp(&b.0));
                let mut old = Size::default();
                list.iter().rev().skip(10).for_each(|(_, b)| old.add(*b));
                put(&mut parts, Part::new(What::Crashes, k, s.less(old)));
                put(&mut parts, Part::new(What::OldCrashes, k, old));
            }
            "modivi" => {
                let mut rest = s;
                if let (Some(b), Some(kept)) = (t.kid(k, "backup"), kept) {
                    rest = rest.less(t.sum(b));
                    put(&mut parts, Part::new(What::Backups, b, kept.all.less(kept.old)));
                    put(&mut parts, Part::new(What::OldBackups, b, kept.old));
                }
                // The icon cache is in the folder Modivi started with, whichever game is shown.
                if let Some(i) = t.kid(k, "icons").filter(|i| **i == prefs::shared(root).join("icons")) {
                    rest = rest.less(t.sum(i));
                    put(&mut parts, Part::new(What::Icons, i, t.sum(i)));
                }
                if let Some(d) = t.kid(k, "downloads") {
                    rest = rest.less(t.sum(d));
                    put(&mut parts, Part::new(What::Downloads, d, t.sum(d)));
                }
                put(&mut parts, Part::new(What::Modivi, k, rest));
            }
            // Voxy keeps the far land of servers here, by their address (VoxyClientInstance.getBasePath,
            // github.com/MCRcortex/voxy): it comes back as one plays there.
            ".voxy" => put(&mut parts, Part::cache(What::VoxyServers, k, s, has("voxy"), vec![k.clone()])),
            // Bobby keeps here the chunks servers sent, to show them beyond the server's view distance (its README,
            // github.com/Johni0702/bobby).
            ".bobby" => put(&mut parts, Part::cache(What::Bobby, k, s, has("bobby"), vec![k.clone()])),
            // Distant Horizons' far land of servers (its wiki: FAQ, "Where is LOD data stored?"); with the mod only
            // in the game, it is made for the places one visits ("How can I pre-generate LODs?").
            "distant_horizons_server_data" => put(&mut parts, Part::cache(What::DhServers, k, s, has("distanthorizons"), vec![k.clone()])),
            // Fabric Loader copies the mods nested in other mods here at each start and never takes old copies
            // away (FabricLoaderImpl: CACHE_DIR_NAME, PROCESSED_MODS_DIR_NAME; ModCandidateImpl.copyToDir).
            ".fabric" => split(t, &mut parts, k, "processedmods", What::FabricCopies, true),
            // Mixin exports the changed classes here for debugging and empties the folder at each start
            // (ExtensionClassExporter, github.com/FabricMC/Mixin).
            ".mixin.out" => split(t, &mut parts, k, "class", What::MixinOut, true),
            // LOD Server Support (Voxy Server Side) keeps its download records here, `.vss` under its Voxy name
            // (its README: "Nothing loading?").
            ".vss" | ".lss" => put(&mut parts, Part { name: vss_name(&low), ..Part::cache(What::VssClient, k, s, has("lss"), vec![k.clone()]) }),
            "xaero" => {
                let mut rest = s;
                for (sub, what) in [("world-map", What::XaeroMap), ("minimap", What::XaeroPoints)] {
                    if let Some(d) = t.kid(k, sub) {
                        rest = rest.less(t.sum(d));
                        put(&mut parts, Part::new(what, d, t.sum(d)));
                    }
                }
                put(&mut parts, Part { name, ..Part::new(What::Other, k, rest) });
            }
            "xaeroworldmap" => put(&mut parts, simple(What::XaeroMap)),
            n if n.starts_with("xaerowaypoints") => put(&mut parts, simple(What::XaeroPoints)),
            "journeymap" => put(&mut parts, simple(What::JourneyMap)),
            // Replays and recordings one made (the mods' sources): ReplayMod's `replay_recordings` and
            // `replay_videos` (ReplayMod.java, VideoRenderer), Flashback's `flashback` (its replays and editor
            // states), Simple Voice Chat's `voicechat_recordings`, AudioPlayer's `audioplayer_uploads`.
            "replay_recordings" | "replay_videos" => put(&mut parts, Part { name: "ReplayMod".into(), ..simple(What::Recordings) }),
            "flashback" => put(&mut parts, Part { name: "Flashback".into(), ..simple(What::Recordings) }),
            "voicechat_recordings" => put(&mut parts, Part { name: "Simple Voice Chat".into(), ..simple(What::Recordings) }),
            "audioplayer_uploads" => put(&mut parts, Part { name: "AudioPlayer".into(), ..simple(What::Recordings) }),
            // ReplayMod's files to play a replay, which it deletes itself after a week (ReplayMod: `.replay_cache`).
            ".replay_cache" => put(&mut parts, Part { name: "ReplayMod".into(), ..Part::cache(What::ReplayCache, k, s, has("replaymod"), vec![k.clone()]) }),
            // Copies of worlds: the game's own and FTB Backups 2's `backups`, Advanced Backups' `backups/<world>`,
            // FTB Backups 3's `ftbbackups3`, Simple Backups' `simplebackups`, Textile Backup's `backup`.
            "backups" | "ftbbackups3" | "simplebackups" => put(&mut parts, simple(What::WorldBackups)),
            "backup" if has("textile_backup") || crate::world::copies_all::textile(root) => put(&mut parts, simple(What::WorldBackups)),
            // Maps drawn for the browser, by the world's server (BlueMap, squaremap, Dynmap: their `web` folders).
            "bluemap" => put(&mut parts, Part { name: "BlueMap".into(), ..simple(What::WebMap) }),
            "squaremap" => put(&mut parts, Part { name: "squaremap".into(), ..simple(What::WebMap) }),
            "dynmap" => put(&mut parts, Part { name: "Dynmap".into(), ..simple(What::WebMap) }),
            // VoxelMap's map of servers (its `voxelmap` folder; a world of one's own keeps it in the world).
            "voxelmap" => put(&mut parts, simple(What::VoxelMap)),
            // Litematica's and Create's schematics.
            "schematics" => put(&mut parts, simple(What::Schematics)),
            // Farsight keeps the land servers sent in `farsightpreview` (multiplayer only).
            "farsightpreview" => put(&mut parts, Part { name: "Farsight".into(), ..Part::cache(What::Farsight, k, s, has("farsight_view"), vec![k.clone()]) }),
            // Essential's own folder: mostly what it downloaded, but its sign-in to accounts too: never offered.
            "essential" => put(&mut parts, Part { name: "Essential".into(), ..simple(What::Essential) }),
            _ => put(&mut parts, Part { name, ..simple(What::Other) }),
        }
    }
    for (name, bytes) in t.kept(root) {
        let what = if name.starts_with("launcher_") { What::Launcher } else { What::Loose };
        put(&mut parts, Part::new(what, root, Size { bytes: *bytes, files: 1, newest: 0 }));
    }
    parts.sort_by_key(|p| std::cmp::Reverse(p.size.bytes));
    (parts, worlds)
}

/// The other launchers with their games, the one shown among them.
fn others(job: &Job, t: &Tree) -> Vec<Other> {
    let mut out = Vec::new();
    for p in &job.others {
        let total = t.sum(&p.dir).bytes;
        let games: Vec<(String, PathBuf, u64, bool)> = p.games.iter().map(|(n, g)| (n.clone(), g.clone(), t.sum(g).bytes, same(g, &job.root))).collect();
        let inside: u64 = games.iter().filter(|g| g.1.starts_with(&p.dir)).map(|g| g.2).sum();
        let outside: u64 = games.iter().filter(|g| !g.1.starts_with(&p.dir)).map(|g| g.2).sum();
        if total + outside > 0 {
            out.push(Other { title: p.title.clone(), dir: p.dir.clone(), total: total + outside, shared: total.saturating_sub(inside), games });
        }
    }
    out
}

fn same(a: &Path, b: &Path) -> bool {
    a == b || fs::canonicalize(a).ok().is_some_and(|a| fs::canonicalize(b).ok() == Some(a))
}

pub(super) fn vss_name(folder: &str) -> String {
    if folder.starts_with(".lss") || folder.starts_with("lss") { "LOD Server Support" } else { "Voxy Server Side" }.to_string()
}

/// The entries of a small folder, read now (logs, crash reports): (name, size).
fn files_in(dir: &Path) -> impl Iterator<Item = (String, Size)> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let m = e.metadata().ok()?;
        let size = if m.is_dir() { Size { bytes: crate::game::changes::size_of(&e.path()).0, files: 1, newest: secs(&m) } } else { Size { bytes: m.len(), files: 1, newest: secs(&m) } };
        Some((e.file_name().to_string_lossy().into_owned(), size))
    })
}

/// A folder of which one sub-folder is a known cache that comes back by itself; the rest is shown as unknown.
fn split(t: &Tree, parts: &mut Vec<Part>, dir: &Path, sub: &str, what: What, installed: bool) {
    let mut rest = t.sum(dir);
    if let Some(d) = t.kid(dir, sub) {
        rest = rest.less(t.sum(d));
        let p = Part::cache(what, d, t.sum(d), installed, vec![d.clone()]);
        if p.size.files > 0 {
            parts.push(p);
        }
    }
    if rest.files > 0 {
        parts.push(Part { name: named(dir), ..Part::new(What::Other, dir, rest) });
    }
}

/// A world's parts: the land of each dimension, the players, its data, its data packs, the mods' caches.
fn world_parts(t: &Tree, w: &Path, has: &dyn Fn(&str) -> bool) -> WorldSpace {
    let name = named(w);
    let total = t.sum(w);
    let mut parts = Vec::new();
    let in_world = |p: Part| Part { world: name.clone(), ..p };
    // The dimensions: since 26.2 each in `dimensions/<namespace>/<name>`; before, the Overworld in the world's own
    // folder, the Nether in DIM-1 and the End in DIM1, other dimensions already in `dimensions`.
    let mut dims: Vec<(String, PathBuf)> = Vec::new();
    if ["region", "entities", "poi"].iter().any(|d| t.kid(w, d).is_some()) {
        dims.push(("minecraft:overworld".into(), w.to_path_buf()));
    }
    for (folder, id) in [("DIM-1", "minecraft:the_nether"), ("DIM1", "minecraft:the_end")] {
        if let Some(d) = t.kid(w, folder) {
            dims.push((id.into(), d.clone()));
        }
    }
    if let Some(all) = t.kid(w, "dimensions") {
        for ns in t.kids(all) {
            for d in t.kids(ns) {
                dims.push((format!("{}:{}", named(ns), named(d)), d.clone()));
            }
        }
    }
    let mut data_dirs: Vec<PathBuf> = t.kid(w, "data").cloned().into_iter().collect();
    for (id, dir) in &dims {
        let mut land = Size::default();
        let mut shown = None;
        for sub in ["region", "entities", "poi"] {
            if let Some(d) = t.kid(dir, sub) {
                land.add(t.sum(d));
                shown.get_or_insert(d.clone());
            }
        }
        parts.push(in_world(Part { dim: id.clone(), ..Part::new(What::Terrain, shown.as_deref().unwrap_or(dir), land) }));
        data_dirs.extend(t.kid(dir, "data").filter(|d| !data_dirs.contains(d)).cloned());
    }
    // Distant Horizons keeps a dimension's far land in its `data` folder (its wiki: FAQ, "Where is LOD data
    // stored?"); in a world of one's own it makes it by itself, with its Distant Generator ("How can I pre-generate
    // LODs?").
    let (mut data, mut dh, mut dh_files) = (Size::default(), Size::default(), Vec::new());
    for d in &data_dirs {
        let mut here = Size::default();
        for (n, b) in t.kept(d).iter().filter(|(n, _)| n.starts_with(DH_FILE)) {
            here.add(Size { bytes: *b, files: 1, newest: 0 });
            dh_files.push(d.join(n));
        }
        dh.add(here);
        data.add(t.sum(d).less(here));
    }
    if dh.files > 0 {
        let shown = dh_files.first().cloned().unwrap_or_default();
        parts.push(in_world(Part { name: "Distant Horizons".into(), ..Part::cache(What::Dh, &shown, dh, has("distanthorizons"), dh_files) }));
    }
    if let Some(d) = data_dirs.first() {
        parts.push(in_world(Part::new(What::WorldData, d, data)));
    }
    let mut players = Size::default();
    let mut shown = None;
    for sub in ["players", "playerdata", "advancements", "stats"] {
        if let Some(d) = t.kid(w, sub) {
            players.add(t.sum(d));
            shown.get_or_insert(d.clone());
        }
    }
    if let Some(d) = shown {
        parts.push(in_world(Part::new(What::Players, &d, players)));
    }
    if let Some(d) = t.kid(w, "datapacks") {
        parts.push(in_world(Part::new(What::Datapacks, d, t.sum(d))));
    }
    // Voxy keeps a world's far land in the world's own `voxy` folder (VoxyClientInstance.getBasePath) and builds it
    // from the chunks it sees; `/voxy import current` builds a whole dimension from the world's files
    // (VoxyCommands.importCurrentWorldIn).
    if let Some(d) = t.kid(w, "voxy") {
        // Voxygen writes down in the world's `voxyworldgenv3` folder the chunks it already gave Voxy, per player, and
        // starts with an empty list when the file is not there (LedgerStore in its jar): the list goes with Voxy's far
        // land, or Voxygen would not build that land again.
        let (mut size, mut remove) = (t.sum(d), vec![d.clone()]);
        if let Some(l) = t.kid(w, "voxyworldgenv3") {
            size.add(t.sum(l));
            remove.push(l.clone());
        }
        parts.push(in_world(Part { name: "Voxy".into(), ..Part::cache(What::Voxy, d, size, has("voxy"), remove) }));
    }
    // LOD Server Support's store of ready far land, `<world>/vss-lod` under its Voxy Server Side name: "It is
    // DERIVED data — deleting vss-lod/ is always safe" (LodStores.java, github.com/VoX/lod-server-support).
    for folder in ["vss-lod", "lss-lod"] {
        if let Some(d) = t.kid(w, folder) {
            parts.push(in_world(Part { name: vss_name(folder), ..Part::cache(What::Vss, d, t.sum(d), has("lss"), vec![d.clone()]) }));
        }
    }
    // Ledger's log of who changed which block, to roll it back: `ledger.sqlite` (its config, `database.location`).
    let mut log = Size::default();
    t.kept(w).iter().filter(|(n, _)| n.starts_with(LEDGER_FILE)).for_each(|(_, b)| log.add(Size { bytes: *b, files: 1, newest: 0 }));
    if log.files > 0 {
        parts.push(in_world(Part { name: "Ledger".into(), ..Part::new(What::BlockLog, &w.join(LEDGER_FILE), log) }));
    }
    // Fast Backups keeps its copies of the world inside it, in `.git` and `.fastback`.
    for folder in [".fastback", ".git"] {
        if let Some(d) = t.kid(w, folder) {
            parts.push(in_world(Part::new(What::WorldBackups, d, t.sum(d))));
        }
    }
    // Voices kept with the world: AudioPlayer's `audio_player_data`, Voice Chat Recording's `player_audios`.
    for (folder, by) in [("audio_player_data", "AudioPlayer"), ("player_audios", "Voice Chat Recording")] {
        if let Some(d) = t.kid(w, folder) {
            parts.push(in_world(Part { name: by.into(), ..Part::new(What::Recordings, d, t.sum(d)) }));
        }
    }
    let mut taken = Size::default();
    parts.iter().for_each(|p| taken.add(p.size));
    parts.push(in_world(Part::new(What::WorldRest, w, total.less(taken))));
    parts.retain(|p| p.size.files > 0);
    parts.sort_by_key(|p| std::cmp::Reverse(p.size.bytes));
    WorldSpace { name, dir: w.to_path_buf(), total, parts }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::space::clean::may_remove;
    use crate::game::space::count;
    use crate::game::space::tests::*;

    /// A mod kept once by two backups (`changes::share`) is counted once: in the copies, in the whole folder, and in
    /// what deleting the old ones frees.
    #[test]
    fn the_same_copy_counted_once() {
        use crate::game::changes::{backup, backup_dir, share, write_journal};
        let root = game("space-shared");
        let (old, new) = ("2026-09-01_10-00-00", "2026-11-19_10-00-00");
        for stamp in [old, new] {
            file(&root.join("mods/e4mc.jar"), 50_000);
            write_journal(&root, stamp, &[backup(&root, &root.join("mods/e4mc.jar"), stamp).unwrap()]);
        }
        // The old one a month and more ago, by its journal's time.
        let j = backup_dir(&root).join(old).join("journal.json");
        let text = fs::read_to_string(&j).unwrap();
        let t: serde_json::Value = serde_json::from_str(&text).unwrap();
        fs::write(&j, text.replace(&t["time"].to_string(), "1788000000")).unwrap();
        share(&root);
        let c = count(&job(&root, &["voxy", "lss"], true));
        assert_eq!(c.parts.iter().map(|p| p.size.bytes).sum::<u64>(), c.total.bytes, "every byte is in one part");
        let kept = part(&c, What::Backups).size.bytes + part(&c, What::OldBackups).size.bytes;
        assert_eq!(kept, 50_000 + fs::metadata(j).unwrap().len() + fs::metadata(backup_dir(&root).join(new).join("journal.json")).unwrap().len());
        assert!(part(&c, What::OldBackups).size.bytes < 50_000, "the newer batch keeps the mod: deleting the old one frees only its journal");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_file(root.with_extension("tsv"));
    }

    /// The parts add up to the folder; each known thing is where it should be, with its mark; a world's caches are
    /// apart from the world; the mod that is gone leaves a leftover.
    #[test]
    fn parts_of_a_game() {
        let root = game("space-parts");
        let c = count(&job(&root, &["voxy", "lss"], true));
        let sum: u64 = c.parts.iter().map(|p| p.size.bytes).sum();
        assert_eq!(sum, c.total.bytes, "every byte is in one part");
        let world = part(&c, What::World);
        assert_eq!((world.size.bytes, world.label), (100 + 4000 + 1000 + 10 + 50, Label::Yours));
        assert_eq!((part(&c, What::Voxy).label, part(&c, What::Vss).label, part(&c, What::Dh).label), (Label::Regen, Label::Regen, Label::Leftover));
        assert_eq!(part(&c, What::Dh).size.bytes, 3000);
        // Voxygen's list of what it built goes with Voxy's far land, or it would not build it again.
        assert_eq!(part(&c, What::Voxy).size.bytes, 2030);
        assert!(matches!(&part(&c, What::Voxy).clean, Some(Clean::Paths(l)) if l.len() == 2));
        assert_eq!((part(&c, What::Screenshots).label, part(&c, What::XaeroMap).label), (Label::Yours, Label::Yours));
        assert!(part(&c, What::Screenshots).clean.is_none() && part(&c, What::XaeroMap).clean.is_none(), "the player's own is never offered");
        assert_eq!(part(&c, What::FabricCopies).label, Label::Regen);
        assert_eq!((part(&c, What::OldLogs).size.bytes, part(&c, What::Logs).size.bytes), (9, 1));
        assert_eq!((part(&c, What::Launcher).size.bytes, part(&c, What::Loose).size.bytes), (6, 5));
        let other = c.parts.iter().find(|p| p.what == What::Other).unwrap();
        assert_eq!((other.name.as_str(), other.label, other.clean.is_none()), ("wover-packs", Label::Unknown, true));
        let w = c.world(&root.join("saves").join("Дом")).unwrap();
        let land: Vec<(String, u64)> = w.parts.iter().filter(|p| p.what == What::Terrain).map(|p| (p.dim.clone(), p.size.bytes)).collect();
        assert_eq!(land, [("minecraft:overworld".to_string(), 4000), ("minecraft:the_nether".to_string(), 1000)]);
        assert_eq!(w.parts.iter().map(|p| p.size.bytes).sum::<u64>(), w.total.bytes);
        // Without Voxy the folder of it is a leftover; with all mods gone, every cache is.
        let c = count(&job(&root, &[], false));
        assert_eq!((part(&c, What::Voxy).label, part(&c, What::Vss).label), (Label::Leftover, Label::Leftover));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_file(root.with_extension("tsv"));
    }

    /// Folders of mods that take much room: recordings and copies of worlds are the player's own and never offered,
    /// a web map is drawn again but not offered, ReplayMod's files for watching may go, Ledger's log stays with its
    /// world.
    #[test]
    fn folders_of_heavy_mods() {
        let root = game("space-heavy");
        let w = root.join("saves").join("Дом");
        file(&root.join("replay_recordings/a.mcpr"), 100);
        file(&root.join("replay_videos/a.mp4"), 50);
        file(&root.join(".replay_cache/a.cache"), 40);
        file(&root.join("backups/2026-11-16_Дом.zip"), 300);
        file(&root.join("backup/Дом/2026.11.17_10-00-00.zip"), 30); // Textile Backup's, the mod itself gone
        file(&root.join("bluemap/web/maps/world/tiles/1/x0/z0.prbm"), 60);
        file(&root.join("schematics/house.litematic"), 20);
        file(&w.join("ledger.sqlite"), 70);
        file(&w.join(".fastback/x"), 10);
        let c = count(&job(&root, &["replaymod"], true));
        let rec = part(&c, What::Recordings);
        assert_eq!((rec.name.as_str(), rec.size.bytes, rec.label, rec.clean.is_none()), ("ReplayMod", 150, Label::Yours, true), "two folders, one row");
        assert_eq!(part(&c, What::WorldBackups).size.bytes, 330);
        assert_eq!((part(&c, What::WorldBackups).label, part(&c, What::WorldBackups).clean.is_none()), (Label::Yours, true));
        assert_eq!((part(&c, What::WebMap).label, part(&c, What::WebMap).clean.is_none()), (Label::Regen, true), "drawn again, but hours of work");
        assert!(part(&c, What::ReplayCache).freeable() && may_remove(&root, &root.join(".replay_cache")));
        assert_eq!(part(&c, What::Schematics).label, Label::Yours);
        let ws = c.world(&w).unwrap();
        let log = ws.parts.iter().find(|p| p.what == What::BlockLog).unwrap();
        assert_eq!((log.size.bytes, log.label), (70, Label::Yours));
        assert!(ws.parts.iter().any(|p| p.what == What::WorldBackups && p.size.bytes == 10));
        assert_eq!(ws.parts.iter().map(|p| p.size.bytes).sum::<u64>(), ws.total.bytes, "every byte of the world in one part");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_file(root.with_extension("tsv"));
    }
}
