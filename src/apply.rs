//! Changes to the player's files: each `Fix` done, with what it takes to undo it. Nothing is ever deleted:
//! replaced files go to `<game>/modivi/backup/<time>/` (see `game/changes.rs`).

use crate::game::changes::{self, Undo};
use crate::game::doing;
use crate::game::model::{Item, Kind, Profile, Remote};
use crate::launcher::official::{install_loader, set_memory};
use crate::launcher::prism;
use crate::net::download::Cut;
use crate::net::loaders::{FABRIC_API_MAVEN, fabric_api_maven};
use crate::net::modrinth::{FABRIC_API, chosen, faces, on_cdn};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Fix {
    Backup(PathBuf),
    Rollback(Box<crate::game::rollback::Request>),
    Enable(Box<crate::game::enable::Request>),
    Update { kind: Kind, old: PathBuf, new: Remote },
    // The newest version (or the one named: picked in the versions window) + the required mods not in `have`.
    Install { project: String, kind: Kind, have: Vec<String>, version: Option<String> },
    Get { kind: Kind, new: Remote },                      // a given file from Modrinth (import)
    Options(Vec<(String, String)>), // values set in the game's options.txt, read when the change is made (`options::apply`)
    Extract { pack: PathBuf, entry: String, kind: Kind, old: Option<PathBuf> }, // a file packed inside an .mrpack (import), perhaps instead of `old`
    // As `Extract`, for a mod Modrinth does not know, from someone else (a pack, a friend, a dropped file): the
    // system's antivirus looks at it before it goes in (`os::scan`).
    Foreign { pack: PathBuf, entry: String, kind: Kind, old: Option<PathBuf> },
    World { pack: PathBuf, folder: String }, // a friend's world from an .mrpack into `saves`, under a free name (`share::world_pack::put_world`)
    CopyWorld { world: String }, // a copy of `saves/<world>` into `backups`, as the game makes one: nothing to undo (`world::copies::keep`)
    WorldBack { copy: PathBuf, world: String }, // `saves/<world>` put back from its copy; as it is now, it goes into the backup (`world::copies::put_back`)
    Toggle { kind: Kind, path: PathBuf, on: bool },
    On { kind: Kind, file: String }, // a resource pack or shader pack this batch puts in, switched on; its settings file goes into the batch (`changes::switch_on`)
    Disable(PathBuf),           // switch a mod off as a step of the batch (a game switch), so its undo switches it on
    Restore(PathBuf),           // undo one batch from the backup folder
    Loader { version: String, mc: String }, // install this Fabric Loader for game version `mc`, switch the launcher profile to it
    Pick { version: String },               // make the launcher start this version next (see `starter::pick`)
    Memory { version: String, gb: u32 }, // how much memory the launcher gives the game of this version
    Clean(Clean),               // delete old files for good
    Write {
        path: PathBuf,
        text: String,
        // Fingerprint of the file the edit or repair was based on. Only Create may omit it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<[u8; 20]>,
        #[serde(default)]
        mode: WriteMode,
        /// What it changes, as the editor (or the problem) knew it: for its batch's line in «Что менял Modivi».
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        said: Vec<crate::game::changes::Said>,
    },
    /// A new installation of the game's launcher with this game folder as its own («Папка игры»), key `key` in its list,
    /// named `name`, starting version `version` (the loader's file comes with it); the options and servers' list of game
    /// folder `from` are copied in.
    NewInstall { key: String, name: String, version: String, from: Option<PathBuf> },
    Carry(Box<crate::launcher::beside::Carry>), // a new installation too, with the worlds, settings and mods of another game copied in
    Settings { pack: PathBuf, entries: Vec<String> }, // a pack's settings files (`config/…`) for a game folder of its own
    /// An installation with a game folder of its own (`dir`) taken away: out of the launcher's list, its folder into the
    /// backup. Run in the launcher's own folder.
    Unmake { key: String, dir: PathBuf },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum WriteMode {
    #[default]
    Replace,
    Create,
    Reset,
}

impl Fix {
    /// Whether it makes a new game in a folder of its own (`launcher::fresh`).
    pub fn makes_game(&self) -> bool {
        matches!(self, Fix::NewInstall { .. } | Fix::Carry(_))
    }

    pub fn edit(path: &Path, original: &str, text: String) -> Self {
        use sha1::{Digest, Sha1};
        Self::Write { path: path.to_owned(), text, mode: WriteMode::Replace, before: Some(Sha1::digest(original.as_bytes()).into()), said: Vec::new() }
    }

    /// The same change, saying what it is (`Fix::Write`'s `said`).
    pub fn saying(mut self, what: Vec<crate::game::changes::Said>) -> Self {
        if let Self::Write { said, .. } = &mut self {
            *said = what;
        }
        self
    }
}

/// What «Место на диске» can delete for good (`space::clean`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Clean {
    OldBackups,          // older than a month
    Batch(PathBuf),      // one batch's backup, from «Что менял Modivi»: its change can no longer be undone
    OldCrashes,          // all but the 10 newest
    OldLogs,             // packed logs of earlier game sessions
    Icons,               // the icon cache: icons come back from the internet when needed
    Downloads,           // pieces of downloads that broke off (`downloads`): a later try would carry on from them
    Paths(Vec<PathBuf>), // mods' caches that come back by themselves, and removed mods' leftovers (`space::may_remove`)
    /// A copy of a world, as it was when it was shown: how big, when changed, whether it could be read
    /// (`world::copies_all::remove`).
    WorldCopy { path: PathBuf, size: u64, time: u64, whole: bool },
}

impl Clean {
    /// Whether it may be done while the game is open: the game holds its own caches open, and a cache half
    /// deleted under a running mod could be spoilt.
    pub fn anytime(&self) -> bool {
        !matches!(self, Clean::Paths(_) | Clean::WorldCopy { .. })
    }
}

/// What one fix did: a line for the log, and the steps to undo it.
pub struct Done {
    pub log: String,
    pub steps: Vec<Undo>,
    pub freed: u64, // what a cleaning freed, in bytes (the message at the bottom counts up to it); 0 for the rest
}

/// What the fixes of one batch share, some of them at once (mods come six at a time): what the files they touch are
/// called in the log («Выключено: AppleSkin», not the file's name), the projects put in so far, and who watches the
/// batch. The names come from the last check of the game, so no file is read again for them, and for what comes from
/// Modrinth from there (`titles`); a file nobody knows goes by its own name.
#[derive(Default)]
pub struct Shared {
    pub(crate) agreed: Vec<String>, // the problems it brings that the player was asked about and took (`checks::key`), and `stage::helping`
    pub(crate) regions_only: bool, // restoring a trimmed world without the original game version
    names: Mutex<HashMap<PathBuf, String>>,
    titles: Mutex<HashMap<String, String>>, // Modrinth's projects: what they are called there
    enabled: Mutex<HashSet<PathBuf>>,
    put: Mutex<HashSet<String>>, // Modrinth's projects a fix of the batch put in, or is putting in
    known: HashMap<String, (Option<Remote>, Option<crate::game::model::Project>)>, // what Modrinth told of the files at the last check, by their SHA-1
    offered: HashMap<String, Remote>, // and the newer versions there were of them
    watch: Option<Arc<dyn Watch>>,
    asked: Mutex<prism::Asked>, // what Prism Launcher's records take from Modrinth
}

impl Shared {
    pub fn of(items: &[Item]) -> Shared {
        Shared {
            names: Mutex::new(items.iter().map(|it| (it.path.clone(), it.name().to_string())).collect()),
            known: items.iter().filter(|it| it.kind == Kind::Mod).map(|it| (it.local.sha1.clone(), (it.current.clone(), it.project.clone()))).collect(),
            offered: items.iter().filter(|it| it.kind == Kind::Mod).filter_map(|it| Some((it.local.sha1.clone(), it.update.clone()?))).collect(),
            ..Default::default()
        }
    }

    /// Gives files read anew what Modrinth told of them at the last check.
    pub(crate) fn recall(&self, items: &mut [Item]) {
        for it in items {
            if let Some((current, project)) = self.known.get(&it.local.sha1) {
                (it.current, it.project) = (current.clone(), project.clone());
            }
        }
    }

    /// And the newer versions there were.
    pub(crate) fn offer(&self, items: &mut [Item]) {
        for it in items {
            it.update = self.offered.get(&it.local.sha1).cloned();
        }
    }

    /// What a fix that brings a file is called.
    pub(crate) fn called(&self, f: &Fix) -> String {
        match f {
            Fix::Update { old, .. } => self.get(old),
            Fix::Get { new, .. } => self.name(new),
            Fix::Install { project, .. } => self.title(project).unwrap_or_else(|| project.clone()),
            Fix::Extract { entry, .. } | Fix::Foreign { entry, .. } => entry.rsplit('/').next().unwrap_or(entry).to_string(),
            Fix::Toggle { path, .. } => self.get(path),
            _ => String::new(),
        }
    }

    /// The same, with the titles of projects the window has shown.
    pub fn knowing(self, titles: HashMap<String, String>) -> Shared {
        Shared { titles: Mutex::new(titles), ..self }
    }

    /// With what Modrinth would say of the files, for a test.
    #[cfg(test)]
    pub fn asked(asked: prism::Asked) -> Shared {
        Shared { asked: Mutex::new(asked), ..Default::default() }
    }

    /// The same, told to `watch` as it goes.
    pub fn watched(self, watch: Arc<dyn Watch>) -> Shared {
        Shared { watch: Some(watch), ..self }
    }

    fn watch(&self) -> &dyn Watch {
        self.watch.as_deref().unwrap_or(&())
    }

    fn get(&self, path: &Path) -> String {
        self.names.lock().ok().and_then(|n| n.get(path).cloned()).unwrap_or_else(|| changes::name(path))
    }

    /// Asks Modrinth what `projects` are called: one request for those not known yet, none when all are.
    fn learn<'a>(&self, projects: impl Iterator<Item = &'a str>) {
        let new: Vec<&str> = {
            let Ok(known) = self.titles.lock() else { return };
            projects.filter(|p| !p.is_empty() && !known.contains_key(*p)).collect()
        };
        let told = faces(&new);
        if let Ok(mut known) = self.titles.lock() {
            known.extend(told.into_iter().map(|(id, f)| (id, f.title)));
        }
    }

    fn title(&self, project: &str) -> Option<String> {
        self.titles.lock().ok()?.get(project).cloned()
    }

    /// What a file from Modrinth is called: its project's title there, else the file's own name.
    fn name(&self, r: &Remote) -> String {
        self.title(&r.project).unwrap_or_else(|| r.file.clone())
    }

    /// Puts a new file in place as `name`, by which the fixes after it know it (`Fix::On`).
    pub(crate) fn place(&self, root: &Path, kind: Kind, tmp: &Path, (file, name): (&str, &str), from: Option<&prism::Source>, stamp: &str) -> Result<Done, String> {
        let steps = place(root, kind, tmp, file, from, stamp)?;
        if let Ok(mut names) = self.names.lock() {
            names.insert(root.join(kind.dir()).join(file), name.to_string());
        }
        Ok(Done { log: t!("net-installed", files = name), steps, freed: 0 })
    }

    /// Whether `project` is this fix's to put in: no other fix of the batch took it. Two mods that need one library
    /// downloaded it into the same «.part» at the same time, and the library could end up in the backup only.
    fn take(&self, project: &str) -> bool {
        self.put.lock().map_or(true, |mut put| put.insert(project.to_string()))
    }

    /// Where the file that comes in as `path` (or in place of it) is from, for its record in a game of Prism Launcher.
    fn source(&self, root: &Path, path: &Path, new: &Remote) -> Option<prism::Source> {
        self.asked.lock().ok()?.source(root, path, new)
    }
}

/// Eyes on a batch as it runs (the window's «Ход работы»): files coming and files that did not, and what the
/// player asks meanwhile. Each is called from the batch's own threads.
pub trait Watch: Send + Sync {
    /// `got` of `size` bytes of a file are here (`size` 0: not known); `name` is how the window shows it.
    fn coming(&self, _file: &str, _name: &str, _got: u64, _size: u64) {}
    /// A file did not come: why, in words, and what would help.
    fn failed(&self, _file: &str, _name: &str, _why: &str, _help: Help) {}
    /// The player pressed «Остановить».
    fn stopped(&self) -> bool {
        false
    }
    /// No connection: waits until there is one again; false when stopped meanwhile, or nobody waits.
    fn wait_online(&self) -> bool {
        false
    }
    /// Returns when the game no longer holds its files (it is closed), or «Остановить» was pressed.
    fn hold(&self) {}
    /// Returns when the Minecraft launcher is closed, or «Остановить» was pressed.
    fn launcher(&self) {}
}

/// Nobody watching: plain calls and tests.
impl Watch for () {}

/// What helps when a file did not come: the button beside its reason.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Help {
    Retry,    // «Повторить»
    Parts,    // «Качать по частям»: turns «Загрузка по частям» on, then tries again
    Space,    // «Место на диске»
    Versions, // another version of the mod
    Nothing,  // stopped by the player
}

/// Where a file waits while it comes (downloaded, or taken out of a pack): Modivi's own folder of the game, so neither
/// the game nor the list sees it half done. It goes in by a rename (`move_in`).
pub fn downloads(root: &Path) -> PathBuf {
    crate::game::prefs::home(root).join("downloads")
}

/// Moves a file that waited in `downloads` into the game: a rename; when the game's folder is a link to another disk,
/// a copy beside the target first, then a rename there.
fn move_in(tmp: &Path, to: &Path) -> std::io::Result<()> {
    match fs::rename(tmp, to) {
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {
            let near = to.with_file_name(format!(".{}.part", changes::name(to)));
            fs::copy(tmp, &near).and_then(|_| fs::rename(&near, to)).inspect_err(|_| {
                let _ = fs::remove_file(&near);
            })?;
            let _ = fs::remove_file(tmp);
            Ok(())
        }
        moved => moved,
    }
}

/// Applies one fix. `stamp` names the backup folder shared by the whole batch.
pub fn apply(fix: &Fix, root: &Path, p: &Profile, stamp: &str, shared: &Shared) -> Result<Done, String> {
    let done = |log: String, steps: Vec<Undo>| Ok(Done { log, steps, freed: 0 });
    match fix {
        Fix::Enable(req) => {
            let mut enabled = shared.enabled.lock().map_err(|_| t!("scan-enable-changed"))?;
            let step = req.apply(root, p, shared.watch(), &mut enabled)?;
            done(t!("net-enabled", name = shared.get(&req.path)), vec![step])
        }
        Fix::Rollback(req) => crate::game::rollback::apply(req, root, p, stamp, shared.watch()),
        Fix::Backup(path) => done(t!("net-backed-up", name = shared.get(path)), vec![changes::backup(root, path, stamp)?]),
        Fix::Update { kind, old, new } => {
            old.parent().ok_or_else(|| t!("net-odd-path"))?;
            let tmp = download(new, root, shared.watch(), &shared.get(old))?;
            let from = shared.source(root, old, new);
            let steps = when_free(shared.watch(), || swap(root, *kind, old, &tmp, &new.file, from.as_ref(), stamp))?;
            done(t!("net-updated", name = shared.get(old), version = &new.version), steps)
        }
        Fix::Install { project, kind, have, version } => {
            let mut have: HashSet<String> = have.iter().cloned().collect();
            let (mut files, mut names) = (Vec::new(), Vec::new());
            let channel = crate::game::prefs::load_channel(root); // «Какие обновления предлагать»
            gather(root, p, Some(*kind), (project, version.as_deref(), &channel), (&mut have, shared), 0, &mut files, &mut names)?;
            if files.is_empty() {
                return done(t!("net-already"), Vec::new());
            }
            // It and what it needs: all of them, or none.
            let mut steps = Vec::new();
            when_free(shared.watch(), || files.iter().try_for_each(|f| shared.place(root, f.kind, &f.tmp, (&f.new.file, &f.name), f.from.as_ref(), stamp).map(|d| steps.extend(d.steps)))).or_else(|e| {
                changes::take_back(root, stamp, &std::mem::take(&mut steps))?;
                Err(e)
            })?;
            done(t!("net-installed", files = names.join(&t!("common-list-sep"))), steps)
        }
        // The launcher's own file: only while it is closed (`starter::closed`).
        Fix::Loader { version, mc } => crate::launcher::starter::closed().and_then(|()| install_loader(root, p, mc, version, stamp)),
        Fix::Pick { version } => crate::launcher::starter::closed().and_then(|()| crate::launcher::starter::pick(root, p, version, stamp)),
        Fix::Disable(path) => done(t!("net-disabled", name = shared.get(path)), vec![changes::switch_off(root, path, stamp)?]),
        Fix::Memory { gb, .. } => crate::launcher::starter::closed().and_then(|()| set_memory(root, p, *gb, stamp)),
        Fix::NewInstall { .. } | Fix::Carry(_) => crate::launcher::fresh::put(root, p, fix, std::slice::from_ref(fix), stamp, shared.watch()),
        Fix::Settings { pack, entries } => crate::share::pack::put_settings(root, pack, entries, stamp),
        Fix::Unmake { key, dir } => crate::launcher::starter::closed().and_then(|()| crate::launcher::official::unmake(root, key, dir, stamp)),
        Fix::Clean(Clean::WorldCopy { path, size, time, whole }) => {
            let freed = crate::world::copies_all::remove(root, p, path, (*size, *time), *whole)?;
            Ok(Done { log: crate::game::space::freed(freed), steps: Vec::new(), freed })
        }
        Fix::Clean(what) => {
            let freed = crate::game::space::clean(root, what)?;
            Ok(Done { log: crate::game::space::freed(freed), steps: Vec::new(), freed })
        }
        Fix::Get { kind, new } => {
            let name = shared.name(new);
            let tmp = download(new, root, shared.watch(), &name)?;
            let from = shared.source(root, &root.join(kind.dir()).join(&new.file), new);
            when_free(shared.watch(), || shared.place(root, *kind, &tmp, (&new.file, &name), from.as_ref(), stamp))
        }
        Fix::Options(set) => crate::game::options::apply(root, set, stamp),
        Fix::Extract { pack, entry, kind, old } => extract(root, pack, entry, *kind, (old.as_deref(), shared), false, stamp),
        Fix::Foreign { pack, entry, kind, old } => extract(root, pack, entry, *kind, (old.as_deref(), shared), *kind == Kind::Mod, stamp),
        Fix::World { pack, folder } => crate::share::world_pack::put_world(root, pack, folder, stamp),
        Fix::CopyWorld { world } => crate::world::copies::keep(root, p, world, shared.watch()),
        Fix::WorldBack { copy, world } => crate::world::copies::put_back(root, p, copy, world, stamp, shared.watch()),
        Fix::Toggle { kind, path, on } => {
            changes::toggle(root, *kind, path, *on)?;
            let name = shared.get(path);
            done(if *on { t!("net-enabled", name = name) } else { t!("net-disabled", name = name) }, vec![])
        }
        Fix::On { kind, file } => done(t!("net-enabled", name = shared.get(&root.join(kind.dir()).join(file))), vec![changes::switch_on(root, *kind, file, stamp)?]),
        Fix::Write { path, text, before, mode, .. } => {
            // A legacy queue without a baseline cannot authorize a replacement.
            if before.is_none() && *mode != WriteMode::Create { return Err(t!("net-settings-legacy")); }
            if before.is_some() && *mode == WriteMode::Create {
                return Err(t!("net-settings-stale", file = changes::name(path)));
            }
            let reset = *mode == WriteMode::Reset;
            let step = changes::edit(root, path, (!reset).then_some(text.as_str()), stamp, *before, || {
                shared.watch().hold();
                !shared.watch().stopped()
            })?;
            let log = if reset { t!("net-backed-up", name = shared.get(path)) } else { t!("net-wrote", file = changes::name(path)) };
            done(log, vec![step])
        }
        Fix::Restore(batch) => {
            let steps = changes::restore(root, batch, stamp)?;
            done(t!("net-restored", n = steps.len()), steps)
        }
    }
}

/// Takes `entry` out of `pack` (an .mrpack, or a folder: a friend's files as <sha1>/<name>, a dropped file's own)
/// into `kind`'s folder, perhaps instead of `old`. `scan`: the antivirus looks at it first (`look`).
fn extract(root: &Path, pack: &Path, entry: &str, kind: Kind, (old, shared): (Option<&Path>, &Shared), scan: bool, stamp: &str) -> Result<Done, String> {
    let f = unpack(root, pack, entry, kind, (old, shared), scan, 0)?;
    let mut done = if let Some(old) = &f.old {
        let steps = swap(root, kind, old, &f.tmp, &f.new.file, f.from.as_ref(), stamp)?;
        Done { log: String::new(), steps, freed: 0 }
    } else {
        shared.place(root, kind, &f.tmp, (&f.new.file, &f.name), f.from.as_ref(), stamp)?
    };
    done.log = f.said.unwrap_or_default();
    Ok(done)
}

/// Takes `entry` out of `pack`, and leaves it waiting in `downloads`, looked at. `i`: the fix's place in its batch: two
/// packs may have files of one name.
fn unpack(root: &Path, pack: &Path, entry: &str, kind: Kind, (old, shared): (Option<&Path>, &Shared), scan: bool, i: usize) -> Result<crate::stage::File, String> {
    let file = entry.rsplit('/').next().unwrap_or(entry).to_string();
    // The name comes from a pack or from a list kept on disk: only a plain one is put in.
    if !crate::game::scan::plain_name(&file) {
        return Err(t!("net-odd-name", file = &file));
    }
    let (dir, wait) = (root.join(kind.dir()), downloads(root));
    fs::create_dir_all(&dir).and_then(|()| fs::create_dir_all(&wait)).map_err(|e| e.to_string())?;
    let tmp = wait.join(if i == 0 { format!("{file}.part") } else { format!("{i}-{file}.part") });
    let copy = || -> Result<(), String> {
        if pack.is_dir() {
            // Files taken from a friend over Wi-Fi wait in a folder, as <sha1>/<name>, checked when they came.
            let hash = entry.split_once('/').map(|(hash, _)| hash);
            if let Some(h) = hash && (h.len() != 40 || !h.bytes().all(|c| c.is_ascii_hexdigit()) || entry != format!("{h}/{file}")) {
                return Err(t!("net-odd-name", file = &file));
            }
            fs::copy(pack.join(entry), &tmp).map_err(|e| e.to_string())?;
            // The game may have stayed open since the transfer. Verify the
            // staged bytes, including on queue retries, before touching old.
            if let Some(h) = hash && !crate::game::scan::sha1_file(&tmp).map_err(|e| e.to_string())?.eq_ignore_ascii_case(h) {
                return Err(t!("sharing-take-wrong", file = &file));
            }
        } else {
            let f = fs::File::open(pack).map_err(|e| e.to_string())?;
            let mut zip = zip::ZipArchive::new(BufReader::new(f)).map_err(|e| e.to_string())?;
            let mut src = zip.by_name(entry).map_err(|e| e.to_string())?;
            std::io::copy(&mut src, &mut fs::File::create(&tmp).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    // Instead of another version of the same mod: that one goes to the backup first, once the copy is whole
    // and, for a mod not from Modrinth, the antivirus has looked at it (a ".part" the game does not load).
    let checked = copy().and_then(|()| look(&tmp, &file, scan)).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })?;
    // Modrinth may not know it: a mod goes by the name inside its file.
    let name = if kind == Kind::Mod { crate::game::jar::mod_name(&tmp) } else { None }.unwrap_or_else(|| file.clone());
    // Modrinth is asked about the file itself: what a pack or a friend says of it is not taken on trust.
    let path = old.map_or_else(|| dir.join(&file), Path::to_path_buf);
    let from = prism::index(root, &changes::rel_dir(root, &path)).and_then(|_| {
        let sha1 = crate::game::scan::sha1_file(&tmp).ok()?;
        shared.source(root, &path, &Remote { sha1, ..Default::default() })
    });
    let said = Some(if checked { t!("net-installed", files = &name) } else { t!("net-installed-unchecked", name = &name) });
    let new = Remote { file, ..Default::default() };
    Ok(crate::stage::File { fix: i, kind, old: old.map(Path::to_path_buf), new, name, tmp, from, said })
}

/// The antivirus's word on a new file, when `scan`: Err when it found a threat, false when it did not answer (it is
/// on, but asking it failed). No antivirus at all is no answer either, but the window said so before.
fn look(tmp: &Path, file: &str, scan: bool) -> Result<bool, String> {
    match scan.then(|| crate::os::scan(tmp)) {
        Some(crate::os::Scan::Danger) => Err(danger(file)),
        Some(crate::os::Scan::Failed) => Ok(false),
        _ => Ok(true),
    }
}

/// Why a mod from someone else did not go in: the antivirus found a threat in it (`Fix::Foreign`).
fn danger(file: &str) -> String {
    t!("net-danger", file = file)
}

/// The file the antivirus kept out, when `fix` failed with `error` for that reason: the window says so in words.
pub fn danger_in(fix: &Fix, error: &str) -> Option<String> {
    let Fix::Foreign { entry, kind: Kind::Mod, .. } = fix else { return None };
    let file = entry.rsplit('/').next().unwrap_or(entry);
    (error == danger(file)).then(|| file.to_string())
}

/// Puts a downloaded file (`tmp`, beside `old`) in place of `old`, which goes to the backup; another file that has the
/// new name already goes there too. A mod switched off stays off: the new file is switched off too. Nothing is left
/// half done: when `old` cannot be moved (another program holds it), the download goes; when the new file cannot be
/// put in, `old` comes back. `from`: where the new file is from, for its record in a game of Prism Launcher; None: not
/// Prism's game, or a file Modrinth does not know.
pub(crate) fn swap(root: &Path, kind: Kind, old: &Path, tmp: &Path, file: &str, from: Option<&prism::Source>, stamp: &str) -> Result<Vec<Undo>, String> {
    swap_with(root, kind, old, tmp, file, from, stamp, move_in)
}

#[allow(clippy::too_many_arguments)]
fn swap_with(
    root: &Path, kind: Kind, old: &Path, tmp: &Path, file: &str, from: Option<&prism::Source>, stamp: &str,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<Vec<Undo>, String> {
    let off = matches!(kind, Kind::Mod | Kind::Plugin) && changes::name(old).to_lowercase().ends_with(".disabled") && !file.to_lowercase().ends_with(".disabled");
    let file: &str = &if off { format!("{file}.disabled") } else { file.to_string() };
    let to = old.with_file_name(file);
    let mut moved: Vec<(PathBuf, Undo)> = Vec::new(); // where each file was, and its step
    if let Err(e) = exchange(root, old, tmp, &to, from, stamp, publish, &mut moved) {
        let _ = fs::remove_file(tmp);
        // Back from the backup, the last moved first: the game folder is as it was. Never in place of a file that
        // appeared while the failed install was in progress.
        for (was, s) in moved.iter().rev() {
            changes::unbackup(root, was, s, stamp);
        }
        return Err(e);
    }
    let mut steps: Vec<Undo> = moved.into_iter().map(|(_, s)| s).collect();
    let o = changes::name(old);
    if let Some(step) = steps.last_mut() {
        step.new = Some(file.to_string());
    }
    if o != file {
        changes::rename_refs(root, kind, &o, file);
    }
    Ok(steps)
}

/// The files of `swap_with`: one of them is there at every moment, so a power cut does not cost the mod. The new file
/// comes in beside the old one, which goes last. In a game of Prism Launcher the mod's record there (`launcher::prism`)
/// turns in between: it names a file that is there, and Prism, open meanwhile, seldom throws it away (for the rest,
/// `prism::show`). A new file of the same name (on this disk: `changes::same_file`) takes the old one's place at once,
/// the copy kept first. When something does not go, the new file goes and the record is as it was; what is in `moved`
/// then comes back in `swap_with`.
#[allow(clippy::too_many_arguments)]
fn exchange(
    root: &Path, old: &Path, tmp: &Path, to: &Path, from: Option<&prism::Source>, stamp: &str,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>, moved: &mut Vec<(PathBuf, Undo)>,
) -> Result<(), String> {
    let (dir, was, file) = (changes::rel_dir(root, old), changes::name(old), changes::name(to));
    // The new file is there already when this very change was cut off halfway: it is no file of the player's to keep.
    let same = changes::same_file(old, to);
    if !same && let Some(there) = changes::on_disk(to) && !(prism::cut_off(root, &dir, &was, stamp).is_some() && changes::same_bytes(to, tmp)) {
        let step = changes::backup(root, &there, stamp)?;
        moved.push((there, step));
    }
    let mut record = prism::change(root, &dir, Some(&was), &file, from, stamp);
    if let Some(r) = &mut record {
        r.keep(root, &dir, stamp)?;
    }
    doing::intend(root, stamp, [Undo { dir: dir.clone(), old: Some(was.clone()), new: Some(file.clone()), record: record.as_ref().map(prism::Change::name), ..Default::default() }])?;
    let turn = |stays: bool| record.as_ref().filter(|r| r.stays() == stays).is_none_or(prism::Change::put);
    let mut added = None; // what is to go again when the rest fails: the new file, or the copy of the one it replaces
    let put = (|| {
        let busy = |e: std::io::Error| changes::busy(&file, &e);
        if same {
            let copy = changes::backup_dir(root).join(stamp).join(&dir).join(&was);
            added = (!copy.exists()).then_some(copy);
            let step = changes::keep_copy(root, old, stamp)?;
            let turned = turn(true);
            publish(tmp, to).map_err(busy)?;
            changes::spell(to);
            return Ok((step, turned & turn(false)));
        }
        publish(tmp, to).map_err(busy)?;
        added = Some(to.to_path_buf());
        let turned = turn(true);
        let step = changes::put_away(root, root, old, stamp)?;
        Ok((step, turned & turn(false)))
    })();
    match put {
        Ok((mut step, turned)) => {
            if let Some(r) = record.filter(|_| turned) {
                r.into_step(&mut step);
            }
            moved.push((old.to_path_buf(), step));
            Ok(())
        }
        Err(e) => {
            if let Some(r) = &record {
                r.put_back();
            }
            if let Some(file) = added {
                let _ = fs::remove_file(file);
            }
            Err(e)
        }
    }
}

/// Puts a new file in place; a different file with the same name goes to the backup first. `from`: as in `swap`.
fn place(root: &Path, kind: Kind, tmp: &Path, file: &str, from: Option<&prism::Source>, stamp: &str) -> Result<Vec<Undo>, String> {
    let dest = root.join(kind.dir()).join(file);
    if let Some(there) = changes::on_disk(&dest) {
        return swap(root, kind, &there, tmp, file, from, stamp);
    }
    let mut step = Undo { dir: kind.dir().into(), new: Some(file.into()), ..Default::default() };
    doing::intend(root, stamp, [step.clone()])?;
    fs::create_dir_all(root.join(kind.dir())).and_then(|_| move_in(tmp, &dest)).map_err(|e| {
        let _ = fs::remove_file(tmp);
        changes::busy(file, &e)
    })?;
    // Its record comes after it: one without its file would not last in Prism.
    if let Some(mut r) = prism::change(root, kind.dir(), None, file, from, stamp)
        && r.keep(root, kind.dir(), stamp).is_ok()
        && r.put()
    {
        r.into_step(&mut step);
    }
    Ok(vec![step])
}

/// Downloads into `downloads(root)/<sha1>.part` and checks the SHA-1 Modrinth gave us (for Fabric API from Fabric's
/// server, the one kept there next to it). A broken connection is tried again and carried on from where it broke; a
/// piece left by a try that failed for good waits there, so a later try of the same file carries on too.
/// `name`: how the window shows the file while it comes.
pub(crate) fn download(r: &Remote, root: &Path, watch: &dyn Watch, name: &str) -> Result<PathBuf, String> {
    if !on_cdn(&r.url) && !r.url.starts_with(FABRIC_API_MAVEN) {
        return Err(t!("net-suspicious-link", url = &r.url));
    }
    if !crate::game::scan::plain_name(&r.file) {
        return Err(t!("net-odd-name", file = &r.file));
    }
    let dir = downloads(root);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Named by what is in it, so it is found again; a name of hex digits only, never a path.
    let sha = r.sha1.to_ascii_lowercase();
    let part = dir.join(if sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()) { format!("{sha}.part") } else { format!("{}.part", r.file) });
    // Here whole already: a try before brought it, and its batch was held or cut short.
    if r.size > 0 && fs::metadata(&part).is_ok_and(|m| m.len() == r.size) && crate::game::scan::sha1_file(&part).is_ok_and(|s| s == sha) {
        watch.coming(&r.file, name, r.size, r.size);
        return Ok(part);
    }
    struct Coming<'a>(&'a dyn Watch, &'a Remote, &'a str);
    impl crate::net::download::Progress for Coming<'_> {
        fn got(&self, bytes: u64) {
            self.0.coming(&self.1.file, self.2, bytes, self.1.size);
        }
        fn stopped(&self) -> bool {
            self.0.stopped()
        }
        fn wait_online(&self) -> bool {
            self.0.wait_online()
        }
    }
    match crate::net::download::file(&r.url, &part, &sha, &Coming(watch, r, name)) {
        Ok(()) => Ok(part),
        Err((cut, _)) => {
            if !cut.resumable() {
                let _ = fs::remove_file(&part);
            }
            let cut_was_stop = cut == Cut::Stopped;
            let site = if on_cdn(&r.url) { "Modrinth" } else { "Fabric" };
            let (why, help) = match cut {
                Cut::Offline => (t!("net-why-offline"), Help::Retry),
                // Broke off every time: the setting made for that is offered, if the player turned it off.
                Cut::Broke if crate::net::auto() => (t!("net-why-broke"), Help::Retry),
                Cut::Broke => (t!("net-why-broke-parts"), Help::Parts),
                Cut::Down => (t!("net-why-down", site = site), Help::Retry),
                Cut::Closed => (t!("net-why-closed", site = site), Help::Retry),
                Cut::Gone => (t!("net-why-gone", site = site), Help::Versions),
                Cut::Spoilt => (t!("net-why-spoilt"), Help::Retry),
                Cut::Full => (t!("net-why-full"), Help::Space),
                Cut::Denied => (t!("net-why-denied"), Help::Retry),
                Cut::Locked => (t!("net-why-locked"), Help::Retry),
                Cut::Stopped => (t!("net-why-stopped"), Help::Nothing),
                Cut::Other(e) => (e, Help::Retry),
            };
            // Stopped is not failed: the file waits for the next try (`run` leaves its fix for later).
            if cut_was_stop {
                return Err(why);
            }
            watch.failed(&r.file, name, &why, help);
            Err(t!("net-file-failed", name = name, why = why))
        }
    }
}

/// A file come whole goes in (`put`) only once the game lets go of its files. «Пауза» or «Закрыть сейчас» while it
/// waits ends the wait too: then nothing goes in, the file stays in its `.part`, and `run` keeps the fix for the next
/// try. Put in there, it would land in a game that is open.
fn when_free<T>(watch: &dyn Watch, put: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    watch.hold();
    if watch.stopped() {
        return Err(t!("net-why-stopped"));
    }
    put()
}

/// Brings the newest fitting version of a project (of the updates offered, `channel`), or the version named, and what it
/// requires that is not there yet: not in `have`, and not taken by another fix of the batch (`shared`). They wait in
/// `downloads`. `kind`: `None` for a required project, which goes in as what it is (a mod, or a resource pack another
/// pack asks for). `names` gets what each is called; a required one that has no version for the game is told after the
/// one before it. One that has, but did not come, stops all of it: without it the game may not start.
#[allow(clippy::too_many_arguments)]
fn gather(
    root: &Path,
    p: &Profile,
    kind: Option<Kind>,
    (project, pinned, channel): (&str, Option<&str>, &str),
    (have, shared): (&mut HashSet<String>, &Shared),
    depth: u8,
    files: &mut Vec<crate::stage::File>,
    names: &mut Vec<String>,
) -> Result<(), String> {
    if !have.insert(project.to_string()) || !shared.take(project) {
        return Ok(());
    }
    let mut bring = |kind: Kind, r: Remote, name: String| -> Result<(), String> {
        let tmp = download(&r, root, shared.watch(), &name)?;
        let from = shared.source(root, &root.join(kind.dir()).join(&r.file), &r);
        files.push(crate::stage::File { fix: 0, kind, old: None, new: r, name, tmp, from, said: None });
        Ok(())
    };
    let (kind, r, needs) = match chosen(project, kind, p, pinned, channel) {
        // Modrinth does not answer: Fabric API, which most Fabric mods need, from Fabric's own server.
        Err(e) if project == FABRIC_API && p.loader == "fabric" => {
            let name = "Fabric API"; // Modrinth is not there to tell it
            bring(Kind::Mod, fabric_api_maven(&p.mc).ok_or(e)?, name.into())?;
            names.push(t!("net-from-fabric", name = name));
            return Ok(());
        }
        // Something required: said after the name of what needs it, so with its own.
        Err(e) if depth > 0 => {
            let why = unmet(shared.title(project), &e);
            return match names.last_mut() {
                Some(last) if e == crate::net::modrinth::no_version(None, p) => {
                    last.push_str(&t!("net-dep-failed", error = why));
                    Ok(())
                }
                _ => Err(why),
            };
        }
        found => found?,
    };
    // One request for it and all it needs, and only for those the window has not named yet.
    shared.learn(std::iter::once(&r.project).chain(needs.iter().map(|(dep, _)| dep).filter(|dep| !have.contains(*dep))).map(String::as_str));
    let name = shared.name(&r);
    bring(kind, r, name.clone())?;
    names.push(name);
    if depth < 3 {
        for (dep, version) in &needs {
            gather(root, p, None, (dep, version.as_deref(), channel), (have, shared), depth + 1, files, names)?;
        }
    }
    Ok(())
}

/// Brings the files of a fix that goes in with the rest of its batch (`crate::stage`), and leaves them waiting. `i`: its
/// place there.
fn bring(f: &Fix, i: usize, root: &Path, p: &Profile, shared: &Shared) -> Result<Vec<crate::stage::File>, String> {
    use crate::stage::File;
    let come = |kind: Kind, old: Option<&PathBuf>, new: &Remote, name: String, said: String| -> Result<Vec<File>, String> {
        let tmp = download(new, root, shared.watch(), &name)?;
        let from = shared.source(root, &old.cloned().unwrap_or_else(|| root.join(kind.dir()).join(&new.file)), new);
        Ok(vec![File { fix: i, kind, old: old.cloned(), new: new.clone(), name, tmp, from, said: Some(said) }])
    };
    match f {
        Fix::Update { kind, old, new } => {
            old.parent().ok_or_else(|| t!("net-odd-path"))?;
            let name = shared.get(old);
            come(*kind, Some(old), new, name.clone(), t!("net-updated", name = name, version = &new.version))
        }
        Fix::Get { kind, new } => {
            let name = shared.name(new);
            come(*kind, None, new, name.clone(), t!("net-installed", files = name))
        }
        Fix::Install { project, kind, have, version } => {
            let mut have: HashSet<String> = have.iter().cloned().collect();
            let (mut files, mut names) = (Vec::new(), Vec::new());
            let channel = crate::game::prefs::load_channel(root);
            gather(root, p, Some(*kind), (project, version.as_deref(), &channel), (&mut have, shared), 0, &mut files, &mut names)?;
            files.iter_mut().for_each(|f| f.fix = i);
            if let Some(last) = files.last_mut() {
                last.said = Some(t!("net-installed", files = names.join(&t!("common-list-sep"))));
            }
            Ok(files)
        }
        Fix::Extract { pack, entry, kind, old } | Fix::Foreign { pack, entry, kind, old } => {
            let new = unpack(root, pack, entry, *kind, (old.as_deref(), shared), matches!(f, Fix::Foreign { .. }), i)?;
            // In already, before the batch was broken off: the pack has it still, and it would be told as a second copy.
            let there = old.as_ref().map_or_else(|| root.join(kind.dir()).join(&new.new.file), |o| o.with_file_name(&new.new.file));
            if old.as_ref().is_none_or(|o| !o.exists()) && changes::same_bytes(&there, &new.tmp) {
                let _ = fs::remove_file(&new.tmp);
                return Ok(Vec::new());
            }
            Ok(vec![new])
        }
        _ => Ok(Vec::new()),
    }
}

/// Why something required was not found, with what it is called if Modrinth told: never its code there.
fn unmet(title: Option<String>, error: &str) -> String {
    let why = crate::net::say(error, "Modrinth");
    title.map_or(why.clone(), |name| t!("net-file-failed", name = name, why = why))
}

/// "2026-11-07_14-03-59" (UTC) — names the backup folder of one batch of changes.
pub fn stamp() -> String {
    let [y, m, d, h, mi, s] = crate::time::civil(crate::time::now() as i64);
    format!("{y:04}-{m:02}-{d:02}_{h:02}-{mi:02}-{s:02}")
}

/// The name of a new batch's backup folder in the game `root`: `stamp`, unless a batch of the same second has its
/// folder already, then «…-2», «…-3» (they still sort in order). Two quick changes (Modrinth not answering, the next
/// check done in a blink) wrote into one folder, and the second journal over the first: the first change could no
/// longer be undone.
pub fn stamp_in(root: &Path) -> String {
    let (s, dir) = (stamp(), changes::backup_dir(root));
    (1u64..).map(|n| if n == 1 { s.clone() } else { format!("{s}-{n}") }).find(|t| !dir.join(t).exists()).unwrap()
}

/// A batch of fixes in the order it runs.
struct Plan {
    fixes: Vec<Fix>,      // each project downloaded once
    copies: Vec<usize>,   // the worlds' copies, before any change: when one fails, nothing after it is done
    first: Vec<usize>,    // the loader, before everything else
    parallel: Vec<usize>, // mods downloaded, six at a time
    serial: Vec<usize>,   // the rest one by one: pack and shader changes edit shared settings files
    stop: bool,           // the rest waits for `first`: when it fails, the rest is not done
}

/// How `fixes` run. A loader for another game version (`mc` is the game's), or for a game whose launcher version is not
/// there yet (`here`), comes first and the rest waits for it: the new mods would not start with the old game. So do
/// worlds put back with the undo of such a move: in the new game, they are better as they are.
fn plan(mut fixes: Vec<Fix>, mc: &str, here: bool) -> Plan {
    let mut seen = HashSet::new();
    fixes.retain(|f| !matches!(f, Fix::Install { project, .. } if !seen.insert(project.clone())));
    let made = fixes.iter().any(Fix::makes_game); // a new installation: nothing goes in without it
    let worlds = fixes.iter().any(|f| matches!(f, Fix::WorldBack { .. })) && fixes.iter().any(|f| matches!(f, Fix::Restore(_)));
    // The mods may be made for that loader.
    let mods = crate::stage::wanted(&fixes, mc) && fixes.iter().any(|f| matches!(f, Fix::Loader { .. }));
    let stop = made || worlds || mods || fixes.iter().find_map(|f| if let Fix::Loader { mc: to, .. } = f { Some(to != mc || !here) } else { None }).unwrap_or(false);
    let (mut copies, mut first, mut parallel, mut serial) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, f) in fixes.iter().enumerate() {
        match f {
            Fix::CopyWorld { .. } => copies.push(i),
            Fix::NewInstall { .. } | Fix::Carry(_) => first.insert(0, i), // before its loader: the loader is put in for it
            Fix::Loader { .. } | Fix::Enable(_) => first.push(i),
            Fix::Restore(_) if worlds => first.push(i),
            // A mod from someone else waits seconds for the antivirus's look: six at a time too.
            Fix::Update { kind: Kind::Mod, .. } | Fix::Install { .. } | Fix::Get { kind: Kind::Mod, .. } | Fix::Foreign { kind: Kind::Mod, .. } => parallel.push(i),
            _ => serial.push(i),
        }
    }
    Plan { fixes, copies, first, parallel, serial, stop }
}

/// One batch to run in a game (or a server's folder): one backup folder (`stamp`), one journal.
pub struct Job {
    pub root: PathBuf,
    pub p: Profile,
    pub stamp: String,
    pub what: changes::What,
    pub fixes: Vec<Fix>,
}

/// How a batch went.
pub struct Ran {
    pub journal_failed: bool, // separate from retries: game changes already applied stay applied
    pub changed: bool,        // something to undo: the batch has its journal
    pub failed: usize,        // fixes that did not go
    pub held: Vec<Fix>,       // a world's copy or the loader that moves the game failed: the rest, not done (not tried, so not told)
    pub kept: Vec<crate::stage::Kept>, // mods left as they were: with these files in, the game would have a problem
    pub dangers: Vec<String>, // files the antivirus kept out
    pub freed: u64,           // what a cleaning freed, in bytes
}

/// Runs a batch: the worlds' copies first (nothing is changed until all are made), the loader (the rest waits for it
/// when it moves the game), mods six at a time, the rest one by one. A fix starts only once the game does not hold its
/// files, and none after «Остановить» (`Watch`). Where mods are put in, their files all come first, and those that need
/// each other go in together or not at all (`crate::stage`). The journal is written after every fix with the fixes left, so a batch
/// cut short is undone whole and can be finished. `told` gets each fix's line for the log, or why it failed.
pub fn run(job: &Job, shared: &Shared, told: &(dyn Fn(&Fix, Result<String, String>) + Sync)) -> Ran {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
    let watch = shared.watch();
    let plan = plan(job.fixes.clone(), &job.p.mc, crate::game::scan::version_here(&job.p.launcher_home(&job.root), &job.p.id));
    let journals = plan.fixes.iter().any(|f| !matches!(f, Fix::Clean(_) | Fix::Toggle { .. } | Fix::CopyWorld { .. }));
    // New installations must check that their folder is free before making
    // even a backup directory there (Prism checks the parent of the game).
    let installing = plan.first.first().is_some_and(|&i| plan.fixes[i].makes_game());
    let staged = crate::stage::wanted(&plan.fixes, &job.p.mc);
    // Broken off at the very first change, it is to be finished too: what is left is written down before it.
    let whole: Vec<&Fix> = plan.fixes.iter().filter(|f| !matches!(f, Fix::Clean(_))).collect();
    let initial = Some(serde_json::json!({"profile": &job.p.id, "fixes": whole}));
    let _work = doing::Work::begin(&job.root, &job.stamp);
    if journals && !installing && let Err(e) = changes::start_journal(&job.root, &job.stamp, initial) {
        for f in &plan.fixes { told(f, Err(e.clone())); }
        return Ran { journal_failed: false, changed: false, failed: plan.fixes.len(), held: Vec::new(), kept: Vec::new(), dangers: Vec::new(), freed: 0 };
    }
    if let Ok(mut asked) = shared.asked.lock() {
        asked.expect(&plan.fixes);
    }
    let tried = Mutex::new((Vec::<Undo>::new(), vec![false; plan.fixes.len()]));
    let journal_error = std::sync::atomic::AtomicBool::new(false);
    let (failed, freed, dangers) = (AtomicUsize::new(0), AtomicU64::new(0), Mutex::new(Vec::new()));
    let write_down = |steps: &[Undo], tried: &[bool]| {
        // What is left, for its game's version; never a deletion for good: that is asked about every time.
        let left: Vec<&Fix> = plan.fixes.iter().zip(tried).filter(|(f, tried)| !**tried && !matches!(f, Fix::Clean(_))).map(|(f, _)| f).collect();
        let left = serde_json::json!({ "profile": &job.p.id, "fixes": left });
        let recorded = changes::write_journal_running(&job.root, &job.stamp, job.what, steps, &left);
        if recorded.is_err() { journal_error.store(true, Relaxed); }
    };
    let record = |i: usize, result: Result<Done, String>| {
        let f = &plan.fixes[i];
        let Ok(mut t) = tried.lock() else { return };
        // A copy or a game not made is still to be made: the rest does not start without it.
        t.1[i] = result.is_ok() || !matches!(f, Fix::CopyWorld { .. }) && !f.makes_game();
        let line = match result {
            Ok(done) => {
                freed.fetch_add(done.freed, Relaxed);
                t.0.extend(done.steps);
                Ok(done.log)
            }
            Err(e) => {
                failed.fetch_add(1, Relaxed);
                if let (Some(file), Ok(mut d)) = (danger_in(f, &e), dangers.lock()) {
                    d.push(file);
                }
                // What it did before it failed, and could not take back, is to be undone too.
                let more = doing::begun(&job.root, &job.stamp, &t.0);
                t.0.extend(more);
                Err(e)
            }
        };
        write_down(&t.0, &t.1);
        if f.makes_game() && t.1[i] {
            crate::launcher::fresh::settled(&job.root);
        }
        // A journal error is not grounds to run a successful operation twice.
        told(f, line);
    };
    let one = |&i: &usize| {
        let f = &plan.fixes[i];
        // Modivi's own files (copies, the icon cache) are not the game's to hold. A world's copy does not wait for the game
        // to close either: it refuses, as nobody would remember an hour later that it was to go for good.
        if !matches!(f, Fix::Clean(c) if c.anytime() || matches!(c, Clean::WorldCopy { .. })) {
            watch.hold();
        }
        if watch.stopped() {
            return;
        }
        doing::begin();
        // Restores run serially and must share the reverse journal with every
        // other fix, including earlier failed attempts that moved some files.
        let result = if let Fix::Restore(path) = f {
            let mut t = tried.lock().expect("batch steps");
            let before = t.0.len();
            changes::restore_into(&job.root, path, &job.stamp, &mut t.0, shared.regions_only)
                .map(|()| Done { log: t!("net-restored", n = t.0.len() - before), steps: vec![], freed: 0 })
        } else if f.makes_game() {
            crate::launcher::fresh::put(&job.root, &job.p, f, &plan.fixes, &job.stamp, watch)
        } else {
            apply(f, &job.root, &job.p, &job.stamp, shared)
        };
        // Broken off by «Остановить» (or Modivi closing): not tried, it stays among what is left.
        if result.is_err() && watch.stopped() {
            return;
        }
        record(i, result);
    };
    // The files of a pack: named in one request, not one each.
    shared.learn(plan.fixes.iter().filter_map(|f| if let Fix::Get { new, .. } = f { Some(new.project.as_str()) } else { None }));
    // Not done, and it is told why in a word for all of them (`Ran::kept`).
    let leave = |list: &[usize]| {
        failed.fetch_add(list.len(), Relaxed);
        if let Ok(mut t) = tried.lock() {
            list.iter().for_each(|&i| t.1[i] = true);
            write_down(&t.0, &t.1);
        }
    };
    let mut kept: Vec<crate::stage::Kept> = Vec::new();
    let staged = staged.then(|| Staged::new(job, &plan.fixes, shared, &record));
    if let Some(s) = &staged {
        for (list, k) in &s.verdict.kept {
            leave(list);
            kept.push(k.clone());
        }
    }
    // Stopped before the first change, or the game does not move at all: nothing else is done either.
    let still = staged.as_ref().is_some_and(|s| s.stopped || kept.iter().any(|k| k.names.is_empty()));
    let before = failed.load(Relaxed);
    let failing = || failed.load(Relaxed) > before;
    let held = |rest: &[&[usize]]| -> Vec<Fix> { rest.iter().copied().flatten().map(|&i| plan.fixes[i].clone()).collect() };
    let copies: Vec<&str> = plan.fixes.iter().filter_map(|f| if let Fix::CopyWorld { world } = f { Some(world.as_str()) } else { None }).filter(|_| !still).collect();
    crate::world::copies::expect(&job.root, &copies, watch);
    let copied = if still { None } else { plan.copies.iter().position(|i| { one(i); failing() }) };
    let held = if still {
        Vec::new()
    } else if let Some(k) = copied {
        held(&[&plan.copies[k + 1..], &plan.first, &plan.parallel, &plan.serial])
    } else {
        plan.first.iter().for_each(one);
        if plan.stop && failing() {
            held(&[&plan.parallel, &plan.serial])
        } else if let Some(s) = &staged {
            let mut went: HashSet<usize> = HashSet::new();
            let needs = &s.verdict.needs;
            for bunch in s.verdict.bunches() {
                // Between two bunches the player may stop it, or open the game; one bunch goes in at a go.
                watch.hold();
                if watch.stopped() {
                    break;
                }
                let base = tried.lock().map_or(0, |t| t.0.len());
                let step = |steps: Vec<Undo>| if let Ok(mut t) = tried.lock() {
                    t.0.truncate(base);
                    t.0.extend(steps);
                    write_down(&t.0, &t.1);
                };
                for (i, end) in crate::stage::put(job, &s.files, &bunch, needs, shared, step) {
                    match end {
                        Ok(log) => {
                            went.insert(i);
                            record(i, Ok(Done { log, steps: Vec::new(), freed: 0 }));
                        }
                        Err(crate::stage::Failed::Own(e)) => record(i, Err(e)),
                        Err(crate::stage::Failed::With(j)) => {
                            leave(&[i]);
                            crate::stage::keep(&mut kept, &plan.fixes[i], shared, crate::stage::Why::Busy(shared.called(&plan.fixes[j])));
                        }
                    }
                }
            }
            for &i in plan.serial.iter().filter(|&&i| !crate::stage::brings(&plan.fixes[i])) {
                // It was to be switched off for updates none of which is in.
                if s.verdict.lets_in.get(&i).is_some_and(|lets| !lets.iter().any(|j| went.contains(j))) && !watch.stopped() {
                    leave(&[i]);
                    crate::stage::keep(&mut kept, &plan.fixes[i], shared, crate::stage::Why::Idle);
                } else {
                    one(&i);
                }
            }
            Vec::new()
        } else {
            crate::net::each(&plan.parallel, 6, one);
            plan.serial.iter().for_each(one);
            Vec::new()
        }
    };
    if let Some(s) = staged {
        s.sweep();
    }
    failed.fetch_add(held.len(), Relaxed);
    let (steps, tried) = tried.into_inner().unwrap_or_default();
    // The resource packs put in, switched on, updated or put back: the game keeps on those that are.
    let packs = plan.fixes.iter().zip(tried).filter(|(_, tried)| *tried).filter_map(|(f, _)| match f {
        Fix::Toggle { kind: Kind::Pack, path, on: true } => Some(changes::name(path)),
        Fix::On { kind: Kind::Pack, file } => Some(file.clone()),
        _ => None,
    });
    let packs: Vec<String> = packs.chain(steps.iter().filter(|s| s.dir == Kind::Pack.dir() && s.base.is_none()).filter_map(|s| s.new.clone())).collect();
    changes::agree(&job.root, &job.p, &packs);
    // The running journal already contains the full set of steps. If finalizing
    // fails, leave it reachable rather than throwing away its recovery data.
    // One of a game still half made keeps what is left of it for next time.
    if journals && steps.is_empty() && !(installing && crate::launcher::fresh::begun(&job.root)) { changes::finish_empty(&job.root, &job.stamp); }
    let journal_failed = changes::write_journal_as(&job.root, &job.stamp, job.what, &steps).is_err()
        || journal_error.load(Relaxed) || (journals && changes::pending(&job.root, &job.stamp));
    if !journal_failed {
        doing::over(&job.root, &job.stamp);
    }
    if !steps.is_empty() {
        changes::share(&job.root); // before the window is free again: nothing else touches the backups meanwhile
        prism::show(&job.root, &steps);
    }
    Ran { journal_failed, changed: !steps.is_empty(), failed: failed.into_inner() + usize::from(journal_failed), held, kept, dangers: dangers.into_inner().unwrap_or_default(), freed: freed.into_inner() }
}

/// The files of a batch that goes in whole (`crate::stage`), all come, and what is to be done with them.
struct Staged {
    files: Vec<crate::stage::File>,
    verdict: crate::stage::Verdict,
    stopped: bool,
}

impl Staged {
    /// Brings them, six at a time, and judges them once the game does not hold its files. A file that does not come is
    /// told of by `record`.
    fn new(job: &Job, fixes: &[Fix], shared: &Shared, record: &impl Fn(usize, Result<Done, String>)) -> Staged {
        let watch = shared.watch();
        let list: Vec<usize> = (0..fixes.len()).filter(|&i| crate::stage::brings(&fixes[i])).collect();
        let came = crate::net::each(&list, 6, |&i| if watch.stopped() { Err(String::new()) } else { bring(&fixes[i], i, &job.root, &job.p, shared) });
        let mut out = Staged { files: Vec::new(), verdict: Default::default(), stopped: watch.stopped() };
        let mut lost = Vec::new();
        for (&i, came) in list.iter().zip(came).filter(|_| !out.stopped).collect::<Vec<_>>() {
            match came {
                Ok(files) if files.is_empty() => record(i, Ok(Done { log: t!("net-already"), steps: Vec::new(), freed: 0 })),
                Ok(files) => out.files.extend(files),
                Err(e) => {
                    lost.push(i);
                    record(i, Err(e));
                }
            }
        }
        if !out.stopped {
            watch.hold();
            out.stopped = watch.stopped();
        }
        if !out.stopped {
            out.verdict = crate::stage::judge(job, fixes, &out.files, &lost, shared);
        }
        out
    }

    /// What was taken out of a pack and is not in the game goes: it is still in the pack. A download waits for a later try.
    fn sweep(self) {
        for f in self.files.iter().filter(|f| f.new.url.is_empty()) {
            let _ = fs::remove_file(&f.tmp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pack broken off and gone on with: what it had put in by then is in, not lost and not a second copy.
    #[test]
    fn files_of_a_pack_in_already() {
        let root = crate::testkit::game_folder("pack-again");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/a-1.jar"), crate::testkit::jar(&[("fabric.mod.json", br#"{"schemaVersion":1,"id":"a","version":"1"}"#)])).unwrap();
        let pack = root.join("modivi/p.mrpack");
        let jar = |id: &str| crate::testkit::jar(&[("fabric.mod.json", format!(r#"{{"schemaVersion":1,"id":"{id}","version":"2"}}"#).as_bytes())]);
        fs::create_dir_all(root.join("modivi")).unwrap();
        fs::write(&pack, crate::testkit::jar(&[("overrides/mods/a-2.jar", &jar("a")), ("overrides/mods/b.jar", &jar("b"))])).unwrap();
        let get = |file: &str, old| Fix::Extract { pack: pack.clone(), entry: format!("overrides/mods/{file}"), kind: Kind::Mod, old };
        let job = |stamp: &str| Job { root: root.clone(), p: crate::testkit::fabric_game(), stamp: stamp.into(), what: changes::What::Change, fixes: vec![get("a-2.jar", Some(root.join("mods/a-1.jar"))), get("b.jar", None)] };
        assert_eq!(run(&job("one"), &Shared::default(), &|_, r| drop(r.unwrap())).failed, 0);
        let again = run(&job("two"), &Shared::default(), &|_, r| drop(r.unwrap()));
        assert!(again.failed == 0 && !again.changed && again.kept.is_empty(), "{:?}", again.kept);
        assert_eq!(crate::testkit::names(&root.join("mods")), ["a-2.jar", "b.jar"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn risk_full_disk_while_publishing_update_rolls_back_both_names() {
        let root = crate::testkit::game_folder("disk-update");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        let (old, to, tmp) = (mods.join("a.jar"), mods.join("b.jar"), root.join("new.part"));
        fs::write(&old, "old").unwrap();
        fs::write(&to, "other").unwrap();
        fs::write(&tmp, "new").unwrap();
        let result = swap_with(&root, Kind::Mod, &old, &tmp, "b.jar", None, "failed", |_, _| {
            assert!(old.exists() && !to.exists());
            Err(std::io::ErrorKind::StorageFull.into())
        });
        assert!(result.is_err() && !tmp.exists());
        assert_eq!(fs::read(&old).unwrap(), b"old");
        assert_eq!(fs::read(&to).unwrap(), b"other");
        fs::write(&tmp, "new").unwrap();
        let steps = swap(&root, Kind::Mod, &old, &tmp, "b.jar", None, "repeat").unwrap();
        changes::write_journal(&root, "repeat", &steps);
        changes::restore(&root, &changes::backup_dir(&root).join("repeat"), "undo").unwrap();
        assert_eq!(fs::read(old).unwrap(), b"old");
        assert_eq!(fs::read(to).unwrap(), b"other");
    }

    /// The helper never starts a GUI. Only the parent kills its own child, once it
    /// has reported the exact boundary of an editor write.
    #[test]
    fn risk_editor_interruption_and_restart() {
        const NAME: &str = "apply::tests::risk_editor_interruption_and_restart";
        const ENV: &str = "MODIVI_TEST_OWN_CHILD";
        let root = std::env::temp_dir().join("risk-process");
        if let Ok(stage) = std::env::var(ENV) {
            let signal = || {
                fs::write(root.join("ready"), b"ready").unwrap();
                std::thread::sleep(std::time::Duration::from_secs(90));
                panic!("parent did not stop this helper");
            };
            let a = root.join("config/a.toml");
            let b = root.join("config/b.toml");
            let c = root.join("config/c.toml");
            let p = Profile::default();
            let shared = Shared::default();
            let fix = Fix::edit(&b, "before", "after".into());
            let next = Fix::edit(&c, "before", "later".into());
            if stage == "restart" {
                let batch = changes::batch(&changes::backup_dir(&root).join("job")).unwrap();
                let staged = fs::read(&b).unwrap() == b"before";
                let expected = if staged { 1 } else { 2 };
                assert_eq!(batch.steps.len(), expected, "published files must be undoable");
                let left = crate::queue::left(&root).unwrap();
                assert_eq!(left.tasks[0].fixes, if staged { vec![fix, next] } else { vec![next] });
                let job = Job { root: root.clone(), p, stamp: "resume".into(), what: changes::What::Change, fixes: left.tasks[0].fixes.clone() };
                assert_eq!(run(&job, &shared, &|_, _| ()).failed, 0);
                assert_eq!(fs::read(&c).unwrap(), b"later");
                changes::restore(&root, &changes::backup_dir(&root).join("resume"), "undo-resume").unwrap();
                changes::restore(&root, &batch.path, "undo-job").unwrap();
                for path in [a,b,c] { assert_eq!(fs::read(path).unwrap(), b"before"); }
                return;
            }
            let first = changes::write(&root, &a, "first", "job").unwrap();
            let left = serde_json::json!({"profile":"", "fixes":[fix.clone(),next]});
            changes::write_journal_running(&root, "job", changes::What::Change, &[first], &left).unwrap();
            if stage == "partial" {
                // A real short write left open until the parent kills us.
                let part = b.with_file_name(format!(".b.toml.modivi-{}.part", std::process::id()));
                let mut out = fs::File::create_new(&part).unwrap();
                std::io::Write::write_all(&mut out, b"af").unwrap();
                out.sync_all().unwrap();
                signal();
            } else if stage == "staged" {
                use sha1::{Digest, Sha1};
                changes::edit(&root, &b, Some("after"), "job", Some(Sha1::digest(b"before").into()), || { signal(); false }).unwrap();
            } else {
                apply(&fix, &root, &p, "job", &shared).unwrap();
                signal();
            }
            return;
        }
        for stage in ["partial", "staged", "published"] {
            let folder = crate::testkit::temp(&format!("interrupted-{stage}"));
            let root = folder.join("risk-process");
            fs::create_dir_all(root.join("config")).unwrap();
            for name in ["a", "b", "c"] { fs::write(root.join(format!("config/{name}.toml")), "before").unwrap(); }
            let child = |mode: &str| {
                let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
                cmd.args(["--exact", NAME, "--nocapture"]).env(ENV,mode).env("TEMP",&folder).env("TMP",&folder).env("TMPDIR",&folder);
                #[cfg(windows)]
                { use std::os::windows::process::CommandExt; cmd.creation_flags(0x08000000); }
                cmd
            };
            let mut process = child(stage).spawn().unwrap();
            let start = std::time::Instant::now();
            while !root.join("ready").exists() && start.elapsed().as_secs() < 60 && process.try_wait().unwrap().is_none() {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            if process.try_wait().unwrap().is_none() { process.kill().unwrap(); }
            process.wait().unwrap();
            assert!(root.join("ready").exists());
            assert_eq!(fs::read(root.join("config/b.toml")).unwrap(), if stage == "published" { "after" } else { "before" }.as_bytes());
            if stage == "partial" {
                assert_eq!(fs::read(root.join(format!("config/.b.toml.modivi-{}.part", process.id()))).unwrap(), b"af");
            }
            println!("own child stopped at {stage}, checking the queue and undo in a fresh process");
            let result = child("restart").output().unwrap();
            assert!(result.status.success(), "{stage}: {}", String::from_utf8_lossy(&result.stderr));
        }
    }

    #[test]
    fn risk_lan_staged_copy_is_checked_before_install() {
        let root = crate::testkit::game_folder("risk-extract");
        let pack = root.join("modivi/received/sample");
        let entry = format!("{}/demo.jar", "a".repeat(40));
        fs::create_dir_all(pack.join(&entry).parent().unwrap()).unwrap();
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(pack.join(&entry), "changed after transfer").unwrap();
        let old = root.join("mods/old.jar");
        fs::write(&old, "old").unwrap();
        assert!(extract(&root, &pack, &entry, Kind::Mod, (Some(&old), &Shared::default()), false, "bad").is_err());
        assert_eq!(fs::read(old).unwrap(), b"old");
        assert!(!root.join("mods/demo.jar").exists());
    }

    #[test]
    fn risk_place_failure_keeps_the_previous_file() {
        let root = crate::testkit::game_folder("risk-place");
        fs::create_dir_all(root.join("mods")).unwrap();
        let old = root.join("mods/demo.jar");
        fs::write(&old, b"old").unwrap();
        assert!(place(&root, Kind::Mod, &root.join("not-written.part"), "demo.jar", None, "job").is_err());
        assert_eq!(fs::read(old).unwrap(), b"old");
    }


    #[test]
    fn stale_settings_are_not_written() {
        let root = crate::testkit::game_folder("settings-stale");
        let file = root.join("settings.json");
        let fix = Fix::edit(&file, "old", "edited".into());
        let fix: Fix = serde_json::from_slice(&serde_json::to_vec(&fix).unwrap()).unwrap();
        let run = || apply(&fix, &root, &Profile::default(), "edit", &Shared::of(&[]));
        assert!(run().is_err() && !file.exists());
        fs::write(&file, "new").unwrap();
        assert!(run().is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");
        assert!(!changes::backup_dir(&root).join("edit").exists());
        fs::write(&file, "old").unwrap();
        assert!(run().is_ok());
        assert_eq!(fs::read_to_string(&file).unwrap(), "edited");
    }

    #[test]
    fn editor_create_collision_backup_and_legacy_queue() {
        let root = crate::testkit::game_folder("tune-create");
        let path = root.join("shaderpacks/night.zip.txt");
        let run = |fix: &Fix, stamp| apply(fix, &root, &Profile::default(), stamp, &Shared::default());
        let new = Fix::Write { path: path.clone(), text: "A=1".into(), before: None, mode: WriteMode::Create, said: Vec::new() };
        let created = run(&new, "create").unwrap();
        assert!(created.steps[0].old.is_none());
        fs::write(&path, "A=2").unwrap();
        assert!(run(&new, "collision").is_err());
        let edit = Fix::edit(&path, "A=2", "A=3".into());
        let copy = changes::backup_dir(&root).join("bad/shaderpacks/night.zip.txt");
        fs::create_dir_all(copy.parent().unwrap()).unwrap();
        for old in ["A", "unrelated", "A=2"] {
            fs::write(&copy, old).unwrap();
            assert!(run(&edit, "bad").is_err());
            assert_eq!(fs::read_to_string(&copy).unwrap(), old);
            assert_eq!(fs::read_to_string(&path).unwrap(), "A=2");
        }
        let legacy: Fix = serde_json::from_value(serde_json::json!({"Write":{"path":path,"text":"A=4"}})).unwrap();
        assert!(run(&legacy, "legacy").is_err());
        assert!(changes::edit(&root, &path, Some("A=3"), "stop", None, || false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "A=2");
        let done = run(&edit, "ok").unwrap();
        changes::write_journal(&root, "ok", &done.steps);
        assert_eq!(fs::read_to_string(&path).unwrap(), "A=3");
        run(&Fix::Restore(changes::backup_dir(&root).join("ok")), "undo").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "A=2");
    }

    #[test]
    fn editor_reset_requires_the_same_broken_file_and_a_fresh_backup() {
        let root = crate::testkit::game_folder("reset-config");
        let path = root.join("config/mist.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{").unwrap();
        let mut reset = Fix::edit(&path, "{", String::new());
        if let Fix::Write { mode, .. } = &mut reset { *mode = WriteMode::Reset; }
        let run = || apply(&reset, &root, &Profile::default(), "reset", &Shared::default());
        fs::write(&path, "{}").unwrap();
        assert!(run().is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{}");
        fs::write(&path, "{").unwrap();
        let done = run().unwrap();
        assert!(!path.exists() && done.steps[0].new.is_none());
        changes::write_journal(&root, "reset", &done.steps);
        changes::restore(&root, &changes::backup_dir(&root).join("reset"), "undo").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    }

    use crate::net::loaders::loader_latest;
    use crate::net::modrinth::{get, lookup, readiness, remote, resolve, versions};
    use crate::net::q;
    use serde_json::{Value, json};

    /// A file come whole while the game is open waits for it to close. «Пауза» pressed meanwhile ends the wait but
    /// puts nothing into the open game: the fix is left for later («остановлено»). With nobody watching, it goes in.
    #[test]
    fn a_pause_puts_nothing_into_an_open_game() {
        let mut q = crate::queue::Queue::default();
        let game = crate::queue::Game { root: "/g".into(), p: Profile::default(), at: None, name: String::new() };
        let id = q.push("t".into(), game, Vec::new(), Default::default());
        // The game holds its files for ever: only the pause ends the wait.
        let watch = q.watcher(id, |_| {}, || true);
        q.get(id).unwrap().state = crate::queue::State::Runs;
        q.pause();
        let mut put = false;
        let out = when_free(&*watch, || {
            put = true;
            Ok(())
        });
        assert!(!put, "the file went into the open game");
        assert_eq!(out, Err(t!("net-why-stopped")));
        assert_eq!(when_free(&(), || Ok(1)), Ok(1), "nothing holds it: it goes in");
    }

    /// A loader that moves the game and does not go in holds the rest of its batch back, and says which: the queue counts
    /// them as not done, so «Не получилось» is true and «Повторить» tries them again (it tried the loader alone, and the
    /// mods of the move never went in).
    #[test]
    fn a_loader_that_fails_holds_the_rest_back() {
        let root = crate::testkit::temp("net-loader-held");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/a.jar"), b"jar").unwrap();
        let rest = Fix::Backup(root.join("mods/a.jar"));
        // No loader by that name: it cannot go in (and no launcher's file is touched).
        let job = Job { root: root.clone(), p: Profile { mc: "1.0".into(), ..Default::default() }, stamp: "s".into(), what: changes::What::Change, fixes: vec![Fix::Loader { version: "1".into(), mc: "2.0".into() }, rest.clone()] };
        let told = Mutex::new(Vec::new());
        let ran = run(&job, &Shared::default(), &|f, r| told.lock().unwrap().push((f.clone(), r.is_ok())));
        assert_eq!(ran.held, [rest], "the rest, said");
        assert_eq!(ran.failed, 2);
        assert!(matches!(told.lock().unwrap().as_slice(), [(Fix::Loader { .. }, false)]), "only the loader was tried");
        assert!(root.join("mods/a.jar").is_file(), "the rest not done");
        let _ = fs::remove_dir_all(&root);
    }

    /// The worlds are copied before the game moves: one that could not be leaves the loader, the mods and the worlds after
    /// it alone, and leaves nothing to undo. Tried again, only what is not made yet is made.
    #[test]
    fn a_world_not_copied_stops_the_move() {
        let root = crate::testkit::game_folder("move-copies");
        for w in ["Остров", "Проба"] {
            crate::testkit::world(&root, w, "26.3", 5, 3000);
        }
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/a.jar"), b"jar").unwrap();
        let copy = |w: &str| Fix::CopyWorld { world: w.into() };
        let (loader, jar) = (Fix::Loader { version: "1".into(), mc: "2.0".into() }, Fix::Backup(root.join("mods/a.jar")));
        let go = |stamp: &str, fixes: Vec<Fix>| {
            let job = Job { root: root.clone(), p: Profile { mc: "1.0".into(), ..Default::default() }, stamp: stamp.into(), what: changes::What::Change, fixes };
            let told = Mutex::new(Vec::new());
            let ran = run(&job, &Shared::default(), &|f, r| told.lock().unwrap().push((f.clone(), r.is_ok())));
            (ran, told.into_inner().unwrap())
        };
        let (ran, told) = go("a", vec![jar.clone(), loader.clone(), copy("Остров"), copy("Нет такого"), copy("Проба")]);
        assert_eq!(told, [(copy("Остров"), true), (copy("Нет такого"), false)]);
        assert_eq!(ran.held, [copy("Проба"), loader.clone(), jar.clone()], "not tried, so said");
        assert_eq!((ran.failed, ran.changed), (4, false));
        assert!(root.join("mods/a.jar").is_file() && !changes::backup_dir(&root).join("a").exists());
        assert_eq!(fs::read_dir(root.join("backups")).unwrap().count(), 1);
        // Once every copy is made, the move goes on: to the loader, which does not go here (no such one).
        let (ran, told) = go("b", vec![copy("Проба"), loader.clone(), jar.clone()]);
        assert_eq!(told, [(copy("Проба"), true), (loader, false)]);
        assert_eq!(ran.held, [jar]);
        assert_eq!(fs::read_dir(root.join("backups")).unwrap().count(), 2);
        // Copies alone change nothing: no entry in the history.
        let (ran, _) = go("c", vec![copy("Остров")]);
        assert!(ran.failed == 0 && !ran.changed && changes::batches(&root).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    /// A file from a pack that cannot go in (the version it replaces is gone) leaves no half copy in `mods`.
    #[test]
    fn a_failed_extract_leaves_nothing() {
        let root = crate::testkit::temp("net-extract");
        let pack = root.join("received");
        use sha1::{Digest, Sha1};
        let hash = format!("{:x}", Sha1::digest(b"jar"));
        let entry = format!("{hash}/fine-1.2.jar");
        fs::create_dir_all(pack.join(hash)).unwrap();
        fs::write(pack.join(&entry), b"jar").unwrap();
        let fix = Fix::Extract { pack: pack.clone(), entry: entry.clone(), kind: Kind::Mod, old: Some(root.join("mods/fine-1.0.jar")) };
        assert!(apply(&fix, &root, &Profile::default(), "t", &Default::default()).is_err());
        assert_eq!(fs::read_dir(root.join("mods")).unwrap().count(), 0, "a .part was left");
        let ok = Fix::Extract { pack, entry: entry.clone(), kind: Kind::Mod, old: None };
        assert!(apply(&ok, &root, &Profile::default(), "t", &Default::default()).is_ok());
        assert!(root.join("mods/fine-1.2.jar").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    /// A mod from someone else that the antivirus finds a threat in does not go in, nothing of it is left in `mods`, and
    /// the version it was to replace stays; a plain one goes in. The standard test file (EICAR: harmless, but every
    /// antivirus takes it for a threat) is made only here, in a temporary folder, and the antivirus says so in a notice
    /// of its own. Windows with an antivirus on; run with `--ignored`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn the_antivirus_keeps_a_threat_out() {
        let root = crate::testkit::temp("net-danger");
        let from = root.join("from");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/fine-1.0.jar"), b"old").unwrap();
        // Two halves, the second backwards: the tests' own exe holds no test file.
        let tail: String = std::hint::black_box("*H+H$!ELIF-TSET-SURIVITNA-DRADNATS-RACIE").chars().rev().collect();
        let test = format!("{}{tail}", std::hint::black_box(r"X5O!P%@AP[4\PZX54(P^)7CC)7}$"));
        crate::testkit::zip(&from.join("fine-1.2.jar"), &[("fabric.mod.json", "{}"), ("a/A.class", &test)]);
        let fix = Fix::Foreign { pack: from.clone(), entry: "fine-1.2.jar".into(), kind: Kind::Mod, old: Some(root.join("mods/fine-1.0.jar")) };
        let e = apply(&fix, &root, &Profile::default(), "t", &Default::default()).err().unwrap_or_default();
        assert_eq!(danger_in(&fix, &e).as_deref(), Some("fine-1.2.jar"), "{e}");
        let left: Vec<String> = fs::read_dir(root.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(left, ["fine-1.0.jar"], "the old one stays, and no .part is left");
        crate::testkit::zip(&from.join("ok.jar"), &[("fabric.mod.json", "{}")]);
        let fine = Fix::Foreign { pack: from, entry: "ok.jar".into(), kind: Kind::Mod, old: None };
        assert!(apply(&fine, &root, &Profile::default(), "t", &Default::default()).is_ok() && root.join("mods/ok.jar").is_file());
        let _ = fs::remove_dir_all(&root);
        assert!(!root.exists(), "nothing of the test file is left");
    }

    /// An update's new file goes in place of the old one, which goes to the backup with another file that had the new
    /// name; undone, both come back. When the old file cannot be moved (another program holds it), the download is
    /// not left in `mods` (the list told it as a stray «.x.jar.part»); when the new one cannot be put in, the old one
    /// comes back.
    #[cfg(windows)]
    #[test]
    fn an_update_is_whole_or_nothing() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("net-swap");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        let (old, tmp) = (mods.join("x-1.jar"), mods.join(".x-2.jar.part"));
        let files = || -> Vec<String> {
            let mut v: Vec<String> = fs::read_dir(&mods).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            v.sort();
            v
        };
        fs::write(&old, b"one").unwrap();
        fs::write(&tmp, b"two").unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&old).unwrap();
        assert!(swap(&root, Kind::Mod, &old, &tmp, "x-2.jar", None, "a").is_err());
        drop(held);
        assert_eq!(files(), ["x-1.jar"], "no .part left");

        fs::write(&tmp, b"two").unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&tmp).unwrap();
        assert!(swap(&root, Kind::Mod, &old, &tmp, "x-2.jar", None, "b").is_err());
        drop(held);
        assert!(old.is_file(), "the old one is back");
        let _ = fs::remove_file(&tmp);

        fs::write(&tmp, b"two").unwrap();
        fs::write(mods.join("x-2.jar"), b"other").unwrap();
        let steps = swap(&root, Kind::Mod, &old, &tmp, "x-2.jar", None, "c").unwrap();
        assert_eq!(files(), ["x-2.jar"]);
        assert_eq!(fs::read(mods.join("x-2.jar")).unwrap(), b"two");
        changes::write_journal(&root, "c", &steps);
        changes::restore(&root, &changes::backup_dir(&root).join("c"), "d").unwrap();
        assert_eq!(files(), ["x-1.jar", "x-2.jar"]);
        assert_eq!(fs::read(mods.join("x-2.jar")).unwrap(), b"other", "the file that had the new name is back");
        let _ = fs::remove_dir_all(&root);
    }

    /// A file put in anew (from a friend's pack, say) under a name that is there in another case: on Windows it is the
    /// same name, so the one there goes to the backup, and the undo brings it back spelled as it was.
    #[test]
    fn a_new_file_over_one_in_another_case() {
        for prism in [true, false] {
            let root = crate::testkit::temp("place-case").join("minecraft");
            let mods = root.join("mods");
            fs::create_dir_all(&mods).unwrap();
            if prism {
                fs::write(root.with_file_name("mmc-pack.json"), "{}").unwrap();
            }
            fs::write(mods.join("Lib.jar"), "old").unwrap();
            fs::write(root.join("x.part"), "new").unwrap();
            let steps = place(&root, Kind::Mod, &root.join("x.part"), "lib.jar", None, "a").unwrap();
            let both = ["Lib.jar", "lib.jar"];
            assert_eq!(crate::testkit::names(&mods), if crate::testkit::one_case(&root) { &both[1..] } else { &both[..] }, "Prism: {prism}");
            assert_eq!(fs::read(mods.join("lib.jar")).unwrap(), b"new");
            changes::write_journal(&root, "a", &steps);
            changes::restore(&root, &changes::backup_dir(&root).join("a"), "b").unwrap();
            assert_eq!(crate::testkit::names(&mods), ["Lib.jar"], "Prism: {prism}");
            assert_eq!(fs::read(mods.join("Lib.jar")).unwrap(), b"old");
        }
    }

    /// A mod switched off and updated (its row's «Обновить», the ticked ones' «Обновить») stays off: it used to come
    /// in as «x-2.jar», switched on without a word. Undone, the old one comes back off.
    #[test]
    fn an_update_keeps_a_mod_off() {
        let root = crate::testkit::temp("net-swap-off");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        let (old, tmp) = (mods.join("x-1.jar.disabled"), mods.join(".x-2.jar.part"));
        fs::write(&old, b"one").unwrap();
        fs::write(&tmp, b"two").unwrap();
        let steps = swap(&root, Kind::Mod, &old, &tmp, "x-2.jar", None, "a").unwrap();
        assert!(mods.join("x-2.jar.disabled").is_file() && !mods.join("x-2.jar").exists());
        let r = crate::game::scan::scan_local(&root, &Profile::default());
        assert!(r.items.iter().all(|it| !it.enabled), "{:?}", r.items.iter().map(|i| &i.file).collect::<Vec<_>>());
        changes::write_journal(&root, "a", &steps);
        changes::restore(&root, &changes::backup_dir(&root).join("a"), "b").unwrap();
        let left: Vec<String> = fs::read_dir(&mods).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(left, ["x-1.jar.disabled"]);
        let _ = fs::remove_dir_all(&root);
    }

    /// The log names a mod as the check of the game knows it, and a file it does not know by the file.
    #[test]
    fn the_log_says_the_mods_name() {
        let root = crate::testkit::temp("net-names");
        fs::create_dir_all(root.join("mods")).unwrap();
        let (jar, other) = (root.join("mods/appleskin-fabric-3.0.6.jar"), root.join("mods/odd.jar"));
        fs::write(&jar, b"jar").unwrap();
        fs::write(&other, b"jar").unwrap();
        let mut it = Item { path: jar.clone(), ..Default::default() };
        it.local.name = "AppleSkin".into();
        let shared = Shared::of(&[it]);
        let log = |fix: Fix| apply(&fix, &root, &Profile::default(), "t", &shared).unwrap().log;
        assert_eq!(log(Fix::Toggle { kind: Kind::Mod, path: jar, on: false }), t!("net-disabled", name = "AppleSkin"));
        assert_eq!(log(Fix::Disable(other)), t!("net-disabled", name = "odd.jar"));
        let _ = fs::remove_dir_all(&root);
    }

    /// What comes from Modrinth goes by its title there, a mod from elsewhere by the name inside its file, and what is
    /// switched on after it by the same name; never by the file's.
    #[test]
    fn new_files_are_named() {
        let root = crate::testkit::game_folder("net-new-names");
        let from = root.join("from");
        fs::write(root.join("pack.part"), b"pack").unwrap();
        fs::write(root.join("options.txt"), "resourcePacks:[]\nincompatibleResourcePacks:[]\n").unwrap();
        crate::testkit::zip(&from.join("bal-3.1.jar"), &[("fabric.mod.json", r#"{"id":"bal","name":"Balm","version":"3.1"}"#)]);
        let shared = Shared::default().knowing(HashMap::from([("PaCk1234".to_string(), "Fresh Animations".to_string())]));
        let pack = Remote { project: "PaCk1234".into(), file: "FreshAnimations_v1.9.zip".into(), ..Default::default() };
        let name = shared.name(&pack);
        assert_eq!(shared.name(&Remote { project: "other".into(), ..pack.clone() }), pack.file, "not told: its file, no code");
        let done = shared.place(&root, Kind::Pack, &root.join("pack.part"), (&pack.file, &name), None, "t").unwrap();
        assert_eq!(done.log, t!("net-installed", files = "Fresh Animations"));
        let log = |fix: Fix| apply(&fix, &root, &Profile::default(), "t", &shared).unwrap().log;
        assert_eq!(log(Fix::On { kind: Kind::Pack, file: pack.file.clone() }), t!("net-enabled", name = "Fresh Animations"));
        assert_eq!(log(Fix::Extract { pack: from, entry: "bal-3.1.jar".into(), kind: Kind::Mod, old: None }), t!("net-installed", files = "Balm"));
        let _ = fs::remove_dir_all(&root);
    }

    /// What a mod or a pack needs and did not get: by its title and in words, whatever kind of file it is; a project
    /// with no title known is not said by its code.
    #[test]
    fn what_did_not_come_is_named() {
        crate::i18n::set("ru");
        let said = |title: Option<&str>, error: &str| t!("net-dep-failed", error = unmet(title.map(String::from), error));
        let p = crate::testkit::fabric_game();
        assert_eq!(said(Some("Sodium"), &crate::net::modrinth::no_version(None, &p)), " (не вышло поставить то, что для этого нужно, — Sodium: на Modrinth нет версии для игры 26.3)");
        let down = said(None, "http status: 503");
        assert!(down.contains(&crate::net::say("http status: 503", "Modrinth")) && !down.contains("503"), "{down}");
        for lang in crate::i18n::LANGS {
            let text = fs::read_to_string(format!("i18n/{}/net.ftl", lang.code)).unwrap();
            let line = text.lines().find(|l| l.starts_with("net-dep-failed")).unwrap().to_lowercase();
            assert!(!["мод", "mod", "모드", "模组"].iter().any(|w| line.contains(w)), "{line}");
        }
    }

    /// Real network, temp folder: a game switch from 26.3 to 1.21.11 (any other version goes the same way).
    /// Fabric for that game in the launcher, the profile's name following and its memory kept; Fabric API
    /// updated to its version for that game; a mod that rules that game out switched off. Then all undone at once.
    #[test]
    #[ignore]
    fn game_switch_and_undo() {
        let root = crate::testkit::temp("switch");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        let old = "fabric-loader-0.20.1-26.3";
        let profiles = json!({"profiles": {"fabric-loader-26.3": {"lastVersionId": old, "name": "fabric-loader-26.3", "javaArgs": "-Xmx6G", "type": "custom"}}, "version": 3});
        fs::write(root.join("launcher_profiles.json"), profiles.to_string()).unwrap();
        let p = Profile { id: old.into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let api = versions("fabric-api", Kind::Mod, &p).unwrap().remove(0);
        fs::rename(download(&api, &root, &(), "").unwrap(), mods.join(&api.file)).unwrap();
        crate::testkit::zip(&mods.join("only263.jar"), &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"only263","version":"1.0","depends":{"minecraft":"~26.3"}}"#)]);

        let mut r = crate::game::scan::scan_local(&root, &p);
        lookup(&mut r.items, &p, "release").unwrap();
        let mc = "1.21.11";
        let plan = crate::game::checks::plan_by_pages(&r, mc, &readiness(&r.items, &p, mc).unwrap());
        assert_eq!((plan.update.len(), plan.off.len()), (1, 1), "{plan:?}");
        let loader = loader_latest("fabric", mc).unwrap();
        let mut fixes = vec![Fix::Loader { version: loader.clone(), mc: mc.into() }];
        fixes.extend(plan.update.iter().map(|(i, v)| Fix::Update { kind: Kind::Mod, old: r.items[*i].path.clone(), new: v.clone() }));
        fixes.extend(plan.off.iter().map(|&i| Fix::Disable(r.items[i].path.clone())));
        let steps: Vec<Undo> = fixes.iter().flat_map(|f| apply(f, &root, &p, "s", &Default::default()).unwrap().steps).collect();
        changes::write_journal(&root, "s", &steps);

        let launcher = || -> Value { serde_json::from_slice(&fs::read(root.join("launcher_profiles.json")).unwrap()).unwrap() };
        let files = || -> Vec<String> {
            let mut v: Vec<String> = fs::read_dir(&mods).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            v.sort();
            v
        };
        let new = format!("fabric-loader-{loader}-{mc}");
        let prof = launcher()["profiles"]["fabric-loader-26.3"].clone();
        assert_eq!((prof["lastVersionId"].as_str(), prof["name"].as_str(), prof["javaArgs"].as_str()), (Some(new.as_str()), Some("fabric-loader-1.21.11"), Some("-Xmx6G")));
        assert!(crate::game::scan::profiles(&root).0.iter().any(|x| x.mc == mc && x.loader == "fabric" && x.loader_ver == loader));
        let mut want = vec![plan.update[0].1.file.clone(), "only263.jar.disabled".to_string()];
        want.sort();
        assert_eq!(files(), want);

        apply(&Fix::Restore(changes::backup_dir(&root).join("s")), &root, &p, "u", &Default::default()).unwrap();
        let prof = launcher()["profiles"]["fabric-loader-26.3"].clone();
        assert_eq!((prof["lastVersionId"].as_str(), prof["name"].as_str()), (Some(old), Some("fabric-loader-26.3")));
        let mut want = vec![api.file.clone(), "only263.jar".to_string()];
        want.sort();
        assert_eq!(files(), want);
        let _ = fs::remove_dir_all(&root);
    }

    /// Real network, temp folder: put an older Fabric API in, find its update, update it, install Cloth Config,
    /// then undo the whole batch. Run with `cargo test --release -- --ignored`.
    #[test]
    #[ignore]
    fn update_install_backup() {
        let root = crate::testkit::temp("update-install");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        let p = Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let all = get(&format!("/project/fabric-api/version?loaders={}&game_versions={}", q(json!(["fabric"])), q(json!(["26.3"]))));
        let old = remote(&all.unwrap()[1], None).unwrap();
        fs::rename(download(&old, &root, &(), "").unwrap(), mods.join(&old.file)).unwrap();

        let mut r = crate::game::scan::scan_local(&root, &p);
        lookup(&mut r.items, &p, "alpha").unwrap();
        let it = &r.items[0];
        assert_eq!(it.current.as_ref().map(|c| c.version.as_str()), Some(old.version.as_str()));
        let new = it.update.clone().expect("an update for the older Fabric API");
        assert!(!new.sha512.is_empty() && new.size > 0);
        let mut steps = apply(&Fix::Update { kind: Kind::Mod, old: it.path.clone(), new: new.clone() }, &root, &p, "t", &Default::default()).unwrap().steps;
        assert!(mods.join(&new.file).exists());
        assert!(root.join("modivi/backup/t/mods").join(&old.file).exists());

        let found = resolve(&["cloth-config".to_string()]);
        let (project, _) = found.get("cloth-config").expect("cloth-config on Modrinth");
        steps.extend(apply(&Fix::Install { project: project.clone(), kind: Kind::Mod, have: vec!["P7dR8mSH".into()], version: None }, &root, &p, "t", &Default::default()).unwrap().steps);
        assert_eq!(fs::read_dir(&mods).unwrap().count(), 2);

        changes::write_journal(&root, "t", &steps);
        apply(&Fix::Restore(root.join("modivi/backup/t")), &root, &p, "u", &Default::default()).unwrap();
        let left: Vec<String> = fs::read_dir(&mods).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(left, vec![old.file.clone()]);
        let _ = fs::remove_dir_all(&root);
    }

    /// The game's two lists of resource packs go together, as its own start leaves them: one made for another version is
    /// in both while it is on, and in neither once it is off; an update to a file that fits, and «Вернуть», change the
    /// second list too. Where the game's version is not known, it stays as it is.
    #[test]
    fn a_pack_of_another_format_stays_on() {
        let root = crate::testkit::game_folder("packs-agreed");
        let p = crate::testkit::fabric_game();
        let meta = |says: &str| format!(r#"{{"pack":{{"description":"",{says}}}}}"#);
        let (old, new) = (meta(r#""pack_format":15"#), meta(r#""min_format":69,"max_format":99"#));
        let packs = root.join("resourcepacks");
        crate::testkit::zip(&packs.join("Old.zip"), &[("pack.mcmeta", &old)]);
        crate::testkit::zip(&packs.join("New.zip"), &[("pack.mcmeta", &new)]);
        crate::testkit::zip(&root.join("from/Old-2.zip"), &[("pack.mcmeta", &new)]);
        let game = p.game_jar(&root);
        crate::testkit::zip(&game, &[("version.json", r#"{"pack_version":{"resource_major":90,"resource_minor":0,"data_major":100}}"#)]);
        let lists = |on: &str, agreed: &str| format!("version:4556\r\nresourcePacks:[{on}]\r\nlang:ru_ru\r\nincompatibleResourcePacks:[{agreed}]\r\n");
        let options = || fs::read_to_string(root.join("options.txt")).unwrap();
        let put = |text: &str| fs::write(root.join("options.txt"), text).unwrap();
        let go = |stamp: &str, fix: Fix| {
            let job = Job { root: root.clone(), p: p.clone(), stamp: stamp.into(), what: changes::What::Change, fixes: vec![fix] };
            assert_eq!(run(&job, &Shared::default(), &|_, r| assert!(r.is_ok(), "{r:?}")).failed, 0);
        };
        let toggle = |file: &str, on: bool| Fix::Toggle { kind: Kind::Pack, path: packs.join(file), on };
        let back = |stamp: &str| Fix::Restore(changes::backup_dir(&root).join(stamp));

        put(&lists(r#""vanilla""#, ""));
        go("a", toggle("Old.zip", true));
        assert_eq!(options(), lists(r#""vanilla","file/Old.zip""#, r#""file/Old.zip""#));
        go("b", toggle("New.zip", true));
        assert_eq!(options(), lists(r#""vanilla","file/Old.zip","file/New.zip""#, r#""file/Old.zip""#), "one that fits is in the first alone");
        go("c", toggle("Old.zip", false));
        assert_eq!(options(), lists(r#""vanilla","file/New.zip""#, ""));

        // On already, and not agreed to: it keeps its place among the others («Оставить включённым»).
        put(&lists(r#""file/Old.zip","file/New.zip""#, r#""file/Other.zip""#));
        go("d", toggle("Old.zip", true));
        let both = lists(r#""file/Old.zip","file/New.zip""#, r#""file/Other.zip","file/Old.zip""#);
        assert_eq!(options(), both);

        // The newer file fits: left on the second list, the game would not take it at its next start. Back again, and
        // back once more.
        let updated = lists(r#""file/Old-2.zip","file/New.zip""#, r#""file/Other.zip""#);
        go("e", Fix::Extract { pack: root.join("from"), entry: "Old-2.zip".into(), kind: Kind::Pack, old: Some(packs.join("Old.zip")) });
        assert_eq!(options(), updated);
        go("f", back("e"));
        assert_eq!(options(), both);
        go("g", back("f"));
        assert_eq!(options(), updated);

        // Put in and switched on by one change: its undo gives both lists back.
        put(&lists(r#""vanilla""#, ""));
        crate::testkit::zip(&root.join("from/Third.zip"), &[("pack.mcmeta", &old)]);
        let two = vec![Fix::Extract { pack: root.join("from"), entry: "Third.zip".into(), kind: Kind::Pack, old: None }, Fix::On { kind: Kind::Pack, file: "Third.zip".into() }];
        let job = Job { root: root.clone(), p: p.clone(), stamp: "h".into(), what: changes::What::Change, fixes: two };
        assert_eq!(run(&job, &Shared::default(), &|_, _| ()).failed, 0);
        assert_eq!(options(), lists(r#""vanilla","file/Third.zip""#, r#""file/Third.zip""#));
        go("i", back("h"));
        assert_eq!(options(), lists(r#""vanilla""#, ""));
        assert!(!packs.join("Third.zip").exists());

        // No second list yet: it is added. No game to ask: nothing is said of it.
        put("resourcePacks:[]\n");
        crate::testkit::zip(&packs.join("Old.zip"), &[("pack.mcmeta", &old)]);
        go("j", toggle("Old.zip", true));
        assert_eq!(options(), "resourcePacks:[\"file/Old.zip\"]\nincompatibleResourcePacks:[\"file/Old.zip\"]\n");
        fs::remove_file(&game).unwrap();
        put(&lists("", ""));
        go("k", toggle("Old.zip", true));
        assert_eq!(options(), lists(r#""file/Old.zip""#, ""));
        put(&lists(r#""file/New.zip""#, r#""file/New.zip""#));
        go("l", toggle("New.zip", true));
        assert_eq!(options(), lists(r#""file/New.zip""#, r#""file/New.zip""#));
        let _ = fs::remove_dir_all(&root);
    }

    /// Each project is downloaded once; the loader goes first, mods side by side, the rest one by one; without
    /// the loader the mods, or the whole move of the game, wait.
    #[test]
    fn a_batch_in_order() {
        let get = |project: &str| Fix::Install { project: project.into(), kind: Kind::Mod, have: Vec::new(), version: None };
        let loader = |mc: &str| Fix::Loader { version: "0.20.1".into(), mc: mc.into() };
        let pack = Fix::Toggle { kind: Kind::Pack, path: "pack.zip".into(), on: true };
        let shader = Fix::Get { kind: Kind::Shader, new: Remote::default() };
        let p = plan(vec![get("a"), pack, loader("26.3"), get("a"), shader, get("b")], "26.3", true);
        assert_eq!(p.fixes.len(), 5);
        assert_eq!((p.first, p.parallel, p.serial, p.stop), (vec![2], vec![0, 4], vec![1, 3], true), "the mods may be made for that loader");
        assert!(!plan(vec![Fix::Get { kind: Kind::Shader, new: Remote::default() }, loader("26.3")], "26.3", true).stop, "a shader is not");
        assert!(plan(vec![get("a"), loader("26.4")], "26.3", true).stop, "to another game version");
        assert!(plan(vec![loader("26.3")], "26.3", false).stop, "into a game not set up yet");
        assert!(!plan(vec![get("a")], "26.4", false).stop, "no loader: nothing to wait for");
    }

    #[test]
    fn a_partial_restore_and_the_next_fix_share_one_reverse_journal() {
        let root = crate::testkit::game_folder("partial-restore-run");
        let dir = changes::backup_dir(&root);
        fs::create_dir_all(dir.join("one/mods")).unwrap();
        fs::write(dir.join("one/mods/a.jar"), "old").unwrap();
        fs::write(root.join("mods"), "blocked").unwrap();
        fs::write(root.join("created.txt"), "first").unwrap();
        changes::write_journal(&root, "one", &[
            Undo { dir: "mods".into(), old: Some("a.jar".into()), ..Default::default() },
            Undo { new: Some("created.txt".into()), ..Default::default() },
        ]);
        fs::write(root.join("other.txt"), "before").unwrap();
        changes::write_journal(&root, "two", &[changes::write(&root, &root.join("other.txt"), "after", "two").unwrap()]);
        let job = Job { root: root.clone(), p: Profile::default(), stamp: "reverse".into(), what: changes::What::Undo,
            fixes: vec![Fix::Restore(dir.join("one")), Fix::Restore(dir.join("two"))] };
        let ran = run(&job, &Shared::default(), &|_, _| ());
        assert!(ran.changed && ran.failed == 1 && !ran.journal_failed);
        assert_eq!(changes::batch(&dir.join("reverse")).unwrap().steps.len(), 2);
        assert_eq!(changes::batch(&dir.join("one")).unwrap().steps.len(), 1);
        assert_eq!(fs::read(root.join("other.txt")).unwrap(), b"before");
        changes::restore(&root, &dir.join("reverse"), "again").unwrap();
        assert_eq!(fs::read(root.join("created.txt")).unwrap(), b"first");
        assert_eq!(fs::read(root.join("other.txt")).unwrap(), b"after");
    }

    #[test]
    fn failed_publication_is_visible_without_repeating_a_completed_edit() {
        use crate::queue::{Applied, Event, Game, Queue};
        for final_only in [false, true] {
            let root = crate::testkit::game_folder("journal-fallback");
            let dir = changes::backup_dir(&root).join("job");
            let block = || {
                for name in ["journal.json.part", "recovery.json.part"] {
                    fs::create_dir_all(dir.join(name)).unwrap();
                }
            };
            fs::write(root.join("options.txt"), "old").unwrap();
            fs::write(root.join("second.txt"), "old").unwrap();
            let fixes: Vec<_> = ["options.txt", "second.txt"].map(|n| Fix::edit(&root.join(n), "old", "new".into())).into();
            let job = Job { root: root.clone(), p: Profile::default(), stamp: "job".into(), what: changes::What::Change, fixes: fixes.clone() };
            let mut q = Queue::new(None);
            let id = q.push("demo".to_string().into(), Game { root: root.clone(), p: Profile::default(), at: None, name: "demo".into() }, fixes, (vec![], false));
            let q = Mutex::new(q);
            let ran = run(&job, &Shared::default(), &|f, r| {
                assert!(r.is_ok());
                let mut queue = q.lock().unwrap();
                queue.on(Event::Tried(id, Box::new(f.clone()), true));
                if queue.get(id).unwrap().done.len() == if final_only { 2 } else { 1 } { block(); }
            });
            assert!(ran.changed && ran.journal_failed && ran.failed == 1);
            let mut q = q.into_inner().unwrap();
            q.on(Event::Applied(id, Applied { journal_failed: true, failed: 1, batch: Some(dir.clone()), ..Default::default() }));
            q.on(Event::Checked(id));
            assert!(q.get(id).unwrap().failed() > 0 && !q.retry(id));
            assert_eq!(changes::batch(&dir).unwrap().steps.len(), 2);
            changes::restore(&root, &dir, "back").unwrap();
            assert_eq!(fs::read(root.join("options.txt")).unwrap(), b"old");
            assert_eq!(fs::read(root.join("second.txt")).unwrap(), b"old");
        }
    }

    #[test]
    fn unavailable_journal_stops_the_edit_before_it_changes_a_file() {
        for blocked in ["journal.json.part", "journal.json"] {
            let root = crate::testkit::game_folder("journal-first");
            let path = root.join("config/demo.toml");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "value = 1").unwrap();
            fs::create_dir_all(changes::backup_dir(&root).join("job").join(blocked)).unwrap();
            let job = Job {
                root, p: Profile::default(), stamp: "job".into(), what: changes::What::Change,
                fixes: vec![Fix::edit(&path, "value = 1", "value = 2".into())],
            };
            let ran = run(&job, &Shared::default(), &|_, r| assert!(r.is_err()));
            assert!(!ran.changed && ran.failed == 1);
            assert_eq!(fs::read(path).unwrap(), b"value = 1");
        }
    }

    /// A batch cut short after one of its two fixes: the journal already has that fix's step (so «Вернуть» undoes it)
    /// and the other fix as left to do; a batch that ran to its end has a plain journal.
    #[test]
    fn the_journal_follows_the_batch() {
        let root = crate::testkit::temp("net-running-journal");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join("a.jar"), b"a").unwrap();
        fs::write(mods.join("b.jar"), b"b").unwrap();
        // The second fix stops the batch before it starts, as Modivi closing would.
        struct StopAfterOne(std::sync::atomic::AtomicBool);
        impl Watch for StopAfterOne {
            fn stopped(&self) -> bool {
                self.0.swap(true, std::sync::atomic::Ordering::SeqCst)
            }
        }
        let job = |stamp: &str| Job { root: root.clone(), p: Profile::default(), stamp: stamp.into(), what: changes::What::Change, fixes: vec![Fix::Backup(mods.join("a.jar")), Fix::Backup(mods.join("b.jar"))] };
        let shared = Shared::default().watched(Arc::new(StopAfterOne(Default::default())));
        // Read while it runs: the journal of the first fix, written before the second was looked at.
        let first = Job { fixes: vec![Fix::Backup(mods.join("a.jar"))], ..job("s") };
        let mut steps = Vec::new();
        let left = serde_json::json!({ "profile": "", "fixes": [Fix::Backup(mods.join("b.jar"))] });
        steps.push(changes::backup(&root, &mods.join("a.jar"), "s").unwrap());
        changes::write_journal_running(&root, &first.stamp, first.what, &steps, &left).unwrap();
        let b = changes::batch(&changes::backup_dir(&root).join("s")).unwrap();
        assert!(b.unfinished && b.steps.len() == 1);
        let (_, l) = changes::left_over(&root).expect("what is left");
        assert_eq!(serde_json::from_value::<Vec<Fix>>(l["fixes"].clone()).unwrap(), [Fix::Backup(mods.join("b.jar"))]);
        changes::forget_left(&b.path);
        assert!(changes::left_over(&root).is_none() && changes::batch(&b.path).unwrap().unfinished, "still told as cut short");
        // A whole run: one fix done, the second stopped; the journal at its end is plain.
        fs::write(mods.join("a.jar"), b"a").unwrap();
        let ran = run(&job("t"), &shared, &|_, _| ());
        assert!(ran.changed && ran.failed == 0);
        let b = changes::batch(&changes::backup_dir(&root).join("t")).unwrap();
        assert!(!b.unfinished && b.steps.len() == 1, "{:?}", b.steps);
        assert!(mods.join("b.jar").is_file(), "stopped before the second");
        let _ = fs::remove_dir_all(&root);
    }

    /// A fix that fails because the batch was stopped meanwhile (a download broken off by «Остановить» or Modivi
    /// closing) is not told as failed: it stays among what is left.
    #[test]
    fn a_stopped_fix_is_not_failed() {
        let root = crate::testkit::temp("net-stopped-fix");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join("a.jar"), b"a").unwrap();
        // Stopped after the second fix began: it fails (its file is not there), as a download broken off would.
        struct StopsDuringSecond(std::sync::atomic::AtomicUsize);
        impl Watch for StopsDuringSecond {
            fn stopped(&self) -> bool {
                self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 2
            }
        }
        let shared = Shared::default().watched(Arc::new(StopsDuringSecond(Default::default())));
        let job = Job { root: root.clone(), p: Profile::default(), stamp: "s".into(), what: changes::What::Change, fixes: vec![Fix::Backup(mods.join("a.jar")), Fix::Backup(mods.join("none.jar"))] };
        let told = Mutex::new(Vec::new());
        let ran = run(&job, &shared, &|f, r| told.lock().unwrap().push((f.clone(), r.is_ok())));
        assert_eq!(ran.failed, 0);
        assert_eq!(told.into_inner().unwrap(), [(Fix::Backup(mods.join("a.jar")), true)], "the stopped one is not told");
        let _ = fs::remove_dir_all(&root);
    }

    /// Two batches of the same second get folders of their own, in order: both can be undone.
    #[test]
    fn two_batches_of_one_second() {
        let root = crate::testkit::temp("net-stamp");
        let first = stamp_in(&root);
        let jar = root.join("mods/a.jar");
        fs::create_dir_all(jar.parent().unwrap()).unwrap();
        fs::write(&jar, b"a").unwrap();
        changes::write_journal(&root, &first, &[changes::backup(&root, &jar, &first).unwrap()]);
        let second = stamp_in(&root);
        assert!(second != first && !changes::backup_dir(&root).join(&second).exists(), "{first} {second}");
        assert!(second > first, "sorted after it: {first} {second}");
        let _ = fs::remove_dir_all(&root);
    }

    /// A project one fix of the batch took is not put in again by another: no request, no download, no second
    /// «.part» of the same file.
    #[test]
    fn a_batch_puts_a_project_in_once() {
        let root = crate::testkit::temp("net-once");
        let shared = Shared::default();
        assert!(shared.take("AANobbMI"));
        let fix = Fix::Install { project: "AANobbMI".into(), kind: Kind::Mod, have: vec![], version: None };
        let done = apply(&fix, &root, &crate::testkit::fabric_game(), "t", &shared).unwrap();
        assert!(done.steps.is_empty() && done.log == t!("net-already"));
        assert!(!root.join("mods").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// Real network: two mods that need Sodium, put in at once as a batch does (Iris and Sodium Extra, six at a time),
    /// bring one Sodium, whole, and nothing half downloaded is left.
    #[test]
    #[ignore]
    fn two_mods_share_a_library() {
        let root = crate::testkit::temp("net-share-lib");
        let p = crate::testkit::fabric_game();
        let shared = Shared::default();
        let fixes = ["YL57xq9U", "PtjYWJkn"].map(|project| Fix::Install { project: project.into(), kind: Kind::Mod, have: vec![], version: None });
        let done = crate::net::each(&fixes, 6, |f| apply(f, &root, &p, "t", &shared));
        assert!(done.iter().all(|d| d.is_ok()), "{:?}", done.iter().map(|d| d.as_ref().map(|d| d.log.clone())).collect::<Vec<_>>());
        let files: Vec<String> = fs::read_dir(root.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect();
        assert_eq!(files.iter().filter(|f| f.starts_with("sodium-fabric")).count(), 1, "{files:?}");
        assert!(!files.iter().any(|f| f.ends_with(".part")), "{files:?}");
        assert!(!root.join("modivi/backup/t").exists(), "nothing went to the backup: {files:?}");
        let _ = fs::remove_dir_all(&root);
    }

    /// Installing Iris also installs Sodium, which it requires.
    #[test]
    #[ignore]
    fn install_brings_dependencies() {
        let root = crate::testkit::temp("deps");
        let p = Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let done = apply(&Fix::Install { project: "iris".into(), kind: Kind::Mod, have: vec![], version: None }, &root, &p, "x", &Default::default()).unwrap();
        let files: Vec<String> = fs::read_dir(root.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect();
        assert!(files.iter().any(|f| f.contains("iris")) && files.iter().any(|f| f.contains("sodium")), "{files:?} / {}", done.log);
        assert!(done.log.contains("Iris") && done.log.contains("Sodium") && !done.log.contains(".jar"), "by their titles: {}", done.log);
        let _ = fs::remove_dir_all(&root);
    }
}
