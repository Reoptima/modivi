//! The crash detective. Reads what the game leaves behind when it goes wrong: crash reports, the logs of games
//! that stopped before the menu, and Java's own crash files (a crash inside the graphics driver). Turns that into
//! plain answers: what the game was busy with, which mods were involved, did it come back since, what to try.
//! Only reads files; nothing here changes the game folder.

#[path = "crash_cause.rs"]
mod cause;
#[path = "fabric_error.rs"]
mod fabric_error;

use crate::game::changes::Batch;
use crate::game::jar::json_str;
use crate::game::model::{Item, Kind, Report};
use crate::time::{mtime, now};
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Mods that most errors pass through: the renderer, Fabric API, rewrites of the game's engine.
/// They are in almost every stack trace and rarely the cause, so they go last.
const ENGINE: &[&str] = &[
    "sodium",
    "embeddium",
    "rubidium",
    "fabric-api",
    "quilted_fabric_api",
    "lithium",
    "c2me",
    "immediatelyfast",
    "ferritecore",
    "modernfix",
    "architectury",
    "fabric-language-kotlin",
];

/// Ids that are not mods one could switch off.
const BUILTIN: &[&str] = &["minecraft", "java", "fabricloader", "quilt_loader", "mixinextras", "forge", "neoforge", "fml"];

/// Lines a mod loader writes when it refuses to start the game. Such a game leaves no crash report.
const STARTUP: &[&str] = &[
    "Incompatible mods found",
    "Incompatible mod set",
    "Mod resolution encountered",
    "Mod resolution failed",
    "Could not execute entrypoint stage",
    "Mixin apply for mod",
    "Mixin apply failed",
];

/// "iron_ore_e.png", "iron_ore_side.png": files of a block that are not named exactly after it (emissive, sides, PBR maps).
const SUFFIXES: &[&str] = &["e", "n", "s", "side", "top", "bottom", "front", "back", "end", "overlay", "emissive", "inner", "outer"];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Source {
    #[default]
    Report,   // crash-reports/*.txt
    Startup,  // a game that stopped before the menu: only its log knows
    Driver,   // hs_err_pid*.log: Java itself crashed, usually inside the graphics driver
    NoMemory, // hs_err_pid*.log too: the computer had no memory left to give Java
}

/// Why a mod is a suspect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Named, // the mod loader named it in its error
    Owner, // the block or mob the game was busy with is its own
    Code,  // its own code was running when the error happened
    Mixin, // it had put its code into the game right where the error happened
}

#[derive(Clone, Debug)]
pub struct Suspect {
    pub id: String,
    pub name: String,
    pub path: Option<PathBuf>, // the installed file; None: not installed any more
    pub enabled: bool,
    pub why: Why,
    pub engine: bool, // most errors pass through it (see ENGINE)
    pub then: String,   // its version at the time, if the report says
    pub now: String,    // the installed version
    pub method: String, // a telling method of its own from the stack trace, to search for ("getGlintSamplerFor")
}

/// What the game was busy with when it broke, as the report names it.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub kind: &'static str, // "block", "mob", "item", "picture": for the code, and for a choice in a text
    pub what: &'static str, // the same in the window's words: "блок"
    pub id: String,         // "minecraft:iron_ore"
    pub name: String,       // in the game's language when known: "Железная руда"
}

#[derive(Clone, Debug, Default)]
pub struct Crash {
    pub source: Source,
    pub path: PathBuf,
    pub time: String, // local time, "2026-11-02 19:07:34"
    pub unix: u64,
    pub title: String,
    pub error: String,
    pub resolution: Vec<String>, // localized loader causes and current versions, never sent to GitHub
    pub details: Vec<String>, // more lines for those who know: the loader's own words, the errors behind the first one
    pub target: Option<Target>,
    pub packs: Vec<(String, Option<PathBuf>)>, // resource packs that were on and change the target; the file if still there
    pub shader: String,                        // "" not said, "(off)", or the shader pack's name
    pub memory: String,                        // the most memory the game could take, "12288 MiB"
    pub suspects: Vec<Suspect>,
    pub key: String, // the same key: the same crash
    pub gpu: Option<Gpu>,         // it ran on a much weaker graphics card than the computer has
    pub java: Option<(u32, u32)>, // a mod is made for a newer Java: (the one it needs, the game's)
    pub missing: Option<Missing>, // some code looked for a part of a mod (or of the game) and did not find it
}

/// The graphics card the game ran on, and a much stronger one the computer also has: usually a laptop
/// playing on its built-in graphics.
#[derive(Clone, Debug, PartialEq)]
pub struct Gpu {
    pub used: String,
    pub better: String,
    pub java: Option<PathBuf>, // the game's javaw.exe: the program to choose the card for in Windows
}

/// A part of a mod that some code looked for.
#[derive(Clone, Debug, PartialEq)]
pub struct Missing {
    pub class: String,         // "dev.architectury.event.Event"
    pub owner: Option<String>, // the installed mod (or "Minecraft") that has it: then its version is the wrong one
    pub member: bool,          // a method or a field went missing, not a whole class
}

impl Crash {
    /// Does its title, its error or one of those behind it have these words?
    fn says(&self, s: &str) -> bool {
        [&self.title, &self.error].into_iter().chain(&self.details).any(|l| l.contains(s))
    }
}

/// Crashes with one cause, newest first.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub crashes: Vec<Crash>,
    pub hidden: bool, // only the home card and menu count
    pub calm: usize,                // calm games since the newest one: into a world and closed the normal way
    pub later: usize,               // games started since the newest one, however they went
    pub came_back: bool,            // it went away for a calm game once, and then came again
    pub after: Option<Batch>,       // changes made shortly before the first one
    pub changed_since: Option<u64>, // seconds ago: changes made after the newest one
    pub changed: Option<Changed>,   // how the first game with it differed from the last game without a crash
    pub memory: Option<Memory>,     // it ran out of memory: how much the game has, and what to set instead
    pub launcher: String,           // another launcher's game (`Profile::launcher`): its memory is set there
}

/// What was different in the game where a crash first came, against the last game that went without any.
#[derive(Clone, Debug, Default)]
pub struct Changed {
    pub calm: String, // when that calm game started, local time
    pub list: Vec<Change>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub pack: bool, // a resource pack; else a mod
    pub name: String,
    pub then: Option<String>, // its version in the calm game; None: it was not there (a pack: was off)
    pub now: Option<String>,  // its version in the game that crashed; None: it was gone
    pub path: Option<PathBuf>, // its file now, for the buttons
    pub suspect: bool,        // it is also among the mods involved in the crash
    pub library: bool,        // a library, the game, its loader or Java: shown after the mods
}

/// The game's memory, in MB: what the launcher gives it, what the computer has, and what to set in GB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Memory {
    pub now: u32,
    pub pc: u32,
    pub give: Option<u32>, // None: nothing better to set
}

/// Something to try, in plain words, and the button that does it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub text: String,
    pub help: Option<Help>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Help {
    Memory(u32),               // set the game's memory to this many GB
    Graphics(Option<PathBuf>), // Windows' graphics settings; the game's Java, to choose the card for it
    Versions(PathBuf),         // other versions of this file
    Cleanup,                   // the "Уборка" window
}

impl Group {
    pub fn on_home(&self) -> bool {
        !self.hidden && !self.quiet()
    }

    pub fn newest(&self) -> &Crash {
        &self.crashes[0]
    }

    /// A later successful start clears a loader refusal. Other crashes need a clean game.
    pub fn quiet(&self) -> bool {
        self.calm >= 1
    }

    /// The shader states seen in this group, in order: "photon_v1.4.zip", "(off)"…
    pub fn shaders(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for c in &self.crashes {
            if !c.shader.is_empty() && !out.contains(&c.shader.as_str()) {
                out.push(&c.shader);
            }
        }
        out
    }
}

/// Mods by package and by id, to recognise them in stack traces and messages.
struct Mods<'a> {
    items: &'a [Item],
    pkg: HashMap<&'a str, Option<usize>>,
    ids: HashMap<&'a str, usize>,
    mixins: RefCell<HashMap<String, Option<usize>>>, // whose a mixin file is, once asked
}

impl<'a> Mods<'a> {
    fn new(items: &'a [Item]) -> Self {
        let mut order: Vec<usize> = (0..items.len()).filter(|&i| items[i].kind == Kind::Mod).collect();
        order.sort_by_key(|&i| !items[i].enabled); // switched-on files win a shared id
        let (mut pkg, mut ids): (HashMap<&str, Option<usize>>, HashMap<&str, usize>) = Default::default();
        for &i in &order {
            let it = &items[i];
            for p in &it.local.packages {
                // A prefix shared by two different mods (a bundled library) names neither. Two copies of one mod are one mod.
                let same = |x: usize| x == i || (!it.local.id.is_empty() && items[x].local.id == it.local.id);
                pkg.entry(p).and_modify(|e| *e = e.filter(|&x| same(x))).or_insert(Some(i));
            }
            for (id, _) in &it.local.provides {
                ids.entry(id).or_insert(i);
            }
        }
        Mods { items, pkg, ids, mixins: Default::default() }
    }

    /// "net.caffeinemc.mods.sodium.client.X" -> Sodium: the longest known package prefix, up to 4 levels.
    fn by_class(&self, class: &str) -> Option<usize> {
        let parts: Vec<&str> = class.split('.').collect();
        let dirs = &parts[..parts.len().saturating_sub(1)];
        (2..=dirs.len().min(4)).rev().find_map(|n| self.pkg.get(dirs[..n].join(".").as_str()).copied().flatten())
    }

    fn by_id(&self, id: &str) -> Option<usize> {
        self.ids.get(id).copied()
    }

    /// Whose mixin file this is: the mod's that says so, else the one's that has it in its jar (a Forge mod names it only
    /// in its manifest). Nobody's when different mods have it.
    fn by_mixins(&self, file: &str) -> Option<usize> {
        *self.mixins.borrow_mut().entry(file.to_string()).or_insert_with(|| {
            let has = |it: &Item| crate::game::jar::open_jar(&it.path).is_some_and(|z| z.index_for_name(file).is_some());
            let mods = || (0..self.items.len()).filter(|&i| self.items[i].kind == Kind::Mod);
            let mut found: Vec<usize> = mods().filter(|&i| self.items[i].local.mixins.iter().any(|m| m == file)).collect();
            if found.is_empty() {
                found = mods().filter(|&i| has(&self.items[i])).collect();
            }
            found.sort_by_key(|&i| !self.items[i].enabled);
            let first = *found.first()?;
            let same = |i: &usize| !self.items[*i].enabled || self.items[*i].local.id == self.items[first].local.id;
            found.iter().all(same).then_some(first)
        })
    }

    fn suspect(&self, i: Option<usize>, id: &str, why: Why, then: &HashMap<String, (String, String)>) -> Suspect {
        let Some(it) = i.map(|i| &self.items[i]) else {
            let (name, ver) = then.get(id).cloned().unwrap_or_else(|| (id.to_string(), String::new()));
            return Suspect { id: id.into(), name, path: None, enabled: false, why, engine: ENGINE.contains(&id), then: ver, now: String::new(), method: String::new() };
        };
        let own = if it.local.id.is_empty() { id } else { it.local.id.as_str() };
        Suspect {
            id: own.into(),
            name: it.name().into(),
            path: Some(it.path.clone()),
            enabled: it.enabled,
            why,
            engine: ENGINE.contains(&own), // not libraries: a library can be the one that breaks
            then: then.get(own).map(|(_, v)| v.clone()).unwrap_or_default(),
            now: it.local.version.clone(),
            method: String::new(),
        }
    }

    /// The suspects, each with a telling method of its own from the stack trace (for a search at its authors).
    fn suspects(&self, hits: Vec<(Option<usize>, String, Why)>, frames: &[(usize, &str)], known: &HashMap<String, (String, String)>) -> Vec<Suspect> {
        order(
            hits.into_iter()
                .map(|(i, id, why)| {
                    let mut s = self.suspect(i, &id, why, known);
                    let own = |f: &&(usize, &str)| i.is_some() && self.by_class(f.1) == i;
                    s.method = frames.iter().filter(own).find_map(|f| telling(f.1)).unwrap_or("").to_string();
                    s
                })
                .collect(),
        )
    }
}

/// A method name from a stack trace that is worth searching for: long and specific ("getGlintSamplerFor"),
/// not "render" or "lambda$apply$3".
fn telling(frame: &str) -> Option<&str> {
    const PLAIN: &[&str] = &[
        "render", "execute", "apply", "update", "accept", "handle", "process", "invoke", "initialize", "onInitialize",
        "onInitializeClient", "tick", "call", "run", "init", "load", "draw", "build", "create", "lambda", "redirect", "handler",
    ];
    let method = frame.rsplit_once('.')?.1;
    let method = method.trim_start_matches("lambda$").split('$').next()?;
    let ok = method.len() >= 6 && method.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !PLAIN.iter().any(|p| p.eq_ignore_ascii_case(method));
    ok.then_some(method)
}

/// Exception messages can contain player names, chat and paths with spaces. Send only fixed diagnostics,
/// never words copied from the message. For unknown errors the mod's method can still find its issue.
pub fn message_words(error: &str) -> String {
    const DIAGNOSTICS: &[&str] = &[
        "Close the existing render pass before performing additional",
        "Access is denied",
        "Permission denied",
        "No such file or directory",
        "The system cannot find the file specified",
        "Cannot invoke", "Cannot read field", "Cannot assign field", "Cannot load from", "Cannot store to",
        "Cannot read the array length", "Cannot cast", "Cannot access", "Could not initialize class",
        "Could not find or load main class", "Failed to load", "Failed to create", "Failed to compile",
        "Already building", "Not building", "Buffer is empty", "Rendering overlay", "Rendering entity in world",
        "Ticking entity", "Ticking block entity", "Exception in server tick loop", "Invalid player data",
        "Java heap space", "GC overhead limit exceeded", "Direct buffer memory", "Module not found",
    ];
    let message = error.split_once(": ").map_or(error, |(_, m)| m);
    let Some(&phrase) = DIAGNOSTICS.iter().find(|p| message.contains(**p)) else { return String::new() };
    if phrase.starts_with("Cannot ") && message.contains(" because ") && message.ends_with(" is null") {
        return format!("{phrase} is null");
    }
    phrase.to_string()
}

/// "https://github.com/IrisShaders/Iris/issues" -> "IrisShaders/Iris".
pub fn github_repo(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://github.com/").or_else(|| url.strip_prefix("https://www.github.com/"))?;
    let mut parts = rest.split('/');
    let (owner, repo) = (parts.next()?, parts.next()?);
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (ok(owner) && ok(repo)).then(|| format!("{owner}/{repo}"))
}

/// Where to look a crash up at the mods' authors.
#[derive(Clone, Debug)]
pub struct Lookup {
    pub key: String,                               // the crash (`Crash::key`)
    pub page: String,                              // the first suspect's issue page, to tell the authors there
    pub repos: Vec<(String, String, Vec<String>)>, // (mod name, "owner/repo", what to search there)
}

/// The real suspects (or, with none, the ones most errors pass through) that take reports on GitHub,
/// with what to search for. None when there is nothing to look up.
pub fn lookup(g: &Group, r: &Report) -> Option<Lookup> {
    let c = g.newest();
    if c.source == Source::Startup {
        return None; // the loader explains itself; it is not a bug of a mod
    }
    let words = message_words(&c.error);
    let real: Vec<&Suspect> = c.suspects.iter().filter(|s| !s.engine).collect();
    let pick = if real.is_empty() { c.suspects.iter().collect() } else { real };
    let mut repos = Vec::new();
    for s in pick.into_iter().take(2) {
        let item = s.path.as_ref().and_then(|p| r.items.iter().find(|it| &it.path == p));
        let Some(repo) = item.and_then(|it| it.project.as_ref()).and_then(|p| github_repo(&p.issues)) else { continue };
        let searches: Vec<String> = [s.method.clone(), words.clone()].into_iter().filter(|q| !q.is_empty()).collect();
        if !searches.is_empty() {
            repos.push((s.name.clone(), repo, searches));
        }
    }
    let page = format!("https://github.com/{}/issues", repos.first()?.1);
    Some(Lookup { key: c.key.clone(), page, repos })
}

/// How deep in a stack trace a mod's inserted code still counts. Further out, mods wrap the whole frame or tick
/// (Sodium Extra around every frame drawn), so they are in every crash and say nothing about this one.
const MIXIN_DEPTH: usize = 20;

/// Mods in a stack trace, in order: by their own classes, and by the code they put into the game's classes.
/// `frames` are (depth in its trace, "class.method").
fn walk(mods: &Mods, frames: &[(usize, &str)], known: &HashMap<String, (String, String)>, hits: &mut Vec<(Option<usize>, String, Why)>) {
    for &(depth, f) in frames {
        if let Some(i) = mods.by_class(f) {
            hit(hits, Some(i), &mods.items[i].local.id, Why::Code);
        }
        if depth >= MIXIN_DEPTH {
            continue;
        }
        let method = f.rsplit_once('.').map_or("", |(_, m)| m);
        for id in mixin_ids(method) {
            if BUILTIN.contains(&id) {
                continue;
            }
            match mods.by_id(id) {
                Some(i) => hit(hits, Some(i), id, Why::Mixin),
                None if known.contains_key(id) => hit(hits, None, id, Why::Mixin),
                None => {}
            }
        }
    }
}

fn hit(hits: &mut Vec<(Option<usize>, String, Why)>, i: Option<usize>, id: &str, why: Why) {
    let seen = hits.iter().any(|(j, k, _)| match (i, j) {
        (Some(i), Some(j)) => i == *j,
        _ => k == id,
    });
    if !seen {
        hits.push((i, id.to_string(), why));
    }
}

/// Mixin names the methods it adds after the mod: "handler$dph000$iris$bind" -> iris,
/// "wrapMethod$gja000$sodium-extra$renderPaniniWorld" -> sodium-extra. A method a mod added itself may
/// start with its id, "iris$setupState"; the caller keeps only ids it knows.
fn mixin_ids(method: &str) -> Vec<&str> {
    let segs: Vec<&str> = method.split('$').collect();
    let mut out: Vec<&str> = segs
        .windows(2)
        .filter(|w| {
            let t = w[0].as_bytes();
            t.len() == 6 && t[..3].iter().all(u8::is_ascii_lowercase) && t[3..].iter().all(u8::is_ascii_digit)
        })
        .map(|w| w[1])
        .collect();
    if out.is_empty() && segs.len() >= 2 {
        out.push(segs[0]);
    }
    out
}

/// "at knot//net.x.Y.method(Y.java:12)" -> "net.x.Y.method".
pub(crate) fn frame(line: &str) -> &str {
    let f = line.split('(').next().unwrap_or("").trim();
    f.rsplit('/').next().unwrap_or(f)
}

/// The frames of every stack trace in `text` ("Caused by:" starts a new one), with their depth in it.
fn frames(text: &str) -> Vec<(usize, &str)> {
    let mut depth = 0;
    let mut out = Vec::new();
    for l in text.lines() {
        match l.trim().strip_prefix("at ") {
            Some(f) => {
                out.push((depth, frame(f)));
                depth += 1;
            }
            None => depth = 0,
        }
    }
    out
}

/// The same error with other numbers in it is the same crash.
fn key(title: &str, error: &str, top: &str) -> String {
    let mut out = format!("{title}|");
    let mut hex = false;
    for c in error.chars() {
        if c == '@' {
            hex = true;
        } else if hex && c.is_ascii_hexdigit() {
            continue;
        } else {
            hex = false;
        }
        if !c.is_ascii_digit() {
            out.push(c);
        }
    }
    out.push('|');
    out.push_str(top);
    out
}

// ---------- crash reports ----------

/// What a section of the report says the game was busy with.
fn target_in(section: &str, line: &str) -> Option<(&'static str, String)> {
    let clean = |v: &str| -> Option<String> {
        let v = v.trim().trim_start_matches("Block{").trim_start_matches("Item{");
        let v = v.split(['}', '[', ' ', '(']).next().unwrap_or("");
        let ok = !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "_:/.-".contains(c));
        ok.then(|| if v.contains(':') { v.to_string() } else { format!("minecraft:{v}") })
    };
    let s = section;
    let (kind, v) = if s.contains("block") && line.starts_with("Block: ") {
        ("block", &line[7..])
    } else if s.contains("entity") && !s.contains("block") && line.starts_with("Entity Type: ") {
        ("mob", &line[13..])
    } else if s.contains("item") && line.starts_with("Item Type: ") {
        ("item", &line[11..])
    } else {
        let v = line.strip_prefix("Resource location: ")?;
        ("picture", v)
    };
    clean(v).filter(|id| id != "minecraft:air").map(|id| (kind, id))
}

/// The word for a `Target::kind` in the window: "блок".
fn word(kind: &str) -> &'static str {
    match kind {
        "block" => ts!("crash-what-block"),
        "mob" => ts!("crash-what-mob"),
        "item" => ts!("crash-what-item"),
        _ => ts!("crash-what-picture"),
    }
}

/// Does a resource pack (its file names) change this block, mob, item or picture?
fn touches(names: &HashSet<String>, t: &Target) -> bool {
    let Some((ns, name)) = t.id.split_once(':') else { return false };
    if t.kind == "picture" {
        return names.contains(&format!("assets/{ns}/{name}"));
    }
    let prefix = format!("assets/{ns}/");
    names.iter().filter_map(|n| n.strip_prefix(&prefix)).any(|rest| {
        rest.split('/').any(|seg| {
            let stem = seg.split('.').next().unwrap_or(seg);
            stem == name
                || (t.kind == "block"
                    && stem.strip_prefix(name).and_then(|s| s.strip_prefix('_')).is_some_and(|s| SUFFIXES.contains(&s) || s.chars().all(|c| c.is_ascii_digit())))
        })
    })
}

/// `told`: the errors the report tells without their whole chain, with what is behind them if that is known by now.
fn read_report(path: &Path, text: &str, told: &[cause::Told], r: &Report, mods: &Mods, names: &mut Names) -> Crash {
    let line = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).unwrap_or("").trim().to_string();
    let error = text.lines().skip_while(|l| !l.starts_with("Description:")).skip(1).find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
    let head = text.split("A detailed walkthrough").next().unwrap_or("");
    let frames = frames(head);
    let d = details(text);
    let target = d.target.map(|(kind, id)| Target { kind, what: word(kind), name: names.of(r, mods, kind, &id), id });
    // The errors behind the first one: what the loader or the log told, then the report's own chain.
    let mut chain: Vec<String> = told.iter().flat_map(|t| std::iter::once(t.error.as_str()).chain(cause::errors(&t.behind))).map(String::from).collect();
    let all = format!("{}\n{head}", chain.join("\n"));
    chain.extend(head.lines().filter(|l| l.starts_with("Caused by: ")).map(|l| l.trim().to_string()));
    let mut seen = HashSet::new();
    chain.retain(|l| seen.insert(l.trim_start_matches("Caused by: ").to_string()));
    chain.truncate(24);
    let java = java_wanted(&all);
    let suspects = suspects_in(head, told, &frames, target.as_ref(), java.as_ref(), &d.known, r, mods);
    let packs = target.as_ref().map(|t| packs_changing(&d.packs_on, t, r)).unwrap_or_default();
    let title = line("Description:");
    // The loader's report has one title and error for any mod that would not load: what it lists tells them apart. What
    // only the log knows is not in the key: the log goes, the report stays.
    let list: String = told.iter().filter(|t| t.loader).map(|t| format!("|{} {}", t.id, t.error)).collect();
    let key = key(&title, &(error.clone() + &list), frames.first().map_or("", |f| f.1));
    Crash {
        source: Source::Report,
        path: path.to_path_buf(),
        time: line("Time:"),
        unix: mtime(path),
        title,
        error,
        resolution: Vec::new(),
        details: chain,
        target,
        packs,
        shader: d.shader,
        memory: d.memory,
        suspects,
        key,
        gpu: weaker_card(&d.device, &d.cards).map(|(used, better)| Gpu { used, better, java: None }),
        java: java.map(|(_, need, have)| (need, have)),
        missing: missing_in(&all, mods),
    }
}

/// What the detailed part of a report says.
#[derive(Default)]
struct Details {
    target: Option<(&'static str, String)>,   // what the game was busy with: its kind and id
    shader: String,                           // "" not said, "(off)", or the shader pack's name
    memory: String,                           // the most memory the game could take
    packs_on: Vec<String>,                    // the resource packs that were on
    device: String,                           // the graphics card it ran on
    cards: Vec<(String, f64)>,                // every graphics card: its name and memory (MiB)
    known: HashMap<String, (String, String)>, // mod id -> (name, version) at the time
}

/// Reads the detailed part: what the game was busy with, shaders, memory, graphics, the packs and mods it ran with.
fn details(text: &str) -> Details {
    let mut d = Details::default();
    let (mut section, mut in_mods) = (String::new(), false);
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("-- ").and_then(|h| h.strip_suffix(" --")) {
            section = h.to_lowercase();
            in_mods = false;
            continue;
        }
        let t = l.trim();
        if d.target.is_none() {
            d.target = target_in(&section, t);
        }
        if let Some(v) = t.strip_prefix("Loaded Shaderpack: ") {
            d.shader = v.trim().to_string();
        }
        if let Some(v) = t.strip_prefix("Memory: ").and_then(|v| v.rsplit("up to ").next()) {
            d.memory = v.split('(').nth(1).unwrap_or("").trim_end_matches(')').to_string();
        }
        // "Graphics Device: NVIDIA …/PCIe/SSE2" (older reports: "Backend API: NVIDIA … GL version …"),
        // "Graphics card #1 name: …", "Graphics card #1 VRAM (MiB): 12227.00".
        if let Some(v) = t.strip_prefix("Graphics Device: ").or_else(|| t.strip_prefix("Backend API: ").and_then(|v| v.split(" GL version").next())) {
            d.device = v.to_string();
        }
        if let Some((n, rest)) = t.strip_prefix("Graphics card #").and_then(|v| v.split_once(' '))
            && let Some(n) = n.parse::<usize>().ok().filter(|&n| n < 8)
        {
            if d.cards.len() <= n {
                d.cards.resize(n + 1, (String::new(), 0.0));
            }
            if let Some(v) = rest.strip_prefix("name: ") {
                d.cards[n].0 = v.to_string();
            } else if let Some(v) = rest.strip_prefix("VRAM (MiB): ") {
                d.cards[n].1 = v.parse().unwrap_or(0.0);
            }
        }
        let list = |v: &str| v.split(", ").map(|p| p.trim_end_matches(" (incompatible)").to_string()).collect::<Vec<_>>();
        if let Some(v) = t.strip_prefix("Packs: ").filter(|_| section == "last reload") {
            d.packs_on = list(v);
        } else if let Some(v) = t.strip_prefix("Resource Packs: ").filter(|_| d.packs_on.is_empty()) {
            d.packs_on = list(v);
        }
        // Fabric: "\t\tsodium: Sodium 0.6.0". NeoForge and Forge ("Mod List:"): a table of file | name | id |
        // version | (Forge: state |) signature, its cells cut to a fixed width.
        if t == "Fabric Mods:" || t == "Mod List:" {
            in_mods = true;
        } else if in_mods {
            let cells: Vec<&str> = t.split('|').map(str::trim).collect();
            let row = if cells.len() >= 4 { Some((cells[2], cells[1], cells[3])) } else { t.split_once(": ").map(|(id, rest)| (id, rest.rsplit_once(' ').map_or(rest, |r| r.0), rest.rsplit_once(' ').map_or("", |r| r.1))) };
            match row.filter(|(id, _, _)| l.starts_with("\t\t") && !id.is_empty()) {
                Some((id, name, ver)) => {
                    d.known.entry(id.to_string()).or_insert((name.to_string(), ver.to_string()));
                }
                None => in_mods = false,
            }
        }
    }
    d
}

/// The mods whose mixin did not go in, as an error says: "… from mod iris failed injection check"; the Mixin of Forge
/// names no mod, only the mod's file: "… in pehkui.mixins.json:X failed injection check". One taken out since counts if
/// the report knew it (`known`).
fn failed_mixin(line: &str, known: &HashMap<String, (String, String)>, mods: &Mods) -> Vec<(Option<usize>, String)> {
    if line.trim_start().starts_with("at ") || !["FAILED", "failure", "failed"].iter().any(|w| line.contains(w)) {
        return Vec::new();
    }
    let named = if line.contains("from mod ") { named_ids(line) } else { Vec::new() };
    let mut out: Vec<_> = named.into_iter().map(|id| (mods.by_id(id), id.to_string())).filter(|(i, id)| i.is_some() || known.contains_key(id)).collect();
    if out.is_empty() {
        let file = line.split([' ', '[', ']', ':', '(', ')', ',']).find(|w| w.ends_with(".json") && !w.contains("refmap"));
        out.extend(file.and_then(|f| mods.by_mixins(f)).map(|i| (Some(i), mods.items[i].local.id.clone())));
    }
    out
}

/// The mod whose file the game could not read, by its log: ">> Errors in element create:gear:", and the next line,
/// "…: Failed to parse create:gear.json from pack mod/addon". The pack is the mod that has the file.
fn unread_file(line: &str, mods: &Mods) -> Option<usize> {
    if let Some((_, pack)) = line.split_once(" from pack ") {
        let pack = pack.trim().trim_start_matches("mod/");
        return mods.by_id(pack.split(':').next()?).or_else(|| mods.items.iter().position(|it| it.file == pack));
    }
    mods.by_id(line.strip_prefix(">> Errors in element ")?.split(':').next()?)
}

/// The mods involved in a report's crash: those the error names outright (a mixin of theirs that failed, a class
/// made for a newer Java), the one that would not load, the one whose block or mob the game was busy with, and those
/// in the stack trace. `told`: see `read_report`.
#[allow(clippy::too_many_arguments)] // all the parts of one report
fn suspects_in(head: &str, told: &[cause::Told], frames: &[(usize, &str)], target: Option<&Target>, java: Option<&(String, u32, u32)>, known: &HashMap<String, (String, String)>, r: &Report, mods: &Mods) -> Vec<Suspect> {
    let mut hits: Vec<(Option<usize>, String, Why)> = Vec::new();
    let id = |i: usize| mods.items[i].local.id.as_str();
    let behind = || told.iter().flat_map(|t| cause::errors(&t.behind));
    for (i, id) in behind().chain(head.lines()).flat_map(|l| failed_mixin(l, known, mods)) {
        hit(&mut hits, i, &id, Why::Named);
    }
    if let Some(i) = java.and_then(|(class, ..)| mods.by_class(class)) {
        hit(&mut hits, Some(i), id(i), Why::Named);
    }
    let (packs, elements): (Vec<&str>, Vec<&str>) = behind().partition(|l| l.contains(" from pack "));
    for i in packs.into_iter().chain(elements).filter_map(|l| unread_file(l, mods)) {
        hit(&mut hits, Some(i), id(i), Why::Owner);
    }
    // The mods that would not load. The loader names them, but the error behind may name another one.
    let named = !hits.is_empty();
    for t in told.iter().filter(|t| !t.id.is_empty()) {
        let why = if named || t.vague() { Why::Code } else { Why::Named };
        match mods.by_id(&t.id) {
            Some(i) => hit(&mut hits, Some(i), &t.id, why),
            None if known.contains_key(&t.id) => hit(&mut hits, None, &t.id, why),
            None => {}
        }
    }
    let stacks: Vec<_> = told.iter().flat_map(|t| self::frames(&t.behind)).collect();
    walk(mods, &stacks, known, &mut hits);
    // The report's own stack is then the loader's, where it tells of the failure: the mods in it have no part in it.
    if !hits.is_empty() && told.iter().any(|t| t.loader) && told.iter().all(|t| !t.vague() || !t.behind.is_empty()) {
        return mods.suspects(hits, &stacks, known);
    }
    if let Some(ns) = target.and_then(|t| t.id.split(':').next()).filter(|ns| *ns != "minecraft")
        && let Some(i) = mods.by_id(ns)
    {
        hit(&mut hits, Some(i), ns, Why::Owner);
    }
    walk(mods, frames, known, &mut hits);
    for (i, it) in r.items.iter().enumerate() {
        if it.kind == Kind::Mod && it.local.mixins.iter().any(|m| !m.is_empty() && head.contains(m.as_str())) {
            hit(&mut hits, Some(i), &it.local.id, Why::Mixin);
        }
    }
    mods.suspects(hits, &[&stacks, frames].concat(), known)
}

/// Resource packs that were on then (`on`) and change the very thing the game broke on; the file if still there.
fn packs_changing(on: &[String], t: &Target, r: &Report) -> Vec<(String, Option<PathBuf>)> {
    let mut packs = Vec::new();
    for name in on.iter().filter_map(|p| p.strip_prefix("file/")) {
        let file = r.items.iter().find(|it| it.kind == Kind::Pack && it.file == name).map(|it| it.path.clone());
        if file.as_ref().is_some_and(|f| touches(&crate::game::jar::asset_names(f), t)) {
            packs.push((name.to_string(), file));
        }
    }
    packs
}

/// Real suspects first; the named and the owner before those seen in the stack; mods most errors pass through last.
fn order(mut list: Vec<Suspect>) -> Vec<Suspect> {
    list.sort_by_key(|s| (s.engine, !matches!(s.why, Why::Named | Why::Owner)));
    list.truncate(6);
    list
}

/// Names of blocks, mobs and items in the game's language, read from the game's own files (and the mods'),
/// only when a crash names one. Kept for one look at the crashes.
struct Names {
    root: PathBuf,
    lang: String,
    files: HashMap<String, Option<String>>, // namespace -> its language file, as text
}

impl Names {
    fn new(root: &Path) -> Self {
        let lang = crate::game::options::read(root)
            .and_then(|t| crate::game::options::get(&t, "lang").map(|l| l.trim().to_lowercase()))
            .filter(|l| l.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or_else(|| "en_us".into());
        Names { root: root.to_path_buf(), lang, files: HashMap::new() }
    }

    fn of(&mut self, r: &Report, mods: &Mods, kind: &str, id: &str) -> String {
        let Some((ns, name)) = id.split_once(':') else { return String::new() };
        let kind = match kind {
            "block" => "block",
            "mob" => "entity",
            "item" => "item",
            _ => return String::new(),
        };
        if !self.files.contains_key(ns) {
            let file = if ns == "minecraft" { self.vanilla(&r.profile) } else { mods.by_id(ns).and_then(|i| self.in_jar(&r.items[i].path, ns)) };
            self.files.insert(ns.to_string(), file);
        }
        let Some(Some(text)) = self.files.get(ns) else { return String::new() };
        // An item that is a block is named under "block.".
        [kind, "block", "item"].iter().find_map(|k| json_str(text, &format!("{k}.{ns}.{name}"))).unwrap_or_default()
    }

    /// The game's language file (`jar::game_lang`), as text: it is searched, not read whole.
    fn vanilla(&self, p: &crate::game::model::Profile) -> Option<String> {
        crate::game::jar::game_lang(&self.root, p, &self.lang).map(|b| String::from_utf8_lossy(&b).into_owned())
    }

    fn in_jar(&self, jar: &Path, ns: &str) -> Option<String> {
        let mut z = crate::game::jar::open_jar(jar)?;
        let mut get = |lang: &str| crate::game::jar::entry(&mut z, &format!("assets/{ns}/lang/{lang}.json")).map(|b| String::from_utf8_lossy(&b).into_owned());
        get(&self.lang).or_else(|| get("en_us"))
    }
}

// ---------- games that did not start ----------

/// One start of the game, as its log tells.
struct Session {
    start: u64, // unix time
    local: String,
    path: PathBuf,
    failed: Option<(String, Vec<String>)>, // the loader refused to start: its first line and the rest
    mods: Vec<(String, String)>,           // (id, version) of the mods it started with, as the loader listed them
    packs: Option<Vec<String>>,            // the resource pack files that were on
    started: bool, // reached the menu or a world, even if it later crashed
    played: Option<bool>,                  // went into a world and was closed the normal way; None: log not read to the end
    heard: cause::Heard,                   // what its log has for the crash reports
}

/// "[19:06:20] [main/INFO]: …" -> seconds of the day. Forge and NeoForge write the day too, its month in the system's
/// language: "[27Dec2026 19:06:20.123] …".
fn tod(line: &str) -> Option<i64> {
    let t = line.strip_prefix('[')?.split(']').next()?.rsplit(' ').next()?.get(..8)?;
    let n: Vec<i64> = t.split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    (n.len() == 3).then(|| n[0] * 3600 + n[1] * 60 + n[2])
}

/// A text file's lines (a log may be gzipped), read one at a time: logs run to megabytes, and holding them
/// whole leaves the memory taken after they are dropped.
pub(crate) fn lines(path: &Path, limit: u64) -> Box<dyn Iterator<Item = String>> {
    let Ok(f) = File::open(path) else { return Box::new(std::iter::empty()) };
    let r: Box<dyn Read> = if path.extension().is_some_and(|e| e == "gz") { Box::new(flate2::read::GzDecoder::new(f)) } else { Box::new(f) };
    Box::new(BufReader::new(r.take(limit)).split(b'\n').map_while(Result::ok).map(|b| String::from_utf8_lossy(&b).trim_end_matches('\r').to_string()))
}

/// What one look through a log tells: the times of its first and last lines, the mods and resource packs
/// the game started with, the loader's refusal to start the game, if any (its first line, then what it
/// explains, without the stack), whether a world was opened, and whether the game was closed the normal way.
#[derive(Default)]
struct Log {
    first: Option<i64>,
    last: Option<i64>,
    failed: Option<(String, Vec<String>)>,
    mods: Vec<(String, String)>,
    packs: Option<Vec<String>>,
    world: bool, // a world of one's own started, or a server was joined
    menu: bool,
    clean: bool, // "Stopping!": the game was closed, it did not crash
    heard: cause::Heard,
}

/// `whole`: read to the end, looking for a refused start too; else stop once the start is known. `asks`: what the
/// crash reports leave out, looked for in a log read whole.
fn read_log(lines: impl Iterator<Item = String>, whole: bool, asks: &[cause::Ask]) -> Log {
    let mut log = Log::default();
    let mut ear = cause::Ear::new(if whole { asks } else { &[] });
    let (mut explaining, mut listing) = (false, false);
    for l in lines {
        let at = tod(&l);
        if let Some(t) = at {
            log.first.get_or_insert(t);
            log.last = Some(t);
            explaining = false; // the next log line: the explanation is over
            listing = false;
        }
        ear.hear(&l, at.map(|t| (t - log.first.unwrap_or(t)).rem_euclid(86400)));
        if listing {
            // "\t- sodium 0.9.2+mc26.3"; the parts inside a mod come indented under it.
            if let Some((id, ver)) = l.strip_prefix("\t- ").and_then(|m| m.split_once(' ')) {
                log.mods.push((id.to_string(), ver.trim().to_string()));
            }
            continue;
        }
        if log.mods.is_empty() && l.contains("]: Loading ") && l.ends_with(" mods:") {
            listing = true;
            continue;
        }
        // NeoForge and Forge list no ids and versions here, only the files they found: the file names stand for
        // the mods (NeoForge: `Found mod file "x.jar" [locator: …]`, Forge: `Found mod file x.jar of type MOD …`).
        if let Some(rest) = l.split("]: Found mod file ").nth(1) {
            let file = match rest.strip_prefix('"') {
                Some(r) => r.split('"').next(),
                None => rest.split(" of type ").next(),
            };
            if let Some(f) = file.filter(|f| f.ends_with(".jar")) {
                log.mods.push((f.to_string(), String::new()));
            }
            continue;
        }
        if log.packs.is_none() && let Some(list) = l.split("Reloading ResourceManager: ").nth(1) {
            log.packs = Some(list.split(", ").filter_map(|p| p.strip_prefix("file/")).map(String::from).collect());
            if !whole {
                break;
            }
        }
        if !whole {
            continue;
        }
        if l.contains("]: Starting integrated minecraft server") || l.contains(CONNECTING) {
            log.world = true;
        }
        if l.contains("[Render thread/INFO]") && l.ends_with("]: Stopping!") && log.first != log.last {
            log.menu = true;
        }
        if l.ends_with("]: Stopping!") {
            log.clean = true;
        }
        if explaining {
            let t = l.trim();
            if let Some((_, rest)) = &mut log.failed
                && !t.is_empty() && !t.starts_with("at ") && !t.starts_with("...") && rest.len() < 64
            {
                rest.push(t.to_string());
            }
        } else if log.failed.is_some() && (l.contains("]: Incompatible mods found") || l.contains("]: Incompatible mod set")) {
            // Fabric writes several timestamped diagnostics between the warning and the actual explanation.
            explaining = true;
        } else if log.failed.is_some() && l.contains("]: Reason: [") {
            if let Some((_, rest)) = &mut log.failed && rest.len() < 30 {
                rest.push(l.split_once("]: ").unwrap().1.to_string());
            }
        } else if log.failed.is_none() && STARTUP.iter().any(|m| l.contains(m)) {
            log.failed = Some((l.split("]: ").nth(1).unwrap_or(&l).trim().to_string(), Vec::new()));
            explaining = true;
        }
    }
    log.heard = ear.done();
    // A change of a mod that did not go in is only a warning when the game went on without it.
    if log.world || log.menu {
        log.failed = None;
    }
    log
}

/// The last game that went well (its menu or a world opened, and it was closed the normal way): when it started, and its
/// mods: ids with versions (Fabric, Quilt) or file names alone (NeoForge, Forge). Looked for in the newest few logs.
pub(crate) fn last_good(root: &Path) -> Option<(String, Vec<(String, String)>)> {
    let dir = root.join("logs");
    let names = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    let mut packed: Vec<(String, u32, String)> = names.filter_map(|n| {
        let stem = n.strip_suffix(".log.gz")?;
        let (date, number) = (stem.get(..10)?, stem.get(11..)?.parse().ok()?);
        Some((date.to_string(), number, n))
    }).collect();
    packed.sort();
    let all = std::iter::once((String::new(), "latest.log".to_string())).chain(packed.into_iter().rev().take(8).map(|(date, _, n)| (date, n)));
    all.into_iter().find_map(|(date, name)| {
        let log = read_log(lines(&dir.join(name), 64 << 20), true, &[]);
        let well = log.failed.is_none() && log.clean && (log.world || log.menu) && !log.mods.is_empty();
        let t = log.first.unwrap_or(0);
        well.then(|| (format!("{date} {:02}:{:02}", t / 3600, t / 60 % 60).trim().to_string(), log.mods))
    })
}

/// Game starts from `logs/`, oldest first. The newest few are read through, to look for a refused start;
/// of the ones before, only how they started (the mods are listed at the top, the packs soon after);
/// of the oldest, only the first line. `latest` is the last game's log, already read.
fn sessions(root: &Path, offset: i64, latest: Log, asks: &[cause::Ask]) -> Vec<Session> {
    let dir = root.join("logs");
    let mut names: Vec<(String, u32, PathBuf)> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            // "2026-11-02-3.log.gz": the date the game started, and its number that day.
            let stem = name.strip_suffix(".log.gz")?;
            let (date, n) = (stem.get(..10)?, stem.get(11..)?.parse().ok()?);
            parse_local(&format!("{date} 00:00:00"))?;
            Some((date.to_string(), n, e.path()))
        })
        .collect();
    names.sort();
    let (full, head) = (names.len().saturating_sub(8), names.len().saturating_sub(40));
    let mut out = Vec::new();
    for (k, (date, _, path)) in names.into_iter().enumerate() {
        let log = match k {
            k if k >= full => read_log(lines(&path, 64 << 20), true, asks),
            k if k >= head => read_log(lines(&path, 4 << 20), false, &[]),
            _ => Log { first: lines(&path, 1 << 16).find_map(|l| tod(&l)), ..Default::default() },
        };
        let Some(t) = log.first else { continue };
        let local = format!("{date} {:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60);
        let Some(start) = parse_local(&local).map(|s| (s - offset).max(0) as u64) else { continue };
        let played = (k >= full).then_some(log.world && log.clean);
        out.push(Session { start, local, path, started: log.failed.is_none() && (log.world || log.menu), failed: log.failed, mods: log.mods, packs: log.packs, played, heard: log.heard });
    }
    // The last game: its log has times but no date. It ends at the file's time; it began as long before as it ran.
    let path = dir.join("latest.log");
    if let (Some(first), Some(last)) = (latest.first, latest.last) {
        let start = mtime(&path).saturating_sub((last - first).rem_euclid(86400) as u64);
        let local = local_text(start, offset);
        let played = Some(latest.world && latest.clean);
        out.push(Session { start, local, path, started: latest.failed.is_none() && (latest.world || latest.menu), failed: latest.failed, mods: latest.mods, packs: latest.packs, played, heard: latest.heard });
    }
    out
}

// ---------- servers that would not let the game in ----------

/// What the game logs as it starts to join a server: "[…] [Render thread/INFO]: Connecting to play.example.org, 25565"
/// (the address as written, before any SRV record is looked up).
const CONNECTING: &str = "]: Connecting to ";

/// A server that would not let the game in, as the game's log tells: its address, and the mods it has and the game
/// had not, by the ids the log names. Only what the log says in its own fixed words counts, not the reason shown to
/// the player (that one is in the player's language).
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    pub host: String,
    pub port: u16,
    pub ids: Vec<String>,
}

/// The ids of mods the server had and the game lacked, from one line of the log:
/// - Fabric API's registry sync: "Registry entry (create:mechanical_press) is missing from local registry (…)",
///   "Received unknown remote registry (create:recipe_type) from server";
/// - NeoForge's channels: "Channel [glitchcore:sync_config] failed to connect: …".
///
/// The id is the part before ":"; "minecraft" is no mod's.
fn lacked(line: &str) -> Option<&str> {
    let named = |after: &str, close: char| line.split(after).nth(1)?.split(close).next()?.split_once(':').map(|(ns, _)| ns);
    let id = named("Registry entry (", ')')
        .filter(|_| line.contains(") is missing from local registry ("))
        .or_else(|| named("Received unknown remote registry (", ')'))
        .or_else(|| named("Channel [", ']').filter(|_| line.contains("] failed to connect: ")))?;
    (!id.is_empty() && id != "minecraft" && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))).then_some(id)
}

/// The servers a log tells were joined and would not let the game in, the last try at each last.
fn refused(lines: impl Iterator<Item = String>) -> Vec<Refusal> {
    let mut out: Vec<Refusal> = Vec::new();
    let mut now: Option<Refusal> = None;
    for l in lines {
        if let Some(rest) = l.split(CONNECTING).nth(1) {
            out.extend(now.take().filter(|r| !r.ids.is_empty()));
            if let Some((host, port)) = rest.trim().rsplit_once(", ") {
                now = port.trim().parse().ok().map(|port| Refusal { host: host.trim().to_lowercase(), port, ids: Vec::new() });
            }
            continue;
        }
        if let (Some(r), Some(id)) = (now.as_mut(), lacked(&l))
            && !r.ids.iter().any(|x| x == id)
        {
            r.ids.push(id.to_string());
        }
    }
    out.extend(now.filter(|r| !r.ids.is_empty()));
    out
}

/// The servers that would not let the game in on its last starts (the last game's log and the three before it): the
/// newest refusal of each address only.
pub fn refusals(root: &Path) -> Vec<Refusal> {
    let dir = root.join("logs");
    let mut older: Vec<PathBuf> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".log.gz")))
        .collect();
    older.sort(); // "2026-11-02-3.log.gz": by date and number
    let logs = older.into_iter().rev().take(3).collect::<Vec<_>>().into_iter().rev().chain(std::iter::once(dir.join("latest.log")));
    let mut out: Vec<Refusal> = Vec::new();
    for path in logs {
        for r in refused(lines(&path, 64 << 20)) {
            out.retain(|x| (&x.host, x.port) != (&r.host, r.port));
            out.push(r);
        }
    }
    out
}

// ---------- Java's own crashes ----------

/// "nvoglv64.dll" -> who made it, for the advice.
fn vendor(dll: &str) -> &'static str {
    let d = dll.to_lowercase();
    if d.starts_with("nvogl") || d.starts_with("nvwgf") || d.starts_with("nvd3d") || d.starts_with("nvcuda") {
        "NVIDIA"
    } else if d.starts_with("atio") || d.starts_with("atig") || d.starts_with("amdxc") || d.starts_with("amdvlk") {
        "AMD"
    } else if d.starts_with("ig") && (d.contains("icd") || d.contains("xelp") || d.contains("umd")) {
        "Intel"
    } else {
        ""
    }
}

fn read_driver(path: &Path, text: &str, mods: &Mods, offset: i64) -> Crash {
    let lines: Vec<&str> = text.lines().collect();
    let error = lines.iter().find(|l| l.contains("EXCEPTION_") || l.contains("SIGSEGV")).map(|l| l.trim_start_matches('#').trim().to_string()).unwrap_or_default();
    let place = lines
        .iter()
        .position(|l| l.contains("Problematic frame:"))
        .and_then(|i| lines.get(i + 1))
        .map(|l| l.trim_start_matches('#').trim().to_string())
        .unwrap_or_default();
    let dll = place.split('[').nth(1).and_then(|s| s.split(['+', ']']).next()).unwrap_or("").to_string();
    // Java frames: "j  net.x.Y.method(I)V+12" and "J 123 c2 net.x.Y.method(I)V (12 bytes) @ …".
    let frames: Vec<(usize, &str)> = lines
        .iter()
        .filter_map(|l| {
            let w = l.strip_prefix("j  ").or_else(|| l.strip_prefix("J "))?;
            w.split_whitespace().find(|t| t.contains('.') && t.contains('(')).map(frame)
        })
        .enumerate()
        .collect();
    let mut hits = Vec::new();
    walk(mods, &frames, &HashMap::new(), &mut hits);
    let suspects = mods.suspects(hits, &frames, &HashMap::new());
    let unix = mtime(path);
    // Not a driver's fault: Java asked Windows for memory and got none.
    let short = lines.iter().find(|l| l.contains("insufficient memory for the Java Runtime") || l.contains("Native memory allocation"));
    if let Some(l) = short {
        let title = l.trim_start_matches('#').trim().to_string();
        return Crash { source: Source::NoMemory, path: path.to_path_buf(), time: local_text(unix, offset), unix, title, key: "memory".into(), ..Default::default() };
    }
    Crash {
        source: Source::Driver,
        path: path.to_path_buf(),
        time: local_text(unix, offset),
        unix,
        title: place,
        error,
        suspects,
        key: format!("driver|{}", dll.to_lowercase()),
        ..Default::default()
    }
}

// ---------- all together ----------

/// The loader's account stands on its own, even if neither mod is installed any more.
fn resolution(rest: &[String], mods: &Mods) -> (String, Vec<String>) {
    let causes: BTreeSet<_> = rest.iter().filter_map(|line| fabric_error::parse(line)).collect();
    let mut now = Vec::new();
    let mut seen = HashSet::new();
    let mut notes = Vec::new();
    for c in &causes {
        let rule = c.constraint.split(" / ").map(|v| {
            if let Some((a, b)) = v.split_once(" … ") {
                return format!("{} … {}", a.trim_start_matches(">="), b.trim_start_matches("<="));
            }
            if let Some(min) = v.strip_prefix(">=") { return t!("replacement-minimum", rule = min); }
            if let Some(max) = v.strip_prefix("<=") { return t!("crash-maximum", rule = max); }
            v.to_owned()
        }).collect::<Vec<_>>().join(&t!("scan-rule-or"));
        let target = format!("{} {rule}", c.target).trim_end().to_owned();
        let owner = &c.owner;
        notes.push(match &c.found {
            None => t!("crash-fabric-missing", owner = owner, target = target),
            Some(found) if c.conflict => t!("crash-fabric-conflict", owner = owner, target = target, found = found),
            Some(found) => t!("crash-fabric-version", owner = owner, target = target, found = found),
        });
        for (id, name) in [(&c.owner_id, &c.owner), (&c.target_id, &c.target)] {
            if !seen.insert(id) { continue; }
            if let Some(i) = mods.by_id(id) {
                let it = &mods.items[i];
                if it.enabled && let Some((_, version)) = it.local.provides.iter().find(|(key, _)| key == id)
                    && !version.is_empty()
                {
                    now.push(format!("{} {version}", if it.local.id == *id { it.name() } else { name }));
                    continue;
                }
            }
            now.push(t!("crash-fabric-unknown", name = name));
        }
    }
    if !now.is_empty() {
        notes.push(t!("crash-fabric-now", list = now.join(" · ")));
    }
    // Ignore order and suggestions. A later file change or language switch cannot change this key.
    let signature = if causes.is_empty() {
        rest.join("|")
    } else {
        causes.iter().map(|c| format!("{}|{}|{}|{}|{}|{}", c.owner_id, c.owner, c.target_id, c.constraint, c.conflict, c.found.as_deref().unwrap_or("")))
            .collect::<Vec<_>>().join("\n")
    };
    (signature, notes)
}

/// Newest files in `dir` whose names fit, newest first.
fn newest(dir: &Path, fits: impl Fn(&str) -> bool, n: usize) -> Vec<PathBuf> {
    let mut v: Vec<(u64, PathBuf)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| fits(&e.file_name().to_string_lossy()))
        .map(|e| (mtime(&e.path()), e.path()))
        .collect();
    v.sort_by_key(|(t, _)| Reverse(*t));
    v.into_iter().take(n).map(|(_, p)| p).collect()
}

/// A crash report, in `crash-reports`.
fn report_file(name: &str) -> bool {
    name.ends_with(".txt")
}

/// Java's own crash file, in the game's folder.
fn java_file(name: &str) -> bool {
    name.starts_with("hs_err_pid") && name.ends_with(".log")
}

/// Every crash the game folder remembers, grouped by cause, the ones still happening first.
pub fn analyse(root: &Path, r: &Report, batches: &[Batch]) -> Vec<Group> {
    let mods = Mods::new(&r.items);
    let mut names = Names::new(root);
    let reports = newest(&root.join("crash-reports"), report_file, 10);
    // One file at a time: a report is read, understood and let go.
    // An empty report (the game closed before it was written) says nothing: it is no card of its own.
    let read = |p: &Path| fs::read_to_string(p).ok().filter(|t| !t.trim().is_empty());
    let (mut list, mut asks): (Vec<Crash>, Vec<cause::Ask>) = Default::default();
    for p in &reports {
        let Some(text) = read(p) else { continue };
        let told = cause::told(&text);
        let crash = read_report(p, &text, &told, r, &mods, &mut names);
        asks.extend(cause::Ask::new(list.len(), p, &text, told));
        list.push(crash);
    }
    let latest_path = root.join("logs").join("latest.log");
    let latest = read_log(lines(&latest_path, 64 << 20), true, &asks);
    // Local time: a crash report gives both its own time and the file's; else the last log line and the file's.
    let offset = reports
        .iter()
        .find_map(|p| {
            let local = lines(p, 1 << 16).find_map(|l| l.strip_prefix("Time: ").map(String::from))?;
            Some(parse_local(local.trim())? - mtime(p) as i64)
        })
        .or_else(|| {
            let diff = (latest.last? - (mtime(&latest_path) % 86400) as i64).rem_euclid(86400);
            Some(if diff > 14 * 3600 { diff - 86400 } else { diff })
        })
        .map_or(0, |d| (d as f64 / 900.0).round() as i64 * 900);

    let sessions = sessions(root, offset, latest, &asks);
    // The reports that left the real error out are read again, now with it.
    for (k, ask) in asks.iter().enumerate() {
        let c = &list[ask.crash];
        let time = parse_local(&c.time).unwrap_or(c.unix as i64 + offset);
        let told = sessions.iter().find_map(|s| s.heard.answer(k, ask, time - parse_local(&s.local)?));
        if let Some((told, text)) = told.and_then(|t| Some((t, read(&c.path)?))) {
            list[ask.crash] = read_report(&c.path.clone(), &text, &told, r, &mods, &mut names);
        }
    }
    for p in newest(root, java_file, 5) {
        let text: Vec<String> = lines(&p, 8 << 20).collect();
        list.push(read_driver(&p, &text.join("\n"), &mods, offset));
    }
    for (k, s) in sessions.iter().enumerate() {
        let Some((first, rest)) = &s.failed else { continue };
        // A crash report written during this game tells more: skip the log then.
        let end = sessions.get(k + 1).map_or(u64::MAX, |n| n.start);
        if list.iter().any(|c| c.source == Source::Report && c.unix >= s.start && c.unix < end) {
            continue;
        }
        let (signature, resolution) = resolution(rest, &mods);
        let mut hits = Vec::new();
        for l in std::iter::once(first).chain(rest).filter(|_| resolution.is_empty()) {
            for id in named_ids(l) {
                if let Some(i) = mods.by_id(id) {
                    hit(&mut hits, Some(i), id, Why::Named);
                }
            }
        }
        let suspects = order(hits.into_iter().map(|(i, id, why)| mods.suspect(i, &id, why, &HashMap::new())).collect());
        list.push(Crash {
            source: Source::Startup,
            path: s.path.clone(),
            time: s.local.clone(),
            unix: s.start,
            title: first.clone(),
            error: rest.first().cloned().unwrap_or_default(),
            details: rest.clone(),
            suspects,
            key: format!("startup|{}|{signature}", key("", first, "")),
            resolution,
            ..Default::default()
        });
    }
    let bad: HashSet<usize> = list.iter().filter_map(|c| sessions.iter().rposition(|s| s.start <= c.unix)).collect();
    // A game with a crash in it was not calm, however far its log was read.
    let games: Vec<(u64, Option<bool>)> = sessions.iter().enumerate().map(|(k, s)| (s.start, if bad.contains(&k) { Some(false) } else { s.played })).collect();
    let mut groups = group(list, &games, batches, now());
    let pc = crate::os::pc_memory();
    let java = groups.iter().any(|g| g.crashes.iter().any(|c| c.gpu.is_some())).then(|| game_java(&r.profile.launcher_home(root), &r.profile.mc)).flatten();
    for g in &mut groups {
        g.launcher = r.profile.launcher.clone();
        if g.newest().source == Source::Startup {
            let latest = g.newest().unix;
            let starts = |from, to| sessions.iter().filter(|s| s.started && s.start > from && s.start < to).count();
            g.calm = starts(latest, u64::MAX);
            g.came_back = g.crashes.windows(2).any(|w| starts(w[1].unix, w[0].unix) > 0);
        }
        if g.newest().resolution.is_empty() {
            g.changed = changed(g, &sessions, &bad, &mods);
        } else {
            g.after = None; // the specific conflict is not evidence against a recent batch
        }
        let short = |c: &Crash| c.source == Source::NoMemory || c.says("OutOfMemoryError");
        if g.crashes.iter().any(short) {
            let more = g.newest().source != Source::NoMemory;
            g.memory = crate::launcher::official::memory(root, &r.profile).map(|now| Memory { now, pc, give: give(now, pc, more) });
        }
        for gpu in g.crashes.iter_mut().filter_map(|c| c.gpu.as_mut()) {
            gpu.java = java.clone();
        }
    }
    groups.sort_by_key(|g| (g.quiet(), Reverse(g.newest().unix)));
    groups
}

// ---------- watching while the window is open ----------

/// The files `analyse` reads, told apart without reading them: the crash reports and Java's own crash files (by name,
/// size and time), and the last game's log, which grows while the game runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    files: u64,
    log: Option<(u64, SystemTime)>,
}

/// The crash files as they are now: a look into two folders and at one file, cheap enough for every few seconds.
pub fn stamp(root: &Path) -> Stamp {
    let files = |dir: &Path, fits: fn(&str) -> bool| -> u64 {
        fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| fits(&e.file_name().to_string_lossy()))
            .map(|e| {
                let m = e.metadata().ok();
                let mut h = DefaultHasher::new();
                (e.file_name(), m.as_ref().map(fs::Metadata::len), m.and_then(|m| m.modified().ok())).hash(&mut h);
                h.finish()
            })
            .fold(0, u64::wrapping_add) // the same whatever order the folder lists them in
    };
    let log = fs::metadata(root.join("logs").join("latest.log")).ok().and_then(|m| Some((m.len(), m.modified().ok()?)));
    Stamp { files: files(&root.join("crash-reports"), report_file).wrapping_add(files(root, java_file)), log }
}

/// What a look at the crash files says to do (`Watch::next`).
#[derive(Debug, PartialEq)]
pub enum Next {
    Read, // read the crashes again now
    Soon, // they have just changed: look again in a moment, once they are written
    Wait,
}

/// When to read the crashes again while the window is open, looked at every few seconds with whether the game is
/// open: once the crash files differ from what the crashes shown were read from and have stayed the same since the
/// look before, so that nothing is read half written. While the game runs, only the crash files count (some mods keep
/// the game going after a crash); its log grows all the time. Once it is closed, the log counts too: a start the mod
/// loader refused leaves nothing else, a start too short to be seen open included, and a calm game moves a crash to
/// the old ones.
#[derive(Debug, Default)]
pub struct Watch {
    last: Option<Stamp>, // at the look before
    reading: bool,       // the crashes are being read again
    heard: Option<u64>,  // when the newest crash shown so far happened; None: none of this game's reports came yet
}

impl Watch {
    /// `read`: the files the crashes shown were read from (`Report::crashes_at`); `now`: as they are.
    pub fn next(&mut self, read: Stamp, now: Stamp, running: bool) -> Next {
        let same = |a: &Stamp, b: &Stamp| a.files == b.files && (running || a.log == b.log);
        let last = self.last.replace(now);
        if self.reading || same(&read, &now) {
            return Next::Wait;
        }
        match last {
            Some(l) if same(&l, &now) => {
                self.reading = true;
                Next::Read
            }
            Some(l) if same(&l, &read) => Next::Soon,
            // Still changing: the game may be open, unseen. Looked at again in a few seconds.
            _ => Next::Wait,
        }
    }

    /// The crashes read again came, or were let go because a newer report came meanwhile.
    pub fn read(&mut self) {
        self.reading = false;
    }

    /// The newest crash still happening, if it is newer than every crash shown before: to be told about, once. The
    /// crashes of a game's first report are only shown.
    pub fn news<'a>(&mut self, groups: &'a [Group]) -> Option<&'a Crash> {
        let top = groups.iter().map(|g| g.newest().unix).max().unwrap_or(0);
        let before = self.heard.replace(self.heard.map_or(top, |h| h.max(top)))?;
        groups.iter().filter(|g| g.on_home()).map(Group::newest).filter(|c| c.unix > before).max_by_key(|c| c.unix)
    }
}

/// Mod ids a loader names in its message: "'Sodium' (sodium)", "provided by 'xaerominimap'", "for mod sodium".
fn named_ids(line: &str) -> Vec<&str> {
    let ok = |s: &str| !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-".contains(c));
    let mut out: Vec<&str> = line.split('(').skip(1).filter_map(|p| p.split(')').next()).filter(|s| ok(s)).collect();
    for marker in ["provided by '", "for mod ", "from mod "] {
        if let Some(rest) = line.split(marker).nth(1) {
            let id = rest.split(['\'', ' ', ',', ':', ']', ')']).next().unwrap_or("");
            if ok(id) {
                out.push(id);
            }
        }
    }
    let mut seen = HashSet::new();
    out.retain(|id| !BUILTIN.contains(id) && seen.insert(*id));
    out
}

/// The card the game ran on ("Graphics Device"), and one with at least twice its memory that the computer
/// also has. Nothing when the card it ran on is not in the list: no guessing.
fn weaker_card(device: &str, cards: &[(String, f64)]) -> Option<(String, String)> {
    let used = cards.iter().find(|c| !c.0.is_empty() && device.contains(c.0.as_str()))?;
    let best = cards.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    (best.0 != used.0 && best.1 >= 2048.0 && best.1 >= 2.0 * used.1).then(|| (used.0.clone(), best.0.clone()))
}

/// "x/y/Z has been compiled by a more recent version of the Java Runtime (class file version 69.0), this
/// version of the Java Runtime only recognizes class file versions up to 65.0" -> ("x.y.Z", 25, 21).
fn java_wanted(text: &str) -> Option<(String, u32, u32)> {
    let l = text.lines().find(|l| l.contains("UnsupportedClassVersionError"))?;
    let class = l.split("UnsupportedClassVersionError: ").nth(1)?.split_whitespace().next()?.replace('/', ".");
    let num = |after: &str| -> Option<u32> { l.split(after).nth(1)?.split(['.', ')', ' ']).next()?.parse().ok() };
    Some((class, num("class file version ")?.checked_sub(44)?, num("up to ")?.checked_sub(44)?))
}

/// The first class (or method, or field of one) that some code looked for and did not find.
fn missing_in(text: &str, mods: &Mods) -> Option<Missing> {
    const MARKS: [(&str, bool); 4] = [("NoClassDefFoundError: ", false), ("ClassNotFoundException: ", false), ("NoSuchMethodError: ", true), ("NoSuchFieldError: ", true)];
    text.lines().find_map(|l| {
        let (rest, member) = MARKS.iter().find_map(|&(m, member)| l.split(m).nth(1).map(|r| (r, member)))?;
        let class = if member { member_class(rest) } else { rest.split_whitespace().next().unwrap_or("").replace('/', ".") };
        if !class.contains('.') || class.starts_with("java.") {
            return None;
        }
        const NOT_MODS: [(&str, &str); 5] = [("net.minecraft.", "Minecraft"), ("com.mojang.", "Minecraft"), ("net.neoforged.", "NeoForge"), ("net.minecraftforge.", "Forge"), ("net.fabricmc.loader.", "Fabric Loader")];
        let game = NOT_MODS.iter().find(|(p, _)| class.starts_with(p));
        let owner = if let Some((_, name)) = game { Some(name.to_string()) } else { mods.by_class(&class).map(|i| mods.items[i].name().to_string()) };
        Some(Missing { class, owner, member })
    })
}

/// "'void net.x.Y.z(int)'" or "net.x.Y.z(I)V" -> "net.x.Y"; "Class net.x.Y does not have member field 'int z'" -> "net.x.Y".
fn member_class(rest: &str) -> String {
    let rest = rest.trim().trim_matches('\'');
    if let Some(c) = rest.strip_prefix("Class ") {
        return c.split_whitespace().next().unwrap_or("").to_string();
    }
    let full = rest.split('(').next().unwrap_or("").split_whitespace().last().unwrap_or("");
    full.rsplit_once('.').map_or(String::new(), |(c, _)| c.to_string())
}

/// How the game where this crash first came differed from the last game that went without any crash:
/// mods put in, taken out or of another version, resource packs switched on or off.
fn changed(g: &Group, sessions: &[Session], bad: &HashSet<usize>, mods: &Mods) -> Option<Changed> {
    let first = g.crashes.last()?.unix;
    let k = sessions.iter().rposition(|s| s.start <= first)?;
    let now = &sessions[k];
    let then = sessions[..k].iter().enumerate().rev().find(|(j, s)| !bad.contains(j) && !s.mods.is_empty())?.1;
    if now.mods.is_empty() {
        return None; // a start the loader refused lists no mods
    }
    let blamed: HashSet<&str> = g.crashes.iter().flat_map(|c| &c.suspects).filter(|s| !s.engine).map(|s| s.id.as_str()).collect();
    let pairs = |s: &Session| s.mods.iter().map(|(a, b)| (a.clone(), b.clone())).collect::<HashMap<String, String>>();
    let (old, new) = (pairs(then), pairs(now));
    let mut list = Vec::new();
    for id in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
        let (a, b) = (old.get(id), new.get(id));
        if a == b {
            continue;
        }
        // A mod id (Fabric's list), or a file name (NeoForge's and Forge's).
        let it = mods.by_id(id).or_else(|| mods.items.iter().position(|it| it.file == *id)).map(|i| &mods.items[i]);
        let name = match id.as_str() {
            "minecraft" => "Minecraft",
            "fabricloader" => "Fabric Loader",
            "java" => "Java",
            _ => it.map_or(id.as_str(), |it| it.name()),
        };
        list.push(Change {
            pack: false,
            name: name.to_string(),
            then: a.cloned(),
            now: b.cloned(),
            path: it.map(|it| it.path.clone()),
            suspect: blamed.contains(id.as_str()) || it.is_some_and(|it| blamed.contains(it.local.id.as_str())),
            library: BUILTIN.contains(&id.as_str()) || it.is_some_and(crate::game::model::is_library),
        });
    }
    if let (Some(a), Some(b)) = (&then.packs, &now.packs) {
        let on = b.iter().filter(|p| !a.contains(p)).map(|p| (p, true));
        for (name, on) in on.chain(a.iter().filter(|p| !b.contains(p)).map(|p| (p, false))) {
            let it = mods.items.iter().find(|it| it.kind == Kind::Pack && &it.file == name);
            let path = it.map(|it| it.path.clone());
            list.push(Change { pack: true, name: name.clone(), then: (!on).then(String::new), now: on.then(String::new), path, suspect: false, library: false });
        }
    }
    list.sort_by_key(|c| (!c.suspect, c.library));
    Some(Changed { calm: then.local.clone(), list })
}

/// What to set the game's memory to, in GB: after it ran out, half as much again and at least 2 GB more;
/// after the computer ran out, half of the computer's when the game is set to more. Never more than half
/// of the computer, nor more than 16 GB. Nothing when that is no better.
fn give(now: u32, pc: u32, more: bool) -> Option<u32> {
    let cap = crate::launcher::official::memory_cap(pc);
    let to = if more { (now + 2048).max(now * 3 / 2).div_ceil(1024).min(cap) } else { cap };
    let better = if more { to * 1024 > now } else { to * 1024 < now };
    (pc > 0 && to >= 2 && better).then_some(to)
}

/// The Java the launcher starts this game with: its javaw.exe, in the Microsoft Store launcher's folder
/// or in the classic launcher's.
fn game_java(root: &Path, mc: &str) -> Option<PathBuf> {
    let text = fs::read_to_string(root.join("versions").join(mc).join(format!("{mc}.json"))).ok()?;
    let name = json_str(&text[text.find("\"javaVersion\"")?..], "component")?;
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    let store = std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Packages").join(crate::launcher::official::STORE).join("LocalCache").join("Local").join("runtime"));
    [store, Some(root.join("runtime"))].into_iter().flatten().map(|b| b.join(&name).join("windows-x64").join(&name).join("bin").join("javaw.exe")).find(|p| p.is_file())
}

/// `games`: when each game started, and whether it was calm (into a world, closed the normal way). A game
/// whose log was not read to the end (None) is an old one, eight games or more ago, without a crash: it counts
/// as calm for "gone", but "it came back" needs a game known to be calm.
fn group(mut list: Vec<Crash>, games: &[(u64, Option<bool>)], batches: &[Batch], now: u64) -> Vec<Group> {
    list.sort_by_key(|c| Reverse(c.unix));
    let mut groups: Vec<Group> = Vec::new();
    for c in list {
        match groups.iter_mut().find(|g| g.crashes[0].key == c.key) {
            Some(g) => g.crashes.push(c),
            None => groups.push(Group { crashes: vec![c], ..Default::default() }),
        }
    }
    let at = |b: &Batch| now.saturating_sub(b.age);
    let calm = |from: u64, to: u64, sure: bool| {
        games.iter().filter(|&&(s, played)| s > from + 5 && s < to && (played == Some(true) || (!sure && played.is_none()))).count()
    };
    for g in &mut groups {
        let (newest, first) = (g.crashes[0].unix, g.crashes[g.crashes.len() - 1].unix);
        g.calm = calm(newest, u64::MAX, false);
        g.later = games.iter().filter(|&&(s, _)| s > newest + 5).count();
        g.came_back = g.crashes.windows(2).any(|w| calm(w[1].unix, w[0].unix, true) > 0);
        // Changes made in the three days before it first happened: the newest of them.
        g.after = batches.iter().filter(|b| at(b) < first && first - at(b) < 3 * 86400).min_by_key(|b| b.age).cloned();
        g.changed_since = batches.iter().filter(|b| at(b) > newest).map(|b| b.age).min();
    }
    groups.sort_by_key(|g| (g.quiet(), Reverse(g.crashes[0].unix)));
    groups
}

/// What to try, in plain words, most useful first; some with a button that does it.
pub fn advice(g: &Group) -> Vec<Tip> {
    if !g.newest().resolution.is_empty() {
        return g.newest().resolution.iter().map(|text| Tip { text: text.clone(), help: None }).collect();
    }
    let real: Vec<&Suspect> = g.newest().suspects.iter().filter(|s| !s.engine).collect();
    let mut out: Vec<Tip> = memory_tip(g).into_iter().collect();
    error_tips(g, &real, &mut out);
    cause_tips(g, &real, &mut out);
    out
}

/// Does one of the group's crashes have these words?
fn said(g: &Group, s: &str) -> bool {
    g.crashes.iter().any(|c| c.says(s))
}

/// Memory: the game's own, or the whole computer's.
fn memory_tip(g: &Group) -> Option<Tip> {
    let c = g.newest();
    let gb = |mb: u32| (mb + 512) / 1024;
    let tip = |text: String, help: Option<Help>| Some(Tip { text, help });
    if c.source == Source::NoMemory {
        let less = g.memory.and_then(|m| m.give.filter(|&x| x * 1024 < m.now).map(|x| (m, x)));
        let text = match less {
            Some((m, x)) => t!("crash-pc-memory-too-much", now = gb(m.now), pc = gb(m.pc), give = x),
            None => t!("crash-pc-memory"),
        };
        return tip(text, less.map(|(_, x)| Help::Memory(x)));
    }
    if !said(g, "OutOfMemoryError") {
        return None;
    }
    match g.memory {
        Some(Memory { now, pc, give: Some(x) }) if x * 1024 > now => tip(t!("crash-memory-give", now = gb(now), give = x, pc = gb(pc)), Some(Help::Memory(x))),
        Some(Memory { now, pc, .. }) if pc > 0 => tip(t!("crash-memory-max", now = gb(now), pc = gb(pc)), None),
        _ => {
            // The report says it as "12288 MiB".
            let had = c.memory.strip_suffix(" MiB").and_then(|mb| mb.parse::<u64>().ok());
            let text = match (crate::launcher::others::title(&g.launcher), had) {
                ("", None) => t!("crash-memory-launcher"),
                ("", Some(mb)) => t!("crash-memory-launcher-had", mb = mb),
                (launcher, None) => t!("crash-memory-other", launcher = launcher),
                (launcher, Some(mb)) => t!("crash-memory-other-had", mb = mb, launcher = launcher),
            };
            tip(text, None)
        }
    }
}

/// What the error itself says is wrong, and what the kind of crash tells.
fn error_tips(g: &Group, real: &[&Suspect], out: &mut Vec<Tip>) {
    let c = g.newest();
    let mut say = |text: String, help: Option<Help>| out.push(Tip { text, help });
    let versions = |s: &Suspect| s.path.clone().map(Help::Versions);
    if let Some((need, have)) = g.crashes.iter().find_map(|c| c.java) {
        match c.suspects.iter().find(|s| s.why == Why::Named) {
            Some(s) => say(t!("crash-java-mod", name = &s.name, need = need, have = have), versions(s)),
            None => say(t!("crash-java-some", need = need, have = have), None),
        }
    } else if said(g, "UnsupportedClassVersionError") {
        say(t!("crash-java-newer"), None);
    }
    if let Some(m) = g.crashes.iter().find_map(|c| c.missing.as_ref()) {
        let caller = real.iter().copied().find(|s| matches!(s.why, Why::Code | Why::Named) && m.owner.as_ref() != Some(&s.name));
        // The mod that looked, by its name, or "some mod".
        let (who, name) = caller.map_or(("some", ""), |s| ("named", s.name.as_str()));
        let part = m.class.rsplit_once('.').map_or(m.class.as_str(), |(p, _)| p);
        match m.owner.as_deref() {
            Some("Minecraft") => say(t!("crash-missing-in-game", who = who, name = name), caller.and_then(versions)),
            Some(o) => say(t!("crash-missing-in-mod", who = who, name = name, owner = o), caller.and_then(versions)),
            None => say(t!("crash-missing-mod", who = who, name = name, part = part), None),
        }
    }
    if let Some(s) = c.suspects.iter().find(|s| s.why == Why::Named) {
        if said(g, cause::MIXIN) || said(g, "Mixin apply") {
            say(t!("crash-mixin", name = &s.name), versions(s));
        } else if c.source == Source::Report && g.crashes.iter().all(|c| c.java.is_none() && c.missing.is_none()) {
            say(t!("crash-loading", name = &s.name), versions(s));
        }
    }
    if said(g, "No space left on device") || said(g, "not enough space on the disk") {
        say(t!("crash-disk-full"), Some(Help::Cleanup));
    }
    if let Some(gpu) = g.crashes.iter().find_map(|c| c.gpu.as_ref()) {
        let java = if gpu.java.is_some() { "found" } else { "unknown" };
        let text = t!("crash-gpu", used = &gpu.used, better = &gpu.better, java = java, os = crate::os::NAME, browse = sys!("crash-browse"), high = sys!("crash-high-performance"));
        say(text, Some(Help::Graphics(gpu.java.clone())));
    }
    match c.source {
        Source::Driver => {
            let who = vendor(c.title.split('[').nth(1).unwrap_or(""));
            say(if who.is_empty() { t!("crash-driver") } else { t!("crash-driver-vendor", vendor = who) }, None);
        }
        Source::Startup => say(t!("crash-startup"), None),
        Source::Report | Source::NoMemory => {}
    }
}

/// What to switch off to find the cause: the shaders, the first real suspect, a resource pack.
fn cause_tips(g: &Group, real: &[&Suspect], out: &mut Vec<Tip>) {
    let c = g.newest();
    let mut say = |text: String| out.push(Tip { text, help: None });
    let shaders = g.shaders();
    let shader_loader = |s: &Suspect| matches!(s.id.as_str(), "iris" | "oculus");
    let mut blame_shaders = false;
    if shaders.len() > 1 && shaders.contains(&"(off)") {
        say(t!("crash-shaders-not-it"));
    } else if !shaders.is_empty() && !shaders.contains(&"(off)") && (g.crashes.len() > 1 || c.suspects.iter().any(shader_loader)) {
        let names = shaders.iter().map(|s| t!("common-quote", text = s)).collect::<Vec<_>>().join(&t!("common-list-sep"));
        say(if g.quiet() { t!("crash-shaders-on", names = &names) } else { t!("crash-shaders-try", names = &names) });
        blame_shaders = true;
    }
    // With shaders blamed, "switch Iris off" would only say the same thing the hard way.
    let left: Vec<&Suspect> = real.iter().copied().filter(|s| !(blame_shaders && shader_loader(s))).collect();
    // Nobody is named, and the report shows several mods at work: none of them is to be told apart from the others.
    let several = left.iter().filter(|s| s.enabled).count() > 1 && !left.iter().any(|s| matches!(s.why, Why::Named | Why::Owner));
    match left.first() {
        // A crash that stopped coming back needs no experiments.
        _ if g.quiet() => {}
        Some(s) if s.path.is_none() => say(t!("crash-suspect-gone", name = &s.name)),
        Some(s) if !s.then.is_empty() && !s.now.is_empty() && s.then != s.now => say(t!("crash-suspect-updated", name = &s.name, then = &s.then, now = &s.now)),
        Some(s) if s.enabled && several => say(t!("crash-suspect-several", name = &s.name)),
        Some(s) if s.enabled => say(t!("crash-suspect-off", name = &s.name)),
        None if c.source == Source::Report && c.suspects.is_empty() && c.missing.is_none() => say(t!("crash-no-suspect")),
        None if c.source == Source::Report && real.is_empty() => say(t!("crash-only-engine")),
        _ => {}
    }
    if let Some((name, _)) = c.packs.first().filter(|_| !g.quiet()) {
        say(t!("crash-pack", name = name));
    }
}

// ---------- time ----------

/// Seconds -> "2026-11-02 19:07:34".
pub fn time_text(t: i64) -> String {
    let [y, m, d, h, mi, s] = crate::time::civil(t);
    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

fn local_text(unix: u64, offset: i64) -> String {
    time_text(unix as i64 + offset)
}

/// "2026-11-02 19:07:34" -> seconds, counting it as UTC.
fn parse_local(s: &str) -> Option<i64> {
    crate::time::secs_of(s)
}

/// "2026-11-02 19:07:34" -> "2 ноября, 19:07".
pub fn when(local: &str) -> String {
    let month = local.get(5..7).and_then(|m| m.parse::<u32>().ok()).filter(|m| (1..=12).contains(m));
    let (Some(m), Some(d), Some(t)) = (month, local.get(8..10).and_then(|d| d.parse::<u32>().ok()), local.get(11..16)) else {
        return local.to_string();
    };
    t!("crash-when", day = d, month = m, time = t)
}

/// The time span of a group: "2 ноября, 19:02–19:07" or "1 ноября, 20:29 — 2 ноября, 19:07". By the times the
/// reports give, not by the order of the files: a copied game folder gives them all new dates.
pub fn span(g: &Group) -> String {
    let times = || g.crashes.iter().map(|c| c.time.as_str());
    let (Some(first), Some(last)) = (times().min(), times().max()) else { return String::new() };
    if first == last {
        return when(last);
    }
    if first.get(..10) == last.get(..10) {
        return t!("crash-span-day", from = when(first), to = last.get(11..16).unwrap_or(""));
    }
    t!("crash-span-days", from = when(first), to = when(last))
}

#[cfg(test)]
mod tests {
    /// An empty crash report (the game closed before it was written) makes no card that says nothing.
    #[test]
    fn an_empty_report_is_no_crash() {
        let root = crate::testkit::temp("crash-empty");
        std::fs::create_dir_all(root.join("crash-reports")).unwrap();
        std::fs::write(root.join("crash-reports/crash-2026-11-20_10.00.00-client.txt"), " \n").unwrap();
        assert!(super::analyse(&root, &Default::default(), &[]).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The lines Fabric API and NeoForge write when a server refuses the game for its mods (from players' logs in
    /// the issues of fabric-carpet and GlitchCore): the mods' ids under the address the game was joining.
    #[test]
    fn a_server_that_did_not_let_in() {
        let log = [
            "[18:01:10] [Render thread/INFO]: Connecting to play.example.org, 25565",
            "[18:01:11] [Render thread/WARN]: Client disconnected with reason: Server closed",
            "[18:02:00] [Render thread/INFO] [net.minecraft.client.gui.screens.ConnectScreen/]: Connecting to Friends.Example.org, 25570",
            "[18:02:01] [Render thread/WARN] [net.neoforged.neoforge.client.gui.ModMismatchDisconnectedScreen/]: Channel [glitchcore:sync_config] failed to connect: Channel of mod \"GlitchCore\" failed to connect",
            "[18:02:01] [Render thread/WARN] [...ModMismatchDisconnectedScreen/]: Channel [sereneseasons:sync] failed to connect: missing",
            "[18:02:01] [Render thread/WARN] [...ModMismatchDisconnectedScreen/]: Channel [glitchcore:other] failed to connect: missing",
            "[18:02:01] [Render thread/WARN]: Client disconnected with reason: Incompatible client! Please use NeoForge 21.1.219",
            "[18:05:00] [Render thread/INFO]: Connecting to 192.168.1.5, 25565",
            "[18:05:01] [Render thread/ERROR]: Registry entry (carpet:crafting_table) is missing from local registry (minecraft:block_entity_type)",
            "[18:05:01] [Render thread/ERROR]: Registry entry (minecraft:weird) is missing from local registry (minecraft:item)",
            "[18:05:01] [Render thread/ERROR]: Received unknown remote registry (create:recipe_type) from server",
            "[18:05:01] [Render thread/ERROR]: Registry remapping failed!",
        ];
        let r = super::refused(log.iter().map(|l| l.to_string()));
        assert_eq!(r.len(), 2, "{r:?}");
        assert_eq!((r[0].host.as_str(), r[0].port, r[0].ids.clone()), ("friends.example.org", 25570, vec!["glitchcore".to_string(), "sereneseasons".to_string()]));
        assert_eq!((r[1].host.as_str(), r[1].ids.clone()), ("192.168.1.5", vec!["carpet".to_string(), "create".to_string()]));
    }

    use super::*;

    /// A block named in a crash, for a game whose jar the launcher keeps outside `versions` (Prism, ATLauncher).
    #[test]
    fn block_names_from_a_jar_elsewhere() {
        let root = crate::testkit::temp("crash-names");
        let jar = root.join("libraries/client.jar");
        crate::testkit::zip(&jar, &[("assets/minecraft/lang/en_us.json", r#"{"block.minecraft.stone": "Stone"}"#)]);
        let r = Report { profile: crate::game::model::Profile { mc: "1.21.1".into(), jar: Some(jar), ..Default::default() }, ..Default::default() };
        let mods = Mods::new(&r.items);
        assert_eq!(Names::new(&root).of(&r, &mods, "block", "minecraft:stone"), "Stone");
        let _ = std::fs::remove_dir_all(&root);
    }
    use crate::game::model::Local;

    pub(super) fn jar(file: &str, id: &str, packages: &[&str]) -> Item {
        let local = Local {
            id: id.into(),
            name: file.into(),
            version: "1.0".into(),
            loaders: vec!["fabric".into()],
            provides: vec![(id.into(), "1.0".into())],
            packages: packages.iter().map(|p| p.to_string()).collect(),
            ..Default::default()
        };
        crate::testkit::item(&format!("mods/{file}.jar"), local)
    }

    const REPORT: &str = "---- Minecraft Crash Report ----
Time: 2026-11-02 19:07:34
Description: Encountered exception while building chunk meshes

java.lang.NullPointerException: Cannot invoke \"x.ordinal()\" because \"facing\" is null
\tat knot//net.caffeinemc.mods.sodium.client.render.Builder.getVertexBuffer(Builder.java:24)
\tat knot//io.github.deftesthawk.geode.Emissive.quad(Emissive.java:9)
\tat knot//net.minecraft.client.renderer.GameRenderer.handler$dph000$glowmod$bind(GameRenderer.java:598)
\tat knot//net.minecraft.client.renderer.GameRenderer.mixinextras$bridge$render$12(GameRenderer.java)


A detailed walkthrough of the error, its code path and all known details is as follows:
---------------------------------------------------------------------------------------

-- Block being rendered --
Details:
\tBlock: Block{minecraft:iron_ore}
\tBlock location: World: (8912,16,-6256)

-- Last reload --
Details:
\tPacks: vanilla, sodium, file/Glow.zip, file/Other.zip, geode/runtime

-- System Details --
Details:
\tMemory: 4934598656 bytes (4706 MiB) / 9252634624 bytes (8824 MiB) up to 12884901888 bytes (12288 MiB)
\tGraphics card #0 name: Intel(R) UHD Graphics
\tGraphics card #0 VRAM (MiB): 1024.00
\tGraphics card #1 name: NVIDIA GeForce GTX 1650
\tGraphics card #1 VRAM (MiB): 4096.00
\tGraphics Device: Intel(R) UHD Graphics
\tFabric Mods:
\t\tgeode: GEODE Ores 0.9
\t\t\tgeode_impl: GEODE Impl 0.9
\t\tglowmod: Glow Mod 2.0
\t\tsodium: Sodium 0.9.2
\tLoaded Shaderpack: (off)
";

    #[test]
    fn reads_a_crash_report() {
        let items = vec![jar("Sodium", "sodium", &["net.caffeinemc.mods.sodium"]), jar("GEODE", "geode", &["io.github.deftesthawk.geode"])];
        let r = Report { items, ..Default::default() };
        let mods = Mods::new(&r.items);
        let root = std::env::temp_dir().join(format!("modivi-crash-{}", std::process::id()));
        let c = read_report(Path::new("crash.txt"), REPORT, &[], &r, &mods, &mut Names::new(&root));
        assert_eq!(c.target.as_ref().map(|t| (t.what, t.id.as_str())), Some(("блок", "minecraft:iron_ore")));
        assert_eq!((c.shader.as_str(), c.memory.as_str()), ("(off)", "12288 MiB"));
        assert_eq!(c.gpu.as_ref().map(|g| (g.used.as_str(), g.better.as_str())), Some(("Intel(R) UHD Graphics", "NVIDIA GeForce GTX 1650")));
        // GEODE first: Sodium is the renderer every such error passes through. The mixin's mod is gone, but the report knew it.
        let who: Vec<(&str, Why, bool)> = c.suspects.iter().map(|s| (s.name.as_str(), s.why, s.path.is_some())).collect();
        assert_eq!(who, [("GEODE", Why::Code, true), ("Glow Mod", Why::Mixin, false), ("Sodium", Why::Code, true)]);
        assert_eq!(c.suspects[0].then, "0.9");
        assert!(c.suspects[2].engine);
        // The same error with other numbers is the same crash.
        let other = REPORT.replace("19:07:34", "19:02:54").replace("java:24", "java:25");
        assert_eq!(read_report(Path::new("b.txt"), &other, &[], &r, &mods, &mut Names::new(&root)).key, c.key);
    }

    #[test]
    fn neoforge_and_forge_mod_lists() {
        // A crash report's table (NeoForge's five columns): the mixin's mod is named from it, with its version.
        let items = vec![jar("Sodium", "sodium", &["net.caffeinemc.mods.sodium"]), jar("GEODE", "geode", &["io.github.deftesthawk.geode"])];
        let r = Report { items, ..Default::default() };
        let mods = Mods::new(&r.items);
        let root = std::env::temp_dir().join(format!("modivi-crash-neo-{}", std::process::id()));
        let fabric = "\tFabric Mods:\n\t\tgeode: GEODE Ores 0.9\n\t\t\tgeode_impl: GEODE Impl 0.9\n\t\tglowmod: Glow Mod 2.0\n\t\tsodium: Sodium 0.9.2\n";
        let neo = "\tMod List: \n\t\tgeode-0.9.jar                                     |GEODE Ores                    |geode                         |0.9                 |Manifest: NOSIGNATURE\n\t\tglow-2.0.jar                                      |Glow Mod                      |glowmod                       |2.0                 |Manifest: NOSIGNATURE\n";
        assert!(REPORT.contains(fabric));
        let c = read_report(Path::new("crash.txt"), &REPORT.replace(fabric, neo), &[], &r, &mods, &mut Names::new(&root));
        let glow = c.suspects.iter().find(|s| s.why == Why::Mixin).map(|s| (s.name.as_str(), s.then.as_str()));
        assert_eq!(glow, Some(("Glow Mod", "2.0")));

        // Their logs name the files they found, not ids and versions.
        let log = "[22:56:36.903] [main/INFO] [loading.moddiscovery.ModDiscoverer/SCAN]: Found mod file \"neoforge-21.1.228-universal.jar\" [locator: PathBasedLocator[name=neoforge]]
[22:56:36.923] [main/INFO] [loading.moddiscovery.ModDiscoverer/SCAN]: Found mod file \"[1.21.1] SecurityCraft v1.10.1.jar\" [locator: {mods folder locator at C:\\mc\\mods}]
[22:56:37.778] [main/INFO] [loading.moddiscovery.ModDiscoverer/SCAN]: Found library file \"kotlinforforge-5.11.0-all.jar\" [locator: x]
[12:14:52] [main/INFO] [ne.mi.fm.lo.mo.ModDiscoverer/SCAN]: Found mod file jei-1.20.1-forge-15.2.0.jar of type MOD with provider {mods folder locator at C:\\mc\\mods}";
        let l = read_log(log.lines().map(String::from), false, &[]);
        let files: Vec<&str> = l.mods.iter().map(|(f, _)| f.as_str()).collect();
        assert_eq!(files, ["neoforge-21.1.228-universal.jar", "[1.21.1] SecurityCraft v1.10.1.jar", "jei-1.20.1-forge-15.2.0.jar"]);
        assert_eq!(l.first, Some(22 * 3600 + 56 * 60 + 36));
    }

    #[test]
    fn packs_that_change_the_target() {
        let t = |kind, id: &str| Target { kind, what: word(kind), id: id.into(), name: String::new() };
        let names = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<HashSet<String>>();
        let ores = names(&["assets/minecraft/textures/block/iron_ore_e.png", "assets/minecraft/textures/block/deepslate_gold_ore.png"]);
        assert!(touches(&ores, &t("block", "minecraft:iron_ore")));
        assert!(!touches(&ores, &t("block", "minecraft:gold_ore")));
        assert!(!touches(&names(&["assets/minecraft/textures/block/iron_ore_block.png"]), &t("block", "minecraft:iron_ore")));
        let mobs = names(&["assets/minecraft/optifine/cem/zombie_villager.jem", "assets/minecraft/textures/entity/zombie/zombie.png"]);
        assert!(touches(&mobs, &t("mob", "minecraft:zombie")));
        assert!(!touches(&names(&["assets/minecraft/optifine/cem/zombie_villager.jem"]), &t("mob", "minecraft:zombie")));
        let glint = t("picture", "minecraft:textures/misc/enchanted_glint_item.png");
        assert!(touches(&names(&["assets/minecraft/textures/misc/enchanted_glint_item.png"]), &glint));
    }

    #[test]
    fn mixin_names_and_loader_messages() {
        assert_eq!(mixin_ids("handler$dph000$iris$bind"), ["iris"]);
        assert_eq!(mixin_ids("wrapMethod$gja000$sodium-extra$sodiumExtra$renderPaniniWorld"), ["sodium-extra"]);
        assert_eq!(mixin_ids("iris$setupState"), ["iris"]);
        assert!(mixin_ids("render").is_empty());
        assert_eq!(named_ids("\t - Mod 'Sodium Extra' (sodium-extra) 0.5.4 requires any version of fabric-api (fabric-api), which is missing!"), ["sodium-extra", "fabric-api"]);
        assert_eq!(named_ids("Could not execute entrypoint stage 'client' due to errors, provided by 'xaerominimap' at 'x.Y'!"), ["xaerominimap"]);
        assert_eq!(named_ids("Mixin apply for mod sodium failed sodium.mixins.json:X from mod sodium -> net.Y"), ["sodium"]);
    }

    #[test]
    fn refused_start_in_a_log() {
        let log = "[12:00:00] [main/INFO]: Loading Minecraft 26.3 with Fabric Loader 0.20.1
[12:00:01] [main/ERROR]: Incompatible mods found!
net.fabricmc.loader.impl.FormattedException: Some of your mods are incompatible with the game or each other!
A potential solution has been determined, this may resolve your problem:
\t - Install fabric-api, any version.
More details:
\t - Mod 'Sodium Extra' (sodium-extra) 0.5.4 requires any version of fabric-api, which is missing!
\tat net.fabricmc.loader.impl.FormattedException.ofLocalized(FormattedException.java:51) ~[fabric-loader.jar:?]
[12:00:02] [main/INFO]: Stopping!";
        let read = read_log(log.lines().map(String::from), true, &[]);
        let (first, rest) = read.failed.unwrap();
        assert_eq!(first, "Incompatible mods found!");
        assert_eq!(rest.len(), 5);
        assert!(rest[4].contains("(sodium-extra)"));
        let (_, notes) = resolution(&rest, &Mods::new(&[]));
        assert_eq!(notes[0], t!("crash-fabric-missing", owner = "Sodium Extra 0.5.4", target = "fabric-api"));
        assert_eq!((read.first, read.last), (Some(12 * 3600), Some(12 * 3600 + 2)));
        // A refused start closes the game the normal way too, but no world was opened: not a calm game.
        assert!(!read.world && read.clean);
        let calm = "[12:00:00] [main/INFO]: Loading Minecraft 26.3
[12:01:00] [Server thread/INFO]: Starting integrated minecraft server version 26.3
[13:00:00] [Server thread/INFO]: Stopping server
[13:00:03] [Render thread/INFO]: Stopping!";
        let read = read_log(calm.lines().map(String::from), true, &[]);
        assert!(read.world && read.clean);
        assert!(read_log("[12:00:00] [main/INFO]: Loading Minecraft".lines().map(String::from), true, &[]).failed.is_none());
        // A mixin that did not go in, and the game played on without it.
        let warned = calm.replace("[12:01:00]", "[12:00:30] [main/WARN]: Mixin apply for mod glow failed glow.mixins.json:X from mod glow -> net.Y\n[12:01:00]");
        assert!(read_log(warned.lines().map(String::from), true, &[]).failed.is_none());
        assert!(read_log(warned.lines().take(2).map(String::from), true, &[]).failed.is_some());
    }

    /// Forge and NeoForge write the day in `latest.log` as well, the month in the system's language.
    #[test]
    fn a_log_with_the_day_in_it() {
        assert_eq!(tod("[27дек.2026 19:06:20.123] [main/INFO] [x/]: y"), Some(19 * 3600 + 6 * 60 + 20));
        let root = crate::testkit::temp("crash-forge-log");
        let log = "[18Nov2026 11:06:40.100] [main/INFO] [cpw.mods.modlauncher.Launcher/MODLAUNCHER]: ModLauncher running
[18Nov2026 11:06:41.100] [main/ERROR] [mixin/]: Mixin apply for mod glow failed glow.mixins.json:X from mod glow -> net.Y
[18Nov2026 11:06:42.100] [main/INFO] [x/]: the end
";
        put(&root.join("logs/latest.log"), log.as_bytes(), T0 + 2);
        let groups = analyse(&root, &Report::default(), &[]);
        assert_eq!(groups.iter().map(|g| (g.newest().source, g.newest().unix)).collect::<Vec<_>>(), [(Source::Startup, T0)]);
        let menu = format!("{log}[18Nov2026 11:07:42.100] [Render thread/INFO] [net.minecraft.client.Minecraft/]: Stopping!");
        assert!(read_log(menu.lines().map(String::from), true, &[]).menu);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn groups_and_calm_and_changes() {
        let c = |key: &str, unix: u64, shader: &str| Crash { unix, shader: shader.into(), key: key.into(), ..Default::default() };
        let now = 1_000_000;
        let batch = |age| Batch { age, journal: true, ..Default::default() };
        // "a": three times, with a shader and without; games started twice since. "b": once, after a change an hour before.
        let list = vec![c("a", 100_000, "photon.zip"), c("a", 100_300, "(off)"), c("a", 100_600, "x.zip"), c("b", 900_000, "")];
        // Games: the ones with Some(false) only showed the menu, crashed, or are still open.
        let games = [(99_000, Some(true)), (100_000, Some(false)), (200_000, Some(true)), (300_000, Some(false)), (890_000, Some(true))];
        let g = group(list, &games, &[batch(now - 896_400), batch(10)], now);
        assert_eq!((g[0].crashes[0].key.as_str(), g[0].quiet()), ("b", false));
        assert_eq!(g[0].after.as_ref().map(|b| b.age), Some(now - 896_400));
        assert_eq!(g[0].changed_since, Some(10));
        assert_eq!((g[1].crashes.len(), g[1].calm, g[1].later, g[1].quiet(), g[1].came_back), (3, 2, 3, true, false));
        assert_eq!(g[1].shaders(), ["x.zip", "(off)", "photon.zip"]);
        assert!(advice(&g[1]).iter().any(|a| a.text.starts_with("Шейдеры ни при чём")));
        // Gone for a calm game, then back; since then, only the menu: not gone.
        let back = group(vec![c("x", 1_000, ""), c("x", 5_000, "")], &[(500, Some(false)), (2_000, Some(true)), (6_000, Some(false))], &[], now);
        assert_eq!((back[0].came_back, back[0].later, back[0].quiet()), (true, 1, false));
        // A game too old to have been read to the end counts as calm.
        assert!(group(vec![c("y", 1_000, "")], &[(2_000, None)], &[], now)[0].quiet());
        // But it is not proof that a crash went away and came back.
        assert!(!group(vec![c("z", 1_000, ""), c("z", 5_000, "")], &[(2_000, None)], &[], now)[0].came_back);
    }

    #[test]
    fn one_string_from_json_text() {
        let text = r#"{ "block.minecraft.stone": "Камень", "block.minecraft.iron_ore" : "Железная \"руда\"", "n": 5 }"#;
        assert_eq!(json_str(text, "block.minecraft.iron_ore").as_deref(), Some("Железная \"руда\""));
        assert_eq!(json_str(text, "block.minecraft.stone").as_deref(), Some("Камень"));
        assert_eq!(json_str(text, "n"), None);
        assert_eq!(json_str(text, "block.minecraft.gold_ore"), None);
    }

    #[test]
    fn words_to_look_a_crash_up() {
        let iris = "net.irisshaders.iris.pipeline.programs.ExtendedShader.getGlintSamplerFor";
        assert_eq!(telling(iris), Some("getGlintSamplerFor"));
        assert_eq!(telling("net.minecraft.client.renderer.GameRenderer.render"), None);
        assert_eq!(telling("x.Y.lambda$new$0"), None);
        let e = "java.lang.IllegalStateException: Close the existing render pass before performing additional commands";
        assert_eq!(message_words(e), "Close the existing render pass before performing additional");
        let npe = "java.lang.NullPointerException: Cannot invoke \"net.x.Facing.ordinal()\" because \"facing\" is null";
        assert_eq!(message_words(npe), "Cannot invoke is null");
        for private in [
            r"IOException: C:\Users\Jane Violet Doe\Saved Games\World Name\file.txt (Access is denied)",
            "Error: Failed to load world of Violet",
            "Error: Cannot invoke something because Violet is null",
            "Error: player Violet joined a server",
            "Ошибка: Игрок Виолетта открыла мир",
        ] {
            let query = message_words(private);
            assert!(!query.contains("Violet") && !query.contains("Виолетта"), "{query}");
        }
        assert_eq!(message_words("Error: player Violet joined a server"), "");
        assert_eq!(message_words("Error: Failed to load world of Violet"), "Failed to load");
        // Paths (and a user name in them) never go into a search.
        let path = "java.io.FileNotFoundException: C:\\Users\\someone\\AppData\\x.txt (Access is denied)";
        assert_eq!(message_words(path), "Access is denied");
        assert_eq!(message_words("java.lang.StackOverflowError"), "");
        assert_eq!(github_repo("https://github.com/IrisShaders/Iris/issues").as_deref(), Some("IrisShaders/Iris"));
        assert_eq!(github_repo("https://github.com/x/y").as_deref(), Some("x/y"));
        assert_eq!(github_repo("https://discord.gg/abc"), None);
        assert_eq!(github_repo("https://github.com/x"), None);
    }

    #[test]
    fn what_changed_since_a_calm_game() {
        let log = "[18:39:35] [main/INFO]: Loading 4 mods:
\t- fabricloader 0.20.1
\t- minecraft 26.3
\t- sodium 0.9.2
\t   \\-- sodium-api 1.0
\t- voxy 0.2.6
[18:39:36] [main/INFO]: SpongePowered MIXIN Subsystem
[18:40:03] [Render thread/INFO]: Reloading ResourceManager: vanilla, sodium, file/Fresh.zip, geo/runtime
[18:40:04] [Render thread/INFO]: not read: the start is known";
        let l = read_log(log.lines().map(String::from), false, &[]);
        let listed: Vec<String> = l.mods.iter().map(|(a, b)| format!("{a} {b}")).collect();
        assert_eq!(listed, ["fabricloader 0.20.1", "minecraft 26.3", "sodium 0.9.2", "voxy 0.2.6"]);
        assert_eq!(l.packs, Some(vec!["Fresh.zip".to_string()]));
        assert_eq!(l.last, Some(18 * 3600 + 40 * 60 + 3));

        let s = |start: u64, mods: &[(&str, &str)], packs: &[&str]| Session {
            start,
            local: format!("2026-11-0{start} 12:00:00"),
            path: PathBuf::new(),
            failed: None,
            mods: mods.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
            packs: Some(packs.iter().map(|p| p.to_string()).collect()),
            started: true,
            played: Some(false),
            heard: Default::default(),
        };
        let before = [("sodium", "0.9.1"), ("distanthorizons", "2.3")];
        let sessions = [s(1, &before, &[]), s(2, &before, &[]), s(3, &[("sodium", "0.9.2"), ("voxy", "0.2.6")], &["Fresh.zip"])];
        let items = vec![jar("Voxy", "voxy", &["me.cortex.voxy"]), jar("Sodium", "sodium", &["net.caffeinemc"])];
        let mods = Mods::new(&items);
        let mut crash = Crash { unix: 3, ..Default::default() };
        crash.suspects.push(mods.suspect(Some(0), "voxy", Why::Code, &HashMap::new()));
        let g = Group { crashes: vec![crash], ..Default::default() };
        // It came in the third game; the second went without a crash; the first had some other crash.
        let ch = changed(&g, &sessions, &HashSet::from([0, 2]), &mods).unwrap();
        assert_eq!(ch.calm, "2026-11-02 12:00:00");
        let list: Vec<(&str, Option<&str>, Option<&str>, bool)> = ch.list.iter().map(|c| (c.name.as_str(), c.then.as_deref(), c.now.as_deref(), c.suspect)).collect();
        assert_eq!(list, [("Voxy", None, Some("0.2.6"), true), ("distanthorizons", Some("2.3"), None, false), ("Sodium", Some("0.9.1"), Some("0.9.2"), false), ("Fresh.zip", None, Some(""), false)]);
        // Nothing to compare with: every earlier game crashed.
        assert!(changed(&g, &sessions, &HashSet::from([0, 1, 2]), &mods).is_none());
    }

    #[test]
    fn weaker_graphics_card() {
        let cards = vec![("Intel(R) Graphics".to_string(), 2048.0), ("NVIDIA GeForce RTX 5070 Ti Laptop GPU".to_string(), 12227.0)];
        assert_eq!(weaker_card("NVIDIA GeForce RTX 5070 Ti Laptop GPU/PCIe/SSE2", &cards), None);
        assert_eq!(weaker_card("Intel(R) Graphics", &cards), Some(("Intel(R) Graphics".into(), "NVIDIA GeForce RTX 5070 Ti Laptop GPU".into())));
        assert_eq!(weaker_card("AMD Radeon RX 7600", &cards), None);
        assert_eq!(weaker_card("Intel(R) Graphics", &cards[..1]), None);
    }

    #[test]
    fn errors_that_say_what_is_missing() {
        let items = vec![jar("Fabric API", "fabric-api", &["net.fabricmc.fabric"]), jar("Cool", "cool", &["com.cool.mod"])];
        let mods = Mods::new(&items);
        let m = missing_in("Caused by: java.lang.NoClassDefFoundError: dev/architectury/event/Event\n", &mods).unwrap();
        assert_eq!((m.class.as_str(), m.owner.as_deref(), m.member), ("dev.architectury.event.Event", None, false));
        let m = missing_in("java.lang.NoSuchMethodError: 'void net.fabricmc.fabric.api.event.Event.register(java.lang.Object)'", &mods).unwrap();
        assert_eq!((m.class.as_str(), m.owner.as_deref(), m.member), ("net.fabricmc.fabric.api.event.Event", Some("Fabric API"), true));
        let m = missing_in("java.lang.NoSuchFieldError: Class net.minecraft.world.level.Level does not have member field 'int x'", &mods).unwrap();
        assert_eq!(m.owner.as_deref(), Some("Minecraft"));
        assert!(missing_in("java.lang.NoSuchFieldError: field_1234", &mods).is_none());
        let e = "java.lang.UnsupportedClassVersionError: com/cool/mod/Main has been compiled by a more recent version of the Java Runtime (class file version 69.0), this version of the Java Runtime only recognizes class file versions up to 65.0";
        assert_eq!(java_wanted(e), Some(("com.cool.mod.Main".to_string(), 25, 21)));
        let mixin = "Mixin [cool.mixins.json:LevelMixin from mod cool] from phase [DEFAULT] in config [cool.mixins.json] FAILED during APPLY";
        assert_eq!(named_ids(mixin), ["cool"]);
    }

    #[test]
    fn how_much_memory_to_give() {
        assert_eq!(give(4096, 16384, true), Some(6));
        assert_eq!(give(12288, 32768, true), Some(16));
        assert_eq!(give(4096, 8192, true), None); // already half of the computer
        assert_eq!(give(12288, 16384, false), Some(8));
        assert_eq!(give(4096, 16384, false), None);
        assert_eq!(give(4096, 0, true), None); // the computer did not say
        let g = |source, error: &str, give| {
            let crash = Crash { source, error: error.into(), ..Default::default() };
            Group { crashes: vec![crash], memory: Some(Memory { now: 4096, pc: 16384, give }), ..Default::default() }
        };
        let tips = advice(&g(Source::Report, "java.lang.OutOfMemoryError: Java heap space", Some(6)));
        assert_eq!(tips[0].help, Some(Help::Memory(6)));
        assert!(tips[0].text.contains("до 4\u{a0}ГБ"), "{}", tips[0].text);
        assert!(advice(&g(Source::NoMemory, "", None))[0].help.is_none());
    }

    #[test]
    fn times() {
        let t = parse_local("2026-11-02 19:07:34").unwrap();
        assert_eq!(time_text(t), "2026-11-02 19:07:34");
        assert_eq!(when("2026-11-02 19:07:34"), "2 ноября, 19:07");
        assert_eq!(when("2026-12-09 18:39:00"), "9 декабря, 18:39");
        let two = |a: &str, b: &str| Group { crashes: [a, b].map(|t| Crash { time: t.into(), ..Default::default() }).to_vec(), ..Default::default() };
        assert_eq!(span(&two("2026-11-02 19:07:34", "2026-11-02 19:02:54")), "2 ноября, 19:02–19:07");
        assert_eq!(span(&two("2026-11-02 19:07:34", "2026-11-01 20:29:00")), "1 ноября, 20:29 — 2 ноября, 19:07");
        // The files in another order than their times (a copied folder): the span still runs forward.
        assert_eq!(span(&two("2026-11-02 19:02:54", "2026-11-02 19:07:34")), "2 ноября, 19:02–19:07");
        assert_eq!(span(&two("2026-11-01 20:29:00", "2026-11-15 18:23:27")), "1 ноября, 20:29 — 15 ноября, 18:23");
        assert_eq!(span(&two("2026-11-02 19:07:34", "2026-11-02 19:07:34")), "2 ноября, 19:07");
        assert_eq!(tod("[19:06:20] [main/INFO]: x"), Some(19 * 3600 + 6 * 60 + 20));
        assert_eq!(vendor("nvoglv64.dll"), "NVIDIA");
        assert_eq!(vendor("igxelpgicd64.dll"), "Intel");
    }

    // ---------- watching while the window is open ----------

    /// A file with its own time, as the game would have left it.
    pub(super) fn put(path: &Path, text: &[u8], at: u64) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        File::options().write(true).open(path).unwrap().set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(at)).unwrap();
    }

    /// 2026-11-18 11:06:40 UTC: the logs below are written in UTC, so the local time is the same.
    pub(super) const T0: u64 = 1_795_000_000;

    /// The game crashed while it was open: its log grew all the time, which counts for nothing, then a crash report
    /// came. It is read once it is written, and told about once.
    #[test]
    fn a_crash_while_the_game_is_open() {
        let root = crate::testkit::temp("crash-watch-open");
        let (log, r) = (root.join("logs/latest.log"), Report::default());
        put(&log, b"[11:06:40] [main/INFO]: Loading Minecraft 26.3\n", T0);
        let mut w = Watch::default();
        let read = stamp(&root);
        assert!(w.news(&analyse(&root, &r, &[])).is_none(), "the first report is only shown");
        for (k, line) in ["[11:06:50] [Render thread/INFO]: Loaded 12 recipes\n", "[11:07:00] [Server thread/INFO]: Saving chunks\n"].iter().enumerate() {
            let mut text = fs::read(&log).unwrap();
            text.extend_from_slice(line.as_bytes());
            put(&log, &text, T0 + 10 * (k as u64 + 1));
            assert_eq!(w.next(read, stamp(&root), true), Next::Wait, "a growing log, while the game runs");
        }
        put(&root.join("crash-reports/crash-2026-11-18_11.07.34-client.txt"), REPORT.as_bytes(), T0 + 54);
        assert_eq!(w.next(read, stamp(&root), true), Next::Soon, "just written: looked at again in a moment");
        assert_eq!(w.next(read, stamp(&root), true), Next::Read);
        assert_eq!(w.next(read, stamp(&root), true), Next::Wait, "being read");
        let at = stamp(&root);
        let groups = analyse(&root, &r, &[]);
        w.read();
        let told = w.news(&groups).expect("a new crash");
        assert_eq!((told.source, told.unix), (Source::Report, T0 + 54));
        assert!(w.news(&groups).is_none(), "told once");
        assert_eq!(w.next(at, stamp(&root), true), Next::Wait, "read already");
        let _ = fs::remove_dir_all(&root);
    }

    /// Fabric would not start the game, too soon for the game to be seen open: only its log tells. Read once the log
    /// stays the same; then the next game starts, the log is packed as `.gz`, and the same refusal is not told again.
    #[test]
    fn a_start_the_loader_refused() {
        let root = crate::testkit::temp("crash-watch-refused");
        let r = Report::default();
        let mut w = Watch::default();
        w.news(&analyse(&root, &r, &[])); // a folder without crashes: its first report
        let read = stamp(&root);
        assert_eq!(w.next(read, stamp(&root), false), Next::Wait, "nothing new");
        let refused = "[11:06:40] [main/INFO]: Loading Minecraft 26.3 with Fabric Loader 0.20.1
[11:06:41] [main/ERROR]: Incompatible mods found!
net.fabricmc.loader.impl.FormattedException: Some of your mods are incompatible with the game or each other!
\t - Mod 'Sodium Extra' (sodium-extra) 0.5.4 requires any version of fabric-api, which is missing!
[11:06:42] [main/INFO]: Stopping!
";
        put(&root.join("logs/latest.log"), refused.as_bytes(), T0 + 2);
        assert_eq!(w.next(read, stamp(&root), false), Next::Soon);
        assert_eq!(w.next(read, stamp(&root), false), Next::Read);
        let at = stamp(&root);
        let groups = analyse(&root, &r, &[]);
        w.read();
        let told = w.news(&groups).expect("a refused start");
        assert_eq!((told.source, told.unix, told.title.as_str()), (Source::Startup, T0, "Incompatible mods found!"));
        assert_eq!(w.next(at, stamp(&root), false), Next::Wait);

        // The next game packs the log away and only shows the menu: the refusal is still there, not news.
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut gz, refused.as_bytes()).unwrap();
        put(&root.join("logs/2026-11-18-1.log.gz"), &gz.finish().unwrap(), T0 + 2);
        for log in ["", "[11:07:40] [main/INFO]: Loading Minecraft 26.3", "[11:07:40] [Render thread/INFO]: Stopping!"] {
            put(&root.join("logs/latest.log"), log.as_bytes(), T0 + 60);
            assert!(analyse(&root, &r, &[])[0].on_home(), "an empty or partial log proves nothing");
        }
        put(&root.join("logs/latest.log"), b"[11:07:40] [main/INFO]: Loading Minecraft 26.3\n[11:07:50] [Render thread/INFO]: Stopping!\n", T0 + 70);
        assert_eq!(w.next(at, stamp(&root), false), Next::Soon);
        assert_eq!(w.next(at, stamp(&root), false), Next::Read);
        let groups = analyse(&root, &r, &[]);
        w.read();
        assert_eq!(groups.len(), 1, "{groups:?}");
        assert_eq!((groups[0].newest().source, groups[0].newest().unix, groups[0].quiet()), (Source::Startup, T0, true));
        assert!(w.news(&groups).is_none(), "the same refusal, from the packed log");
        let _ = fs::remove_dir_all(&root);
    }


    /// The crashes a game already had when its first report came are shown, not told about; a calm game since moves
    /// them to the old ones, and nothing is told either.
    #[test]
    fn old_crashes_are_not_news() {
        let c = |key: &str, unix: u64, calm: usize| Group { crashes: vec![Crash { unix, key: key.into(), ..Default::default() }], calm, ..Default::default() };
        let mut w = Watch::default();
        assert!(w.news(&[c("a", 500, 0)]).is_none());
        assert!(w.news(&[c("a", 500, 1)]).is_none());
        assert_eq!(w.news(&[c("b", 900, 0), c("a", 500, 1)]).map(|c| c.key.as_str()), Some("b"));
        // A newer crash that was gone already by the time it was read (a calm game after it) is not told either.
        assert!(w.news(&[c("c", 950, 1), c("b", 900, 0)]).is_none());
    }
}
