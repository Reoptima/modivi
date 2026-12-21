//! What Modivi knows about a game folder once it is read: the files (mods, packs, shaders, datapacks) with what
//! they say and what Modrinth says of them, the problems found, the game itself (`Profile`) and the whole `Report`.

use crate::apply::Fix;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Mod,
    Pack,
    Shader,
    Datapack, // lives inside a world: saves/<world>/datapacks
    Plugin,   // a plugin of a Paper, Spigot or Purpur server (`own_server::plugins`)
}

impl Kind {
    pub fn dir(self) -> &'static str {
        match self {
            Kind::Mod => "mods",
            Kind::Pack => "resourcepacks",
            Kind::Shader => "shaderpacks",
            Kind::Datapack => "datapacks",
            Kind::Plugin => "plugins",
        }
    }

    /// The game-folder kinds (datapacks live inside worlds, so they are not one of them).
    pub fn from_dir(dir: &str) -> Option<Kind> {
        [Kind::Mod, Kind::Pack, Kind::Shader].into_iter().find(|k| k.dir() == dir)
    }
}

/// One dependency rule from mod metadata: mod `id`, version must match one of `any` (empty = any).
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Dep {
    pub id: String,
    pub any: Vec<String>,
}

/// What a file says about itself. Cached by path + size + mtime, so unchanged files are not re-read.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Local {
    pub size: u64,
    pub mtime: u64,
    pub sha1: String,
    pub loaders: Vec<String>, // metadata found inside: fabric, quilt, neoforge, forge
    pub maven: bool,          // dependency ranges use Forge's Maven syntax
    pub id: String,
    pub name: String,
    pub version: String,
    pub env: String,
    pub provides: Vec<(String, String)>, // ids this jar makes available, nested jars included
    pub depends: Vec<Dep>,
    pub breaks: Vec<Dep>,
    pub conflicts: Vec<Dep>,
    pub mixins: Vec<String>,
    pub packages: Vec<String>, // java package prefixes, to recognise the mod in stack traces
    pub content: Vec<String>,  // folders under assets/ and data/: the namespaces its things may live under
    pub things: Vec<String>,   // those of them with blocks, items or creatures of their own
    pub formats: Option<((u32, u32), (u32, u32))>, // resource pack: supported format range
    #[serde(skip)]
    pub busy: bool, // incomplete read, never a verdict about the file
    pub problem: String,
    pub description: String,
    pub authors: Vec<String>,
    pub license: String,
    pub links: Vec<(super::jar::Link, String)>, // (kind, url) from the mod's own metadata
    pub parent: String,               // Mod Menu "parent": the mod this one belongs to
    pub library: bool,                // Mod Menu "library" badge
    pub optional: Vec<String>,        // ids from "recommends" / "suggests"
}

/// What Modrinth says about the project a file belongs to. Kept on disk for when Modrinth does not answer
/// (`modrinth::remember`); a field added later is read as empty from an older file.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub title: String,
    pub slug: String,
    pub description: String,
    pub categories: Vec<String>,
    pub client: String,
    pub server: String,
    pub downloads: u64,
    pub author: String, // the organization, or whoever uploaded the version
    pub icon: String,
    pub issues: String, // where the authors take reports of problems (often a GitHub issue page)
    // For abandoned mods (care.rs): when the project last changed, whether it has a version for the game checked,
    // and whether its authors archived it.
    pub updated: String,
    pub has_game: bool,
    pub archived: bool,
}

/// A file as Modrinth knows it (kept on disk the same way as `Project`).
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Remote {
    pub project: String,
    pub version_id: String,
    pub version: String,
    pub name: String,    // the version's own name: a variant says itself in it ("Sildur's Vibrant Shaders 2.02 Lite")
    pub channel: String, // release, beta, alpha
    pub date: String,
    pub url: String,
    pub file: String,
    pub sha1: String,
    pub sha512: String,
    pub size: u64,
    pub changelog: String,
    pub incompatible: Vec<String>, // project ids
}

#[derive(Clone, Debug, Default)]
pub struct Item {
    pub kind: Kind,
    pub path: PathBuf,
    pub file: String,
    pub enabled: bool,
    pub local: Local,
    pub project: Option<Project>,
    pub current: Option<Remote>,
    pub update: Option<Remote>,
    pub previous: Option<Box<Remote>>, // explicit choice only, never an automatic update
    // A newer version none of whose files is the variant installed (Sildur's Lite): not offered as an update, which
    // would switch the variant; the versions window opens on it, and a variant is picked by hand.
    pub other_variant: Option<Remote>,
    pub library: bool, // set by `relations`
    pub world: String, // datapacks: the world they belong to
}

impl Item {
    pub fn name(&self) -> &str {
        if !self.local.name.is_empty() {
            &self.local.name
        } else if let Some(p) = self.project.as_ref().filter(|p| !p.title.is_empty()) {
            &p.title
        } else {
            self.file.trim_end_matches(".zip").trim_end_matches(".jar")
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    Error,
    Warn,
    Info,
}

/// A fix the user can tick on or off before it runs. `group` is a heading; choices with the same one go together.
#[derive(Clone, Debug)]
pub struct Choice {
    pub group: &'static str,
    pub text: String,
    pub more: String, // more to read under the line, such as a changelog
    pub fix: Fix,
    pub on: bool,
    pub look: Option<Look>, // the mod it is, shown as the lists show it; None: the line `text` alone
}

/// A mod in a list of what goes in, as the lists of mods show it: its picture (an address, "" for its first letter),
/// its name, its version or what happens to it ("с 1.0 до 1.1"), and what it does (Modrinth's words, as «Мои моды»
/// shows them; "" when not known).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub icon: String,
    pub name: String,
    pub version: String,
    pub about: String,
    pub letter: String, // the mod's own name, when `name` is a line about it («Выключить «Create»»): its first letter
}

impl Look {
    /// A mod of the game as its list shows it, with `version` beside its name.
    pub fn of(it: &Item, version: String) -> Look {
        let p = it.project.as_ref();
        Look { icon: p.map(|p| p.icon.clone()).unwrap_or_default(), name: it.name().to_string(), version, about: p.map(|p| p.description.clone()).unwrap_or_default(), letter: String::new() }
    }
}

/// Stable while simulating one replacement in place. Names, translations and fixes may change.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    File(usize),
    Missing(usize, String),
    Version(usize, String),
    Pair(&'static str, usize, usize, String),
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub cause: Option<Cause>,
    pub level: Level,
    pub text: String,
    pub fix: Option<(String, Fix)>,
    pub link: Option<String>, // a page to look at in the browser, next to the fix (only https://)
    pub site: Option<String>, // the loader whose own site `link` is; None: the mod's page
    pub off: bool,            // `fix` only switches the mod off: Modivi cannot mend this itself
}

/// The page a mod's own file points to, to see where it comes from: its homepage, else its sources.
/// Only plain https:// addresses: the file is not trusted, so nothing else is ever opened.
pub fn mod_page(l: &Local) -> Option<String> {
    let safe = |u: &str| u.starts_with("https://") && u.len() > 8 && u.len() <= 300 && !u.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"');
    [super::jar::Link::Site, super::jar::Link::Sources].iter().find_map(|want| l.links.iter().find(|(label, u)| label == want && safe(u)).map(|(_, u)| u.clone()))
}

/// A mod's settings file (`config/`): which mod it belongs to, and where it is broken, if it is.
#[derive(Clone, Debug)]
pub struct Config {
    pub before: Option<[u8; 20]>, // bytes of the broken file when the check saw it
    pub path: PathBuf,
    pub rel: String,          // from `config/`: "sodium-options.json", "xaero/minimap.toml"
    pub owner: Option<usize>, // the mod, by item index
    pub broken: Option<crate::game::config::Broken>,
    pub good: Option<String>, // for a broken one: its last good text, if Modivi kept one
}

/// A launcher version folder: what game version and loader it starts.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    /// A provisional row in the official launcher list, pending a choice in the game picker.
    pub unconfirmed: bool,
    pub id: String,
    pub mc: String,
    pub loader: String,
    pub loader_ver: String,
    /// Whose game: "" for the official launcher's, else another launcher's (`others::PRISM`, `MODRINTH`), which
    /// chooses the loader and the memory itself; `SERVER` for a server's folder («Свой сервер»).
    pub launcher: String,
    pub jar: Option<PathBuf>, // the game's jar, when it is not in the game folder's "versions"
    /// An installation of the official launcher with a game folder of its own («Папка игры»): its key in the
    /// launcher's list. Empty for the versions that play in the launcher's own folder.
    pub install: String,
    /// The official launcher's folder (its versions and list of installations) when it is not the game folder: an
    /// installation with a game folder of its own.
    pub launcher_dir: Option<PathBuf>,
}

/// `Profile::launcher` of a server's folder: no launcher starts it, and its loader comes from the loader's own
/// installer for servers.
pub const SERVER: &str = "server";

impl Profile {
    /// Loader support comes from the archive metadata, never the file name. Keep files with
    /// no declared loader available for independent diagnoses (broken archives, OptiFine).
    pub fn accepts(&self, it: &Item) -> bool {
        self.loader.is_empty() || it.local.loaders.is_empty() || it.local.loaders.iter().any(|l| runs_on(l, &self.loader))
    }

    /// The official launcher's game: Modivi may put in loaders and set the memory in its files.
    pub fn official(&self) -> bool {
        self.launcher.is_empty()
    }

    /// Where the official launcher keeps its versions and its list of installations: the game folder itself, unless
    /// the installation has a game folder of its own.
    pub fn launcher_home(&self, root: &Path) -> PathBuf {
        self.launcher_dir.clone().unwrap_or_else(|| root.to_path_buf())
    }

    /// A server's folder, not a game: mods only for the game are what is wrong there.
    pub fn server(&self) -> bool {
        self.launcher == SERVER
    }

    /// The game's own jar: where another launcher keeps it (`jar`), else in the game folder's "versions".
    pub fn game_jar(&self, root: &Path) -> PathBuf {
        self.jar.clone().unwrap_or_else(|| root.join("versions").join(&self.mc).join(format!("{}.jar", self.mc)))
    }

    pub fn label(&self) -> String {
        match self.loader.as_str() {
            "fabric" | "quilt" | "forge" | "neoforge" => t!("scan-profile", mc = &self.mc, loader = loader_name(&self.loader), version = &self.loader_ver),
            _ => t!("scan-profile-plain", mc = &self.mc),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub(crate) disabled: Option<std::sync::Arc<super::enable::Inputs>>,
    pub profile: Profile,
    pub items: Vec<Item>,
    pub issues: Vec<Issue>,
    pub(crate) problem_rows: std::sync::OnceLock<Vec<Vec<usize>>>,
    pub crashes: Vec<crate::game::crash::Group>, // filled by `full_scan`
    pub crashes_at: crate::game::crash::Stamp,   // the crash files as they were when `crashes` was read from them
    pub pack_format: Option<(u32, u32)>,
    pub java: Option<u32>,
    pub stray: Vec<(Kind, PathBuf)>,
    pub nested: Vec<(PathBuf, usize)>, // folders inside `mods` with mods in them: the game does not look there

    pub missing_packs: Vec<String>,
    pub overlaps: Vec<(usize, usize, usize)>, // (higher pack, lower pack, files covered)
    pub worlds: Vec<crate::world::mods::World>,    // what each world remembers about mods
    pub online: Option<String>,               // None: not asked yet, "": ok, else the error
    pub remembered: Option<u64>,              // Modrinth did not answer: when it said what the list shows
    pub ms: u128,
    // Links between enabled mods, by item index (filled by `relations`):
    pub requires: Vec<Vec<usize>>,  // mods this one needs
    pub needed_by: Vec<Vec<usize>>, // mods that need or use this one
    pub parent: Vec<Option<usize>>, // the main mod this one is an add-on for
    pub series: Vec<Option<String>>, // the family a file's name puts it in, when two files of its kind share it
    pub copy_of: Vec<Option<usize>>, // a spare copy: the newer copy of the same mod
    pub marks: HashMap<String, bool>, // the user's own choice: mod id -> is a library
    pub pins: crate::game::care::Pins,      // files the user pinned, and the updates held back for them
    pub channel: String,             // which updates to offer: release, beta or alpha
    pub data_format: Option<(u32, u32)>,
    pub loader_latest: Option<String>, // newest stable version of the mod loader for this game version
    pub gone: Vec<Gone>,               // mods Modrinth knew before and does not now
    pub configs: Vec<Config>,          // the mods' settings files (filled by `full_scan`)
}

impl Report {
    /// Build once per report. The virtualized list need not walk every issue for every row.
    pub fn problems(&self, index: usize) -> impl Iterator<Item = &Issue> {
        let by_file = self.problem_rows.get_or_init(|| {
            let mut rows = vec![Vec::<usize>::new(); self.items.len()];
            let paths: HashMap<_, _> = self.items.iter().enumerate().map(|(i, it)| (&it.path, i)).collect();
            for (n, issue) in self.issues.iter().enumerate().filter(|(_, issue)| issue.level != Level::Info) {
                let mut mark = |i: usize| {
                    if let Some(row) = rows.get_mut(i) && row.last() != Some(&n) {
                        row.push(n);
                    }
                };
                match &issue.cause {
                    Some(Cause::Missing(i, _) | Cause::Version(i, _) | Cause::File(i)) => mark(*i),
                    Some(Cause::Pair(kind, i, j, _)) => {
                        mark(*i);
                        if *kind != "duplicate" { mark(*j); }
                    }
                    None => {}
                }
                match issue.fix.as_ref().map(|(_, f)| f) {
                    Some(Fix::Enable(req)) => {
                        if let Some(&lib) = paths.get(&req.path) {
                            mark(lib);
                            // A single verified library can supply several missing IDs.
                            for (j, it) in self.items.iter().enumerate().filter(|(_, it)| it.enabled && it.kind == Kind::Mod && self.profile.accepts(it)) {
                                if it.local.depends.iter().any(|d| self.items[lib].local.provides.iter().any(|(id, _)| id == &d.id)
                                    && !self.requires.get(j).into_iter().flatten().any(|&k| self.items[k].local.provides.iter().any(|(id, _)| id == &d.id))) {
                                    mark(j);
                                }
                            }
                        }
                    }
                    Some(Fix::Backup(path) | Fix::Toggle { path, .. } | Fix::Update { old: path, .. }) if issue.cause.is_none() => {
                        if let Some(&i) = paths.get(path) { mark(i); }
                    }
                    _ => {}
                }
            }
            rows
        });
        by_file.get(index).into_iter().flatten().filter_map(|&n| self.issues.get(n))
    }

    /// A disabled copy cannot stand in for the requested download. Keep other
    /// projects in the list so a transitive dependency cannot silently enable them.
    pub fn have_for_install(&self, project: &str) -> Vec<String> {
        self.items.iter().filter_map(|it| {
            let id = &it.current.as_ref()?.project;
            (it.kind != Kind::Mod || self.profile.accepts(it) && (it.enabled || id != project)).then(|| id.clone())
        }).collect()
    }

    /// With no known game loader, do not treat mutually exclusive builds as one installed set.
    pub fn ambiguous_loader(&self) -> bool {
        self.profile.unconfirmed || self.profile.loader.is_empty() && !["fabric", "quilt", "forge", "neoforge"].iter().any(|loader| {
            self.items.iter().filter(|it| it.enabled && it.kind == Kind::Mod && !it.local.loaders.is_empty())
                .all(|it| it.local.loaders.iter().any(|l| runs_on(l, loader)))
        })
    }

    pub fn busy_mod(&self) -> Option<&Item> {
        self.items.iter().find(|it| it.kind == Kind::Mod && it.enabled && it.local.busy)
    }

    /// A first look after a change knows nothing Modrinth said yet. Until the full report comes (a second or so), it
    /// keeps what the last full one learned for the very same files and problems: otherwise a problem's button and
    /// «Исправить всё» blink away, and libraries count as mods in the menu, for just that second.
    pub fn keep_from(&mut self, old: &Report) {
        for it in &mut self.items {
            let Some(o) = old.items.iter().find(|o| o.path == it.path && o.local.sha1 == it.local.sha1) else { continue };
            if it.project.is_none() {
                (it.project, it.current, it.update) = (o.project.clone(), o.current.clone(), o.update.clone());
                it.other_variant.clone_from(&o.other_variant);
            }
            // The player's own mark decides by itself, and may have just changed.
            if !self.marks.contains_key(&mark_key(it)) {
                it.library |= o.library;
            }
        }
        for i in self.issues.iter_mut().filter(|i| i.fix.is_none()) {
            if let Some(o) = old.issues.iter().find(|o| o.text == i.text) {
                i.fix.clone_from(&o.fix);
            }
        }
    }
}

/// A mod file Modrinth recognised before and does not any more (see `modrinth::vanished`).
#[derive(Clone, Debug)]
pub struct Gone {
    pub path: PathBuf,
    pub project_gone: bool,    // the whole project is gone, not only this version
    pub other: Option<Remote>, // a version of the same project for this game, to put in instead
}

pub fn is_library(it: &Item) -> bool {
    it.library
}

/// A mod only for the game, not for a server: Modrinth says servers do not run it, or the mod says so itself. It
/// stays out of a server's mods (`share::pack::server_folder`), and on a server it is a problem (`checks`).
pub fn client_only(it: &Item) -> bool {
    it.project.as_ref().is_some_and(|p| p.server == "unsupported") || it.local.env == "client"
}

/// A mod only for a server: Modrinth says the game does not run it, or the mod says so itself.
pub fn server_only(it: &Item) -> bool {
    it.project.as_ref().is_some_and(|p| p.client == "unsupported") || it.local.env == "server"
}

/// What a manual mark is stored under: the mod id, which survives updates (the file name does not).
pub fn mark_key(it: &Item) -> String {
    if it.local.id.is_empty() { it.file.clone() } else { it.local.id.clone() }
}

/// The loader as a thing one updates: "Fabric Loader", "Quilt Loader", "NeoForge", "Forge".
pub fn loader_title(l: &str) -> String {
    match l {
        "fabric" | "quilt" => format!("{} Loader", loader_name(l)),
        _ => loader_name(l).to_string(),
    }
}

/// Does a mod made for `mod_loader` run on a game with `game_loader`? Quilt runs Fabric's mods too.
pub fn runs_on(mod_loader: &str, game_loader: &str) -> bool {
    mod_loader == game_loader || (game_loader == "quilt" && mod_loader == "fabric")
}

pub fn loader_name(l: &str) -> &str {
    match l {
        "fabric" => "Fabric",
        "quilt" => "Quilt",
        "forge" => "Forge",
        "neoforge" => "NeoForge",
        "" => ts!("scan-loader-none"),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::item;

    /// A first look keeps what the full report before it learned for the same files and problems, and nothing for a
    /// file that changed or a mark the player set.
    #[test]
    fn first_look_keeps_what_modrinth_said() {
        let file = |sha: &str| item("mods/a.jar", Local { sha1: sha.into(), id: "a".into(), ..Default::default() });
        let fix = Fix::Install { project: "balm".into(), kind: Kind::Mod, have: Vec::new(), version: None };
        let issue = |fix: Option<(String, Fix)>| Issue { cause: None, level: Level::Error, text: "needs balm".into(), fix, link: None, site: None, off: false };
        let mut old = Report { items: vec![Item { library: true, project: Some(Project::default()), ..file("1") }], issues: vec![issue(Some(("Скачать".into(), fix)))], ..Default::default() };
        let first = |sha: &str| Report { items: vec![file(sha)], issues: vec![issue(None)], ..Default::default() };
        let mut same = first("1");
        same.keep_from(&old);
        assert!(same.items[0].library && same.items[0].project.is_some() && same.issues[0].fix.is_some());
        let mut changed = first("2");
        changed.keep_from(&old);
        assert!(!changed.items[0].library && changed.items[0].project.is_none());
        let mut marked = first("1");
        marked.marks.insert("a".into(), false);
        marked.keep_from(&old);
        assert!(!marked.items[0].library);
        old.issues[0].text = "something else".into();
        let mut other = first("1");
        other.keep_from(&old);
        assert!(other.issues[0].fix.is_none());
    }
}
