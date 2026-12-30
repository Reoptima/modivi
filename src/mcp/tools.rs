//! The tools that look: each calls what the window calls and tells it shortly. The AI names mods, crashes and projects by
//! the ids it was given here; which game it is about is Modivi's own choice (the one the launcher played last). Those that
//! change the game are in `deeds`.

use super::clean::{self, Own};
use super::deeds::{self, Made};
use super::plan::{self, Set};
use crate::game::config::{self, Val, Words};
use crate::game::crash::{self, Group, Source, Why as Because};
use crate::game::last_good::Then;
use crate::game::model::{Item, Kind, Level, Profile, Remote, Report};
use crate::game::{care, keys, options, scan};
use crate::matching::{Query, fold};
use crate::net::modrinth;
use crate::net::peeks::{self, Peeks};
use crate::ui::term::plain;
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// About as many bytes an answer takes: a longer one costs the player's quota, and the AI reads it worse.
pub(super) const MOST: usize = 3000;

/// How long the game read once does for the next questions, as long as its files stay the same.
const FRESH: Duration = Duration::from_secs(300);

/// `deeds`: with those that change the game.
pub(super) fn list(deeds: bool) -> Value {
    let any = |name: &str, title: &str, about: &str, fields: Value, need: &[&str], reads: bool| {
        json!({"name": name, "title": title, "description": about,
            "inputSchema": {"type": "object", "properties": fields, "required": need, "additionalProperties": false},
            "annotations": {"readOnlyHint": reads, "destructiveHint": false, "idempotentHint": reads, "openWorldHint": true}})
    };
    let tool = |name: &str, title: &str, about: &str, fields: Value, need: &[&str]| any(name, title, about, fields, need, true);
    let text = |about: &str| json!({"type": "string", "description": about});
    let ids = |about: &str| json!({"type": "array", "items": {"type": "string"}, "description": about});
    let channel = json!({"type": "string", "enum": ["release", "beta", "alpha"], "description": "Which versions count for this one answer: release: stable only; beta: betas too; alpha: all. Without it, the player's own setting in Modivi."});
    let mut out = vec![
        tool("check_game", "Check the game", "The player's game: Minecraft version, mod loader, how many mods, the problems Modivi found in the files (with what its button would do), the crashes it knows of (of the ten newest reports) with their ids and dates, and how the mods differ from the last game that went well. Start here.", json!({}), &[]),
        tool("list_mods", "List the mods", "The installed mods. Without a query: ids and versions only. With a query (words of a name, id or description, or an exact id): details, what each mod needs, what needs it, its newer version and what changed in it; for one mod, also its other versions for this game.",
            json!({"query": text("Words to look for, in English"), "only": {"type": "string", "enum": ["updates", "off"], "description": "updates: only mods with a newer version; off: only mods switched off"}, "channel": channel}), &[]),
        tool("read_crash", "Read a crash", "What is known of one crash: the error, the chain of causes, the stack trace, mods seen in it, what changed since the last game that went well, errors of the last log. Private details are left out.",
            json!({"id": text("A crash id from check_game; without it, the newest")}), &[]),
        tool("find_settings", "Find settings", "Settings by words: of the installed mods, the game's own options and the keys (with what else is on the same key). File, key, value now, range, default, explanation. A world's game rules (/gamerule) are not among them.",
            json!({"query": text("What the setting is about, in English words as a mod's file or the game's options would say it (creeper explosion; gui scale; zoom). A key by its name finds what is on it (key.keyboard.c). The best matches come first."), "mod": text("Only this mod's settings: its id; minecraft: the game's own options and keys. Without query: all of them")}), &[]),
        tool("search_mods", "Search Modrinth", "Modrinth's catalog, only what is out for the player's Minecraft version and loader, with the newest fitting version of each and whether it is installed.",
            json!({"query": text("Words to search for, in English"), "kind": {"type": "string", "enum": ["mod", "resourcepack", "shader"], "description": "mod if not given"}, "sort": {"type": "string", "enum": ["relevance", "downloads", "updated"]}, "channel": channel}), &["query"]),
    ];
    if !deeds {
        out.push(tool("check_plan", "Check a plan", "Whether changes go together with the player's mods, worked out from the mod files themselves: what comes along, what has to be updated, what does not fit and why. Changes nothing, and tells how the player can let Modivi make such changes itself. Ask it before you advise the player to add, update or switch off mods; put everything you mean to advise into one plan.",
            json!({"add": ids("Projects to add: Modrinth ids from search_mods, or slugs. For one exact version: id@version"), "update": ids("Installed mods to update to the newest version of the channel: ids from list_mods; for one exact version, older ones too: id@version. [\"all\"]: every mod with a newer version"), "switch_off": ids("Installed mods to switch off: ids from list_mods"), "channel": channel}), &[]));
        return out.into();
    }
    let setting = json!({"type": "object", "properties": {"file": text("As find_settings tells it"), "key": text("As find_settings tells it"), "value": {"type": ["boolean", "number", "string"], "description": "Of the kind it has now; a key as key.keyboard.c, key.mouse.4, key.keyboard.unknown (none)"}}, "required": ["file", "key", "value"], "additionalProperties": false});
    out.push(any("make_plan", "Make a plan", "Works out a change of the game without touching a file: what goes in, what comes along, what does not fit and why. Checked by the mod files themselves. Where the newest version does not fit, it takes the newest that does, for mods that depend on each other a set that goes together. The plan holds only what fits; its id is for apply_plan. Put all that the player asked for into one plan. It does not do what these tools cannot: delete for good, put worlds back or trim them, take files from anywhere but Modrinth, change the game's memory, Java's arguments, folders or Modivi's own settings. For those, tell the player.",
        json!({
            "why": text("What the plan is for, in a few words of the player's language: they see it in Modivi's history"),
            "add": ids("Mods, resource packs and shaders to add: Modrinth ids from search_mods, or slugs. What they need comes along by itself. For one exact version: id@version"),
            "update": ids("Installed mods to bring to the newest version that fits: ids from list_mods; for one exact version, older ones too: id@version. [\"all\"]: every mod with a newer version"),
            "update_loader": {"type": "boolean", "description": "true: the mod loader to its newest version too (check_game tells it)"},
            "as_last_good_game": {"type": "boolean", "description": "true: the mods as they were in the last game that went well (check_game tells what differs): the versions of then, on what was on, off what was not there. A plan of its own, without other changes"},
            "switch_off": ids("Installed mods to switch off: ids from list_mods. Only what the player asked for, or what cannot be mended otherwise"),
            "switch_on": ids("Installed mods that are switched off, to switch on: the player may have switched them off on purpose"),
            "settings": {"type": "array", "items": setting, "description": "Settings to change: of mods, of the game's own options, keys"},
            "copy_world": text("A world to copy first: its name. Worlds with things of a mod that is switched off are copied by themselves"),
            "channel": channel
        }), &["why"], true));
    out.push(any("apply_plan", "Apply a plan", "Carries out a plan of make_plan as one change of Modivi's history, then checks the game again: what was done, what was not, which problems are left. If the files changed since the plan was made, it refuses. While the game is open it changes nothing and says so. Where the player has to agree, or Modivi is open, the plan goes to Modivi's window: call this again with the same id to learn what came of it.",
        json!({"plan": text("The plan's id")}), &["plan"], false));
    out.push(any("undo", "Take back your last change", "Takes back the last plan you applied, file for file; worlds stay as they are. The player's own changes are never touched.", json!({}), &[], false));
    out.into()
}

/// What the tools work at: the game, read once for several questions in a row.
pub(super) struct Desk {
    root: PathBuf,
    seen: Option<Seen>,
    peeks: Option<Arc<Peeks>>, // what was read of new versions from afar
    pub plans: Vec<Made>,
    pub back: Option<(String, Vec<Value>)>, // the plan the window was asked to take back; what `deeds::played` said of it
    pub from: String,                       // the AI app, as it calls itself
}

pub(super) struct Seen {
    pub report: Report,
    own: Own,
    pub mark: u64,
    at: Instant,
}

pub(super) type Said = Result<Value, String>;

impl Desk {
    pub fn new(root: &Path) -> Desk {
        Desk { root: root.to_path_buf(), seen: None, peeks: None, plans: Vec::new(), back: None, from: String::new() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// What new versions say is kept: they were read from the network, and the next plan often asks for the same.
    pub fn forget(&mut self) {
        self.seen = None;
    }

    pub fn peeks(&mut self) -> Arc<Peeks> {
        self.peeks.get_or_insert_with(|| peeks::open(&self.root)).clone()
    }

    /// The game as `look` read it last.
    pub fn seen(&self) -> Result<&Seen, String> {
        self.seen.as_ref().ok_or_else(|| "The game could not be read.".into())
    }

    pub fn call(&mut self, name: &str, given: &Value) -> Said {
        let args = Args::read(given)?;
        match name {
            "make_plan" => return deeds::make(self, &args, given),
            "apply_plan" => return deeds::apply(self, args.plan.as_deref()),
            "undo" => return deeds::undo(self),
            _ => {}
        }
        let (root, peeks) = (self.root.clone(), self.peeks());
        let seen = self.look()?;
        match name {
            "check_game" => Ok(check_game(&root, seen)),
            "list_mods" => list_mods(seen, &args),
            "read_crash" => read_crash(&root, seen, args.query.as_deref()),
            "find_settings" => find_settings(&root, seen, &args),
            "search_mods" => search_mods(seen, &args),
            _ if args.nothing() => Err("Say what to check: \"add\", \"update\" or \"switch_off\".".into()),
            _ => plan::work_out(&root, &seen.report, &args, &peeks, false).map(|w| {
                let mut told = w.told;
                if !deeds::may(&root) {
                    told["next"] = format!("{} Once they have, make_plan is among your tools; if you do not see it, in a new chat.", super::not_yet(&root)).into();
                }
                told
            }),
        }
    }

    /// The game as it is now: read anew when its files changed since the last question.
    pub fn look(&mut self) -> Result<&mut Seen, String> {
        let mark = mark(&self.root);
        if self.seen.as_ref().is_none_or(|s| s.mark != mark || s.at.elapsed() > FRESH) {
            self.seen = None; // let go before the new one is read
            let (profiles, sel) = scan::profiles(&self.root);
            let p = profiles.get(sel).cloned().ok_or("There is no Minecraft in the launcher's folder yet: the player has to start it once.")?;
            let mut last = None;
            scan::full_scan(&self.root, &p, |r, done| if done { last = Some(r) });
            let report = last.ok_or("The game could not be read.")?;
            let mut own = Own::read(&self.root);
            report.crashes.iter().flat_map(|g| &g.crashes).for_each(|c| own.learn(&c.error));
            self.seen = Some(Seen { report, own, mark, at: Instant::now() });
        }
        self.seen.as_mut().ok_or_else(|| "The game could not be read.".into())
    }
}

/// Tells whether the game's files changed, and what else the answers are made of: the launcher's versions, crashes, logs.
pub(super) fn mark(root: &Path) -> u64 {
    scan::mark(root).wrapping_add(scan::mark_of(root, &[("versions", 0), ("crash-reports", 0), ("logs", 0)]))
}

/// What a tool was given. Anything of another kind is told, not guessed.
#[derive(Default)]
pub(super) struct Args {
    query: Option<String>, // or the id of a crash
    of: Option<String>,    // a mod's id
    only: Option<String>,
    kind: Option<String>,
    sort: Option<String>,
    pub channel: Option<String>,
    pub add: Vec<String>, // from here on: a plan
    pub update: Vec<String>,
    pub off: Vec<String>,
    pub on: Vec<String>,
    pub settings: Vec<Set>,
    pub world: Option<String>,
    pub loader: bool, // a newer one
    pub back: bool,   // as in the last game that went well
    pub why: Option<String>,
    pub plan: Option<String>, // the id of one
}

impl Args {
    /// Nothing a plan could do.
    pub fn nothing(&self) -> bool {
        self.add.is_empty() && self.update.is_empty() && self.off.is_empty() && self.on.is_empty() && self.settings.is_empty() && self.world.is_none() && !self.loader && !self.back
    }

    pub fn read(v: &Value) -> Result<Args, String> {
        let mut out = Args::default();
        let empty = Map::new();
        let all = if v.is_null() { &empty } else { v.as_object().ok_or("The arguments must be an object.")? };
        let text = |k: &str, v: &Value| v.as_str().map(str::trim).filter(|s| s.len() <= 300).map(String::from).ok_or(format!("\"{k}\" must be a text of up to 300 letters."));
        let texts = |k: &str, v: &Value| -> Result<Vec<String>, String> {
            let list = v.as_array().filter(|l| l.len() <= 40).ok_or(format!("\"{k}\" must be a list of up to 40 ids."))?;
            list.iter().map(|x| text(k, x)).collect()
        };
        for (k, v) in all.iter().filter(|(_, v)| !v.is_null()) {
            match k.as_str() {
                "query" | "id" => out.query = Some(text(k, v)?).filter(|q| !q.is_empty()),
                "mod" => out.of = Some(text(k, v)?).filter(|q| !q.is_empty()),
                "only" => out.only = one_of(k, text(k, v)?, &["updates", "off"])?,
                "kind" => out.kind = one_of(k, text(k, v)?, &["mod", "resourcepack", "shader"])?,
                "sort" => out.sort = one_of(k, text(k, v)?, &["relevance", "downloads", "updated"])?,
                "channel" => out.channel = one_of(k, text(k, v)?, &["release", "beta", "alpha"])?,
                "add" => out.add = texts(k, v)?,
                "update" => out.update = texts(k, v)?,
                "switch_off" => out.off = texts(k, v)?,
                "switch_on" => out.on = texts(k, v)?,
                "update_loader" => out.loader = v.as_bool().ok_or("\"update_loader\" must be true or false.")?,
                "as_last_good_game" => out.back = v.as_bool().ok_or("\"as_last_good_game\" must be true or false.")?,
                "copy_world" => out.world = Some(text(k, v)?).filter(|q| !q.is_empty()),
                "why" => out.why = Some(text(k, v)?).filter(|q| !q.is_empty()),
                "plan" => out.plan = Some(text(k, v)?).filter(|q| !q.is_empty()),
                "settings" => {
                    let list = v.as_array().filter(|l| l.len() <= 40).ok_or("\"settings\" must be a list of up to 40.")?;
                    let one = |x: &Value| Some(Set { file: x["file"].as_str()?.into(), key: x["key"].as_str()?.into(), to: x.get("value").filter(|v| v.is_boolean() || v.is_number() || v.is_string())?.clone() });
                    out.settings = list.iter().map(|x| one(x).ok_or("Each of \"settings\" has a \"file\", a \"key\" and a \"value\": true, false, a number or a text.".to_string())).collect::<Result<_, _>>()?;
                }
                _ => return Err(format!("There is no argument \"{}\".", clean::foreign(k, 40))),
            }
        }
        Ok(out)
    }
}

fn one_of(k: &str, given: String, all: &[&str]) -> Result<Option<String>, String> {
    if all.contains(&given.as_str()) { Ok(Some(given)) } else { Err(format!("\"{k}\" must be one of: {}.", all.join(", "))) }
}

/// Puts as much of `list` into `out` as an answer takes, and how much is left.
pub(super) fn fill(out: &mut Value, key: &str, list: impl IntoIterator<Item = Value>, most: usize) {
    let (mut room, mut left) = (most.saturating_sub(out.to_string().len()), 0);
    let mut took = Vec::new();
    for v in list {
        let size = v.to_string().len() + 1;
        // Once one is left out, all after it are: the order means something.
        if left == 0 && size <= room {
            room -= size;
            took.push(v);
        } else {
            left += 1;
        }
    }
    out[key] = took.into();
    if left > 0 {
        out[format!("{key}_left_out")] = format!("{left} more: ask more exactly").into();
    }
}

fn mods(r: &Report) -> impl Iterator<Item = (usize, &Item)> {
    r.items.iter().enumerate().filter(|(_, it)| it.kind == Kind::Mod)
}

/// The mod the AI names, by its id (or its file, where it has none).
pub(super) fn by_id<'a>(r: &'a Report, id: &str) -> Result<&'a Item, String> {
    let same = |it: &&Item| it.id().eq_ignore_ascii_case(id) || it.project.as_ref().is_some_and(|p| p.slug.eq_ignore_ascii_case(id)) || it.current.as_ref().is_some_and(|c| c.project == id);
    let all = || mods(r).map(|(_, it)| it).filter(same);
    all().find(|it| it.enabled).or_else(|| all().next()).ok_or_else(|| format!("No installed mod has the id \"{}\": take ids from list_mods.", clean::foreign(id, 60)))
}

/// The report with the updates of another channel; the player's setting stays.
pub(super) fn on<'a>(r: &'a Report, channel: &Option<String>) -> Result<Cow<'a, Report>, String> {
    let Some(c) = channel.as_ref().filter(|c| **c != r.channel) else { return Ok(Cow::Borrowed(r)) };
    let mut r = r.clone();
    r.items.iter_mut().for_each(|it| it.update = None);
    modrinth::lookup(&mut r.items, &r.profile, c).map_err(|e| format!("Modrinth did not answer: {e}"))?;
    r.channel = c.clone();
    // Those the player pinned stay as they are.
    let held: Vec<PathBuf> = r.items.iter().filter(|it| care::pinned(&r, it)).map(|it| it.path.clone()).collect();
    r.items.iter_mut().filter(|it| held.contains(&it.path)).for_each(|it| it.update = None);
    Ok(Cow::Owned(r))
}

pub(super) fn version(v: &Remote) -> String {
    if v.channel.is_empty() || v.channel == "release" { v.version.clone() } else { format!("{} ({})", v.version, v.channel) }
}

/// The game in a line; where the mods' answers came from, when Modrinth gave none.
fn head(r: &Report) -> Value {
    let mut out = json!({"game": r.profile.label()});
    if let Some(e) = r.online.as_deref().filter(|e| !e.is_empty()) {
        out["modrinth"] = format!("did not answer, so nothing is known of updates: {}", clean::foreign(e, 100)).into();
    }
    out
}

/// How many times a crash came and when: with the last date alone, all of them would seem to be of that day.
fn dates(out: &mut Value, g: &Group) {
    out["times"] = g.crashes.len().into();
    if let [last, .., first] = &g.crashes[..] {
        (out["first_of_them"], out["last_of_them"]) = (first.time.as_str().into(), last.time.as_str().into());
    } else {
        out["when"] = g.newest().time.as_str().into();
    }
}

fn check_game(root: &Path, s: &Seen) -> Value {
    let r = &s.report;
    let mut out = head(r);
    let count = |on: bool| mods(r).filter(|(_, it)| it.enabled == on).count();
    out["mods"] = json!({"on": count(true), "off": count(false), "with_newer_version": mods(r).filter(|(_, it)| it.update.is_some()).count(), "channel": r.channel});
    if r.profile.plain() {
        out["note"] = "This game has no mod loader: it does not load any mods.".into();
    }
    if let Some(v) = &r.loader_latest && *v != r.profile.loader_ver {
        out["newest_loader"] = v.as_str().into();
    }
    out["java"] = r.java.into();
    let crashes: Vec<Value> = r.crashes.iter().map(|g| {
        let c = g.newest();
        let mut v = json!({"id": crash_id(g), "what": s.own.hide(&short(&c.title, 120)), "error": s.own.hide(&short(&c.error, 160)), "went_well_since": g.quiet()});
        dates(&mut v, g);
        v
    }).collect();
    fill(&mut out, "crashes", crashes, 1500);
    if let Some(then) = Then::read(root) {
        let differs: Vec<String> = then.differs(r).iter().take(25).map(|d| clean::foreign(&d.line(), 160)).collect();
        if !differs.is_empty() {
            out["last_game_that_went_well"] = json!({"when": then.when, "now_differs": differs});
        }
    }
    if !r.worlds.is_empty() {
        out["worlds"] = r.worlds.iter().take(8).map(|w| s.own.hide(&clean::foreign(w.shown(), 40))).collect::<Vec<_>>().into();
    }
    let level = |l: &Level| match l { Level::Error => "error", Level::Warn => "warning", Level::Info => "note" };
    // Of the notes only two mods whose author advises against having both.
    let problems: Vec<Value> = r.issues.iter().filter(|i| i.warns()).map(|i| {
        let mut v = json!({"level": level(&i.level), "what": s.own.hide(&short(&plain(&i.text), 300))});
        if let Some((button, _)) = &i.fix {
            v["modivi_button"] = plain(button).into();
        }
        v
    }).collect();
    if problems.is_empty() {
        out["no_problems"] = "Modivi found nothing wrong in the files. That does not prove the game starts.".into();
    }
    fill(&mut out, "problems", problems, MOST);
    out
}

fn list_mods(s: &Seen, a: &Args) -> Said {
    let r = &*on(&s.report, &a.channel)?;
    let fits = |it: &Item| match a.only.as_deref() {
        Some("updates") => it.update.is_some(),
        Some(_) => !it.enabled,
        None => true,
    };
    let mut out = head(r);
    out["channel"] = r.channel.as_str().into();
    let Some(q) = &a.query else {
        let line = |it: &Item| {
            let up = it.update.as_ref().map(|u| format!(" -> {}", version(u))).unwrap_or_default();
            format!("{} {}{}{up}", it.id(), it.local.version, if it.enabled { "" } else { " (off)" })
        };
        fill(&mut out, "mods", mods(r).filter(|(_, it)| fits(it)).map(|(_, it)| line(it).into()), MOST);
        return Ok(out);
    };
    let query = Query::new(q);
    let mut found: Vec<(f32, usize)> = mods(r).filter(|(_, it)| fits(it)).filter_map(|(i, it)| {
        let about = it.project.as_ref().map_or(it.local.description.as_str(), |p| p.description.as_str());
        let (has, _, score) = query.rate(&[(3.0, &fold(it.name())), (3.0, &fold(&it.id())), (1.0, &fold(about))], 0);
        let own = if it.id().eq_ignore_ascii_case(q) { 100.0 } else { 0.0 };
        (has > 0 || own > 0.0).then_some((own + has as f32 * 10.0 + score, i))
    }).collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    if found.is_empty() {
        out["mods"] = json!([]);
        out["note"] = "No installed mod fits these words.".into();
        return Ok(out);
    }
    let names = |list: &[Vec<usize>], i: usize| list.get(i).into_iter().flatten().filter_map(|&j| r.items.get(j)).map(Item::id).take(12).collect::<Vec<_>>();
    let alone = found.len() == 1 || found[0].0 >= 100.0;
    let one = |(k, &(_, i)): (usize, &(f32, usize))| {
        let it = &r.items[i];
        let mut v = json!({"id": it.id(), "name": clean::foreign(it.name(), 60), "version": it.local.version, "on": it.enabled});
        if let Some(p) = &it.project {
            v["modrinth"] = p.slug.as_str().into();
        }
        let (needs, by) = (names(&r.requires, i), names(&r.needed_by, i));
        if !needs.is_empty() { v["needs"] = needs.into(); }
        if !by.is_empty() { v["needed_by"] = by.into(); }
        if care::pinned(r, it) { v["pinned"] = "The player asked Modivi not to update it.".into(); }
        let about = it.project.as_ref().map_or(it.local.description.as_str(), |p| p.description.as_str());
        let mut quoted = json!({"about": clean::foreign(about, 160)});
        if let Some(u) = &it.update {
            v["newer_version"] = json!({"version": version(u), "id": u.version_id, "date": u.date.get(..10)});
            if k < 3 && !u.changelog.is_empty() {
                quoted["what_changed"] = clean::foreign(&u.changelog, if k == 0 && alone { 900 } else { 250 }).into();
            }
        }
        v["quoted"] = quoted;
        // The versions there are, where one mod is asked about.
        if k == 0 && alone && let Some(c) = &it.current && let Ok(all) = modrinth::versions_only(&c.project, Kind::Mod, &r.profile) {
            // What each was made with, where its page names one version of a mod that is here.
            let mut with: Vec<(&str, Vec<Remote>)> = Vec::new();
            for (project, _) in all.iter().take(15).flat_map(|x| &x.exact) {
                if with.iter().all(|(p, _)| p != project) && let Some((_, it)) = mods(r).find(|(_, it)| it.current.as_ref().is_some_and(|c| c.project == *project)) {
                    with.push((project, modrinth::versions_only(project, Kind::Mod, &r.profile).unwrap_or_default()));
                    v["names"][project] = it.name().into();
                }
            }
            let made = |x: &Remote| x.exact.iter().filter_map(|(p, id)| {
                let one = with.iter().find(|(q, _)| q == p)?.1.iter().find(|y| y.version_id == *id)?;
                Some(format!(", made with {} {}", v["names"][p].as_str()?, one.version))
            }).collect::<String>();
            let told: Vec<String> = all.iter().take(15).map(|x| format!("{} {}{}", version(x), x.date.get(..10).unwrap_or(""), made(x))).collect();
            v["versions_for_this_game"] = told.into();
            if let Some(v) = v.as_object_mut() { v.remove("names"); }
        }
        v
    };
    fill(&mut out, "mods", found.iter().enumerate().map(one), MOST);
    Ok(out)
}

/// The same crash has the same id in every answer.
fn crash_id(g: &Group) -> String {
    let mut h = DefaultHasher::new();
    g.newest().key.hash(&mut h);
    format!("crash-{:06x}", h.finish() & 0xff_ffff)
}

/// A long line without its middle: an error often ends with the mod it is of ("… from mod iris failed injection check").
pub(super) fn short(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        return s.into();
    }
    let head = max / 2;
    s.chars().take(head).collect::<String>() + " … " + &s.chars().skip(n - (max - head)).collect::<String>()
}

/// Packages every stack trace is full of: they tell nothing of the cause.
const DULL: [&str; 12] = ["java.", "jdk.", "sun.", "com.sun.", "org.lwjgl.", "cpw.mods.", "net.fabricmc.loader.", "org.quiltmc.loader.", "net.minecraftforge.fml.loading.", "net.neoforged.fml.loading.", "org.spongepowered.asm.launch.", "io.netty."];

/// A report's lines that are needed: the errors with where they happened, and what the loader says of a mod that failed.
/// Whatever else is there is not told.
fn trace(text: &str) -> Vec<String> {
    const SAID: [&str; 8] = ["Failure message: ", "Mod version: ", "Exception message: ", "Block: ", "Entity Type: ", "Item Type: ", "Screen name: ", "Mixin class: "];
    let mut out: Vec<String> = Vec::new();
    let (head, rest) = text.split_once("A detailed walkthrough").unwrap_or((text, ""));
    let (mut kept, mut passed, mut most) = (0, 0, 14);
    let mut lines = head.lines().skip_while(|l| !l.starts_with("Description:")).skip(1);
    for l in &mut lines {
        let t = l.trim();
        if let Some(f) = t.strip_prefix("at ") {
            let f = crash::frame(f);
            if kept >= most || DULL.iter().any(|d| f.starts_with(d)) {
                passed += 1;
                continue;
            }
            kept += 1;
            // Forge writes which jar the class is from: "~[create-1.20.1-0.5.1.f.jar%23123!/:?]".
            let jar = l.split("~[").nth(1).and_then(|j| j.split(".jar").next()).filter(|j| !["client-", "server-", "forge-", "neoforge-", "minecraft-"].iter().any(|x| j.starts_with(x)) && !j.contains(']'));
            out.push(format!("  at {f}{}", jar.map(|j| format!(" [{j}.jar]")).unwrap_or_default()));
        } else if !t.is_empty() && !t.starts_with("...") && !t.starts_with("//") {
            if passed > 0 {
                out.push(format!("  ({passed} more)"));
            }
            // The first error's trace in full, those of its causes shorter.
            (kept, passed, most) = (0, 0, if out.is_empty() { 14 } else { 8 });
            out.push(short(t, 500));
        }
    }
    let said = rest.lines().map(str::trim).filter(|l| SAID.iter().any(|s| l.starts_with(s)));
    out.extend(said.take(6).map(|l| short(l, 400)));
    out
}

/// The errors of the last game's log: those lines alone, and the errors they were thrown with. No chat, no other line.
fn log_errors(root: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_error = false;
    for l in crash::lines(&root.join("logs/latest.log"), 32 << 20) {
        if l.starts_with('[') {
            in_error = l.contains("/ERROR]") || l.contains("/FATAL]");
            if in_error && !l.contains("[CHAT]") {
                let said = l.split_once("]: ").map_or(l.as_str(), |(_, s)| s);
                out.push(short(said, 360));
            }
        } else if in_error && (l.starts_with("Caused by: ") || !l.starts_with(char::is_whitespace) && l.contains("Exception") || l.contains("Error: ")) {
            out.push(format!("  {}", short(l.trim(), 360)));
        }
        if out.len() > 400 {
            out.drain(..200);
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|l| seen.insert(l.clone()));
    out
}

fn read_crash(root: &Path, s: &mut Seen, id: Option<&str>) -> Said {
    let r = &s.report;
    let mut out = head(r);
    let g = match id {
        Some(id) => Some(r.crashes.iter().find(|g| crash_id(g) == id).ok_or("There is no crash with this id: take ids from check_game.")?),
        None => r.crashes.iter().max_by_key(|g| g.newest().unix),
    };
    if let Some(g) = g {
        let c = g.newest();
        let text = std::fs::read_to_string(&c.path).unwrap_or_default();
        s.own.learn(&text);
        out["id"] = crash_id(g).into();
        dates(&mut out, g);
        out["kind"] = match c.source {
            Source::Report => "the game's crash report",
            Source::Startup => "the loader refused to start the game (from the log)",
            Source::Driver => "Java itself crashed, often in the graphics driver",
            Source::NoMemory => "the computer had no memory left for Java",
        }.into();
        out["what"] = s.own.hide(&short(&c.title, 300)).into();
        out["went_well_since"] = g.quiet().into();
        let suspects: Vec<Value> = c.suspects.iter().map(|x| {
            let why = match x.why {
                Because::Named => "the error names it",
                Because::Owner => "the block, item or mob in the report is its own",
                Because::Code => "its code was running",
                Because::Mixin => "it changes the game's code right there",
            };
            let mut v = json!({"id": x.id, "why": why, "version": x.now, "installed": x.path.is_some(), "on": x.enabled});
            if !x.then.is_empty() && x.then != x.now { v["version_in_the_crash"] = x.then.as_str().into(); }
            if x.engine { v["note"] = "seen in most crashes, rarely the cause".into(); }
            v
        }).collect();
        out["mods_seen_in_it"] = suspects.into();
        if let Some(ch) = g.changed.as_ref().filter(|ch| !ch.list.is_empty()) {
            let line = |x: &crash::Change| format!("{}: {} -> {}", clean::foreign(&x.name, 50), x.then.as_deref().unwrap_or("not there"), x.now.as_deref().unwrap_or("gone"));
            out["changed_since_the_last_good_game"] = ch.list.iter().take(12).map(line).collect::<Vec<_>>().into();
        }
        let advice: Vec<String> = crash::advice(g).iter().map(|a| s.own.hide(&short(&plain(&a.text), 260))).collect();
        out["modivi_says"] = advice.into();
        if !c.memory.is_empty() { out["memory"] = c.memory.as_str().into(); }
        if !c.shader.is_empty() { out["shader"] = clean::foreign(&c.shader, 60).into(); }
        let lines = if c.source == Source::Report { trace(&text) } else { std::iter::once(c.error.clone()).chain(c.details.iter().cloned()).map(|l| short(&l, 400)).collect() };
        let errors = log_errors(root);
        // The trace has the room; the log, what is left and at least a little.
        let most = if errors.is_empty() { MOST } else { MOST - 600 };
        let words = |l: &String| Value::from(clean::foreign(&s.own.hide(l), 500));
        let mut quoted = json!({});
        let used = out.to_string().len();
        fill(&mut quoted, "error_and_trace", lines.iter().map(words), most.saturating_sub(used));
        // The last ones are the nearest to the crash.
        let near: Vec<Value> = errors.iter().rev().map(words).collect();
        fill(&mut quoted, "errors_in_the_last_log_newest_first", near, (MOST - used).max(600));
        out["quoted"] = quoted;
    } else {
        out["note"] = "Modivi knows of no crash.".into();
        let near: Vec<Value> = log_errors(root).iter().rev().map(|l| clean::foreign(&s.own.hide(l), 500).into()).collect();
        let mut quoted = json!({});
        fill(&mut quoted, "errors_in_the_last_log_newest_first", near, MOST - 300);
        out["quoted"] = quoted;
    }
    Ok(out)
}

fn find_settings(root: &Path, s: &Seen, a: &Args) -> Said {
    let r = &s.report;
    if a.query.is_none() && a.of.is_none() {
        return Err("Say in \"query\" what the setting is about, or in \"mod\" whose settings to list.".into());
    }
    let q = a.query.as_deref().map(Query::new);
    let game = a.of.as_deref().is_some_and(|id| id.eq_ignore_ascii_case("minecraft"));
    let of = a.of.as_deref().filter(|_| !game).map(|id| by_id(r, id).map(|it| it.path.clone())).transpose()?;
    let mut found: Vec<((usize, usize, f32), Value)> = Vec::new();
    let mut free = Vec::new();
    if of.is_none() {
        own_options(root, r, (a.query.as_deref(), q.as_ref()), &mut found, &mut free);
    }
    let mut files: Vec<_> = r.configs.iter().filter(|c| c.broken.is_none()).map(|c| (c.owner.and_then(|i| r.items.get(i)), c)).filter(|(it, _)| !game && of.as_ref().is_none_or(|p| it.is_some_and(|it| &it.path == p))).collect();
    files.sort_by_key(|(it, _)| it.map(|it| it.path.clone()));
    let mut words: Option<(PathBuf, Words)> = None;
    for (it, c) in files {
        let Some(text) = std::fs::read(&c.path).ok().and_then(|b| String::from_utf8(b).ok()) else { continue };
        let Some((_, Ok(entries))) = config::read(&c.path, &text) else { continue };
        if let Some(it) = it.filter(|it| words.as_ref().is_none_or(|(p, _)| *p != it.path)) {
            words = Some((it.path.clone(), Words::of_jar(&it.path, "en_us"))); // the files of one mod stand together
        }
        let none = Words::default();
        let said = words.as_ref().filter(|(p, _)| it.is_some_and(|it| it.path == *p)).map_or(&none, |(_, w)| w);
        let whose = it.map_or(String::new(), |it| fold(it.name()));
        for e in entries.iter().filter(|e| !e.path.is_empty() && !e.path.iter().any(|p| p.starts_with('_'))).take(3000) {
            let row = crate::screens::settings::row(e, said);
            let (name, key, about) = (fold(&row.name), fold(&row.key), fold(row.about.as_deref().unwrap_or("")));
            let rate = q.as_ref().map_or((0, 0, 0.0), |q| q.rate(&[(3.0, &name), (2.0, &key), (1.0, &about), (0.5, &whose)], 1));
            if q.is_some() && rate.1 == 0 {
                continue;
            }
            // Only the best are made ready to be told.
            if found.len() >= 60 {
                found.sort_by(|a, b| better(&b.0, &a.0));
                found.truncate(30);
                if better(&rate, &found[29].0).is_lt() {
                    continue;
                }
            }
            let h = config::hints(&e.note);
            let hidden = clean::secret(&e.path);
            let val = match &e.val {
                _ if hidden => "(hidden: it may be a secret)".into(),
                Val::Bool(b) => json!(b),
                Val::Num(n) => n.parse::<f64>().map_or(json!(n), |_| serde_json::from_str(n).unwrap_or(json!(n))),
                Val::Text(t) => clean::foreign(&s.own.hide(t), 80).into(),
            };
            let mut v = json!({"mod": it.map(Item::id), "file": format!("config/{}", c.rel), "key": row.key, "value": val});
            if let Some(q) = &q { v["words_found"] = format!("{} of {}", rate.0, q.toks().len()).into(); }
            if let Some((lo, hi)) = h.range { v["range"] = json!([lo, hi]); }
            if !h.allowed.is_empty() { v["allowed"] = h.allowed.iter().take(12).map(|x| clean::foreign(x, 40)).collect::<Vec<_>>().into(); }
            if let Some(d) = h.default.filter(|_| !hidden) { v["default"] = clean::foreign(&s.own.hide(&d), 60).into(); }
            let about = clean::foreign(row.about.as_deref().unwrap_or(""), 200);
            v["quoted"] = json!({"name": clean::foreign(&row.name, 80), "explanation": about});
            found.push((rate, v));
        }
    }
    found.sort_by(|a, b| better(&b.0, &a.0));
    let mut out = json!({"searched": format!("{} settings files of the mods, the game's own options and the keys. A world's game rules (/gamerule) are not among them.", r.configs.len())});
    if found.iter().take(12).any(|(_, v)| v["key"].as_str().is_some_and(|k| k.starts_with("key_"))) {
        out["free_keys"] = free.into();
    }
    if found.is_empty() {
        out["note"] = "Nothing here has a setting with these words. Try other words once; if there is still nothing, tell the player there is no such setting.".into();
    }
    fill(&mut out, "settings", found.into_iter().map(|(_, v)| v), MOST);
    Ok(out)
}

/// The game's own options and the keys, the mods' keys among them, by the words of a question.
fn own_options(root: &Path, r: &Report, (asked, q): (Option<&str>, Option<&Query>), found: &mut Vec<((usize, usize, f32), Value)>, free: &mut Vec<&'static str>) {
    let Some(text) = options::read(root) else { return };
    let k = keys::look(root, &r.profile, &keys::jars(r), "en_us", &text, Default::default());
    *free = k.free(8);
    for (name, value) in options::entries(&text).filter(|(n, v)| plan::may_set(n, v)) {
        let action = name.strip_prefix("key_");
        // F3 with a letter: only while F3 is held.
        if action.is_some_and(|a| a.starts_with("key.debug.")) {
            continue;
        }
        let shown = action.map_or_else(|| config::readable(name), |a| k.name(a));
        let whose = match action.map(|a| k.whose(a)) {
            Some(keys::Whose::Mod { name, .. }) => name,
            Some(keys::Whose::Unknown) => "a mod that is not here".into(),
            _ => "minecraft".into(),
        };
        let at = action.map(|_| fold(&format!("key {}", value.replace("key.keyboard.", "").replace('.', " ")))).unwrap_or_default();
        let rate = q.map_or((0, 0, 0.0), |q| {
            // A key by its own name: all that is on it.
            if action.is_some() && asked.is_some_and(|x| value.split(':').next() == Some(x)) { (99, 99, 99.0) } else { q.rate(&[(3.0, &fold(&shown)), (2.0, &fold(name)), (1.0, &at), (0.5, &fold(&whose))], 1) }
        });
        if q.is_some() && rate.1 == 0 {
            continue;
        }
        let mut v = json!({"mod": clean::foreign(&whose, 60), "file": "options.txt", "key": name, "value": serde_json::from_str(value).unwrap_or(json!(value)), "quoted": {"name": clean::foreign(&shown, 60)}});
        if let (Some(q), true) = (q, rate.0 < 99) { v["words_found"] = format!("{} of {}", rate.0, q.toks().len()).into(); }
        if let Some(a) = action {
            let (key, held) = value.split_once(':').unwrap_or((value, ""));
            let same: Vec<String> = k.users(key, if held.eq_ignore_ascii_case("none") { "" } else { held }).into_iter().filter(|x| *x != a).map(|x| format!("key_{x} ({})", clean::foreign(&k.name(x), 40))).collect();
            if !same.is_empty() { v["also_on_this_key"] = same.into(); }
        }
        found.push((rate, v));
    }
}

/// First how many of the words it has, then how many are its own and not the mod's name, then how well they fit.
fn better(a: &(usize, usize, f32), b: &(usize, usize, f32)) -> std::cmp::Ordering {
    (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2))
}

fn search_mods(s: &Seen, a: &Args) -> Said {
    let r = &s.report;
    let channel = a.channel.as_deref().unwrap_or(&r.channel);
    let kind = match a.kind.as_deref() {
        Some("resourcepack") => Kind::Pack,
        Some("shader") => Kind::Shader,
        _ => Kind::Mod,
    };
    if kind == Kind::Mod && r.profile.plain() {
        return Err("This game has no mod loader, so no mod works in it. In Modivi the player can put in Fabric first.".into());
    }
    let sort = match a.sort.as_deref() {
        Some("downloads") => "downloads",
        Some("updated") => "updated",
        _ => "relevance",
    };
    let ask = modrinth::Ask { text: a.query.clone().ok_or("Say in \"query\" what to search for.")?, kind, sort, ..Default::default() };
    let failed = |e: String| format!("Modrinth did not answer: {}", clean::foreign(&e, 120));
    let (hits, total) = modrinth::search(&ask, &r.profile).map_err(failed)?;
    let hits = &hits[..hits.len().min(9)];
    let newest = crate::net::each(hits, 5, |h| newest(&h.id, kind, &r.profile, channel));
    let mut out = json!({"for": r.profile.label(), "found": total, "channel": channel});
    if hits.is_empty() {
        out["note"] = "Nothing for this game with these words. Try fewer or other words.".into();
    }
    let one = |(h, v): (&modrinth::Hit, Option<(Remote, bool)>)| {
        let here = r.items.iter().find(|it| it.current.as_ref().is_some_and(|c| c.project == h.id));
        let mut x = json!({"id": h.id, "name": clean::foreign(&h.title, 60), "downloads": h.downloads, "updated": h.updated.get(..10), "categories": h.categories, "quoted": {"about": clean::foreign(&h.description, 200)}});
        if let Some((v, fits)) = v {
            x["version"] = version(&v).into();
            if !fits { x["note"] = format!("only {} versions for this game, none of the channel asked for", v.channel).into(); }
        }
        if let Some(it) = here { x["installed"] = format!("{}{}", it.local.version, if it.enabled { "" } else { ", switched off" }).into(); }
        x
    };
    fill(&mut out, "projects", hits.iter().zip(newest).map(one), MOST);
    Ok(out)
}

/// The newest version for this game of the channel; where there is none, the newest of all, and false.
fn newest(project: &str, kind: Kind, p: &Profile, channel: &str) -> Option<(Remote, bool)> {
    let all = modrinth::versions_only(project, kind, p).ok()?;
    let fits = all.iter().find(|v| modrinth::offered(channel, &v.channel)).cloned();
    fits.map(|v| (v, true)).or_else(|| all.into_iter().next().map(|v| (v, false)))
}
