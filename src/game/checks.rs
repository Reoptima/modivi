//! The checks that turn a read game folder into a list of problems, each with the button that fixes it; what an
//! update would break; and which mods are ready for another game version.

use super::model::{Unfit, Cause, Dep, Issue, Item, Kind, Level, Local, Note, Profile, Remote, Report, Site, client_only, is_library, loader_name, loader_title, mark_key, mod_page};
use super::classes::{self, File};
use super::scan::{names_archive, relations};
use crate::apply::Fix;
use crate::game::version::{allows, also, at_least, binds_optional, cmp_ver};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Does the file itself say it works on game version `mc`? None when it does not say.
pub fn fits_game(it: &Item, mc: &str) -> Option<bool> {
    let d = it.local.depends.iter().find(|d| d.id == "minecraft")?;
    allows(d, mc, it.local.maven)
}

fn fmt_format((major, minor): (u32, u32)) -> String {
    if minor == 0 || minor == u32::MAX { major.to_string() } else { format!("{major}.{minor}") }
}

/// Turns a report into problems. Also returns dependency ids that are missing,
/// so the caller can look them up on Modrinth and call again with `found` (id -> project id, title).
pub fn check(r: &Report, found: &HashMap<String, (String, String)>) -> (Vec<Issue>, Vec<String>) {
    let c = Ctx::new(r, found);
    let mut out = Out::default();
    if r.profile.unconfirmed {
        out.add(Level::Warn, t!("scan-choose-game"), None);
    }
    let checks: [fn(&Ctx, &mut Out); 13] = [
        newer_loader,
        stray,
        copies,
        cannot_run,
        dependencies,
        rules,
        known_trouble,
        unused_libraries,
        packs,
        origin,
        worlds,
        overlaps,
        broken_configs,
    ];
    for each in checks {
        each(&c, &mut out);
    }
    let Out { mut list, missing, by_hand, origin } = out;
    list.extend(by_hand);
    list.extend(origin);
    // Worst first; within a level, what has a button before what is only said.
    list.sort_by(|a, b| (a.level, a.fix.is_none(), &a.text).cmp(&(b.level, b.fix.is_none(), &b.text)));
    (list, missing)
}

/// What the checks look at: the report, and what is installed by mod id.
struct Ctx<'a> {
    r: &'a Report,
    found: &'a HashMap<String, (String, String)>,
    items: &'a [Item],
    p: &'a Profile,
    mods: Vec<usize>, // switched on and compatible with the selected loader; none in a game without one
    // What is installed: mod id -> [(version, which file provides it; None = the game/loader itself)].
    have: HashMap<String, Vec<(String, Option<usize>)>>,
    by_id: HashMap<&'a str, Vec<usize>>, // switched-on mods by their own id
    loader: String,                      // the loader's name, as the window says it
    newer: Option<&'a String>,           // a newer loader than the one the game has
    loader_fix: Option<(String, Fix)>,   // its button, where Modivi puts it in itself
}

/// Where the checks put what they find.
#[derive(Default)]
struct Out {
    list: Vec<Issue>,
    missing: Vec<String>, // ids to look up on Modrinth
    by_hand: Vec<Issue>,  // a newer NeoForge or Forge is wanted: these carry its site
    origin: Vec<Issue>,   // mods of unknown origin: these also carry a link
}

impl Out {
    fn add(&mut self, level: Level, text: String, fix: Option<(String, Fix)>) {
        self.list.push(Issue { cause: None, level, text, fix, link: None, site: None, off: false });
    }

    /// A problem Modivi cannot mend itself: its button switches the mod `i` off (the file stays; one switch brings it
    /// back), so every problem has a button and the game starts.
    fn add_or_off(&mut self, c: &Ctx, level: Level, text: String, fix: Option<(String, Fix)>, i: usize) {
        let off = fix.is_none();
        let fix = fix.or_else(|| {
            let it = &c.items[i];
            Some((t!("scan-fix-off", name = it.name()), Fix::Toggle { kind: it.kind, path: it.path.clone(), on: false }))
        });
        self.list.push(Issue { cause: None, level, text, fix, link: None, site: None, off });
    }

    /// Two mods that do not work together: the other one can go. Where an earlier version of either mends it
    /// (`rollback::suggest`), that leads, and «Исправить всё» does not take a mod out for it; nor while Modrinth has not
    /// answered yet, and it is not known whether there is one.
    fn clash(&mut self, c: &Ctx, level: Level, text: String, i: usize, o: usize, cause: Cause) {
        let fix = c.backup(o, t!("scan-fix-remove-name", name = c.items[o].name()));
        let off = c.r.online.is_none() || [i, o].iter().any(|&x| c.items[x].previous.is_some());
        self.list.push(Issue { cause: Some(cause), level, text, fix, link: None, site: None, off });
    }

    fn mark(&mut self, cause: Cause) {
        if let Some(issue) = self.list.last_mut() {
            issue.cause = Some(cause);
        }
    }

    fn missing(&mut self, id: &str) {
        if !self.missing.iter().any(|m| m == id) {
            self.missing.push(id.to_string());
        }
    }
}

impl<'a> Ctx<'a> {
    fn new(r: &'a Report, found: &'a HashMap<String, (String, String)>) -> Self {
        let (p, items) = (&r.profile, &r.items[..]);
        let mixed = r.ambiguous_loader() || p.plain();
        let mods: Vec<usize> = (0..items.len()).filter(|&i| !mixed && items[i].kind == Kind::Mod && items[i].enabled && p.accepts(&items[i])).collect();
        let mut have: HashMap<String, Vec<(String, Option<usize>)>> = HashMap::new();
        let mut builtin = |id: &str, v: &str| have.entry(id.into()).or_default().push((v.into(), None));
        builtin("minecraft", &p.mc);
        if let Some(j) = r.java {
            builtin("java", &j.to_string());
        }
        let loader_ids: &[&str] = match p.loader.as_str() {
            "fabric" => &["fabricloader"],
            "quilt" => &["quilt_loader", "fabricloader"],
            "forge" => &["forge", "javafml", "lowcodefml"],
            "neoforge" if p.reads() == "neoforge 1.20.1" => &["forge", "javafml", "lowcodefml"],
            "neoforge" => &["neoforge", "javafml", "lowcodefml"],
            _ => &[],
        };
        for id in loader_ids {
            builtin(id, &p.loader_ver);
        }
        builtin("mixinextras", ""); // bundled with every modern loader
        for &i in mods.iter().filter(|&&i| !p.skips(&items[i].local)) {
            for (id, v) in &items[i].local.provides {
                have.entry(id.clone()).or_default().push((v.clone(), Some(i)));
            }
        }
        let mut by_id: HashMap<&str, Vec<usize>> = HashMap::new();
        for &i in &mods {
            if !items[i].local.id.is_empty() && !p.skips(&items[i].local) {
                by_id.entry(&items[i].local.id).or_default().push(i);
            }
        }
        // A newer loader: Fabric's and Quilt's are offered as a fix wherever a mod asks for it, and mentioned once;
        // for NeoForge and Forge there is their site, as their installers are run by hand, and for a version made by
        // hand whose file does not have the loader itself. Another launcher puts in the loader of its games itself: it is
        // changed there.
        let newer = r.loader_latest.as_ref().filter(|v| !p.unconfirmed && cmp_ver(v, &p.loader_ver).is_gt());
        let loader = loader_title(&p.loader);
        let loader_fix = newer
            .filter(|_| crate::net::loaders::installs(p))
            .map(|v| (t!("scan-fix-loader", loader = &loader, version = v), Fix::Loader { version: v.clone(), mc: p.mc.clone() }));
        Ctx { r, found, items, p, mods, have, by_id, loader, newer, loader_fix }
    }

    /// The mods `i` can do without, but which the game's loader does not let in beside it in other versions.
    fn bounds(&self, i: usize) -> impl Iterator<Item = &'a Dep> {
        let binds = binds_optional(&self.p.loader, &self.p.loader_ver);
        self.items[i].bounds().filter(move |_| binds)
    }

    fn backup(&self, i: usize, label: String) -> Option<(String, Fix)> {
        Some((label, Fix::Backup(self.items[i].path.clone())))
    }

    /// Whether another mod here does not work without the file `i`.
    fn needed(&self, i: usize) -> bool {
        self.r.requires.iter().any(|list| list.contains(&i))
    }

    /// Of the files that provide `id`, the one the game takes it from, with the version it gives.
    fn gives(&self, id: &str) -> Option<&(String, Option<usize>)> {
        self.have.get(id)?.iter().max_by(|a, b| first(self.p, self.items, id, (&a.0, a.1), (&b.0, b.1)))
    }

    /// An update of the file `o`, unless it is known not to meet the rule `d` of another one either.
    fn update_for(&self, o: usize, d: &Dep, maven: bool) -> Option<(String, Fix)> {
        let meets = self.items[o].next_version(&d.id).and_then(|v| allows(d, v, maven));
        self.update(o).filter(|_| meets != Some(false))
    }

    fn update(&self, i: usize) -> Option<(String, Fix)> {
        let it = &self.items[i];
        it.update.as_ref().map(|u| (t!("scan-fix-update", name = it.name()), Fix::Update { kind: it.kind, old: it.path.clone(), new: u.clone() }))
    }

    /// The site of the game's loader, where its installer is run by hand. A server's for Fabric and Quilt is another.
    fn site(&self) -> Option<String> {
        use crate::net::loaders::{loader_site, meta};
        loader_site(&self.p.loader, &self.p.mc).filter(|_| self.p.official() || self.p.server() && meta(&self.p.loader).is_none())
    }

    /// A mod the game (or the server) would load: not one of those `cannot_run` tells about.
    fn runs(&self, i: usize) -> bool {
        let m = &self.items[i].local;
        !m.loaders.is_empty() && !self.p.skips(m) && !(self.p.server() && client_only(&self.items[i]))
    }

    /// A mod nothing here has: its title if Modrinth told it, else its id. The report's title comes first, so the checks
    /// run again as if something changed say the same words of the same problem.
    fn missing_name<'b>(&'b self, id: &'b str) -> &'b str {
        self.r.missing_titles.get(id).or_else(|| self.found.get(id).map(|(_, title)| title)).map_or(id, |t| t)
    }

    fn install(&self, id: &str) -> Option<(String, Fix)> {
        let (pid, t) = self.found.get(id)?;
        Some((t!("scan-fix-download", name = t), Fix::Install { project: pid.clone(), kind: Kind::Mod, have: self.r.have_for_install(pid), version: self.r.suits.get(id).map(|s| s.version_id.clone()) }))
    }
}

/// Which of two that provide `id` the game takes it from (a version, and the file; None: the game or the loader): the
/// newer. Forge and NeoForge take a mod that is here as a file of its own from there.
fn first(p: &Profile, items: &[Item], id: &str, a: (&str, Option<usize>), b: (&str, Option<usize>)) -> std::cmp::Ordering {
    let own = |o: Option<usize>| o.is_some_and(|o| items[o].local.id == id);
    let forge = matches!(p.loader.as_str(), "forge" | "neoforge");
    let sure = |(v, o): (&str, Option<usize>)| (o.is_none() && !v.is_empty(), forge && own(o));
    sure(a).cmp(&sure(b)).then_with(|| cmp_ver(a.0, b.0)).then_with(|| own(a.1).cmp(&own(b.1)))
}

/// The file here that the game takes the mod `id` from.
pub(super) fn giver(r: &Report, id: &str) -> Option<usize> {
    let gives = |(i, it): (usize, &'_ Item)| it.local.provides.iter().find(|(x, _)| x == id).map(|(_, v)| (v.clone(), i));
    let all = r.items.iter().enumerate().filter(|(_, it)| it.enabled && it.kind == Kind::Mod && r.profile.accepts(it)).filter_map(gives);
    all.max_by(|a, b| first(&r.profile, &r.items, id, (&a.0, Some(a.1)), (&b.0, Some(b.1)))).map(|(_, i)| i)
}

/// The usual conflict cards name two files. A library can also reject a built-in
/// version (the game or its loader), or try to supply a built-in id itself.
pub(super) fn rejects_builtin(r: &Report, changed: &HashSet<usize>) -> bool {
    let found = HashMap::new();
    let c = Ctx::new(r, &found);
    changed.iter().any(|&i| {
        let m = &r.items[i].local;
        let builtin = |id: &str| c.have.get(id)?.iter().find(|(_, owner)| owner.is_none());
        m.provides.iter().any(|(id, _)| builtin(id).is_some())
            || r.items[i].breaks().chain(r.items[i].conflicts()).any(|d| builtin(&d.id).is_some_and(|(v, _)| allows(d, v, m.maven) != Some(false)))
    })
}

/// Normal scans can leave an unknown range undecided. A rollback needs a definite
/// answer for the replacement and every rule that can be affected by it.
pub(super) fn certain_ranges(r: &Report, changed: &HashSet<usize>) -> Result<(), String> {
    let found = HashMap::new();
    let c = Ctx::new(r, &found);
    for &i in c.mods.iter().filter(|&&i| c.runs(i)) {
        let (it, m) = (&c.items[i], &c.items[i].local);
        for d in it.needs().chain(it.breaks()).chain(it.conflicts()).chain(c.bounds(i)) {
            if d.id == "java" && changed.contains(&i) && r.java.is_none() {
                return Err(t!("versions-unchecked"));
            }
            let Some(list) = c.have.get(&d.id) else { continue };
            if !changed.contains(&i) && !list.iter().any(|(_, j)| j.is_some_and(|k| changed.contains(&k))) { continue; }
            if d.any.iter().any(|v| v == "*") { continue; }
            if list.iter().any(|(v, _)| allows(d, v, m.maven).is_none()) {
                return Err(t!("versions-unchecked"));
            }
        }
    }
    Ok(())
}

/// A newer loader is out: said once, with its button or its site.
fn newer_loader(c: &Ctx, out: &mut Out) {
    let (Some(v), p) = (c.newer, c.p) else { return };
    let text = if c.loader_fix.is_none() && crate::net::loaders::made_by_hand(p) {
        t!("scan-loader-new-own", loader = &c.loader, version = v, have = &p.loader_ver)
    } else if p.official() {
        t!("scan-loader-new", loader = &c.loader, version = v, have = &p.loader_ver)
    } else if p.server() {
        t!("scan-loader-new-server", loader = &c.loader, version = v, have = &p.loader_ver)
    } else {
        t!("scan-loader-new-other", loader = &c.loader, version = v, have = &p.loader_ver, launcher = crate::launcher::others::title(&p.launcher))
    };
    let link = c.site().filter(|_| c.loader_fix.is_none());
    let site = link.as_ref().map(|_| Site { loader: c.loader.clone(), server: p.server() });
    out.list.push(Issue { cause: Some(Cause::Note(Note::Loader, 0)), level: Level::Info, text, fix: c.loader_fix.clone(), link, site, off: false });
}

/// A stray file nobody takes for a mod or a pack: what the system leaves in folders, and texts. Not one that hides
/// something («sodium.jar.txt»), nor a link to a page or an archive: there the player may think it is in. Those with a
/// dot first are not even told of (`scan::theirs`).
fn harmless(name: &str) -> bool {
    let low = name.to_lowercase();
    let low = low.strip_suffix(".disabled").unwrap_or(&low);
    ["desktop.ini", "thumbs.db"].contains(&low) || [".txt", ".md"].iter().find_map(|end| low.strip_suffix(end)).is_some_and(|stem| !names_archive(stem))
}

/// Files that are not what their folder is for.
fn stray(c: &Ctx, out: &mut Out) {
    // Forge up to 1.12 loads mods from .zip files too, and from the folder of its game version ("mods/1.12.2").
    let old = c.p.old_forge();
    let theirs = |path: &Path| old && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    for (k, (kind, path)) in c.r.stray.iter().enumerate().filter(|(_, (kind, path))| *kind != Kind::Mod || !c.p.plain() && !theirs(path)) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let quiet = harmless(&name);
        out.add(if quiet { Level::Info } else { Level::Warn }, t!("scan-stray", folder = folder_name(*kind), file = &name), Some((t!("scan-fix-remove"), Fix::Backup(path.clone()))));
        if quiet {
            out.mark(Cause::Note(Note::Stray, k));
        }
    }
    // Mods in a folder inside `mods` (put away by hand, or unpacked so): Fabric, NeoForge and Forge do not look there.
    // Quilt is left alone: it may read such folders.
    if c.p.loader != "quilt" && !c.p.plain() {
        for (k, (path, n)) in c.r.nested.iter().enumerate().filter(|(_, (path, _))| !(old && path.ends_with(&c.p.mc))) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            out.add(Level::Info, t!("scan-nested", folder = &name, mods = folder_name(Kind::Mod), n = *n), Some((t!("scan-fix-remove"), Fix::Backup(path.clone()))));
            out.mark(Cause::Note(Note::Folder, k));
        }
    }
}

/// Two files of one mod: the older one goes.
fn copies(c: &Ctx, out: &mut Out) {
    for list in c.by_id.values().filter(|l| l.len() > 1) {
        let mut list = list.clone();
        list.sort_by(|&a, &b| cmp_ver(&c.items[b].local.version, &c.items[a].local.version));
        for &old in &list[1..] {
            out.add(Level::Error, t!("scan-twice", name = c.items[old].name()), c.backup(old, t!("scan-fix-remove-old")));
            out.mark(Cause::Pair("duplicate", old, list[0], c.items[old].local.id.clone()));
        }
    }
}

/// Files the game would not load: not a mod, for another loader, or only for servers. On a server: mods only for
/// the game, which may keep it from starting.
fn cannot_run(c: &Ctx, out: &mut Out) {
    if c.p.plain() {
        return; // none of them is loaded, and none is in the way
    }
    for (i, it) in c.items.iter().enumerate().filter(|(_, it)| it.kind == Kind::Mod && (it.enabled || it.local.busy)) {
        let (m, name) = (&it.local, it.name());
        if m.busy {
            out.add(Level::Warn, t!("scan-unread", file = &c.items[i].file), None);
            out.mark(Cause::File(i));
        } else if c.p.untold(m) {
            continue; // nobody can say what it is without starting the game
        } else if m.loaders.is_empty() {
            let file = &c.items[i].file;
            let text = if m.problem.is_empty() { t!("scan-not-a-mod", file = file) } else { t!("scan-not-a-mod-why", file = file, why = &m.problem) };
            out.add(Level::Warn, text, c.backup(i, t!("scan-fix-remove")));
        } else if c.p.unconfirmed {
            continue;
        } else if !c.p.accepts(it) {
            let wants = m.loaders.iter().map(|l| loader_name(l)).collect::<Vec<_>>().join(" / ");
            out.add(Level::Error, t!("scan-wrong-loader", name = name, wants = wants, have = loader_name(&c.p.loader)), c.backup(i, t!("scan-fix-remove")));
            out.mark(Cause::Unfit(Unfit::Loader, i));
        } else if c.p.server() && c.p.skips(m) {
            out.add(Level::Info, t!("scan-client-skipped", name = name), c.backup(i, t!("scan-fix-remove")));
            out.mark(Cause::Note(Note::Server, i));
        } else if c.p.server() && client_only(&c.items[i]) {
            out.add(Level::Warn, t!("scan-client-only", name = name), c.backup(i, t!("scan-fix-remove")));
            out.mark(Cause::Unfit(Unfit::Client, i));
        } else if !c.p.server() && m.env == "server" {
            out.add(Level::Info, t!("scan-server-only", name = name), None);
            out.mark(Cause::Note(Note::Server, i));
        }
    }
}

pub(super) fn missing_dependencies(r: &Report) -> HashSet<String> {
    let found = HashMap::new();
    let c = Ctx::new(r, &found);
    c.mods.iter().copied().filter(|&i| c.runs(i)).flat_map(|i| c.items[i].needs())
        .filter(|d| !c.have.contains_key(&d.id) && d.id != "java").map(|d| d.id.clone()).collect()
}

/// The ids of the mods that are lacking, with what is asked of each.
pub(super) fn lacked(r: &Report) -> std::collections::BTreeMap<String, Vec<(Dep, bool)>> {
    let found = HashMap::new();
    let c = Ctx::new(r, &found);
    let mut out = std::collections::BTreeMap::<String, Vec<(Dep, bool)>>::new();
    for m in c.mods.iter().filter(|&&i| c.runs(i)).map(|&i| &c.items[i]) {
        for d in m.needs().filter(|d| d.id != "java" && !c.have.contains_key(&d.id)) {
            out.entry(d.id.clone()).or_default().push((d.clone(), m.local.maven));
        }
    }
    out
}

/// What each mod needs: the game, Java, the loader and other mods, in the versions it allows. And the versions it allows
/// of those it can do without, where the loader minds (`Ctx::bounds`).
fn dependencies(c: &Ctx, out: &mut Out) {
    let p = c.p;
    let incomplete = c.r.busy_mod().is_some();
    let unread_off = c.items.iter().any(|it| it.kind == Kind::Mod && !it.enabled && it.local.busy);
    let choices = c.r.disabled.as_ref().map(|inputs| inputs.choices(c.r, &missing_dependencies(c.r))).unwrap_or_default();
    let mut peers: Vec<_> = choices.values().flatten().map(|&i| c.items[i].path.clone()).collect();
    peers.sort();
    peers.dedup();
    let mut offered = HashSet::new();
    let mut undecided = HashSet::new();
    for i in c.mods.iter().copied().filter(|&i| c.runs(i)) {
        let (m, name) = (&c.items[i].local, c.items[i].name());
        let list: Vec<(&Dep, bool)> = c.items[i].needs().map(|d| (d, false)).chain(c.bounds(i).map(|d| (d, true))).collect();
        let unmet = |&(d, may): &(&Dep, bool)| match c.have.get(&d.id) {
            Some(list) => !list.iter().any(|(v, _)| allows(d, v, m.maven).unwrap_or(true))
                && !(m.maven && also(&p.loader, &p.mc, &d.id).is_some_and(|v| allows(d, v, true).unwrap_or(true))),
            None => !may, // not needed
        };
        // What is wrong with one mod is said once. The last rule asks for the most: a mod packed inside is there only with
        // what goes beyond the file's own (`amend::packed`).
        let first = |k: usize| (0..list.len()).filter(|&x| list[x].0.id == list[k].0.id && unmet(&list[x])).min_by_key(|&x| (list[x].1, std::cmp::Reverse(x)));
        for (d, may) in (0..list.len()).filter(|&k| unmet(&list[k]) && first(k) == Some(k)).map(|k| list[k]) {
            if d.id == "java" && c.r.java.is_none() {
                continue; // the game's Java is not known (its jar is not there): nothing to say about it
            }
            if !c.have.contains_key(&d.id) {
                if incomplete || unread_off {
                    continue; // an unread jar may provide this id
                }
                if let Some(choice) = choices.get(&d.id) {
                    if let Some(&j) = choice.as_ref() {
                        if offered.insert(j) && let Some(inputs) = &c.r.disabled {
                            let it = &c.items[j];
                            let fix = inputs.fix(&it.path, peers.clone());
                            out.add(Level::Error, t!("scan-library-off", name = it.name()), Some((t!("scan-fix-enable", name = it.name()), fix)));
                            out.mark(Cause::Missing(i, d.id.clone()));
                        }
                    } else if undecided.insert(&d.id) {
                        out.add(Level::Error, t!("scan-library-choice", mod = c.missing_name(&d.id)), None);
                        out.mark(Cause::Missing(i, d.id.clone()));
                    }
                    continue;
                }
                let fix = c.install(&d.id);
                let search = if c.r.not_out.contains(&d.id) { "unfit" } else if fix.is_none() && c.r.online.is_some() { "failed" } else { "none" };
                out.missing(&d.id);
                // The version that suits the others is not for this one: with them it will not run.
                let refuses = |s: &super::model::Suit| c.items[i].needs().find(|x| x.id == d.id && s.takes(x, m.maven) == Some(false));
                if let Some((s, d)) = c.r.suits.get(&d.id).filter(|_| fix.is_some()).and_then(|s| Some((s, refuses(s)?))) {
                    let (_, versions) = rule(d);
                    out.add_or_off(c, Level::Error, t!("scan-dep-apart", name = name, mod = c.missing_name(&d.id), rule = versions, other = &s.version), None, i);
                    out.mark(Cause::Version(i, d.id.clone()));
                    continue;
                }
                let (count, versions) = rule(d);
                out.add_or_off(c, Level::Error, t!("scan-dep-missing", name = name, mod = c.missing_name(&d.id), count = count, rule = versions, search = search), fix, i);
                out.mark(Cause::Missing(i, d.id.clone()));
                continue;
            }
            let Some((v, prov)) = c.gives(&d.id) else { continue };
            if incomplete && prov.is_some() {
                continue;
            }
            let (_, versions) = rule(d); // never empty here: a rule that allows any version is met
            let fix = match prov {
                // Either may be the one that is behind.
                Some(o) if may => c.update_for(*o, d, m.maven).or_else(|| c.update(i)),
                Some(o) => c.update_for(*o, d, m.maven),
                None if d.id == "minecraft" => c.update(i),
                None if d.id == "fabricloader" || d.id == "quilt_loader" => c.loader_fix.clone(),
                None => None,
            };
            let text = if d.id == "minecraft" {
                t!("scan-wrong-game", name = name, rule = versions, have = v)
            } else if let Some(o) = prov.filter(|_| may) {
                t!("scan-dep-optional", name = name, dep = c.items[o].name(), rule = versions, have = v)
            } else {
                let dep = prov.map_or_else(|| builtin_name(&d.id).to_string(), |o| c.items[o].name().to_string());
                // The loader's installer: not for another launcher's game, which puts in the loader itself, nor where
                // the problem's own button puts it in; nor Forge's for the first NeoForge, which only answers for it.
                let installer = if prov.is_none() && d.id != "java" && p.official() && fix.is_none() && !(d.id == "forge" && p.loader == "neoforge") { "yes" } else { "no" };
                t!("scan-dep-version", name = name, dep = dep, rule = versions, have = v, installer = installer)
            };
            match c.site().filter(|_| fix.is_none() && prov.is_none() && d.id == p.loader) {
                Some(url) => out.by_hand.push(Issue { cause: Some(Cause::Version(i, d.id.clone())), level: Level::Error, text, fix: None, link: Some(url), site: Some(Site { loader: c.loader.clone(), server: p.server() }), off: false }),
                None => {
                    // Of the two, the one others can do without.
                    let off = prov.filter(|&o| may && c.needed(i) && !c.needed(o)).unwrap_or(i);
                    out.add_or_off(c, Level::Error, text, fix, off);
                    out.mark(Cause::Version(i, d.id.clone()));
                }
            }
        }
    }
}

/// Mods that say they break or clash with another one that is here, in their files or on Modrinth. With `breaks` the
/// loader does not start the game; of `conflicts` it only warns, so that is a note.
fn rules(c: &Ctx, out: &mut Out) {
    for i in c.mods.iter().copied().filter(|&i| c.runs(i)) {
        let (it, m, name) = (&c.items[i], &c.items[i].local, c.items[i].name());
        let mut told = HashSet::new();
        for (rules, breaks) in [(it.breaks().collect::<Vec<_>>(), true), (it.conflicts().collect(), false)] {
            for d in rules {
                let hit = c.gives(&d.id).and_then(|(v, prov)| prov.filter(|&o| o != i && allows(d, v, m.maven).unwrap_or(false)));
                if let Some(o) = hit.filter(|&o| told.insert((o, breaks, &d.id))) {
                    let other = c.items[o].name();
                    if breaks {
                        out.clash(c, Level::Error, t!("scan-breaks", name = name, other = other), i, o, Cause::Pair("breaks", i, o, d.id.clone()));
                    } else {
                        // Either can go: the one an earlier version of which may get on with the other.
                        let goes = [i, o].into_iter().find(|&x| c.items[x].previous.is_some()).unwrap_or(o);
                        out.add(Level::Info, t!("scan-conflicts", name = name, other = other), c.backup(goes, t!("scan-fix-remove-name", name = c.items[goes].name())));
                        out.mark(Cause::Pair("conflicts", i, o, d.id.clone()));
                    }
                }
            }
        }
        if let Some(cur) = &c.items[i].current {
            for pid in &cur.incompatible {
                if let Some(&o) = c.mods.iter().find(|&&o| !c.p.skips(&c.items[o].local) && c.items[o].current.as_ref().is_some_and(|x| &x.project == pid)) {
                    out.clash(c, Level::Error, t!("scan-incompatible", name = name, other = c.items[o].name()), i, o, Cause::Pair("modrinth", i, o, pid.clone()));
                }
            }
        }
    }
}

/// Incompatibilities the mods do not declare themselves (a list inside Modivi), and abandoned mods.
fn known_trouble(c: &Ctx, out: &mut Out) {
    let loaded: Vec<usize> = c.mods.iter().copied().filter(|&i| !c.p.skips(&c.items[i].local)).collect();
    out.list.extend(crate::game::care::check(c.r, &loaded));
}

/// Libraries no mod here needs: those that call themselves one in their own file, or that the player marked so.
/// Modrinth's tag alone is on many mods that do something of their own. A jar that gives no mod id is not one of them:
/// nobody could name it (the language some mods are written in, a part of the loader).
fn unused_libraries(c: &Ctx, out: &mut Out) {
    if c.r.busy_mod().is_some() {
        return;
    }
    for &i in &c.mods {
        let copies = c.by_id.get(c.items[i].local.id.as_str()).map_or(1, |l| l.len()); // a spare copy is told about by `copies`
        let named = !c.items[i].local.id.is_empty() || !c.items[i].local.provides.is_empty();
        let own = c.items[i].local.library || c.r.marks.get(&mark_key(&c.items[i])) == Some(&true);
        if is_library(&c.items[i]) && own && named && copies == 1 && c.r.needed_by.get(i).is_some_and(|v| v.is_empty()) {
            out.add(Level::Info, t!("scan-unused-library", name = c.items[i].name()), c.backup(i, t!("scan-fix-remove")));
            out.mark(Cause::Note(Note::Unused, i));
        }
    }
}

/// Resource packs, shaders and datapacks: unreadable, made for another game version, or chosen but gone (a note).
fn packs(c: &Ctx, out: &mut Out) {
    let r = c.r;
    for (i, it) in r.items.iter().enumerate().filter(|(_, it)| it.kind != Kind::Mod) {
        if it.local.busy {
            out.add(Level::Warn, t!("scan-unread", file = &it.file), None);
            out.mark(Cause::File(i));
        } else if !it.local.problem.is_empty() {
            let folder = if it.kind == Kind::Datapack { t!("scan-folder-world", world = &it.world) } else { folder_name(it.kind) };
            out.add(Level::Warn, t!("scan-bad-file", folder = folder, file = &it.file, problem = &it.local.problem), c.backup(i, t!("scan-fix-remove")));
            continue;
        }
        let (data, formats) = (it.kind == Kind::Datapack, &it.local.formats);
        let Some(g) = (if data { r.data_format } else { r.pack_format }) else { continue };
        // A game before 1.21.9 does not list a pack that has the newer fields alone; there is no way to keep it on.
        let read = if data { None } else { formats.read_by(g) };
        let Some((from, to)) = read.or(formats.range()) else { continue };
        let inside = from <= g && g <= to;
        // A resource pack that is on is the game's to judge, unless the player agreed to it in the game's own window; of
        // one that is off, its author's word is enough: an older game may not read all of it (`Formats::read_by`).
        let by_author = || formats.range().is_some_and(|(from, to)| from <= g && g <= to);
        let fine = if data { inside } else { formats.fit(g) || if it.enabled { r.agreed.contains(&it.file) } else { by_author() } };
        if fine {
            continue;
        }
        let (lo, hi, want) = (fmt_format(from), fmt_format(to), fmt_format(g));
        let (text, keep) = if data {
            (t!("scan-datapack-format", name = it.name(), world = &it.world, lo = lo, hi = hi, want = want), None)
        } else {
            let told = if inside { "no" } else { "yes" }; // its versions are written wrongly: no use to say them
            let on = it.enabled && read.is_some();
            let state = if on { "on" } else { "off" };
            // The game switches it off when it starts; not once the player has agreed to it (`changes::agree`).
            let keep = on.then(|| (t!("scan-fix-keep-on"), Fix::Toggle { kind: it.kind, path: it.path.clone(), on: true }));
            (t!("scan-pack-format", name = it.name(), state = state, told = told, lo = lo, hi = hi, want = want), keep)
        };
        out.add(if it.enabled { Level::Warn } else { Level::Info }, text, c.update(i).or(keep));
        if !it.enabled {
            out.mark(Cause::Note(Note::Format, i));
        } else if !data {
            out.mark(Cause::Unfit(Unfit::Pack, i));
        }
    }
    // The game takes these off its list itself when it starts.
    for (k, n) in r.missing_packs.iter().enumerate() {
        out.add(Level::Info, t!("scan-pack-missing", name = n), None);
        out.mark(Cause::Note(Note::Gone, k));
    }
}

/// Where mods come from (only known after a successful look at Modrinth). A mod is a program: one Modrinth
/// knew before and has since taken down is worth a look; one it never knew is only a note, since
/// CurseForge, GitHub and the authors' sites are fine places too.
fn origin(c: &Ctx, out: &mut Out) {
    let (r, items) = (c.r, c.items);
    if r.profile.unconfirmed || r.told() != Some("") {
        return;
    }
    for g in &r.gone {
        let Some(i) = items.iter().position(|it| it.path == g.path && !(r.profile.plain() && it.kind == Kind::Mod)) else { continue };
        let name = items[i].name();
        let text = if g.project_gone { t!("scan-project-gone", name = name) } else { t!("scan-version-gone", name = name) };
        let fix = match &g.other {
            Some(v) => (t!("scan-fix-replace", version = &v.version), Fix::Update { kind: items[i].kind, old: g.path.clone(), new: v.clone() }),
            None => (t!("scan-fix-remove"), Fix::Backup(g.path.clone())),
        };
        out.add(Level::Warn, text, Some(fix));
    }
    for &i in &c.mods {
        let it = &items[i];
        if it.current.is_none() && r.asked(it) && !it.local.sha1.is_empty() && !it.local.loaders.is_empty() && !r.gone.iter().any(|g| g.path == it.path) {
            let text = t!("scan-unknown-origin", name = it.name());
            out.origin.push(Issue { cause: Some(Cause::Note(Note::Unknown, i)), level: Level::Info, text, fix: c.backup(i, t!("scan-fix-remove")), link: mod_page(&it.local), site: None, off: false });
        }
    }
}

/// Worlds with things of mods the game would not load now: going in there loses them for good.
fn worlds(c: &Ctx, out: &mut Out) {
    for (ns, off, worlds) in crate::world::mods::lacking(c.r) {
        let name = off.map(|i| c.items[i].name().to_string()).or_else(|| c.found.get(&ns).map(|(_, t)| t.clone())).unwrap_or_else(|| ns.clone());
        let fix = match off {
            Some(i) => Some((t!("scan-fix-enable", name = &name), Fix::Toggle { kind: Kind::Mod, path: c.items[i].path.clone(), on: true })),
            None => c.install(&ns),
        };
        if off.is_none() {
            out.missing(&ns);
        }
        let state = if off.is_some() { "off" } else { "missing" };
        out.add(Level::Warn, t!("scan-world-lacking", place = crate::world::mods::place(&worlds), name = name, state = state), fix);
    }
}

/// Resource packs that cover each other's pictures.
fn overlaps(c: &Ctx, out: &mut Out) {
    for &(hi, lo, n) in &c.r.overlaps {
        out.add(Level::Info, t!("scan-overlap", pack = c.items[hi].name(), n = n, other = c.items[lo].name()), None);
        out.mark(Cause::Note(Note::Over(n, lo), hi));
    }
}

/// A broken settings file: the mod reading it often stops the game. Put back as it was, or let the mod
/// write it anew (the broken one goes to the backup).
fn broken_configs(c: &Ctx, out: &mut Out) {
    if c.p.plain() {
        return; // only mods read them
    }
    for cf in &c.r.configs {
        let Some(b) = &cf.broken else { continue };
        let text = match cf.owner {
            Some(i) => t!("scan-config-broken", name = c.items[i].name(), file = &cf.rel, line = b.line),
            None => t!("scan-config-broken-file", file = &cf.rel, line = b.line),
        };
        // Said in «Что менял Modivi» by its mod (else its file); why: this very problem (`said_of`).
        let name = cf.owner.map_or_else(|| cf.rel.clone(), |i| c.items[i].name().to_string());
        let said = vec![crate::game::changes::Said { name, ..Default::default() }];
        let fix = match &cf.good {
            Some(good) => (t!("scan-fix-config-back"), Fix::Write { path: cf.path.clone(), text: good.clone(), before: cf.before, mode: crate::apply::WriteMode::Replace, said }),
            None => (t!("scan-fix-config-reset"), Fix::Write { path: cf.path.clone(), text: String::new(), before: cf.before, mode: crate::apply::WriteMode::Reset, said }),
        };
        out.add(Level::Error, text, Some(fix));
    }
}

/// Problems that updating would bring: the checks run again as if the new versions were in place (`new`: the
/// file, and what its new version says about itself). Only problems there are not now; notes are left out.
#[cfg(test)]
pub fn after_update(r: &Report, new: &[(std::path::PathBuf, Local)]) -> Vec<Issue> {
    let new: Vec<Put> = new.iter().filter_map(|(path, l)| Some(Put { at: r.items.iter().position(|it| &it.path == path)?, local: l, remote: None, fresh: false })).collect();
    Trial::new(r, HashMap::new()).brings(&new, &[])
}

/// A new version put in place of the file `at` for a try: what it says of itself, and Modrinth of it if told.
pub(crate) struct Put<'a> {
    pub at: usize,
    pub local: &'a Local,
    pub remote: Option<&'a Remote>,
    pub fresh: bool, // it was not here at all: the report only has room for it
}

/// The game tried on with other versions of its mods, over and over: which updates go in together is found by many tries
/// (`game::together`), so the report is copied once, not for each.
pub(crate) struct Trial<'a> {
    was: &'a Report,
    now: Report,
    changed: Vec<usize>, // what the last try changed: put back before the next
    causes: HashSet<Cause>,
    found: HashMap<String, (String, String)>, // mods that are lacking, on Modrinth: as `check` takes them
}

impl<'a> Trial<'a> {
    pub fn new(was: &'a Report, found: HashMap<String, (String, String)>) -> Self {
        let mut now = was.clone();
        now.disabled = None;
        now.online = None; // no "could not find it on Modrinth": nobody asked
        // An index means the same mod in both: a problem there is already may be told in other words for the new version.
        let causes = was.issues.iter().filter_map(|i| i.cause.clone()).filter(|c| !matches!(c, Cause::Note(..))).collect();
        Trial { was, now, changed: Vec::new(), causes, found }
    }

    /// The problems there would be with `new` in place and the mods `off` switched off, but for those there are now.
    pub fn brings(&mut self, new: &[Put], off: &[usize]) -> Vec<Issue> {
        let bridged = (0..self.now.items.len()).filter(|&i| self.now.items[i].bridged);
        let back: Vec<usize> = self.changed.drain(..).chain(bridged).collect();
        for i in back {
            self.now.items[i] = self.was.items[i].clone();
        }
        for p in new {
            let it = &mut self.now.items[p.at];
            it.enabled |= p.fresh;
            // What the new file says it gives is what it gives. Only where a part of it was not read may that part be
            // the one the old file had: it counts as still there, at an unknown version, and the window says that the
            // mod was not looked at whole (`together::Up::doubt`).
            let mut l = p.local.clone();
            for (id, _) in it.local.provides.iter().filter(|_| !l.unread.is_empty()).cloned().collect::<Vec<_>>() {
                if !l.provides.iter().any(|(p, _)| *p == id) {
                    l.provides.push((id, String::new()));
                }
            }
            it.local = l;
            it.update = None;
            if let Some(r) = p.remote {
                it.current = Some(r.clone()); // whom Modrinth says it does not get on with
            }
            self.changed.push(p.at);
        }
        for &i in off {
            self.now.items[i].enabled = false;
            self.changed.push(i);
        }
        super::amend::apply(&mut self.now);
        relations(&mut self.now);
        let list = check(&self.now, &self.found).0;
        let old: Vec<usize> = new.iter().filter(|p| !p.fresh).map(|p| p.at).collect();
        let gone = gone(self.was, &self.now, &self.changed, &old);
        brought(self.was, &self.now.items, list).into_iter().filter(|i| i.cause.as_ref().is_none_or(|c| !self.causes.contains(c))).chain(gone).collect()
    }
}

impl Trial<'_> {
    /// `early` of the last try, in which the files `at` are new.
    pub(super) fn early<'n>(&self, at: &[usize], newer: impl Fn(usize) -> (Vec<File<'n>>, bool)) -> (Vec<Issue>, Vec<usize>) {
        early(self.was, &self.now, &self.changed, at, newer)
    }
}

/// The file of the mod `k`, of which the ones `changed` are not as they were: without its place (`Local::at`) such a one is
/// only looked at from afar.
fn file<'a>(now: &'a Report, changed: &[usize], k: usize) -> File<'a> {
    File::of(&now.items[k], changed.contains(&k) && now.items[k].local.at.is_none())
}

/// The mod `m` calls what `x` has not.
fn calls_lacking(by: &'static str, now: &Report, m: usize, x: usize) -> Issue {
    let version = |it: &Item| if it.local.version.is_empty() { it.current.as_ref().map(|c| c.version.clone()).unwrap_or_default() } else { it.local.version.clone() };
    let (user, of, hard) = (&now.items[m], &now.items[x], now.requires[m].contains(&x));
    let text = t!("scan-gone", sure = i64::from(hard), name = user.name(), version = version(user), other = of.name(), new = version(of));
    Issue { cause: Some(Cause::Pair(by, m, x, String::new())), level: if hard { Level::Error } else { Level::Info }, text, fix: None, link: None, site: None, off: false }
}

/// The other way round: the new files (`at`) whose code calls what another mod has only in a newer version than the one
/// beside them. That is known by such a version alone (`newer`: those that are known of a mod, and whether there is one
/// that was not read), never by the class itself: it may be of a mod that is not here at all, which this one can do
/// without. Second: the mods whose newer version is to be read to know.
pub(super) fn early<'n>(was: &Report, now: &Report, changed: &[usize], at: &[usize], newer: impl Fn(usize) -> (Vec<File<'n>>, bool)) -> (Vec<Issue>, Vec<usize>) {
    let file = |k: usize| file(now, changed, k);
    let mut pairs = Vec::new();
    for x in (0..now.items.len()).filter(|&x| now.items[x].enabled && now.items[x].kind == Kind::Mod) {
        let (mut known, unread) = newer(x);
        known.retain(|f| f.sum.is_empty() || f.sum != file(x).sum);
        if !known.is_empty() || unread {
            pairs.extend(now.needed_by[x].iter().copied().filter(|m| *m != x && at.contains(m) && now.items[*m].enabled).map(|m| (m, x, known.clone(), unread)));
        }
    }
    classes::learn(&pairs.iter().map(|(m, ..)| file(*m)).collect::<Vec<_>>());
    let (mut out, mut read) = (Vec::new(), Vec::new());
    for (m, x, known, unread) in pairs {
        let old = was.items[m].enabled.then(|| File::of(&was.items[m], false));
        // Any other mod may have it as well.
        let lacks = |newer: Option<File>| {
            let list = classes::early(file(m), old, file(x), newer);
            !list.is_empty() && classes::nowhere(&list, &(0..now.items.len()).filter(|k| ![x, m].contains(k) && now.items[*k].kind == Kind::Mod && now.items[*k].enabled).map(|k| {
                let (f, used) = (file(k), now.needed_by[k].contains(&m));
                // Nobody asked what is in the new version of one that is not used: what was in the old one.
                (if !used && f.far && f.list().is_none() && was.items[k].enabled { File::of(&was.items[k], false) } else { f }, used)
            }).collect::<Vec<_>>())
        };
        if known.into_iter().any(|f| lacks(Some(f))) {
            out.push(calls_lacking("early", now, m, x));
        } else if unread && !read.contains(&x) && lacks(None) {
            read.push(x);
        }
    }
    (out, read)
}

/// The mods whose code calls what another has no more in the version put in its place (`at`: such files; `changed`: all
/// that are not as they were). The game stops where it is called, whatever the two write of themselves. Of a mod that can
/// do without the other it is only a warning: nobody knows how well.
pub(super) fn gone(was: &Report, now: &Report, changed: &[usize], at: &[usize]) -> Vec<Issue> {
    let file = |k: usize| file(now, changed, k);
    let mut out = Vec::new();
    for &x in at.iter().filter(|x| now.items[**x].enabled) {
        let users: Vec<usize> = now.needed_by[x].iter().copied().filter(|m| *m != x).collect();
        let files: Vec<File> = users.iter().map(|&m| file(m)).collect();
        for (&m, names) in users.iter().zip(classes::missed(File::of(&was.items[x], false), file(x), &files)) {
            if names.is_empty() {
                continue;
            }
            // Another mod may have it as well: a library that was packed in both.
            let mut names = names.to_vec();
            for k in (0..now.items.len()).filter(|k| ![x, m].contains(k) && now.items[*k].kind == Kind::Mod && now.items[*k].enabled) {
                let own = &now.items[k].local.packages;
                names.retain(|n| !(own.contains(&classes::package(n)) && file(k).may_have(n)));
            }
            if !names.is_empty() {
                out.push(calls_lacking("gone", now, m, x));
            }
        }
    }
    out
}

/// The game as it will be once it is moved to version `mc` with loader `loader`: the mods `ups` in their new versions, the
/// files `off` switched off, the rest as they are. With no problems worked out: all it has then is to be looked at.
pub(crate) fn moved(r: &Report, mc: &str, loader: &str, ups: &[(PathBuf, Remote, Local)], off: &[PathBuf]) -> Report {
    let mut then = r.clone();
    (then.profile.mc, then.profile.loader_ver) = (mc.into(), loader.into());
    (then.java, then.disabled, then.online) = (None, None, None);
    then.issues.clear();
    then.suits.clear();
    then.not_out.clear();
    then.crashes.clear();
    then.configs.clear();
    for it in &mut then.items {
        it.enabled &= !off.contains(&it.path);
        if let Some((_, new, local)) = ups.iter().find(|(p, ..)| *p == it.path) {
            (it.local, it.current, it.update) = (local.clone(), Some(new.clone()), None);
        }
    }
    super::amend::apply(&mut then);
    relations(&mut then);
    then
}

/// Of the problems a game tried on would have (`list`, about `items`), the ones `r` does not have now; notes are left
/// out, but for two mods that may not get on (`Issue::warns`).
pub(crate) fn brought(r: &Report, items: &[Item], list: Vec<Issue>) -> Vec<Issue> {
    let mut seen: HashSet<String> = r.issues.iter().map(|i| same_as(&r.items, i)).collect();
    // A rule can match more than once (a mod and the parts packed inside it): say each problem once.
    list.into_iter().filter(|i| i.warns() && seen.insert(same_as(items, i))).collect()
}

/// A problem by what it is about, in no language: known again in another look at the game, after a restart too. `who`: what
/// a mod is known by.
pub(crate) fn key(i: &Issue, who: impl Fn(usize) -> String) -> String {
    match &i.cause {
        Some(Cause::File(a)) => format!("file|{}", who(*a)),
        Some(Cause::Missing(a, id)) => format!("missing|{}|{id}", who(*a)),
        Some(Cause::Version(a, id)) => format!("version|{}|{id}", who(*a)),
        Some(Cause::Unfit(_, a)) => format!("unfit|{}", who(*a)),
        Some(Cause::Pair(by, a, b, _)) => format!("{by}|{}|{}", who(*a), who(*b)),
        Some(Cause::Note(Note::Clash(b), a)) => format!("clash|{}|{}", who(*a), who(*b)),
        _ => format!("text|{}", i.text),
    }
}

/// The problems of a game as it was read, by what they are known by.
pub(crate) fn keys(r: &Report) -> Vec<(String, &Issue)> {
    let mut seen = HashSet::new();
    r.issues.iter().filter(|i| i.warns()).map(|i| (key(i, |k| r.items[k].id()), i)).filter(|(k, _)| seen.insert(k.clone())).collect()
}

/// Whether the player was told of problem `key` and took it. `*|<mod>` among those: all that comes of leaving that mod as
/// it is.
pub(crate) fn taken<'a>(agreed: impl IntoIterator<Item = &'a String>, key: &str) -> bool {
    agreed.into_iter().any(|a| a == key || a.strip_prefix("*|").is_some_and(|who| key.split('|').skip(1).any(|w| w == who)))
}

/// By what a problem is known in another look at the game: its words, and for a mod that is lacking, which one and who
/// needs it. The words of that also say what Modrinth has it as, or that it does not, which is not always asked.
pub(crate) fn same_as(items: &[Item], i: &Issue) -> String {
    match &i.cause {
        Some(Cause::Missing(at, id)) if let Some(it) = items.get(*at) => {
            format!("{}\n{id}", if it.local.id.is_empty() { &it.file } else { &it.local.id })
        }
        _ => i.text.clone(),
    }
}

/// How ready a file is for another game version.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ready {
    Out,     // Modrinth has a version for it (perhaps this very one)
    Likely,  // nothing new, but the file does not rule that game out (often ">=26.2"): it will probably start
    NotYet,  // on Modrinth, says it will not run there, and nothing newer is out
    Unknown, // not on Modrinth: look at the author's site
}

/// `found`: the newest version Modrinth has for game version `mc`, by the files' SHA-1.
pub fn ready_for(it: &Item, mc: &str, found: &HashMap<String, Remote>) -> Ready {
    ready_if(it, mc, found.contains_key(&it.local.sha1))
}

/// The same, knowing only whether Modrinth has a version for it (`out`).
pub(crate) fn ready_if(it: &Item, mc: &str, out: bool) -> Ready {
    if out {
        return Ready::Out;
    }
    match (fits_game(it, mc), it.current.is_some()) {
        (Some(true), _) | (None, true) => Ready::Likely,
        (Some(false), true) => Ready::NotYet,
        (_, false) => Ready::Unknown,
    }
}

/// The mods that would run on game version `mc` but for a mod they need, which will not (or needs one that will not):
/// for each file, that mod. `ready`: how ready each file is. `needs`: the projects that the version of a file for that
/// game needs, where its author listed them on Modrinth; one not among them is needed no more.
pub(crate) fn held<'a>(r: &Report, mc: &str, ready: &[Ready], needs: impl Fn(&Item) -> Option<&'a [String]>) -> Vec<Option<usize>> {
    let stays = |i: usize| ready[i] == Ready::NotYet || ready[i] == Ready::Unknown && fits_game(&r.items[i], mc) == Some(false);
    let mut held: Vec<Option<usize>> = vec![None; r.items.len()];
    loop {
        let mut more = false;
        for (i, wants) in r.requires.iter().enumerate() {
            if held[i].is_some() || stays(i) {
                continue;
            }
            let list = needs(&r.items[i]).filter(|l| !l.is_empty());
            let dropped = |j: usize| list.is_some_and(|l| r.items[j].current.as_ref().is_some_and(|c| !l.contains(&c.project)));
            held[i] = wants.iter().copied().filter(|&j| !dropped(j)).find_map(|j| if stays(j) { Some(j) } else { held[j] });
            more |= held[i].is_some();
        }
        if !more {
            return held;
        }
    }
}

/// What moving to game version `mc` does with the switched-on files (`found` as in `ready_for`).
#[derive(Clone, Debug, Default)]
pub struct Move {
    pub update: Vec<(usize, Remote)>,      // a version for that game is out
    pub off: Vec<usize>,                   // mods that say they will not run there, with nothing newer on Modrinth
    pub held: Vec<(usize, usize)>,         // mods that would run there but for one they need, which is in `off`
    pub keep: Vec<(usize, &'static str)>, // mods left as they are, and why
    // By the files (`super::moving`), once they are read:
    pub(crate) lacks: Vec<super::moving::Lacking>, // mods with a version for it that will not run there all the same
    pub(crate) adds: Vec<super::moving::Add>,      // mods that are not here and that the new versions need
    pub unread: Vec<usize>,    // mods whose new version was not read to the end
    pub failed: Option<String>, // why one could not be read at all
    pub rest: Vec<String>,     // problems there will be there, and are not now
    pub agreed: Vec<String>,   // the same, as they are known (`key`)
}

impl Move {
    /// The mods that will not be there: `off`, and `held` and `lacks` with them.
    pub fn gone(&self) -> Vec<usize> {
        self.off.iter().copied().chain(self.held.iter().map(|&(i, _)| i)).chain(self.lacks.iter().map(|l| l.item)).collect()
    }
}

/// The plan by Modrinth's pages alone, which `super::moving` corrects by the files. What the pages say a mod needs is
/// left out: authors list there what the file does not ask for, and the other way round.
pub(crate) fn plan_by_pages(r: &Report, mc: &str, found: &HashMap<String, Remote>) -> Move {
    let mut m = Move::default();
    let mut files = HashSet::new();
    for (i, it) in r.items.iter().enumerate() {
        // Switched-off files stay off, datapacks live in worlds, and a spare copy is for "Проблемы" to take out.
        if !it.enabled || it.kind == Kind::Datapack || r.copy_of.get(i).copied().flatten().is_some() {
            continue;
        }
        let is_mod = it.kind == Kind::Mod;
        if it.local.busy {
            m.keep.push((i, ts!("scan-unread-short")));
            continue;
        }
        match found.get(&it.local.sha1) {
            Some(v) if it.current.as_ref().is_some_and(|c| c.version_id == v.version_id) => {
                if is_mod {
                    m.keep.push((i, ts!("scan-keep-fits")));
                }
            }
            // Two files never turn into one (they would download into the same name).
            Some(v) if files.insert(v.file.clone()) => m.update.push((i, v.clone())),
            Some(_) => {}
            None if !is_mod => {} // packs and shaders usually work as they are
            None => match ready_for(it, mc, found) {
                Ready::Likely => m.keep.push((i, ts!("scan-keep-likely"))),
                Ready::Unknown if fits_game(it, mc).is_none() => m.keep.push((i, ts!("scan-keep-unknown"))),
                _ => m.off.push(i), // the file itself says it will not run there
            },
        }
    }
    m
}

pub(crate) fn builtin_name(id: &str) -> &str {
    match id {
        "minecraft" => "Minecraft",
        "fabricloader" => "Fabric Loader",
        "quilt_loader" => "Quilt Loader",
        "forge" | "javafml" | "lowcodefml" => "Forge",
        "neoforge" => "NeoForge",
        "java" => "Java",
        other => other,
    }
}

pub(crate) fn folder_name(kind: Kind) -> String {
    match kind {
        Kind::Mod => t!("scan-folder-mods"),
        Kind::Pack => t!("scan-folder-packs"),
        Kind::Shader => t!("scan-folder-shaders"),
        Kind::Datapack => t!("scan-folder-datapacks"),
        Kind::Plugin => t!("scan-folder-plugins"),
    }
}

/// The versions a dependency allows, as the window says them ("1.2 или 1.3"), and how many (0: any will do).
pub(crate) fn rule(d: &Dep) -> (usize, String) {
    let any: Vec<&str> = d.any.iter().map(|s| s.as_str()).filter(|s| !s.is_empty() && *s != "*").collect();
    let text = match any[..] {
        [one] => at_least(one).map_or_else(|| one.to_string(), |low| t!("replacement-minimum", rule = low)),
        _ => any.join(&t!("scan-rule-or")),
    };
    (any.len(), text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Gone;
    use crate::testkit::fabric_mod as item;

    /// Better MC and JEI: two files give Fabric API, an old one packed in another mod among them. The one the game loads
    /// is told of. And an update that does not meet the rule either is not offered (Indium: Sodium 0.5.11, by its page's
    /// "mc1.21-0.8.15-fabric").
    #[test]
    fn the_file_the_game_loads_is_told_of() {
        crate::i18n::set("ru");
        let page = |v: &str| Remote { version: v.into(), ..Default::default() };
        let mut coro = item("a-coro.jar", "coroutil", "1", &[], &[]);
        coro.local.provides.push(("fabric-api".into(), "0.76".into()));
        let mut api = item("fabric-api.jar", "fabric-api", "0.92.7+1.20.1", &[], &[]);
        (api.current, api.update) = (Some(page("0.92.7+1.20.1")), Some(page("0.92.13+1.20.1")));
        let jei = |rule| item("jei.jar", "jei", "15", &[("fabric-api", rule)], &[]);
        let told = |items: Vec<Item>, loader: &str| {
            let mut r = Report { profile: Profile { loader: loader.into(), ..crate::testkit::fabric_game() }, items, ..Default::default() };
            r.items.iter_mut().for_each(|it| it.local.loaders = vec![loader.into()]);
            let list = check(&r, &HashMap::new()).0;
            let i = list.into_iter().find(|i| matches!(i.cause, Some(Cause::Version(..)))).unwrap();
            (i.text, i.fix.map(|(_, f)| f), giver(&r, "fabric-api"))
        };
        let (text, fix, giver) = told(vec![coro.clone(), api.clone(), jei(">=0.92.11")], "fabric");
        assert!(text.contains("fabric-api") && text.contains("0.92.7") && giver == Some(1), "{text}");
        assert!(matches!(&fix, Some(Fix::Update { old, .. }) if old.ends_with("fabric-api.jar")), "{fix:?}");
        // The packed one is newer: Fabric takes that, and Forge the file of its own all the same.
        coro.local.provides[1].1 = "0.92.9".into();
        assert!(told(vec![coro.clone(), api.clone(), jei(">=0.92.11")], "fabric").0.contains("0.92.9"));
        let mut old = jei("[0.92.11,)");
        old.local.maven = true;
        assert!(told(vec![coro, api, old], "forge").0.contains("0.92.7"));

        let mut sodium = item("sodium.jar", "sodium", "0.8.13+mc1.21.1", &[], &[]);
        (sodium.current, sodium.update) = (Some(page("mc1.21.1-0.8.13-fabric")), Some(page("mc1.21.1-0.8.15-fabric")));
        assert_eq!(sodium.next_version("sodium"), Some("0.8.15"));
        let indium = |rule| item("indium.jar", "indium", "1", &[("sodium", rule)], &[]);
        let fix = |rule| told(vec![sodium.clone(), indium(rule)], "fabric").1;
        assert!(matches!(fix("0.5.11"), Some(Fix::Toggle { on: false, .. })), "{:?}", fix("0.5.11"));
        assert!(matches!(fix(">=0.8.14"), Some(Fix::Update { .. })));
        // How the page calls it is not clear: that is no reason to say the update does not help.
        sodium.current = Some(page("Sodium for 1.21"));
        assert!(matches!(told(vec![sodium.clone(), indium("0.5.11")], "fabric").1, Some(Fix::Update { .. })));
    }

    /// A broken settings file's button says whose it is, for «Что менял Modivi» (its file's name when no mod's).
    #[test]
    fn a_broken_settings_file_is_mended_by_its_mods_name() {
        crate::i18n::set("ru");
        let mut sodium = item("sodium.jar", "sodium", "0.6", &[], &[]);
        sodium.local.name = "Sodium".into();
        let broken = Some(crate::game::config::Broken { line: 3, what: crate::game::config::Why::Cut });
        let config = |rel: &str, owner, good: Option<&str>| crate::game::model::Config { before: None, path: format!("config/{rel}").into(), rel: rel.into(), owner, broken: broken.clone(), good: good.map(Into::into) };
        let r = Report { items: vec![sodium], configs: vec![config("sodium-options.json", Some(0), Some("{}")), config("lone.json", None, None)], ..Default::default() };
        let (issues, _) = check(&r, &HashMap::new());
        let said: Vec<Vec<String>> = issues.iter().filter_map(|i| match &i.fix {
            Some((_, Fix::Write { said, .. })) => Some(said.iter().map(|s| s.name.clone()).collect()),
            _ => None,
        }).collect();
        assert_eq!(said, [vec!["Sodium".to_string()], vec!["lone.json".to_string()]]);
    }

    /// In a server's folder the rules of a mod for the game alone do not count where the loader passes it by, and it is
    /// nobody's need met; one for servers does its work there. In the game it is the other way round.
    #[test]
    fn a_mod_for_the_other_side_is_not_there() {
        let seen = std::cell::RefCell::new(None);
        let ask = |loader: &str, ver: &str, launcher: &str, env: &str| {
            let mut hud = item("hud.jar", "hud", "1", &[("lib", "*")], &[("app", "*")]);
            hud.local.env = env.into();
            let app = item("app.jar", "app", "1", &[("hud", "*")], &[]);
            let mut r = Report { profile: Profile { loader: loader.into(), loader_ver: ver.into(), launcher: launcher.into(), ..Default::default() }, items: vec![hud, app], ..Default::default() };
            for it in &mut r.items {
                it.local.loaders = vec![loader.into()];
            }
            relations(&mut r);
            let (issues, missing) = check(&r, &HashMap::new());
            let clash = issues.iter().any(|i| matches!(i.cause, Some(Cause::Pair(..))));
            assert_eq!(r.requires[1].is_empty(), missing == ["hud"], "{loader} {ver} {launcher} {env}");
            // What is said of it, with «Убрать».
            let out = |i: &&Issue| matches!(&i.fix, Some((_, Fix::Backup(path))) if *path == r.items[0].path) && !matches!(i.cause, Some(Cause::Pair(..)));
            *seen.borrow_mut() = issues.iter().find(out).map(|i| (i.level, i.text.clone()));
            (missing.join(" "), clash)
        };
        let (there, not) = (("lib".to_string(), true), ("hud".to_string(), false));
        let server = crate::game::model::SERVER;
        for (loader, ver) in [("fabric", "0.16"), ("quilt", "0.26"), ("forge", "47.4.0"), ("forge", "49.0.6")] {
            assert_eq!(ask(loader, ver, server, "client"), not, "{loader} {ver}");
            assert_eq!(seen.take(), Some((Level::Info, t!("scan-client-skipped", name = "hud"))), "a calm note: {loader} {ver}");
        }
        for loader in ["fabric", "quilt"] {
            assert_eq!(ask(loader, "1", server, "server"), there, "{loader}");
            assert_eq!(ask(loader, "1", "", "server"), not, "{loader}");
            assert_eq!(ask(loader, "1", "", "client"), there, "{loader}");
        }
        // Older Forge and NeoForge load it: it is there for the others, though it is told of as one to take out.
        for (loader, ver) in [("forge", "47.3.0"), ("forge", "48.1.0"), ("neoforge", "21.1.200")] {
            assert_eq!(ask(loader, ver, server, "client").0, "", "{loader} {ver}");
            assert_eq!(seen.take(), Some((Level::Warn, t!("scan-client-only", name = "hud"))), "it may stop the server: {loader} {ver}");
        }
    }

    #[test]
    fn mixed_loaders_only_count_files_this_game_loads() {
        for (active, other) in [("fabric", "neoforge"), ("neoforge", "fabric"), ("quilt", "neoforge")] {
            let loader = if active == "quilt" { "fabric" } else { active };
            let mut right = item("wrong-name.jar", "lib", "1", &[], &[]);
            right.local.loaders = vec![loader.into()];
            right.local.library = true;
            let mut wrong = item("other.jar", "lib", "2", &[], &[("app", "*")]);
            wrong.local.loaders = vec![other.into()];
            wrong.local.provides.push(("hidden".into(), "1".into()));
            let mut app = item("app.jar", "app", "1", &[("lib", "*"), ("hidden", "*")], &[("lib", ">=2")]);
            app.local.loaders = vec!["fabric".into(), "neoforge".into()];
            let mut r = Report {
                profile: Profile { loader: active.into(), ..Default::default() },
                items: vec![right, wrong, app],
                ..Default::default()
            };
            relations(&mut r);
            let (issues, missing) = check(&r, &HashMap::new());
            assert_eq!(missing, ["hidden"], "{active}");
            assert_eq!(r.copy_of, [None; 3]);
            assert_eq!(r.requires[2], [0]);
            assert_eq!(r.needed_by[0], [2]);
            assert_eq!(issues.len(), 2, "{active}: {issues:?}");
            assert!(issues.iter().all(|i| !matches!(&i.fix, Some((_, Fix::Backup(path))) if path != &r.items[1].path)));
            r.items[1].local.loaders.push(loader.into());
            relations(&mut r);
            assert_eq!(r.copy_of[0], Some(1), "universal duplicate");
            assert!(check(&r, &HashMap::new()).1.is_empty());
        }
    }

    #[test]
    fn unknown_loader_does_not_make_incompatible_builds_duplicates() {
        let a = item("first.jar", "lib", "1", &[], &[]);
        let mut b = item("second.jar", "lib", "2", &[], &[]);
        b.local.loaders = vec!["neoforge".into()];
        let mut r = Report { items: vec![a, b], ..Default::default() };
        relations(&mut r);
        assert_eq!(r.copy_of, [None; 2]);
        assert!(check(&r, &HashMap::new()).0.iter().all(|i| i.fix.is_none()));
    }

    /// A game without a loader starts without the mods: nothing in them is its problem. Each of 102 mods for Fabric
    /// asked for «fabricloader» there. Packs are still its own, and with a loader all of it is told again.
    #[test]
    fn a_game_without_a_loader_has_no_problems_with_mods() {
        let mut broken = item("broken.jar", "", "", &[], &[]);
        broken.local.loaders.clear();
        let mut pack = item("pack.zip", "", "", &[], &[]);
        (pack.kind, pack.local.problem) = (Kind::Pack, "bad".into());
        let config = crate::game::model::Config {
            before: None, path: "config/a.json".into(), rel: "a.json".into(), owner: Some(0), good: None,
            broken: Some(crate::game::config::Broken { line: 3, what: crate::game::config::Why::Cut }),
        };
        let world = crate::world::mods::World { name: "w".into(), known: true, mods: vec!["a".into(), "lost".into()], ..Default::default() };
        let mut r = Report {
            profile: Profile { id: "26.3".into(), mc: "26.3".into(), no_loader: true, ..Default::default() },
            items: vec![
                item("a.jar", "a", "1.0", &[("fabricloader", ">=0.19.5"), ("c", "*")], &[("b", "*")]),
                item("b.jar", "b", "1.5", &[("minecraft", "~26.2")], &[]),
                item("a-old.jar", "a", "0.9", &[], &[]),
                broken,
                pack,
            ],
            stray: vec![(Kind::Mod, "mods/readme.txt".into())],
            nested: vec![("mods/old".into(), 2)],
            configs: vec![config],
            worlds: vec![world],
            ..Default::default()
        };
        r.gone = vec![Gone { path: r.items[1].path.clone(), project_gone: true, other: None }];
        r.online = Some(String::new());
        relations(&mut r);
        let (issues, missing) = check(&r, &HashMap::new());
        assert!(missing.is_empty(), "{missing:?}");
        assert_eq!(issues.len(), 1, "{issues:#?}");
        assert!(matches!(&issues[0].fix, Some((_, Fix::Backup(path))) if path == &r.items[4].path));
        (r.profile.loader, r.profile.loader_ver) = ("fabric".into(), "0.20.1".into());
        assert!(check(&r, &HashMap::new()).0.len() > 8);
    }

    #[test]
    fn finds_problems() {
        let r = Report {
            profile: Profile { id: "x".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() },
            items: vec![
                item("a.jar", "a", "1.0", &[("b", ">=2"), ("c", "*"), ("minecraft", "~26.3")], &[]),
                item("b.jar", "b", "1.5", &[("fabricloader", ">=0.21")], &[("a", "*")]),
                item("a-old.jar", "a", "0.9", &[], &[]),
            ],
            ..Default::default()
        };
        let (issues, missing) = check(&r, &HashMap::new());
        let text: Vec<&str> = issues.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(missing, vec!["c"]);
        for want in [
            "установлен два раза",
            "нужна другая версия «b»: нужна 2 или новее, а стоит 1.5",
            "«c», а его нет",
            "«Fabric Loader»: нужна 0.21 или новее",
            "«b» и «a» не работают вместе",
        ] {
            assert!(text.iter().any(|t| t.contains(want)), "нет «{want}» в {text:#?}");
        }
        assert!(!text.iter().any(|t| t.contains("версии игры")), "лишняя жалоба на версию игры: {text:#?}");
    }

    /// A mod that wants a newer Fabric Loader: where the problem's button puts it in, the line does not send the
    /// player to the loader's installer as well (it said «Обнови Fabric Loader через его установщик» beside the button
    /// «Обновить Fabric Loader до 0.20.1»); without a newer one known (Modrinth and Fabric not answering), it does.
    #[test]
    fn the_loader_by_its_button_or_its_installer() {
        let mut r = Report {
            profile: Profile { id: "fabric-loader-0.18.1-26.3".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.18.1".into(), ..Default::default() },
            items: vec![item("a.jar", "a", "1.0", &[("fabricloader", ">=0.19")], &[])],
            loader_latest: Some("0.20.1".into()),
            ..Default::default()
        };
        let issue = |r: &Report| check(r, &HashMap::new()).0.into_iter().find(|i| i.text.contains("Fabric Loader»: нужна")).unwrap();
        let by_button = issue(&r);
        assert!(matches!(by_button.fix, Some((_, Fix::Loader { .. }))) && !by_button.text.contains("установщик"), "{}", by_button.text);
        r.loader_latest = None;
        let by_hand = issue(&r);
        assert!(by_hand.text.contains("установщик"), "{}", by_hand.text);
        assert!(by_hand.off && matches!(by_hand.fix, Some((_, Fix::Toggle { on: false, .. }))), "the mod can be switched off meanwhile");
    }

    /// A version made by hand keeps its own arguments and libraries: a new loader goes into its file, where the old one is
    /// there; else Modivi does not put the loader's usual version in its place, neither beside the news nor for a mod that
    /// asks for it, and shows the site.
    #[test]
    fn a_version_made_by_hand_is_not_replaced() {
        for (loader, site) in [("fabric", "https://fabricmc.net/"), ("quilt", "https://quiltmc.org/")] {
            let usual = format!("{loader}-loader-0.18.1-26.3");
            for (id, here, button) in [(usual.as_str(), false, true), ("With friends", true, true), ("With friends", false, false), ("fabric-loader-0.18.1-26.3-mine", false, false)] {
                let r = Report {
                    profile: Profile { id: id.into(), mc: "26.3".into(), loader: loader.into(), loader_ver: "0.18.1".into(), loader_here: here, ..Default::default() },
                    items: vec![item("a.jar", "a", "1.0", &[("fabricloader", ">=0.19")], &[])],
                    loader_latest: Some("0.20.1".into()),
                    ..Default::default()
                };
                let issues = check(&r, &HashMap::new()).0;
                let puts_in = |i: &&Issue| matches!(i.fix, Some((_, Fix::Loader { .. })));
                assert_eq!(issues.iter().any(|i| puts_in(&i)), button, "{id}: {issues:#?}");
                let news = issues.iter().find(|i| i.cause == Some(Cause::Note(Note::Loader, 0))).unwrap();
                assert_eq!((puts_in(&news), news.link.is_some()), (button, !button), "{id}");
                assert!(news.link.iter().all(|l| l.starts_with(site)), "{id}: {:?}", news.link);
                assert_eq!(news.text.contains("вручную"), !button, "{id}: {}", news.text);
                let needs = issues.iter().find(|i| i.level == Level::Error).unwrap();
                assert_eq!((needs.off, needs.text.contains("установщик")), (!button, !button), "{id}: {needs:?}");
            }
        }
    }

    /// A problem Modivi cannot mend still has a button: it switches off the mod that has the problem (its file stays),
    /// so the game starts. One it can mend keeps its own fix.
    #[test]
    fn a_problem_without_a_fix_switches_its_mod_off() {
        let mut create = item("create.jar", "create", "0.5", &[("minecraft", "1.20.1")], &[]);
        create.local.name = "Create".into();
        let jade = item("jade.jar", "jade", "19", &[("cloth-config", "*")], &[]);
        let r = Report {
            profile: Profile { id: "x".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.19.2".into(), ..Default::default() },
            items: vec![create, jade],
            ..Default::default()
        };
        let issues = check(&r, &HashMap::new()).0;
        let of = |words: &str| issues.iter().find(|i| i.text.contains(words)).unwrap_or_else(|| panic!("{words}: {issues:#?}"));
        for (words, file) in [("другой версии игры", "create.jar"), ("cloth-config", "jade.jar")] {
            let i = of(words);
            assert!(i.off, "{words}");
            assert!(matches!(&i.fix, Some((label, Fix::Toggle { path, on: false, .. })) if path.ends_with(file) && label.starts_with("Выключить")), "{words}: {:?}", i.fix);
        }
        // With the mod it needs on Modrinth, the button puts it in instead.
        let found = HashMap::from([("cloth-config".to_string(), ("9s6osm5g".to_string(), "Cloth Config API".to_string()))]);
        let issues = check(&r, &found).0;
        let jade = issues.iter().find(|i| i.text.contains("Cloth Config API")).expect("by its title, as its button says it");
        assert!(!jade.text.contains("cloth-config"), "{}", jade.text);
        assert!(!jade.off && matches!(jade.fix, Some((_, Fix::Install { .. }))));
        // Checked as if something changed, with nobody asked: the same words, so it is no new problem.
        let missing_titles = HashMap::from([("cloth-config".to_string(), "Cloth Config API".to_string())]);
        let r = Report { issues, missing_titles, ..r };
        let new = item("jade.jar", "jade", "20", &[("cloth-config", "*")], &[]).local;
        let after = after_update(&r, &[("jade.jar".into(), new)]);
        assert!(after.iter().all(|i| !matches!(i.cause, Some(Cause::Missing(..)))), "{after:#?}");
    }

    /// A file the game would not load is told about once: its needs and rules are not looked at.
    #[test]
    fn files_that_cannot_run_are_not_checked_further() {
        let mut quilt = item("quilt.jar", "q", "1.0", &[("nothing-here", "*")], &[("a", "*")]);
        quilt.local.loaders = vec!["quilt".into()];
        let mut server = item("server.jar", "s", "1.0", &[("nothing-there", "*")], &[]);
        server.local.env = "server".into();
        let mut odd = item("odd.jar", "", "", &[("nowhere", "*")], &[]);
        odd.local.loaders.clear();
        let r = Report {
            profile: Profile { mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() },
            items: vec![quilt, server, odd, item("a.jar", "a", "1.0", &[], &[])],
            ..Default::default()
        };
        let (issues, missing) = check(&r, &HashMap::new());
        let text: Vec<&str> = issues.iter().map(|i| i.text.as_str()).collect();
        assert!(missing.is_empty(), "{missing:?}");
        assert_eq!(issues.len(), 3, "{text:#?}");
        assert_eq!(issues.iter().filter(|i| i.level == Level::Error).count(), 1, "the wrong loader: {text:#?}");
    }

    /// A mod that may use another one takes only some versions of it. NeoForge does not start with another version, nor
    /// Forge from 36.1.10 up to 53.0.12; the rest of Forge does, and a mod that is not there is asked for by none. The
    /// problem has a button: a newer version of either, else one goes off, the one nothing else needs.
    #[test]
    fn a_mod_it_can_do_without_in_a_wrong_version() {
        let mut create = item("create.jar", "create", "6.0", &[], &[]);
        create.local.bounds = vec![Dep { id: "jei".into(), any: vec!["[19.8,)".into()] }, Dep { id: "gone".into(), any: vec!["[2,)".into()] }];
        let mut addon = item("addon.jar", "addon", "1", &[("create", "[6,)")], &[]);
        for it in [&mut create, &mut addon] {
            it.local.maven = true;
        }
        let mut r = Report { items: vec![create, item("jei.jar", "jei", "19.5", &[], &[])], ..Default::default() };
        let game = |r: &mut Report, loader: &str, version: &str| {
            r.profile = Profile { mc: "1.21.1".into(), loader: loader.into(), loader_ver: version.into(), ..Default::default() };
            r.items.iter_mut().for_each(|it| it.local.loaders = vec![loader.into()]);
            relations(r);
            check(r, &HashMap::new())
        };
        for (loader, version, stops) in [
            ("neoforge", "21.1.200", true), ("neoforge", "47.1.106", true), ("forge", "36.1.9", false), ("forge", "36.1.10", true), ("forge", "47.3.0", true),
            ("forge", "52.0.40", true), ("forge", "53.0.11", true), ("forge", "53.0.12", false), ("forge", "61.0.1", false), ("fabric", "0.20.1", false),
        ] {
            let (issues, missing) = game(&mut r, loader, version);
            let errors: Vec<_> = issues.iter().filter(|i| i.level == Level::Error).collect();
            assert_eq!((errors.len(), missing.len()), (stops as usize, 0), "{loader} {version}: {issues:#?}");
        }
        let one = |r: &mut Report| {
            let issues = game(r, "neoforge", "21.1.200").0;
            let [issue] = &issues[..] else { panic!("{issues:#?}") };
            issue.clone()
        };
        let issue = one(&mut r);
        assert!(["«create»", "«jei»", "19.8 или новее", "19.5"].iter().all(|w| issue.text.contains(w)), "{}", issue.text);
        assert_eq!(issue.cause, Some(Cause::Version(0, "jei".into())));
        assert!(issue.off && matches!(&issue.fix, Some((_, Fix::Toggle { path, on: false, .. })) if path.ends_with("create.jar")));
        r.items.push(addon);
        assert!(matches!(&one(&mut r).fix, Some((_, Fix::Toggle { path, on: false, .. })) if path.ends_with("jei.jar")), "the add-on needs the other");
        // A newer version of either mends it: of the one of the wrong version first.
        for file in ["create.jar", "jei.jar"] {
            r.items.iter_mut().find(|it| it.file == file).unwrap().update = Some(Remote::default());
            let issue = one(&mut r);
            assert!(!issue.off && matches!(&issue.fix, Some((_, Fix::Update { old, .. })) if old.ends_with(file)), "{file}: {:?}", issue.fix);
        }

        // Before an update and before a mod goes in: only what it brings.
        r.items.iter_mut().for_each(|it| it.update = None);
        r.issues = game(&mut r, "neoforge", "21.1.200").0;
        let was = r.items[1].local.clone();
        assert!(after_update(&r, &[("jei.jar".into(), Local { version: "19.6".into(), provides: vec![("jei".into(), "19.9".into())], ..was.clone() })]).is_empty());
        r.items[1].local.provides = vec![("jei".into(), "19.9".into())];
        r.issues = game(&mut r, "neoforge", "21.1.200").0;
        assert!(r.issues.is_empty(), "{:#?}", r.issues);
        let brought = after_update(&r, &[("jei.jar".into(), was)]);
        assert!(matches!(&brought[..], [Issue { level: Level::Error, cause: Some(Cause::Version(0, id)), .. }] if id == "jei"), "{brought:#?}");
        let mut gone = item("gone.jar", "gone", "1.0", &[], &[]);
        gone.local.loaders = vec!["neoforge".into()];
        let brought = after_install(&r, gone);
        assert!(matches!(&brought[..], [Issue { cause: Some(Cause::Version(0, id)), .. }] if id == "gone"), "{brought:#?}");
    }

    /// The problems the game would have with this mod in as well, that it does not have now.
    fn after_install(r: &Report, new: Item) -> Vec<Issue> {
        let mut with = r.clone();
        (with.crashes, with.online) = (Vec::new(), None);
        with.items.push(new);
        crate::game::amend::apply(&mut with);
        relations(&mut with);
        let list = check(&with, &HashMap::new()).0;
        brought(r, &with.items, list)
    }

    #[test]
    fn update_that_breaks_another() {
        // Sodium Extra wants exactly the Sodium that is there; a newer Sodium alone breaks it.
        let mut r = Report {
            profile: Profile { id: "x".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() },
            items: vec![
                item("sodium.jar", "sodium", "0.9.2+mc26.3", &[], &[]),
                item("extra.jar", "sodium-extra", "0.9.5+mc26.3", &[("sodium", "0.9.2+mc26.3")], &[]),
            ],
            ..Default::default()
        };
        relations(&mut r);
        r.issues = check(&r, &HashMap::new()).0;
        assert!(r.issues.iter().all(|i| i.level == Level::Info), "{:#?}", r.issues);
        let sodium = item("sodium.jar", "sodium", "0.9.3-beta.4+mc26.3", &[], &[]).local;
        let after = after_update(&r, &[("sodium.jar".into(), sodium.clone())]);
        assert!(after.iter().any(|i| i.text.contains("sodium-extra") && i.text.contains("0.9.2+mc26.3")), "{after:#?}");
        // Both together: nothing breaks.
        let extra = item("extra.jar", "sodium-extra", "0.9.6-beta.3+mc26.3", &[("sodium", "0.9.3-beta.4+mc26.3")], &[]).local;
        let both = after_update(&r, &[("sodium.jar".into(), sodium), ("extra.jar".into(), extra)]);
        assert!(both.is_empty(), "{both:#?}");
    }

    /// A mod already lacking is no news when another goes in or is updated: the words of it differ (Modrinth was asked
    /// about the game as it is), and every install used to be blamed for it.
    #[test]
    fn what_is_lacking_already_is_not_brought() {
        let mut r = Report {
            profile: Profile { id: "x".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() },
            items: vec![item("addon.jar", "addon", "1", &[("only-by-hand", "*")], &[]), item("lib.jar", "lib", "1", &[], &[])],
            online: Some(String::new()),
            ..Default::default()
        };
        relations(&mut r);
        r.issues = check(&r, &HashMap::new()).0;
        assert_eq!(r.issues.iter().filter(|i| matches!(i.cause, Some(Cause::Missing(..)))).count(), 1);
        let new = item("lib.jar", "lib", "2", &[], &[]).local;
        assert!(after_update(&r, &[("lib.jar".into(), new)]).is_empty());
        let good = item("good.jar", "good", "1", &[], &[]);
        assert!(after_install(&r, good).is_empty());
        // Its own need is news, even of the same mod.
        let same = item("same.jar", "same", "1", &[("only-by-hand", "*")], &[]);
        assert_eq!(after_install(&r, same).len(), 1);
    }

    /// Moving to 26.4: what is out gets updated, what says no is switched off, the rest stays.
    #[test]
    fn moving_to_a_new_game() {
        let remote = |id: &str, file: &str| Remote { version_id: id.into(), version: id.into(), file: file.into(), ..Default::default() };
        let on_modrinth = |mut it: Item, sha1: &str| {
            it.local.sha1 = sha1.into();
            it.current = Some(remote(&format!("{sha1}1"), &it.file));
            it
        };
        let mut foreign_no = item("e.jar", "e", "1", &[("minecraft", "~26.3")], &[]); // not on Modrinth, says no
        foreign_no.local.sha1 = "e".into();
        let mut foreign = item("f.jar", "f", "1", &[], &[]); // not on Modrinth, says nothing
        foreign.local.sha1 = "f".into();
        let mut off = on_modrinth(item("g.jar.disabled", "g", "1", &[("minecraft", "~26.3")], &[]), "g");
        off.enabled = false; // stays off, as it is
        let pack = Item { kind: Kind::Pack, path: "p.zip".into(), file: "p.zip".into(), enabled: true, ..Default::default() };
        let r = Report {
            items: vec![
                on_modrinth(item("a.jar", "a", "1", &[("minecraft", "~26.3")], &[]), "a"),  // a version for 26.4 is out
                on_modrinth(item("b.jar", "b", "1", &[("minecraft", ">=26.2")], &[]), "b"), // and this very version fits 26.4
                on_modrinth(item("c.jar", "c", "1", &[("minecraft", ">=26.2")], &[]), "c"), // nothing new, no upper bound
                on_modrinth(item("d.jar", "d", "1", &[("minecraft", "~26.3")], &[]), "d"),  // on Modrinth, says no
                foreign_no,
                foreign,
                off,
                on_modrinth(pack, "p"),
            ],
            ..Default::default()
        };
        let found = HashMap::from([
            ("a".to_string(), remote("a2", "a-2.jar")),
            ("b".to_string(), remote("b1", "b.jar")),
            ("g".to_string(), remote("g2", "g-2.jar")),
            ("p".to_string(), remote("p2", "p-2.zip")),
        ]);
        let states: Vec<Ready> = r.items[..6].iter().map(|it| ready_for(it, "26.4", &found)).collect();
        assert_eq!(states, [Ready::Out, Ready::Out, Ready::Likely, Ready::NotYet, Ready::Unknown, Ready::Unknown]);
        let m = plan_by_pages(&r, "26.4", &found);
        assert_eq!(m.update.iter().map(|(i, v)| (*i, v.file.as_str())).collect::<Vec<_>>(), [(0, "a-2.jar"), (7, "p-2.zip")]);
        assert_eq!(m.off, [3, 4]);
        assert_eq!(m.keep.iter().map(|(i, _)| *i).collect::<Vec<_>>(), [1, 2, 5]);
    }

    /// Where mods come from: never known to Modrinth is a calm note, taken down from it is a warning with a fix.
    #[test]
    fn where_mods_come_from() {
        let mut known = item("known.jar", "known", "1", &[], &[]);
        known.current = Some(Remote::default());
        let mut foreign = item("foreign.jar", "foreign", "1", &[], &[]);
        // Its own links: issues do not count, the homepage is not https, so the sources it is.
        use crate::game::jar::Link;
        foreign.local.links = [(Link::Issues, "https://x.org/issues"), (Link::Site, "http://x.org"), (Link::Sources, "https://github.com/a/b")].map(|(l, u)| (l, u.to_string())).to_vec();
        let mut odd = item("odd.jar", "odd", "1", &[], &[]);
        odd.local.links = [(Link::Site, "javascript:alert(1)"), (Link::Sources, "https://a b")].map(|(l, u)| (l, u.to_string())).to_vec();
        let mut items = vec![known, foreign, item("removed.jar", "removed", "1", &[], &[]), item("gone.jar", "gone", "1", &[], &[]), odd];
        for (n, it) in items.iter_mut().enumerate() {
            it.local.sha1 = n.to_string();
        }
        let other = Remote { version: "2.0".into(), ..Default::default() };
        let mut r = Report {
            items,
            gone: vec![
                Gone { path: "removed.jar".into(), project_gone: false, other: Some(other) },
                Gone { path: "gone.jar".into(), project_gone: true, other: None },
            ],
            ..Default::default()
        };
        // Before Modrinth answered nothing is said: a file may just not have been asked about.
        assert!(check(&r, &HashMap::new()).0.iter().all(|i| !i.text.contains("Modrinth")));
        r.online = Some(String::new());
        let issues = check(&r, &HashMap::new()).0;
        let find = |s: &str| issues.iter().find(|i| i.text.contains(s)).unwrap_or_else(|| panic!("нет «{s}» в {issues:#?}"));
        let f = find("откуда мод «foreign»");
        assert!(f.level == Level::Info && matches!(&f.fix, Some((l, Fix::Backup(p))) if l == "Убрать" && p.as_os_str() == "foreign.jar"));
        assert_eq!(f.link.as_deref(), Some("https://github.com/a/b"));
        assert_eq!(find("откуда мод «odd»").link, None); // nothing but plain https:// is ever opened
        let v = find("версию мода «removed»");
        assert!(v.level == Level::Warn && matches!(&v.fix, Some((l, Fix::Update { new, .. })) if l == "Заменить на 2.0" && new.version == "2.0"));
        let g = find("«gone» целиком пропал");
        assert!(g.level == Level::Warn && matches!(&g.fix, Some((l, Fix::Backup(_))) if l == "Убрать"));
        assert_eq!(issues.iter().filter(|i| i.text.contains("Modrinth")).count(), 4, "{issues:#?}");
        assert!(issues.iter().filter(|i| !i.text.contains("откуда")).all(|i| i.link.is_none()));
        assert!(issues.iter().all(|i| (i.level == Level::Info) == i.note(&r.items).is_some()), "{issues:#?}");
    }

    /// Notes and problems side by side: what became only a note, and what is near it and stays a problem.
    #[test]
    fn small_things_are_notes() {
        crate::i18n::set("ru");
        let told = |r: &Report| check(r, &HashMap::new()).0;
        let fabric = || Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() };

        // Chosen in the game, and gone: a note. There, and not to be read: a problem.
        let mut bad = item("resourcepacks/Bad.zip", "", "", &[], &[]);
        (bad.kind, bad.local.problem) = (Kind::Pack, "bad".into());
        let r = Report { items: vec![bad], missing_packs: vec!["Gone.zip".into()], ..fabric() };
        let issues = told(&r);
        assert_eq!(issues.iter().map(|i| (i.level, i.note(&r.items))).collect::<Vec<_>>(), [(Level::Warn, None), (Level::Info, Some((Note::Gone, 0)))], "{issues:#?}");
        assert!(issues[1].text.contains("Gone.zip") && issues[1].fix.is_none());

        // Files that are not mods: the system's own and texts, and what the player may take for a mod put in.
        let quiet = ["desktop.ini", "Thumbs.db", "readme.txt", "Do not use Eclipse JRE.txt.disabled", "Changes.md"];
        let loud = ["sodium.rar", "sodium.7z", "sodium.jar.part", "sodium.crdownload", "sodium.jar.txt", "Sodium.ZIP.txt.disabled", "Sodium.url", "sodium", "sodium.jar.disabled.old"];
        for (names, level) in [(&quiet[..], Level::Info), (&loud[..], Level::Warn)] {
            let r = Report { stray: names.iter().map(|n| (Kind::Mod, Path::new("mods").join(n))).collect(), ..fabric() };
            let issues = told(&r);
            assert_eq!(issues.len(), names.len());
            for (k, name) in names.iter().enumerate() {
                let i = issues.iter().find(|i| matches!(&i.fix, Some((_, Fix::Backup(p))) if p.ends_with(name))).unwrap();
                assert_eq!((i.level, i.note(&[])), (level, (level == Level::Info).then_some((Note::Stray, k))), "{name}");
            }
        }
        // A jar in the folder of resource packs.
        let r = Report { stray: vec![(Kind::Pack, "resourcepacks/sodium.jar".into())], ..fabric() };
        assert_eq!(told(&r)[0].level, Level::Warn);

        // Two mods: «conflicts» is a note about the one that can go, «breaks» and Modrinth's word stop the game.
        let mut r = Report { items: vec![item("a.jar", "a", "1", &[], &[]), item("b.jar", "b", "1", &[], &[])], ..fabric() };
        let rule = vec![Dep { id: "b".into(), any: vec!["*".into()] }];
        r.items[0].local.conflicts = rule.clone();
        let only = |r: &Report| {
            let mut all = told(r);
            all.retain(|i| i.clash().is_some());
            assert_eq!(all.len(), 1, "{all:#?}");
            all.remove(0)
        };
        let takes = |i: &Issue| if let Some((_, Fix::Backup(p))) = &i.fix { p.to_string_lossy().into_owned() } else { panic!("{:?}", i.fix) };
        let mild = only(&r);
        assert_eq!((mild.level, mild.note(&r.items), takes(&mild)), (Level::Info, Some((Note::Clash(0), 1)), "b.jar".into()));
        assert!(mild.warns(), "told before a change that brings it");
        r.items[0].previous = Some(Default::default());
        let mild = only(&r);
        assert_eq!((mild.note(&r.items), takes(&mild)), (Some((Note::Clash(1), 0)), "a.jar".into()), "the one with an earlier version");
        (r.items[0].local.breaks, r.items[0].local.conflicts) = (rule, Vec::new());
        let hard = only(&r);
        assert_eq!((hard.level, hard.note(&r.items)), (Level::Error, None));
        r.items[0].local.breaks.clear();
        for (it, project) in r.items.iter_mut().zip(["pa", "pb"]) {
            it.current = Some(Remote { project: project.into(), ..Default::default() });
        }
        r.items[0].current.as_mut().unwrap().incompatible = vec!["pb".into()];
        let hard = only(&r);
        assert_eq!((hard.level, hard.note(&r.items)), (Level::Error, None));

        // An unneeded library: by its own file or the player's mark; Modrinth's tag alone says nothing.
        let library = |own: bool, tag: bool, mark: Option<bool>| {
            let mut it = item("lib.jar", "lib", "1", &[], &[]);
            it.local.library = own;
            it.current = Some(Remote::default());
            it.project = Some(crate::game::model::Project { categories: tag.then(|| "library".to_string()).into_iter().collect(), ..Default::default() });
            let mut r = Report { items: vec![it], marks: mark.map(|m| ("lib".to_string(), m)).into_iter().collect(), ..fabric() };
            relations(&mut r);
            (r.items[0].library, told(&r).iter().any(|i| i.cause == Some(Cause::Note(Note::Unused, 0)) && i.level == Level::Info))
        };
        assert_eq!([library(true, false, None), library(true, true, None), library(false, true, Some(true))], [(true, true); 3]);
        assert_eq!(library(false, true, None), (true, false), "still among the libraries in the list");
        assert_eq!([library(true, true, Some(false)), library(false, false, None)], [(false, false); 2]);
    }

    /// A resource pack made for another version of the game: silent once the player agreed to it in the game's own
    /// window, told of while it is on and the game will switch it off, a note while it is off. Data packs are not in
    /// that list, and are told of as before.
    #[test]
    fn packs_of_another_format() {
        crate::i18n::set("ru");
        let pack = |kind: Kind, file: &str, meta: &str, on: bool| {
            let mut it = item(file, "", "", &[], &[]);
            crate::game::jar::pack_meta(format!(r#"{{"pack":{{{meta}}}}}"#).as_bytes(), &mut it.local);
            (it.kind, it.enabled) = (kind, on);
            it
        };
        let look = |it: Item, agreed: bool| {
            let agreed = agreed.then(|| it.file.clone()).into_iter().collect();
            let r = Report { profile: crate::testkit::fabric_game(), pack_format: Some((90, 0)), data_format: Some((90, 0)), items: vec![it], agreed, ..Default::default() };
            let mut issues = check(&r, &HashMap::new()).0;
            assert!(issues.len() < 2, "{issues:#?}");
            issues.pop()
        };
        let old = r#""pack_format":15"#;
        let on = look(pack(Kind::Pack, "Old.zip", old, true), false).unwrap();
        assert_eq!(on.level, Level::Warn);
        assert!(on.text.contains("при запуске выключит его") && on.text.ends_with(" (формат 15–15, нужен 90)."), "{}", on.text);
        assert!(matches!(&on.fix, Some((l, Fix::Toggle { kind: Kind::Pack, on: true, .. })) if l == "Оставить включённым") && !on.off, "{:?}", on.fix);
        assert!(look(pack(Kind::Pack, "Old.zip", old, true), true).is_none(), "agreed to in the game");
        // A newer file of it on Modrinth leads.
        let mut newer = pack(Kind::Pack, "Old.zip", old, true);
        newer.update = Some(Remote::default());
        assert!(matches!(look(newer, false).unwrap().fix, Some((_, Fix::Update { .. }))));
        for agreed in [false, true] {
            let off = look(pack(Kind::Pack, "Old.zip", old, false), agreed).unwrap();
            assert!(off.level == Level::Info && off.fix.is_none() && !off.text.contains("выключит"), "{off:?}");
            assert!(look(pack(Kind::Pack, "New.zip", r#""min_format":69,"max_format":99"#, true), agreed).is_none());
            let data = look(pack(Kind::Datapack, "Old.zip", old, true), agreed).unwrap();
            assert!(data.level == Level::Warn && data.fix.is_none() && data.text.starts_with("Датапак"), "{data:?}");
        }
        // For this game too by its author's word, which this game does not read: told of only while it is on.
        let wide = |on: bool| Report { profile: crate::testkit::fabric_game(), pack_format: Some((15, 0)), items: vec![pack(Kind::Pack, "Wide.zip", r#""pack_format":16,"supported_formats":[15,46]"#, on)], ..Default::default() };
        let told = check(&wide(true), &HashMap::new()).0;
        assert!(told.len() == 1 && told[0].level == Level::Warn && told[0].text.contains("(формат 16–16, нужен 15)"), "{told:?}");
        assert!(check(&wide(false), &HashMap::new()).0.is_empty());
        // Written wrongly, though the game's number is within: said without the numbers.
        let wrong = look(pack(Kind::Pack, "Odd.zip", r#""min_format":15,"max_format":99"#, true), false).unwrap();
        assert!(wrong.level == Level::Warn && wrong.text.ends_with("выглядеть неправильно."), "{}", wrong.text);
        // A pack with the new fields alone is not in an old game's list at all: no button to keep it on.
        let new = pack(Kind::Pack, "New.zip", r#""min_format":69,"max_format":99"#, true);
        let r = Report { profile: crate::testkit::fabric_game(), pack_format: Some((34, 0)), items: vec![new], ..Default::default() };
        let new = check(&r, &HashMap::new()).0.remove(0);
        assert!(new.level == Level::Warn && new.fix.is_none(), "{new:?}");
    }

    /// Sentences with parts that come and go read as they did before the texts moved to scan.ftl.
    #[test]
    fn texts_with_parts() {
        let dep = |any: &[&str]| Dep { id: "c".into(), any: any.iter().map(|s| s.to_string()).collect() };
        let missing = |d: &Dep, search| {
            let (count, rule) = rule(d);
            t!("scan-dep-missing", name = "a", mod = &d.id, count = count, rule = rule, search = search)
        };
        assert_eq!(missing(&dep(&["*"]), "none"), "Для «a» нужен ещё один мод — «c», а его нет.");
        assert_eq!(
            missing(&dep(&[">=2", "<1"]), "failed"),
            "Для «a» нужен ещё один мод — «c» (версии >=2 или <1), а его нет. Найти его на Modrinth не получилось — поищи по названию."
        );
        let version = |installer| t!("scan-dep-version", name = "a", dep = "Fabric Loader", rule = ">=0.21", have = "0.20.1", installer = installer);
        assert_eq!(version("no"), "Для «a» нужна другая версия «Fabric Loader»: нужна >=0.21, а стоит 0.20.1.");
        assert_eq!(version("yes"), "Для «a» нужна другая версия «Fabric Loader»: нужна >=0.21, а стоит 0.20.1. Обнови Fabric Loader через его установщик.");
        let lacking = |state| t!("scan-world-lacking", place = "мире «Дом»", name = "X", state = state);
        assert_eq!(lacking("off"), "В мире «Дом» играли с модом «X», а сейчас он выключен. Если зайти туда без него, всё, что из него там есть, пропадёт навсегда.");
        assert!(lacking("missing").contains(", а сейчас его нет. Если"));
        let pictures = |n: usize| t!("scan-overlap", pack = "A", n = n, other = "B");
        for (n, word) in [(1, "картинку"), (3, "картинки"), (5, "картинок"), (11, "картинок"), (21, "картинку")] {
            assert_eq!(pictures(n), format!("«A» заменяет {n} {word} из «B». Это нормально — так паки и работают."));
        }
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        assert_eq!((p.label(), Profile { mc: "26.3".into(), ..Default::default() }.label()), ("26.3 — Fabric 0.20.1".into(), "26.3 — без модов".into()));
    }
}
