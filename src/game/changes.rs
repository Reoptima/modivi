//! Changing files in the game folder: switching them on and off, backups, and the journal that lets
//! a whole batch of changes be undone. Nothing is deleted: replaced files go to `<game>/modivi/backup/<time>/`.

use crate::game::model::{Kind, Local, Profile};
use crate::game::{doing, intact, options, scan};
use crate::launcher::prism;
use crate::time::now;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// One step of a batch, enough to undo it: `old` went into the backup, `new` came into the game folder.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Undo {
    pub dir: String, // "mods", "resourcepacks" or "shaderpacks"
    pub old: Option<String>,
    pub new: Option<String>,
    /// `old` was only renamed to `new` in place (a mod switched off with a game switch): undone by renaming back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub renamed: bool,
    /// The folder `dir` is in when it is not the game folder: the official launcher's (its versions, its list of
    /// installations), changed for an installation with a game folder of its own. The batch keeps its copies under
    /// `@launcher` (`kept_dir`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<PathBuf>,
    /// The file name of Prism Launcher's record of the file, changed with it (`launcher::prism`). As it was before, it
    /// is in the batch under `@prism`; not there, it came with the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    /// What that record says since the step; not for the journal, for the end of the batch (`prism::show`).
    #[serde(skip)]
    pub says: Option<Vec<u8>>,
}

/// A step that is one installation of the official launcher's list, not a file (`launcher::official`): `new` the key
/// of one added (its undo takes just it out), `old` the key of one taken out, its entry kept in the batch under
/// `@install` (its undo puts just it back). `base` is the launcher's folder. The rest of the list, and what the
/// launcher did to it meanwhile, stays as it is.
pub const INSTALL_STEP: &str = "@install";

/// A step of a batch that is a pin of Modivi's own (`care::Pin` as JSON), not a file: `new` one put by the batch («Не
/// обновлять сам» with a version going back or picked by hand), `old` one taken away by it. Its undo takes the pin away
/// or puts it back (`care::pin_undo`): «Вернуть» leaves the mod pinned as it was before. Older journals have none.
pub const PIN_STEP: &str = "@pin";

/// Where in its batch a step's files are kept: as in the game folder, or under `@launcher` for the launcher's own.
pub fn kept_dir(s: &Undo) -> String {
    match (&s.base, s.dir.as_str()) {
        (None, dir) => dir.to_string(),
        (Some(_), "") => "@launcher".into(),
        (Some(_), dir) => format!("@launcher/{dir}"),
    }
}

/// Why a batch was made, where its steps cannot tell: an undo looks just like the change it undid. The journal
/// keeps it as `"what"`, only when it is not a plain change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    Undo,
    Rollback,
    #[default]
    #[serde(other)] // and a word written by a newer Modivi
    Change,
}

/// One change of a batch, told in words that do not depend on the window's language: what it was about, the versions
/// before and after, and the problem it mended. Written with the batch (`add_said`), so its line in «Что менял Modivi»
/// says them without reading the files again; older batches have none, and are told from their files.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Said {
    pub name: String, // the mod, the pack or the loader; empty: the game's memory, or the game's own settings
    /// A setting of it, as the mods' settings editor names it (its own words, translated where the mod has them):
    /// `from` and `to` are its values then. Empty: the mod itself, `from` and `to` its versions.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub setting: String,
    pub from: String, // the version before; empty: it came in
    pub to: String,   // the version after; empty: it went
    pub why: String,  // the problem it mended, as the window told it then; empty: none
}

/// The backup folder of one batch of changes.
#[derive(Clone, Debug, Default)]
pub struct Batch {
    pub path: PathBuf,
    pub time: u64, // when, in seconds since 1970
    pub age: u64,  // seconds ago
    pub what: What,
    pub steps: Vec<Undo>,
    pub journal: bool,    // false: an older backup, only the removed files are known
    pub unfinished: bool, // cut short (Modivi closed, the computer off): what it did is here, the rest was not done
    pub name: Option<String>, // a batch of one file: its mod's name, as its file says it; read for the history only (`one_name`)
    pub said: Vec<Said>,      // what its changes were (`Said`); empty for older batches
    pub moved: Option<Move>,  // it moved the game to another version
    pub removal: Vec<(String, PathBuf)>, // worlds saved before removing mods
    pub ai: bool,  // an AI app asked for it (`mark_ai`)
    pub new: bool, // it did it by itself, and the player has not seen it yet
}

#[derive(Default, Deserialize)]
struct Removal {
    #[serde(default)]
    removal: Vec<(String, PathBuf)>,
}

impl Batch {
    pub fn world_copies(&self) -> &[(String, PathBuf)] {
        self.moved.as_ref().map_or(&self.removal, |m| &m.copies)
    }
}

/// A move of the game to another version, kept in the journal of its batch. The newer game changes the worlds for good:
/// the undo of the move offers them back from the copies that held them as they were then.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub from: String,
    pub to: String,
    pub copies: Vec<(String, PathBuf)>, // a world's folder, and its copy's place in the game folder
}

pub fn backup_dir(root: &Path) -> PathBuf {
    crate::game::prefs::home(root).join("backup")
}

pub fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Where a file sits inside the game folder: "mods", "saves/World/datapacks", or "" for the folder itself.
pub(crate) fn rel_dir(root: &Path, path: &Path) -> String {
    let parent = path.parent().unwrap_or(root);
    parent.strip_prefix(root).map(|d| d.to_string_lossy().replace('\\', "/")).unwrap_or_default()
}

/// `path` as the disk spells its name; None when nothing is there. On Windows, and on most disks of a Mac, «Sodium.jar»
/// leads to «sodium.jar» too. The disk is asked, not the system: either one can have folders where these are two files.
pub(crate) fn on_disk(path: &Path) -> Option<PathBuf> {
    if !path.exists() {
        return None;
    }
    let (file, names) = (path.file_name()?, fs::read_dir(path.parent()?).into_iter().flatten().flatten().map(|e| e.file_name()).collect::<Vec<_>>());
    if names.iter().any(|n| n == file) {
        return Some(path.to_path_buf());
    }
    let lower = |n: &std::ffi::OsStr| n.to_string_lossy().to_lowercase();
    // Not the case of a letter: an accent written in another way (a Mac), a short name of old Windows.
    let same = |n: &&std::ffi::OsString| crate::os::file_id(&path.with_file_name(n)).is_some_and(|id| crate::os::file_id(path) == Some(id));
    let found = names.iter().find(|n| lower(n) == lower(file)).or_else(|| names.iter().find(same));
    Some(found.map_or_else(|| path.to_path_buf(), |n| path.with_file_name(n)))
}

/// Whether two paths are one file of a folder, though spelled apart (`on_disk`). Two hard links are two files here.
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    a == b || a.exists() && on_disk(b).is_some_and(|b| on_disk(a) == Some(b))
}

/// The file at `path` gets this very name, when it came in place of one spelled apart: a disk may keep the old spelling.
pub(crate) fn spell(path: &Path) {
    if let Some(there) = on_disk(path).filter(|p| p != path) {
        let _ = fs::rename(there, path);
    }
}

/// Moves a file from the game folder into this batch's backup, and Prism Launcher's record of it with it.
pub fn backup(root: &Path, path: &Path, stamp: &str) -> Result<Undo, String> {
    let mut record = prism::gone(root, path);
    if let Some(r) = &mut record {
        r.keep(root, &rel_dir(root, path), stamp)?;
    }
    doing::intend(root, stamp, [Undo { old: Some(name(path)), record: record.as_ref().map(prism::Change::name), ..step_in(root, root, path) }])?;
    let mut step = put_away(root, root, path, stamp).inspect_err(|_| {
        if let Some(r) = &record {
            r.put_back();
        }
    })?;
    if let Some(r) = record.filter(prism::Change::put) {
        r.into_step(&mut step);
    }
    Ok(step)
}

/// Undoes `backup` at once, when the change it was for did not go: `path` comes back, unless something is there by now.
pub(crate) fn unbackup(root: &Path, path: &Path, step: &Undo, stamp: &str) {
    let batch = backup_dir(root).join(stamp);
    if matches!(path.try_exists(), Ok(false))
        && move_whole(&batch.join(&step.dir).join(name(path)), path).is_ok()
        && let Some(r) = prism::undo(root, &batch, step)
    {
        r.put();
    }
}

/// A step for `path` in folder `here`: the game folder (`root`), or the launcher's own beside it.
fn step_in(root: &Path, here: &Path, path: &Path) -> Undo {
    Undo { dir: rel_dir(here, path), base: (here != root).then(|| here.to_path_buf()), ..Default::default() }
}

/// As `backup`, for a file (or a whole folder) in folder `here` (`step_in`).
pub fn backup_in(root: &Path, here: &Path, path: &Path, stamp: &str) -> Result<Undo, String> {
    doing::intend(root, stamp, [Undo { old: Some(name(path)), ..step_in(root, here, path) }])?;
    put_away(root, here, path, stamp)
}

/// `backup_in` as a part of a step written down already (`doing`).
pub(crate) fn put_away(root: &Path, here: &Path, path: &Path, stamp: &str) -> Result<Undo, String> {
    let step = Undo { old: Some(name(path)), ..step_in(root, here, path) };
    let to = backup_dir(root).join(stamp).join(kept_dir(&step));
    fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    if to.join(name(path)).try_exists().unwrap_or(true) {
        return Err(busy(&name(path), &std::io::ErrorKind::AlreadyExists.into())); // the batch keeps one of that name: a move would put this one over it
    }
    move_whole(path, &to.join(name(path))).map_err(|e| busy(&name(path), &e))?;
    Ok(step)
}

/// `fs::rename`. Windows does not rename a folder while any file in it is open, and an antivirus, a search or Modivi's own
/// reading looks into one just written for a moment: such a folder is waited for, a second at most.
pub(crate) fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    for _ in 0..10 {
        match fs::rename(from, to) {
            // ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION
            Err(e) if cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32)) && from.is_dir() && !to.exists() => std::thread::sleep(std::time::Duration::from_millis(100)),
            other => return other,
        }
    }
    fs::rename(from, to)
}

/// Moves a file or a whole folder. To another disk (a game folder of its own can be anywhere) a move cannot rename:
/// there it is copied, the copy checked against it (the same files and bytes), and only then the original goes.
pub fn move_whole(from: &Path, to: &Path) -> std::io::Result<()> {
    match rename(from, to) {
        // Windows: ERROR_NOT_SAME_DEVICE; elsewhere: EXDEV.
        Err(e) if e.raw_os_error() == Some(if cfg!(windows) { 17 } else { 18 }) => copy_over(from, to),
        other => other,
    }
}

/// Why `file` could not be moved or written: a common cause in words (`fault`); else the system's text and the
/// likeliest cause, the game holding its files while it is open.
pub(crate) fn busy(file: &str, e: &std::io::Error) -> String {
    match crate::fault::of_io(e) {
        Some(f) => t!("changes-stuck", file = file, why = crate::fault::say(f)),
        None => t!("changes-busy", file = file, error = e.to_string()),
    }
}

/// `move_whole` to another disk: copy, check, then take the original away. It gets its name only once it is whole, and
/// one that does not match goes again.
fn copy_over(from: &Path, to: &Path) -> std::io::Result<()> {
    fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
        if from.is_dir() {
            fs::create_dir_all(to)?;
            for e in fs::read_dir(from)? {
                let e = e?;
                copy(&e.path(), &to.join(e.file_name()))?;
            }
            Ok(())
        } else {
            let n = fs::copy(from, to)?;
            if n == fs::metadata(from)?.len() { Ok(()) } else { Err(std::io::Error::other(t!("changes-copy-differs"))) }
        }
    }
    let gone = |p: &Path| if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) };
    let part = to.with_file_name(format!(".{}.modivi.part", name(to)));
    let _ = gone(&part); // of a move broken off
    let copied = copy(from, &part).and_then(|()| if size_of(from) == size_of(&part) { fs::rename(&part, to) } else { Err(std::io::Error::other(t!("changes-copy-differs"))) });
    if let Err(e) = copied {
        let _ = gone(&part);
        return Err(e);
    }
    gone(from)
}

/// Switches a mod off as a step of a batch, so undoing the batch switches it back on. (A plain switch is not
/// in the journal: its undo is switching back. A game switch must come back whole, from the history too.)
pub fn switch_off(root: &Path, path: &Path, stamp: &str) -> Result<Undo, String> {
    let file = name(path);
    let to = format!("{}.disabled", file.strip_suffix(".disabled").unwrap_or(&file));
    let step = Undo { dir: rel_dir(root, path), old: Some(file.clone()), new: Some(to.clone()), renamed: true, ..Default::default() };
    if to != file {
        if path.exists() {
            doing::intend(root, stamp, [step.clone()])?;
        }
        rename_free(path, &to)?;
    }
    Ok(step)
}

/// Renames a file in its folder to `to`, unless a file of that name is there already: the two copies of a mod on
/// and off («x.jar» and «x.jar.disabled», when the same file came again) would become one, and the other lost.
fn rename_free(path: &Path, to: &str) -> Result<(), String> {
    let dest = path.with_file_name(to);
    if dest.exists() {
        return Err(t!("changes-taken", file = to));
    }
    fs::rename(path, dest).map_err(|e| busy(&name(path), &e))
}

fn replace_in(path: &Path, from: &str, to: &str) {
    if let Ok(text) = fs::read_to_string(path) && text.contains(from) {
        let _ = intact::write(path, text.replace(from, to).as_bytes());
    }
}

/// The game and Iris remember packs by file name: follow a rename so the pack stays switched on.
pub fn rename_refs(root: &Path, kind: Kind, from: &str, to: &str) {
    match kind {
        // By the names, not the text: the game writes «'» there as `\u0027`.
        Kind::Pack => {
            let (from, to) = (format!("file/{from}"), format!("file/{to}"));
            let _ = edit_lines(&root.join("options.txt"), |lines| {
                let follow = |packs: &mut Vec<String>| packs.iter_mut().filter(|p| **p == from).map(|p| p.clone_from(&to)).count() > 0;
                [options::PACKS, options::AGREED].map(|list| in_list(lines, list, follow) == Some(true)).contains(&true)
            });
        }
        Kind::Shader => {
            replace_in(&root.join("config").join("iris.properties"), &format!("shaderPack={}", iris_name(from)), &format!("shaderPack={}", iris_name(to)));
            let dir = root.join("shaderpacks");
            let _ = fs::rename(dir.join(format!("{from}.txt")), dir.join(format!("{to}.txt")));
        }
        Kind::Mod | Kind::Datapack | Kind::Plugin => {}
    }
}

/// Rewrites a settings file line by line, keeping its line endings; `edit` says whether there is anything to
/// write. A file not there yet starts empty. One that is there but cannot be read (not UTF-8, say) is left as it
/// is: written anew, all of it would be lost.
fn edit_lines(path: &Path, edit: impl FnOnce(&mut Vec<String>) -> bool) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(t!("changes-unreadable", file = name(path), error = e.to_string())),
    };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    if !edit(&mut lines) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    intact::write(path, (lines.join(eol) + eol).as_bytes()).map_err(|e| busy(&name(path), &e))
}

/// A shader pack's name as Iris keeps it in its settings. It reads them as Latin-1, so other letters are written as
/// `\uXXXX` (a letter past U+FFFF as two of them, as Java writes it).
fn iris_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            for u in c.encode_utf16(&mut [0; 2]) {
                out.push_str(&format!("\\u{u:04x}"));
            }
        }
    }
    out
}

/// The other way: a name from Iris's settings as it is on disk.
pub fn iris_unescape(text: &str) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        let c = match (c, chars.clone().next()) {
            ('\\', Some('u')) => {
                chars.next();
                let hex: String = chars.by_ref().take(4).collect();
                units.push(u16::from_str_radix(&hex, 16).unwrap_or(0xFFFD));
                continue;
            }
            ('\\', Some(next)) => {
                chars.next();
                next
            }
            (c, _) => c,
        };
        units.extend_from_slice(c.encode_utf16(&mut [0; 2]));
    }
    String::from_utf16_lossy(&units)
}

/// Switches a mod (its file name), a resource pack (options.txt) or a shader (Iris settings) on or off.
pub fn toggle(root: &Path, kind: Kind, path: &Path, on: bool) -> Result<(), String> {
    let file = name(path);
    match kind {
        Kind::Datapack => return Err(t!("changes-datapack")),
        Kind::Mod | Kind::Plugin => {
            let base = file.strip_suffix(".disabled").unwrap_or(&file);
            let to = if on { base.to_string() } else { format!("{base}.disabled") };
            if to != file {
                rename_free(path, &to)?;
            }
        }
        Kind::Pack => {
            let mut found = false;
            edit_lines(&root.join("options.txt"), |lines| {
                found = listed(lines, options::PACKS, &file, on);
                // Off, it goes from both lists, as the game takes it; on, see `agree`.
                if found && !on {
                    listed(lines, options::AGREED, &file, false);
                }
                found
            })?;
            if !found {
                return Err(t!("changes-no-packs"));
            }
        }
        Kind::Shader => {
            let escaped = iris_name(&file);
            edit_lines(&root.join("config").join("iris.properties"), |lines| {
                lines.retain(|l| !l.starts_with("enableShaders=") && !(on && l.starts_with("shaderPack=")));
                lines.push(format!("enableShaders={on}"));
                if on {
                    lines.push(format!("shaderPack={escaped}"));
                }
                true
            })?;
        }
    }
    Ok(())
}

/// Puts the resource pack `file` into one of the two lists in the lines of options.txt, or takes it out. One there
/// already keeps its place; a new one comes last, on top of the others. False: there is no such list.
fn listed(lines: &mut [String], list: &str, file: &str, there: bool) -> bool {
    let key = format!("file/{file}");
    let put = |packs: &mut Vec<String>| {
        let new = packs.contains(&key) != there;
        if new {
            packs.retain(|p| p != &key);
            packs.extend(there.then_some(key));
        }
        new
    };
    in_list(lines, list, put).is_some()
}

/// Edits one of the two lists of resource packs in the lines of options.txt; `edit` says whether it changed anything,
/// and that comes back. None: there is no such list.
fn in_list(lines: &mut [String], list: &str, edit: impl FnOnce(&mut Vec<String>) -> bool) -> Option<bool> {
    let line = lines.iter_mut().find(|l| l.split_once(':').is_some_and(|(n, _)| n == list))?;
    let mut packs = options::packs(line, list);
    let new = edit(&mut packs);
    if new {
        *line = format!("{list}:{}", serde_json::to_string(&packs).unwrap_or_default());
    }
    Some(new)
}

/// The resource packs `files`, where they are on, stay on when the game starts. The game goes through its list then: a
/// pack made for another version it takes off, unless its second list (`options::AGREED`) has it too; and one it does
/// take for its own is left out for that start while the second list has it (`Options.loadSelectedResourcePacks`, the
/// same in 1.20.1, 1.21.1 and 26.3). So each is put there or taken away, as this very game will see it. Where that is
/// not known (the game's own jar is not there, the pack cannot be read), the list stays as it is; nor is it an error
/// when it cannot be written: the change it goes with is made.
pub fn agree(root: &Path, p: &Profile, files: &[String]) {
    let text = options::read(root).unwrap_or_default();
    let on = options::packs(&text, options::PACKS);
    let on: Vec<&String> = files.iter().filter(|f| on.contains(&format!("file/{f}"))).collect();
    let Some(game) = (!on.is_empty()).then(|| scan::game_info(root, p).0).flatten() else { return };
    let fits: Vec<(&String, bool)> = on
        .into_iter()
        .filter_map(|file| {
            let mut l = Local::default();
            scan::describe(&root.join(Kind::Pack.dir()).join(file), Kind::Pack, &mut l, "").ok()?;
            l.problem.is_empty().then(|| (file, l.formats.fit(game)))
        })
        .collect();
    let agreed = options::packs(&text, options::AGREED);
    if fits.iter().all(|(file, fit)| agreed.contains(&format!("file/{file}")) != *fit) {
        return;
    }
    let _ = edit_lines(&options::path(root), |lines| {
        if !lines.iter().any(|l| l.starts_with(&format!("{}:", options::AGREED))) {
            lines.push(format!("{}:[]", options::AGREED));
        }
        for (file, fit) in &fits {
            listed(lines, options::AGREED, file, !fit);
        }
        true
    });
}

/// Switches on a resource pack or shader pack a batch puts in: the game's list of packs (options.txt) or Iris's
/// settings are kept in the batch first, so its undo switches it off again with the file it took away. A toggle by
/// hand is not kept so: its undo is the toggle back.
pub fn switch_on(root: &Path, kind: Kind, file: &str, stamp: &str) -> Result<Undo, String> {
    let settings = match kind {
        Kind::Pack => root.join("options.txt"),
        Kind::Shader => root.join("config").join("iris.properties"),
        _ => return Err(t!("changes-datapack")),
    };
    if !crate::game::scan::plain_name(file) || !root.join(kind.dir()).join(file).is_file() {
        return Err(t!("changes-unreadable", file = file, error = std::io::Error::from(std::io::ErrorKind::NotFound).to_string()));
    }
    let step = written(root, root, &settings);
    doing::intend(root, stamp, [step.clone()])?;
    if step.old.is_some() {
        keep_copy(root, &settings, stamp)?;
    }
    if kind == Kind::Pack {
        toggle(root, kind, &root.join(kind.dir()).join(file), false)?; // on the list from before: now it comes on top
    }
    toggle(root, kind, &root.join(kind.dir()).join(file), true)?;
    Ok(step)
}

/// Keeps a copy of a settings file (it stays in place and gets edited), so the edit can be undone.
pub fn keep_copy(root: &Path, path: &Path, stamp: &str) -> Result<Undo, String> {
    keep_copy_in(root, root, path, stamp)
}

/// Never give a partial copy the final backup name. In particular, ENOSPC
/// must not turn into a valid-looking original on the next attempt.
pub(crate) fn complete_copy(dest: &Path, copy: impl FnOnce(&mut fs::File) -> std::io::Result<()>) -> std::io::Result<()> {
    let tmp = dest.with_file_name(format!(".{}.copy-{}.part", name(dest), std::process::id()));
    let mut out = fs::File::create_new(&tmp)?;
    let result = copy(&mut out).and_then(|()| out.sync_all());
    drop(out);
    result.and_then(|()| fs::rename(&tmp, dest)).inspect_err(|_| { let _ = fs::remove_file(tmp); })
}

fn keep_copy_in(root: &Path, here: &Path, path: &Path, stamp: &str) -> Result<Undo, String> {
    let mut step = step_in(root, here, path);
    let to = backup_dir(root).join(stamp).join(kept_dir(&step));
    fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    // Several resource packs in one batch edit the same options.txt. Undo needs its very first contents.
    if !to.join(name(path)).try_exists().map_err(|e| busy(&name(path), &e))? {
        complete_copy(&to.join(name(path)), |out| {
            let mut source = fs::File::open(path)?;
            let len = source.metadata()?.len();
            if std::io::copy(&mut source, out)? != len {
                return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
            }
            Ok(())
        }).map_err(|e| busy(&name(path), &e))?;
    }
    (step.old, step.new) = (Some(name(path)), Some(name(path)));
    Ok(step)
}

/// Writes a settings file anew (a mod's or a shader pack's). The file as it was goes to the batch's backup
/// first; a file that was not there is taken away again by the undo.
pub fn write(root: &Path, path: &Path, text: impl AsRef<[u8]>, stamp: &str) -> Result<Undo, String> {
    write_in(root, root, path, text, stamp)
}

/// A checked editor write. Stage beside the original without touching an existing .part. Keep the
/// Windows read handle open across backup and replacement to exclude in-place writers. A new Iris
/// file must never replace a file that appeared while the editor was open.
pub(crate) fn edit(root: &Path, path: &Path, text: Option<&str>, stamp: &str, expected: Option<[u8; 20]>, ready: impl Fn() -> bool) -> Result<Undo, String> {
    use sha1::{Digest, Sha1};
    let stale = || t!("net-settings-stale", file = name(path));
    let problem = |e: std::io::Error| crate::fault::of_io(&e).map_or_else(|| e.to_string(), |why| t!("changes-stuck", file = name(path), why = crate::fault::say(why)));
    let check = |digest: [u8; 20]| {
        let mut opts = fs::OpenOptions::new();
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            opts.share_mode(1 | 4); // FILE_SHARE_READ | FILE_SHARE_DELETE
        }
        let mut file = opts.read(true).open(path).map_err(problem)?;
        let mut hash = Sha1::new();
        std::io::copy(&mut file, &mut hash).map_err(problem)?;
        if hash.finalize()[..] != digest { return Err(stale()); }
        Ok(file)
    };
    if expected.is_none() { fs::create_dir_all(path.parent().unwrap_or(root)).map_err(problem)?; }
    let staged = text.map(|text| intact::stage(path, text.as_bytes()).map_err(problem)).transpose()?;
    (|| {
        if !ready() { return Err(t!("common-close-game-first")); }
        if let Some(hash) = expected {
            // A stale or partial backup must never be accepted as this edit's undo.
            use std::io::Seek;
            let mut source = check(hash)?;
            source.rewind().map_err(problem)?;
            let mut step = step_in(root, root, path);
            let dir = backup_dir(root).join(stamp).join(kept_dir(&step));
            fs::create_dir_all(&dir).map_err(problem)?;
            let dest = dir.join(name(path));
            let mut options = fs::OpenOptions::new();
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.share_mode(1);
            }
            let mut copy = options.read(true).write(true).create_new(true).open(&dest).map_err(problem)?;
            let publish = (|| {
                std::io::copy(&mut source, &mut copy).map_err(problem)?;
                copy.sync_all().map_err(problem)?;
                copy.rewind().map_err(problem)?;
                let mut actual = Sha1::new();
                std::io::copy(&mut copy, &mut actual).map_err(problem)?;
                if actual.finalize()[..] != hash { return Err(stale()); }
                editing(root, stamp, path, text, true)?;
                let last = check(hash)?;
                match &staged {
                    Some(new) => {
                        // Written in place, it cannot be held from writers at the same time.
                        let _held = new.tmp.is_some().then_some((last, source));
                        new.put()
                    }
                    None => fs::remove_file(intact::target(path)),
                }
                .map_err(problem)
            })();
            drop(copy);
            if let Err(e) = publish {
                let _ = fs::remove_file(dest);
                return Err(e);
            }
            step.old = Some(name(path));
            step.new = text.map(|_| name(path));
            Ok(step)
        } else if let Some(tmp) = staged.as_ref().and_then(|new| new.tmp.as_ref()) {
            editing(root, stamp, path, text, false)?;
            // Atomic create-only publication. A competing creator wins without losing its file.
            fs::hard_link(tmp, path).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { stale() } else { problem(e) })?;
            Ok(Undo { new: Some(name(path)), ..step_in(root, root, path) })
        } else {
            Err(stale())
        }
    })()
}

/// Save exactly the launcher snapshot used to compute this edit. A second
/// change in one batch still restores the first snapshot.
pub(crate) fn keep_list(root: &Path, home: &Path, before: &[u8], stamp: &str) -> Result<Undo, String> {
    let file = "launcher_profiles.json";
    let mut step = step_in(root, home, &home.join(file));
    step.old = Some(file.into());
    step.new = Some(file.into());
    doing::intend(root, stamp, [step.clone()])?;
    let dest = backup_dir(root).join(stamp).join(kept_dir(&step));
    fs::create_dir_all(&dest).map_err(|e| busy(file, &e))?;
    if !dest.join(file).try_exists().map_err(|e| busy(file, &e))? {
        complete_copy(&dest.join(file), |out| std::io::Write::write_all(out, before)).map_err(|e| busy(file, &e))?;
    }
    Ok(step)
}

/// The step of a file written: over the one there, or a new one.
fn written(root: &Path, here: &Path, path: &Path) -> Undo {
    Undo { old: path.exists().then(|| name(path)), new: Some(name(path)), ..step_in(root, here, path) }
}

/// As `write`, for a file in folder `here`: the official launcher's own beside the game folder `root`. The batch and
/// its journal stay the game folder's.
pub fn write_in(root: &Path, here: &Path, path: &Path, text: impl AsRef<[u8]>, stamp: &str) -> Result<Undo, String> {
    let step = written(root, here, path);
    doing::intend(root, stamp, [step.clone()])?;
    if step.old.is_some() {
        keep_copy_in(root, here, path, stamp)?;
    }
    let dir = path.parent().unwrap_or(root);
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    intact::write(path, text.as_ref()).map_err(|e| busy(&name(path), &e))?;
    Ok(step)
}

/// Takes away a folder and the folders in it, as far as they are empty.
fn remove_empty(dir: &Path) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().is_dir() {
            remove_empty(&e.path());
        }
    }
    let _ = fs::remove_dir(dir);
}

/// How much room something takes: (bytes, files), counting folders inside. A link to a folder is not followed:
/// a world can hold one that leads back up.
pub(crate) fn size_of(path: &Path) -> (u64, usize) {
    let mut total = (0, 0);
    for e in fs::read_dir(path).into_iter().flatten().flatten() {
        if e.file_type().is_ok_and(|k| k.is_dir()) {
            let (b, f) = size_of(&e.path());
            total = (total.0 + b, total.1 + f);
        } else {
            total = (total.0 + e.metadata().map_or(0, |m| m.len()), total.1 + 1);
        }
    }
    total
}

// ---------- the same file kept once ----------

/// Whether a file in a batch's `dir` is one the game and the mods only read: a mod, a plugin, a pack, a shader pack or
/// a data pack, on or off. Only such a file may be kept as one file with names in two batches (`share`): settings, a
/// shader pack's settings beside it (`.zip.txt`) and worlds are written in place, and a second name would change too.
fn whole(dir: &str, file: &str) -> bool {
    let dirs: Vec<&str> = dir.split('/').collect();
    let base = file.strip_suffix(".disabled").unwrap_or(file).to_ascii_lowercase();
    matches!(dirs.as_slice(), ["mods" | "plugins" | "resourcepacks" | "shaderpacks"] | ["saves", _, "datapacks"]) && (base.ends_with(".jar") || base.ends_with(".zip"))
}

/// Every file of a batch's folder: the folder it lies in inside the batch ("mods", "saves/Дом/region"), its path and
/// its size. Links are not followed.
fn files_of(batch: &Path) -> Vec<(String, PathBuf, u64)> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, PathBuf, u64)>) {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let Ok(kind) = e.file_type() else { continue };
            let name = e.file_name().to_string_lossy().into_owned();
            if kind.is_dir() {
                walk(&e.path(), &if rel.is_empty() { name } else { format!("{rel}/{name}") }, out);
            } else if kind.is_file() {
                out.push((rel.to_string(), e.path(), e.metadata().map_or(0, |m| m.len())));
            }
        }
    }
    let mut out = Vec::new();
    walk(batch, "", &mut out);
    out
}

/// Whether two files hold the same bytes: read side by side, up to the first difference.
pub(crate) fn same_bytes(a: &Path, b: &Path) -> bool {
    use std::io::Read;
    fn fill(f: &mut fs::File, buf: &mut [u8]) -> Option<usize> {
        let mut n = 0;
        while n < buf.len() {
            match f.read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(k) => n += k,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return None,
            }
        }
        Some(n)
    }
    let (Ok(mut a), Ok(mut b)) = (fs::File::open(a), fs::File::open(b)) else { return false };
    let (mut x, mut y) = (vec![0u8; 1 << 16], vec![0u8; 1 << 16]);
    loop {
        match (fill(&mut a, &mut x), fill(&mut b, &mut y)) {
            (Some(0), Some(0)) => return true,
            (Some(n), Some(m)) if n == m && x[..n] == y[..n] => {}
            _ => return false,
        }
    }
}

/// Puts a second name of `file` in place of `copy`, which holds the same bytes. The name is made beside it first and
/// then put in its place, so there is a whole file under `copy` at every moment.
fn link_over(file: &Path, copy: &Path) -> std::io::Result<()> {
    let tmp = copy.with_file_name(format!(".{}.link", name(copy)));
    let _ = fs::remove_file(&tmp); // left by a run cut off: only another name of a file kept
    fs::hard_link(file, &tmp)?;
    fs::rename(&tmp, copy).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Keeps each file the game only reads (`whole`) once in the backups: a copy that is byte for byte one in an older
/// batch becomes a second name of that file (a hard link). Both batches still hold it whole, and either can be undone
/// or deleted alone (`restore`, `Room`). Run after each batch, over all of them, so the copies kept before are joined
/// too. Where the disk has no such names (FAT32, exFAT) or anything fails, the copies stay as they are and the rest
/// waits for the next batch: trying on would only read files for nothing.
pub fn share(root: &Path) {
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for b in batch_dirs(root) {
        for (dir, path, size) in files_of(&b) {
            if size > 0 && whole(&dir, &name(&path)) {
                by_size.entry(size).or_default().push(path); // oldest batch first
            }
        }
    }
    for paths in by_size.values().filter(|p| p.len() > 1) {
        let mut kept: Vec<(&Path, crate::os::FileId)> = Vec::new(); // the different files of this size
        for p in paths {
            let Some(id) = crate::os::file_id(p) else { continue };
            if kept.iter().any(|k| k.1.id == id.id) {
                continue; // one file already
            }
            match kept.iter().find(|k| same_bytes(k.0, p)) {
                Some(k) => {
                    if link_over(k.0, p).is_err() {
                        return;
                    }
                }
                None => kept.push((p, id)),
            }
        }
    }
}

/// The room the backups take, each file counted once whatever names it has in them (`share`).
#[derive(Clone, Debug, Default)]
pub struct Room {
    names: Vec<u64>, // per batch: what its folder holds, as it looks
    alone: Vec<u64>, // per batch: the files only it holds
    files: Vec<(u64, Vec<usize>, u64)>, // a file with names in these batches (as many as it has there), and all it has
}

impl Room {
    /// Reads the batches' folders, in the order given; each is then asked about by its place in `dirs`.
    pub fn of(dirs: &[PathBuf]) -> Room {
        let mut r = Room { names: vec![0; dirs.len()], alone: vec![0; dirs.len()], files: Vec::new() };
        let mut seen: HashMap<(u64, u64), usize> = HashMap::new();
        for (k, d) in dirs.iter().enumerate() {
            for (dir, path, size) in files_of(d) {
                r.names[k] += size;
                // Only Modivi gives a file a second name here, and only such a file: no other is asked about.
                let id = if whole(&dir, &name(&path)) { crate::os::file_id(&path).filter(|f| f.links > 1) } else { None };
                let Some(f) = id else {
                    r.alone[k] += size;
                    continue;
                };
                let i = *seen.entry(f.id).or_insert_with(|| {
                    r.files.push((size, Vec::new(), f.links));
                    r.files.len() - 1
                });
                r.files[i].1.push(k);
            }
        }
        r
    }

    /// Whether a file shared by batches also has a name outside them (the game's own copy): its bytes stay anyway.
    fn elsewhere(f: &(u64, Vec<usize>, u64)) -> bool {
        f.2 > f.1.len() as u64
    }

    /// What all of them take, each file once. A file with a name outside the backups is not theirs to count.
    pub fn total(&self) -> u64 {
        self.alone.iter().sum::<u64>() + self.files.iter().filter(|f| !Self::elsewhere(f)).map(|f| f.0).sum::<u64>()
    }

    /// What batch `k`'s folder holds, each of its files whole.
    pub fn size(&self, k: usize) -> u64 {
        self.names.get(k).copied().unwrap_or(0)
    }

    /// What deleting the batches `gone` says yes to would free: their own files, and those shared only among them.
    pub fn freed(&self, gone: impl Fn(usize) -> bool) -> u64 {
        let alone: u64 = self.alone.iter().enumerate().filter(|(k, _)| gone(*k)).map(|(_, b)| b).sum();
        alone + self.files.iter().filter(|f| !Self::elsewhere(f) && f.1.iter().all(|&k| gone(k))).map(|f| f.0).sum::<u64>()
    }

    /// Attribute a shared file once, so the rows in a deletion question add up to the total.
    pub fn freed_by(&self, gone: impl Fn(usize) -> bool) -> Vec<u64> {
        let mut sizes = self.alone.clone();
        for f in &self.files {
            if !Self::elsewhere(f) && f.1.iter().all(|&k| gone(k)) && let Some(&k) = f.1.first() {
                sizes[k] += f.0;
            }
        }
        sizes
    }

    /// Whether a batch `gone` says yes to holds a file with one that stays: there the file stays.
    pub fn shares(&self, gone: impl Fn(usize) -> bool) -> bool {
        self.files.iter().any(|f| f.1.iter().any(|&k| gone(k)) && f.1.iter().any(|&k| !gone(k)))
    }

    /// Another batch that holds some of the same files as batch `k`: the oldest such.
    pub fn with(&self, k: usize) -> Option<usize> {
        self.files.iter().filter(|f| f.1.contains(&k)).flat_map(|f| f.1.iter().copied()).filter(|&j| j != k).min()
    }
}

/// Brings a file of a batch back into the game. One that has another name (`share`) comes back as a copy of its own,
/// and only this batch's name of it goes: a file of the game never shares its bytes with a backup, which would
/// change with it if something wrote into it in place. Short of room for the copy, it is moved as it is.
fn take(from: &Path, to: &Path) -> Result<(), String> {
    if crate::os::file_id(from).is_some_and(|f| f.links > 1) {
        let part = to.with_file_name(format!(".{}.part", name(to)));
        if fs::copy(from, &part).is_ok() && fs::rename(&part, to).is_ok() {
            let _ = fs::remove_file(from); // a name left behind keeps the batch's folder: shown as an older backup
            return Ok(());
        }
        let _ = fs::remove_file(&part);
    }
    move_whole(from, to).map_err(|e| busy(&name(to), &e))
}

/// Publish only complete JSON. Never follow or truncate a leftover staging file.
fn publish(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    super::prefs::replace_by(&path.with_extension("json.part"), path, &bytes).map_err(|e| busy("journal.json", &e))
}

// A write can fail after the game files changed (e.g. another program opened the
// journal). In that case keep a complete, independently named replacement.
// Once present it takes precedence even if the old journal becomes writable again.
pub(super) fn journal_path(dir: &Path) -> PathBuf {
    for name in ["pending.json", "recovery.json"] {
        let path = dir.join(name);
        if !matches!(path.try_exists(), Ok(false)) { return path; }
    }
    dir.join("journal.json")
}

/// Both normal publications failed. The queue must report this independently
/// of which game changes succeeded, even if the last-resort snapshot survived.
pub(crate) fn pending(root: &Path, stamp: &str) -> bool {
    backup_dir(root).join(stamp).join("pending.json").exists()
}

pub(super) fn commit_journal(dir: &Path, j: &serde_json::Value) -> Result<(), String> {
    let path = journal_path(dir);
    if path.ends_with("pending.json") { return publish(&path, j); }
    if path.ends_with("journal.json") && publish(&path, j).is_ok() { return Ok(()); }
    publish(&dir.join("recovery.json"), j).or_else(|_| publish(&dir.join("pending.json"), j))
}

/// Check creation and rename before the first change. An empty journal is invisible to history. `left`: what is to be
/// done, for next time.
pub(crate) fn start_journal(root: &Path, stamp: &str, left: Option<serde_json::Value>) -> Result<(), String> {
    let dir = backup_dir(root).join(stamp);
    fs::create_dir_all(&dir).map_err(|e| busy("journal.json", &e))?;
    let path = journal_path(&dir);
    if path.try_exists().map_err(|e| busy("journal.json", &e))? {
        return Err(busy("journal.json", &std::io::ErrorKind::AlreadyExists.into()));
    }
    let mut j = serde_json::json!({"steps":[]});
    if let Some(left) = left {
        j["left"] = left;
        j["unfinished"] = true.into();
        j["time"] = now().into();
    }
    publish(&path, &j)
}

pub(crate) fn finish_empty(root: &Path, stamp: &str) {
    let dir = backup_dir(root).join(stamp);
    if read_journal(&dir).is_some_and(|j| j["steps"].as_array().is_some_and(Vec::is_empty)) {
        for file in ["journal.json", "recovery.json", "pending.json", doing::FILE] {
            let _ = fs::remove_file(dir.join(file));
        }
        let _ = fs::remove_dir(dir);
    }
}

/// World trimming checks the primary journal on disk before replacing each region.
pub fn write_journal(root: &Path, stamp: &str, steps: &[Undo]) {
    if !steps.is_empty() {
        let dir = backup_dir(root).join(stamp);
        if fs::create_dir_all(&dir).is_ok() {
            let _ = publish(&dir.join("journal.json"), &serde_json::json!({"time":now(),"steps":steps}));
        }
    }
}

pub fn write_journal_as(root: &Path, stamp: &str, what: What, steps: &[Undo]) -> Result<(), String> {
    put_journal(root, stamp, what, steps, None)
}

pub fn write_journal_running(root: &Path, stamp: &str, what: What, steps: &[Undo], left: &serde_json::Value) -> Result<(), String> {
    put_journal(root, stamp, what, steps, Some(left))
}

fn put_journal(root: &Path, stamp: &str, what: What, steps: &[Undo], left: Option<&serde_json::Value>) -> Result<(), String> {
    let dir = backup_dir(root).join(stamp);
    // Nothing done yet, or no more: only what is left of a batch at work is worth writing.
    if steps.is_empty() && (left.is_none() || !journal_path(&dir).exists()) { return Ok(()); }
    fs::create_dir_all(&dir).map_err(|e| busy("journal.json", &e))?;
    let mut j = serde_json::json!({ "time": now(), "steps": steps });
    if what != What::Change { j["what"] = serde_json::json!(what); }
    if let Some(left) = left {
        j["unfinished"] = true.into();
        j["left"] = left.clone();
    }
    commit_journal(&dir, &j)
}

/// Record the intended edit before publication. The regular checkpoint
/// replaces this marker immediately after the serial edit completes.
fn editing(root: &Path, stamp: &str, path: &Path, text: Option<&str>, replace: bool) -> Result<(), String> {
    use sha1::{Digest, Sha1};
    let dir = backup_dir(root).join(stamp);
    let file = journal_path(&dir);
    if !file.try_exists().map_err(|e| busy("journal.json", &e))? { return Ok(()); }
    let mut j = crate::game::scan::read_json::<serde_json::Value>(&file).ok_or_else(|| t!("common-backup-missing"))?;
    let step = Undo {
        old: replace.then(|| name(path)), new: text.map(|_| name(path)),
        ..step_in(root, root, path)
    };
    let digest = text.map(|s| format!("{:x}", Sha1::digest(s.as_bytes())));
    j["writing"] = serde_json::json!({"step":step, "after":digest});
    j["unfinished"] = true.into();
    commit_journal(&dir, &j)
}

/// If power was lost after the atomic rename but before the queue checkpoint,
/// promote only the exact bytes expected for this step. Never replay that edit.
pub(super) fn read_journal(dir: &Path) -> Option<serde_json::Value> {
    let mut j = crate::game::scan::read_json::<serde_json::Value>(&journal_path(dir))?;
    let Some(writing) = j.as_object_mut()?.remove("writing") else { return Some(j) };
    let step = serde_json::from_value::<Undo>(writing["step"].clone()).ok()?;
    let root = dir.parent()?.parent()?.parent()?;
    let file = step.new.as_ref().or(step.old.as_ref())?;
    if step.base.is_some() || step.renamed || !crate::game::scan::plain_name(file)
        || Path::new(&step.dir).components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return None;
    }
    let path = root.join(&step.dir).join(file);
    let published = match (step.new.as_ref(), writing["after"].as_str()) {
        (Some(_), Some(sha)) => crate::game::scan::sha1_file(&path).is_ok_and(|h| h == sha),
        (None, None) => matches!(path.try_exists(), Ok(false)),
        _ => false,
    };
    if published {
        j["steps"].as_array_mut()?.push(writing["step"].clone());
        if let Some(left) = j.get_mut("left").and_then(|v| v["fixes"].as_array_mut()) {
            left.retain(|fix| fix["Write"]["path"].as_str().map(Path::new) != Some(path.as_path()));
        }
    }
    Some(j)
}

/// The newest batch of the game, when it was cut short with fixes left: its folder and what is left (as JSON: the
/// game's version and the fixes). One that still runs is not cut short: its game may be shown again meanwhile.
pub fn left_over(root: &Path) -> Option<(PathBuf, serde_json::Value)> {
    // The first edit may have been staged without a completed step yet.
    let path = batch_dirs(root).into_iter().rev().find(|p| journal_path(p).is_file() || batch(p).is_some()).filter(|p| !super::doing::at_work(p))?;
    let j = read_journal(&path)?;
    let left = j.get("left").filter(|l| l["fixes"].as_array().is_some_and(|a| !a.is_empty()))?;
    Some((path, left.clone()))
}

/// Forgets what a batch cut short had left: it was finished after all, or the player did not want it. The batch stays
/// «не закончено» in the history.
pub fn forget_left(batch: &Path) {
    if let Some(mut j) = read_journal(batch)
        && let Some(o) = j.as_object_mut()
        && o.remove("left").is_some()
    {
        let _ = commit_journal(batch, &j);
    }
}

/// A batch's steps: from its journal, or (older backups) just the files lying in it. And whether it was cut short.
fn steps_of(batch: &Path) -> (Vec<Undo>, Option<u64>, What, bool) {
    let j = read_journal(batch);
    if let Some(j) = j {
        let what = serde_json::from_value(j["what"].clone()).unwrap_or_default();
        return (serde_json::from_value(j["steps"].clone()).unwrap_or_default(), j["time"].as_u64(), what, j["unfinished"] == true);
    }
    // Show any remaining loose copies in history, even for damaged journals.
    // Restore accepts this legacy interpretation only for truly absent journals.
    let mut steps = Vec::new();
    for kind in [Kind::Mod, Kind::Pack, Kind::Shader] {
        for e in fs::read_dir(batch.join(kind.dir())).into_iter().flatten().flatten() {
            steps.push(Undo { dir: kind.dir().into(), old: Some(e.file_name().to_string_lossy().into_owned()), ..Default::default() });
        }
    }
    (steps, None, What::Change, false)
}

/// One batch, from its folder; None when there is nothing in it to undo.
pub fn batch(path: &Path) -> Option<Batch> {
    let (mut steps, time, what, unfinished) = steps_of(path);
    // What the history shows and counts are files; a pin goes with its file and is undone with it (`restore` reads all).
    steps.retain(|s| s.dir != PIN_STEP);
    if steps.is_empty() {
        return None;
    }
    let now = now();
    let time = time.or_else(|| crate::time::modified(path)).unwrap_or(now);
    let j = crate::game::scan::read_json::<serde_json::Value>(&journal_path(path)).unwrap_or_default();
    let said = serde_json::from_value(j["said"].clone()).unwrap_or_default();
    let moved = serde_json::from_value(j["move"].clone()).ok();
    let (ai, new) = (j["ai"].is_string(), j["ai_new"] == true);
    let Removal { removal } = serde_json::from_value(j).unwrap_or_default();
    Some(Batch { removal, ai, new, path: path.to_path_buf(), time, age: now.saturating_sub(time), what, journal: journal_path(path).exists(), unfinished, steps, name: None, said, moved })
}

/// The name of the one mod (or pack) a batch changed, from its own file: the copy kept in the batch, else the one in
/// the game folder (the batch is `<game>/modivi/backup/<time>`). None for several files, or a file with no name in it.
/// It opens the file (only its description, no SHA-1): for «Что менял Modivi», off the window's thread.
pub fn one_name(b: &Batch) -> Option<String> {
    let Gist::Files { kind, one: Some(file), .. } = gist(&b.steps) else { return None };
    let step = b.steps.iter().find(|s| s.base.is_none() && (s.old.as_deref() == Some(file.as_str()) || s.new.as_deref() == Some(file.as_str())))?;
    let game = b.path.parent()?.parent()?.parent()?;
    let places = [b.path.join(&step.dir).join(&file), game.join(&step.dir).join(&file)];
    let path = places.into_iter().find(|p| p.is_file())?;
    let mut l = crate::game::model::Local::default();
    crate::game::scan::describe(&path, kind, &mut l, "").ok()?;
    Some(l.name).filter(|n| !n.trim().is_empty())
}

#[derive(Clone, Debug)]
pub(crate) struct ModChange {
    pub index: usize,
    pub id: String,
    pub name: String,
    pub versions: (String, String),
}

pub(crate) type ModChanges = HashMap<PathBuf, Vec<ModChange>>;

/// Read on the history worker, newest first. A later update may already have
/// put the intermediate jar in its own backup. Never infer versions from names.
pub(crate) fn mod_versions(root: &Path, batches: &mut [Batch]) -> ModChanges {
    let mut versions = ModChanges::new();
    let mut later: HashMap<&str, Option<PathBuf>> = HashMap::new();
    let mut cache = HashMap::new();
    let mut identify = |path: PathBuf| {
        cache.entry(path.clone()).or_insert_with(|| {
            let mut local = crate::game::model::Local::default();
            crate::game::scan::describe(&path, Kind::Mod, &mut local, "").ok()?;
            let v = local.version.trim();
            (!local.id.is_empty() && v.chars().any(|c| c.is_ascii_digit()) && !v.contains('$'))
                .then(|| (local.id, v.to_owned(), local.name))
        }).clone()
    };
    for b in batches {
        for (index, s) in b.steps.iter().enumerate() {
            if b.journal && !b.unfinished
                && s.dir == "mods" && s.base.is_none() && !s.renamed
                && let (Some(old), Some(new)) = (&s.old, &s.new)
                && old != new && [old, new].iter().all(|f| crate::game::scan::plain_name(f) && f.ends_with(".jar"))
                && let Some(after) = later.get(new.as_str()).cloned().unwrap_or_else(|| Some(root.join("mods").join(new)))
                && let Some((id, to, name)) = identify(b.path.join("mods").join(old))
                && let Some((other, from, _)) = identify(after)
                && id == other && from != to
                // An unrelated replacement under the same name is not evidence of a transition.
                && old.contains(&to) && new.contains(&from)
            {
                if b.steps.len() == 1 && !name.trim().is_empty() { b.name = Some(name.clone()); }
                versions.entry(b.path.clone()).or_default().push(ModChange { index, id, name, versions: (from, to) });
            }
        }
        for s in b.steps.iter().rev().filter(|s| s.dir == "mods" && s.base.is_none()) {
            if let Some(new) = &s.new {
                later.insert(new, None);
            }
            if let Some(old) = &s.old {
                later.insert(old, (b.journal && !b.unfinished && !s.renamed).then(|| b.path.join("mods").join(old)));
            }
        }
    }
    versions
}

/// What a batch did, told as a whole: what its headline says. Only the facts; the window picks the words.
#[derive(Clone, Debug, PartialEq)]
pub enum Gist {
    /// A world's land trimmed: every step is a region file of the world `world` (its folder).
    Trim { world: String },
    /// `n` files of one kind, all treated alike (`act`); `one` names the file when there is only one.
    Files { kind: Kind, act: Act, n: usize, one: Option<String> },
    /// `n` of the mods' or shader packs' own settings files.
    Settings(usize),
    /// The game's own settings (options.txt).
    Options,
    /// The launcher's files: a loader put in, the version it starts, the memory it gives the game.
    Launcher,
    /// A whole world in `saves` (one given by a friend), by its folder.
    World { name: String, act: Act },
    /// Several of these at once: how many files, and which parts of the game.
    Mixed { n: usize, parts: Vec<Part> },
}

/// What was done to a file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Updated, // another version in its place
    Added,
    Removed,
    Off,
    On,
    Changed, // written anew in place (settings), or each file something else
}

/// A part of the game a batch changed, in the order a list of them names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Mods,
    Packs,
    Shaders,
    Datapacks,
    Plugins,
    Worlds,
    Settings,
    Options,
    Launcher,
    Other,
}

/// Which part of the game a step changed, and the world of a region file (a trim) or of a data pack.
fn part_of(s: &Undo) -> (Part, Option<&str>) {
    let file = s.new.as_deref().or(s.old.as_deref()).unwrap_or_default();
    let dirs: Vec<&str> = s.dir.split('/').collect();
    let part = match dirs.as_slice() {
        ["mods"] => Part::Mods,
        ["plugins"] => Part::Plugins,
        ["resourcepacks" | "shaderpacks"] | ["saves", _, "datapacks"] if scan::dotted(file) => Part::Other, // Prism's records
        ["resourcepacks"] => Part::Packs,
        ["shaderpacks"] if file.ends_with(".txt") => Part::Settings, // a shader pack's settings lie beside it
        ["shaderpacks"] => Part::Shaders,
        ["config" | "defaultconfigs", ..] => Part::Settings,
        [""] if file == "options.txt" => Part::Options,
        [""] if file == "launcher_profiles.json" => Part::Launcher,
        ["@modrinth" | "@install"] => Part::Launcher,
        ["versions", ..] => Part::Launcher,
        ["saves"] => Part::Worlds,
        ["saves", w, "datapacks"] => return (Part::Datapacks, Some(*w)),
        // The land of a dimension: `region`, `entities` and `poi`, in the world's folder or a dimension's in it.
        ["saves", w, .., "region" | "entities" | "poi"] if file.ends_with(".mca") || file.ends_with(".mcc") => return (Part::Worlds, Some(*w)),
        _ => Part::Other,
    };
    (part, None)
}

fn act_of(s: &Undo) -> Act {
    match (&s.old, &s.new) {
        (Some(o), Some(_)) if s.renamed && o.ends_with(".disabled") => Act::On,
        _ if s.renamed => Act::Off,
        (Some(o), Some(n)) if o == n => Act::Changed,
        (Some(_), Some(_)) => Act::Updated,
        (None, Some(_)) => Act::Added,
        (Some(_), None) => Act::Removed,
        (None, None) => Act::Changed,
    }
}

/// What a batch did as a whole, from its steps (older journals too: nothing new is needed in them).
pub fn gist(steps: &[Undo]) -> Gist {
    // A pin goes with its file: «Обновлено: мод «X»», not two parts of the game.
    let files: Vec<Undo> = steps.iter().filter(|s| s.dir != PIN_STEP).cloned().collect();
    let steps = &files[..];
    let parts: Vec<(Part, Option<&str>)> = steps.iter().map(part_of).collect();
    let mut kinds: Vec<Part> = parts.iter().map(|p| p.0).collect();
    kinds.sort();
    kinds.dedup();
    let n = steps.len();
    let mixed = || Gist::Mixed { n, parts: kinds.clone() };
    let [part] = kinds[..] else { return mixed() };
    let mut acts = steps.iter().map(act_of);
    let first = acts.next().unwrap_or(Act::Changed);
    let act = if acts.all(|a| a == first) { first } else { Act::Changed };
    let world = parts[0].1;
    let one_world = parts.iter().all(|p| p.1 == world);
    match part {
        Part::Worlds if world.is_some() && one_world => Gist::Trim { world: world.unwrap_or_default().to_string() },
        Part::Worlds if n == 1 => Gist::World { name: steps[0].new.clone().or(steps[0].old.clone()).unwrap_or_default(), act },
        Part::Mods | Part::Packs | Part::Shaders | Part::Datapacks | Part::Plugins => {
            let kind = match part {
                Part::Mods => Kind::Mod,
                Part::Packs => Kind::Pack,
                Part::Shaders => Kind::Shader,
                Part::Plugins => Kind::Plugin,
                _ => Kind::Datapack,
            };
            // The one file by the name it has now: switched off, by its name before.
            let one = (n == 1).then(|| if act == Act::Off { steps[0].old.clone() } else { steps[0].new.clone().or(steps[0].old.clone()) }).flatten();
            Gist::Files { kind, act, n, one }
        }
        Part::Settings => Gist::Settings(n),
        Part::Options => Gist::Options,
        Part::Launcher => Gist::Launcher,
        _ => mixed(),
    }
}

/// The folders of the batches, oldest first: they are named by their time (`apply::stamp`).
pub(crate) fn batch_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(backup_dir(root)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort_by_cached_key(|p| {
        let file = name(p);
        let (base, n) = file.get(19..).and_then(|s| s.strip_prefix('-')).and_then(|s| s.parse::<u64>().ok())
            .map_or((file.as_str(), 1), |n| (&file[..19], n));
        (base.to_owned(), n)
    });
    dirs
}

/// All batches, newest first.
pub fn batches(root: &Path) -> Vec<Batch> {
    let mut out: Vec<Batch> = batch_dirs(root).iter().rev().filter_map(|d| batch(d)).collect();
    out.sort_by_key(|b| b.age);
    out
}

/// A step added to a batch's journal once the batch is over: a pin put when its file came (`care::pin_step`), so that
/// «Вернуть» of that change takes the pin away too. Written beside the journal and then put in its place.
pub(crate) fn add_step(batch: &Path, step: Undo) {
    let path = journal_path(batch);
    let Some(mut j) = crate::game::scan::read_json::<serde_json::Value>(&path) else { return };
    let (Some(steps), Ok(step)) = (j["steps"].as_array_mut(), serde_json::to_value(step)) else { return };
    steps.push(step);
    let _ = commit_journal(batch, &j);
}

/// What a batch's changes were (`Said`), into its journal once it is over.
pub(crate) fn add_said(batch: &Path, said: &[Said]) {
    add(batch, "said", serde_json::json!(said));
}

/// The same for a move to another version of the game.
pub(crate) fn add_move(batch: &Path, m: &Move) {
    add(batch, "move", serde_json::json!(m));
}

pub(crate) fn add_removal(batch: &Path, copies: &[(String, PathBuf)]) {
    if !copies.is_empty() {
        add(batch, "removal", serde_json::json!(copies));
    }
}

/// Says in a batch's journal that an AI app asked for it (`mcp`), by the id of its plan: only such a batch it may take
/// back, and once (None: it was). `alone`: the player did not press a button for it, so the first page tells of it.
pub(crate) fn mark_ai(batch: &Path, plan: Option<&str>, alone: bool) {
    add(batch, "ai", plan.into());
    if alone || plan.is_none() {
        add(batch, "ai_new", alone.into());
    }
}

/// The player has seen what an AI app did by itself.
pub(crate) fn seen_ai(batch: &Path) {
    add(batch, "ai_new", false.into());
}

/// What AI apps did by themselves and the player has not seen, newest first; of the last changes only.
pub(crate) fn new_by_ai(root: &Path) -> Vec<Batch> {
    batch_dirs(root).iter().rev().take(30).filter_map(|d| batch(d)).filter(|b| b.ai && b.new).collect()
}

/// The newest batch an AI app asked for that was not taken back, and the id of its plan; `plan`: that one's.
pub(crate) fn by_ai(root: &Path, plan: Option<&str>) -> Option<(PathBuf, String)> {
    batch_dirs(root).into_iter().rev().find_map(|b| {
        let id = crate::game::scan::read_json::<serde_json::Value>(&journal_path(&b))?["ai"].as_str()?.to_string();
        plan.is_none_or(|p| p == id).then_some((b, id))
    })
}

fn add(batch: &Path, key: &str, value: serde_json::Value) {
    let Some(mut j) = crate::game::scan::read_json::<serde_json::Value>(&journal_path(batch)) else { return };
    j[key] = value;
    let _ = commit_journal(batch, &j);
}

/// The newest batch, for the first page: only the newest journals are read, not the whole history.
pub fn newest(root: &Path) -> Option<Batch> {
    batch_dirs(root).iter().rev().find_map(|d| batch(d))
}

/// Only actual region changes of one local world can run without an installed game version.
pub(crate) fn trim_only(root: &Path, path: &Path) -> bool {
    let (steps, ..) = steps_of(path);
    only_regions(root, path, &steps)
}

fn only_regions(root: &Path, path: &Path, steps: &[Undo]) -> bool {
    if path.parent() != Some(backup_dir(root).as_path()) { return false; }
    let Some(first) = steps.first().and_then(region_world) else { return false };
    steps.iter().all(|s| region_world(s) == Some(first))
}

fn region_world(s: &Undo) -> Option<&str> {
    let fields: Vec<_> = s.dir.split('/').collect();
    let ["saves", w, .., "region" | "entities" | "poi"] = fields.as_slice() else { return None };
    if s.renamed || s.base.is_some() || fields.iter().any(|v| v.is_empty() || matches!(*v, "." | "..") || v.contains(['\\', ':'])) {
        return None;
    }
    let old = s.old.as_deref()?;
    if s.new.as_deref().is_some_and(|n| n != old) { return None; }
    let parts: Vec<_> = old.split('.').collect();
    match parts.as_slice() {
        ["r", x, z, "mca"] | ["c", x, z, "mcc"] if x.parse::<i32>().is_ok() && z.parse::<i32>().is_ok() => Some(w),
        _ => None,
    }
}

/// Reject an incomplete backup before touching any current file. The presence of a
/// same-named current file says nothing about a previous attempt to restore it.
fn check_copy(batch: &Path, s: &Undo) -> Result<(), String> {
    if s.renamed || matches!(s.dir.as_str(), PIN_STEP | crate::launcher::others::MODRINTH_STEP) { return Ok(()); }
    let Some(old) = &s.old else { return Ok(()) };
    let file = if s.dir == INSTALL_STEP { crate::launcher::official::entry_file(batch, old) } else { batch.join(kept_dir(s)).join(old) };
    if file.try_exists().map_err(|e| busy(old, &e))? { Ok(()) } else {
        Err(t!("changes-stuck", file = old, why = t!("common-backup-missing")))
    }
}

pub fn restore(root: &Path, batch: &Path, stamp: &str) -> Result<Vec<Undo>, String> {
    let mut done = Vec::new();
    restore_into(root, batch, stamp, &mut done, false)?;
    Ok(done)
}

/// The caller owns all reverse steps in this job. A partially successful
/// restore contributes its steps even on Err, before another fix can run.
pub(crate) fn restore_into(root: &Path, batch: &Path, stamp: &str, done: &mut Vec<Undo>, regions_only: bool) -> Result<(), String> {
    let start = done.len();
    let source = journal_path(batch);
    let journal = if source.try_exists().map_err(|e| busy("journal.json", &e))? {
        Some(read_journal(batch).ok_or_else(|| t!("common-backup-missing"))?)
    } else { None };
    let mut steps: Vec<Undo> = match &journal {
        Some(j) => serde_json::from_value(j["steps"].clone()).map_err(|_| t!("common-backup-missing"))?,
        None => steps_of(batch).0,
    };
    // The queue may have waited for the game to close since checking the
    // version. Validate the exact steps about to run, not just the old file.
    if regions_only && !only_regions(root, batch, &steps) { return Err(t!("common-backup-missing")); }
    if journal.as_ref().is_some_and(|j| j["vacated"] == true)
        && let Some(s) = steps.last() && let Some(old) = &s.old && !joins(s)
        && s.base.as_deref().unwrap_or(root).join(&s.dir).join(old).try_exists().map_err(|e| busy(old, &e))?
    {
        return Err(busy(old, &std::io::ErrorKind::AlreadyExists.into()));
    }
    if steps.is_empty() { return Err(t!("common-backup-missing")); }
    // Several packs may have edited the same options file with one original copy.
    let mut edits = std::collections::HashSet::new();
    steps.retain(|s| s.old.is_none() || s.old != s.new || edits.insert((s.base.clone(), s.dir.clone(), s.old.clone())));
    for s in &steps { check_copy(batch, s)?; }
    doing::undoing(root, stamp, steps.iter().rev().flat_map(|s| reverse(root, s)), batch)?;
    for i in (0..steps.len()).rev() {
        let before = done.len();
        if let Err(e) = undo_step(root, batch, &steps[i], stamp, done) {
            // A failed step may already have moved the replacement into the reverse
            // batch. Do not move a later file of that name on retry.
            if done[before..].iter().any(|d| d.old.is_some() && d.old == steps[i].new) {
                steps[i].new = None;
            }
            if done.len() > start {
                write_journal_as(root, stamp, What::Undo, done)?;
                // Only the unprocessed prefix belongs to the original batch now.
                // This includes new-only steps, which have no copy to test for.
                let mut j = journal.unwrap_or_else(|| serde_json::json!({"time":now()}));
                j["vacated"] = (done.len() > before).into();
                j["steps"] = serde_json::json!(&steps[..=i]);
                j["unfinished"] = true.into();
                if let Some(o) = j.as_object_mut() { o.remove("left"); o.remove("said"); }
                commit_journal(batch, &j)?;
            }
            return Err(e);
        }
    }
    // Removing an installation from Modrinth App has no reverse step of its own.
    if done.len() == start && !steps.iter().any(|s| s.dir == crate::launcher::others::MODRINTH_STEP) {
        return Err(t!("common-backup-missing"));
    }
    // Keep the reverse journal before retiring the source, including when the
    // caller is interrupted before its next queue checkpoint.
    write_journal_as(root, stamp, What::Undo, done)?;
    // The launcher now holds its entry. Only consume the saved entry after every step succeeded.
    for step in steps.iter().filter(|s| s.dir == INSTALL_STEP) {
        if let Some(key) = &step.old && done[start..].iter().any(|s| s.dir == INSTALL_STEP && s.base == step.base && s.new.as_ref() == Some(key)) {
            let _ = fs::remove_file(crate::launcher::official::entry_file(batch, key));
        }
    }
    used_up(batch)
}

/// All of a batch is undone: only the journal and empty folders are left of it, and they go.
fn used_up(batch: &Path) -> Result<(), String> {
    for path in [batch.join("journal.json"), batch.join("recovery.json"), batch.join("pending.json")] {
        if let Err(e) = fs::remove_file(path) && e.kind() != std::io::ErrorKind::NotFound {
            commit_journal(batch, &serde_json::json!({"steps":[]}))?;
            break;
        }
    }
    let _ = fs::remove_dir_all(batch.join(prism::KEPT)); // each is back, or its file's own by now
    remove_empty(batch);
    Ok(())
}

/// What undoing step `s` is about to do (`doing`): something else that took the file's name goes first. What is not a
/// file by itself (a pin, a launcher's entry, a tool's folder put together again) is not told.
fn reverse(root: &Path, s: &Undo) -> Vec<Undo> {
    if s.dir.starts_with('@') || joins(s) {
        return Vec::new();
    }
    let dir = s.base.as_deref().unwrap_or(root).join(&s.dir);
    let step = Undo { dir: s.dir.clone(), base: s.base.clone(), ..Default::default() };
    let there = s.old.as_ref().filter(|_| !s.renamed && s.old != s.new).and_then(|o| on_disk(&dir.join(o))).map(|p| Undo { old: Some(name(&p)), ..step.clone() });
    let back = Undo { old: s.new.clone().filter(|n| dir.join(n).exists()), new: s.old.clone(), renamed: s.renamed, record: s.record.clone(), ..step };
    there.into_iter().chain([back]).collect()
}

/// An undo of `batch` was broken off having done `steps`: the batch keeps what is still to be undone. True when that is
/// nothing.
pub(super) fn undone_by(batch: &Path, steps: &[Undo]) -> bool {
    let Some(mut j) = read_journal(batch) else {
        return self::batch(batch).is_none() && used_up(batch).is_ok(); // its journal goes last
    };
    let Ok(all) = serde_json::from_value::<Vec<Undo>>(j["steps"].clone()) else { return false };
    let rest = |mut s: Undo| {
        let mut same = steps.iter().filter(|t| t.base == s.base && t.dir == s.dir);
        let went = s.new.is_some() && same.clone().any(|t| t.old == s.new);
        let came = s.old.is_some() && same.any(|t| t.new == s.old) && (s.renamed || check_copy(batch, &s).is_err());
        // In a game of Prism's the old file comes back first (`undo_recorded`): the new one is still to go.
        if came && !went && !s.renamed && s.old != s.new && s.new.as_ref().is_some_and(|n| batch.ancestors().nth(3).is_some_and(|root| s.base.as_deref().unwrap_or(root).join(&s.dir).join(n).exists())) {
            s.old = None;
            return Some(s);
        }
        if came || s.old.is_none() && went {
            return None;
        }
        if went && s.old != s.new {
            s.new = None;
        }
        Some(s)
    };
    let left: Vec<Undo> = all.iter().cloned().filter_map(rest).collect();
    if left.is_empty() {
        return used_up(batch).is_ok();
    }
    if serde_json::json!(left) != j["steps"] {
        j["steps"] = serde_json::json!(left);
        j["unfinished"] = true.into();
        if let Some(o) = j.as_object_mut() { o.remove("left"); o.remove("said"); }
        let _ = commit_journal(batch, &j);
    }
    false
}

/// Whether step `s` took away a folder a tool keeps among the packs (Prism's «.index», which Modivi up to 0.1.1 offered to
/// take out as no pack), or something in one.
fn joins(s: &Undo) -> bool {
    let (Some(old), None, None) = (&s.old, &s.new, &s.base) else { return false };
    let at = format!("{}/{old}", s.dir);
    match at.split('/').collect::<Vec<_>>()[..] {
        ["resourcepacks" | "shaderpacks", own, ..] | ["saves", _, "datapacks", own, ..] => scan::dotted(own),
        _ => false,
    }
}

/// Undoes step `s` (`joins`) where the tool has made its folder anew: what is not in it comes back file by file, and what
/// the tool has written there since stays. The old one of such two files goes on to the history. False: it is the old one
/// that is to be there, and comes back as any file does.
fn join(root: &Path, batch: &Path, s: &Undo, stamp: &str, done: &mut Vec<Undo>) -> Result<bool, String> {
    let old = s.old.as_deref().unwrap_or_default();
    let (from, to) = (batch.join(&s.dir).join(old), root.join(&s.dir).join(old));
    if from.is_dir() != to.is_dir() {
        return Ok(false);
    }
    if from.is_dir() {
        let mut inside = fs::read_dir(&from).and_then(|d| d.map(|e| e.map(|e| name(&e.path()))).collect::<Result<Vec<_>, _>>()).map_err(|e| busy(old, &e))?;
        inside.sort();
        for file in &inside {
            undo_step(root, batch, &Undo { dir: format!("{}/{old}", s.dir), old: Some(file.clone()), ..Default::default() }, stamp, done)?;
        }
        if !inside.is_empty() {
            return Ok(true);
        }
    } else if let Some(packs) = to.parent().and_then(Path::parent)
        && !prism::speaks(&to, packs)
        && prism::speaks(&from, packs)
    {
        return Ok(false);
    }
    let aside = backup_dir(root).join(stamp).join(&s.dir);
    if aside.join(old).exists() {
        return Err(busy(old, &std::io::ErrorKind::AlreadyExists.into())); // a second restore in this job, as in `undo_step`
    }
    fs::create_dir_all(&aside).and_then(|()| move_whole(&from, &aside.join(old))).map_err(|e| busy(old, &e))?;
    done.push(Undo { dir: s.dir.clone(), old: s.old.clone(), ..Default::default() });
    Ok(true)
}

/// Undoes one step of `batch`; `done` gets what was moved, even when the step fails halfway.
fn undo_step(root: &Path, batch: &Path, s: &Undo, stamp: &str, done: &mut Vec<Undo>) -> Result<(), String> {
    // Not a file: a pin of Modivi's own, taken away or put back as it was.
    if s.dir == PIN_STEP {
        crate::game::care::pin_undo(root, s, done);
        return Ok(());
    }
    // Not a file: a new instance in Modrinth App's list, taken out of it again.
    if s.dir == crate::launcher::others::MODRINTH_STEP {
        return s.new.as_deref().map_or(Ok(()), crate::launcher::others::modrinth_forget);
    }
    // Not a file: one installation of the official launcher's list, taken out or put back alone.
    if s.dir == INSTALL_STEP {
        return crate::launcher::official::install_undo(root, batch, s, stamp, done);
    }
    let here = s.base.as_deref().unwrap_or(root);
    let dir = here.join(&s.dir);
    // The official launcher's list of installations (a loader, the memory, the version to start): only while the launcher
    // is closed, as it was changed. Open, it writes its own list over the file as it closes, and the undo is lost unsaid.
    let list = |n: &Option<String>| n.as_deref() == Some("launcher_profiles.json");
    if s.dir.is_empty() && (list(&s.old) || list(&s.new)) {
        crate::launcher::starter::closed()?;
        if list(&s.old) && list(&s.new) && dir.join("launcher_profiles.json").exists() {
            let saved = batch.join(kept_dir(s)).join("launcher_profiles.json");
            let bytes = fs::read(&saved).map_err(|e| busy("launcher_profiles.json", &e))?;
            let before = fs::read(dir.join("launcher_profiles.json")).map_err(|e| busy("launcher_profiles.json", &e))?;
            let step = keep_list(root, here, &before, stamp)?;
            crate::launcher::official::replace_list(here, &before, &bytes)?;
            done.push(step);
            let _ = fs::remove_file(saved);
            return Ok(());
        }
    }
    check_copy(batch, s)?;
    if joins(s) && dir.join(s.old.as_deref().unwrap_or_default()).exists() && join(root, batch, s, stamp, done)? {
        return Ok(());
    }
    if let Some(w) = region_world(s)
        && crate::share::world_pack::world_open(&root.join("saves").join(w))
    {
        return Err(t!("world_trim-game-open"));
    }
    if s.renamed {
        // Renamed back in place. If it was switched back by hand meanwhile, there is nothing to do.
        if let (Some(o), Some(n)) = (&s.old, &s.new) && dir.join(n).exists() && !dir.join(o).exists() {
            fs::rename(dir.join(n), dir.join(o)).map_err(|e| busy(n, &e))?;
            done.push(Undo { dir: s.dir.clone(), old: Some(n.clone()), new: Some(o.clone()), renamed: true, base: s.base.clone(), ..Default::default() });
        }
        return Ok(());
    }
    // A second restore in this job must never replace an earlier reverse copy.
    let destination = backup_dir(root).join(stamp).join(kept_dir(s));
    for file in [s.old.as_ref(), s.new.as_ref()].into_iter().flatten() {
        if destination.join(file).try_exists().map_err(|e| busy(file, &e))? && dir.join(file).exists() {
            return Err(busy(file, &std::io::ErrorKind::AlreadyExists.into()));
        }
    }
    // Settings written over: the text comes back into the file there, which stays the same one (`intact`).
    let settings = s.old.as_ref().filter(|o| s.new.as_ref() == Some(o) && s.record.is_none() && region_world(s).is_none() && !whole(&s.dir, o));
    if let Some(o) = settings.filter(|o| dir.join(o).is_file()) {
        let (from, to) = (batch.join(kept_dir(s)).join(o), dir.join(o));
        let bytes = fs::read(&from).map_err(|e| busy(o, &e))?;
        let step = keep_copy_in(root, here, &to, stamp)?;
        intact::write(&to, &bytes).map_err(|e| {
            let _ = fs::remove_file(destination.join(o));
            busy(o, &e)
        })?;
        let _ = fs::remove_file(from);
        done.push(step);
        return Ok(());
    }
    if s.base.is_none() && prism::index(root, &s.dir).is_some() {
        return undo_recorded(root, batch, s, stamp, done);
    }
    let mut step = Undo { dir: s.dir.clone(), base: s.base.clone(), ..Default::default() };
    let moved = (|| -> Result<(), String> {
        if let Some(n) = &s.new && dir.join(n).exists() {
            step.old = put_away(root, here, &dir.join(n), stamp)?.old;
        }
        if let Some(o) = &s.old {
            let from = batch.join(kept_dir(s)).join(o);
            if !from.try_exists().map_err(|e| busy(o, &e))? { return Err(t!("common-backup-missing")); }
            if let Some(there) = on_disk(&dir.join(o)) {
                done.push(backup_in(root, here, &there, stamp)?); // something else took the name meanwhile
            }
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            // The link to the settings is still there when they were reset.
            take(&from, &if s.new.is_none() { intact::target(&dir.join(o)) } else { dir.join(o) })?;
            step.new = Some(o.clone());
        }
        Ok(())
    })();
    if step.old.is_some() || step.new.is_some() {
        done.push(step);
    }
    moved?;
    if let (Some(o), Some(n), Some(kind)) = (&s.old, &s.new, Kind::from_dir(&s.dir)) && o != n {
        rename_refs(root, kind, n, o);
    }
    Ok(())
}

/// Takes out again what batch `stamp`, still at work, has just put in with `steps`: the files they took the place of are
/// back, and the new ones go, as downloads that were not used.
pub(crate) fn take_back(root: &Path, stamp: &str, steps: &[Undo]) -> Result<(), String> {
    let (batch, away) = (backup_dir(root).join(stamp), format!("{stamp}.back"));
    let mut done = Vec::new();
    let went = steps.iter().rev().try_for_each(|s| undo_step(root, &batch, s, &away, &mut done));
    let dir = backup_dir(root).join(&away);
    for s in steps {
        if let Some(n) = &s.new {
            let _ = fs::remove_file(dir.join(kept_dir(s)).join(n));
        }
    }
    let _ = fs::remove_dir_all(dir.join(prism::KEPT));
    remove_empty(&dir);
    if dir.exists() {
        write_journal_as(root, &away, What::Undo, &done)?; // a file of the player's that had taken a name meanwhile
    }
    went
}

/// `undo_step` for a file of a game of Prism Launcher, and its record with it (`launcher::prism`). As in the change
/// (`apply::swap`), the record names a file that is there at every moment: the old file comes back beside the new one,
/// the record turns to it, the new file goes last. When one of them does not go, all is as it was.
fn undo_recorded(root: &Path, batch: &Path, s: &Undo, stamp: &str, done: &mut Vec<Undo>) -> Result<(), String> {
    let dir = root.join(&s.dir);
    let leaves = s.new.as_ref().map(|n| dir.join(n)).filter(|p| p.exists());
    let back = s.old.as_ref().map(|o| (batch.join(&s.dir).join(o), dir.join(o)));
    if leaves.is_none() && back.is_none() {
        return Ok(()); // the file is gone already
    }
    if let Some(there) = back.as_ref().and_then(|(_, to)| on_disk(to)) && !leaves.as_ref().is_some_and(|new| same_file(new, &there)) {
        done.push(backup(root, &there, stamp)?); // something else took the name meanwhile
    }
    let mut record = prism::undo(root, batch, s);
    if let Some(r) = &mut record {
        r.keep(root, &s.dir, stamp)?;
    }
    let turn = |stays: bool| record.as_ref().filter(|r| r.stays() == stays).is_none_or(prism::Change::put);
    let mut step = Undo { dir: s.dir.clone(), ..Default::default() };
    let moved = (|| -> Result<bool, String> {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut turned = true;
        match (&back, &leaves) {
            // The same name, perhaps in another case: the file is replaced at once, its copy kept first.
            (Some((from, to)), Some(new)) if same_file(to, new) => {
                step.old = keep_copy(root, new, stamp)?.old;
                turned &= turn(true);
                take(from, to).inspect_err(|_| {
                    let _ = fs::remove_file(backup_dir(root).join(stamp).join(&s.dir).join(name(new)));
                })?;
                spell(to);
            }
            (back, leaves) => {
                if let Some((from, to)) = back {
                    take(from, to)?;
                }
                turned &= turn(true);
                if let Some(new) = leaves {
                    step.old = put_away(root, root, new, stamp).inspect_err(|_| {
                        if let Some((from, to)) = back {
                            let _ = move_whole(to, from);
                        }
                    })?.old;
                }
            }
        }
        Ok(turned & turn(false))
    })();
    match moved {
        Ok(turned) => {
            if let Some(r) = record.filter(|_| turned) {
                r.into_step(&mut step);
            }
        }
        Err(e) => {
            if let Some(r) = &record {
                r.put_back();
            }
            return Err(e);
        }
    }
    step.new = back.map(|(_, to)| name(&to));
    done.push(step);
    if let (Some(o), Some(n), Some(kind)) = (&s.old, &s.new, Kind::from_dir(&s.dir)) && o != n {
        rename_refs(root, kind, n, o);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file looked into for a moment does not stop its folder from being moved.
    #[cfg(windows)]
    #[test]
    fn a_folder_looked_into_is_moved() {
        let root = crate::testkit::temp("move-held");
        let (from, to) = (root.join("a"), root.join("b"));
        fs::create_dir_all(&from).unwrap();
        fs::write(from.join("level.dat"), "x").unwrap();
        let held = fs::File::open(from.join("level.dat")).unwrap();
        assert!(fs::rename(&from, &to).is_err());
        let wait = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(250));
            drop(held);
        });
        move_whole(&from, &to).unwrap();
        wait.join().unwrap();
        assert!(to.join("level.dat").is_file() && !from.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn risk_full_disk_during_backup_does_not_accept_a_prefix() {
        use std::io::Write;
        let root = crate::testkit::game_folder("risk-partial-copy");
        let current = root.join("options.txt");
        fs::write(&current, "original").unwrap();
        let dir = backup_dir(&root).join("test");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("options.txt");
        let fault = complete_copy(&path, |out| {
            out.write_all(b"ori")?;
            Err(std::io::ErrorKind::StorageFull.into())
        });
        assert_eq!(fault.unwrap_err().kind(), std::io::ErrorKind::StorageFull);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        assert_eq!(fs::read(&current).unwrap(), b"original");
        write_journal(&root, "test", &[write(&root, &current, "new", "test").unwrap()]);
        assert_eq!(fs::read(path).unwrap(), b"original");
        restore(&root, &dir, "undo").unwrap();
        assert_eq!(fs::read(current).unwrap(), b"original");
    }


    #[test]
    fn an_incomplete_batch_never_consumes_a_live_file_or_its_journal() {
        let root = crate::testkit::game_folder("incomplete-batch");
        for (stamp, missing) in [("a", "options.txt"), ("b", "other.txt")] {
            let mut steps = Vec::new();
            for file in ["options.txt", "other.txt"] {
                let path = root.join(file);
                fs::write(&path, "old").unwrap();
                steps.push(write(&root, &path, "current", stamp).unwrap());
            }
            let b = backup_dir(&root).join(stamp);
            write_journal(&root, stamp, &steps);
            fs::remove_file(b.join(missing)).unwrap();
            assert!(restore(&root, &b, "attempt").is_err());
            assert_eq!(batch(&b).unwrap().steps.len(), 2);
            for file in ["options.txt", "other.txt"] {
                assert_eq!(fs::read(root.join(file)).unwrap(), b"current");
            }
            fs::write(b.join(missing), "old").unwrap();
            assert_eq!(restore(&root, &b, &format!("undo-{stamp}")).unwrap().len(), 2);
        }
    }

    #[test]
    fn a_retry_skips_new_only_steps_already_undone() {
        let root = crate::testkit::game_folder("retry-new");
        let batch = backup_dir(&root).join("old");
        fs::create_dir_all(batch.join("mods")).unwrap();
        fs::write(batch.join("mods/a.jar"), "old").unwrap();
        fs::write(root.join("mods"), "blocks the folder").unwrap();
        fs::write(root.join("created.txt"), "first").unwrap();
        let steps = [
            Undo { dir: "mods".into(), old: Some("a.jar".into()), ..Default::default() },
            Undo { new: Some("created.txt".into()), ..Default::default() },
        ];
        write_journal(&root, "old", &steps);
        assert!(restore(&root, &batch, "partial").is_err());
        assert_eq!(steps_of(&batch).0.len(), 1);
        assert_eq!(fs::read(backup_dir(&root).join("partial/created.txt")).unwrap(), b"first");
        fs::write(root.join("created.txt"), "later").unwrap();
        fs::remove_file(root.join("mods")).unwrap();
        restore(&root, &batch, "rest").unwrap();
        assert_eq!(fs::read(root.join("created.txt")).unwrap(), b"later");
        assert_eq!(fs::read(root.join("mods/a.jar")).unwrap(), b"old");
    }

    #[test]
    fn loose_files_are_restorable_only_without_a_journal() {
        let root = crate::testkit::game_folder("legacy-restore");
        let b = backup_dir(&root).join("legacy");
        fs::create_dir_all(b.join("mods")).unwrap();
        fs::write(b.join("mods/a.jar"), b"old").unwrap();
        fs::write(b.join("journal.json"), b"{").unwrap();
        assert!(batch(&b).is_some());
        assert!(restore(&root, &b, "wrong").is_err());
        fs::remove_file(b.join("journal.json")).unwrap();
        restore(&root, &b, "legacy-back").unwrap();
        assert_eq!(fs::read(root.join("mods/a.jar")).unwrap(), b"old");
    }

    #[test]
    fn only_region_files_of_one_world_bypass_the_version_check() {
        let root = crate::testkit::game_folder("region-only");
        let b = backup_dir(&root).join("test");
        let s = Undo { dir: "saves/W/DIM-1/region".into(), old: Some("r.-2.3.mca".into()), ..Default::default() };
        write_journal(&root, "test", std::slice::from_ref(&s));
        assert!(trim_only(&root, &b));
        for other in [
            Undo { base: Some(root.clone()), ..s.clone() },
            Undo { dir: "saves/Other/poi".into(), ..s.clone() },
            Undo { dir: "saves/W/../region".into(), ..s.clone() },
            Undo { new: Some("options.txt".into()), ..s.clone() },
            Undo { dir: "mods".into(), ..s.clone() },
            Undo { dir: PIN_STEP.into(), ..s.clone() },
        ] {
            write_journal(&root, "test", &[s.clone(), other]);
            assert!(!trim_only(&root, &b));
            assert!(restore_into(&root, &b, "reject", &mut Vec::new(), true).is_err());
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_locked_world_cannot_be_restored_even_without_a_game_version() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::game_folder("region-locked");
        let w = root.join("saves/W");
        fs::create_dir_all(w.join("region")).unwrap();
        let path = w.join("region/r.0.0.mca");
        fs::write(&path, "old").unwrap();
        write_journal(&root, "old", &[write(&root, &path, "new", "old").unwrap()]);
        let b = backup_dir(&root).join("old");
        let lock = fs::OpenOptions::new().create_new(true).write(true).share_mode(0).open(w.join("session.lock")).unwrap();
        assert!(restore(&root, &b, "bad").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"new");
        drop(lock);
        restore(&root, &b, "ok").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"old");
    }

    #[test]
    fn a_late_journal_failure_keeps_the_current_steps() {
        let root = crate::testkit::game_folder("journal-late");
        for (stamp, blocked) in [("write", "journal.json.part"), ("rename", "journal.json")] {
            let b = backup_dir(&root).join(stamp);
            let path = root.join("options.txt");
            fs::write(&path, "old").unwrap();
            let step = write(&root, &path, "new", stamp).unwrap();
            fs::create_dir_all(b.join(blocked)).unwrap();
            write_journal_as(&root, stamp, What::Change, &[step]).unwrap();
            assert_eq!(batch(&b).unwrap().steps.len(), 1);
            fs::remove_dir(b.join(blocked)).unwrap();
            restore(&root, &b, &format!("undo-{stamp}")).unwrap();
            assert_eq!(fs::read(path).unwrap(), b"old");
        }
    }

    #[test]
    fn missing_backup_is_not_an_undo() {
        let root = crate::testkit::game_folder("lost-copy");
        let batch = backup_dir(&root).join("old");
        let undo = || restore(&root, &batch, "back");
        assert!(undo().is_err());
        let file = root.join("options.txt");
        fs::write(&file, "old").unwrap();
        write_journal(&root, "old", &[write(&root, &file, "new", "old").unwrap()]);
        fs::remove_file(batch.join("options.txt")).unwrap();
        assert!(undo().is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");
        assert!(batch.join("journal.json").is_file());
        fs::write(batch.join("options.txt"), "old").unwrap();
        assert_eq!(undo().unwrap().len(), 1);
        assert!(undo().is_err());
    }

    #[test]
    fn newest_first_even_in_the_same_second() {
        let root = crate::testkit::game_folder("same-second-order");
        for suffix in ["", "-2", "-10"] {
            let dir = backup_dir(&root).join(format!("2026-12-12_10-11-12{suffix}"));
            fs::create_dir_all(&dir).unwrap();
            let step = Undo { dir: "mods".into(), old: Some("x.jar".into()), ..Default::default() };
            fs::write(dir.join("journal.json"), serde_json::json!({"steps":[step], "time": 1}).to_string()).unwrap();
        }
        let all = batches(&root);
        assert!(name(&all[0].path).ends_with("-10") && name(&all[1].path).ends_with("-2"));
        assert_eq!(newest(&root).unwrap().path, all[0].path);
    }

    /// A batch of one mod, taken away (so the game has it no more): «Что менял Modivi» calls it by the name its own file
    /// gives, read from the copy the batch keeps. Reading the batch itself opens no file (it is done on every scan).
    #[test]
    fn one_mod_by_its_name() {
        let root = crate::testkit::temp("changes-one-name");
        let batch = backup_dir(&root).join("20261123-150000");
        std::fs::create_dir_all(batch.join("mods")).unwrap();
        crate::testkit::zip(&batch.join("mods/sodium-0.9.0.jar"), &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"sodium","name":"Sodium","version":"0.9.0"}"#)]);
        let steps = vec![Undo { dir: "mods".into(), old: Some("sodium-0.9.0.jar".into()), ..Default::default() }];
        std::fs::write(batch.join("journal.json"), serde_json::to_vec(&serde_json::json!({ "steps": steps, "time": 1 })).unwrap()).unwrap();
        let b = super::batch(&batch).expect("a batch");
        assert_eq!(b.name, None, "not read with the batch");
        assert_eq!(one_name(&b), Some("Sodium".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A folder moved to another disk is copied, checked and only then taken away: its files come whole.
    #[test]
    fn a_folder_copied_over() {
        let base = crate::testkit::temp("changes-copy-over");
        let (from, to) = (base.join("Сборка"), base.join("backup").join("Сборка"));
        fs::create_dir_all(from.join("saves").join("Мир")).unwrap();
        fs::write(from.join("options.txt"), "lang:ru_ru").unwrap();
        fs::write(from.join("saves").join("Мир").join("level.dat"), [1u8; 300]).unwrap();
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        let size = size_of(&from);
        copy_over(&from, &to).unwrap();
        assert!(!from.exists());
        assert_eq!(size_of(&to), size);
        assert_eq!(fs::read_to_string(to.join("options.txt")).unwrap(), "lang:ru_ru");
        // One that does not go through leaves nothing beside it, and what had the name before it is not touched.
        let taken = base.join("backup").join("Занято");
        fs::create_dir_all(&taken).unwrap();
        fs::write(taken.join("a"), "a file").unwrap();
        assert!(copy_over(&to, &taken).is_err());
        assert!(to.join("options.txt").is_file() && fs::read_to_string(taken.join("a")).unwrap() == "a file");
        assert_eq!(crate::testkit::names(&base.join("backup")).len(), 2);
        let _ = fs::remove_dir_all(&base);
    }

    /// Two files of one name in one batch: the second stays in the game, and the copy of the first stays the first's.
    #[test]
    fn a_copy_is_not_written_over_in_its_batch() {
        let root = crate::testkit::temp("changes-name-twice");
        fs::create_dir_all(root.join("mods")).unwrap();
        let mine = root.join("mods/a.jar");
        fs::write(&mine, "the player's").unwrap();
        backup(&root, &mine, "b").unwrap();
        fs::write(&mine, "came meanwhile").unwrap();
        assert!(backup(&root, &mine, "b").is_err());
        assert_eq!(fs::read_to_string(backup_dir(&root).join("b/mods/a.jar")).unwrap(), "the player's");
        assert_eq!(fs::read_to_string(&mine).unwrap(), "came meanwhile");
        let _ = fs::remove_dir_all(&root);
    }

    /// A settings file that cannot be read is not written over: options.txt with one byte that is not UTF-8 stays
    /// byte for byte (it used to become one empty line), and so does one without a list of packs.
    #[test]
    fn unreadable_settings_stay() {
        let root = crate::testkit::temp("unreadable");
        fs::create_dir_all(root.join("resourcepacks")).unwrap();
        let pack = root.join("resourcepacks/p.zip");
        for text in [&b"lastServer:caf\xe9\nresourcePacks:[\"vanilla\"]\nfov:0.5\n"[..], b"fov:0.5\r\nkey_jump:32"] {
            fs::write(root.join("options.txt"), text).unwrap();
            assert!(toggle(&root, Kind::Pack, &pack, true).is_err());
            assert_eq!(fs::read(root.join("options.txt")).unwrap(), text);
        }
        // Iris's settings are written whatever they hold, so only the refusal to read keeps this one.
        let iris = root.join("config/iris.properties");
        fs::create_dir_all(iris.parent().unwrap()).unwrap();
        fs::write(&iris, b"colorSpace=SRGB\nshaderPack=caf\xe9.zip\n").unwrap();
        assert!(toggle(&root, Kind::Shader, &root.join("shaderpacks/x.zip"), true).is_err());
        assert_eq!(fs::read(&iris).unwrap(), b"colorSpace=SRGB\nshaderPack=caf\xe9.zip\n");
        let _ = fs::remove_dir_all(&root);
    }

    /// Update a mod and a pack, then undo the batch, then undo the undo.
    /// The newest change is found by its folder's name, reading only its journal; an empty folder is no change.
    #[test]
    fn the_newest_change() {
        let root = crate::testkit::temp("changes-newest");
        assert!(newest(&root).is_none());
        let step = [Undo { dir: "mods".into(), old: Some("a.jar".into()), ..Default::default() }];
        write_journal(&root, "2026-11-01_10-00-00", &step);
        write_journal(&root, "2026-11-02_09-30-00", &step);
        fs::create_dir_all(backup_dir(&root).join("2026-11-03_08-00-00")).unwrap(); // left empty
        let b = newest(&root).unwrap();
        assert_eq!(b.path, backup_dir(&root).join("2026-11-02_09-30-00"));
        assert!(batch(&backup_dir(&root).join("2026-11-03_08-00-00")).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    /// A journal half written when Modivi was killed does not stand in the way of forgetting what is left.
    #[test]
    fn what_is_left_is_forgotten_past_a_half_written_journal() {
        let root = crate::testkit::temp("changes-forget");
        let left = serde_json::json!({"profile": "", "fixes": [1]});
        start_journal(&root, "a", Some(left)).unwrap();
        let batch = backup_dir(&root).join("a");
        fs::write(batch.join("journal.json.part"), "{").unwrap(); // Modivi was killed as it wrote
        assert!(left_over(&root).is_some());
        forget_left(&batch);
        assert!(left_over(&root).is_none(), "«Продолжить» was offered at every start");
    }

    /// An undo that fails halfway (a file of the game held by another program) keeps a journal of what it did: those
    /// files are not left in a backup no line tells of, its own undo puts them back, and the batch undone again does
    /// the rest.
    #[cfg(windows)]
    #[test]
    fn an_undo_cut_short_is_in_the_history() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("undo-short");
        fs::create_dir_all(root.join("mods")).unwrap();
        for f in ["a-1.jar", "b.jar"] {
            fs::write(root.join("mods").join(f), "old").unwrap();
        }
        // b.jar removed, then a-1.jar updated to a-2.jar: undone in the other order.
        let mut steps = vec![backup(&root, &root.join("mods/b.jar"), "b1").unwrap()];
        let mut up = backup(&root, &root.join("mods/a-1.jar"), "b1").unwrap();
        fs::write(root.join("mods/a-2.jar"), "new").unwrap();
        up.new = Some("a-2.jar".into());
        steps.push(up);
        write_journal(&root, "b1", &steps);
        fs::write(root.join("mods/b.jar"), "another").unwrap(); // took the name meanwhile, and is held
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(root.join("mods/b.jar")).unwrap();
        assert!(restore(&root, &backup_dir(&root).join("b1"), "b2").is_err());
        drop(held);
        assert_eq!(fs::read_to_string(root.join("mods/a-1.jar")).unwrap(), "old");
        let part = batch(&backup_dir(&root).join("b2")).expect("the part undone is in the history");
        assert_eq!(part.what, What::Undo);
        assert!(part.steps.iter().any(|s| s.old.as_deref() == Some("a-2.jar") && s.new.as_deref() == Some("a-1.jar")), "{:?}", part.steps);
        // The rest, now the file is free.
        restore(&root, &backup_dir(&root).join("b1"), "b3").unwrap();
        assert_eq!(fs::read_to_string(root.join("mods/b.jar")).unwrap(), "old");
        assert!(!backup_dir(&root).join("b1").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// A batch undone again after an undo cut short does only the rest. What came back the first time stays in the game:
    /// a settings file has the same name before and after, and was taken out again into the new undo's copy, so the
    /// game was left without it.
    #[cfg(windows)]
    #[test]
    fn an_undo_done_again_keeps_what_came_back() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("undo-again");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("mods/b.jar"), "old").unwrap();
        fs::write(root.join("config/x.json"), "old").unwrap();
        // b.jar removed, then x.json changed: undone in the other order, x.json first.
        let steps = vec![backup(&root, &root.join("mods/b.jar"), "b1").unwrap(), write(&root, &root.join("config/x.json"), "new", "b1").unwrap()];
        write_journal(&root, "b1", &steps);
        fs::write(root.join("mods/b.jar"), "another").unwrap(); // took the name meanwhile, and is held
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(root.join("mods/b.jar")).unwrap();
        assert!(restore(&root, &backup_dir(&root).join("b1"), "b2").is_err());
        drop(held);
        assert_eq!(fs::read_to_string(root.join("config/x.json")).unwrap(), "old", "came back the first time");
        // «Повторить»: the same batch again.
        restore(&root, &backup_dir(&root).join("b1"), "b3").unwrap();
        assert_eq!(fs::read_to_string(root.join("config/x.json")).unwrap(), "old", "the settings file stays in the game");
        assert_eq!(fs::read_to_string(root.join("mods/b.jar")).unwrap(), "old");
        assert!(!backup_dir(&root).join("b3/config/x.json").exists(), "taken out again into the new copy");
        let _ = fs::remove_dir_all(&root);
    }

    /// A mod on and its copy off under the same name («x.jar», «x.jar.disabled»: the same file came again): switching
    /// either used to put it over the other, which was gone for good. Now nothing is renamed, and the window says why.
    #[test]
    fn a_switch_does_not_write_over_a_copy() {
        let root = crate::testkit::temp("switch-taken");
        let (on, off) = (root.join("mods/x.jar"), root.join("mods/x.jar.disabled"));
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(&on, "new").unwrap();
        fs::write(&off, "old").unwrap();
        assert_eq!(toggle(&root, Kind::Mod, &on, false).err(), Some(t!("changes-taken", file = "x.jar.disabled")));
        assert_eq!(toggle(&root, Kind::Mod, &off, true).err(), Some(t!("changes-taken", file = "x.jar")));
        assert!(switch_off(&root, &on, "off").is_err());
        // Spelled in another case it is in the way only where the disk takes both for one name.
        let other = root.join("mods/X.jar.disabled");
        fs::rename(&off, &other).unwrap();
        let one = crate::testkit::one_case(&root);
        assert_eq!(toggle(&root, Kind::Mod, &on, false).is_err(), one);
        if !one {
            toggle(&root, Kind::Mod, &off, true).unwrap();
        }
        fs::rename(&other, &off).unwrap();
        assert_eq!((fs::read_to_string(&on).unwrap(), fs::read_to_string(&off).unwrap()), ("new".into(), "old".into()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn undo_and_redo() {
        let root = crate::testkit::temp("undo");
        for d in ["mods", "resourcepacks"] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        fs::write(root.join("mods/a-1.jar"), "old").unwrap();
        fs::write(root.join("resourcepacks/p-1.zip"), "old").unwrap();
        fs::write(root.join("options.txt"), "resourcePacks:[\"vanilla\",\"file/p-1.zip\"]\r\nfov:0.5\r\n").unwrap();

        // What an update does: old file to the backup, new one in, settings follow the name.
        let mut steps = Vec::new();
        for (dir, old, new) in [("mods", "a-1.jar", "a-2.jar"), ("resourcepacks", "p-1.zip", "p-2.zip")] {
            let mut s = backup(&root, &root.join(dir).join(old), "b1").unwrap();
            fs::write(root.join(dir).join(new), "new").unwrap();
            s.new = Some(new.into());
            rename_refs(&root, Kind::from_dir(dir).unwrap(), old, new);
            steps.push(s);
        }
        write_journal(&root, "b1", &steps);
        assert!(fs::read_to_string(root.join("options.txt")).unwrap().contains("file/p-2.zip"));

        let batch = &batches(&root)[0];
        let redo = restore(&root, &batch.path, "b2").unwrap();
        write_journal(&root, "b2", &redo);
        assert_eq!(fs::read_to_string(root.join("mods/a-1.jar")).unwrap(), "old");
        assert!(!root.join("mods/a-2.jar").exists() && root.join("modivi/backup/b2/mods/a-2.jar").exists());
        assert!(fs::read_to_string(root.join("options.txt")).unwrap().contains("file/p-1.zip"));
        assert!(!root.join("modivi/backup/b1").exists());

        restore(&root, &batches(&root)[0].path, "b3").unwrap();
        assert_eq!(fs::read_to_string(root.join("mods/a-2.jar")).unwrap(), "new");
        assert!(fs::read_to_string(root.join("options.txt")).unwrap().contains("file/p-2.zip"));

        // The game writes some letters of a name its own way; both of its lists follow the name.
        let options = root.join("options.txt");
        let was = fs::read_to_string(&options).unwrap();
        fs::write(&options, "resourcePacks:[\"file/Ben\\u0027s.zip\",\"vanilla\"]\r\nincompatibleResourcePacks:[\"file/Ben\\u0027s.zip\"]\r\n").unwrap();
        rename_refs(&root, Kind::Pack, "Ben's.zip", "Ben's 2.zip");
        assert_eq!(fs::read_to_string(&options).unwrap(), "resourcePacks:[\"file/Ben's 2.zip\",\"vanilla\"]\r\nincompatibleResourcePacks:[\"file/Ben's 2.zip\"]\r\n");
        fs::write(&options, was).unwrap();

        // Switching a pack off and on keeps the other settings and the Windows line endings.
        toggle(&root, Kind::Pack, &root.join("resourcepacks/p-2.zip"), false).unwrap();
        let opts = fs::read_to_string(root.join("options.txt")).unwrap();
        assert!(!opts.contains("p-2.zip") && opts.contains("fov:0.5\r\n"));
        toggle(&root, Kind::Mod, &root.join("mods/a-2.jar"), false).unwrap();
        assert!(root.join("mods/a-2.jar.disabled").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// A shader pack whose name is not in Latin letters is switched on and seen as on; a letter past U+FFFF is
    /// written as Java writes it, two `\u` of UTF-16.
    #[test]
    fn shader_with_other_letters() {
        let root = crate::testkit::temp("changes-shader");
        fs::create_dir_all(root.join("shaderpacks")).unwrap();
        let name = "Шейдер 🌙.zip";
        fs::write(root.join("shaderpacks").join(name), "x").unwrap();
        toggle(&root, Kind::Shader, &root.join("shaderpacks").join(name), true).unwrap();
        let text = fs::read_to_string(root.join("config/iris.properties")).unwrap();
        assert!(text.contains("shaderPack=\x5cu0428\x5cu0435\x5cu0439\x5cu0434\x5cu0435\x5cu0440 \x5cud83c\x5cudf19.zip"), "{text}");
        assert_eq!(crate::game::scan::active_shader(&root).as_deref(), Some(name));
        assert_eq!(iris_unescape("a\x5c:b\x5c\x5cc\x5cu00e9"), "a:b\x5ccé");
        let _ = fs::remove_dir_all(&root);
    }

    /// Settings written anew come back as they were with the undo, a new file goes, and the batch is gone whole.
    #[test]
    fn settings_written_and_undone() {
        let root = crate::testkit::temp("write");
        fs::create_dir_all(root.join("config/xaero")).unwrap();
        fs::write(root.join("config/xaero/map.toml"), "a = 1\r\n").unwrap();
        let steps = vec![
            write(&root, &root.join("config/xaero/map.toml"), "a = 2\r\n", "w1").unwrap(),
            write(&root, &root.join("shaderpacks/photon.zip.txt"), "BLOOM=false\n", "w1").unwrap(),
        ];
        write_journal(&root, "w1", &steps);
        assert_eq!(fs::read_to_string(root.join("config/xaero/map.toml")).unwrap(), "a = 2\r\n");
        assert!(root.join("shaderpacks/photon.zip.txt").exists() && !root.join("shaderpacks/.photon.zip.txt.part").exists());
        let redo = restore(&root, &batches(&root)[0].path, "w2").unwrap();
        write_journal(&root, "w2", &redo);
        assert_eq!(fs::read_to_string(root.join("config/xaero/map.toml")).unwrap(), "a = 1\r\n");
        assert!(!root.join("shaderpacks/photon.zip.txt").exists());
        assert!(!root.join("modivi/backup/w1").exists(), "no empty folders left of the batch");
        restore(&root, &batches(&root)[0].path, "w3").unwrap();
        assert_eq!(fs::read_to_string(root.join("config/xaero/map.toml")).unwrap(), "a = 2\r\n");
        assert_eq!(fs::read_to_string(root.join("shaderpacks/photon.zip.txt")).unwrap(), "BLOOM=false\n");
        let _ = fs::remove_dir_all(&root);
    }

    /// What a batch did, told from its steps alone (old journals have nothing else): a world trimmed, files of one
    /// kind treated alike, settings, the launcher, or several parts at once.
    #[test]
    fn what_a_batch_did() {
        let step = |dir: &str, old: Option<&str>, new: Option<&str>| Undo { dir: dir.into(), old: old.map(String::from), new: new.map(String::from), ..Default::default() };
        let region = |dir: &str, f: &str, cut: bool| step(dir, Some(f), cut.then_some(f));
        let trim = [region("saves/Дом/region", "r.0.0.mca", false), region("saves/Дом/region", "r.1.0.mca", true), region("saves/Дом/DIM-1/entities", "r.0.0.mca", true), region("saves/Дом/region", "c.0.0.mcc", false)];
        assert_eq!(gist(&trim), Gist::Trim { world: "Дом".into() });
        // Two worlds, or a region beside the world's other files: not a trim.
        assert!(matches!(gist(&[region("saves/Дом/region", "r.0.0.mca", false), region("saves/Сад/region", "r.0.0.mca", false)]), Gist::Mixed { n: 2, .. }));
        assert!(matches!(gist(&[region("saves/Дом/region", "r.0.0.mca", false), step("saves/Дом", Some("level.dat"), Some("level.dat"))]), Gist::Mixed { .. }));

        let up = [step("mods", Some("a-1.jar"), Some("a-2.jar")), step("mods", Some("b-1.jar"), Some("b-2.jar"))];
        assert_eq!(gist(&up), Gist::Files { kind: Kind::Mod, act: Act::Updated, n: 2, one: None });
        assert_eq!(gist(&up[..1]), Gist::Files { kind: Kind::Mod, act: Act::Updated, n: 1, one: Some("a-2.jar".into()) });
        assert_eq!(gist(&[step("mods", Some("a.jar"), None)]), Gist::Files { kind: Kind::Mod, act: Act::Removed, n: 1, one: Some("a.jar".into()) });
        let off = Undo { renamed: true, ..step("mods", Some("a.jar"), Some("a.jar.disabled")) };
        let on = Undo { renamed: true, ..step("mods", Some("b.jar.disabled"), Some("b.jar")) };
        assert_eq!(gist(std::slice::from_ref(&off)), Gist::Files { kind: Kind::Mod, act: Act::Off, n: 1, one: Some("a.jar".into()) });
        assert_eq!(gist(std::slice::from_ref(&on)), Gist::Files { kind: Kind::Mod, act: Act::On, n: 1, one: Some("b.jar".into()) });
        assert_eq!(gist(&[off, on, up[0].clone()]), Gist::Files { kind: Kind::Mod, act: Act::Changed, n: 3, one: None });
        assert_eq!(gist(&[step("resourcepacks", None, Some("p.zip"))]), Gist::Files { kind: Kind::Pack, act: Act::Added, n: 1, one: Some("p.zip".into()) });
        assert_eq!(gist(&[step("shaderpacks", None, Some("s.zip"))]), Gist::Files { kind: Kind::Shader, act: Act::Added, n: 1, one: Some("s.zip".into()) });
        assert!(matches!(gist(&[step("saves/Дом/datapacks", Some("d.zip"), None)]), Gist::Files { kind: Kind::Datapack, act: Act::Removed, .. }));

        // Prism's records in a folder of packs are no pack.
        assert_eq!(gist(&[step("resourcepacks", Some(".index"), None)]), Gist::Mixed { n: 1, parts: vec![Part::Other] });
        assert!(matches!(gist(&[step("saves/Дом/datapacks", Some(".old.zip"), None)]), Gist::Files { kind: Kind::Datapack, .. }));

        // A shader pack's settings lie beside it, a mod's in config: both are settings.
        assert_eq!(gist(&[step("shaderpacks", Some("s.zip.txt"), Some("s.zip.txt")), step("config/xaero", None, Some("map.toml"))]), Gist::Settings(2));
        assert_eq!(gist(&[step("", Some("options.txt"), Some("options.txt"))]), Gist::Options);
        assert_eq!(gist(&[step("", Some("launcher_profiles.json"), Some("launcher_profiles.json")), step("versions/fabric-loader-0.20-26.3", None, Some("fabric-loader-0.20-26.3.json"))]), Gist::Launcher);
        assert_eq!(gist(&[step("saves", None, Some("Остров"))]), Gist::World { name: "Остров".into(), act: Act::Added });
        assert_eq!(gist(&[up[0].clone(), step("config", Some("a.json"), Some("a.json")), step("resourcepacks", Some("p.zip"), None)]), Gist::Mixed { n: 3, parts: vec![Part::Mods, Part::Packs, Part::Settings] });
    }

    /// An undo says so in its journal, as nothing else in it does; a plain change writes the journal as before (no
    /// "what"), and a word it does not know reads as a plain change.
    #[test]
    fn an_undo_is_marked() {
        let root = crate::testkit::temp("changes-what");
        let step = [Undo { dir: "mods".into(), old: Some("a.jar".into()), ..Default::default() }];
        write_journal(&root, "c", &step);
        write_journal_as(&root, "u", What::Undo, &step).unwrap();
        let read = |s: &str| batch(&backup_dir(&root).join(s)).unwrap().what;
        assert_eq!((read("c"), read("u")), (What::Change, What::Undo));
        assert!(!fs::read_to_string(backup_dir(&root).join("c/journal.json")).unwrap().contains("what"));
        fs::write(backup_dir(&root).join("c/journal.json"), r#"{"time": 1, "what": "import", "steps": [{"dir": "mods", "old": "a.jar"}]}"#).unwrap();
        let b = batch(&backup_dir(&root).join("c")).unwrap();
        assert_eq!((b.what, b.time, b.steps.len()), (What::Change, 1, 1));
        let _ = fs::remove_dir_all(&root);
    }

    /// The same mod kept by three batches (installed and undone again and again; the first an older backup without a
    /// journal) lies on the disk once, as three names of one file. A jar only of the same size, settings and a shader
    /// pack's settings stay apart. An undo brings the mod back as a file of its own and leaves the others whole;
    /// deleting a batch frees only what no other batch holds; the counts take each file once.
    #[test]
    fn the_same_copy_kept_once() {
        use crate::os::file_id;
        let root = crate::testkit::temp("changes-share");
        let id = |p: &Path| file_id(p).unwrap();
        let jar: Vec<u8> = (0..200_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let mut near = jar.clone();
        near[150_000] ^= 1; // the same size, one byte off
        let stamps = ["2026-11-19_19-30-00", "2026-11-19_19-40-58", "2026-11-19_19-45-33"];
        for (k, stamp) in stamps.iter().enumerate() {
            let mut files: Vec<(&str, &[u8])> = vec![("mods/e4mc.jar", &jar[..])];
            if k > 0 {
                files.extend([("config/e4mc.json", &b"{}"[..]), ("shaderpacks/s.zip.txt", &b"BLOOM=false"[..])]);
            }
            if k == 1 {
                files.push(("mods/near.jar", &near[..]));
            }
            let mut steps = Vec::new();
            for (f, bytes) in files {
                fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
                fs::write(root.join(f), bytes).unwrap();
                steps.push(backup(&root, &root.join(f), stamp).unwrap());
            }
            if k > 0 {
                write_journal_as(&root, stamp, What::Undo, &steps).unwrap();
            }
        }
        let b: Vec<PathBuf> = stamps.iter().map(|s| backup_dir(&root).join(s)).collect();
        share(&root);
        share(&root); // again: nothing more to do
        let one = id(&b[0].join("mods/e4mc.jar"));
        assert_eq!(one.links, 3);
        assert!(b.iter().all(|d| id(&d.join("mods/e4mc.jar")).id == one.id));
        assert_eq!(fs::read(b[2].join("mods/e4mc.jar")).unwrap(), jar);
        assert_ne!(id(&b[1].join("mods/near.jar")).id, one.id, "only alike in size");
        for f in ["config/e4mc.json", "shaderpacks/s.zip.txt"] {
            assert_ne!(id(&b[1].join(f)).id, id(&b[2].join(f)).id, "{f} is written in place: never shared");
        }
        assert!(fs::read_dir(b[2].join("mods")).unwrap().count() == 1, "no name left beside it");

        // A batch's own small files: its settings, and its journal.
        let small = |k: usize| 2 + 11 + fs::metadata(b[k].join("journal.json")).unwrap().len();
        let room = Room::of(&b);
        assert_eq!(room.total(), 2 * 200_000 + small(1) + small(2));
        assert_eq!((room.size(2), room.freed(|k| k == 2), room.with(2)), (200_000 + small(2), small(2), Some(0)));
        assert_eq!(room.freed(|_| true), room.total());
        let freed = 200_000 + small(1); // what deleting the middle one will free: the near jar and its own

        // The newest undo undone: the mod comes back as a file of its own; the older batches keep theirs.
        restore(&root, &b[2], "2026-11-20_10-00-00").unwrap();
        let game = root.join("mods/e4mc.jar");
        assert_eq!((fs::read(&game).unwrap(), id(&game).links), (jar.clone(), 1));
        assert_eq!(id(&b[0].join("mods/e4mc.jar")).links, 2);
        assert!(!b[2].exists(), "the batch is used up, no name left in it");

        // Deleting one of the two left frees what only it holds; the other keeps the mod whole.
        crate::i18n::set("ru");
        let line = crate::game::space::clean(&root, &crate::apply::Clean::Batch(b[1].clone())).unwrap();
        assert_eq!(crate::game::space::freed(line), t!("space-freed", size = crate::ui::size_text(freed)));
        assert_eq!((fs::read(b[0].join("mods/e4mc.jar")).unwrap(), id(&b[0].join("mods/e4mc.jar")).links), (jar, 1));
        let _ = fs::remove_dir_all(&root);
    }

    /// A mod switched off in a batch (a game switch) comes back on with the batch's undo, and off again with the redo.
    #[test]
    fn switched_off_in_a_batch() {
        let root = crate::testkit::temp("off");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/a.jar"), "a").unwrap();
        fs::write(root.join("mods/b-1.jar"), "old").unwrap();
        let off = switch_off(&root, &root.join("mods/a.jar"), "s1").unwrap();
        assert!(!root.join("mods/a.jar").exists() && root.join("mods/a.jar.disabled").exists());
        let mut up = backup(&root, &root.join("mods/b-1.jar"), "s1").unwrap();
        fs::write(root.join("mods/b-2.jar"), "new").unwrap();
        up.new = Some("b-2.jar".into());
        write_journal(&root, "s1", &[off, up]);
        // The journal keeps the old format for ordinary steps: `renamed` is written only where it is true.
        let journal = fs::read_to_string(root.join("modivi/backup/s1/journal.json")).unwrap();
        assert_eq!(journal.matches("renamed").count(), 1, "{journal}");

        let redo = restore(&root, &batches(&root)[0].path, "s2").unwrap();
        write_journal(&root, "s2", &redo);
        assert!(root.join("mods/a.jar").exists() && !root.join("mods/a.jar.disabled").exists());
        assert_eq!(fs::read_to_string(root.join("mods/b-1.jar")).unwrap(), "old");
        assert!(!root.join("mods/b-2.jar").exists());

        restore(&root, &batches(&root)[0].path, "s3").unwrap();
        assert!(root.join("mods/a.jar.disabled").exists() && root.join("mods/b-2.jar").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
