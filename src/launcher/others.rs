//! Games of other launchers: the instances of Prism Launcher, Modrinth App, CurseForge App and ATLauncher. Each
//! has its own game folder (mods, config, saves) laid out like `.minecraft`, so Modivi works in it as it is. Only
//! the game version and the mod loader are kept elsewhere: Prism writes them in `mmc-pack.json` next to the folder,
//! Modrinth App in its database (SQLite, read with the copy inside Windows, so the exe carries no SQLite of its
//! own), CurseForge App in `minecraftinstance.json` and ATLauncher in `instance.json`, both inside the game folder.
//! These launchers start the game and choose its loader and memory themselves, so Modivi leaves those to them.
//! Their own files are only read, but for two things (owner's decisions 23.11 and 23.12): a new instance for someone
//! else's pack, made as the launcher makes one (`prism_entry`, `modrinth_entry`), and taken back by «Вернуть»; and
//! Prism's records of the mods, which follow the files Modivi changes (`launcher::prism`).

use crate::game::scan::read_json;
use crate::game::model::Profile;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const PRISM: &str = "prism";
pub const MODRINTH: &str = "modrinth";
pub const CURSEFORGE: &str = "curseforge";
pub const ATLAUNCHER: &str = "atlauncher";

/// The order the launchers' games are listed in, each launcher under its own heading.
const ORDER: [&str; 4] = [PRISM, MODRINTH, CURSEFORGE, ATLAUNCHER];

/// A game of another launcher.
#[derive(Clone, Debug)]
pub struct Instance {
    pub name: String,     // as the launcher shows it
    pub dir: PathBuf,     // its game folder: mods, config, saves
    pub profile: Profile, // its game version and loader; `profile.launcher` says whose it is
    pub played: u64,      // when it was last played (Unix seconds), 0 if never
}

/// The launcher's own name, the same in every language.
pub fn title(launcher: &str) -> &'static str {
    match launcher {
        PRISM => "Prism Launcher",
        MODRINTH => "Modrinth App",
        CURSEFORGE => "CurseForge App",
        ATLAUNCHER => "ATLauncher",
        _ => "",
    }
}

/// Every game of the other launchers on this computer: launcher by launcher (`ORDER`), each one's last played first.
pub fn all() -> Vec<Instance> {
    let mut list: Vec<Instance> = prism_home().map(|h| prism(&h)).unwrap_or_default();
    list.extend(modrinth());
    list.extend(curseforge_homes().iter().flat_map(|h| curseforge(h)));
    list.extend(atlauncher_homes().iter().flat_map(|h| atlauncher(h)));
    arrange(list)
}

/// Each launcher's own folder, where it is there: its game versions, libraries and Java, and usually its games too
/// (for «Место на диске»; a game kept elsewhere is in `all` all the same).
pub fn homes() -> Vec<(&'static str, PathBuf)> {
    let mut list: Vec<(&'static str, PathBuf)> = prism_home().into_iter().map(|h| (PRISM, h)).collect();
    if cfg!(windows) {
        list.extend(var("APPDATA").map(|a| (MODRINTH, a.join("ModrinthApp"))));
    }
    list.extend(curseforge_homes().into_iter().map(|h| (CURSEFORGE, h)));
    list.extend(atlauncher_homes().into_iter().map(|h| (ATLAUNCHER, h)));
    list.retain(|(_, h)| h.is_dir());
    list
}

/// Each game once (two places to look may be one folder, through a link), launcher by launcher.
fn arrange(mut list: Vec<Instance>) -> Vec<Instance> {
    let mut seen = HashSet::new();
    list.retain(|i| seen.insert(fs::canonicalize(&i.dir).unwrap_or_else(|_| i.dir.clone())));
    let order = |i: &Instance| ORDER.iter().position(|l| *l == i.profile.launcher).unwrap_or(ORDER.len());
    list.sort_by(|a, b| (order(a), b.played, a.name.to_lowercase()).cmp(&(order(b), a.played, b.name.to_lowercase())));
    list
}

/// The game of another launcher whose folder this is, if it is one.
pub fn at(dir: &Path) -> Option<Instance> {
    // A Prism instance keeps its files right above its game folder, wherever Prism lives. Its home (the game's jar
    // is in its libraries) is the one it is in, when its settings are there: a portable Prism keeps them next to
    // itself; else the installed one's.
    if let Some(inst) = dir.parent().filter(|i| i.join("mmc-pack.json").is_file()) {
        let home = prism_of(inst).unwrap_or_else(|| inst.parent().and_then(Path::parent).unwrap_or(inst).to_path_buf());
        return prism_instance(inst, &home).filter(|i| same(&i.dir, dir));
    }
    // CurseForge App and ATLauncher keep theirs in the game folder itself, wherever it was moved.
    if dir.join("minecraftinstance.json").is_file() {
        return curseforge_instance(dir);
    }
    if let Some(i) = atlauncher_instance(dir) {
        return Some(i);
    }
    modrinth().into_iter().find(|i| same(&i.dir, dir))
}

fn same(a: &Path, b: &Path) -> bool {
    a == b || fs::canonicalize(a).ok().is_some_and(|a| fs::canonicalize(b).ok() == Some(a))
}

fn var(v: &str) -> Option<PathBuf> {
    #[cfg(test)]
    if let Some(dir) = APPS.with_borrow(Clone::clone) {
        return Some(dir); // whichever it is: a test is not to see this computer's own folders
    }
    std::env::var_os(v).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
}

#[cfg(test)]
thread_local! {
    /// The folder a test that makes a game in another launcher has in place of this computer's: the user's own, and the
    /// one for programs' data (`var`). Prism is in "PrismLauncher" there on every system.
    pub(crate) static APPS: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// The sub-folders of `dir` (the launcher's games), but not its own ("_LAUNCHER_TEMP", ".hidden").
fn games_in(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| !e.file_name().to_string_lossy().starts_with(['_', '.'])).map(|e| e.path())
}

// ---------- Prism Launcher ----------

/// Where Prism keeps its settings and instances (an installed Prism; a portable one keeps them next to itself).
fn prism_home() -> Option<PathBuf> {
    #[cfg(test)]
    if let Some(dir) = APPS.with_borrow(Clone::clone) {
        return Some(dir.join("PrismLauncher"));
    }
    if cfg!(windows) {
        var("APPDATA").map(|a| a.join("PrismLauncher"))
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support/PrismLauncher"))
    } else {
        let home = var("HOME")?;
        let usual = var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share")).join("PrismLauncher");
        let flatpak = home.join(".var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher");
        Some(if !usual.is_dir() && flatpak.is_dir() { flatpak } else { usual })
    }
}

/// The Prism that instance `inst` is of, by its folder: a portable one has its settings beside the instances; else the
/// installed one.
pub(super) fn prism_of(inst: &Path) -> Option<PathBuf> {
    let up = inst.parent().and_then(Path::parent);
    up.filter(|h| h.join("prismlauncher.cfg").is_file()).map(Path::to_path_buf).or_else(prism_home)
}

/// A value of Prism's settings files ("key=value" lines; a value with odd letters is in quotes, with \ escapes).
pub(super) fn ini(text: &str, key: &str) -> Option<String> {
    let v = text.lines().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='))?.trim();
    let v = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(v);
    let mut out = String::new();
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(x) => out.push(x),
            None => {}
        }
    }
    Some(out)
}

fn prism(home: &Path) -> Vec<Instance> {
    games_in(&prism_instances(home)).filter_map(|inst| prism_instance(&inst, home)).collect()
}

/// Where Prism keeps its instances: "instances" in its folder, unless its settings name another.
fn prism_instances(home: &Path) -> PathBuf {
    let cfg = fs::read_to_string(home.join("prismlauncher.cfg")).unwrap_or_default();
    home.join(ini(&cfg, "InstanceDir").filter(|d| !d.is_empty()).unwrap_or_else(|| "instances".into()))
}

/// Where a new instance's folders go, for each launcher Modivi can make one in: Prism's instances, Modrinth App's
/// "profiles" (when its database is one Modivi knows, `modrinth_known`).
pub fn new_places() -> Vec<(&'static str, PathBuf)> {
    // Prism only where it has been set up: its settings file is there.
    let prism = prism_home().filter(|h| h.join("prismlauncher.cfg").is_file());
    let mut out: Vec<(&'static str, PathBuf)> = prism.map(|h| (PRISM, prism_instances(&h))).into_iter().collect();
    out.extend(modrinth_data().map(|d| (MODRINTH, d.join("profiles"))));
    out
}

/// Writes what makes game folder `root` (`<instance>/minecraft`, made here) a new Prism instance for game `p`, named
/// `name`, as Prism writes a new one: `instance.cfg` and `mmc-pack.json` beside it. Prism fetches the game, its
/// libraries and the loader itself at the first start. The steps go with the undo (they are new files). `again`: written
/// before, and Prism may have added to them since. When they do not go, neither stays.
pub fn prism_entry(root: &Path, p: &Profile, name: &str, again: bool, stamp: &str) -> Result<Vec<crate::game::changes::Undo>, String> {
    let inst = root.parent().ok_or_else(|| t!("net-install-gone", name = name))?;
    // Prism takes a folder with "instance.cfg" for an instance: it is written last.
    let files = ["mmc-pack.json", "instance.cfg"];
    if inst.join("instance.cfg").exists() {
        let own = |f: &str| crate::game::changes::Undo { new: Some(f.into()), base: Some(inst.to_path_buf()), ..Default::default() };
        return if again { Ok(files.map(own).into()) } else { Err(t!("net-install-there", name = name)) };
    }
    let quoted = format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""));
    let cfg = format!("[General]\nConfigVersion=1.2\nInstanceType=OneSix\niconKey=default\nname={quoted}\n");
    let mut parts = vec![json!({ "uid": "net.minecraft", "version": p.mc, "important": true })];
    match p.loader.as_str() {
        "fabric" | "quilt" => {
            parts.push(json!({ "uid": "net.fabricmc.intermediary", "version": p.mc, "dependencyOnly": true }));
            let uid = if p.loader == "fabric" { "net.fabricmc.fabric-loader" } else { "org.quiltmc.quilt-loader" };
            parts.push(json!({ "uid": uid, "version": p.loader_ver }));
        }
        "neoforge" => parts.push(json!({ "uid": "net.neoforged", "version": p.loader_ver })),
        "forge" => parts.push(json!({ "uid": "net.minecraftforge", "version": p.loader_ver })),
        _ => {}
    }
    let pack = serde_json::to_string_pretty(&json!({ "components": parts, "formatVersion": 1 })).map_err(|e| e.to_string())?;
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let write = |(file, text): (&str, &str)| crate::game::changes::write_in(root, inst, &inst.join(file), text, stamp);
    files.into_iter().zip([pack.as_str(), cfg.as_str()]).map(write).collect::<Result<_, _>>().inspect_err(|_| {
        files.iter().for_each(|f| { let _ = fs::remove_file(inst.join(f)); });
    })
}

/// What Prism puts a game together from besides the game itself and a loader: its library for windows, sound and input,
/// Java, the names Fabric and Quilt ask for, and OptiFine added by hand.
const PRISM_PARTS: [&str; 8] =
    ["org.lwjgl", "org.lwjgl3", "net.minecraft.java", "net.adoptium.java", "com.azul.java", "com.ibm.java", "net.fabricmc.intermediary", "optifine.Optifine"];

/// One Prism instance: `instance.cfg` (its name, when it was played) and `mmc-pack.json` (what it is made of).
fn prism_instance(inst: &Path, home: &Path) -> Option<Instance> {
    let cfg = fs::read_to_string(inst.join("instance.cfg")).ok()?;
    let pack: Value = read_json(&inst.join("mmc-pack.json"))?;
    let id = inst.file_name()?.to_string_lossy().into_owned();
    let mut p = Profile { id: id.clone(), launcher: PRISM.into(), no_loader: true, ..Default::default() };
    for c in pack["components"].as_array()? {
        let v = c["version"].as_str().or(c["cachedVersion"].as_str()).unwrap_or_default().to_string();
        let loader = match c["uid"].as_str().unwrap_or_default() {
            "net.minecraft" => {
                p.mc = v;
                continue;
            }
            "net.fabricmc.fabric-loader" => "fabric",
            "org.quiltmc.quilt-loader" => "quilt",
            "net.neoforged" => "neoforge",
            "net.minecraftforge" => "forge",
            // Another part may be a loader Modivi does not know (LiteLoader, a jar put into the game).
            other => {
                p.no_loader &= PRISM_PARTS.contains(&other);
                continue;
            }
        };
        (p.loader, p.loader_ver, p.no_loader) = (loader.into(), v, false);
    }
    if p.mc.is_empty() {
        return None;
    }
    let jar = home.join("libraries/com/mojang/minecraft").join(&p.mc).join(format!("minecraft-{}-client.jar", p.mc));
    p.jar = jar.is_file().then_some(jar);
    // Prism plays in "minecraft"; older instances have ".minecraft", used while there is no "minecraft".
    let (plain, dot) = (inst.join("minecraft"), inst.join(".minecraft"));
    let dir = if dot.is_dir() && !plain.is_dir() { dot } else { plain };
    let name = ini(&cfg, "name").filter(|n| !n.trim().is_empty()).unwrap_or(id);
    let played = ini(&cfg, "lastLaunchTime").and_then(|t| t.parse::<u64>().ok()).map_or(0, |ms| ms / 1000);
    Some(Instance { name, dir, profile: p, played })
}

// ---------- Modrinth App ----------

/// Modrinth App's instances, as its database has them: those ready to play and those it installs at the first start.
#[cfg(windows)]
const MODRINTH_LIST: &str = "SELECT (SELECT custom_dir FROM settings LIMIT 1), i.id, i.path, i.name, s.game_version, s.loader, s.loader_version, i.last_played \
    FROM instances i JOIN instance_content_sets s ON s.id = i.applied_content_set_id WHERE i.install_stage IN ('installed', 'not_installed')";

/// The version of Modrinth App's database (its newest migration) that Modivi makes new instances in: Modrinth App
/// 0.23.3, the rows as its own `create_instance` writes them. Its database changes often; with another version a pack
/// goes to Modrinth App itself.
#[cfg(windows)]
const MODRINTH_DB: &str = "20261102120000";

/// Modrinth App's data folder: in "ModrinthApp" in the roaming folder, unless its settings moved it.
#[cfg(windows)]
fn modrinth_data() -> Option<PathBuf> {
    let app = var("APPDATA")?.join("ModrinthApp");
    let db = app.join("app.db");
    if !modrinth_known(&db) {
        return None;
    }
    let custom = crate::os::sqlite::rows(&db, "SELECT custom_dir FROM settings LIMIT 1")?.into_iter().flatten().next().unwrap_or_default();
    Some(if custom.is_empty() { app } else { PathBuf::from(custom) })
}

#[cfg(not(windows))]
fn modrinth_data() -> Option<PathBuf> {
    None
}

/// Whether Modrinth App has game `p` installed already, so a new instance of it is ready to play at once: the game
/// with its loader in its "meta/versions" (as another instance of the same game left it), and the Java the game asks
/// for among its Javas. Only Modrinth App installs a game it has not got (its Java, libraries and assets).
#[cfg(windows)]
pub fn modrinth_ready(p: &Profile) -> bool {
    let Some(data) = modrinth_data() else { return false };
    let db = var("APPDATA").map(|a| a.join("ModrinthApp").join("app.db")).unwrap_or_default();
    let java = |major: u64| crate::os::sqlite::rows(&db, "SELECT major_version FROM java_versions").unwrap_or_default().iter().any(|r| r.first().is_some_and(|v| v == &major.to_string()));
    modrinth_has(&data.join("meta").join("versions"), p, java)
}

#[cfg(not(windows))]
pub fn modrinth_ready(_: &Profile) -> bool {
    false
}

/// `modrinth_ready` for Modrinth App's versions folder `versions`, with `java` telling whether a Java of that major
/// version is there.
#[cfg(windows)]
fn modrinth_has(versions: &Path, p: &Profile, java: impl Fn(u64) -> bool) -> bool {
    let id = if p.loader.is_empty() { p.mc.clone() } else { format!("{}-{}", p.mc, p.loader_ver) };
    let jar = versions.join(&id).join(format!("{id}.jar"));
    let major = read_json(&versions.join(&p.mc).join(format!("{}.json", p.mc))).and_then(|j: Value| j["javaVersion"]["majorVersion"].as_u64());
    fs::metadata(&jar).is_ok_and(|m| m.len() > 0) && major.is_some_and(java)
}

/// Whether Modrinth App's database is the version Modivi knows how to add an instance to (`MODRINTH_DB`).
#[cfg(windows)]
fn modrinth_known(db: &Path) -> bool {
    let rows = crate::os::sqlite::rows(db, "SELECT max(version) FROM _sqlx_migrations").unwrap_or_default();
    rows.first().and_then(|r| r.first()).is_some_and(|v| v == MODRINTH_DB)
}

/// Modrinth App's database, if Modivi may write a new instance into it now: the version it knows, the app closed (an
/// open one keeps its list in memory and would not see it, or write over it).
#[cfg(windows)]
fn modrinth_db() -> Result<PathBuf, String> {
    let db = var("APPDATA").map(|a| a.join("ModrinthApp").join("app.db")).filter(|d| d.is_file()).ok_or_else(|| t!("net-install-gone", name = title(MODRINTH)))?;
    if !modrinth_known(&db) {
        return Err(t!("others-install-unknown", launcher = title(MODRINTH)));
    }
    #[cfg(test)]
    let open = made::MODRINTH_OPEN.get();
    #[cfg(not(test))]
    let open = crate::os::program_running(&["modrinth app.exe"]) != Some(false);
    if open {
        return Err(t!("others-install-busy", launcher = title(MODRINTH)));
    }
    Ok(db)
}

/// Adds game folder `root` (in Modrinth App's "profiles", made here) to Modrinth App's list as a new instance `id`
/// for game `p`, named `name`: the five rows its own `create_instance` writes, in one transaction. "Installed": made
/// only for a game Modrinth App has already (`modrinth_ready`), so it is ready to play at once. The step's undo takes
/// the instance out of the list. `again`: it is in the list already.
#[cfg(windows)]
pub fn modrinth_entry(root: &Path, p: &Profile, id: &str, name: &str, again: bool) -> Result<Vec<crate::game::changes::Undo>, String> {
    if again {
        return Ok(vec![modrinth_step(id)]);
    }
    let db = modrinth_db()?;
    // Asked again now: the game it was ready for may have gone since the question.
    if !modrinth_ready(p) {
        return Err(t!("others-install-not-ready", launcher = title(MODRINTH), mc = &p.mc));
    }
    modrinth_add(&db, root, p, id, name)
}

/// `modrinth_entry` into database `db`.
#[cfg(windows)]
fn modrinth_add(db: &Path, root: &Path, p: &Profile, id: &str, name: &str) -> Result<Vec<crate::game::changes::Undo>, String> {
    use crate::os::sqlite_write::{Val, write};
    let path = root.file_name().map(|f| f.to_string_lossy().into_owned()).ok_or_else(|| t!("net-install-gone", name = name))?;
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let now = crate::time::now() as i64;
    let set = format!("content-set:{}", crate::launcher::starter::new_uuid(name));
    let loader = if p.loader.is_empty() { "vanilla".to_string() } else { p.loader.clone() };
    let loader_ver = if p.loader.is_empty() { Val::Null } else { Val::Text(p.loader_ver.clone()) };
    let t = |s: &str| Val::Text(s.to_string());
    let overrides = r#"{"hooks":{"pre_launch":null,"wrapper":null,"post_exit":null},"visible_tabs":{"files":true,"worlds":true,"screenshots":false}}"#;
    write(db, &[
        ("INSERT INTO instances (id, path, applied_content_set_id, install_stage, launcher_feature_version, update_channel, name, icon_path, created, modified, last_played, submitted_time_played, recent_time_played) VALUES (?, ?, ?, 'installed', 'migrated_launch_hooks', 'release', ?, NULL, ?, ?, NULL, 0, 0)",
         vec![t(id), t(&path), t(&set), t(name), Val::Int(now), Val::Int(now)]),
        ("INSERT INTO instance_sync_preferences (instance_id, feature, enabled) SELECT ?, feature, new_instance_default FROM sync_feature_settings", vec![t(id)]),
        ("INSERT INTO instance_content_sets (id, instance_id, name, source_kind, status, game_version, protocol_version, loader, loader_version, created, modified) VALUES (?, ?, 'Default', 'local', 'available', ?, NULL, ?, ?, ?, ?)",
         vec![t(&set), t(id), t(&p.mc), t(&loader), loader_ver, Val::Int(now), Val::Int(now)]),
        ("INSERT INTO instance_links (instance_id, link_kind) VALUES (?, 'unmanaged')", vec![t(id)]),
        ("INSERT INTO instance_launch_overrides (instance_id, overrides) VALUES (?, jsonb(?))", vec![t(id), t(overrides)]),
    ])?;
    Ok(vec![modrinth_step(id)])
}

#[cfg(windows)]
fn modrinth_step(id: &str) -> crate::game::changes::Undo {
    crate::game::changes::Undo { dir: MODRINTH_STEP.into(), new: Some(id.to_string()), ..Default::default() }
}

#[cfg(not(windows))]
pub fn modrinth_entry(_: &Path, _: &Profile, _: &str, name: &str, _: bool) -> Result<Vec<crate::game::changes::Undo>, String> {
    Err(t!("net-install-gone", name = name))
}

/// A step of a batch that is a Modrinth App instance (its id in `new`), not a file: its undo takes the instance out
/// of Modrinth App's list (`modrinth_forget`).
pub const MODRINTH_STEP: &str = "@modrinth";

/// Takes instance `id` out of Modrinth App's list, while the app is closed: its own rows go with it (foreign keys).
/// Its game folder stays where it is.
#[cfg(windows)]
pub fn modrinth_forget(id: &str) -> Result<(), String> {
    modrinth_remove(&modrinth_db()?, id)
}

#[cfg(windows)]
fn modrinth_remove(db: &Path, id: &str) -> Result<(), String> {
    crate::os::sqlite_write::write(db, &[("DELETE FROM instances WHERE id = ?", vec![crate::os::sqlite_write::Val::Text(id.to_string())])])
}

#[cfg(not(windows))]
pub fn modrinth_forget(_: &str) -> Result<(), String> {
    Ok(())
}

/// Whether Modrinth App's list has an instance that plays in `root`; None: the list could not be read.
pub(crate) fn modrinth_has_folder(root: &Path) -> Option<bool> {
    modrinth_list().map(|l| l.iter().any(|i| i.dir == root))
}

fn modrinth() -> Vec<Instance> {
    modrinth_list().unwrap_or_default()
}

/// Modrinth App's instances, from its database. Its game folders are in "profiles" in its data folder (which can be
/// moved: the database says where), and the game itself in "meta/versions". None: there is a database, but it could not
/// be read.
#[cfg(windows)]
fn modrinth_list() -> Option<Vec<Instance>> {
    let Some(app) = var("APPDATA").map(|a| a.join("ModrinthApp")) else { return Some(Vec::new()) };
    let db = app.join("app.db");
    if !db.is_file() {
        return Some(Vec::new());
    }
    let rows = crate::os::sqlite::rows(&db, MODRINTH_LIST)?;
    let all = rows.into_iter()
        .filter_map(|r| {
            let [custom, id, path, name, mc, loader, loader_ver, played] = <[String; 8]>::try_from(r).ok()?;
            let data = if custom.is_empty() { app.clone() } else { PathBuf::from(custom) };
            let no_loader = loader == "vanilla";
            let loader = if no_loader { String::new() } else { loader };
            // The game's jar is under the loader's version ("26.3-0.20.1"), or the game's own for the plain game.
            let versions = data.join("meta").join("versions");
            let jar = [format!("{mc}-{loader_ver}"), mc.clone()]
                .into_iter()
                .map(|v| versions.join(&v).join(format!("{v}.jar")))
                .find(|j| fs::metadata(j).is_ok_and(|m| m.len() > 0));
            let profile = Profile { id, mc, loader, loader_ver, launcher: MODRINTH.into(), jar, no_loader, ..Default::default() };
            Some(Instance { name, dir: data.join("profiles").join(path), profile, played: played.parse().unwrap_or(0) })
        })
        .filter(|i| !i.profile.mc.is_empty())
        .collect();
    Some(all)
}

#[cfg(not(windows))]
fn modrinth_list() -> Option<Vec<Instance>> {
    Some(Vec::new()) // SQLite is not part of every Linux; the Modrinth App's games are not looked for there yet
}

// ---------- CurseForge App ----------

/// Where CurseForge App keeps its "modding folder" (its games are in "Instances" there), as its own help says:
/// in the user's folder on Windows, in Documents on macOS and Linux. One can move it in CurseForge's settings;
/// where it writes that down is not known, so a moved folder is found only when Modivi is started with a game in it.
fn curseforge_homes() -> Vec<PathBuf> {
    let Some(home) = var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) else { return Vec::new() };
    let docs = home.join("Documents").join("curseforge").join("minecraft");
    if cfg!(windows) { vec![home.join("curseforge").join("minecraft"), docs] } else { vec![docs] }
}

fn curseforge(home: &Path) -> Vec<Instance> {
    games_in(&home.join("Instances")).filter_map(|dir| curseforge_instance(&dir)).collect()
}

/// One CurseForge game, from its `minecraftinstance.json`: "gameVersion" is the game, "baseModLoader" the loader
/// ("name": "neoforge-21.1.206", "fabric-0.18.4-1.21.8"; "forgeVersion" is the loader's version, whichever it is),
/// null for the plain game. The game itself lies in CurseForge's own folder, which is not looked for.
fn curseforge_instance(dir: &Path) -> Option<Instance> {
    let j: Value = read_json(&dir.join("minecraftinstance.json"))?;
    let text = |v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    let base = &j["baseModLoader"];
    let mc = text(&j["gameVersion"]).or_else(|| text(&base["minecraftVersion"]))?;
    let full = text(&base["name"]).unwrap_or_default();
    let (kind, rest) = full.split_once('-').unwrap_or((&full, ""));
    let loader = match kind.to_ascii_lowercase().as_str() {
        "fabric" => "fabric",
        "quilt" => "quilt",
        "neoforge" => "neoforge",
        "forge" => "forge",
        _ => "",
    };
    let loader_ver = if loader.is_empty() { String::new() } else { text(&base["forgeVersion"]).unwrap_or_else(|| rest.split('-').next().unwrap_or("").to_string()) };
    let id = dir.file_name()?.to_string_lossy().into_owned();
    let name = text(&j["name"]).unwrap_or_else(|| id.clone());
    let played = j["lastPlayed"].as_str().map_or(0, iso_secs);
    let profile = Profile { id, mc, loader: loader.into(), loader_ver, launcher: CURSEFORGE.into(), no_loader: j.get("baseModLoader").is_some_and(Value::is_null), ..Default::default() };
    Some(Instance { name, dir: dir.to_path_buf(), profile, played })
}

/// "2025-08-29T23:33:01.8387354Z" -> Unix seconds; 0 for what is not a time after 1970 (CurseForge's "never" is
/// "0001-01-01T00:00:00").
fn iso_secs(s: &str) -> u64 {
    crate::time::secs_of(s).and_then(|t| u64::try_from(t).ok()).unwrap_or(0)
}

// ---------- ATLauncher ----------

/// Where ATLauncher lives: it keeps everything next to itself, and its installers put it here (Windows: its setup;
/// Linux: its deb, rpm and AUR packages; macOS: inside its app). Its games are in "instances" there.
fn atlauncher_homes() -> Vec<PathBuf> {
    if cfg!(windows) {
        var("APPDATA").map(|a| a.join("ATLauncher")).into_iter().collect()
    } else if cfg!(target_os = "macos") {
        let support = var("HOME").map(|h| h.join("Library/Application Support/ATLauncher"));
        [Some(PathBuf::from("/Applications/ATLauncher.app/Contents/Java")), support].into_iter().flatten().collect()
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share"))).map(|d| d.join("atlauncher")).into_iter().collect()
    }
}

fn atlauncher(home: &Path) -> Vec<Instance> {
    games_in(&home.join("instances")).filter_map(|dir| atlauncher_instance(&dir)).collect()
}

/// One ATLauncher game, from its `instance.json` ("id" is the game version, "launcher" holds the rest; the times
/// are in milliseconds). The game's jar is in ATLauncher's libraries, two folders up.
fn atlauncher_instance(dir: &Path) -> Option<Instance> {
    let j: Value = read_json(&dir.join("instance.json"))?;
    let l = &j["launcher"];
    let (mc, name) = (j["id"].as_str().filter(|s| !s.is_empty())?, l["name"].as_str().filter(|s| !s.trim().is_empty())?);
    let lv = &l["loaderVersion"];
    let loader = match lv["type"].as_str().unwrap_or_default().to_ascii_lowercase().as_str() {
        "fabric" | "legacyfabric" => "fabric",
        "quilt" => "quilt",
        "neoforge" => "neoforge",
        "forge" => "forge",
        _ => "",
    };
    let loader_ver = if loader.is_empty() { String::new() } else { lv["version"].as_str().unwrap_or_default().to_string() };
    let jar = dir.parent().and_then(Path::parent).map(|home| home.join("libraries/net/minecraft/client").join(mc).join(format!("client-{mc}.jar")));
    let profile = Profile {
        id: dir.file_name()?.to_string_lossy().into_owned(),
        mc: mc.into(),
        loader: loader.into(),
        loader_ver,
        launcher: ATLAUNCHER.into(),
        jar: jar.filter(|j| j.is_file()),
        // Its file has the class the game starts with, too: an old pack brings a loader without naming it.
        no_loader: lv.is_null() && crate::game::version_file::starts_the_game(&j),
        ..Default::default()
    };
    let played = l["lastPlayed"].as_u64().map_or(0, |ms| ms / 1000);
    Some(Instance { name: name.trim().into(), dir: dir.to_path_buf(), profile, played })
}

// ---------- opening the launcher ----------

/// How to open this launcher (the program and its arguments), if it is installed where its installer puts it.
pub fn program(launcher: &str) -> Option<(PathBuf, Vec<String>)> {
    if cfg!(windows) {
        let local = var("LOCALAPPDATA");
        let places: Vec<PathBuf> = match launcher {
            PRISM | MODRINTH => {
                let (folder, exe) = if launcher == PRISM { ("PrismLauncher", "prismlauncher.exe") } else { ("Modrinth App", "Modrinth App.exe") };
                let local = local.map(|l| [l.join("Programs").join(folder), l.join(folder)]).into_iter().flatten();
                let global = ["ProgramFiles", "ProgramFiles(x86)"].into_iter().filter_map(var).map(|p| p.join(folder));
                local.chain(global).map(|d| d.join(exe)).collect()
            }
            // CurseForge's help: in "Programs", in a folder named "CurseForge Windows" or "CurseForge".
            CURSEFORGE => ["CurseForge Windows", "CurseForge"].into_iter().filter_map(|f| Some(local.as_ref()?.join("Programs").join(f).join("CurseForge.exe"))).collect(),
            ATLAUNCHER => atlauncher_homes().into_iter().map(|h| h.join("ATLauncher.exe")).collect(),
            _ => return None,
        };
        places.into_iter().find(|p| p.is_file()).map(|p| (p, Vec::new()))
    } else if cfg!(target_os = "macos") {
        // CurseForge's app name on macOS is not known for sure: no button rather than a wrong one.
        let app = match launcher {
            PRISM => "Prism Launcher",
            MODRINTH => "Modrinth App",
            ATLAUNCHER => "ATLauncher",
            _ => return None,
        };
        Path::new(&format!("/Applications/{app}.app")).is_dir().then(|| ("open".into(), vec!["-a".into(), app.into()]))
    } else {
        let on_path = |name: &str| std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).map(|d| d.join(name)).find(|p| p.is_file());
        match launcher {
            PRISM => {
                let flatpak = var("HOME").map(|h| h.join(".local/share/flatpak/app/org.prismlauncher.PrismLauncher"));
                let flatpak = [Some(PathBuf::from("/var/lib/flatpak/app/org.prismlauncher.PrismLauncher")), flatpak].into_iter().flatten().any(|d| d.is_dir());
                on_path("prismlauncher").map(|p| (p, Vec::new())).or_else(|| flatpak.then(|| ("flatpak".into(), vec!["run".into(), "org.prismlauncher.PrismLauncher".into()])))
            }
            ATLAUNCHER => on_path("atlauncher").map(|p| (p, Vec::new())), // its packages put it in /usr/bin
            _ => None, // CurseForge App for Linux is an AppImage, kept wherever one likes
        }
    }
}

#[cfg(test)]
pub(crate) mod made {
    use super::*;
    use crate::game::changes;

    #[cfg(windows)]
    thread_local! {
        /// Whether Modrinth App is open, for a test.
        pub(crate) static MODRINTH_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// A new Prism instance: its two files beside the game folder, read back by Modivi as Prism has it (a name with
    /// quotes too); «Вернуть» takes them away.
    #[test]
    fn a_new_prism_instance() {
        let home = crate::testkit::temp("others-prism-make");
        let inst = home.join("instances").join("Пак 26.3");
        let root = inst.join("minecraft");
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let steps = prism_entry(&root, &p, "Пак \"один\" 26.3", false, "s1").unwrap();
        changes::write_journal(&root, "s1", &steps);
        let got = prism_instance(&inst, &home).unwrap();
        assert_eq!((got.name.as_str(), got.dir.as_path(), got.profile.mc.as_str(), got.profile.loader.as_str(), got.profile.loader_ver.as_str()), ("Пак \"один\" 26.3", root.as_path(), "26.3", "fabric", "0.20.1"));
        assert!(prism_entry(&root, &p, "x", false, "s2").is_err(), "made once only");
        changes::restore(&root, &changes::batches(&root)[0].path, "s3").unwrap();
        assert!(!inst.join("instance.cfg").exists() && !inst.join("mmc-pack.json").exists());
        let _ = fs::remove_dir_all(&home);
    }

    /// Modrinth App's database, laid out as 0.23.3 lays it out, with nothing in it.
    #[cfg(windows)]
    fn modrinth_lists(db: &Path) {
        use crate::os::sqlite_write::write;
        fs::write(db, b"").unwrap();
        let schema = [
            "CREATE TABLE settings (id INTEGER, custom_dir TEXT NULL)",
            "INSERT INTO settings VALUES (0, NULL)",
            "CREATE TABLE instances (id TEXT NOT NULL, path TEXT NOT NULL, applied_content_set_id TEXT NULL, install_stage TEXT NOT NULL, launcher_feature_version TEXT NOT NULL, update_channel TEXT NOT NULL DEFAULT 'release', name TEXT NOT NULL, icon_path TEXT NULL, created INTEGER NOT NULL, modified INTEGER NOT NULL, last_played INTEGER NULL, submitted_time_played INTEGER NOT NULL DEFAULT 0, recent_time_played INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (id), UNIQUE (path))",
            "CREATE TABLE instance_content_sets (id TEXT NOT NULL, instance_id TEXT NOT NULL, name TEXT NOT NULL, source_kind TEXT NOT NULL, status TEXT NOT NULL, game_version TEXT NOT NULL, protocol_version INTEGER NULL, loader TEXT NOT NULL, loader_version TEXT NULL, created INTEGER NOT NULL, modified INTEGER NOT NULL, PRIMARY KEY (id), FOREIGN KEY (instance_id) REFERENCES instances(id) ON DELETE CASCADE)",
            "CREATE TABLE sync_feature_settings (feature TEXT PRIMARY KEY, new_instance_default INTEGER NOT NULL)",
            "INSERT INTO sync_feature_settings VALUES ('screenshots', 1), ('game_options', 0)",
            "CREATE TABLE instance_sync_preferences (instance_id TEXT NOT NULL REFERENCES instances(id) ON DELETE CASCADE, feature TEXT NOT NULL, enabled INTEGER NOT NULL)",
            "CREATE TABLE instance_links (instance_id TEXT PRIMARY KEY REFERENCES instances(id) ON DELETE CASCADE, link_kind TEXT NOT NULL, modrinth_project_id TEXT NULL)",
            "CREATE TABLE instance_launch_overrides (instance_id TEXT PRIMARY KEY REFERENCES instances(id) ON DELETE CASCADE, overrides BLOB NOT NULL)",
        ];
        write(db, &schema.iter().map(|s| (*s, Vec::new())).collect::<Vec<_>>()).unwrap();
    }

    /// A folder for the other launchers' data (`APPS`) with Modrinth App in it that has game `p` ready to play.
    #[cfg(windows)]
    pub(crate) fn modrinth_app(apps: &Path, p: &Profile) {
        let app = apps.join("ModrinthApp");
        let jar = app.join("meta/versions").join(format!("{}-{}", p.mc, p.loader_ver)).join(format!("{}-{}.jar", p.mc, p.loader_ver));
        let json = app.join("meta/versions").join(&p.mc).join(format!("{}.json", p.mc));
        for (at, text) in [(jar, "jar"), (json, r#"{"javaVersion":{"majorVersion":25}}"#)] {
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        }
        let db = app.join("app.db");
        modrinth_lists(&db);
        crate::os::sqlite_write::write(&db, &[
            ("CREATE TABLE _sqlx_migrations (version BIGINT)", Vec::new()),
            ("INSERT INTO _sqlx_migrations VALUES (20261102120000)", Vec::new()),
            ("CREATE TABLE java_versions (major_version INTEGER)", Vec::new()),
            ("INSERT INTO java_versions VALUES (25)", Vec::new()),
        ]).unwrap();
    }

    /// A new Modrinth App instance, in a database laid out as Modrinth App 0.23.3 lays it out: its rows read back as
    /// Modivi reads Modrinth App's instances; taken out again, its own rows go with it.
    #[cfg(windows)]
    #[test]
    fn a_new_modrinth_instance() {
        // Ready to play only for a game Modrinth App has with its loader and its Java.
        let versions = crate::testkit::temp("others-modrinth-ready");
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        fs::create_dir_all(versions.join("26.3")).unwrap();
        fs::write(versions.join("26.3").join("26.3.json"), r#"{"javaVersion":{"majorVersion":25}}"#).unwrap();
        assert!(!modrinth_has(&versions, &p, |_| true), "no game with this loader yet");
        fs::create_dir_all(versions.join("26.3-0.20.1")).unwrap();
        fs::write(versions.join("26.3-0.20.1").join("26.3-0.20.1.jar"), "jar").unwrap();
        assert!(modrinth_has(&versions, &p, |m| m == 25));
        assert!(!modrinth_has(&versions, &p, |m| m == 21), "not the Java it asks for");
        let _ = fs::remove_dir_all(&versions);

        let dir = crate::testkit::temp("others-modrinth-make");
        let db = dir.join("app.db");
        modrinth_lists(&db);
        let root = dir.join("profiles").join("Пак 26.3");
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let id = format!("local:{}", crate::launcher::starter::new_uuid("Пак"));
        let steps = modrinth_add(&db, &root, &p, &id, "Пак 26.3").unwrap();
        assert!(root.is_dir() && steps.len() == 1 && steps[0].dir == MODRINTH_STEP);
        let rows = crate::os::sqlite::rows(&db, MODRINTH_LIST).unwrap();
        assert_eq!(rows, vec![vec![String::new(), id.clone(), "Пак 26.3".into(), "Пак 26.3".into(), "26.3".into(), "fabric".into(), "0.20.1".into(), String::new()]]);
        let count = |t: &str| crate::os::sqlite::rows(&db, &format!("SELECT count(*) FROM {t}")).unwrap()[0][0].clone();
        assert_eq!((count("instance_sync_preferences"), count("instance_links"), count("instance_launch_overrides")), ("2".into(), "1".into(), "1".into()));
        let tabs = crate::os::sqlite::rows(&db, "SELECT json(overrides) FROM instance_launch_overrides").unwrap();
        assert!(tabs[0][0].contains("\"visible_tabs\""), "stored as SQLite's JSONB, as Modrinth App stores it: {tabs:?}");
        assert!(modrinth_add(&db, &root, &p, &id, "Пак 26.3").is_err(), "the same instance twice: nothing goes in");
        modrinth_remove(&db, &id).unwrap();
        for t in ["instances", "instance_content_sets", "instance_sync_preferences", "instance_links", "instance_launch_overrides"] {
            assert_eq!(count(t), "0", "{t}");
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prism_instances() {
        let home = crate::testkit::temp("launchers-prism");
        fs::write(home.join("prismlauncher.cfg"), "[General]\nInstanceDir=instances\n").unwrap();
        let inst = home.join("instances").join("My Pack");
        fs::create_dir_all(inst.join("minecraft").join("mods")).unwrap();
        fs::write(inst.join("instance.cfg"), "[General]\nInstanceType=OneSix\nlastLaunchTime=1794629967000\nname=\"Pack \\\"one\\\"\"\n").unwrap();
        let pack = r#"{"components":[{"uid":"net.minecraft","version":"26.3"},{"uid":"net.fabricmc.intermediary","version":"26.3"},{"uid":"net.fabricmc.fabric-loader","version":"0.20.1"}],"formatVersion":1}"#;
        fs::write(inst.join("mmc-pack.json"), pack).unwrap();
        // An old one, still in ".minecraft", with NeoForge; and Prism's own folder, which is not an instance.
        let old = home.join("instances").join("old");
        fs::create_dir_all(old.join(".minecraft")).unwrap();
        fs::write(old.join("instance.cfg"), "name=Old\n").unwrap();
        fs::write(old.join("mmc-pack.json"), r#"{"components":[{"uid":"net.minecraft","cachedVersion":"1.21.1"},{"uid":"net.neoforged","version":"21.1.200"}]}"#).unwrap();
        fs::create_dir_all(home.join("instances").join("_LAUNCHER_TEMP")).unwrap();
        assert!(prism(&home).iter().all(|i| !i.profile.plain()));
        // Without a loader: as Prism makes it, with OptiFine too; not with a part that may be a loader.
        for (part, plain) in [("org.lwjgl3", true), ("optifine.Optifine", true), ("com.mumfrey.liteloader", false), ("org.multimc.jarmod.1", false)] {
            let dir = home.join("instances").join("bare");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("instance.cfg"), "name=Bare\n").unwrap();
            fs::write(dir.join("mmc-pack.json"), format!(r#"{{"components":[{{"uid":"{part}","version":"1"}},{{"uid":"net.minecraft","version":"1.12.2"}}]}}"#)).unwrap();
            let p = prism_instance(&dir, &home).unwrap().profile;
            assert_eq!((p.loader.as_str(), p.plain()), ("", plain), "{part}");
            fs::remove_dir_all(&dir).unwrap();
        }

        let mut list = prism(&home);
        list.sort_by_key(|i| i.played);
        assert_eq!(list.len(), 2);
        let (o, m) = (&list[0], &list[1]);
        assert_eq!((m.name.as_str(), m.played, m.dir.clone()), ("Pack \"one\"", 1794629967, inst.join("minecraft")));
        assert_eq!((m.profile.mc.as_str(), m.profile.loader.as_str(), m.profile.loader_ver.as_str(), m.profile.launcher.as_str()), ("26.3", "fabric", "0.20.1", PRISM));
        assert_eq!((o.name.as_str(), o.dir.clone(), o.profile.loader.as_str(), o.profile.mc.as_str()), ("Old", old.join(".minecraft"), "neoforge", "1.21.1"));
        // Found from its own folder too, as when Modivi is started with it, with the game's jar from the libraries
        // of the Prism it is in (a portable one, not the installed Prism's).
        let jar = home.join("libraries/com/mojang/minecraft/26.3/minecraft-26.3-client.jar");
        fs::create_dir_all(jar.parent().unwrap()).unwrap();
        fs::write(&jar, b"jar").unwrap();
        let found = at(&inst.join("minecraft")).unwrap();
        assert_eq!((found.name.as_str(), found.profile.jar), ("Pack \"one\"", Some(jar)));
        assert!(at(&home).is_none());
        let _ = fs::remove_dir_all(&home);
    }

    /// CurseForge App's games, with `minecraftinstance.json` as the app writes it (cut down from real ones).
    #[test]
    fn curseforge_instances() {
        let home = crate::testkit::temp("launchers-curseforge");
        let game = |name: &str, json: &[u8]| {
            let dir = home.join("Instances").join(name);
            fs::create_dir_all(dir.join("mods")).unwrap();
            fs::write(dir.join("minecraftinstance.json"), json).unwrap();
            dir
        };
        let neo = game(
            "KubeJS Tweaks 1.21.1",
            "\u{FEFF}{\"baseModLoader\":{\"forgeVersion\":\"21.1.206\",\"name\":\"neoforge-21.1.206\",\"type\":6,\"minecraftVersion\":\"1.21.1\"},\"lastPlayed\":\"2026-11-13T18:20:00.1234567Z\",\"installPath\":\"C:\\\\Users\\\\x\\\\curseforge\\\\minecraft\\\\Instances\\\\KubeJS Tweaks 1.21.1\\\\\",\"name\":\"KubeJS Tweaks\",\"gameVersion\":\"1.21.1\",\"installedAddons\":[]}".as_bytes(),
        );
        // No "forgeVersion": the loader's version comes from its name. Never played.
        let fabric = game("Fab", br#"{"baseModLoader":{"name":"fabric-0.18.4-1.21.8","type":4},"lastPlayed":"0001-01-01T00:00:00","name":"","gameVersion":"1.21.8"}"#);
        let plain = game("Plain", br#"{"baseModLoader":null,"name":"Just the game","gameVersion":"1.21.10","isVanilla":true}"#);
        game("Broken", b"{ not json");
        fs::create_dir_all(home.join("Instances").join("Empty")).unwrap();

        let mut list = curseforge(&home);
        list.sort_by(|a, b| a.name.cmp(&b.name));
        let seen: Vec<(&str, &str, &str, &str, u64)> =
            list.iter().map(|i| (i.name.as_str(), i.profile.mc.as_str(), i.profile.loader.as_str(), i.profile.loader_ver.as_str(), i.played)).collect();
        assert_eq!(seen, vec![("Fab", "1.21.8", "fabric", "0.18.4", 0), ("Just the game", "1.21.10", "", "", 0), ("KubeJS Tweaks", "1.21.1", "neoforge", "21.1.206", 1794594000)]);
        assert!(list.iter().all(|i| i.profile.launcher == CURSEFORGE && !i.profile.official() && i.profile.jar.is_none()));
        assert_eq!(list[2].dir, neo);
        assert_eq!(list.iter().map(|i| i.profile.plain()).collect::<Vec<_>>(), [false, true, false]);
        // A loader Modivi does not know is not taken for none.
        let other = game("Lite", br#"{"baseModLoader":{"name":"liteloader-1.12.2","type":3},"name":"Lite","gameVersion":"1.12.2"}"#);
        let p = curseforge_instance(&other).unwrap().profile;
        assert!(p.loader.is_empty() && !p.plain());
        // Found from its own folder, as when Modivi is started with it: wherever CurseForge was told to keep it.
        assert_eq!(at(&fabric).map(|i| i.profile.loader), Some("fabric".into()));
        assert_eq!(at(&plain).map(|i| i.name), Some("Just the game".into()));
        assert!(at(&home.join("Instances").join("Empty")).is_none());
        let _ = fs::remove_dir_all(&home);
    }

    /// ATLauncher's games, with `instance.json` as it writes it (only the fields read here, and a few more).
    #[test]
    fn atlauncher_instances() {
        let home = crate::testkit::temp("launchers-atlauncher");
        let game = |name: &str, json: &str| {
            let dir = home.join("instances").join(name);
            fs::create_dir_all(dir.join("mods")).unwrap();
            fs::write(dir.join("instance.json"), json).unwrap();
            dir
        };
        let fabric = game(
            "BigPack",
            r#"{"id":"1.21.1","type":"release","mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient","launcher":{"name":"Big Pack","pack":"Big Pack","version":"1.2","loaderVersion":{"version":"0.16.5","rawVersion":"0.16.5","recommended":false,"type":"Fabric","downloadables":{}},"lastPlayed":1794629967000,"numPlays":3,"mods":[]}}"#,
        );
        game("Neo", r#"{"id":"1.21.1","launcher":{"name":"Neo","pack":"Neo","loaderVersion":{"version":"21.1.200","type":"NeoForge"},"lastPlayed":0}}"#);
        game("Vanilla", r#"{"id":"26.3","launcher":{"name":"Vanilla 26.3","pack":"Minecraft","vanillaInstance":true}}"#);
        game("NotOne", r#"{"id":"x","name":"another launcher's file"}"#);
        // ATLauncher's copy of the game, for that version.
        let jar = home.join("libraries/net/minecraft/client/1.21.1/client-1.21.1.jar");
        fs::create_dir_all(jar.parent().unwrap()).unwrap();
        fs::write(&jar, b"jar").unwrap();

        let mut list = atlauncher(&home);
        list.sort_by(|a, b| a.name.cmp(&b.name));
        let seen: Vec<(&str, &str, &str, &str, u64)> =
            list.iter().map(|i| (i.name.as_str(), i.profile.mc.as_str(), i.profile.loader.as_str(), i.profile.loader_ver.as_str(), i.played)).collect();
        assert_eq!(seen, vec![("Big Pack", "1.21.1", "fabric", "0.16.5", 1794629967), ("Neo", "1.21.1", "neoforge", "21.1.200", 0), ("Vanilla 26.3", "26.3", "", "", 0)]);
        assert_eq!((list[0].dir.clone(), list[0].profile.jar.clone(), list[0].profile.id.as_str()), (fabric.clone(), Some(jar), "BigPack"));
        assert!(list[2].profile.jar.is_none(), "no copy of 26.3 here");
        assert!(list.iter().all(|i| i.profile.launcher == ATLAUNCHER));
        assert_eq!(list.iter().map(|i| i.profile.plain()).collect::<Vec<_>>(), [false, false, true]);
        // A loader Modivi does not know, named or only started, is not taken for none.
        for (name, json) in [
            ("Named", r#"{"id":"1.12.2","launcher":{"name":"x","loaderVersion":{"version":"1","type":"LiteLoader"}}}"#),
            ("Started", r#"{"id":"1.6.4","mainClass":"net.minecraft.launchwrapper.Launch","minecraftArguments":"--tweakClass cpw.mods.fml.common.launcher.FMLTweaker","launcher":{"name":"x"}}"#),
        ] {
            let p = atlauncher_instance(&game(name, json)).unwrap().profile;
            assert!(p.loader.is_empty() && !p.plain(), "{name}");
        }
        assert_eq!(at(&fabric).map(|i| i.name), Some("Big Pack".into()));
        assert!(at(&home.join("instances").join("NotOne")).is_none());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn times_of_curseforge() {
        assert_eq!(iso_secs("1970-01-01T00:00:00"), 0);
        assert_eq!(iso_secs("2026-11-13T18:20:00.1234567Z"), 1794594000);
        assert_eq!(iso_secs("2000-02-29T12:00:00Z"), 951825600);
        assert_eq!(iso_secs("0001-01-01T00:00:00"), 0);
        assert_eq!(iso_secs("yesterday"), 0);
        assert_eq!(iso_secs("2026-13-01T00:00:00"), 0);
    }

    /// The list shows each launcher's games together under its name, in `ORDER`, the one played last first.
    #[test]
    fn games_in_order() {
        let game = |name: &str, launcher: &str, played: u64| Instance {
            name: name.into(),
            dir: PathBuf::from(format!("/games/{launcher}/{name}")),
            profile: Profile { launcher: launcher.into(), ..Default::default() },
            played,
        };
        let list = vec![
            game("old", ATLAUNCHER, 5),
            game("b", CURSEFORGE, 0),
            game("A", CURSEFORGE, 0),
            game("fresh", CURSEFORGE, 9),
            game("pack", PRISM, 1),
            game("pack", PRISM, 1), // the same folder, found twice
            game("mr", MODRINTH, 3),
        ];
        let names: Vec<String> = arrange(list).iter().map(|i| format!("{}:{}", i.profile.launcher, i.name)).collect();
        assert_eq!(names, ["prism:pack", "modrinth:mr", "curseforge:fresh", "curseforge:A", "curseforge:b", "atlauncher:old"]);
    }

    #[test]
    fn prism_settings_values() {
        assert_eq!(ini("a=1\nname=Plain\n", "name").as_deref(), Some("Plain"));
        assert_eq!(ini("name=\"a\\\\b\"", "name").as_deref(), Some("a\\b"));
        assert_eq!(ini("lastName=x\n", "name"), None);
    }
}
