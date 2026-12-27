//! Prism Launcher's records of the files it put in: for each mod, resource pack, shader pack and data pack a
//! `<name>.pw.toml` that says which file it is, where it came from and which version (packwiz's format and Prism's own
//! `x-prismlauncher-…` keys). Prism finds a file's record by the file name in it. A record whose file is gone is thrown
//! away when the list is next opened, and the mod is then one Prism knows nothing about: no version, no updates. So a
//! change Modivi makes to the file goes into its record too, with the same step of the journal (`Undo::record`), and
//! «Вернуть» brings both back. Prism's other files are only read (`others`).
//!
//! The order of a change (`apply`, `changes`): a record names a file that is there at every moment. Prism may be open
//! and look in between, and the computer may go off.

use crate::apply::Fix;
use crate::game::changes::{self, Undo};
use crate::game::intact;
use crate::game::model::{Project, Remote};
use crate::game::scan::plain_name;
use crate::net::modrinth;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// How the name of a record ends.
const END: &str = ".pw.toml";

/// Where a batch keeps the records it changed, as they were: `<batch>/@prism/<folder>/<record>`.
pub const KEPT: &str = "@prism";

/// The loaders Prism knows by name, in its order.
const LOADERS: [&str; 11] = ["neoforge", "forge", "cauldron", "liteloader", "fabric", "quilt", "babric", "bta-babric", "legacy-fabric", "ornithe", "rift"];

/// Where the records of the files in folder `dir` of game `root` are (`dir` as in `Undo`: "mods",
/// "saves/World/datapacks"). None: not a game of Prism's, or a folder it keeps no records of.
pub fn index(root: &Path, dir: &str) -> Option<PathBuf> {
    root.parent().filter(|instance| instance.join("mmc-pack.json").is_file())?;
    let (here, own) = (root.join(dir), root.join(dir).join(".index"));
    match dir.split('/').collect::<Vec<_>>()[..] {
        ["mods" | "resourcepacks"] | ["saves", _, "datapacks"] => Some(own),
        // Those of shader packs lie beside the packs; an older Prism has them in «.index» too, and a new one moves them.
        ["shaderpacks"] => Some(if own.is_dir() { own } else { here }),
        _ => None,
    }
}

/// Whether Prism keeps records at all: its setting «Disable using metadata for mods» turns them off. Another launcher
/// with the same instances (MultiMC) has none: there is neither Prism's settings file nor a folder of records.
fn keeps(root: &Path) -> bool {
    let cfg = root.parent().and_then(super::others::prism_of).and_then(|home| fs::read_to_string(home.join("prismlauncher.cfg")).ok());
    cfg.map_or_else(|| root.join("mods/.index").is_dir(), |cfg| super::others::ini(&cfg, "ModMetadataDisabled").as_deref() != Some("true"))
}

/// A file's name as records have it: a mod switched off («x.jar.disabled») is still «x.jar» there.
fn base(file: &str) -> &str {
    file.strip_suffix(".disabled").unwrap_or(file)
}

/// Whether the file a record names is in folder `dir`, on or off.
fn here(dir: &Path, file: &str) -> bool {
    dir.join(file).exists() || dir.join(format!("{file}.disabled")).exists()
}

struct Record {
    path: PathBuf,
    bytes: Vec<u8>,
    table: Table,
}

impl Record {
    fn new(path: PathBuf, bytes: Vec<u8>) -> Option<Record> {
        let table = std::str::from_utf8(&bytes).ok()?.parse().ok()?;
        Some(Record { path, bytes, table })
    }

    /// The file it is about; a name that is a path is no name.
    fn file(&self) -> Option<&str> {
        self.table.get("filename")?.as_str().map(base).filter(|f| plain_name(f))
    }

    /// The Modrinth project it is about. Prism looks for CurseForge's first.
    fn project(&self) -> Option<&str> {
        let update = self.table.get("update")?;
        update.get("modrinth").filter(|_| update.get("curseforge").is_none())?.get("mod-id")?.as_str()
    }

    /// The same record for `file`, another version from Modrinth: what that changes, and the rest as it is (the name,
    /// Prism's own pin, keys Modivi does not know). None: it is made in a way Modivi does not know.
    fn turned(&self, file: &str, from: &Source) -> Option<String> {
        let mut t = self.table.clone();
        if self.project().is_some_and(|p| p != from.new.project) && let Some(p) = &from.about {
            named(&mut t, p); // another project in the mod's place (a fork)
        }
        filled(t, file, &from.new)
    }
}

/// Whether the file at `path` is the record of a file that is in folder `dir`.
pub fn speaks(path: &Path, dir: &Path) -> bool {
    let record = fs::read(path).ok().and_then(|bytes| Record::new(path.to_path_buf(), bytes));
    record.as_ref().and_then(Record::file).is_some_and(|f| here(dir, f))
}

/// The records of a folder, by name. What is not one (broken, not text) is passed over, as Prism does.
fn read(index: &Path) -> Vec<Record> {
    let mut paths: Vec<PathBuf> = fs::read_dir(index).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| changes::name(p).ends_with(END)).collect();
    paths.sort();
    paths.into_iter().filter_map(|p| fs::read(&p).ok().and_then(|bytes| Record::new(p, bytes))).collect()
}

/// The record that names `file` of folder `dir`; of two, the later one, as Prism has it. Else one that spells the name in
/// another case, where the disk takes both for one file: Prism goes by the letters and would throw it away, but it is
/// the mod's.
fn naming<'a>(records: &'a [Record], dir: &Path, file: &str) -> Option<&'a Record> {
    let file = base(file);
    let same = |f: &str| f.to_lowercase() == file.to_lowercase() && ["", ".disabled"].iter().any(|off| changes::same_file(&dir.join(format!("{f}{off}")), &dir.join(format!("{file}{off}"))));
    records.iter().rev().find(|r| r.file() == Some(file)).or_else(|| records.iter().rev().find(|r| r.file().is_some_and(same)))
}

/// The record of the mod whose file `was` gives way to `file`: the one that names it, else one of its project that lost
/// its file (the mod was changed past it: by hand, or by a Modivi that did not know of records).
fn of<'a>(records: &'a [Record], dir: &Path, was: &str, file: &str, project: Option<&str>) -> Option<&'a Record> {
    let lost = |r: &&Record| r.project() == project && r.file().is_some_and(|f| f == base(file) || !here(dir, f));
    naming(records, dir, was).or_else(|| records.iter().rev().find(|r| project.is_some() && lost(r)))
}

/// Where a file comes from: its version on Modrinth, and the project where its name is wanted (`lacks`).
pub struct Source {
    pub new: Remote,
    pub about: Option<Project>,
}

/// Whether the project's name is wanted for the file that comes in as `path`: there is no record to turn, or it is
/// another project's.
fn lacks(root: &Path, dir: &str, path: &Path, project: &str) -> bool {
    index(root, dir).is_some_and(|index| {
        let (records, file) = (read(&index), changes::name(path));
        of(&records, &root.join(dir), &file, &file, Some(project)).is_none_or(|r| r.project().is_some_and(|p| p != project))
    })
}

/// Whether what `r` says of itself can go into a record: it is Modrinth's, and its address is of the project it names.
/// A friend's list may say anything.
fn sound(r: &Remote) -> bool {
    let id = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric());
    let parts: Vec<&str> = r.url.split('/').collect(); // https://cdn.modrinth.com/data/<project>/versions/<version>/<file>
    let version = parts.get(6).is_some_and(|v| *v == r.version_id || v.len() != 8 || !id(v)); // the oldest have its number there
    modrinth::on_cdn(&r.url) && id(&r.project) && id(&r.version_id) && parts.get(4) == Some(&r.project.as_str()) && version
}

/// What the records of a batch take from Modrinth, asked once for all its files; an answer that did not come is not
/// asked for again.
#[derive(Default)]
pub struct Asked {
    ids: Vec<String>,  // the projects of the batch
    sums: Vec<String>, // the files of the batch known by their SHA-1 alone (a friend's)
    projects: HashMap<String, Option<Project>>,
    files: HashMap<String, Option<Remote>>,
}

impl Asked {
    /// What the batch `fixes` will want: all of it goes into the first question.
    pub fn expect(&mut self, fixes: &[Fix]) {
        for f in fixes {
            match f {
                Fix::Update { new, .. } | Fix::Get { new, .. } if sound(new) => self.ids.push(new.project.clone()),
                Fix::Update { new, .. } | Fix::Get { new, .. } => self.sums.push(new.sha1.clone()),
                Fix::Install { project, .. } => self.ids.push(project.clone()),
                Fix::Extract { entry, .. } => self.sums.extend(entry.split_once('/').map(|(sum, _)| sum.to_string()).filter(|s| s.len() == 40)),
                _ => {}
            }
        }
    }

    fn project(&mut self, id: &str) -> Option<Project> {
        if !self.projects.contains_key(id) {
            let mut ids = std::mem::take(&mut self.ids);
            ids.push(id.to_string());
            ids.sort();
            ids.dedup();
            let mut found = modrinth::projects(&ids.iter().map(String::as_str).collect::<Vec<_>>());
            self.projects.extend(ids.into_iter().map(|id| (id.clone(), found.remove(&id))));
            self.projects.extend(found.into_iter().map(|(id, p)| (id, Some(p)))); // asked for by their short names
        }
        self.projects.get(id).cloned().flatten()
    }

    fn file(&mut self, sum: &str) -> Option<Remote> {
        if !self.files.contains_key(sum) {
            let mut sums = std::mem::take(&mut self.sums);
            sums.push(sum.to_string());
            let mut found = modrinth::identify(&sums.iter().map(String::as_str).collect::<Vec<_>>()).unwrap_or_default();
            self.files.extend(sums.into_iter().map(|s| (s.clone(), found.remove(&s).map(|f| f.remote))));
        }
        self.files.get(sum).cloned().flatten()
    }

    /// Where the file that comes in as `path` (or in place of it) is from. `new` is what is known of it, at least its
    /// SHA-1. None: Modrinth does not know it or does not answer, or it is no game of Prism's. Asked before anything
    /// moves.
    pub fn source(&mut self, root: &Path, path: &Path, new: &Remote) -> Option<Source> {
        let dir = changes::rel_dir(root, path);
        index(root, &dir)?;
        let known = sound(new).then(|| new.clone());
        let new = match known {
            Some(r) if !r.games.is_empty() => r,
            // Said by a friend, or kept from before records were: Modrinth is asked about the file itself.
            known => self.file(&new.sha1.to_ascii_lowercase()).filter(|f| known.as_ref().is_none_or(|k| k.version_id == f.version_id)).or(known)?,
        };
        let about = lacks(root, &dir, path, &new.project).then(|| self.project(&new.project)).flatten();
        Some(Source { new, about })
    }
}

/// What a change of a file does to its record.
pub struct Change {
    path: PathBuf,
    before: Option<Vec<u8>>, // None: there was none
    after: Option<Vec<u8>>,  // None: it goes with its file
    kept: Option<PathBuf>,   // the copy in the batch
}

impl Change {
    fn new(path: PathBuf, before: Option<Vec<u8>>, after: Option<Vec<u8>>) -> Change {
        Change { path, before, after, kept: None }
    }

    pub fn name(&self) -> String {
        changes::name(&self.path)
    }

    /// Made: the step of the journal that undoes the file's change undoes this one too.
    pub fn into_step(self, step: &mut Undo) {
        (step.record, step.says) = (Some(self.name()), self.after);
    }

    /// Whether the record stays: it is written while the file it named is still there; one that goes, goes after it.
    pub fn stays(&self) -> bool {
        self.after.is_some()
    }

    /// Keeps the record as it was in batch `stamp`; the first copy, when the batch changes it twice.
    pub fn keep(&mut self, root: &Path, dir: &str, stamp: &str) -> Result<(), String> {
        let Some(bytes) = &self.before else { return Ok(()) };
        let to = changes::backup_dir(root).join(stamp).join(KEPT).join(dir).join(self.name());
        if !to.exists() {
            fs::create_dir_all(to.parent().unwrap_or(&to)).and_then(|()| intact::write(&to, bytes)).map_err(|e| changes::busy(&self.name(), &e))?;
            self.kept = Some(to);
        }
        Ok(())
    }

    /// Makes the change. False: the record cannot be written, and stays as it was; the mod matters more.
    pub fn put(&self) -> bool {
        self.set(&self.after)
    }

    /// The record as it was before: the file's own change did not go.
    pub fn put_back(&self) {
        self.set(&self.before);
        if let Some(copy) = &self.kept {
            let _ = fs::remove_file(copy);
        }
    }

    fn set(&self, to: &Option<Vec<u8>>) -> bool {
        // Prism, open, may be reading it at this very moment: Windows does not let a file go meanwhile.
        for _ in 0..25 {
            let done = match to {
                Some(bytes) => fs::create_dir_all(self.path.parent().unwrap_or(&self.path)).and_then(|()| intact::write(&self.path, bytes)),
                None => fs::remove_file(&self.path),
            };
            match done {
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied || cfg!(windows) && e.raw_os_error() == Some(32) => std::thread::sleep(std::time::Duration::from_millis(20)),
                Err(e) => return to.is_none() && e.kind() == std::io::ErrorKind::NotFound,
                Ok(()) => return true,
            }
        }
        false
    }
}

/// What happens to the record as `file` comes into folder `dir`: in place of `old`, or new. `from`: where it is from;
/// None (a file Modrinth does not know): it gets no record, and one that named the file before it must not speak for it.
pub fn change(root: &Path, dir: &str, old: Option<&str>, file: &str, from: Option<&Source>, stamp: &str) -> Option<Change> {
    let index = index(root, dir)?;
    let (records, was) = (read(&index), old.unwrap_or(file));
    let Some(from) = from else {
        return naming(&records, &root.join(dir), was).map(|r| Change::new(r.path.clone(), Some(r.bytes.clone()), None));
    };
    if let Some(r) = of(&records, &root.join(dir), was, file, Some(&from.new.project)) {
        let after = r.turned(base(file), from)?;
        // Turned already, by a change cut off before `old` went: what it was before is in that batch.
        let first = if r.file() == Some(base(was)) { None } else { cut_off(root, dir, was, stamp) };
        return Some(Change::new(r.path.clone(), Some(first.unwrap_or_else(|| r.bytes.clone())), Some(after.into_bytes())));
    }
    // A new one, as Prism itself makes for a file it puts in from Modrinth.
    let about = from.about.as_ref().filter(|p| !p.title.is_empty() && plain_name(&p.slug) && keeps(root))?;
    let path = index.join(format!("{}{END}", about.slug));
    if path.exists() {
        return None; // another copy of the mod has it, or it is broken: not this file's to change
    }
    let mut t = Table::new();
    named(&mut t, about);
    t.insert("x-prismlauncher-lock-update".into(), false.into());
    Some(Change::new(path, None, Some(filled(t, base(file), &from.new)?.into_bytes())))
}

/// The name of the record of mod `file` of game `root`, to be copied with it into a new game.
pub fn record_of(root: &Path, file: &str) -> Option<String> {
    let index = index(root, "mods")?;
    naming(&read(&index), &root.join("mods"), file).map(|r| changes::name(&r.path))
}

/// The record of a file that goes away. None: it has none, or its twin («x.jar» and «x.jar.disabled») stays with it.
pub fn gone(root: &Path, path: &Path) -> Option<Change> {
    let (dir, file) = (changes::rel_dir(root, path), changes::name(path));
    let index = index(root, &dir)?;
    let twin = if base(&file) == file { format!("{file}.disabled") } else { base(&file).to_string() };
    let stays = changes::on_disk(&path.with_file_name(twin)).map(|t| changes::name(&t));
    let records = read(&index);
    let r = naming(&records, &root.join(&dir), &file).filter(|r| stays.is_none() || r.file() != stays.as_deref().map(base))?;
    Some(Change::new(r.path.clone(), Some(r.bytes.clone()), None))
}

/// The record of `old` as a change cut off halfway kept it (the computer went off between the two files): the last
/// batch before `stamp` has it, though `old` is in the game still and no step of that batch took it.
pub fn cut_off(root: &Path, dir: &str, old: &str, stamp: &str) -> Option<Vec<u8>> {
    let batch = changes::batch_dirs(root).into_iter().rev().find(|b| changes::name(b) != stamp)?;
    let kept = naming(&read(&batch.join(KEPT).join(dir)), &root.join(dir), old)?.bytes.clone();
    let took = changes::batch(&batch).is_some_and(|b| b.steps.iter().any(|s| s.dir == dir && s.old.as_deref() == Some(old)));
    (!took).then_some(kept)
}

/// The record's part in undoing step `s` of `batch`: as it was before the step, or gone if it came with the file. None:
/// there is nothing to do, or Prism has the record on another file by now, and it is right there.
pub fn undo(root: &Path, batch: &Path, s: &Undo) -> Option<Change> {
    let index = index(root, &s.dir)?;
    let (dir, records) = (root.join(&s.dir), read(&index));
    let kept = s.record.as_deref().filter(|r| plain_name(r) && r.ends_with(END));
    let now = s.new.as_deref().and_then(|n| naming(&records, &dir, n));
    let path = match (now, kept) {
        (Some(r), _) => r.path.clone(),
        (None, Some(r)) => index.join(r),
        _ => return None,
    };
    // The step did nothing to it (it could not be written, or that Modivi did not know of records), and it names the
    // file that comes back.
    if kept.is_none() && s.old.is_some() && now.and_then(Record::file) == s.old.as_deref().map(base) {
        return None;
    }
    let other = |f: &str| here(&dir, f) && s.old.as_deref().map(base) != Some(f);
    if now.is_none() && records.iter().find(|r| r.path == path).and_then(Record::file).is_some_and(other) {
        return None;
    }
    let before = fs::read(&path).ok();
    let after = kept.and_then(|r| fs::read(batch.join(KEPT).join(&s.dir).join(r)).ok());
    (before != after).then(|| Change::new(path, before, after))
}

/// Whether Prism Launcher is open, as far as one can tell.
fn open() -> bool {
    #[cfg(windows)]
    return crate::os::program_running(&["prismlauncher.exe"]) != Some(false);
    #[cfg(not(windows))]
    true
}

/// After a batch: Prism, open meanwhile, has the records and shows what they say. It reads all the records first and
/// lists the files then. Its page opened just between the two can miss a file a record named a moment ago, and Prism
/// throws the record away, turned already: it is put back. And a file seen before its record is looked at again only
/// once the file's time is another: the mod would stay without its source there until Prism starts anew.
pub fn show(root: &Path, steps: &[Undo]) {
    let theirs = |s: &&Undo| s.record.is_some() && s.new.is_some() && s.base.is_none();
    if steps.iter().any(|s| theirs(&s)) && open() {
        std::thread::sleep(std::time::Duration::from_millis(500)); // it has read the folder by then
        tell(root, steps.iter().filter(theirs));
    }
}

/// The files of `steps` get a new time. Their records are written anew: over themselves, which makes Prism look at the
/// folder (it does not hear of a new time alone), or where one is missing.
fn tell<'a>(root: &Path, steps: impl Iterator<Item = &'a Undo>) {
    let mut last = HashMap::new();
    for s in steps {
        let file = fs::File::options().write(true).open(root.join(&s.dir).join(s.new.as_deref().unwrap_or_default()));
        if file.is_ok_and(|f| f.set_modified(std::time::SystemTime::now()).is_ok()) {
            last.insert((&s.dir, s.record.as_deref().unwrap_or_default()), &s.says);
        }
    }
    for ((dir, name), says) in last {
        let Some(record) = index(root, dir).map(|i| i.join(name)) else { continue };
        if let Some(bytes) = fs::read(&record).ok().or_else(|| says.clone()) {
            let _ = intact::write(&record, &bytes);
        }
    }
}

// ---------- what is in a record ----------

/// The project's name, and where it runs: "client", "server", "both", or nothing, as Prism tells it from Modrinth.
fn named(t: &mut Table, p: &Project) {
    let runs = |side: &str| matches!(side, "required" | "optional");
    let side = match (runs(&p.client), runs(&p.server)) {
        (true, true) => "both",
        (true, false) => "client",
        (false, true) => "server",
        _ => "",
    };
    t.insert("name".into(), p.title.as_str().into());
    t.insert("side".into(), side.into());
}

/// The record `t` for `file`, version `r` from Modrinth. None: `t` has something else where the tables are to be.
fn filled(mut t: Table, file: &str, r: &Remote) -> Option<String> {
    let mut games: Vec<&str> = r.games.iter().map(String::as_str).collect();
    games.sort_by(|a, b| crate::game::version::cmp_ver(a, b).then(a.cmp(b)));
    games.dedup();
    let loaders: Vec<&str> = LOADERS.into_iter().filter(|l| r.loaders.iter().any(|x| x == l)).collect();
    let needs = [("REQUIRED", &r.required), ("OPTIONAL", &r.optional), ("EMBEDDED", &r.embedded), ("INCOMPATIBLE", &r.incompatible)];
    let needs = needs.into_iter().flat_map(|(how, ids)| ids.iter().map(move |id| Value::Table(Table::from_iter([("addonId".into(), id.as_str().into()), ("type".into(), how.into())]))));
    let (format, hash) = if r.sha512.is_empty() { ("sha1", &r.sha1) } else { ("sha512", &r.sha512) };
    t.insert("filename".into(), file.into());
    t.insert("x-prismlauncher-loaders".into(), loaders.into());
    t.insert("x-prismlauncher-mc-versions".into(), games.into());
    t.insert("x-prismlauncher-release-type".into(), r.channel.as_str().into());
    t.insert("x-prismlauncher-version-number".into(), r.version.as_str().into());
    t.insert("x-prismlauncher-dependencies".into(), needs.collect::<Vec<_>>().into());
    let download = t.entry("download").or_insert_with(|| Table::new().into()).as_table_mut()?;
    for (key, value) in [("mode", "url"), ("url", &r.url), ("hash-format", format), ("hash", hash)] {
        download.insert(key.into(), value.into());
    }
    let update = t.entry("update").or_insert_with(|| Table::new().into()).as_table_mut()?;
    update.remove("curseforge");
    let ids = update.entry("modrinth").or_insert_with(|| Table::new().into()).as_table_mut()?;
    ids.insert("mod-id".into(), r.project.as_str().into());
    ids.insert("version".into(), r.version_id.as_str().into());
    text(&t)
}

/// A record as text, written as Prism writes it (its library's style): one it wrote keeps every line that did not
/// change. None: it does not read back the same.
fn text(t: &Table) -> Option<String> {
    let mut out = String::new();
    table(&mut out, "", t);
    (out.parse::<Table>().ok().as_ref() == Some(t)).then_some(out)
}

/// The values of table `t` (at `path`), then the tables in it, then the lists of tables.
fn table(out: &mut String, path: &str, t: &Table) {
    fn tables(v: &Value) -> Option<Vec<&Table>> {
        v.as_array().filter(|a| !a.is_empty())?.iter().map(Value::as_table).collect()
    }
    let head = |out: &mut String, open: &str, at: &str, close: &str| out.push_str(&format!("{}{open}{at}{close}", if out.is_empty() { "" } else { "\n\n" }));
    let at = |k: &str| if path.is_empty() { key(k) } else { format!("{path}.{}", key(k)) };
    for (k, v) in t.iter().filter(|(_, v)| !v.is_table() && tables(v).is_none()) {
        out.push_str(&format!("{}{} = {}", if out.is_empty() { "" } else { "\n" }, key(k), value(v)));
    }
    for (k, inner) in t.iter().filter_map(|(k, v)| Some((k, v.as_table()?))) {
        if inner.is_empty() || inner.values().any(|v| !v.is_table() && tables(v).is_none()) {
            head(out, "[", &at(k), "]");
        }
        table(out, &at(k), inner);
    }
    for (k, list) in t.iter().filter_map(|(k, v)| Some((k, tables(v)?))) {
        for inner in list {
            head(out, "[[", &at(k), "]]");
            table(out, &at(k), inner);
        }
    }
}

fn key(k: &str) -> String {
    let bare = !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if bare { k.to_string() } else { string(k) }
}

fn value(v: &Value) -> String {
    match v {
        Value::String(s) => string(s),
        Value::Integer(n) => n.to_string(),
        Value::Float(f) => format!("{f:?}"),
        Value::Boolean(b) => b.to_string(),
        Value::Datetime(d) => d.to_string(),
        Value::Array(a) if a.is_empty() => "[]".into(),
        Value::Array(a) => {
            let parts: Vec<String> = a.iter().map(value).collect();
            let long = parts.iter().map(|p| p.len() + 2).sum::<usize>() + 3 >= 120; // a line each, as Prism's library does
            if long { format!("[\n    {}\n]", parts.join(",\n    ")) } else { format!("[ {} ]", parts.join(", ")) }
        }
        Value::Table(t) => format!("{{ {} }}", t.iter().map(|(k, v)| format!("{} = {}", key(k), value(v))).collect::<Vec<_>>().join(", ")),
    }
}

fn string(s: &str) -> String {
    if !s.contains('\'') && !s.chars().any(char::is_control) {
        return format!("'{s}'");
    }
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out + "\""
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::{self, Job, Shared};
    use crate::game::changes::What;
    use crate::game::model::{Kind, Profile};
    use crate::testkit;

    /// As Prism 12 writes one, of a mod the player pinned there, with a key of some other tool.
    const SODIUM: &str = "filename = 'sodium-0.9.0.jar'
name = 'Sodium'
side = 'client'
some-tool = [ 1, 2 ]
x-prismlauncher-dependencies = []
x-prismlauncher-loaders = [ 'fabric', 'quilt' ]
x-prismlauncher-lock-update = true
x-prismlauncher-mc-versions = [ '26.2' ]
x-prismlauncher-release-type = 'release'
x-prismlauncher-version-number = 'mc26.2-0.9.0'

[download]
hash = 'aa'
hash-format = 'sha512'
mode = 'url'
url = 'https://cdn.modrinth.com/data/AANobbMI/versions/OLDVER00/sodium-0.9.0.jar'

[update.modrinth]
mod-id = 'AANobbMI'
version = 'OLDVER00'";

    /// The same after `new` came: only what it changes.
    const SODIUM_NEW: &str = "filename = 'sodium-0.9.2.jar'
name = 'Sodium'
side = 'client'
some-tool = [ 1, 2 ]
x-prismlauncher-loaders = [ 'fabric', 'quilt' ]
x-prismlauncher-lock-update = true
x-prismlauncher-mc-versions = [ '26.2', '26.10' ]
x-prismlauncher-release-type = 'beta'
x-prismlauncher-version-number = '0.9.2'

[download]
hash = 'bb'
hash-format = 'sha512'
mode = 'url'
url = 'https://cdn.modrinth.com/data/AANobbMI/versions/NEWVER00/sodium-0.9.2.jar'

[update.modrinth]
mod-id = 'AANobbMI'
version = 'NEWVER00'

[[x-prismlauncher-dependencies]]
addonId = 'P7dR8mSH'
type = 'REQUIRED'

[[x-prismlauncher-dependencies]]
addonId = 'YL57xq9U'
type = 'INCOMPATIBLE'";

    /// A mod from CurseForge, as Prism writes it.
    const JEI: &str = "filename = 'jei-15.75.jar'
name = 'Just Enough Items'
side = 'both'
x-prismlauncher-dependencies = []
x-prismlauncher-loaders = [ 'fabric' ]
x-prismlauncher-mc-versions = [ '26.2' ]
x-prismlauncher-release-type = 'beta'
x-prismlauncher-version-number = '15.75 for 26.2'

[download]
hash = 'b937806f542099faf1b8df9b88ab425158a55183'
hash-format = 'sha1'
mode = 'metadata:curseforge'
url = ''

[update.curseforge]
file-id = 9882487
project-id = 238222";

    /// The game folder of an instance of a portable Prism, with these mods (each file holds its own name) and records.
    fn game(name: &str, mods: &[&str], records: &[(&str, &str)]) -> PathBuf {
        let prism = testkit::temp(&format!("prism-{name}"));
        let root = prism.join("instances/Cozy/minecraft");
        fs::create_dir_all(root.join("mods/.index")).unwrap();
        fs::write(prism.join("prismlauncher.cfg"), "[General]\nModMetadataDisabled=false\n").unwrap();
        fs::write(root.with_file_name("mmc-pack.json"), "{}").unwrap();
        mods.iter().for_each(|m| fs::write(root.join("mods").join(m), m).unwrap());
        records.iter().for_each(|(r, text)| fs::write(root.join("mods/.index").join(r), text).unwrap());
        root
    }

    /// Every file of the game but Modivi's own, with what is in it: a change undone leaves the same.
    fn all(root: &Path) -> Vec<(String, String)> {
        fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, String)>) {
            for e in fs::read_dir(dir).unwrap().flatten() {
                let name = format!("{rel}{}", e.file_name().to_string_lossy());
                if name == "modivi" {
                    continue;
                }
                if e.path().is_dir() { walk(&e.path(), &format!("{name}/"), out) } else { out.push((name, String::from_utf8_lossy(&fs::read(e.path()).unwrap()).into_owned())) }
            }
        }
        let mut out = Vec::new();
        walk(root, "", &mut out);
        out.sort();
        out
    }

    fn record(root: &Path, name: &str) -> Option<String> {
        fs::read_to_string(root.join("mods/.index").join(name)).ok()
    }

    /// No record without its file, which Prism would throw away, and no two of one file.
    fn agree(root: &Path) {
        let records = read(&root.join("mods/.index"));
        let mut files: Vec<&str> = records.iter().filter_map(Record::file).collect();
        assert!(files.iter().all(|f| here(&root.join("mods"), f)), "a record without its file: {files:?}");
        files.sort();
        let n = files.len();
        files.dedup();
        assert_eq!(files.len(), n, "two records of one file");
    }

    /// Sodium's next version, a beta for 26.2 and 26.10, as Modrinth tells it.
    fn sodium() -> Source {
        let ids = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let new = Remote {
            project: "AANobbMI".into(),
            version_id: "NEWVER00".into(),
            version: "0.9.2".into(),
            channel: "beta".into(),
            url: "https://cdn.modrinth.com/data/AANobbMI/versions/NEWVER00/sodium-0.9.2.jar".into(),
            file: "sodium-0.9.2.jar".into(),
            sha1: "cc".into(),
            sha512: "bb".into(),
            required: ids(&["P7dR8mSH"]),
            incompatible: ids(&["YL57xq9U"]),
            games: ids(&["26.10", "26.2", "26.10"]),
            loaders: ids(&["quilt", "fabric", "some-new-loader"]),
            ..Default::default()
        };
        Source { new, about: Some(Project { title: "Sodium".into(), slug: "sodium".into(), client: "required".into(), server: "unsupported".into(), ..Default::default() }) }
    }

    /// `file` (its bytes are `new …`) in place of `old`, as every change of a mod ends, and its journal.
    fn swap(root: &Path, old: &str, file: &str, from: Option<&Source>, stamp: &str) -> Result<(), String> {
        let tmp = root.join("modivi/downloads/x.part");
        fs::create_dir_all(tmp.parent().unwrap()).unwrap();
        fs::write(&tmp, format!("new {file}")).unwrap();
        let steps = apply::swap(root, Kind::Mod, &root.join("mods").join(old), &tmp, file, from, stamp)?;
        assert!(!tmp.exists());
        changes::write_journal(root, stamp, &steps);
        Ok(())
    }

    fn back(root: &Path, batch: &str, stamp: &str) -> Result<(), String> {
        let done = changes::restore(root, &changes::backup_dir(root).join(batch), stamp);
        done.inspect(|steps| changes::write_journal(root, stamp, steps)).map(|_| ())
    }

    /// An update turns the mod's record to the new file: what it changes, and nothing else. «Вернуть» brings both back
    /// as they were, byte for byte, and undoing that puts the update in again. In the history it is one change.
    #[test]
    fn an_update_and_its_undo_take_the_record_along() {
        let root = game("update", &["sodium-0.9.0.jar", "other.jar"], &[("sodium.pw.toml", SODIUM), ("other.pw.toml", &JEI.replace("jei-15.75", "other"))]);
        let before = all(&root);
        swap(&root, "sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW);
        agree(&root);
        let after = all(&root);
        assert_eq!(after.len(), before.len());
        let batch = changes::batch(&changes::backup_dir(&root).join("a")).unwrap();
        assert_eq!(batch.steps.len(), 1);
        assert_eq!(changes::gist(&batch.steps), changes::gist(&[Undo { record: None, ..batch.steps[0].clone() }]));
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);
        assert!(!changes::backup_dir(&root).join("a").exists(), "nothing is left of a batch undone");
        back(&root, "b", "c").unwrap();
        assert_eq!(all(&root), after);
        back(&root, "c", "d").unwrap();
        assert_eq!(all(&root), before);
    }

    /// A mod from CurseForge that got Modrinth's file is Modrinth's from then on: Prism looks for updates where the
    /// file is from. packwiz's way of writing reads the same.
    #[test]
    fn a_curseforge_mod_becomes_modrinths() {
        for text in [JEI.to_string(), JEI.replace('\'', "\"").replace("[update.curseforge]", "[update]\n[update.curseforge]") + "\n"] {
            let root = game("curseforge", &["jei-15.75.jar"], &[("just-enough-items.pw.toml", &text)]);
            let before = all(&root);
            swap(&root, "jei-15.75.jar", "jei-16.jar", Some(&sodium()), "a").unwrap();
            let t: Table = record(&root, "just-enough-items.pw.toml").unwrap().parse().unwrap();
            assert!(t["update"].get("curseforge").is_none());
            assert_eq!(t["update"]["modrinth"]["mod-id"].as_str(), Some("AANobbMI"));
            assert_eq!((t["download"]["mode"].as_str(), t["download"]["hash-format"].as_str()), (Some("url"), Some("sha512")));
            assert_eq!((t["name"].as_str(), t["filename"].as_str()), (Some("Just Enough Items"), Some("jei-16.jar")));
            back(&root, "a", "b").unwrap();
            assert_eq!(all(&root), before);
        }
    }

    /// A mod switched off keeps its record, which has the file's name without «.disabled»; a file of the same name takes
    /// the old one's place; a file that has the new name goes to the backup with a record of its own. All of it is undone.
    #[test]
    fn a_switched_off_mod_the_same_name_and_a_taken_one() {
        let root = game("off", &["sodium-0.9.0.jar.disabled"], &[("sodium.pw.toml", SODIUM)]);
        let before = all(&root);
        swap(&root, "sodium-0.9.0.jar.disabled", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
        assert!(root.join("mods/sodium-0.9.2.jar.disabled").exists());
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW);
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);

        let root = game("same", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
        let before = all(&root);
        swap(&root, "sodium-0.9.0.jar", "sodium-0.9.0.jar", Some(&sodium()), "a").unwrap();
        assert_eq!(fs::read_to_string(root.join("mods/sodium-0.9.0.jar")).unwrap(), "new sodium-0.9.0.jar");
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW.replace("filename = 'sodium-0.9.2.jar'", "filename = 'sodium-0.9.0.jar'"));
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);

        let taken = JEI.replace("jei-15.75.jar", "sodium-0.9.2.jar");
        let root = game("taken", &["sodium-0.9.0.jar", "sodium-0.9.2.jar"], &[("sodium.pw.toml", SODIUM), ("jei.pw.toml", &taken)]);
        let before = all(&root);
        swap(&root, "sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
        agree(&root);
        assert_eq!((record(&root, "sodium.pw.toml").as_deref(), record(&root, "jei.pw.toml")), (Some(SODIUM_NEW), None));
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);
    }

    /// A batch as the queue runs it: files taken out of a pack (a friend's), one new and one in place of an older one,
    /// one Modrinth does not know, and a mod removed. Modrinth's get their records, the unknown one none, and
    /// «Вернуть» leaves the game as it was.
    #[test]
    fn a_batch_of_a_friends_pack() {
        let root = game("batch", &["sodium-0.9.0.jar", "jei-15.75.jar"], &[("sodium.pw.toml", SODIUM), ("jei.pw.toml", JEI)]);
        let before = all(&root);
        let pack = root.join("modivi/received/x");
        let mut asked = Asked::default();
        let mut entry = |file: &str, from: Option<Source>| {
            use sha1::{Digest, Sha1};
            let sum = format!("{:x}", Sha1::digest(file.as_bytes()));
            fs::create_dir_all(pack.join(&sum)).unwrap();
            fs::write(pack.join(&sum).join(file), file).unwrap();
            asked.files.insert(sum.clone(), from.as_ref().map(|s| s.new.clone()));
            asked.projects.extend(from.map(|s| (s.new.project, s.about)));
            format!("{sum}/{file}")
        };
        let api = Source { new: Remote { project: "P7dR8mSH".into(), required: vec![], incompatible: vec![], ..sodium().new }, about: Some(Project { title: "Fabric API's \"own\"".into(), slug: "fabric-api".into(), client: "optional".into(), server: "required".into(), ..Default::default() }) };
        let fixes = vec![
            Fix::Extract { pack: pack.clone(), entry: entry("sodium-0.9.2.jar", Some(sodium())), kind: Kind::Mod, old: Some(root.join("mods/sodium-0.9.0.jar")) },
            Fix::Extract { pack: pack.clone(), entry: entry("fabric-api.jar", Some(api)), kind: Kind::Mod, old: None },
            Fix::Extract { pack: pack.clone(), entry: entry("own.jar", None), kind: Kind::Mod, old: None },
            Fix::Backup(root.join("mods/jei-15.75.jar")),
        ];
        let job = Job { root: root.clone(), p: Profile::default(), stamp: "a".into(), what: What::Change, fixes };
        let mut shared = Shared::asked(asked);
        shared.agreed = vec![crate::stage::AS_IT_IS.into()];
        let ran = apply::run(&job, &shared, &|_, r| assert!(r.is_ok(), "{r:?}"));
        assert_eq!(ran.failed, 0);
        agree(&root);
        let names: Vec<String> = read(&root.join("mods/.index")).iter().map(|r| changes::name(&r.path)).collect();
        assert_eq!(names, ["fabric-api.pw.toml", "sodium.pw.toml"]);
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW);
        // A new one has everything Prism writes into its own, in the same order.
        let made = record(&root, "fabric-api.pw.toml").unwrap();
        assert!(made.starts_with("filename = 'fabric-api.jar'\nname = \"Fabric API's \\\"own\\\"\"\nside = 'both'\nx-prismlauncher-dependencies = []\nx-prismlauncher-loaders = [ 'fabric', 'quilt' ]\nx-prismlauncher-lock-update = false\n"), "{made}");
        assert!(made.contains("\n\n[download]\nhash = 'bb'\n") && made.ends_with("\n\n[update.modrinth]\nmod-id = 'P7dR8mSH'\nversion = 'NEWVER00'"), "{made}");
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);
    }

    /// No record of its own: for a file Modrinth does not know, for a game that is not Prism's, where Prism keeps no
    /// records, and where the project's name did not come. A mod replaced by an unknown file loses its record, which
    /// would speak for the new one.
    #[test]
    fn a_record_only_for_modrinths_files_in_prism() {
        let put = |root: &Path, from: Option<&Source>, name: &str| {
            swap(root, "own.jar", "own-2.jar", from, name).unwrap();
            let n = read(&root.join("mods/.index")).len();
            back(root, name, &format!("{name}-undo")).unwrap();
            n
        };
        let root = game("made", &["own.jar"], &[]);
        assert_eq!(put(&root, Some(&sodium()), "a"), 1);
        assert_eq!(put(&root, None, "b"), 0);
        assert_eq!(put(&root, Some(&Source { about: None, ..sodium() }), "c"), 0);
        let cfg = root.ancestors().nth(3).unwrap().join("prismlauncher.cfg");
        fs::write(&cfg, "[General]\nModMetadataDisabled=true\n").unwrap();
        assert_eq!(put(&root, Some(&sodium()), "d"), 0);
        fs::write(&cfg, "[General]\n").unwrap();
        fs::remove_file(root.with_file_name("mmc-pack.json")).unwrap();
        assert_eq!(put(&root, Some(&sodium()), "e"), 0);

        let root = game("unknown", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
        let before = all(&root);
        for (file, stamp) in [("mine.jar", "a"), ("sodium-0.9.0.jar", "b")] {
            swap(&root, "sodium-0.9.0.jar", file, None, stamp).unwrap();
            assert_eq!(record(&root, "sodium.pw.toml"), None);
            back(&root, stamp, &format!("{stamp}-undo")).unwrap();
            assert_eq!(all(&root), before);
        }
    }

    /// A mod removed takes its record along; not while its twin («x.jar» and «x.jar.disabled») stays.
    #[test]
    fn a_removed_mod_takes_its_record_along() {
        let root = game("removed", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
        let before = all(&root);
        let step = changes::backup(&root, &root.join("mods/sodium-0.9.0.jar"), "a").unwrap();
        changes::write_journal(&root, "a", &[step]);
        assert_eq!(all(&root), []);
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);
        fs::write(root.join("mods/sodium-0.9.0.jar.disabled"), "twin").unwrap();
        assert_eq!(changes::backup(&root, &root.join("mods/sodium-0.9.0.jar"), "c").unwrap().record, None);
        agree(&root);
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM);
    }

    /// The undo of an update that left the record alone (it could not be written, or that Modivi knew of no records)
    /// leaves it alone too: it names the file that comes back.
    #[test]
    fn a_record_left_alone_is_not_taken_by_the_undo() {
        let root = game("alone", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
        let (jar, before) = (root.join("mods/sodium-0.9.0.jar"), all(&root));
        let step = Undo { new: Some("sodium-0.9.0.jar".into()), ..changes::backup_in(&root, &root, &jar, "a").unwrap() };
        fs::write(&jar, "another build").unwrap();
        changes::write_journal(&root, "a", &[step]);
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);
    }

    /// Names that are paths, from the network or in a record, lead nowhere; a broken record, or one made in a way nobody
    /// knows, stays as it is. The mod is updated all the same.
    #[test]
    fn hostile_and_broken_records_do_not_stop_an_update() {
        let evil = |slug: &str| Source { about: Some(Project { title: "X".into(), slug: slug.into(), ..Default::default() }), ..sodium() };
        for slug in ["../../evil", "..\\evil", "C:evil", "a/b", "", ".hidden", "x:y"] {
            let root = game("hostile", &["own.jar"], &[]);
            swap(&root, "own.jar", "own-2.jar", Some(&evil(slug)), "a").unwrap();
            assert_eq!(all(&root), [("mods/own-2.jar".to_string(), "new own-2.jar".to_string())], "{slug}");
            assert!(!root.join("evil.pw.toml").exists() && !root.with_file_name("evil.pw.toml").exists());
        }
        let odd = [
            "filename = 'sodium-0.9.0.jar'\nname = ".to_string(),
            "\u{0}\u{1}".into(),
            SODIUM.replace("filename = 'sodium", "filename = '../mods/sodium"),
            SODIUM.replace("[update.modrinth]", "[updates.modrinth]").replacen("name", "update = 'x'\nname", 1),
            SODIUM.replace("filename", "file"),
        ];
        for text in odd {
            // The good one is another mod's: it is not taken for this one's either.
            let root = game("broken", &["sodium-0.9.0.jar", "jei-15.75.jar"], &[("sodium.pw.toml", &text), ("jei.pw.toml", JEI)]);
            fs::write(root.join("mods/.index/bytes.pw.toml"), [0xff, 0xfe, 0]).unwrap();
            let before = all(&root);
            swap(&root, "sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
            assert!(root.join("mods/sodium-0.9.2.jar").exists());
            assert_eq!((record(&root, "sodium.pw.toml").as_deref(), record(&root, "jei.pw.toml").as_deref()), (Some(text.as_str()), Some(JEI)));
            back(&root, "a", "b").unwrap();
            assert_eq!(all(&root), before);
        }
    }

    /// What a friend's list says of a file goes into a record only when its address is of the project it names.
    #[test]
    fn a_friends_word_is_not_taken_on_trust() {
        let good = sodium().new;
        assert!(sound(&good));
        assert!(sound(&Remote { url: "https://cdn.modrinth.com/data/AANobbMI/versions/mc1.16.5-0.1.0/x.jar".into(), ..good.clone() }), "an old address has the number");
        for bad in [
            Remote { project: "OTHERMOD".into(), ..good.clone() },
            Remote { version_id: "OTHERVER".into(), ..good.clone() },
            Remote { version_id: String::new(), ..good.clone() },
            Remote { url: good.url.replace("cdn.modrinth.com", "example.com"), ..good.clone() },
        ] {
            assert!(!sound(&bad), "{bad:?}");
        }
    }

    /// A record left without its file (Modivi before 0.1.1 updated the mod, and Prism was not opened since) is found by
    /// its project and turned at the mod's next change; one whose file is there is another copy's.
    #[test]
    fn a_lost_record_is_found_again() {
        let root = game("lost", &["sodium-0.9.1.jar"], &[("sodium.pw.toml", SODIUM)]);
        let before = all(&root);
        swap(&root, "sodium-0.9.1.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW);
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);
        fs::write(root.join("mods/sodium-0.9.0.jar"), "copy").unwrap();
        swap(&root, "sodium-0.9.1.jar", "sodium-0.9.2.jar", Some(&sodium()), "c").unwrap();
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM);
    }

    /// The computer went off in the middle: whichever moment it was, the record names a file that is there, the change
    /// goes through when it is made again, and «Вернуть» then leaves what was there at first.
    #[test]
    fn a_change_cut_off_loses_no_record() {
        for moment in 0..3 {
            let root = game("cut", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
            let before = all(&root);
            // As `apply::exchange` goes: the copy of the record, the new file, the record.
            changes::start_journal(&root, "2026-12-23_10-00-00", None).unwrap();
            let mut change = change(&root, "mods", Some("sodium-0.9.0.jar"), "sodium-0.9.2.jar", Some(&sodium()), "2026-12-23_10-00-00").unwrap();
            change.keep(&root, "mods", "2026-12-23_10-00-00").unwrap();
            if moment > 0 {
                fs::write(root.join("mods/sodium-0.9.2.jar"), "new sodium-0.9.2.jar").unwrap();
            }
            if moment > 1 {
                assert!(change.put());
            }
            agree(&root);
            swap(&root, "sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "2026-12-23_10-05-00").unwrap();
            agree(&root);
            assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW);
            back(&root, "2026-12-23_10-05-00", "2026-12-23_10-06-00").unwrap();
            assert_eq!(all(&root), before, "cut off at {moment}");
        }
    }

    /// The same, when the new name differs in the case of a letter: on a disk where both are one name the record is
    /// turned before the file is replaced, and what it was before is not lost.
    #[test]
    fn a_change_of_case_cut_off_loses_no_record() {
        for turned in [false, true] {
            let root = game("cut-case", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
            let before = all(&root);
            changes::start_journal(&root, "2026-12-23_10-00-00", None).unwrap();
            let mut change = change(&root, "mods", Some("sodium-0.9.0.jar"), "Sodium-0.9.0.jar", Some(&sodium()), "2026-12-23_10-00-00").unwrap();
            change.keep(&root, "mods", "2026-12-23_10-00-00").unwrap();
            if turned && testkit::one_case(&root) {
                changes::keep_copy(&root, &root.join("mods/sodium-0.9.0.jar"), "2026-12-23_10-00-00").unwrap();
                assert!(change.put());
            }
            agree(&root);
            swap(&root, "sodium-0.9.0.jar", "Sodium-0.9.0.jar", Some(&sodium()), "2026-12-23_10-05-00").unwrap();
            assert_eq!(mods(&root), ["Sodium-0.9.0.jar"]);
            assert!(record(&root, "sodium.pw.toml").unwrap().starts_with("filename = 'Sodium-0.9.0.jar'"));
            back(&root, "2026-12-23_10-05-00", "2026-12-23_10-06-00").unwrap();
            assert_eq!(all(&root), before, "turned: {turned}");
        }
    }

    /// A file that another program holds does not go: then neither does the record, in the change and in its undo.
    #[cfg(windows)]
    #[test]
    fn a_held_file_leaves_everything_as_it_was() {
        use std::os::windows::fs::OpenOptionsExt;
        let hold = |p: PathBuf| fs::OpenOptions::new().read(true).share_mode(1).open(p).unwrap();
        let taken = JEI.replace("jei-15.75.jar", "sodium-0.9.2.jar");
        for (file, more) in [("sodium-0.9.2.jar", None), ("sodium-0.9.0.jar", None), ("Sodium-0.9.0.jar", None), ("sodium-0.9.2.jar", Some(&taken))] {
            let root = game("held", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
            if let Some(taken) = more {
                fs::write(root.join("mods/sodium-0.9.2.jar"), "taken").unwrap();
                fs::write(root.join("mods/.index/jei.pw.toml"), taken).unwrap();
            }
            let before = all(&root);
            let held = hold(root.join("mods/sodium-0.9.0.jar"));
            assert!(swap(&root, "sodium-0.9.0.jar", file, Some(&sodium()), "a").is_err());
            assert_eq!(all(&root), before);
            drop(held);
            swap(&root, "sodium-0.9.0.jar", file, Some(&sodium()), "a").unwrap();
            let after = all(&root);
            let held = hold(root.join("mods").join(file));
            assert!(back(&root, "a", "b").is_err());
            assert_eq!(all(&root), after);
            drop(held);
            back(&root, "a", "c").unwrap();
            assert_eq!(all(&root), before);
        }
    }

    /// `game`, or the same one without Prism.
    fn either(prism: bool, name: &str, mods: &[&str], records: &[(&str, &str)]) -> PathBuf {
        let root = game(name, mods, records);
        if !prism {
            fs::remove_file(root.with_file_name("mmc-pack.json")).unwrap();
            fs::remove_dir_all(root.join("mods/.index")).unwrap();
        }
        root
    }

    fn mods(root: &Path) -> Vec<String> {
        testkit::names(&root.join("mods")).into_iter().filter(|n| n != ".index").collect()
    }

    /// A new version whose file is named as the old one but for the case of a letter: on Windows it is the same name,
    /// and the new file used to go to the backup over the old one. It comes in as it is spelled, the old one is in the
    /// backup, and the undo brings back the old one, spelled as it was; the undo of the undo, the new one.
    #[test]
    fn a_name_that_differs_in_case_only() {
        for (prism, off) in [(true, ""), (true, ".disabled"), (false, ""), (false, ".disabled")] {
            let (old, new) = (format!("Sodium-0.9.0.jar{off}"), format!("sodium-0.9.0.jar{off}"));
            let root = either(prism, "case", &[&old], &[("sodium.pw.toml", &SODIUM.replace("sodium-0.9.0.jar'\nname", "Sodium-0.9.0.jar'\nname"))]);
            let before = all(&root);
            swap(&root, &old, "sodium-0.9.0.jar", Some(&sodium()), "a").unwrap();
            assert_eq!(mods(&root), [new.as_str()], "Prism: {prism}");
            assert_eq!(fs::read_to_string(root.join("mods").join(&new)).unwrap(), "new sodium-0.9.0.jar");
            let kept = changes::backup_dir(&root).join("a/mods");
            assert_eq!((testkit::names(&kept), fs::read_to_string(kept.join(&old)).unwrap()), (vec![old.clone()], old.clone()));
            if prism {
                assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW.replace("sodium-0.9.2.jar'\nname", "sodium-0.9.0.jar'\nname"));
                agree(&root);
            }
            let after = all(&root);
            back(&root, "a", "b").unwrap();
            assert_eq!(all(&root), before, "Prism: {prism}");
            back(&root, "b", "c").unwrap();
            assert_eq!(all(&root), after, "Prism: {prism}");
            back(&root, "c", "d").unwrap();
            assert_eq!(all(&root), before, "Prism: {prism}");
        }
    }

    /// Another file that has the new name in another case makes room, and comes back spelled as it was.
    #[test]
    fn a_file_in_the_way_keeps_its_case() {
        for prism in [true, false] {
            let root = either(prism, "case-way", &["sodium-0.9.0.jar", "Sodium-0.9.2.jar"], &[("sodium.pw.toml", SODIUM), ("jei.pw.toml", &JEI.replace("jei-15.75.jar", "Sodium-0.9.2.jar"))]);
            let before = all(&root);
            swap(&root, "sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
            assert_eq!(fs::read_to_string(root.join("mods/sodium-0.9.2.jar")).unwrap(), "new sodium-0.9.2.jar");
            assert_eq!(mods(&root).len(), if testkit::one_case(&root) { 1 } else { 2 });
            let after = all(&root);
            back(&root, "a", "b").unwrap();
            assert_eq!(all(&root), before, "Prism: {prism}");
            back(&root, "b", "c").unwrap();
            assert_eq!(all(&root), after, "Prism: {prism}");
        }
    }

    /// The same as a mod that was taken away comes back: the player put another file there meanwhile.
    #[test]
    fn a_file_put_meanwhile_keeps_its_case() {
        for prism in [true, false] {
            let root = either(prism, "case-meanwhile", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
            let step = changes::backup(&root, &root.join("mods/sodium-0.9.0.jar"), "a").unwrap();
            changes::write_journal(&root, "a", &[step]);
            fs::write(root.join("mods/SODIUM-0.9.0.jar"), "the player's").unwrap();
            let meanwhile = all(&root);
            back(&root, "a", "b").unwrap();
            assert_eq!(fs::read_to_string(root.join("mods/sodium-0.9.0.jar")).unwrap(), "sodium-0.9.0.jar");
            assert!(mods(&root).contains(&"sodium-0.9.0.jar".to_string()), "{:?}", mods(&root));
            back(&root, "b", "c").unwrap();
            assert_eq!(all(&root), meanwhile, "Prism: {prism}");
        }
    }

    /// A record that spells its file in another case than the disk: Prism, which goes by the letters, would throw it
    /// away at its next look. It is the mod's record all the same, and says the right name after the change.
    #[test]
    fn a_record_in_another_case_is_found() {
        let root = game("case-record", &["Sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
        swap(&root, "Sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), SODIUM_NEW);
        // One of two copies goes, spelled apart: the record stays with the file it names, and goes with it.
        let copies = ["Sodium-0.9.0.jar.disabled", "sodium-0.9.0.jar"];
        for (goes, stays) in [(copies[0], true), (copies[1], false)] {
            let root = game("case-twin", &copies, &[("sodium.pw.toml", SODIUM)]);
            let before = all(&root);
            let step = changes::backup(&root, &root.join("mods").join(goes), "a").unwrap();
            assert_eq!(record(&root, "sodium.pw.toml").is_some(), stays, "{goes}");
            changes::write_journal(&root, "a", &[step]);
            back(&root, "a", "b").unwrap();
            assert_eq!(all(&root), before);
        }
    }

    /// Prism changed the mod itself since: its record of the newer file is right, and an undo of the older change leaves
    /// it. A record Prism threw away meanwhile comes back with its file.
    #[test]
    fn what_prism_did_since_stays() {
        let root = game("since", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
        swap(&root, "sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
        fs::rename(root.join("mods/sodium-0.9.2.jar"), root.join("mods/sodium-1.jar")).unwrap();
        let newer = SODIUM_NEW.replace("sodium-0.9.2.jar", "sodium-1.jar");
        fs::write(root.join("mods/.index/sodium.pw.toml"), &newer).unwrap();
        back(&root, "a", "b").unwrap();
        assert_eq!(record(&root, "sodium.pw.toml").unwrap(), newer);

        let root = game("thrown", &["sodium-0.9.0.jar"], &[("sodium.pw.toml", SODIUM)]);
        let before = all(&root);
        swap(&root, "sodium-0.9.0.jar", "sodium-0.9.2.jar", Some(&sodium()), "a").unwrap();
        fs::remove_file(root.join("mods/.index/sodium.pw.toml")).unwrap();
        back(&root, "a", "b").unwrap();
        assert_eq!(all(&root), before);
    }

    /// Where the other kinds have their records: resource packs and data packs in «.index», shader packs beside the packs
    /// (in «.index» for an older Prism). Modivi does not take those for files that do not belong there.
    #[test]
    fn packs_have_records_too() {
        let root = game("packs", &[], &[]);
        for (dir, at) in [("resourcepacks", ".index/sodium.pw.toml"), ("saves/World/datapacks", ".index/sodium.pw.toml"), ("shaderpacks", "sodium.pw.toml")] {
            let dir = root.join(dir);
            fs::create_dir_all(dir.join(at).parent().unwrap()).unwrap();
            fs::write(dir.join("a.zip"), "a").unwrap();
            fs::write(dir.join(at), SODIUM.replace("sodium-0.9.0.jar", "a.zip")).unwrap();
            let before = all(&root);
            let tmp = root.join("modivi/x.part");
            fs::create_dir_all(root.join("modivi")).unwrap();
            fs::write(&tmp, "b").unwrap();
            let steps = apply::swap(&root, Kind::Pack, &dir.join("a.zip"), &tmp, "b.zip", Some(&sodium()), "a").unwrap();
            changes::write_journal(&root, "a", &steps);
            assert!(fs::read_to_string(dir.join(at)).unwrap().starts_with("filename = 'b.zip'\n"));
            back(&root, "a", "b").unwrap();
            assert_eq!(all(&root), before);
        }
        // Packs the game can read, and an older Prism's folder for shader packs too.
        testkit::zip(&root.join("resourcepacks/a.zip"), &[("pack.mcmeta", "{}")]);
        testkit::zip(&root.join("saves/World/datapacks/a.zip"), &[("pack.mcmeta", "{}")]);
        testkit::zip(&root.join("shaderpacks/a.zip"), &[("shaders/final.fsh", "")]);
        fs::create_dir_all(root.join("shaderpacks/.index")).unwrap();
        fs::write(root.join("shaderpacks/.index/old.pw.toml"), SODIUM).unwrap();
        let r = crate::game::scan::scan_local(&root, &Profile::default());
        assert_eq!(r.items.iter().map(|it| (it.kind, it.file.as_str())).collect::<Vec<_>>(), [(Kind::Pack, "a.zip"), (Kind::Shader, "a.zip"), (Kind::Datapack, "a.zip")]);
        assert_eq!(r.stray, []);
        let issues = crate::game::checks::check(&r, &HashMap::new()).0;
        assert!(issues.is_empty(), "{issues:#?}");
    }

    /// Up to 0.1.1 Modivi offered to take `.index` out of the packs' folders. «Вернуть» brings the records back into the
    /// folder Prism has made since, where they are missing, and what Prism wrote there stays; undone too, all is as it was.
    #[test]
    fn records_taken_out_come_back_among_new_ones() {
        for dir in ["resourcepacks", "shaderpacks", "saves/World/datapacks"] {
            for (k, now) in [None, Some(&[][..]), Some(&["other", "sodium"][..])].into_iter().enumerate() {
                let root = game(&format!("dots-{k}"), &[], &[]);
                let index = root.join(dir).join(".index");
                fs::create_dir_all(index.join("deep")).unwrap();
                fs::write(root.join(dir).join("new.zip"), "new").unwrap();
                for f in ["sodium.pw.toml", "lithium.pw.toml", "deep/x"] {
                    fs::write(index.join(f), format!("old {f}")).unwrap();
                }
                let first = all(&root);
                let step = changes::backup(&root, &index, "a").unwrap();
                changes::write_journal(&root, "a", &[step]);
                for f in now.into_iter().flatten() {
                    fs::create_dir_all(&index).unwrap();
                    fs::write(index.join(format!("{f}.pw.toml")), format!("new {f}")).unwrap();
                }
                if now.is_some() {
                    fs::create_dir_all(&index).unwrap();
                }
                let before = all(&root);
                back(&root, "a", "b").unwrap();
                let mut want = first.clone();
                if now.is_some_and(|n| !n.is_empty()) {
                    want.retain(|f| !f.0.ends_with("/sodium.pw.toml"));
                    want.extend(before.iter().filter(|f| f.0.contains(".index/")).cloned());
                    want.sort();
                }
                assert_eq!(all(&root), want, "{dir} {now:?}");
                assert!(!changes::backup_dir(&root).join("a").exists(), "used up");
                // The old record that gave way is kept in the history.
                assert_eq!(changes::backup_dir(&root).join("b").join(dir).join(".index/sodium.pw.toml").exists(), now.is_some_and(|n| !n.is_empty()));
                back(&root, "b", "c").unwrap();
                assert_eq!(all(&root), before, "{dir} {now:?}");
                back(&root, "c", "d").unwrap();
                assert_eq!(all(&root), want, "{dir} {now:?}");
            }
        }
    }

    /// Of two records of one name, the one whose file is there is the pack's; the other is kept in the history.
    #[test]
    fn a_record_taken_out_comes_back_for_its_file() {
        let root = game("dots-file", &[], &[]);
        let index = root.join("resourcepacks/.index");
        fs::create_dir_all(&index).unwrap();
        fs::write(root.join("resourcepacks/here.zip"), "").unwrap();
        let says = |file: &str| SODIUM.replace("sodium-0.9.0.jar", file);
        fs::write(index.join("p.pw.toml"), says("here.zip")).unwrap();
        let step = changes::backup(&root, &index, "a").unwrap();
        changes::write_journal(&root, "a", &[step]);
        fs::create_dir_all(&index).unwrap();
        fs::write(index.join("p.pw.toml"), says("gone.zip")).unwrap();
        let before = all(&root);
        back(&root, "a", "b").unwrap();
        assert_eq!(fs::read_to_string(index.join("p.pw.toml")).unwrap(), says("here.zip"));
        back(&root, "b", "c").unwrap();
        assert_eq!(all(&root), before);
        // An empty folder was taken out: the records there now are not its business.
        let step = Undo { dir: "resourcepacks".into(), old: Some(".index".into()), ..Default::default() };
        fs::create_dir_all(changes::backup_dir(&root).join("e/resourcepacks/.index")).unwrap();
        changes::write_journal(&root, "e", &[step]);
        back(&root, "e", "f").unwrap();
        assert_eq!(all(&root), before);
    }

    /// Cut short halfway, it goes on where it stopped: the folder that is there does not stand in the way.
    #[cfg(windows)]
    #[test]
    fn records_held_come_back_the_next_time() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = game("dots-held", &[], &[]);
        let index = root.join("resourcepacks/.index");
        fs::create_dir_all(&index).unwrap();
        ["a", "b", "c"].iter().for_each(|f| fs::write(index.join(format!("{f}.pw.toml")), f).unwrap());
        let first = all(&root);
        let step = changes::backup(&root, &index, "a").unwrap();
        changes::write_journal(&root, "a", &[step]);
        fs::create_dir_all(&index).unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(changes::backup_dir(&root).join("a/resourcepacks/.index/b.pw.toml")).unwrap();
        assert!(back(&root, "a", "b").is_err());
        assert_eq!(testkit::names(&index), ["a.pw.toml"]);
        drop(held);
        back(&root, "a", "c").unwrap();
        assert_eq!(all(&root), first);
    }

    /// What Modivi writes reads back the same, whatever is in it, and in the style of Prism's library.
    #[test]
    fn a_record_is_written_as_prism_writes_it() {
        for t in [SODIUM, SODIUM_NEW, JEI] {
            assert_eq!(text(&t.parse().unwrap()).unwrap(), t);
        }
        let odd = "a = \"it's \\\"so\\\"\\t\\\\\"\n'b c' = 1.5\nd = 1979-05-27T07:32:00Z\ne = [[1, 2], [{x = 1}]]\nf = true\ng = -1\n[h.i.'j.k']\n[h.l]\nm = 'Мод'\n[[n]]\no = 1\n[[n.p]]\n[[n]]\n";
        let t: Table = odd.parse().unwrap();
        assert!(text(&t).is_some(), "it reads back the same");
        let long = format!("a = [\n    {}\n]", vec!["'1.20.1'"; 20].join(",\n    "));
        assert_eq!(text(&long.parse().unwrap()).unwrap(), long);
    }

    /// For Prism, open meanwhile: the file has another time, a record Prism threw away is there again, and nothing else
    /// is different.
    #[test]
    fn an_open_prism_is_told_to_look() {
        let root = game("told", &["sodium-0.9.2.jar", "lithium.jar"], &[("sodium.pw.toml", SODIUM_NEW)]);
        let time = |f: &str| fs::metadata(root.join("mods").join(f)).unwrap().modified().unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        for f in ["sodium-0.9.2.jar", "lithium.jar"] {
            fs::File::options().write(true).open(root.join("mods").join(f)).unwrap().set_modified(old).unwrap();
        }
        let (was, lithium) = (all(&root), time("lithium.jar"));
        let step = Undo { dir: "mods".into(), new: Some("sodium-0.9.2.jar".into()), record: Some("sodium.pw.toml".into()), ..Default::default() };
        let gone = Undo { dir: "mods".into(), new: Some("gone.jar".into()), record: Some("gone.pw.toml".into()), ..Default::default() };
        tell(&root, [&step, &gone].into_iter());
        assert!(time("sodium-0.9.2.jar") > old + std::time::Duration::from_secs(30));
        assert_eq!((all(&root), time("lithium.jar")), (was.clone(), lithium));
        fs::remove_file(root.join("mods/.index/sodium.pw.toml")).unwrap();
        tell(&root, [&Undo { says: Some(SODIUM_NEW.into()), ..step }, &gone].into_iter());
        assert_eq!(all(&root), was);
    }

    /// The real way through, with Modrinth itself: a mod put in with what it needs, an older version first, then the
    /// newest in its place, one batch after another. Every file has a record of its very version, and the undo of both
    /// leaves nothing.
    #[test]
    #[ignore = "network"]
    fn installed_and_updated_from_modrinth() {
        let root = game("net", &[], &[]);
        let p = Profile { id: "t".into(), mc: "1.21.1".into(), loader: "fabric".into(), loader_ver: "0.16.9".into(), ..Default::default() };
        let run = |fix: Fix, stamp: &str| {
            let job = Job { root: root.clone(), p: p.clone(), stamp: stamp.into(), what: What::Change, fixes: vec![fix] };
            assert_eq!(apply::run(&job, &Shared::default(), &|_, r| println!("{r:?}")).failed, 0);
            agree(&root);
        };
        run(Fix::Install { project: "mOgUt4GM".into(), kind: Kind::Mod, have: vec![], version: Some("YIfqIJ8q".into()) }, "a"); // Mod Menu 11.0.3
        let records = read(&root.join("mods/.index"));
        assert_eq!(records.len(), fs::read_dir(root.join("mods")).unwrap().flatten().filter(|e| e.path().is_file()).count());
        assert!(records.len() >= 3, "Fabric API and Text Placeholder API come with it");
        let menu = naming(&records, Path::new(""), "modmenu-11.0.3.jar").unwrap();
        println!("{}", String::from_utf8_lossy(&menu.bytes));
        assert_eq!((menu.table["update"]["modrinth"]["version"].as_str(), menu.table["name"].as_str()), (Some("YIfqIJ8q"), Some("Mod Menu")));
        assert_eq!(menu.table["x-prismlauncher-dependencies"].as_array().unwrap().len(), 2);
        let newest = modrinth::versions("mOgUt4GM", Kind::Mod, &p).unwrap().remove(0);
        run(Fix::Update { kind: Kind::Mod, old: root.join("mods/modmenu-11.0.3.jar"), new: newest.clone() }, "b");
        let records = read(&root.join("mods/.index"));
        assert_eq!(naming(&records, Path::new(""), &newest.file).unwrap().table["update"]["modrinth"]["version"].as_str(), Some(newest.version_id.as_str()));
        back(&root, "b", "c").unwrap();
        back(&root, "a", "d").unwrap();
        assert_eq!(all(&root), []);
    }
}
