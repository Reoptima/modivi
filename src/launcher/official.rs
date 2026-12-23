//! The official launcher's own files: its list of installations (`launcher_profiles.json`), a Fabric or Quilt
//! version put in the way their installers do it, and how much memory it gives the game.

use crate::apply::Done;
use crate::game::changes::{self, Undo};
use crate::game::intact;
use crate::game::model::Profile;
use crate::net::{enc, get_url};
use crate::net::loaders::{meta, renews};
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

/// The loader's file for version `p.id`, asked of its makers; None when the launcher (`home`) has the version already.
pub(crate) fn loader_file(home: &Path, p: &Profile) -> Result<Option<Value>, String> {
    if crate::game::scan::version_here(home, &p.id) {
        return Ok(None);
    }
    let loader = crate::game::model::loader_title(&p.loader);
    let base = meta(&p.loader).ok_or_else(|| t!("net-loader-by-hand", loader = &loader))?;
    let file = get_url(&format!("{base}/{}/{}/profile/json", enc(&p.mc), enc(&p.loader_ver)))?;
    if file["id"] == p.id.as_str() { Ok(Some(file)) } else { Err(t!("net-loader-no-profile", loader = &loader)) }
}

/// Tells the launcher of game `p` in folder `root`, named `name` (`beside::carry`): Prism's files of an instance, or the
/// official launcher's entry with the loader's version (`file`) it starts. `again`: broken off here before, so what is
/// there is its own. When it does not go, nothing of it stays.
pub(crate) fn enter(root: &Path, p: &Profile, name: &str, file: Option<&Value>, again: bool, stamp: &str) -> Result<Vec<Undo>, String> {
    if p.launcher == crate::launcher::others::PRISM {
        let clear = || ["instance.cfg", "mmc-pack.json"].iter().for_each(|own| { let _ = fs::remove_file(root.with_file_name(own)); });
        if again {
            clear(); // perhaps only one of the two was written
        }
        return crate::launcher::others::prism_entry(root, p, name, stamp).inspect_err(|_| clear());
    }
    crate::launcher::starter::closed()?;
    let home = p.launcher_home(root);
    let (mut j, before) = snapshot(&home)?;
    let there = j["profiles"][&p.install].is_object();
    if there && !again {
        return Err(t!("net-install-there", name = name));
    }
    let mut steps = file.map_or(Ok(Vec::new()), |f| put_version(root, &home, &p.id, f, stamp))?;
    if !there {
        crate::launcher::starter::add_own(&mut j, &p.install, name, &p.id, root);
        put_list(&home, &j, &before).inspect_err(|_| leave(&steps))?;
    }
    steps.push(Undo { dir: changes::INSTALL_STEP.into(), new: Some(p.install.clone()), base: Some(home), ..Default::default() });
    Ok(steps)
}

/// Takes back what `enter` just did: the files it made, and its entry in the launcher's list.
pub(crate) fn leave(steps: &[Undo]) {
    for s in steps.iter().rev().filter(|s| s.old.is_none()) {
        let (Some(new), Some(home)) = (&s.new, &s.base) else { continue };
        if s.dir != changes::INSTALL_STEP {
            let _ = fs::remove_file(home.join(&s.dir).join(new));
            let _ = fs::remove_dir(home.join(&s.dir)); // only an empty one goes
        } else if let Ok((mut j, before)) = snapshot(home)
            && let Some(list) = j["profiles"].as_object_mut()
        {
            list.remove(new);
            let _ = put_list(home, &j, &before);
        }
    }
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
    let path = intact::target(&home.join(file)); // where a link of the player's leads
    let stale = || t!("net-settings-stale", file = file);
    let err = |e| changes::busy(file, &e);
    fs::OpenOptions::new().write(true).open(&path).map_err(err)?; // one that may only be read stays as it is
    let dir = path.with_file_name(format!(".modivi-list-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir(&dir).map_err(err)?;
    let (tmp, old) = (dir.join("new"), dir.join("previous"));
    let result = (|| {
        let mut output = fs::File::create_new(&tmp).map_err(err)?;
        output.write_all(new).and_then(|()| output.sync_all()).map_err(err)?;
        drop(output);
        crate::launcher::starter::closed()?;
        if fs::read(&path).map_err(err)? != before { return Err(stale()); }
        if intact::shared(&path) || crate::os::same_rights(&path, &tmp).is_err() {
            return intact::write(&path, new).map_err(err);
        }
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
    crate::game::prefs::write_whole(&file, &serde_json::to_vec_pretty(&entry).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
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
/// game's folder at all (its mods, worlds or options are there, or Modivi's own, when Modivi made it).
fn whole_game(home: &Path, dir: &Path, others: &[PathBuf], keep: &[PathBuf]) -> bool {
    let same = |a: &Path, b: &Path| a == b || matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y);
    let holds = |p: &Path| p.starts_with(dir) || fs::canonicalize(p).ok().zip(fs::canonicalize(dir).ok()).is_some_and(|(p, d)| p.starts_with(d));
    let game = ["mods", "saves", "options.txt", "modivi"].iter().any(|f| dir.join(f).exists());
    dir.parent().is_some() && !holds(home) && !keep.iter().any(|k| same(k, dir) || holds(k)) && !others.iter().any(|o| holds(o)) && game
}

/// Does what the Fabric or Quilt installer does: adds the loader's version for game version `mc` to the
/// launcher's "versions" folder and switches the launcher profile to it. For another game version the profile's
/// name follows ("fabric-loader-26.3" -> "fabric-loader-26.4") and its memory stays; the launcher downloads that
/// game itself on the next start. With no profile for the game yet (a first start with mods, or one taken away in
/// the launcher) a new one is added, as the installer adds it. An installation with a game folder of its own is the
/// only one switched, and the others that start the same version are left alone (they play other mods). The old
/// launcher_profiles.json is kept and the version's new files go with the undo, so all of it can be undone.
/// In a version made by hand the new loader goes into its own file instead (`renew_loader`), and nothing is switched.
pub(crate) fn install_loader(root: &Path, p: &Profile, mc: &str, version: &str, stamp: &str) -> Result<Done, String> {
    let name = crate::game::model::loader_title(&p.loader);
    let base = meta(&p.loader).ok_or_else(|| t!("net-loader-by-hand", loader = &name))?;
    let usual = |version: &str| get_url(&format!("{base}/{}/{}/profile/json", enc(mc), enc(version)));
    let profile = usual(version)?;
    let id = profile["id"].as_str().filter(|id| crate::game::scan::plain_name(id)).ok_or_else(|| t!("net-loader-no-profile", loader = &name))?.to_string();
    let home = p.launcher_home(root);
    if renews(p) && mc == p.mc {
        let steps = renew_loader(root, &home, p, (&id, &profile), || usual(&p.loader_ver), stamp)?;
        return Ok(Done { log: t!("net-loader-updated", loader = &name, version = version), steps, freed: 0 });
    }
    let (mut j, before) = snapshot(&home)?;
    let keys = crate::launcher::starter::keys_of(&j, &home, p);
    if keys.is_empty() && !p.install.is_empty() {
        return Err(t!("net-no-launcher-profile", version = &p.id)); // its own installation is gone from the launcher
    }
    let mut steps = put_version(root, &home, &id, &profile, stamp)?;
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

/// The files of version `id` in the launcher's folder `home`, as Fabric's and Quilt's installers leave them.
fn put_version(root: &Path, home: &Path, id: &str, profile: &Value, stamp: &str) -> Result<Vec<Undo>, String> {
    let dir = home.join("versions").join(id);
    let text = serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?;
    let mut steps = vec![changes::write_in(root, home, &dir.join(format!("{id}.json")), &text, stamp)?];
    let jar = dir.join(format!("{id}.jar"));
    if !jar.exists() {
        steps.push(changes::write_in(root, home, &jar, "", stamp)?); // the launcher wants a jar there; the installer leaves it empty too
    }
    Ok(steps)
}

/// A new loader in the file of a version made by hand: its arguments and libraries stay, and so do its name and the
/// installations that start it. `new`: the loader's usual version (its id, its file); `old`: asks for the file of the
/// one there now. A file where the old loader's parts are not as its installer leaves them is not touched.
fn renew_loader(root: &Path, home: &Path, p: &Profile, new: (&str, &Value), old: impl Fn() -> Result<Value, String>, stamp: &str) -> Result<Vec<Undo>, String> {
    let file = home.join("versions").join(&p.id).join(format!("{}.json", p.id));
    let unlike = || t!("net-loader-unlike", loader = crate::game::model::loader_title(&p.loader));
    let mut j: Value = crate::game::scan::read_json(&file).ok_or_else(unlike)?;
    let under = crate::game::model::installer_id(&p.loader, &p.loader_ver, &p.mc);
    let mut steps = Vec::new();
    if j["inheritsFrom"] == under.as_str() {
        // Parts of the old loader here too would be started in place of the new one's.
        let own = |l: &Value| listed(new.1).iter().any(|x| same_library(x, l));
        if listed(&j).iter().any(own) || !j["mainClass"].is_null() && j["mainClass"] != new.1["mainClass"] {
            return Err(unlike());
        }
        steps = put_version(root, home, new.0, new.1, stamp)?;
        for key in ["inheritsFrom", "jar"] {
            if j[key] == under.as_str() {
                j[key] = new.0.into();
            }
        }
    } else if !swap_loader(&mut j, &old()?, new.1) {
        return Err(unlike());
    }
    let text = serde_json::to_string_pretty(&j).map_err(|e| e.to_string())?;
    steps.push(changes::write_in(root, home, &file, &text, stamp)?);
    Ok(steps)
}

/// The libraries of a version's file.
fn listed(j: &Value) -> &[Value] {
    j["libraries"].as_array().map_or(&[], |l| &l[..])
}

/// Are these the same library, whatever the version: "org.ow2.asm:asm:9.6" and "org.ow2.asm:asm:9.7". With a fourth part
/// in the name it is another file of it.
fn same_library(a: &Value, b: &Value) -> bool {
    let parts = |l: &Value| l["name"].as_str().unwrap_or_default().split(':').enumerate().filter(|(i, _)| *i != 2).map(|(_, s)| s.to_string()).collect::<Vec<_>>();
    parts(a) == parts(b)
}

/// Puts the libraries of loader version `new` in place of those of `old` in a version's file `j`, and its main class.
/// False, where it cannot be told which are the loader's: one of them is missing, or here in a version of its own.
fn swap_loader(j: &mut Value, old: &Value, new: &Value) -> bool {
    let has = |all: &[Value], l: &Value| all.iter().any(|x| same_library(x, l));
    let (own, was, now) = (listed(j).to_vec(), listed(old), listed(new));
    let same = |all: &[Value], l: &Value| all.iter().find(|x| x["name"] == l["name"]).cloned();
    if was.is_empty() || now.is_empty() || was.iter().any(|l| same(&own, l).is_none()) || old["arguments"] != new["arguments"] {
        return false;
    }
    // A version written whole has the game's libraries in the same list: one the new loader does without may be the game's.
    if j["inheritsFrom"].is_null() && was.iter().any(|l| !has(now, l)) {
        return false;
    }
    if old["mainClass"] != new["mainClass"] {
        if j["mainClass"] != old["mainClass"] {
            return false; // a class of its own that starts the old one
        }
        j["mainClass"] = new["mainClass"].clone();
    }
    let at = own.iter().position(|l| same(was, l).is_some()).unwrap_or(0);
    let mut all: Vec<Value> = own.iter().filter(|l| same(was, l).is_none()).cloned().collect();
    if all.iter().any(|l| has(now, l)) {
        return false;
    }
    all.splice(at..at, now.iter().map(|l| same(&own, l).unwrap_or_else(|| l.clone())));
    j["libraries"] = all.into();
    true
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

    /// One list for two folders (a second name of the file) stays one, and a list that may only be read is not written.
    #[test]
    fn a_shared_launcher_list_stays_shared() {
        let root = crate::testkit::game_folder("shared-launcher");
        let (path, twin) = (root.join("launcher_profiles.json"), root.join("twin.json"));
        fs::write(&path, br#"{"profiles":{}}"#).unwrap();
        fs::hard_link(&path, &twin).unwrap();
        let (mut j, before) = snapshot(&root).unwrap();
        j["profiles"]["ours"] = serde_json::json!({"name":"ours"});
        launcher_write(&root, &root, &j, &before, "job").unwrap();
        assert!(fs::read_to_string(&twin).unwrap().contains("ours") && intact::shared(&path));
        assert!(!crate::testkit::names(&root).iter().any(|n| n.starts_with(".modivi-list")));

        let now = fs::read(&path).unwrap();
        fs::remove_file(twin).unwrap();
        let only_read = |on: bool| {
            let mut may = fs::metadata(&path).unwrap().permissions();
            #[cfg(unix)]
            std::os::unix::fs::PermissionsExt::set_mode(&mut may, if on { 0o400 } else { 0o600 });
            #[cfg(windows)]
            may.set_readonly(on);
            fs::set_permissions(&path, may).unwrap();
        };
        only_read(true);
        assert!(replace_list(&root, &now, b"{}").is_err());
        assert_eq!(fs::read(&path).unwrap(), now);
        only_read(false);
        replace_list(&root, &now, b"{}").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"{}");
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&path).unwrap().permissions()) & 0o777, 0o600, "its rights stay");
        let _ = fs::remove_dir_all(root);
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

    /// The file of a version, with these libraries over the game `mc` ("": written whole).
    fn file(mc: &str, class: &str, libraries: &[&str]) -> Value {
        let mut j = serde_json::json!({ "mainClass": class, "arguments": { "game": [] }, "libraries": libraries.iter().map(|l| serde_json::json!({ "name": l })).collect::<Vec<_>>() });
        if !mc.is_empty() {
            j["inheritsFrom"] = mc.into();
        }
        j
    }

    /// In a version made by hand only the loader's own libraries change, each where it was, and what the player added
    /// stays. Where it is not clear which are the loader's, nothing changes.
    #[test]
    fn a_new_loader_in_a_file_made_by_hand() {
        let old = file("26.3", "Knot", &["asm:asm:9.6", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16"]);
        let new = file("26.3", "Knot", &["asm:asm:9.10", "f:mixin:0.17", "f:loader:0.20"]);
        let names = |j: &Value| j["libraries"].as_array().unwrap().iter().map(|l| l["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let mut own = file("26.3", "Knot", &["me:first:1", "asm:asm:9.6", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16", "me:last:1"]);
        own["arguments"] = serde_json::json!({ "jvm": ["-Dmine=1"] });
        let was = own.clone();
        assert!(swap_loader(&mut own, &old, &new));
        assert_eq!(names(&own), ["me:first:1", "asm:asm:9.10", "f:mixin:0.17", "f:loader:0.20", "me:last:1"]);
        assert_eq!((&own["arguments"], &own["mainClass"], &own["inheritsFrom"]), (&was["arguments"], &was["mainClass"], &was["inheritsFrom"]));
        // One that is the same in both keeps what the player's file says of it.
        let mut kept = file("26.3", "Knot", &["asm:asm:9.6", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16"]);
        kept["libraries"][0]["url"] = "https://example.org/".into();
        assert!(swap_loader(&mut kept, &old, &file("26.3", "Knot", &["asm:asm:9.6", "f:loader:0.20"])));
        assert_eq!((names(&kept), kept["libraries"][0]["url"].as_str()), (vec!["asm:asm:9.6".to_string(), "f:loader:0.20".into()], Some("https://example.org/")));
        // The main class follows the loader's; one of the player's own that starts the old loader is not guessed about.
        let newer = file("26.3", "impl.Knot", &["asm:asm:9.10", "f:loader:0.20"]);
        let mut own = was.clone();
        assert!(swap_loader(&mut own, &old, &newer) && own["mainClass"] == "impl.Knot");
        let mut others = vec![(file("26.3", "Mine", &["asm:asm:9.6", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16"]), &newer, "a class of its own")];
        others.push((file("26.3", "Knot", &["asm:asm:9.6", "f:tiny:0.3", "f:loader:0.16"]), &new, "a part is missing"));
        others.push((file("26.3", "Knot", &["asm:asm:9.7", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16"]), &new, "a part of another version"));
        others.push((file("26.3", "Knot", &["asm:asm:9.7", "asm:asm:9.6", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16"]), &new, "a second one of the player's"));
        others.push((file("", "Knot", &["asm:asm:9.6", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16"]), &new, "written whole: tiny may be the game's"));
        others.push((serde_json::json!({}), &new, "an empty file"));
        for (mut j, new, why) in others {
            let was = j.clone();
            assert!(!swap_loader(&mut j, &old, new), "{why}");
            assert_eq!(j["libraries"], was["libraries"], "{why}");
        }
        // Another file of the same library (a fourth part in its name) is not in the way.
        let mut natives = file("26.3", "Knot", &["asm:asm:9.6", "f:mixin:0.15", "f:tiny:0.3", "f:loader:0.16", "asm:asm:9.6:natives"]);
        assert!(swap_loader(&mut natives, &old, &new) && names(&natives).ends_with(&["asm:asm:9.6:natives".to_string()]));
    }

    /// The installer's version under one made by hand: the new one is put beside it, and only the name of what is under
    /// changes. With a part of the loader in its own file too, nothing is written.
    #[test]
    fn a_new_loader_under_a_file_made_by_hand() {
        let root = crate::testkit::temp("under-by-hand");
        let p = Profile { id: "With friends".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.16".into(), ..Default::default() };
        let new = file("26.3", "Knot", &["asm:asm:9.10", "f:loader:0.20"]);
        let mut good = file("fabric-loader-0.16-26.3", "Knot", &["me:mine:1"]);
        good["jar"] = "fabric-loader-0.16-26.3".into();
        let own = root.join("versions/With friends/With friends.json");
        let versions = || fs::read_dir(root.join("versions")).unwrap().count();
        for bad in [file("fabric-loader-0.16-26.3", "Knot", &["asm:asm:9.6"]), file("fabric-loader-0.16-26.3", "Mine", &[])] {
            crate::testkit::version(&root, &p.id, &bad.to_string());
            renew_loader(&root, &root, &p, ("new", &new), || Err("not asked".into()), "bad").unwrap_err();
            assert_eq!((fs::read_to_string(&own).unwrap(), versions()), (bad.to_string(), 1));
        }
        crate::testkit::version(&root, &p.id, &good.to_string());
        let steps = renew_loader(&root, &root, &p, ("new", &new), || Err("not asked".into()), "s").unwrap();
        (good["inheritsFrom"], good["jar"]) = ("new".into(), "new".into());
        assert_eq!(launcher_json(&own), good);
        assert_eq!((launcher_json(&root.join("versions/new/new.json")), steps.len(), versions()), (new, 3, 2));
        let _ = fs::remove_dir_all(&root);
    }

    fn launcher_json(path: &Path) -> Value {
        crate::game::scan::read_json(path).unwrap()
    }

    /// Real network, temp folder: Fabric's and Quilt's own files in versions made by hand, with the loader inside and
    /// with it under them. What was added stays, the launcher's list is as it was, and all of it can be undone.
    #[test]
    #[ignore]
    fn loader_inside_a_version_made_by_hand() {
        for (loader, was) in [("fabric", "0.14.25"), ("quilt", "0.26.0")] {
            let root = crate::testkit::temp(&format!("by-hand-{loader}"));
            let list = r#"{"profiles":{"a":{"lastVersionId":"With friends","name":"Mine"}}}"#;
            fs::write(root.join("launcher_profiles.json"), list).unwrap();
            crate::testkit::version(&root, "1.21.1", crate::testkit::MOJANG);
            let under = crate::game::model::installer_id(loader, was, "1.21.1");
            let usual = get_url(&format!("{}/1.21.1/{was}/profile/json", meta(loader).unwrap())).unwrap();
            crate::testkit::version(&root, &under, &usual.to_string());
            let mut own = usual.clone();
            own["id"] = "With friends".into();
            own["arguments"]["jvm"].as_array_mut().unwrap().push("-Dmine=1".into());
            own["libraries"].as_array_mut().unwrap().push(serde_json::json!({ "name": "me:mine:1.0" }));
            let over = serde_json::json!({ "id": "With friends", "inheritsFrom": under, "arguments": { "jvm": ["-Dmine=1"] }, "libraries": [{ "name": "me:mine:1.0" }] });
            let v = loader_latest(loader, "1.21.1").unwrap();
            for (n, j) in [own, over].iter().enumerate() {
                let file = root.join("versions/With friends/With friends.json");
                crate::testkit::version(&root, "With friends", &j.to_string());
                let before = fs::read(&file).unwrap();
                let p = crate::game::version_file::version_profile(&root, "With friends");
                assert!(crate::net::loaders::installs(&p) && p.loader_ver == was, "{p:?}");
                let stamp = format!("s{n}");
                let done = install_loader(&root, &p, "1.21.1", &v, &stamp).unwrap();
                let now = crate::game::version_file::version_profile(&root, "With friends");
                assert_eq!((now.loader.as_str(), now.loader_ver.as_str(), now.mc.as_str(), now.loader_here), (loader, v.as_str(), "1.21.1", true));
                let text = fs::read_to_string(&file).unwrap();
                assert!(text.contains("-Dmine=1") && text.contains("me:mine:1.0") && !text.contains(&format!("loader:{was}")), "{text}");
                assert_eq!(fs::read_to_string(root.join("launcher_profiles.json")).unwrap(), list);
                changes::write_journal(&root, &stamp, &done.steps);
                apply(&Fix::Restore(changes::backup_dir(&root).join(&stamp)), &root, &p, &format!("u{n}"), &Default::default()).unwrap();
                assert_eq!(fs::read(&file).unwrap(), before);
            }
            let _ = fs::remove_dir_all(&root);
        }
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
