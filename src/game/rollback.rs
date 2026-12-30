//! A deliberate return to an earlier release. The queue carries the exact choice, never a cached verdict.
use super::changes::Batch;
use super::model::{Cause, Item, Kind, Level, Local, Profile, Remote, Report};
use super::{care, checks, prefs, scan, variants};
use crate::apply::{self, Fix, Watch};
use crate::launcher::prism::Source;
use crate::net::modrinth as api;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::fs;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub old: PathBuf,
    pub new: Remote,
    pub profile: Profile,
    pub from: String,
    pub name: String,
    pub(crate) original: String,
    pub(crate) pin: bool,
}

fn unavailable() -> String {
    t!("versions-unchecked")
}

fn stale() -> String {
    t!("versions-changed")
}

fn eligible(it: &Item, p: &Profile) -> bool {
    it.kind == Kind::Mod && !p.server() && !p.unconfirmed && !p.loader.is_empty() && !p.mc.is_empty()
        && p.accepts(it) && !super::model::server_only(it) && !it.local.busy
        && !it.local.loaders.is_empty() // else what an earlier version needs cannot be read either
        && it.current.as_ref().is_some_and(|v| !v.project.is_empty() && !v.date.is_empty() && v.sha1 == it.local.sha1)
}

fn fits(old: &Remote, new: &Remote, title: &str, channel: &str) -> bool {
    new.project == old.project && !new.version_id.is_empty() && new.version_id != old.version_id
        && !new.version.is_empty() && !new.date.is_empty() && new.date < old.date
        && matches!(new.channel.as_str(), "release" | "beta" | "alpha")
        && api::on_cdn(&new.url) && scan::plain_name(&new.file) && new.file.to_ascii_lowercase().ends_with(".jar")
        && new.sha1.len() == 40 && new.sha1.bytes().all(|c| c.is_ascii_hexdigit())
        && new.sha1 != old.sha1 && api::offered(channel, &new.channel)
        && variants::key(old, title) == variants::key(new, title)
}

fn for_game(data: &Value, p: &Profile) -> bool {
    data["game_versions"].as_array().is_some_and(|a| a.iter().any(|v| v == &p.mc))
        && data["loaders"].as_array().is_some_and(|a| a.iter().any(|v| v.as_str().is_some_and(|l| p.runs(l))))
}

fn previous(it: &Item, list: &[Remote], channel: &str) -> Option<Remote> {
    let old = it.current.as_ref()?;
    let title = &it.project.as_ref()?.title;
    let mut choices = list.iter().filter(|v| fits(old, v, title, channel)).collect::<Vec<_>>();
    choices.sort_by(|a, b| b.date.cmp(&a.date));
    let first = *choices.first()?;
    if choices.iter().skip(1).any(|v| v.date == first.date && v.sha1 != first.sha1) {
        return None;
    }
    Some(first.clone())
}

/// The mods here that do not work together, as they or Modrinth say: who says it, who says it of whom.
fn clashes(r: &Report) -> Vec<(&'static str, usize, usize)> {
    let pair = |i: super::model::Issue| match i.cause {
        Some(Cause::Pair(by @ ("modrinth" | "breaks" | "conflicts"), a, b, _)) => Some((by, a, b)),
        _ => None,
    };
    checks::check(r, &Default::default()).0.into_iter().filter_map(pair).collect()
}

/// How many of a mod's files that were here before are looked at.
const BACK: usize = 6;

/// The files that were here in the place of `file`, the latest first: from change to change back in time, each read from
/// its copy in the backup. A copy that is gone (taken back by «Вернуть», or cleaned away) is passed over.
fn stood<'a>(batches: &'a [Batch], p: &'a Profile, file: &str) -> impl Iterator<Item = Local> + 'a {
    // Switched on or off meanwhile, which no journal tells.
    fn bare(f: &str) -> &str {
        f.strip_suffix(".disabled").unwrap_or(f)
    }
    let mut file = file.to_string();
    let mut steps = batches.iter().flat_map(|b| b.steps.iter().rev().map(move |s| (b, s))).filter(|(_, s)| s.dir == "mods" && s.base.is_none() && !s.renamed);
    std::iter::from_fn(move || {
        loop {
            let (b, old) = steps.find_map(|(b, s)| Some((b, s.old.as_ref().filter(|_| s.new.as_deref().map(bare) == Some(bare(&file)))?)))?;
            file.clone_from(old);
            if let Ok((local, _)) = read(&b.path.join("mods").join(old), p, old) {
                return Some(local);
            }
        }
    })
    .take(BACK)
}

/// The version of the mod `i` to go back to, of its `list`: none that Modrinth says clashes with a mod here. In a clash
/// it is the latest of those that were here before (`stood`) whose file gets on with the rest; else, where only Modrinth
/// tells of the clash, the newest earlier one it says nothing of. What an older file itself says is not known till it
/// is here.
fn choose(r: &Report, i: usize, list: Vec<Remote>, stood: impl Iterator<Item = Local>) -> Option<Remote> {
    let it = &r.items[i];
    let here: HashSet<&str> = r.items.iter().filter(|o| o.path != it.path && o.kind == Kind::Mod && o.enabled).filter_map(|o| Some(o.current.as_ref()?.project.as_str())).collect();
    let mut list: Vec<Remote> = list.into_iter().filter(|v| !v.incompatible.iter().any(|p| here.contains(p.as_str()))).collect();
    let of = |r: &Report| clashes(r).into_iter().filter(|c| c.1 == i || c.2 == i).collect::<Vec<_>>();
    let clash = of(r);
    // No file is read for a mod that only needs another game.
    for was in stood.take(if clash.is_empty() { 0 } else { usize::MAX }) {
        let Some(v) = previous(it, &list.iter().filter(|v| v.sha1 == was.sha1).cloned().collect::<Vec<_>>(), &r.channel) else { continue };
        let mut then = r.clone();
        (then.items[i].local, then.items[i].current) = (was, Some(v.clone()));
        if of(&then).is_empty() {
            return Some(v);
        }
        list.retain(|x| x.sha1 != v.sha1);
    }
    clash.iter().all(|c| c.0 == "modrinth" && c.1 == i).then(|| previous(it, &list, &r.channel))?
}

/// The mods an earlier version is looked for: made for another game, with no newer version for this one; or `clashing`,
/// where a newer version that is out may clash as well.
fn wanted(r: &Report, clashing: &HashSet<usize>) -> Vec<usize> {
    r.items.iter().enumerate().filter_map(|(i, it)| {
        (it.enabled && eligible(it, &r.profile) && it.project.as_ref().is_some_and(|p| matches!(p.client.as_str(), "required" | "optional"))
            && !r.copy_of.get(i).is_some_and(Option::is_some)
            && (clashing.contains(&i) || it.update.is_none() && checks::fits_game(it, &r.profile.mc) == Some(false))).then_some(i)
    }).collect()
}

/// Called only on the full scan worker, with the history it has read (`batches`). No file downloads until a single
/// choice is confirmed.
pub fn suggest(r: &mut Report, batches: &[Batch]) {
    let clashing: HashSet<usize> = clashes(r).into_iter().flat_map(|(_, a, b)| [a, b]).collect();
    let ids = wanted(r, &clashing);
    let answers = crate::net::each(&ids, 4, |&i| {
        let it = &r.items[i];
        let project = &it.current.as_ref()?.project;
        let list = api::fitting(project, Kind::Mod, &r.profile, false).ok()?.iter()
            .filter(|v| for_game(v, &r.profile))
            .filter_map(|v| api::remote(v, None)).collect::<Vec<_>>();
        Some((i, choose(r, i, list, stood(batches, &r.profile, &it.file))?))
    });
    for (i, v) in answers.into_iter().flatten() {
        r.items[i].previous = Some(Box::new(v));
    }
}

impl Request {
    pub fn make(it: &Item, p: &Profile, new: Remote, pin: bool) -> Option<Fix> {
        if !eligible(it, p) { return None; }
        let old = it.current.as_ref()?;
        Some(Fix::Rollback(Box::new(Self {
            old: it.path.clone(), original: old.sha1.clone(), profile: p.clone(), new, pin,
            name: it.name().to_string(), from: old.version.clone(),
        })))
    }

    pub fn line(&self) -> String {
        t!("main-update-line", name = &self.name, from = &self.from, to = &self.new.version)
    }

    fn ensure_game(&self, root: &Path, p: &Profile) -> Result<(), String> {
        if p != &self.profile || self.old.parent() != Some(root.join("mods").as_path()) || !same_game(root, p) {
            return Err(stale());
        }
        Ok(())
    }
}

pub(super) fn same_game(root: &Path, p: &Profile) -> bool {
    if p.unconfirmed || p.server() || p.loader.is_empty() || p.mc.is_empty() { return false; }
    if !p.official() {
        crate::launcher::others::at(root).is_some_and(|g| g.profile == *p)
    } else if !p.install.is_empty() {
        crate::launcher::starter::own_folders(&p.launcher_home(root)).iter().any(|g| g.dir == root && g.profile == *p)
    } else {
        scan::version_here(root, &p.id) && scan::version_profile(root, &p.id) == *p
    }
}

/// Read the actual enabled jars. A partial directory enumeration cannot prove that a mod is absent.
fn paths(root: &Path, old: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root.join("mods")).map_err(|_| unavailable())? {
        let path = entry.map_err(|_| unavailable())?.path();
        if path == old || path.extension().is_some_and(|s| s.eq_ignore_ascii_case("jar")) {
            if !path.is_file() || path.to_str().is_none() { return Err(unavailable()); }
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

fn read(path: &Path, p: &Profile, shown: &str) -> Result<(Local, Vec<Local>), String> {
    let failed = || t!("scan-unread", file = shown);
    let hash = scan::sha1_file(path).map_err(|_| failed())?;
    let (mut local, parts) = super::jar::checked_mod(path, p.reader()).ok_or_else(failed)?;
    (local.sha1, local.at) = (hash, Some(path.to_path_buf()));
    Ok((local, parts))
}

struct Snapshot {
    report: Report,
    index: usize,
    parts: Vec<Vec<Local>>,
}

fn snapshot(root: &Path, p: &Profile, req: &Request) -> Result<Snapshot, String> {
    req.ensure_game(root, p)?;
    let mut report = Report { profile: p.clone(), java: scan::game_info(root, p).2, amends: super::amend::read(root, p), ..Default::default() };
    let mut parts = Vec::new();
    for path in paths(root, &req.old)? {
        let file = super::changes::name(&path);
        let (local, nested) = read(&path, p, &file)?;
        report.items.push(Item { file, path, kind: Kind::Mod, enabled: true, local, ..Default::default() });
        parts.push(nested);
    }
    let index = report.items.iter().position(|it| it.path == req.old && it.local.sha1 == req.original).ok_or_else(stale)?;
    Ok(Snapshot { report, index, parts })
}

fn lookup(hashes: &[&str], project: &str) -> Result<(Value, Value), String> {
    let known = api::post("/version_files", json!({"hashes": hashes, "algorithm": "sha1"})).map_err(|_| unavailable())?;
    let info = api::get(&format!("/project/{}", crate::net::enc(project))).map_err(|_| unavailable())?;
    Ok((known, info))
}

fn metadata(known: &Value, hash: &str) -> Result<Remote, String> {
    let v = &known[hash];
    let mut r = api::remote(v, Some(hash)).ok_or_else(unavailable)?;
    if r.sha1 != hash || r.project.is_empty() || r.version_id.is_empty() || !v["dependencies"].is_array() {
        return Err(unavailable());
    }
    // A version-specific exclusion is narrower than a project exclusion. Check both below.
    r.incompatible.clear();
    Ok(r)
}

/// Why the older version is not put in. A mod it lacks may be known only by its code or its id: Modrinth is asked for
/// the name when that is about to be said (`Why::words`), and only then.
enum Why {
    Said(String),
    Needs { name: String, title: String, project: Option<String>, version: Option<String> }, // `title`: empty if not known here
    Lacks { report: Box<Report>, cause: Cause, text: String },
}

impl From<String> for Why {
    fn from(text: String) -> Self {
        Why::Said(text)
    }
}

impl Why {
    /// In words: `named` as the function of that name, `resolve` as `modrinth::resolve`.
    fn words(self, named: impl Fn(Option<&str>, Option<&str>) -> (String, String), resolve: impl Fn(&[String]) -> HashMap<String, (String, String)>) -> String {
        match self {
            Why::Said(text) => text,
            Why::Needs { name, title, project, version } => {
                let known = !title.is_empty();
                let (told, number) = if known && version.is_none() { Default::default() } else { named(project.as_deref().filter(|_| !known), version.as_deref()) };
                let title = if known { title } else { told };
                let what = match &version {
                    _ if title.is_empty() => "nothing",
                    None => "mod",
                    Some(_) if number.is_empty() => "other",
                    Some(_) => "version",
                };
                t!("versions-requires", what = what, name = name, mod = title, version = number)
            }
            Why::Lacks { mut report, cause, text } => {
                let Cause::Missing(_, id) = &cause else { return text };
                report.missing_titles = resolve(std::slice::from_ref(id)).into_iter().map(|(id, (_, title))| (id, title)).collect();
                checks::check(&report, &Default::default()).0.into_iter().find(|i| i.cause.as_ref() == Some(&cause)).map_or(text, |i| i.text)
            }
        }
    }
}

/// The title of a required project and the number of its required version, as Modrinth has them; empty: not told.
fn named(project: Option<&str>, version: Option<&str>) -> (String, String) {
    let version = version.and_then(|v| api::versions_by_id(&[v]).ok()?.into_iter().next()).unwrap_or_default();
    let title = project.or(version["project_id"].as_str()).and_then(|p| api::faces(&[p]).remove(p)).unwrap_or_default().title;
    (title, version["version_number"].as_str().unwrap_or_default().to_string())
}

fn declarations(r: &Report, known: &Value) -> Result<Vec<(Cause, Why)>, String> {
    let mut out = Vec::new();
    for (i, it) in r.items.iter().enumerate().filter(|(_, it)| it.current.is_some() && r.profile.accepts(it) && it.local.env != "server") {
        for d in known[&it.local.sha1]["dependencies"].as_array().ok_or_else(unavailable)? {
            let required = match d["dependency_type"].as_str() {
                Some("required") => true,
                Some("incompatible") => false,
                Some("optional" | "embedded") => continue,
                _ => return Err(unavailable()),
            };
            let project = d["project_id"].as_str().filter(|s| !s.is_empty());
            let version = d["version_id"].as_str().filter(|s| !s.is_empty());
            let id = project.or(version).ok_or_else(|| t!("versions-unknown-file", name = it.name()))?;
            let found = r.items.iter().enumerate().find(|(j, o)| {
                *j != i && r.profile.accepts(o) && o.local.env != "server" && o.current.as_ref().is_some_and(|v|
                    project.is_none_or(|p| p == v.project) && version.is_none_or(|n| n == v.version_id))
            });
            if required && found.is_none() {
                // Here in another version, or switched off: its name is known.
                let here = r.items.iter().find(|o| project.is_some() && o.current.as_ref().map(|v| v.project.as_str()) == project);
                let title = here.map(|o| o.name().to_string()).unwrap_or_default();
                let why = Why::Needs { name: it.name().into(), title, project: project.map(String::from), version: version.map(String::from) };
                out.push((Cause::Missing(i, format!("modrinth/{id}/{version:?}")), why));
            } else if !required && let Some((j, other)) = found {
                out.push((Cause::Pair("modrinth", i, j, id.into()), t!("scan-incompatible", name = it.name(), other = other.name()).into()));
            }
        }
    }
    Ok(out)
}

fn problems(r: &Report, known: &Value) -> Result<Vec<(Cause, Why)>, String> {
    let mut out = declarations(r, known)?;
    out.extend(checks::check(r, &Default::default()).0.into_iter().filter(|i| i.warns()).filter_map(|i| Some((i.cause?, i.text.into()))));
    Ok(out)
}

/// Give each embedded mod its own rules and a stable slot on both sides. A standalone
/// mod takes precedence, otherwise the newest active copy supplies that id.
pub(super) fn active(r: &Report, parts: &[Vec<Local>]) -> std::collections::BTreeMap<String, (usize, Local)> {
    let mut active = std::collections::BTreeMap::<String, (usize, Local)>::new();
    for (owner, jars) in parts.iter().enumerate() {
        for part in jars {
            if r.items.iter().any(|it| it.local.id == part.id && r.profile.accepts(it) && it.local.env != "server") {
                continue;
            }
            if active.get(&part.id).is_none_or(|(_, v)| super::version::cmp_ver(&part.version, &v.version).is_gt()) {
                active.insert(part.id.clone(), (owner, part.clone()));
            }
        }
    }
    active
}

fn embedded(before: &mut Report, after: &mut Report, mut parts: Vec<Vec<Local>>, i: usize, new: Vec<Local>) -> HashSet<usize> {
    let mut changed = HashSet::from([i]);
    let mut was = active(before, &parts);
    parts[i] = new;
    let mut now = active(after, &parts);
    let ids: std::collections::BTreeSet<_> = was.keys().chain(now.keys()).cloned().collect();
    for id in ids {
        let a = was.remove(&id);
        let b = now.remove(&id);
        if a.as_ref().map(|x| x.0) != b.as_ref().map(|x| x.0) || b.as_ref().is_some_and(|x| x.0 == i) {
            changed.insert(after.items.len());
        }
        for (r, part) in [(&mut *before, a), (&mut *after, b)] {
            let it = match part {
                Some((owner, local)) => Item { path: r.items[owner].path.clone(), file: id.clone(), enabled: true, local, ..Default::default() },
                None => Item::default(),
            };
            r.items.push(it);
        }
    }
    changed
}

fn compare(snapshot: Snapshot, local: Local, nested: Vec<Local>, known: &Value, target: Remote) -> Result<Item, Why> {
    let Snapshot { report: mut was, index: i, parts } = snapshot;
    // Server-only jars cannot supply a client dependency.
    for it in &mut was.items {
        if it.local.env == "server" { it.enabled = false; }
    }
    let mut r = was.clone();
    let it = &mut r.items[i];
    if !it.enabled || !r.profile.accepts(it) || it.local.id != local.id || local.env == "server" || !local.loaders.iter().any(|l| super::model::runs_on(l, &r.profile.loader)) {
        return Err(unavailable().into());
    }
    it.local = local;
    it.path = it.path.with_file_name(&target.file);
    it.file.clone_from(&target.file);
    it.current = Some(target);
    // What the older version has not got yet, a mod here may call.
    let mut then = r.clone();
    scan::relations(&mut then);
    if let Some(p) = checks::gone(&was, &then, &[i], &[i]).into_iter().find(|p| p.level == Level::Error) {
        return Err(p.text.into());
    }
    let changed = embedded(&mut was, &mut r, parts, i, nested);
    super::amend::apply(&mut was);
    super::amend::apply(&mut r);
    let before: HashSet<_> = problems(&was, known)?.into_iter().map(|(key, _)| key).collect();
    checks::certain_ranges(&r, &changed)?;
    for (key, why) in problems(&r, known)? {
        let touches = match &key {
            Cause::Pair(_, a, b, _) => changed.contains(a) || changed.contains(b),
            Cause::File(a) | Cause::Missing(a, _) | Cause::Version(a, _) | Cause::Unfit(_, a) => changed.contains(a),
            Cause::Note(..) => false,
        };
        if touches || !before.contains(&key) {
            return Err(match why {
                Why::Said(text) if matches!(key, Cause::Missing(..)) => Why::Lacks { report: Box::new(r), cause: key, text },
                why => why,
            });
        }
    }
    Ok(r.items.swap_remove(i))
}

/// A retry starts here again. No network or waits after the final comparison of disk contents.
pub(crate) fn apply(req: &Request, root: &Path, p: &Profile, stamp: &str, watch: &dyn Watch) -> Result<apply::Done, String> {
    execute(req, root, p, stamp, watch, lookup, |new| apply::download(new, root, watch, &req.name)).map_err(|why| why.words(named, api::resolve))
}

fn execute(
    req: &Request, root: &Path, p: &Profile, stamp: &str, watch: &dyn Watch,
    fetch: impl FnOnce(&[&str], &str) -> Result<(Value, Value), String>,
    download: impl FnOnce(&Remote) -> Result<PathBuf, String>,
) -> Result<apply::Done, Why> {
    let active = || if watch.stopped() { Err(t!("net-why-stopped")) } else { Ok(()) };
    active()?;
    let Snapshot { report: mut r, index: i, parts } = snapshot(root, p, req)?;
    let mut hashes = r.items.iter().map(|it| it.local.sha1.as_str()).collect::<Vec<_>>();
    hashes.push(&req.new.sha1);
    let (known, project) = fetch(&hashes, &req.new.project)?;
    for it in &mut r.items {
        it.current = Some(metadata(&known, &it.local.sha1).map_err(|_| t!("versions-unknown-file", name = it.name()))?);
    }
    let target = metadata(&known, &req.new.sha1).map_err(|_| t!("versions-unknown-file", name = format!("{} {}", req.name, req.new.version)))?;
    let old = r.items[i].current.as_ref().ok_or_else(unavailable)?;
    let data = &known[&target.sha1];
    let title = project["title"].as_str().filter(|t| !t.is_empty()).ok_or_else(unavailable)?;
    let channel = prefs::load_channel(root);
    if project["id"] != target.project || project["project_type"] != "mod"
        || !matches!(project["client_side"].as_str(), Some("required" | "optional"))
        || old.version != req.from || target.version_id != req.new.version_id || target.project != req.new.project
        || target.version != req.new.version || target.file != req.new.file || target.channel != req.new.channel
        || !fits(old, &target, title, &channel)
        || !for_game(data, p)
    {
        return Err(unavailable().into());
    }
    active()?;
    let tmp = download(&target)?;
    let (local, nested) = read(&tmp, p, &target.file)?;
    if local.sha1 != target.sha1 { return Err(stale().into()); }
    let java = r.java;
    let snapshot = r.items.iter().map(|it| (it.path.clone(), it.local.sha1.clone())).collect::<Vec<_>>();
    let item = compare(Snapshot { report: r, index: i, parts }, local, nested, &known, target)?;
    watch.hold();
    active()?;
    req.ensure_game(root, p)?;
    if scan::game_info(root, p).2 != java || prefs::load_channel(root) != channel || paths(root, &req.old)?.iter().ne(snapshot.iter().map(|(path, _)| path)) {
        return Err(stale().into());
    }
    let downloaded = (tmp.clone(), req.new.sha1.clone());
    for (path, hash) in snapshot.iter().chain([&downloaded]) {
        active()?;
        if scan::sha1_file(path).map_err(|_| t!("scan-unread", file = super::changes::name(path)))? != *hash { return Err(stale().into()); }
    }
    let dest = if req.old.extension().is_some_and(|e| e.eq_ignore_ascii_case("disabled")) {
        item.path.with_file_name(format!("{}.disabled", item.file))
    } else { item.path.clone() };
    if !super::changes::same_file(&dest, &req.old) && dest.try_exists().map_err(|_| unavailable())? { return Err(stale().into()); }
    active()?;
    if scan::game_running(root, p) { return Err(stale().into()); }
    active()?;
    let from = api::remote(&known[&req.new.sha1], Some(&req.new.sha1)).map(|new| Source { new, about: Some(api::named(&project)) });
    let mut steps = apply::swap(root, Kind::Mod, &req.old, &tmp, &item.file, from.as_ref(), stamp)?;
    scan::forget_cached(root, &req.old, &dest);
    // The pin goes with the batch: «Вернуть» brings the newer version back unpinned, as it was.
    if req.pin { steps.extend(care::pin_step(root, &item)); }
    Ok(apply::Done { log: req.line(), steps, freed: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{queue, testkit};
    use crate::game::changes;

    fn read(path: &Path) -> Result<Local, String> {
        super::read(path, &testkit::fabric_game(), "test.jar").map(|pair| pair.0)
    }

    fn version(hash: &str, id: &str, n: &str) -> Value {
        json!({"id":format!("{id}{n}"), "project_id":id, "version_number":n, "version_type":"release",
            "name":format!("{id} {n}"), "date_published":format!("2026-01-0{n}T01:00:00Z"),
            "game_versions":["26.3"], "loaders":["fabric"], "dependencies":[],
            "files":[{"primary":true, "hashes":{"sha1":hash}, "filename":format!("{id}-{n}.jar"),
                "url":"https://cdn.modrinth.com/mock.jar"}]})
    }

    struct Fixture {
        root: PathBuf,
        tmp: PathBuf,
        req: Box<Request>,
        known: Value,
    }

    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); }
    }

    impl Fixture {
        fn new(label: &str) -> Self {
            let root = testkit::game_folder(label);
            let id = "fabric-loader-0.20.1-26.3";
            let dir = root.join("versions").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("{id}.json")), r#"{"inheritsFrom":"26.3"}"#).unwrap();
            let p = scan::version_profile(&root, id);
            let old = root.join("mods/lib-2.jar");
            let tmp = root.join("target.part");
            testkit::zip(&old, &[("fabric.mod.json", r#"{"id":"lib","version":"2","depends":{"minecraft":">=27"}}"#)]);
            testkit::zip(&tmp, &[("fabric.mod.json", r#"{"id":"lib","name":"Lib","version":"1","depends":{"minecraft":"26.3"}}"#)]);
            let local = read(&old).unwrap();
            let hash = read(&tmp).unwrap().sha1;
            let known = json!({(local.sha1.clone()):version(&local.sha1,"lib","2"), (hash.clone()):version(&hash,"lib","1")});
            let current = Some(metadata(&known, &local.sha1).unwrap());
            let item = Item { path: old, local, current, enabled:true, ..Default::default() };
            let Fix::Rollback(req) = Request::make(&item, &p, metadata(&known, &hash).unwrap(), true).unwrap() else { panic!() };
            Fixture { root, tmp, req, known }
        }

        fn run(&self, watch: &dyn Watch) -> Result<apply::Done, String> {
            self.told(watch, |_, _| panic!("nothing to name"))
        }

        /// `run`, with Modrinth's answer about a name.
        fn told(&self, watch: &dyn Watch, named: impl Fn(Option<&str>, Option<&str>) -> (String, String)) -> Result<apply::Done, String> {
            execute(&self.req, &self.root, &self.req.profile, "one", watch,
                |_, _| Ok((self.known.clone(), json!({"id":"lib","title":"lib","client_side":"required","project_type":"mod"}))),
                |_| Ok(self.tmp.clone()))
                .map_err(|why| why.words(named, |ids| ids.iter().filter(|id| *id == "cloth-config").map(|id| (id.clone(), ("9s6osm5g".into(), "Cloth Config API".into()))).collect()))
        }
    }

    /// What the older version needs and lacks is said by its name and version number, as Modrinth has them, never by
    /// Modrinth's codes; a mod that is here in another version, by the name it has here.
    #[test]
    fn a_mod_it_needs_is_named() {
        crate::i18n::set("ru");
        let mut f = Fixture::new("rollback-needs");
        let app = f.root.join("mods/app-2.jar");
        testkit::zip(&app, &[("fabric.mod.json", r#"{"id":"app","name":"Other App","version":"2"}"#)]);
        let hash = scan::sha1_file(&app).unwrap();
        f.known[&hash] = version(&hash, "ProjApp1", "2");
        let key = f.req.new.sha1.clone();
        let mut needs = |rule: Value, project: &str, title: &str, number: &str| {
            f.known[&key]["dependencies"] = json!([rule]);
            let e = f.told(&(), |p, v| {
                assert!(p.is_none_or(|p| p == project), "a mod that is here is not asked about: {p:?} {v:?}");
                (if p.is_some() { title.into() } else { String::new() }, number.into())
            });
            assert!(f.req.old.exists());
            e.err().unwrap()
        };
        let rule = |project: &str, version: Value| json!({"dependency_type":"required","project_id":project,"version_id":version});
        assert_eq!(needs(rule("AbCd1234", "Zz99Yy88".into()), "AbCd1234", "Some Library", "3.4.1"), "Для «Lib» нужен мод «Some Library» именно версии 3.4.1.");
        assert_eq!(needs(rule("AbCd1234", Value::Null), "AbCd1234", "Some Library", ""), "Для «Lib» нужен мод «Some Library», а среди включённых его нет.");
        assert_eq!(needs(rule("ProjApp1", "Zz99Yy88".into()), "", "", "1.0"), "Для «Lib» нужен мод «Other App» именно версии 1.0.");
        // Modrinth does not tell: no codes.
        assert_eq!(needs(rule("ProjApp1", "Zz99Yy88".into()), "", "", ""), "Для «Lib» нужна определённая версия мода «Other App». Какая — узнать не удалось.");
        assert_eq!(needs(rule("AbCd1234", "Zz99Yy88".into()), "AbCd1234", "", ""), "Для «Lib» нужен ещё один мод с Modrinth. Как он называется, узнать не удалось.");
        // What the file itself asks for: by Modrinth's title, else by the mod's own id.
        for (id, name) in [("cloth-config", "Cloth Config API"), ("unheard-of", "unheard-of")] {
            testkit::zip(&f.tmp, &[("fabric.mod.json", &json!({"id":"lib","name":"Lib","version":"1","depends":{id:"*"}}).to_string())]);
            let hash = scan::sha1_file(&f.tmp).unwrap();
            f.known[&hash] = version(&hash, "lib", "1");
            f.req.new = metadata(&f.known, &hash).unwrap();
            assert_eq!(f.run(&()).err().unwrap(), format!("Для «Lib» нужен ещё один мод — «{name}», а его нет."));
        }
    }

    /// What a mod here calls came only with the newer version.
    #[test]
    fn what_another_calls_is_not_taken_away() {
        let mut f = Fixture::new("rollback-classes");
        let made = |v: &str, has: &[&str]| testkit::coded(&format!(r#"{{"id":"lib","name":"Lib","version":"{v}"}}"#), has, &[], &[]);
        let app = f.root.join("mods/app-2.jar");
        fs::write(&f.req.old, made("2", &["lib/main/Lib", "lib/api/New"])).unwrap();
        fs::write(&f.tmp, made("1", &["lib/main/Lib"])).unwrap();
        let mut go = |calls: &str| {
            fs::write(&app, testkit::coded(r#"{"id":"app","name":"App","version":"2","depends":{"lib":"*"}}"#, &["app/main/App"], &[calls], &[])).unwrap();
            for (path, id, n) in [(&f.req.old, "lib", "2"), (&f.tmp, "lib", "1"), (&app, "app", "2")] {
                let hash = scan::sha1_file(path).unwrap();
                f.known[&hash] = version(&hash, id, n);
            }
            let (old, new) = (read(&f.req.old).unwrap(), scan::sha1_file(&f.tmp).unwrap());
            let current = Some(metadata(&f.known, &old.sha1).unwrap());
            let item = Item { path: f.req.old.clone(), local: old, current, enabled: true, ..Default::default() };
            let Fix::Rollback(req) = Request::make(&item, &f.req.profile, metadata(&f.known, &new).unwrap(), true).unwrap() else { panic!() };
            f.req = req;
            f.run(&()).map(|_| ())
        };
        assert_eq!(go("lib/api/New").err().unwrap(), t!("scan-gone", sure = 1, name = "App", version = "2", other = "Lib", new = "1"));
        go("lib/main/Lib").unwrap();
    }

    /// Real network: a project's title and a version's number by their codes; a code Modrinth does not have gives neither.
    #[test]
    #[ignore]
    fn modrinth_tells_the_names() {
        let p = testkit::fabric_game();
        let sodium = api::versions_only("AANobbMI", Kind::Mod, &p).unwrap().remove(0);
        assert_eq!(named(Some("AANobbMI"), Some(&sodium.version_id)), ("Sodium".to_string(), sodium.version.clone()));
        assert_eq!(named(None, Some(&sodium.version_id)), ("Sodium".to_string(), sodium.version));
        assert_eq!(named(Some("AANobbMI"), None), ("Sodium".to_string(), String::new()));
        assert_eq!(named(Some("00000000"), Some("00000000")), Default::default());
    }

    fn with_child(path: &Path, id: &str, n: &str, child: Value) {
        use std::io::Write;
        let inner = path.with_extension("zip");
        testkit::zip(&inner, &[("fabric.mod.json", &child.to_string())]);
        let mut out = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        out.start_file("fabric.mod.json", options).unwrap();
        let top = json!({"id":id,"version":n,"jars":[{"file":"META-INF/part.jar"}]});
        out.write_all(top.to_string().as_bytes()).unwrap();
        out.start_file("META-INF/part.jar", options).unwrap();
        out.write_all(&fs::read(inner).unwrap()).unwrap();
        out.finish().unwrap();
    }

    #[test]
    fn nested_requirements_and_conflicts_are_checked_in_both_directions() {
        for (label, child, reverse, allowed) in [
            ("needs",json!({"depends":{"missing":">=2"}}),json!({}),false),
            ("breaks",json!({"breaks":{"app":"*"}}),json!({}),false),
            ("reverse",json!({}),json!({"conflicts":{"lib":"<2"}}),false),
            ("reverse-need",json!({}),json!({"depends":{"lib":">=2"}}),false),
            ("invalid",json!({"depends":{"unused":false}}),json!({}),false),
            ("server",json!({"environment":"server","depends":{"absent":"*"}}),json!({}),true),
            ("works",json!({"depends":{"app":">=1"}}),json!({"depends":{"lib":"*"}}),true),
        ] {
            let mut f = Fixture::new(&format!("rollback-nested-{label}"));
            let nested = |mut v: Value, id: &str| {
                v["id"] = id.into();
                v["version"] = "1".into();
                v
            };
            with_child(&f.tmp,"lib","1",nested(child,"child"));
            let path = f.root.join("mods/app.jar");
            with_child(&path,"app","1",nested(reverse,"other-child"));
            for (path, id) in [(&f.tmp, "lib"), (&path, "app")] {
                let hash = scan::sha1_file(path).unwrap();
                f.known[&hash] = version(&hash, id, "1");
                if id == "lib" { f.req.new = metadata(&f.known, &hash).unwrap(); }
            }
            let result = f.run(&());
            assert_eq!(result.is_ok(), allowed, "{label}: {:?}", result.err());
            assert_eq!(f.req.old.exists(), !allowed);
        }
    }

    /// In a game of Prism Launcher its record of the mod goes back to the older version too, and comes back with the undo.
    #[test]
    fn prisms_record_goes_back_with_the_mod() {
        let mut f = Fixture::new("rollback-prism/minecraft");
        fs::write(f.root.with_file_name("mmc-pack.json"), "{}").unwrap();
        f.known[&f.req.new.sha1]["dependencies"] = json!([{"project_id":"other", "dependency_type":"incompatible"}]);
        let record = f.root.join("mods/.index/lib.pw.toml");
        let was = "filename = 'lib-2.jar'\nname = 'lib'\nx-prismlauncher-lock-update = true\n\n[update.modrinth]\nmod-id = 'lib'\nversion = 'lib2'";
        fs::create_dir_all(record.parent().unwrap()).unwrap();
        fs::write(&record, was).unwrap();
        let done = f.run(&()).unwrap();
        let t: toml::Table = fs::read_to_string(&record).unwrap().parse().unwrap();
        assert_eq!((t["filename"].as_str(), t["update"]["modrinth"]["version"].as_str()), (Some("lib-1.jar"), Some("lib1")));
        assert_eq!((t["x-prismlauncher-lock-update"].as_bool(), t["x-prismlauncher-dependencies"][0]["type"].as_str()), (Some(true), Some("INCOMPATIBLE")));
        changes::write_journal(&f.root, "one", &done.steps);
        changes::restore(&f.root, &changes::backup_dir(&f.root).join("one"), "undo").unwrap();
        assert_eq!(fs::read_to_string(&record).unwrap(), was);
        assert!(f.req.old.exists());
    }

    /// The older version's file is named as the one here but for the case of a letter: it was taken for another file in
    /// the way, and the older version did not go in.
    #[test]
    fn an_older_file_that_differs_in_case_only() {
        let mut f = Fixture::new("rollback-case");
        let hash = f.req.new.sha1.clone();
        f.known[&hash]["files"][0]["filename"] = "Lib-2.jar".into();
        f.req.new = metadata(&f.known, &hash).unwrap();
        let done = f.run(&()).unwrap();
        let mods = f.root.join("mods");
        assert_eq!(testkit::names(&mods), ["Lib-2.jar"]);
        assert_eq!(scan::sha1_file(&mods.join("Lib-2.jar")).unwrap(), hash);
        changes::write_journal(&f.root, "one", &done.steps);
        changes::restore(&f.root, &changes::backup_dir(&f.root).join("one"), "undo").unwrap();
        assert_eq!(testkit::names(&mods), ["lib-2.jar"]);
        assert_eq!(scan::sha1_file(&mods.join("lib-2.jar")).unwrap(), f.req.original);
    }

    #[test]
    fn second_queued_replacement_sees_the_first_on_disk() {
        let mut f = Fixture::new("rollback-order");
        let app = f.root.join("mods/app-2.jar");
        let next = f.root.join("app.part");
        testkit::zip(&app, &[("fabric.mod.json", r#"{"id":"app","version":"2"}"#)]);
        testkit::zip(&next, &[("fabric.mod.json", r#"{"id":"app","version":"1","depends":{"lib":">=2"}}"#)]);
        testkit::zip(&f.tmp, &[("fabric.mod.json", r#"{"id":"lib","version":"1","depends":{"app":">=2"}}"#)]);
        for (path,id,n) in [(&app,"app","2"),(&next,"app","1"),(&f.tmp,"lib","1")] {
            let hash = scan::sha1_file(path).unwrap();
            f.known[&hash] = version(&hash, id, n);
        }
        f.req.new = metadata(&f.known, &scan::sha1_file(&f.tmp).unwrap()).unwrap();
        let second = Request {
            old: app.clone(), name: "app".into(), original: scan::sha1_file(&app).unwrap(),
            new: metadata(&f.known, &scan::sha1_file(&next).unwrap()).unwrap(),
            ..*f.req.clone()
        };
        let mut cached = scan::scan_local(&f.root, &f.req.profile);
        scan::relations(&mut cached);
        f.run(&()).unwrap();
        let result = execute(&second, &f.root, &f.req.profile, "two", &(),
            |_,_| Ok((f.known.clone(), json!({"id":"app","title":"app","client_side":"optional","project_type":"mod"}))),
            |_| Ok(next.clone()));
        assert!(result.is_err());
        assert_eq!(read(&app).unwrap().version, "2");
        assert_eq!(read(&f.root.join("mods/lib-1.jar")).unwrap().version, "1");
    }

    #[test]
    fn stale_release_or_settings_cannot_be_bypassed_by_retrying() {
        let mut f = Fixture::new("rollback-metadata");
        let key = f.req.new.sha1.clone();
        for (field, value) in [
            ("loaders", json!(["neoforge"])), ("game_versions",json!(["27"])),
            ("version_type",json!("beta")), ("name",json!("lib 1 Lite")), ("project_id",json!("another")),
        ] {
            f.known[&key][field] = value;
            assert!(f.run(&()).is_err(), "{field}");
            assert!(f.req.old.exists());
            f.known[&key] = version(&key,"lib","1");
        }
        f.known[&key]["version_type"] = "beta".into();
        f.req.new.channel = "beta".into();
        assert!(f.run(&()).is_err());
        prefs::save_channel(&f.root, "beta");
        f.run(&()).unwrap();
    }

    #[test]
    fn a_file_missing_from_the_response_is_named() {
        let f = Fixture::new("rollback-unknown");
        let path = f.root.join("mods/unlisted.jar");
        testkit::zip(&path, &[("fabric.mod.json", r#"{"id":"unlisted","version":"1"}"#)]);
        let e = f.run(&()).err().unwrap();
        assert!(e.contains("unlisted") && !e.contains(".jar") && e.contains("Modrinth"), "{e}");
        assert!(f.req.old.exists());
    }

    #[test]
    fn restores_the_real_file_and_keeps_a_pin_after_resume() {
        let f = Fixture::new("rollback-restore");
        let fix = Fix::Rollback(f.req.clone());
        let g = queue::Game { root:f.root.clone(), p:f.req.profile.clone(), at:None, name:"local".into() };
        queue::keep(&[(g, "test".into(), vec![fix.clone()])]);
        let left = queue::left(&f.root).unwrap();
        assert_eq!(left.tasks[0].fixes, [fix]);
        assert_eq!(queue::replan(&left.tasks[0].fixes, &Report::default()), left.tasks[0].fixes);
        let done = f.run(&()).unwrap();
        let installed = f.root.join("mods/lib-1.jar");
        assert_eq!(read(&installed).unwrap().version, "1");
        assert!(!f.req.old.exists());
        let mut r = scan::scan_local(&f.root, &f.req.profile);
        care::hold(&f.root, &mut r);
        assert!(care::pinned(&r, &r.items[0]));
        changes::write_journal(&f.root, "one", &done.steps);
        changes::restore(&f.root, &changes::backup_dir(&f.root).join("one"), "two").unwrap();
        assert_eq!(read(&f.req.old).unwrap().sha1, f.req.original);
        assert!(!installed.exists());
    }

    /// «Вернуть» of a rollback brings everything back as it was, the pin too: the newer version comes back unpinned, and
    /// «Обновить все» sees the mod again (it stayed pinned for ever). Its undo pins it again. A rollback journal written
    /// before pins were its steps is undone as it always was, and leaves the pin alone.
    #[test]
    fn undoing_a_rollback_takes_its_pin_away() {
        let f = Fixture::new("rollback-pin-undo");
        let done = f.run(&()).unwrap();
        assert!(done.steps.iter().any(|s| s.dir == changes::PIN_STEP), "the pin is a step of the batch");
        changes::write_journal_as(&f.root, "one", changes::What::Rollback, &done.steps).unwrap();
        let shown = changes::batch(&changes::backup_dir(&f.root).join("one")).unwrap();
        assert!(shown.steps.iter().all(|s| s.dir == "mods"), "the history shows and counts the files: {:?}", shown.steps);
        let held = |root: &Path| {
            let mut r = scan::scan_local(root, &f.req.profile);
            for it in &mut r.items {
                it.update = Some(Remote { version: "3".into(), ..Default::default() });
            }
            care::hold(root, &mut r);
            (care::pinned(&r, &r.items[0]), r.items[0].update.is_none())
        };
        assert_eq!(held(&f.root), (true, true), "pinned after the rollback, its update held back");
        let undo = changes::restore(&f.root, &changes::backup_dir(&f.root).join("one"), "two").unwrap();
        assert_eq!(read(&f.req.old).unwrap().sha1, f.req.original, "the newer file back");
        assert_eq!(held(&f.root), (false, false), "not pinned: «Обновить все» sees it again");
        changes::write_journal_as(&f.root, "two", changes::What::Undo, &undo).unwrap();
        changes::restore(&f.root, &changes::backup_dir(&f.root).join("two"), "three").unwrap();
        assert!(held(&f.root).0, "the undo undone: pinned again");

        // A journal from before: its file steps only. Undone as ever; the pin, put by hand since, stays.
        let g = Fixture::new("rollback-pin-old");
        let done = g.run(&()).unwrap();
        let files: Vec<changes::Undo> = done.steps.into_iter().filter(|s| s.dir != changes::PIN_STEP).collect();
        changes::write_journal_as(&g.root, "one", changes::What::Rollback, &files).unwrap();
        changes::restore(&g.root, &changes::backup_dir(&g.root).join("one"), "two").unwrap();
        assert_eq!(read(&g.req.old).unwrap().sha1, g.req.original);
        assert!(held(&g.root).0, "an old journal leaves the pin as it is");
    }

    #[test]
    fn a_wait_or_cancel_never_authorizes_an_old_snapshot() {
        struct During(PathBuf);
        impl Watch for During {
            fn hold(&self) { fs::write(&self.0, "different").unwrap(); }
        }
        struct Stop;
        impl Watch for Stop { fn stopped(&self) -> bool { true } }
        let f = Fixture::new("rollback-wait");
        assert!(f.run(&Stop).is_err());
        assert!(execute(&f.req, &f.root, &f.req.profile, "no", &(), |_,_| Err(unavailable()), |_| panic!()).is_err());
        assert!(f.req.ensure_game(&f.root, &Profile::default()).is_err());
        assert!(f.run(&During(f.root.join("mods/other.jar"))).is_err());
        assert_eq!(read(&f.req.old).unwrap().sha1, f.req.original);
        assert!(f.run(&()).is_err(), "unreadable jar on retry");
        fs::remove_file(f.root.join("mods/other.jar")).unwrap();
        let _ = scan::scan_local(&f.root, &f.req.profile);
        assert!(f.run(&During(f.req.old.clone())).is_err());
        assert!(f.run(&()).is_err(), "never trust the previous cache");
        assert_eq!(fs::read(&f.req.old).unwrap(), b"different");
    }

    #[test]
    fn picks_an_earlier_release_for_the_same_variant_only() {
        let f = Fixture::new("rollback-pick");
        let old = metadata(&f.known, &f.req.original).unwrap();
        let item = Item { current:Some(old), project:Some(super::super::model::Project { title:"lib".into(), ..Default::default() }), ..Default::default() };
        let good = f.req.new.clone();
        let mut beta = good.clone();
        beta.channel = "beta".into();
        let mut wrong = good.clone();
        wrong.name.push_str(" Lite");
        let mut newer = good.clone();
        newer.date = "2027-01-01".into();
        assert!(previous(&item, &[wrong, newer, beta.clone()], "release").is_none());
        assert!(previous(&item, &[beta], "beta").is_some());
        assert_eq!(previous(&item, std::slice::from_ref(&good), "release"), Some(good));
    }

    /// Two mods that clash since one was updated: back to the version that was here before, where its file shows it gets
    /// on with the other; where only Modrinth tells of the clash, to the newest one it says nothing of.
    #[test]
    fn a_clash_goes_back_to_a_version_that_gets_on() {
        let remote = |project: &str, n: u32| Remote { project: project.into(), version_id: format!("{project}{n}"), version: n.to_string(), channel: "release".into(), date: format!("2026-0{n}-01"),
            url: format!("https://cdn.modrinth.com/{project}{n}.jar"), file: format!("{project}-{n}.jar"), sha1: n.to_string().repeat(40), ..Default::default() };
        let list = || vec![remote("land", 3), remote("land", 2), remote("land", 1)];
        let file = |n: u32, breaks: &[(&str, &str)]| Local { sha1: n.to_string().repeat(40), ..testkit::fabric_mod("x", "land", &n.to_string(), &[], breaks).local };
        let game = |breaks: &[(&str, &str)]| {
            let mut a = testkit::item("mods/land-3.jar", file(3, breaks));
            let mut b = testkit::fabric_mod("mods/hills-5.jar", "hills", "5", &[], &[]);
            (a.current, b.current) = (Some(remote("land", 3)), Some(remote("hills", 5)));
            a.project = Some(super::super::model::Project { title: "land".into(), ..Default::default() });
            Report { profile: testkit::fabric_game(), channel: "release".into(), items: vec![a, b], ..Default::default() }
        };
        let told = |v: Option<Remote>| v.map(|v| v.version);
        let r = game(&[("hills", "*")]);
        assert_eq!(clashes(&r), [("breaks", 0, 1)]);
        let choose = |r: &Report, list: Vec<Remote>, stood: Vec<Local>| choose(r, 0, list, stood.into_iter());
        let clashed = || file(2, &[("hills", "*")]);
        assert_eq!(told(choose(&r, list(), vec![file(1, &[])])).as_deref(), Some("1"), "the one that was here, not just an earlier one");
        assert_eq!(told(choose(&r, list(), vec![clashed()])), None, "it clashed too");
        assert_eq!(told(choose(&r, list(), vec![clashed(), file(3, &[]), clashed(), file(1, &[])])).as_deref(), Some("1"), "the one before it did not");
        assert_eq!(told(choose(&r, list(), vec![])), None, "what the others' files say is not known");
        let mut r = game(&[]);
        assert!(clashes(&r).is_empty());
        r.items[0].current.as_mut().unwrap().incompatible = vec!["hills".into()];
        let mut versions = list();
        versions[1].incompatible = vec!["hills".into()];
        assert_eq!(told(choose(&r, versions, vec![])).as_deref(), Some("1"), "2 says it clashes as well");
        let mut r = game(&[]);
        r.items[1].current.as_mut().unwrap().incompatible = vec!["land".into()];
        assert_eq!(told(choose(&r, list(), vec![])), None, "the other one says it of every version");
    }

    /// Back from change to change: each file the next one took the place of, as long as they are kept.
    #[test]
    fn the_files_that_stood_here_before() {
        let root = testkit::temp("rollback-stood");
        let p = testkit::fabric_game();
        let mut time = 100;
        let mut change = |old: &str, new: &str, renamed: bool, kept: bool| {
            time += 100;
            let dir = super::super::changes::backup_dir(&root).join(time.to_string());
            fs::create_dir_all(dir.join("mods")).unwrap();
            if kept {
                let version = old.trim_start_matches("land-").split('.').next().unwrap();
                testkit::zip(&dir.join("mods").join(old), &[("fabric.mod.json", &format!(r#"{{"id":"land","version":"{version}"}}"#))]);
            }
            fs::write(dir.join("journal.json"), json!({"time": time, "steps": [{"dir": "mods", "old": "other.jar", "new": "other-2.jar"}, {"dir": "mods", "old": old, "new": new, "renamed": renamed}]}).to_string()).unwrap();
        };
        change("land-1.jar", "land-2.jar.disabled", false, true); // updated while it was off
        change("land-2.jar", "land-2.jar.disabled", true, false); // switched off by a game switch
        change("land-2.jar", "land-3.jar", false, false); // its copy went back into the game…
        change("land-3.jar", "land-2.jar", false, true); // …by «Вернуть»
        change("land-2.jar", "land-3.jar", false, true);
        let batches = super::super::changes::batches(&root);
        assert_eq!(batches.len(), 5);
        let versions = |file: &str| stood(&batches, &p, file).map(|l| l.version).collect::<Vec<_>>();
        assert_eq!(versions("land-3.jar"), ["2", "3", "1"]);
        assert_eq!(versions("land-2.jar"), ["3", "1"], "only what came before it");
        assert!(versions("hills-5.jar").is_empty());
        for n in 4..20 {
            change(&format!("land-{}.jar", n - 1), &format!("land-{n}.jar"), false, true);
        }
        let batches = super::super::changes::batches(&root);
        assert_eq!(stood(&batches, &p, "land-19.jar").count(), BACK);
        let _ = fs::remove_dir_all(root);
    }

    /// A newer version that is out mends a mod made for another game, and says nothing of a clash.
    #[test]
    fn a_clash_looks_back_with_an_update_out_too() {
        let mut it = testkit::fabric_mod("mods/land.jar", "land", "3", &[("minecraft", ">=99")], &[]);
        it.local.sha1 = "3".repeat(40);
        it.current = Some(Remote { project: "land".into(), date: "2026-03-01".into(), sha1: it.local.sha1.clone(), ..Default::default() });
        it.project = Some(super::super::model::Project { client: "required".into(), ..Default::default() });
        let mut r = Report { profile: testkit::fabric_game(), items: vec![it], ..Default::default() };
        let (none, clash) = (HashSet::new(), HashSet::from([0]));
        assert_eq!(wanted(&r, &none), [0]);
        r.items[0].update = Some(Remote::default());
        assert!(wanted(&r, &none).is_empty());
        assert_eq!(wanted(&r, &clash), [0]);
        r.items[0].enabled = false;
        assert!(wanted(&r, &clash).is_empty());
    }

    fn trial(other: Item, target: Local, old: Local, other_rules: Value, new_rules: Value) -> Result<Item, Why> {
        let mut a = testkit::item("mods/lib.jar", old);
        let mut b = other;
        let known = json!({"a":{"dependencies":[]}, "b":{"dependencies":other_rules}, "c":{"dependencies":new_rules}});
        a.local.sha1 = "a".into();
        b.local.sha1 = "b".into();
        a.current = Some(Remote { project:"lib".into(), version_id:"L2".into(), ..Default::default() });
        b.current = Some(Remote { project:"app".into(), version_id:"A1".into(), ..Default::default() });
        let r = Report { profile:testkit::fabric_game(), items:vec![a,b], ..Default::default() };
        let mut local = target;
        local.sha1 = "c".into();
        let remote = Remote { project:"lib".into(), version_id:"L1".into(), file:"lib-1.jar".into(), ..Default::default() };
        compare(Snapshot { report:r, index:0, parts:vec![vec![],vec![]] }, local, vec![], &known, remote)
    }

    #[test]
    fn both_directions_and_missing_nested_providers() {
        let try_pair = |a, b| trial(b, a, testkit::fabric("lib", "2"), json!([]), json!([]));
        let app = || testkit::fabric_mod("app.jar", "app", "1", &[], &[]);
        let lib = || testkit::fabric("lib", "1");
        assert!(try_pair(lib(), app()).is_ok());
        for dependency in ["minecraft", "app", "absent"] {
            let a = testkit::fabric_mod("x", "lib", "1", &[(dependency, ">=99")], &[]).local;
            assert!(try_pair(a, app()).is_err(), "{dependency}");
        }
        for warning in [false, true] {
            let rule = |id, other| {
                let mut it = testkit::fabric_mod("x", id, "1", &[], &[(other,"<2")]);
                if warning { it.local.conflicts = std::mem::take(&mut it.local.breaks); }
                it
            };
            assert!(try_pair(rule("lib", "app").local, app()).is_err());
            assert!(try_pair(lib(), rule("app", "lib")).is_err());
        }
        assert!(try_pair(lib(), testkit::fabric_mod("x","app","1",&[("lib",">=2")], &[])).is_err());
        assert!(try_pair(lib(), testkit::fabric_mod("x","lib","3",&[], &[])).is_err());
        let mut old = testkit::fabric("lib", "2");
        old.provides.push(("nested".into(),"1".into()));
        let b = testkit::fabric_mod("x","app","1",&[("nested","*")], &[]);
        assert!(trial(b,lib(),old,json!([]),json!([])).is_err());
        let preexisting = testkit::fabric_mod("x","app","1",&[("unrelated","*")], &[]);
        assert!(try_pair(lib(),preexisting).is_ok());
        assert!(trial(testkit::fabric_mod("x","indium","1",&[], &[]), testkit::fabric("sodium","0.6.1"),
            testkit::fabric("sodium","0.6.2"),json!([]),json!([])).is_err());
    }

    #[test]
    fn project_rules_and_two_individually_possible_changes() {
        let app = || testkit::fabric_mod("app.jar","app","2",&[],&[]);
        let lib = || testkit::fabric("lib","1");
        let old = || testkit::fabric("lib","2");
        for (left,right) in [
            (json!([{"dependency_type":"required","project_id":"lib","version_id":"L2"}]),json!([])),
            (json!([{"dependency_type":"incompatible","version_id":"L1"}]),json!([])),
            (json!([]),json!([{"dependency_type":"incompatible","project_id":"app"}])),
            (json!([]),json!([{"dependency_type":"required","project_id":"missing"}])),
        ] {
            assert!(trial(app(),lib(),old(),left,right).is_err());
        }
        let first = testkit::fabric_mod("lib.jar","lib","1",&[("app",">=2")],&[]).local;
        assert!(trial(app(),first.clone(),old(),json!([]),json!([])).is_ok());
        let second = testkit::fabric_mod("app.jar","app","1",&[],&[]);
        assert!(trial(second,first,old(),json!([]),json!([])).is_err());
    }
}
