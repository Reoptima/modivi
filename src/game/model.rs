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

/// What a mod asks of the others, in the lists of `Local` of the same names.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub depends: Vec<Dep>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bounds: Vec<Dep>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub breaks: Vec<Dep>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<Dep>,
}

/// A mod for Forge or NeoForge packed inside a file, that has rules of its own.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    pub version: String,
    pub rules: Rules,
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
    pub formats: super::jar::Formats, // resource pack, datapack: the formats it is for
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
    pub bounds: Vec<Dep>,             // Forge, NeoForge: those of `optional` it takes only in some versions
    pub read_for: String,             // the loader it was read for (`Profile::reader`), when another would read otherwise
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unread: Vec<String>, // jars packed inside that were not read: what they give is not known
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>, // Forge, NeoForge: they check the rules of the mods packed inside too (`Item::packed`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classes: Option<String>, // of a version read from afar that other mods here use: the classes it has (`classes::note`)
    #[serde(skip)]
    pub at: Option<PathBuf>, // of a file that is not in the game yet: where it lies
}

impl Local {
    /// What the file needs, whichever of the mods packed inside the loader takes.
    pub fn all_needs(&self) -> impl Iterator<Item = &Dep> {
        self.depends.iter().chain(self.parts.iter().flat_map(|p| &p.rules.depends))
    }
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
    pub required: Vec<String>,     // the same
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exact: Vec<(String, String)>, // of the required, those in one version only: project id, version id
    // For Prism Launcher's record of the file (`launcher::prism`); in lists kept from before it, empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub optional: Vec<String>, // project ids
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub embedded: Vec<String>, // the same
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub games: Vec<String>, // the game versions it is for
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loaders: Vec<String>, // as Modrinth names them: "fabric", "minecraft" (a resource pack), "iris"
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
    pub unasked: bool, // a first look with what the report before learned (`keep_from`), and that one had no such file
    pub world: String, // datapacks: the world they belong to
    pub bridged: bool, // a mod for Fabric that Sinytra Connector loads on this game's loader (`amend::apply`)
    pub packed: Rules, // of the mods packed inside that the loader loads: they hold as the file's own (`amend::apply`)
}

impl Item {
    /// The version its update has of the mod `id`, as the files write it: Modrinth's page often calls it otherwise
    /// ("mc1.21.1-0.8.15-fabric" is 0.8.15), and how is told by the version here. None: not known.
    pub fn next_version(&self, id: &str) -> Option<&str> {
        let new = self.update.as_ref().map(|u| u.version.as_str()).filter(|_| self.local.id == id)?;
        let (page, file) = (self.current.as_ref()?.version.as_str(), self.local.version.as_str());
        if page == file {
            return Some(new);
        }
        let number = file.split('+').next().filter(|n| !n.is_empty())?;
        let (before, after) = page.rsplit_once(number)?;
        new.strip_prefix(before)?.strip_suffix(after)
    }

    /// The mods the file needs, those packed inside it too.
    pub fn needs(&self) -> impl DoubleEndedIterator<Item = &Dep> {
        self.local.depends.iter().chain(&self.packed.depends)
    }

    /// Those it can do without, but takes only in some versions.
    pub fn bounds(&self) -> impl Iterator<Item = &Dep> {
        self.local.bounds.iter().chain(&self.packed.bounds)
    }

    /// Those it does not work with.
    pub fn breaks(&self) -> impl Iterator<Item = &Dep> {
        self.local.breaks.iter().chain(&self.packed.breaks)
    }

    /// Those its author advises against.
    pub fn conflicts(&self) -> impl Iterator<Item = &Dep> {
        self.local.conflicts.iter().chain(&self.packed.conflicts)
    }

    pub fn name(&self) -> &str {
        if !self.local.name.is_empty() {
            &self.local.name
        } else if let Some(p) = self.project.as_ref().filter(|p| !p.title.is_empty()) {
            &p.title
        } else {
            self.file.trim_end_matches(".zip").trim_end_matches(".jar")
        }
    }

    /// What a mod is known by from one version to the next: its id, or its file where it has none.
    pub fn id(&self) -> String {
        if self.local.id.is_empty() { self.file.clone() } else { self.local.id.clone() }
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
    /// Who says it («breaks», «conflicts», «modrinth», «duplicate»), of which other. «conflicts» is only a note: the
    /// loader warns of it and starts the game.
    Pair(&'static str, usize, usize, String),
    Unfit(Unfit, usize), // it does not belong in this game
    Note(Note, usize), // nothing to mend; the item it is about (`Folder`: which of `Report::nested`; `Loader`: 0)
}

/// Why a file does not belong in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unfit {
    Loader, // made for another loader
    Pack,   // a resource pack made for another game version, which the game switches off
    Client, // a mod for the game alone, on a server
}

/// The version of a mod that is lacking which its button brings: the one that suits the most of those that need it
/// (`causes::settle`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Suit {
    pub version_id: String,
    pub version: String,    // as its page names it
    pub gives: Vec<String>, // as its file does
}

impl Suit {
    /// Whether it is one `d` takes; None: that cannot be told.
    pub fn takes(&self, d: &Dep, maven: bool) -> Option<bool> {
        let all: Vec<_> = self.gives.iter().map(|v| crate::game::version::allows(d, v, maven)).collect();
        if all.contains(&Some(true)) { Some(true) } else if all.contains(&None) { None } else { Some(false) }
    }
}

/// What a note is about: its group and its words in «Просто к сведению» (`screens/notes.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Note {
    Unused,             // a library no mod needs
    Unknown,            // not from Modrinth
    Old(i64),           // whole years without a change
    Archived,
    Folder,             // mods in a folder inside `mods`
    Loader,             // a newer one is out
    Format,             // a pack switched off, made for another game version
    Over(usize, usize), // a pack over another: how many pictures, and which it covers
    Server,             // a mod for the other side alone, not loaded here: for servers, or on a server for the game
    Clash(usize),       // its author, or the other's, advises against having both (`Issue::note`)
    Stray,              // a text or a file of the system's own in a folder of the game's (which of `Report::stray`)
    Gone,               // a pack chosen in the game whose file is not there (which of `Report::missing_packs`)
}

impl Cause {
    /// The same cause in another report, where the item `i` is at `at[i]`; None: a file of it is not there.
    fn moved(&self, at: &[Option<usize>]) -> Option<Cause> {
        let at = |i: usize| at.get(i).copied().flatten();
        Some(match self {
            Cause::File(i) => Cause::File(at(*i)?),
            Cause::Missing(i, id) => Cause::Missing(at(*i)?, id.clone()),
            Cause::Version(i, id) => Cause::Version(at(*i)?, id.clone()),
            Cause::Pair(by, i, j, id) => Cause::Pair(by, at(*i)?, at(*j)?, id.clone()),
            Cause::Unfit(why, i) => Cause::Unfit(*why, at(*i)?),
            Cause::Note(Note::Folder | Note::Loader | Note::Stray | Note::Gone, _) => self.clone(),
            Cause::Note(Note::Over(n, other), i) => Cause::Note(Note::Over(*n, at(*other)?), at(*i)?),
            Cause::Note(note, i) => Cause::Note(*note, at(*i)?),
        })
    }
}

/// A loader's own site, where its installer is downloaded to be run by hand.
#[derive(Clone, Debug)]
pub struct Site {
    pub loader: String, // as it calls itself
    pub server: bool,   // for a server's folder: the installer has an option of its own for it
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub cause: Option<Cause>,
    pub level: Level,
    pub text: String,
    pub fix: Option<(String, Fix)>,
    pub link: Option<String>, // a page to look at in the browser, next to the fix (only https://)
    pub site: Option<Site>,   // the loader whose own site `link` is; None: the mod's page
    // `fix` only switches the mod off, or takes it out where an earlier version may mend it: Modivi cannot mend this
    // itself, so the player presses it on its own card.
    pub off: bool,
}

impl Issue {
    /// Two mods that do not work together, as one of them or Modrinth says: who says it, and of whom. An earlier version
    /// of either may mend it (`rollback::suggest`).
    pub fn clash(&self) -> Option<(usize, usize)> {
        match self.cause {
            Some(Cause::Pair("breaks" | "conflicts" | "modrinth", a, b, _)) => Some((a, b)),
            _ => None,
        }
    }

    /// What kind of note it is, and the item it is about (see `Note`); None: a problem.
    pub fn note(&self, items: &[Item]) -> Option<(Note, usize)> {
        match (&self.cause, &self.fix) {
            (Some(Cause::Note(note, at)), _) => Some((*note, *at)),
            // Of the two, the one its button takes out.
            (Some(Cause::Pair("conflicts", a, b, _)), Some((_, Fix::Backup(path)))) if self.level == Level::Info => {
                let (it, other) = if items.get(*a).is_some_and(|i| &i.path == path) { (*a, *b) } else { (*b, *a) };
                Some((Note::Clash(other), it))
            }
            _ => None,
        }
    }

    /// Worth a word before a change that would bring it: a problem, or two mods whose author advises against having
    /// both. Once they are in, that is only a note.
    pub fn warns(&self) -> bool {
        self.level != Level::Info || self.clash().is_some()
    }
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
    /// Known to have no mod loader. Not told by an empty `loader` alone: that is a loader Modivi does not know, too.
    #[serde(default)]
    pub no_loader: bool,
    /// Fabric or Quilt is written in this version's own file, or stands right under it as the installer left it: a
    /// newer one can be put in there, with the rest of the file as it is.
    #[serde(default)]
    pub loader_here: bool,
}

/// `Profile::launcher` of a server's folder: no launcher starts it, and its loader comes from the loader's own
/// installer for servers.
pub const SERVER: &str = "server";

impl Profile {
    /// Loader support comes from the archive metadata, never the file name. Keep files with
    /// no declared loader available for independent diagnoses (broken archives, OptiFine).
    pub fn accepts(&self, it: &Item) -> bool {
        self.loader.is_empty() || it.bridged || it.local.loaders.is_empty() || it.local.loaders.iter().any(|l| runs_on(l, &self.loader))
    }

    /// Whether the game runs mods made for `loader`, as Modrinth calls it. NeoForge for 1.20.1 is still Forge inside
    /// (`reader`), and most of its mods have only a build for Forge there.
    pub fn runs(&self, loader: &str) -> bool {
        runs_on(loader, &self.loader) || loader == "forge" && self.reads() == "neoforge 1.20.1"
    }

    /// For whom a mod's jar is read (`jar::read_mod`): the loader (`reads`), and " server" after it in a server's folder,
    /// where what a mod says of the game alone is passed by, as elsewhere what it says of servers.
    pub fn reader(&self) -> &'static str {
        match (self.reads(), self.server()) {
            ("fabric", true) => "fabric server",
            ("quilt", true) => "quilt server",
            ("forge", true) => "forge server",
            ("neoforge", true) => "neoforge server",
            ("neoforge 1.20.1", true) => "neoforge 1.20.1 server",
            ("neoforge 1.20.4", true) => "neoforge 1.20.4 server",
            (loader, _) => loader,
        }
    }

    /// Whether the game's loader (or the server's) does not load this mod, as one for the other side: then it needs
    /// nothing, is in nobody's way and gives nothing to others. NeoForge, and Forge before it had such a word, load a mod
    /// for the game alone on a server too.
    pub fn skips(&self, m: &Local) -> bool {
        let told = match self.loader.as_str() {
            "fabric" | "quilt" => true,
            "forge" => crate::game::version::knows_client_only(&self.loader_ver),
            _ => false,
        };
        if self.server() { told && m.env == "client" } else { m.env == "server" }
    }

    /// Whose description of a mod this game's loader reads, as one jar may be for several. NeoForge went on with Forge's
    /// file up to 1.20.4, and for 1.20.1 it was still Forge by its name too.
    pub fn reads(&self) -> &'static str {
        let before = |mc| !self.mc.is_empty() && crate::game::version::cmp_ver(&self.mc, mc).is_lt();
        match self.loader.as_str() {
            "fabric" => "fabric",
            "quilt" => "quilt",
            "forge" => "forge",
            "neoforge" if before("1.20.2") => "neoforge 1.20.1",
            "neoforge" if before("1.20.5") => "neoforge 1.20.4",
            "neoforge" => "neoforge",
            _ => "",
        }
    }

    /// A game known to have no mod loader: it starts without the mods, whatever lies in their folder.
    pub fn plain(&self) -> bool {
        self.no_loader && self.loader.is_empty() && !self.unconfirmed && !self.mc.is_empty()
    }

    /// Forge for the games up to 1.12. A mod there need not describe itself: Forge finds it by its classes, and the
    /// `mcmod.info` most have is only for show (`JarDiscoverer` in Forge). Modivi only shows it too, so of such a jar it
    /// knows neither the id nor what it needs, and does not call it no mod.
    pub fn old_forge(&self) -> bool {
        self.loader == "forge" && crate::game::version::cmp_ver(&self.mc, "1.13").is_lt()
    }

    /// A whole jar without a description, which this game may load all the same (`old_forge`).
    pub fn untold(&self, m: &Local) -> bool {
        self.old_forge() && m.loaders.is_empty() && m.problem.is_empty()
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
            _ if self.mc.is_empty() => t!("pages-state-missing"), // no game at all
            _ => t!("scan-profile-plain", mc = &self.mc),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub(crate) disabled: Option<std::sync::Arc<super::enable::Inputs>>,
    pub(crate) amends: super::amend::Amends, // what this game changes in what the mods say of themselves
    pub profile: Profile,
    pub items: Vec<Item>,
    pub files: Option<u64>, // the files it was read from, as they were then (`scan::mark`)
    pub issues: Vec<Issue>,
    pub(crate) problem_rows: std::sync::OnceLock<Vec<Vec<usize>>>,
    pub crashes: Vec<crate::game::crash::Group>, // filled by `full_scan`
    pub crashes_at: crate::game::crash::Stamp,   // the crash files as they were when `crashes` was read from them
    pub pack_format: Option<(u32, u32)>,
    pub java: Option<u32>,
    pub stray: Vec<(Kind, PathBuf)>,
    pub nested: Vec<(PathBuf, usize)>, // folders inside `mods` with mods in them: the game does not look there

    pub missing_packs: Vec<String>,
    pub agreed: Vec<String>, // resource packs of another format the player agreed to in the game itself
    pub overlaps: Vec<(usize, usize, usize)>, // (higher pack, lower pack, files covered)
    pub worlds: Vec<crate::world::mods::World>,    // what each world remembers about mods
    pub online: Option<String>,               // None: not asked yet, "": ok, else the error
    pub kept: Option<String>,                 // a first look (`online` is None) with what the report before learned: its `told`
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
    pub missing_titles: HashMap<String, String>, // mod ids the mods need and nothing here has: their titles on Modrinth
    pub not_out: std::collections::HashSet<String>, // those of them with no version there that would do here (`together`, `causes`)
    pub(crate) suits: HashMap<String, Suit>, // and the version of the others that would (`causes`)
    pub configs: Vec<Config>,          // the mods' settings files (filled by `full_scan`)
    pub(crate) ahead: Option<super::ahead::Count>, // which updates go in, once that is counted (`screens::ahead`)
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
                    Some(Cause::Missing(i, _) | Cause::Version(i, _) | Cause::File(i) | Cause::Unfit(_, i)) => mark(*i),
                    Some(Cause::Pair(kind, i, j, _)) => {
                        mark(*i);
                        if *kind != "duplicate" { mark(*j); }
                    }
                    Some(Cause::Note(..)) | None => {}
                }
                match issue.fix.as_ref().map(|(_, f)| f) {
                    Some(Fix::Enable(req)) => {
                        if let Some(&lib) = paths.get(&req.path) {
                            mark(lib);
                            // A single verified library can supply several missing IDs.
                            for (j, it) in self.items.iter().enumerate().filter(|(_, it)| it.enabled && it.kind == Kind::Mod && self.profile.accepts(it)) {
                                if it.needs().any(|d| self.items[lib].local.provides.iter().any(|(id, _)| id == &d.id)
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

    /// How Modrinth answered: now, or (a first look) when the report before asked.
    pub fn told(&self) -> Option<&str> {
        self.online.as_deref().or(self.kept.as_deref())
    }

    /// Modrinth did answer about this file: what it does not know of it, it does not know.
    pub fn asked(&self, it: &Item) -> bool {
        self.told() == Some("") && !it.unasked
    }

    /// A first look after a change knows nothing Modrinth said yet. Until the full report comes (a second or so), it
    /// keeps what the last full one learned for the very same files and problems: otherwise a problem's button and
    /// «Исправить всё» blink away, half of the notes go and come back, and libraries count as mods in the menu, for
    /// just that second.
    pub fn keep_from(&mut self, old: &Report) {
        // Each file's place in the old report, if it is the very same one.
        let same: Vec<Option<usize>> = self.items.iter().map(|it| old.items.iter().position(|o| o.path == it.path && o.local.sha1 == it.local.sha1)).collect();
        for (it, o) in self.items.iter_mut().zip(&same) {
            let Some(o) = o.map(|o| &old.items[o]) else {
                it.unasked = true;
                continue;
            };
            it.unasked = o.unasked;
            if it.project.is_none() {
                (it.project, it.current, it.update) = (o.project.clone(), o.current.clone(), o.update.clone());
                (it.previous, it.other_variant) = (o.previous.clone(), o.other_variant.clone());
            }
        }
        // Checked again with that: the names as Modrinth has them, its libraries, its notes and incompatibilities.
        self.kept = old.told().map(String::from);
        self.remembered = old.remembered;
        self.loader_latest = old.loader_latest.clone();
        self.ahead = old.ahead.clone(); // each update's own: those of new files are not in it
        self.gone = old.gone.iter().filter(|g| self.items.iter().zip(&same).any(|(it, o)| o.is_some() && it.path == g.path)).cloned().collect();
        self.missing_titles = old.missing_titles.clone();
        (self.not_out, self.suits) = (old.not_out.clone(), old.suits.clone());
        super::scan::relations(self);
        self.issues = super::checks::check(self, &HashMap::new()).0;
        self.problem_rows.take();
        for n in 0..self.issues.len() {
            let i = &self.issues[n];
            if let Some((a, b)) = i.clash().filter(|_| i.level != Level::Info) {
                // Its button is right as it is, the other mod's file may be a new one. What was learned of it: whether
                // an earlier version mends it, or that there is none.
                let found = [a, b].iter().any(|&x| self.items[x].previous.is_some());
                let off = found || old.issues.iter().find(|o| o.text == i.text).is_none_or(|o| o.off);
                self.issues[n].off = off;
            } else if i.fix.is_none() || i.off {
                let cause = i.cause.as_ref().map(|c| c.moved(&same));
                let was = old.issues.iter().find(|o| match &cause {
                    Some(c) => c.is_some() && *c == o.cause,
                    None => o.cause.is_none() && o.text == i.text,
                });
                let Some((o, (label, fix))) = was.filter(|o| !o.off).and_then(|o| Some((o, o.fix.as_ref()?))) else { continue };
                let fix = match fix {
                    Fix::Install { project, kind, version, .. } => Fix::Install { project: project.clone(), kind: *kind, have: self.have_for_install(project), version: version.clone() },
                    Fix::Loader { .. } => fix.clone(),
                    Fix::Update { old: path, .. } if same.iter().flatten().any(|&x| &old.items[x].path == path) => fix.clone(),
                    _ => continue,
                };
                // The words go with the button: without it, a loader is to be got from its site.
                let (text, label) = (o.text.clone(), label.clone());
                let i = &mut self.issues[n];
                (i.text, i.fix, i.off) = (text, Some((label, fix)), false);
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
/// stays out of a server's mods (`share::pack::server_folder`), and on a server it is a problem, or a note where the
/// loader leaves it out by itself (`Profile::skips`, `checks`).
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

/// The name Fabric's and Quilt's installers give a version of the game with their loader: "fabric-loader-0.20.1-26.3".
pub fn installer_id(loader: &str, version: &str, mc: &str) -> String {
    format!("{loader}-loader-{version}-{mc}")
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

    /// A first look keeps what the full report before it learned for the same files, the notes that come of it too, and
    /// nothing for a file that changed or a mark the player set.
    #[test]
    fn first_look_keeps_what_modrinth_said() {
        let file = |path: &str, sha: &str| item(path, Local { sha1: sha.into(), id: path[5..6].into(), loaders: vec!["fabric".into()], ..Default::default() });
        let first = |sha: &str| Report { profile: crate::testkit::fabric_game(), items: vec![file("mods/a.jar", sha), file("mods/b.jar", "b"), file("mods/c.jar", sha)], ..Default::default() };
        let looked = |r: &mut Report| {
            crate::game::scan::relations(r);
            r.issues = crate::game::checks::check(r, &HashMap::new()).0;
        };
        let texts = |r: &Report| r.issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>();
        // By Modrinth's word alone «a» is left by its authors and «c» is a library; «b» is not there.
        let mut old = first("1");
        old.online = Some(String::new());
        old.items[0].project = Some(Project { archived: true, ..Default::default() });
        old.items[2].project = Some(Project { categories: vec!["library".into()], ..Default::default() });
        (old.items[0].current, old.items[2].current) = (Some(Remote::default()), Some(Remote::default()));
        looked(&mut old);
        assert!(old.items[2].library && old.issues.len() == 2, "{:?}", texts(&old));

        let kept = |mut r: Report, old: &Report| {
            looked(&mut r);
            assert!(r.issues.is_empty());
            r.keep_from(old);
            r
        };
        let same = kept(first("1"), &old);
        assert!(same.items[2].library && same.items[0].project.is_some());
        assert_eq!(texts(&same), texts(&old));
        assert_eq!(texts(&kept(first("1"), &same)), texts(&old), "two changes in a row");
        // Another file in its place: Modrinth was not asked about it, so it is not one that Modrinth does not know.
        let changed = kept(first("2"), &old);
        assert!(!changed.items[2].library && changed.items[0].project.is_none());
        assert_eq!(texts(&changed), texts(&old)[..1]);
        assert_eq!(texts(&kept(first("2"), &changed)), texts(&old)[..1], "two changes in a row");
        let mut marked = first("1");
        marked.marks.insert("c".into(), false);
        assert!(!kept(marked, &old).items[2].library);
        old.online = Some("connection failed".into());
        assert!(kept(first("1"), &old).issues.len() < 2, "no answer: no word on where it is from");
    }

    /// Two mods that clash, as a first look after a change tells of them: the earlier version found for the same file
    /// stays, and so does what «Исправить всё» may do; the other mod is taken out at the path it has now.
    #[test]
    fn first_look_keeps_the_way_out_of_a_clash() {
        use crate::testkit::{fabric_game, fabric_mod};
        let look = |land: &str, hills: &str, online: Option<&str>, previous: bool| {
            let mut a = fabric_mod(&format!("mods/land-{land}.jar"), "land", land, &[], &[("hills", "*")]);
            let mut b = fabric_mod(&format!("mods/hills-{hills}.jar"), "hills", hills, &[], &[]);
            (a.local.sha1, b.local.sha1) = (land.repeat(40), hills.repeat(40));
            if online == Some("") {
                a.project = Some(Project::default());
                a.previous = previous.then(Default::default);
            }
            let mut r = Report { profile: fabric_game(), items: vec![a, b], online: online.map(String::from), ..Default::default() };
            r.issues = crate::game::checks::check(&r, &Default::default()).0;
            r
        };
        let kept = |mut new: Report, old: &Report| {
            new.keep_from(old);
            let i = new.issues.iter().find(|i| i.clash().is_some()).unwrap();
            let Some((_, Fix::Backup(path))) = &i.fix else { panic!("{:?}", i.fix) };
            (new.items[0].previous.is_some(), i.off, path.to_string_lossy().replace('\\', "/"))
        };
        let (known, none) = (look("1", "2", Some(""), true), look("1", "2", Some(""), false));
        assert_eq!(kept(look("1", "2", None, false), &known), (true, true, "mods/hills-2.jar".into()), "the same files");
        assert_eq!(kept(look("1", "3", None, false), &known), (true, true, "mods/hills-3.jar".into()), "the other one was updated");
        assert_eq!(kept(look("4", "2", None, false), &known), (false, true, "mods/hills-2.jar".into()), "another file: not known");
        assert_eq!(kept(look("1", "2", None, false), &none), (false, false, "mods/hills-2.jar".into()), "Modrinth had no earlier one");
        assert_eq!(kept(look("1", "2", None, false), &look("1", "2", None, false)), (false, true, "mods/hills-2.jar".into()), "not asked yet");
    }

    /// A problem's own button stays through a first look, which knows no mod to download, no update and no newer
    /// loader and would switch the mod off instead: for the same files only.
    #[test]
    fn first_look_keeps_the_button_that_mends() {
        use crate::testkit::{fabric_game, fabric_mod};
        let look = |sha: &str, asked: bool| {
            let needs = [("lithostitched", "*"), ("fabricloader", ">=99"), ("lib", ">=2")];
            let mut items = vec![fabric_mod("mods/land.jar", "land", "1", &needs, &[]), fabric_mod("mods/lib.jar", "lib", "1", &[], &[])];
            for it in &mut items {
                it.local.sha1 = sha.repeat(40);
            }
            let mut r = Report { profile: fabric_game(), items, ..Default::default() };
            let mut found = HashMap::new();
            if asked {
                r.online = Some(String::new());
                r.loader_latest = Some("99.0".into());
                r.items[1].update = Some(Remote { version: "2".into(), ..Default::default() });
                r.items[1].current = Some(Remote { project: "lib".into(), ..Default::default() });
                r.items[1].project = Some(Project::default());
                found.insert("lithostitched".to_string(), ("litho".to_string(), "Lithostitched".to_string()));
            }
            r.issues = crate::game::checks::check(&r, &found).0;
            r
        };
        let mends = |r: &Report| r.issues.iter().filter(|i| i.level == Level::Error).cloned().collect::<Vec<_>>();
        let said = |r: &Report| {
            let mut all: Vec<_> = mends(r).iter().map(|i| (i.text.clone(), format!("{:?}", i.fix), i.off)).collect();
            all.sort();
            all
        };
        let full = look("a", true);
        assert_eq!(mends(&full).len(), 3);
        assert!(mends(&full).iter().all(|i| !i.off), "{:?}", said(&full));
        let mut same = look("a", false);
        assert!(mends(&same).iter().all(|i| i.off), "{:?}", said(&same));
        same.keep_from(&full);
        assert_eq!(said(&same), said(&full));
        let mut changed = look("b", false);
        changed.keep_from(&full);
        assert!(mends(&changed).iter().all(|i| i.off || matches!(i.fix, Some((_, Fix::Loader { .. })))), "the loader is no file of theirs: {:?}", said(&changed));
    }
}
