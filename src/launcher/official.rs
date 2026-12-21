//! The official launcher's own files: its list of installations (`launcher_profiles.json`), a Fabric or Quilt
//! version put in the way their installers do it, and how much memory it gives the game.

use crate::apply::Done;
use crate::game::changes::{self, Undo};
use crate::game::model::Profile;
use crate::net::{enc, get_url};
use crate::net::loaders::meta;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// The Minecraft launcher from the Microsoft Store or the Xbox app: its package name.
pub const STORE: &str = "Microsoft.4297127D64EC6_8wekyb3d8bbwe";

/// How to open the official launcher (the program and its arguments), if it is installed; the other launchers'
/// are `others::program`.
pub fn program() -> Option<(PathBuf, Vec<String>)> {
    let var = |v: &str| std::env::var_os(v).map(PathBuf::from).unwrap_or_default();
    if cfg!(windows) {
        // From the Microsoft Store or the Xbox app (opened by its app id), or from the classic installer.
        if var("LOCALAPPDATA").join("Packages").join(STORE).is_dir() {
            return Some(("explorer".into(), vec![format!("shell:AppsFolder\\{STORE}!Minecraft")]));
        }
        ["ProgramFiles(x86)", "ProgramFiles"].iter().map(|v| var(v).join("Minecraft Launcher").join("MinecraftLauncher.exe")).find(|p| p.is_file()).map(|p| (p, vec![]))
    } else if cfg!(target_os = "macos") {
        Path::new("/Applications/Minecraft.app").is_dir().then(|| ("open".into(), vec!["-a".into(), "Minecraft".into()]))
    } else {
        // The official package puts `minecraft-launcher` on the PATH; the Flatpak one is started through flatpak.
        let on_path = std::env::split_paths(&var("PATH")).map(|d| d.join("minecraft-launcher")).find(|p| p.is_file());
        let flatpak = [PathBuf::from("/var/lib/flatpak/app/com.mojang.Minecraft"), var("HOME").join(".local/share/flatpak/app/com.mojang.Minecraft")];
        on_path.map(|p| (p, vec![])).or_else(|| flatpak.iter().any(|d| d.is_dir()).then(|| ("flatpak".into(), vec!["run".into(), "com.mojang.Minecraft".into()])))
    }
}

/// The official launcher's list of installations (`launcher_profiles.json`).
pub(crate) fn launcher_read(root: &Path) -> Result<Value, String> {
    snapshot(root).map(|(j, _)| j)
}

pub(crate) fn snapshot(root: &Path) -> Result<(Value, Vec<u8>), String> {
    let bad = |e: String| format!("launcher_profiles.json: {e}");
    let bytes = fs::read(root.join("launcher_profiles.json")).map_err(|e| bad(e.to_string()))?;
    let j = serde_json::from_slice(crate::game::scan::no_bom(&bytes)).map_err(|e| bad(e.to_string()))?;
    Ok((j, bytes))
}

/// Writes the launcher's list back into its folder `home`. The old one is kept with the batch of game folder `root`
/// (so it can be undone), and the new one is put in place whole.
pub(crate) fn launcher_write(root: &Path, home: &Path, j: &Value, before: &[u8], stamp: &str) -> Result<Undo, String> {
    let text = serde_json::to_string_pretty(j).map_err(|e| e.to_string())?;
    let step = changes::keep_list(root, home, before, stamp)?;
    replace_list(home, before, text.as_bytes())?;
    Ok(step)
}

/// A new installation of the launcher whose own game folder is `root` (key `key` in the launcher's list, in its folder
/// `p.launcher_home`), named `name`, starting version `version`. The folder is made, the options and the servers' list
/// of game folder `from` are copied in (a pack's own come over them later, the copy kept in the backup), and the
/// installation is "played now", so the launcher opens with it. All of it goes with the undo.
pub(crate) fn new_install(root: &Path, p: &Profile, key: &str, name: &str, version: &str, from: Option<&Path>, stamp: &str) -> Result<Done, String> {
    use crate::launcher::others::{self, MODRINTH, PRISM};
    // Its folder is new: one there already (another pack's, a task cut short) is never written into.
    let folder = if p.launcher == PRISM { root.parent().unwrap_or(root) } else { root };
    if taken(folder) {
        return Err(t!("net-install-folder", path = folder.display().to_string()));
    }
    changes::begin_journal(root, stamp)?;
    // Another launcher's new instance: its own entry, written as that launcher writes one (`others`).
    let mut steps = match p.launcher.as_str() {
        PRISM => others::prism_entry(root, p, name, stamp)?,
        MODRINTH => others::modrinth_entry(root, p, key, name)?,
        _ => Vec::new(),
    };
    if !p.official() {
        copy_mine(root, from, stamp, &mut steps)?;
        let launcher = others::title(&p.launcher);
        return Ok(Done { log: t!("net-install-made-in", name = name, launcher = launcher), steps, freed: 0 });
    }
    crate::launcher::starter::closed()?;
    let home = p.launcher_home(root);
    let (mut j, before) = snapshot(&home)?;
    if j["profiles"][key].is_object() {
        return Err(t!("net-install-there", name = name)); // made already: a task cut short, or the queue's leftover
    }
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    copy_mine(root, from, stamp, &mut steps)?;
    crate::launcher::starter::add_own(&mut j, key, name, version, root);
    // Only its entry is the step: its undo takes just it out, whatever else the list has by then.
    put_list(&home, &j, &before)?;
    steps.push(Undo { dir: changes::INSTALL_STEP.into(), new: Some(key.into()), base: Some(home), ..Default::default() });
    Ok(Done { log: t!("net-install-made", name = name), steps, freed: 0 })
}

/// A new installation's folder is taken: there, with anything but Modivi's own folder in it.
fn taken(folder: &Path) -> bool {
    fs::read_dir(folder).is_ok_and(|d| d.flatten().any(|e| e.file_name() != "modivi"))
}

/// Writes the launcher's list whole, with no copy: the step is an entry of it (`changes::INSTALL_STEP`).
fn put_list(home: &Path, j: &Value, before: &[u8]) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(j).map_err(|e| e.to_string())?;
    replace_list(home, before, &text)
}

pub(crate) fn replace_list(home: &Path, before: &[u8], new: &[u8]) -> Result<(), String> {
    replace_using(home, before, new, crate::os::replace_kept)
}

fn replace_using(home: &Path, before: &[u8], new: &[u8], replace: impl FnOnce(&Path, &Path, &Path) -> std::io::Result<()>) -> Result<(), String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let file = "launcher_profiles.json";
    let path = home.join(file);
    let stale = || t!("net-settings-stale", file = file);
    let err = |e| changes::busy(file, &e);
    let dir = home.join(format!(".modivi-list-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir(&dir).map_err(err)?;
    let (tmp, old) = (dir.join("new"), dir.join("previous"));
    let result = (|| {
        let mut output = fs::File::create_new(&tmp).map_err(err)?;
        output.write_all(new).and_then(|()| output.sync_all()).map_err(err)?;
        drop(output);
        crate::launcher::starter::closed()?;
        if fs::read(&path).map_err(err)? != before { return Err(stale()); }
        if let Err(e) = replace(&path, &tmp, &old) {
            // ReplaceFileW may have moved the original aside before failing.
            if old.is_file() && fs::hard_link(&old, &path).is_ok() { let _ = fs::remove_file(&old); }
            return Err(err(e));
        }
        if fs::read(&old).is_ok_and(|bytes| bytes == before) {
            let _ = fs::remove_file(&old);
            return Ok(());
        }
        // The launcher won the race. Restore its exact bytes only while ours
        // are current. Never delete a third writer's intervening version.
        let displaced = dir.join("intervening");
        if fs::read(&path).map_err(err)? == new {
            crate::os::replace_kept(&path, &old, &displaced).map_err(err)?;
            if fs::read(&displaced).is_ok_and(|v| v == new) { let _ = fs::remove_file(&displaced); }
        }
        Err(stale())
    })();
    let _ = fs::remove_file(tmp);
    let _ = fs::remove_dir(dir);
    result
}

/// Where the batch keeps an installation's entry that it took out: under `@install`, named by the key's bytes in hex
/// (a key may hold any letters).
pub(crate) fn entry_file(batch: &Path, key: &str) -> PathBuf {
    batch.join(changes::INSTALL_STEP).join(format!("{}.json", key.bytes().map(|b| format!("{b:02x}")).collect::<String>()))
}

/// Takes installation `key` out of the list `j` (of the launcher's folder `home`), keeping its entry in batch `stamp`
/// of game folder `root`: the step that puts just it back.
fn take_out(root: &Path, home: &Path, j: &mut Value, key: &str, stamp: &str) -> Result<Undo, String> {
    let entry = j["profiles"].get(key).cloned().ok_or_else(|| t!("net-install-gone", name = key))?;
    let file = entry_file(&changes::backup_dir(root).join(stamp), key);
    fs::create_dir_all(file.parent().unwrap_or(root)).map_err(|e| e.to_string())?;
    fs::write(&file, serde_json::to_vec_pretty(&entry).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    if let Some(list) = j["profiles"].as_object_mut() {
        list.remove(key);
    }
    Ok(Undo { dir: changes::INSTALL_STEP.into(), old: Some(key.into()), base: Some(home.to_path_buf()), ..Default::default() })
}

/// «Вернуть» of an installation entry (`changes::INSTALL_STEP`), while the launcher is closed: one added is taken out
/// (kept, so the undo can be undone), one taken out is put back from the batch, unless one of its key is there now.
/// Only that entry changes.
pub(crate) fn install_undo(root: &Path, batch: &Path, s: &Undo, stamp: &str, done: &mut Vec<Undo>) -> Result<(), String> {
    let home = s.base.as_deref().unwrap_or(root);
    crate::launcher::starter::closed()?;
    let (mut j, before) = snapshot(home)?;
    if let Some(key) = s.new.as_deref().filter(|k| j["profiles"][*k].is_object()) {
        let step = take_out(root, home, &mut j, key, stamp)?;
        put_list(home, &j, &before)?;
        done.push(step);
    } else if let Some(key) = s.old.as_deref().filter(|k| !j["profiles"][*k].is_object()) {
        let text = fs::read(entry_file(batch, key)).map_err(|e| e.to_string())?;
        if !j["profiles"].is_object() {
            j["profiles"] = Value::Object(Default::default());
        }
        j["profiles"][key] = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
        put_list(home, &j, &before)?;
        done.push(Undo { dir: changes::INSTALL_STEP.into(), new: Some(key.into()), base: Some(home.to_path_buf()), ..Default::default() });
    }
    Ok(())
}

/// The options and the servers' list of game folder `from` copied into a new game folder `root` (a pack's own come
/// over them later, the copy kept in the backup).
fn copy_mine(root: &Path, from: Option<&Path>, stamp: &str, steps: &mut Vec<Undo>) -> Result<(), String> {
    for file in ["options.txt", "servers.dat"] {
        let src = from.map(|f| f.join(file)).filter(|s| s.is_file());
        if let Some(src) = src.filter(|_| !root.join(file).exists()) {
            let bytes = fs::read(&src).map_err(|e| e.to_string())?;
            steps.push(changes::write(root, &root.join(file), &bytes, stamp)?);
        }
    }
    Ok(())
}

/// An installation with a game folder of its own (`dir`) taken away, from the launcher's folder `root`: the whole
/// folder goes into this batch's backup first, then its entry leaves the launcher's list (the list as it was is kept).
/// «Вернуть» brings both back; nothing is deleted. Refused while its game is open.
pub(crate) fn unmake(root: &Path, key: &str, dir: &Path, stamp: &str) -> Result<Done, String> {
    let (mut j, before) = snapshot(root)?;
    let name = j["profiles"][key]["name"].as_str().filter(|n| !n.trim().is_empty()).unwrap_or(key).to_string();
    if !j["profiles"][key].is_object() {
        return Err(t!("net-install-gone", name = &name));
    }
    let others: Vec<PathBuf> = crate::launcher::starter::own_dirs(&j, root).into_iter().filter(|(k, _)| k != key).map(|(_, d)| d).collect();
    let mut keep = crate::os::user_folders();
    keep.extend(crate::launcher::others::homes().into_iter().map(|(_, h)| h));
    if !whole_game(root, dir, &others, &keep) {
        return Err(t!("net-install-unsafe", path = dir.display().to_string()));
    }
    if crate::game::scan::game_running(dir, &Profile::default()) {
        return Err(t!("net-install-open", name = &name));
    }
    let mut steps = Vec::new();
    // Inside the launcher's folder (`.minecraft/games`) its place is kept as any file's; elsewhere, with its folder.
    let here = if dir.starts_with(root) { Some(root) } else { dir.parent() };
    if let Some(here) = here.filter(|_| dir.is_dir()) {
        steps.push(changes::backup_in(root, here, dir, stamp)?);
    }
    steps.push(take_out(root, root, &mut j, key, stamp)?);
    if let Err(error) = put_list(root, &j, &before) {
        // The installation is still listed. Return its folder too.
        if let Some(step) = steps.first().filter(|s| s.dir != changes::INSTALL_STEP) {
            let copy = changes::backup_dir(root).join(stamp).join(changes::kept_dir(step)).join(changes::name(dir));
            if dir.exists() || changes::move_whole(&copy, dir).is_err() {
                changes::write_journal(root, stamp, std::slice::from_ref(step));
            }
        }
        return Err(error);
    }
    Ok(Done { log: t!("net-install-removed", name = &name), steps, freed: 0 })
}

/// Whether folder `dir` is one game's folder that may go into the backup whole: not the launcher's folder (`home`) nor
/// one it is in, not a disk's top, not one of the player's own folders (`keep`: home, Desktop, Documents, Downloads,
/// another launcher's folder) nor one holding them, not one holding another installation's folder (`others`), and a
/// game's folder at all (its mods, worlds or options are there).
fn whole_game(home: &Path, dir: &Path, others: &[PathBuf], keep: &[PathBuf]) -> bool {
    let same = |a: &Path, b: &Path| a == b || matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y);
    let holds = |p: &Path| p.starts_with(dir) || fs::canonicalize(p).ok().zip(fs::canonicalize(dir).ok()).is_some_and(|(p, d)| p.starts_with(d));
    let game = ["mods", "saves", "options.txt"].iter().any(|f| dir.join(f).exists());
    dir.parent().is_some() && !holds(home) && !keep.iter().any(|k| same(k, dir) || holds(k)) && !others.iter().any(|o| holds(o)) && game
}

/// Does what the Fabric or Quilt installer does: adds the loader's version for game version `mc` to the
/// launcher's "versions" folder and switches the launcher profile to it. For another game version the profile's
/// name follows ("fabric-loader-26.3" -> "fabric-loader-26.4") and its memory stays; the launcher downloads that
/// game itself on the next start. With no profile for the game yet (a first start with mods, or one taken away in
/// the launcher) a new one is added, as the installer adds it. An installation with a game folder of its own is the
/// only one switched, and the others that start the same version are left alone (they play other mods). The old
/// launcher_profiles.json is kept and the version's new files go with the undo, so all of it can be undone.
pub(crate) fn install_loader(root: &Path, p: &Profile, mc: &str, version: &str, stamp: &str) -> Result<Done, String> {
    let name = crate::game::model::loader_title(&p.loader);
    let base = meta(&p.loader).ok_or_else(|| t!("net-loader-by-hand", loader = &name))?;
    let profile = get_url(&format!("{base}/{}/{}/profile/json", enc(mc), enc(version)))?;
    let id = profile["id"].as_str().filter(|id| crate::game::scan::plain_name(id)).ok_or_else(|| t!("net-loader-no-profile", loader = &name))?.to_string();
    let home = p.launcher_home(root);
    let (mut j, before) = snapshot(&home)?;
    let keys = crate::launcher::starter::keys_of(&j, &home, p);
    if keys.is_empty() && !p.install.is_empty() {
        return Err(t!("net-no-launcher-profile", version = &p.id)); // its own installation is gone from the launcher
    }
    let dir = home.join("versions").join(&id);
    let text = serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?;
    let mut steps = vec![changes::write_in(root, &home, &dir.join(format!("{id}.json")), &text, stamp)?];
    let jar = dir.join(format!("{id}.jar"));
    if !jar.exists() {
        steps.push(changes::write_in(root, &home, &jar, "", stamp)?); // the launcher wants a jar there; the installer leaves it empty too
    }
    if keys.is_empty() {
        let install = crate::launcher::starter::install_name(&p.loader, mc);
        crate::launcher::starter::add_install(&mut j, &install, &id);
        steps.push(launcher_write(root, &home, &j, &before, stamp)?);
        return Ok(Done { log: crate::launcher::starter::added(&install, crate::game::model::loader_name(&p.loader), version), steps, freed: 0 });
    }
    for k in keys {
        let prof = &mut j["profiles"][&k];
        prof["lastVersionId"] = Value::String(id.clone());
        let renamed = prof["name"].as_str().filter(|_| mc != p.mc).and_then(|n| n.strip_suffix(p.mc.as_str())).map(|n| format!("{n}{mc}"));
        if let Some(name) = renamed {
            prof["name"] = Value::String(name);
        }
    }
    steps.push(launcher_write(root, &home, &j, &before, stamp)?);
    let log = if mc == p.mc { t!("net-loader-updated", loader = &name, version = version) } else { t!("net-launcher-switched", mc = mc, loader = &name, version = version) };
    Ok(Done { log, steps, freed: 0 })
}

/// The most memory the launcher lets game `p` (in game folder `root`) take, in MB.
pub fn memory(root: &Path, p: &Profile) -> Option<u32> {
    let home = p.launcher_home(root);
    let (_, own, defaults) = jvm_args(&home, p, &launcher_read(&home).ok()?)?;
    Some(xmx(own.as_deref().unwrap_or(&defaults)).unwrap_or(2048))
}

/// The most memory worth giving the game, in GB: half of the computer's (`pc`, MB), and never more than 16.
pub fn memory_cap(pc: u32) -> u32 {
    (pc / 2).min(16 * 1024) / 1024
}

/// The choices of memory offered in the settings, in GB.
pub fn memory_steps(pc: u32) -> Vec<u32> {
    [2, 3, 4, 6, 8, 10, 12, 16].into_iter().filter(|&gb| gb <= memory_cap(pc)).collect()
}

/// What the settings show chosen at first: the game's memory now (`now`, MB) if it is one of the choices,
/// else the nearest one below it.
pub fn memory_start(now: Option<u32>, pc: u32) -> u32 {
    let steps = memory_steps(pc);
    let want = now.unwrap_or(4096) / 1024;
    steps.iter().rev().find(|&&gb| gb <= want).or(steps.first()).copied().unwrap_or(0)
}

/// 4096 -> "4 ГБ", 2560 -> "2,5 ГБ".
pub fn gb_text(mb: u32) -> String {
    if mb.is_multiple_of(1024) {
        return t!("net-gb", gb = mb / 1024);
    }
    // The decimal sign is the language's: the text puts the two parts together.
    let (whole, tenth) = crate::ui::tenths(mb as f64 / 1024.0);
    t!("net-gb-tenths", whole = whole, tenth = tenth)
}

/// Game `p`'s installation in the launcher's folder `home` (`starter::install_of`): its key, its own Java arguments,
/// and the arguments the launcher uses when an installation has none.
fn jvm_args(home: &Path, p: &Profile, j: &Value) -> Option<(String, Option<String>, String)> {
    let key = crate::launcher::starter::install_of(j, home, p)?;
    let own = j["profiles"][&key]["javaArgs"].as_str().filter(|a| !a.trim().is_empty()).map(String::from);
    Some((key, own, default_jvm(home, &p.id)))
}

/// The arguments the launcher starts a version with when its profile has none: "default-user-jvm" in the
/// version's file (or in the game version a Fabric version is made from), else the old 2 GB set.
fn default_jvm(root: &Path, version: &str) -> String {
    let read = |v: &str| crate::game::scan::read_json::<Value>(&root.join("versions").join(v).join(format!("{v}.json")));
    let mut j = read(version);
    let parent = j.as_ref().and_then(|j| j["inheritsFrom"].as_str().map(String::from));
    if j.as_ref().is_none_or(|j| j["arguments"]["default-user-jvm"].is_null()) {
        j = parent.and_then(|p| read(&p));
    }
    // Entries for Windows 10 and newer: the rules there allow "windows" from a version up, or older only.
    let fits = |e: &Value| e["rules"].as_array().is_none_or(|rules| rules.iter().any(|r| r["action"] == "allow" && r["os"]["name"] == "windows" && r["os"]["versionRange"]["max"].is_null()));
    match j.as_ref().and_then(|j| j["arguments"]["default-user-jvm"].as_array()) {
        Some(list) => list
            .iter()
            .filter(|e| fits(e))
            .flat_map(|e| match &e["value"] {
                Value::Array(a) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                Value::String(s) => vec![s.clone()],
                _ => Vec::new(),
            })
            .collect::<Vec<_>>()
            .join(" "),
        None => "-Xmx2G -XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M".into(),
    }
}

/// "12G", "4096M", "4096m" -> MB.
fn size_mb(v: &str) -> Option<u32> {
    let (n, unit) = v.split_at(v.find(|c: char| !c.is_ascii_digit()).unwrap_or(v.len()));
    let n: u64 = n.parse().ok()?;
    let mb = match unit.to_ascii_lowercase().as_str() {
        "g" => n * 1024,
        "m" => n,
        "k" => n / 1024,
        "" => n >> 20,
        _ => return None,
    };
    u32::try_from(mb).ok()
}

/// The most memory set in Java arguments, in MB: the last -Xmx counts, as in Java.
fn xmx(args: &str) -> Option<u32> {
    args.split_whitespace().rev().find_map(|a| a.strip_prefix("-Xmx")).and_then(size_mb)
}

/// The arguments with the most memory set to `gb`, and the starting memory not above it.
fn with_xmx(args: &str, gb: u32) -> String {
    let mut out: Vec<String> = args
        .split_whitespace()
        .map(|a| match (a.strip_prefix("-Xmx"), a.strip_prefix("-Xms").and_then(size_mb)) {
            (Some(_), _) => format!("-Xmx{gb}G"),
            (_, Some(ms)) if ms > gb * 1024 => format!("-Xms{gb}G"),
            _ => a.to_string(),
        })
        .collect();
    if xmx(args).is_none() {
        out.insert(0, format!("-Xmx{gb}G"));
    }
    out.join(" ")
}

/// Sets how much memory the launcher gives the game, in its profile's Java arguments. A profile without
/// its own arguments gets the defaults with only the memory changed. The old launcher_profiles.json is kept.
pub(crate) fn set_memory(root: &Path, p: &Profile, gb: u32, stamp: &str) -> Result<Done, String> {
    let home = p.launcher_home(root);
    let (mut j, before) = snapshot(&home)?;
    let (key, own, defaults) = jvm_args(&home, p, &j).ok_or_else(|| t!("net-no-launcher-profile", version = &p.id))?;
    j["profiles"][&key]["javaArgs"] = Value::String(with_xmx(own.as_deref().unwrap_or(&defaults), gb));
    let step = launcher_write(root, &home, &j, &before, stamp)?;
    Ok(Done { log: t!("net-memory-set", gb = gb), steps: vec![step], freed: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_replacement_between_the_check_and_the_exchange_survives() {
        let root = crate::testkit::game_folder("risk-last-window");
        let path = root.join("launcher_profiles.json");
        let (old, ours, theirs) = (b"before", b"ours", b"theirs");
        for rename in [false, true] {
            fs::write(&path, old).unwrap();
            let result = replace_using(&root, old, ours, |dest, staged, displaced| {
                std::thread::scope(|scope| {
                    scope.spawn(|| {
                        if rename {
                            let tmp = root.join("launcher.tmp");
                            fs::write(&tmp, theirs).unwrap();
                            fs::rename(tmp, dest).unwrap();
                        } else { fs::write(dest, theirs).unwrap(); }
                    }).join().unwrap();
                });
                crate::os::replace_kept(dest, staged, displaced)
            });
            assert!(result.is_err());
            assert_eq!(fs::read(&path).unwrap(), theirs);
        }
    }

    #[test]
    fn risk_simultaneous_launcher_writer_keeps_its_change() {
        let root = crate::testkit::game_folder("risk-launcher");
        let path = root.join("launcher_profiles.json");
        fs::write(&path, br#"{"profiles":{}}"#).unwrap();
        let (mut j, before) = snapshot(&root).unwrap();
        j["profiles"]["ours"] = serde_json::json!({"name":"ours"});
        let changed = br#"{"profiles":{"other":{"name":"written elsewhere"}}}"#;
        let outside = path.clone();
        std::thread::spawn(move || fs::write(outside, changed).unwrap()).join().unwrap();
        assert!(launcher_write(&root, &root, &j, &before, "job").is_err());
        assert_eq!(fs::read(path).unwrap(), changed);
    }


    /// «Убрать установку» moves only one game's folder whole: not a disk's top, not the player's own folders or one
    /// holding them, not one holding the launcher's folder or another installation's, and not one without a game in it.
    #[test]
    fn only_a_games_folder_goes_whole() {
        let base = crate::testkit::temp("official-whole");
        let (home, desk, game, other) = (base.join(".minecraft"), base.join("Desktop"), base.join("Игры").join("Сборка"), base.join("Игры").join("Другая"));
        for d in [&home, &desk, &game.join("mods"), &other.join("saves")] {
            fs::create_dir_all(d).unwrap();
        }
        let keep = [desk.clone()];
        assert!(whole_game(&home, &game, std::slice::from_ref(&other), &keep), "one game's folder");
        assert!(!whole_game(&home, &desk, &[], &keep), "the Desktop");
        assert!(!whole_game(&home, &base, &[], &[]), "the folder the launcher's is in");
        assert!(!whole_game(&home, &base.join("Игры"), std::slice::from_ref(&game), &[]), "a folder holding another installation's");
        let bare = base.join("Пусто");
        fs::create_dir_all(&bare).unwrap();
        assert!(!whole_game(&home, &bare, &[], &[]), "no mods, worlds or options: not a game");
        let top = if cfg!(windows) { PathBuf::from("C:\\") } else { PathBuf::from("/") };
        assert!(!whole_game(&home, &top, &[], &[]), "a disk's top");
        let _ = fs::remove_dir_all(&base);
    }
    use crate::apply::apply;
    use crate::apply::Fix;
    use crate::net::loaders::loader_latest;

    /// Memory in the launcher profile, in a temp folder: the game's defaults read, the memory set, and undone.
    #[test]
    fn memory_in_the_launcher() {
        assert_eq!(with_xmx("-Xms4G -Xmx12G -XX:+UseZGC", 16), "-Xms4G -Xmx16G -XX:+UseZGC");
        assert_eq!(with_xmx("-Xms8G -Xmx8G", 6), "-Xms6G -Xmx6G");
        assert_eq!(with_xmx("-XX:+UseZGC", 6), "-Xmx6G -XX:+UseZGC");
        assert_eq!(xmx("-Xmx4096M -Xmx6g"), Some(6144));
        let root = crate::testkit::temp("memory");
        let v = "fabric-loader-0.20.1-26.3";
        fs::create_dir_all(root.join("versions").join("26.3")).unwrap();
        fs::create_dir_all(root.join("versions").join(v)).unwrap();
        let game = r#"{"arguments":{"default-user-jvm":[{"value":["-Xms2G","-Xmx4G"]},
            {"rules":[{"action":"allow","os":{"name":"osx"}},{"action":"allow","os":{"name":"windows","versionRange":{"min":"10.0.17134"}}}],"value":["-XX:+UseZGC"]},
            {"rules":[{"action":"allow","os":{"name":"windows","versionRange":{"max":"10.0.17134"}}}],"value":["-XX:+UseG1GC"]}]}}"#;
        fs::write(root.join("versions").join("26.3").join("26.3.json"), game).unwrap();
        fs::write(root.join("versions").join(v).join(format!("{v}.json")), r#"{"inheritsFrom":"26.3"}"#).unwrap();
        fs::write(root.join("launcher_profiles.json"), format!(r#"{{"profiles":{{"a":{{"lastVersionId":"{v}","name":"fabric"}}}}}}"#)).unwrap();
        let p = Profile { id: v.into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        assert_eq!(memory(&root, &p), Some(4096));
        let done = apply(&Fix::Memory { version: v.into(), gb: 6 }, &root, &p, "m", &Default::default()).unwrap();
        assert_eq!(memory(&root, &p), Some(6144));
        let text = fs::read_to_string(root.join("launcher_profiles.json")).unwrap();
        assert!(text.contains("-Xms2G -Xmx6G -XX:+UseZGC") && !text.contains("G1GC"), "{text}");
        changes::write_journal(&root, "m", &done.steps);
        apply(&Fix::Restore(root.join("modivi").join("backup").join("m")), &root, &p, "n", &Default::default()).unwrap();
        assert_eq!(memory(&root, &p), Some(4096));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn memory_choices() {
        assert_eq!(memory_cap(32 * 1024), 16);
        assert_eq!(memory_cap(16_200), 7); // a "16 GB" computer reports a little less
        assert_eq!(memory_steps(16 * 1024), [2, 3, 4, 6, 8]);
        assert!(memory_steps(0).is_empty());
        assert_eq!(memory_start(Some(12 * 1024), 16 * 1024), 8); // more than the computer can spare: the top choice
        assert_eq!(memory_start(Some(5 * 1024), 32 * 1024), 4);
        assert_eq!(memory_start(None, 32 * 1024), 4);
        assert_eq!(memory_start(Some(1024), 32 * 1024), 2);
        assert_eq!((gb_text(2560).as_str(), gb_text(4096).as_str()), ("2,5 ГБ", "4 ГБ"));
    }

    /// Fabric Loader update in a temp folder: new version folder, profile switched, and undone again.
    #[test]
    #[ignore]
    fn loader_update_and_undo() {
        let root = crate::testkit::temp("loader");
        let old = "fabric-loader-0.19.0-26.3";
        fs::write(root.join("launcher_profiles.json"), format!("{{\"profiles\":{{\"a\":{{\"lastVersionId\":\"{old}\",\"name\":\"fabric\"}}}}}}")).unwrap();
        let p = Profile { id: old.into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.19.0".into(), ..Default::default() };
        let v = loader_latest("fabric", "26.3").unwrap();
        let done = apply(&Fix::Loader { version: v.clone(), mc: "26.3".into() }, &root, &p, "l", &Default::default()).unwrap();
        let new = format!("fabric-loader-{v}-26.3");
        assert!(root.join("versions").join(&new).join(format!("{new}.json")).exists());
        assert!(fs::read_to_string(root.join("launcher_profiles.json")).unwrap().contains(&new));
        changes::write_journal(&root, "l", &done.steps);
        apply(&Fix::Restore(root.join("modivi/backup/l")), &root, &p, "m", &Default::default()).unwrap();
        assert!(fs::read_to_string(root.join("launcher_profiles.json")).unwrap().contains(old));
        let _ = fs::remove_dir_all(&root);
    }

    /// Quilt, NeoForge and Forge each say what their newest version is; Quilt is put in like Fabric, and undone.
    #[test]
    #[ignore]
    fn other_loaders() {
        let neo = loader_latest("neoforge", "1.21.1").unwrap();
        assert!(neo.starts_with("21.1.") && !neo.contains('-'), "{neo}");
        assert!(loader_latest("forge", "1.20.1").unwrap().starts_with("47."));
        let v = loader_latest("quilt", "1.21.1").unwrap();
        assert!(!v.contains('-'), "{v}");

        let root = crate::testkit::temp("quilt");
        let old = "quilt-loader-0.26.0-1.21.1";
        fs::write(root.join("launcher_profiles.json"), format!("{{\"profiles\":{{\"a\":{{\"lastVersionId\":\"{old}\",\"name\":\"quilt\"}}}}}}")).unwrap();
        let p = Profile { id: old.into(), mc: "1.21.1".into(), loader: "quilt".into(), loader_ver: "0.26.0".into(), ..Default::default() };
        let done = apply(&Fix::Loader { version: v.clone(), mc: "1.21.1".into() }, &root, &p, "l", &Default::default()).unwrap();
        let new = format!("quilt-loader-{v}-1.21.1");
        assert!(root.join("versions").join(&new).join(format!("{new}.json")).exists());
        assert!(fs::read_to_string(root.join("launcher_profiles.json")).unwrap().contains(&new));
        assert!(crate::game::scan::profiles(&root).0.iter().any(|x| x.loader == "quilt" && x.loader_ver == v));
        changes::write_journal(&root, "l", &done.steps);
        apply(&Fix::Restore(root.join("modivi/backup/l")), &root, &p, "m", &Default::default()).unwrap();
        assert!(fs::read_to_string(root.join("launcher_profiles.json")).unwrap().contains(old));
        // NeoForge is not put in by Modivi: its installer rebuilds the game.
        let neo_p = Profile { id: "neoforge-21.1.200".into(), mc: "1.21.1".into(), loader: "neoforge".into(), loader_ver: "21.1.200".into(), ..Default::default() };
        assert!(apply(&Fix::Loader { version: neo, mc: "1.21.1".into() }, &root, &neo_p, "n", &Default::default()).is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
