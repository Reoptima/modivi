//! A .jar dropped onto the window: it is read and recognised on Modrinth, then it is worked out what becomes of the game
//! with it, by the same reckoning as for a mod from the catalog (`install::study`). A window tells what it is, whether it fits and what it lacks;
//! the file is then copied in as an ordinary change with a backup and undo. The player's own file stays where it
//! was. What is kept for it lives in `care::Care`.

use crate::App;
use crate::ui::icons::{self, Icon};
use crate::net;
use crate::game::scan;
use crate::apply::Fix;
use crate::game::install;
use crate::game::model::{Item, Kind, Local, Profile, Remote, Report, loader_title};
use crate::game::together::{Ask, Coming, Doubt, Found, Lack, Read, Stop, Study, Up, Why};
use crate::net::modrinth::Peeked;
use crate::ui::*;
use crate::game::{checks, model};
use eframe::egui::{self, RichText};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// The window about dropped files: still reading them, or what they would do.
pub(crate) enum Stage {
    Reading(u64, usize),
    Ready(Plan),
}

/// What the player picks for a dropped file.
#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    File,     // copy this very file in (or switch on the same file already there)
    Off,      // the same, with the mod in its way switched off
    Modrinth, // download the version Modrinth has for this game instead
    Skip,
}

/// Where a dropped file stands against what is installed.
#[derive(Clone, Debug, PartialEq)]
enum State {
    Bad(String),      // cannot go in: not a mod, broken, an odd name
    Have,             // the very same file is in and switched on
    Off(PathBuf),     // the very same file is in, switched off
    New,              // nothing like it is in
    Replaces(String), // another version is in: this one goes in its place (its version)
    Same(String),     // the same version is in, another file
    Older(String),    // a newer version is in
}

/// What goes in with a dropped file, which does not go without it: a mod it needs, an update, a newer loader.
type Extra = (String, Fix);

/// The mod in the way of a file, where it can be switched off.
#[derive(Debug)]
struct InWay {
    name: String,
    worlds: Vec<String>, // with its things
    extra: Vec<Extra>,   // switching it off, and what comes then
    with: Vec<PathBuf>,
}

/// One dropped file, read, with what putting it in would do.
pub struct Dropped {
    item: Item,             // as read from the file, with what Modrinth knows about it
    state: State,
    path: PathBuf, // what the reckoning knows it by
    problems: Vec<String>,  // what keeps it out: none, and it fits
    doubt: bool,            // not all of it could be read, or not all that comes with it
    fixes: Vec<String>,     // problems there are now that it would solve
    notes: Vec<String>,
    how: How,
    hows: Vec<How>,         // the choices offered
    file_fix: Option<Fix>,
    alt: Option<(String, Fix)>, // the version for this game on Modrinth: its number, and how it comes
    extra: Vec<Extra>,
    with: Vec<PathBuf>, // the other dropped files it does not go in without
    off: Option<InWay>,
}

/// What dropping files onto the window would do. Nothing changes until the player says so.
pub struct Plan {
    files: Vec<Dropped>,
    offline: bool,
    no_loader: bool, // the game shown has no mod loader
    unchecked: Option<String>, // a file Modrinth does not know is to go in, and no antivirus will look at it first: why
}

/// While files are dragged over the window: the words for mods (None: what the app says for packs).
pub fn hover_text(files: &[egui::HoveredFile]) -> Option<String> {
    let jar = |f: &egui::HoveredFile| f.path.as_ref().and_then(|p| p.extension()).is_some_and(|e| e.eq_ignore_ascii_case("jar"));
    (!files.is_empty() && files.iter().all(jar)).then(|| t!("dropped-hover"))
}

/// A dropped jar as an item of the list: its own description, and its SHA-1 to ask Modrinth by.
fn read_jar(path: &Path, reader: &str) -> Result<Item, String> {
    let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    if !scan::plain_name(&file) || !file.to_lowercase().ends_with(".jar") {
        return Err(t!("dropped-odd-name"));
    }
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err(t!("dropped-broken"));
    }
    let mut l = Local { size: meta.len(), mtime: meta.modified().map_or(0, crate::time::secs), at: Some(path.to_path_buf()), ..Default::default() };
    scan::fill(path, Kind::Mod, &mut l, reader).map_err(|_| t!("dropped-broken"))?;
    if l.loaders.is_empty() {
        return Err(t!("dropped-not-mod"));
    }
    Ok(Item { kind: Kind::Mod, path: path.to_path_buf(), file, enabled: true, local: l, ..Default::default() })
}

/// Made for this game's loader and version, as far as the file says.
fn fits(it: &Item, p: &Profile) -> bool {
    let loader = p.loader.is_empty() || it.local.loaders.iter().any(|l| model::runs_on(l, &p.loader));
    loader && checks::fits_game(it, &p.mc) != Some(false)
}

/// Reads the dropped files and works out what putting them in would do. It asks Modrinth (a few requests for
/// all of them together), so run it off the UI thread.
pub fn plan(paths: Vec<PathBuf>, r: &Report) -> Plan {
    let p = &r.profile;
    let mut seen = HashSet::new();
    let read: Vec<Result<Item, (PathBuf, String)>> =
        paths.into_iter().filter(|x| seen.insert(x.clone())).map(|path| read_jar(&path, p.reader()).map_err(|e| (path, e))).collect();
    let mut items: Vec<Item> = read.iter().filter_map(|x| x.as_ref().ok().cloned()).collect();
    let online = !items.is_empty() && net::modrinth::lookup(&mut items, p, &r.channel).is_ok();
    let mut items = items.into_iter();
    let read: Vec<Result<Item, (PathBuf, String)>> = read.into_iter().map(|x| x.map(|_| items.next().unwrap_or_default())).collect();
    // A file made for another loader or game version: the version Modrinth has for this game (a request each,
    // only for these few).
    let fitting: HashMap<String, Remote> = if online && !p.loader.is_empty() {
        read.iter()
            .filter_map(|x| x.as_ref().ok())
            .filter(|it| !fits(it, p))
            .filter_map(|it| Some((it.local.sha1.clone(), net::modrinth::versions_only(&it.current.as_ref()?.project, Kind::Mod, p).ok()?.into_iter().next()?)))
            .collect()
    } else {
        HashMap::new()
    };
    let peeks = net::peeks::apart();
    let peek = |list: Vec<(PathBuf, Remote)>| if online { peeks.read_for(list, r, None) } else { Peeked::default() };
    let find = |lack| if online { net::modrinth::lacking(lack, p, &r.channel) } else { Vec::new() };
    let mut plan = decide(read, r, online, &fitting, peek, find);
    plan.offline = !online && plan.files.iter().any(|d| !matches!(d.state, State::Bad(_)));
    if plan.files.iter().any(|d| matches!(d.file_fix, Some(Fix::Foreign { .. }))) {
        plan.unchecked = match crate::os::antivirus() {
            Some(true) => None,
            Some(false) => Some(t!("dropped-unchecked")),
            None => Some(t!("windows-strange.antivirus-none")), // macOS and Linux: nothing to ask, so nothing is said to be off
        };
    }
    plan
}

/// Is `new` newer than `old` (the same mod)?
fn order(new: &Item, old: &Item) -> Option<Ordering> {
    crate::game::version::newer((new.current.as_ref(), &new.local.version), (old.current.as_ref(), &old.local.version), false)
}

/// The problems there are now that this file would solve.
fn solves(r: &Report, it: &Item, old: Option<&Path>) -> Vec<String> {
    let now = || r.issues.iter().filter(|i| i.warns());
    if now().next().is_none() {
        return Vec::new();
    }
    let mut sim = r.clone();
    sim.crashes.clear();
    sim.items.retain(|x| old != Some(x.path.as_path()));
    sim.items.push(it.clone());
    super::amend::apply(&mut sim);
    scan::relations(&mut sim);
    let after: HashSet<String> = checks::check(&sim, &HashMap::new()).0.iter().map(|i| checks::same_as(&sim.items, i)).collect();
    let mut out: Vec<String> = now().filter(|i| !after.contains(&checks::same_as(&r.items, i))).map(|i| i.text.clone()).collect();
    out.sort();
    out
}

/// `plan` without the network: whether Modrinth answered, `fitting` (sha1 -> the version for this game), and how updates
/// are read and lacking mods found are handed in.
fn decide(
    read: Vec<Result<Item, (PathBuf, String)>>,
    r: &Report,
    online: bool,
    fitting: &HashMap<String, Remote>,
    peek: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked,
    find: impl Fn(Vec<Lack>) -> Vec<Found>,
) -> Plan {
    let mut files = stand(read, r);
    let newer = outdone(&files);
    reckon(&mut files, &newer, r, online, peek, find);
    offer(&mut files, &newer, r, online, fitting);
    Plan { files: files.into_iter().map(|(d, _)| d).collect(), offline: false, no_loader: r.profile.loader.is_empty(), unchecked: None }
}

/// Is installed `x` the mod of dropped `it`: the same id inside, or the same project on Modrinth?
fn same_mod(x: &Item, it: &Item) -> bool {
    x.kind == Kind::Mod
        && ((!it.local.id.is_empty() && x.local.id == it.local.id) || it.current.as_ref().zip(x.current.as_ref()).is_some_and(|(a, b)| a.project == b.project))
}

/// Where each file stands against what is installed, and the installed file it would replace.
fn stand(read: Vec<Result<Item, (PathBuf, String)>>, r: &Report) -> Vec<(Dropped, Option<PathBuf>)> {
    let mut files = Vec::new();
    for x in read {
        let it = match x {
            Ok(it) => it,
            Err((path, why)) => {
                let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                let item = Item { kind: Kind::Mod, path, file, ..Default::default() };
                files.push((Dropped::new(item, State::Bad(why)), None));
                continue;
            }
        };
        if let Some(x) = r.items.iter().find(|x| x.kind == Kind::Mod && !x.local.sha1.is_empty() && x.local.sha1 == it.local.sha1) {
            let (state, old) = if x.enabled { (State::Have, None) } else { (State::Off(x.path.clone()), Some(x.path.clone())) };
            files.push((Dropped::new(it, state), old));
            continue;
        }
        let old = r.items.iter().filter(|x| same_mod(x, &it)).max_by_key(|x| x.enabled);
        // Another mod has this very file name: it would be put away to make room.
        let taken = |x: &Item| x.file == it.file || x.file.to_lowercase() == it.file.to_lowercase() && super::changes::same_file(&x.path, &x.path.with_file_name(&it.file));
        if let Some(x) = r.items.iter().find(|x| x.kind == Kind::Mod && taken(x) && !same_mod(x, &it)) {
            let why = t!("dropped-name-taken", name = x.name());
            files.push((Dropped::new(it, State::Bad(why)), None));
            continue;
        }
        let state = match old.map(|o| (o, order(&it, o))) {
            None => State::New,
            Some((o, Some(Ordering::Equal))) => State::Same(version_of(o).to_string()),
            Some((o, Some(Ordering::Less))) => State::Older(version_of(o).to_string()),
            Some((o, _)) => State::Replaces(version_of(o).to_string()),
        };
        files.push((Dropped::new(it, state), old.map(|o| o.path.clone())));
    }
    files
}

/// Several dropped files of one mod: only the newest goes in, the others would take the same place. True for a file
/// another dropped one goes in instead of.
fn outdone(files: &[(Dropped, Option<PathBuf>)]) -> Vec<bool> {
    files
        .iter()
        .enumerate()
        .map(|(i, (d, _))| {
            d.ready()
                && files.iter().enumerate().any(|(j, (o, _))| {
                    j != i && o.ready() && same_mod(&o.item, &d.item) && order(&o.item, &d.item).map_or(j < i, |c| c == Ordering::Greater || (c == Ordering::Equal && j < i))
                })
        })
        .collect()
}

/// What becomes of the game with these files in: those that would go in by themselves all together, each of the others
/// on its own. What a file does not go in without comes with it; what is in its way may be switched off.
fn reckon(files: &mut [(Dropped, Option<PathBuf>)], newer: &[bool], r: &Report, online: bool, peek: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked, find: impl Fn(Vec<Lack>) -> Vec<Found>) {
    let (mut all, mut each) = (Vec::new(), Vec::new());
    for (k, ((d, _), newer)) in files.iter().zip(newer).enumerate() {
        if d.ready() {
            if *newer || matches!(d.state, State::Same(_) | State::Older(_)) { each.push(vec![k]) } else { all.push(k) }
        }
    }
    let mut read = Read::default();
    for group in std::iter::once(all).chain(each).filter(|g| !g.is_empty()) {
        let mut ask = Ask::default();
        if online {
            ask.more = install::updates(&r.items).collect();
        }
        for &k in &group {
            let (d, old) = &files[k];
            let new = Remote { file: d.item.file.clone(), version: version_of(&d.item).to_string(), sha1: d.item.local.sha1.clone(), ..d.item.current.clone().unwrap_or_default() };
            match old.as_ref().filter(|o| r.items.iter().any(|x| x.enabled && x.path == **o)) {
                Some(o) => {
                    read.news.insert(o.clone(), Ok(d.item.local.clone()));
                    ask.more.retain(|(p, _)| p != o);
                    ask.asked.push((o.clone(), new));
                }
                None => ask.coming.push(Coming { new, read: Ok(d.item.local.clone()), title: d.item.name().to_string(), icon: icon_of(&d.item).to_string(), about: String::new(), by: Vec::new() }),
            }
        }
        let place = |k: usize| if ask.asked.iter().any(|(p, _)| Some(p) == files[k].1.as_ref()) { files[k].1.clone().unwrap_or_default() } else { PathBuf::from(&files[k].0.item.file) };
        let places: Vec<(usize, PathBuf)> = group.iter().map(|&k| (k, place(k))).collect();
        let (had, s, loader) = install::study(r, &ask, std::mem::take(&mut read), &peek, &find);
        read = had;
        let with = |s: &Study, u: &Up, loader: &Option<install::Loader>| -> (Vec<Extra>, Vec<PathBuf>) {
            let (mine, more): (Vec<&Up>, Vec<&Up>) = u.with.iter().filter_map(|p| s.up(p)).partition(|x| places.iter().any(|(_, p)| *p == x.path));
            let mut out: Vec<Extra> = more.into_iter().map(|x| come(r, x)).collect();
            if let Some(l) = loader.as_ref().filter(|l| l.on.contains(&u.path)) {
                out.push((t!("scan-fix-loader", loader = loader_title(&r.profile.loader), version = &l.version), l.fix.clone()));
            }
            (out, mine.into_iter().map(|x| x.path.clone()).collect())
        };
        for (k, path) in &places {
            let Some(u) = s.up(path) else { continue };
            let mut off = None;
            if u.why.is_some() && let Some(b) = s.blockers.iter().find(|b| !b.needed && b.frees.contains(path)) {
                let (had, s, loader) = install::study(r, &Ask { off: vec![b.who.path.clone()], ..ask.clone() }, std::mem::take(&mut read), &peek, &find);
                read = had;
                off = s.up(path).filter(|u| u.why.is_none()).map(|u| {
                    let (extra, with) = with(&s, u, &loader);
                    let at = r.items.iter().position(|it| it.path == b.who.path);
                    let worlds = at.and_then(|at| crate::world::mods::at_risk(r, &[at]).pop()).map(|(_, w)| w).unwrap_or_default();
                    let switch = (t!("main-change-off", name = &b.who.name), Fix::Toggle { kind: Kind::Mod, path: b.who.path.clone(), on: false });
                    InWay { name: b.who.name.clone(), worlds, extra: std::iter::once(switch).chain(extra).collect(), with }
                });
            }
            let (extra, with) = if u.why.is_none() { with(&s, u, &loader) } else { Default::default() };
            let (d, old) = &mut files[*k];
            if u.why.is_some() {
                // What it needs that cannot go in, and what is wrong with that one; not all that is wrong along the way.
                let needs = match &u.why {
                    Some(Why::Needs(w)) => s.up(&w.path).filter(|x| !x.stops.is_empty()).map(|x| (w, x)),
                    _ => None,
                };
                if let Some((w, x)) = needs {
                    d.problems.push(t!("updating-needs", what = if x.fresh.is_some() { "new" } else { "old" }, name = &w.name));
                }
                let own = |x: &&Stop| needs.is_none_or(|(w, _)| x.on.is_empty() || x.on.contains(&w.path));
                for x in needs.map_or(&u.stops, |(_, x)| &x.stops).iter().filter(own) {
                    if !d.problems.contains(&x.text) { d.problems.push(x.text.clone()) }
                }
            }
            d.path = path.clone();
            match &u.doubt {
                Some(Doubt::Uses(w)) => d.notes.push(t!("updating-uses", sure = 0, name = &w.name, version = &w.version)),
                Some(Doubt::Calls(text)) => d.notes.push(text.clone()),
                _ => {}
            }
            (d.doubt, d.extra, d.with, d.off) = (!matches!(u.doubt, None | Some(Doubt::Uses(_) | Doubt::Calls(_))), extra, with, off);
            d.fixes = solves(r, &d.item, old.as_deref());
        }
    }
}

/// What a file brings along, as a line with its change.
fn come(r: &Report, x: &Up) -> Extra {
    let new = x.new.clone();
    let to = format!("{}{}", new.version, tag(&new.channel));
    match &x.fresh {
        Some(f) => (t!("updating-new-line", name = &f.title, version = to), Fix::Get { kind: Kind::Mod, new }),
        None => {
            let it = r.items.iter().find(|it| it.path == x.path);
            let line = t!("main-update-line", name = it.map_or("", |it| it.name()), from = it.map_or("", version_of), to = to);
            (line, Fix::Update { kind: Kind::Mod, old: x.path.clone(), new })
        }
    }
}

/// What can be done with each file, and what is ticked at first.
fn offer(files: &mut [(Dropped, Option<PathBuf>)], newer: &[bool], r: &Report, online: bool, fitting: &HashMap<String, Remote>) {
    let have: Vec<String> = r.items.iter().filter_map(|it| it.current.as_ref().map(|c| c.project.clone())).collect();
    for ((d, old), &newer) in files.iter_mut().zip(newer) {
        let it = &d.item;
        if !d.ready() {
            continue;
        }
        if newer {
            d.notes.push(t!("dropped-twice"));
        }
        if it.current.is_none() && online {
            d.notes.push(t!("dropped-unknown"));
        }
        if it.local.env == "server" {
            d.notes.push(t!("dropped-server"));
        }
        let fitting = fitting.get(&it.local.sha1);
        if let (Some(u), None) = (&it.update, fitting) {
            d.notes.push(t!("dropped-newer-online", version = format!("{}{}", u.version, tag(&u.channel))));
        }
        d.file_fix = Some(match (&d.state, old.as_ref()) {
            (State::Off(path), _) => Fix::Toggle { kind: Kind::Mod, path: path.clone(), on: true },
            (_, old) => {
                let pack = it.path.parent().map(Path::to_path_buf).unwrap_or_default();
                let (entry, old) = (it.file.clone(), old.cloned());
                // A file Modrinth does not know: the antivirus looks at it before it goes in.
                if it.current.is_none() { Fix::Foreign { pack, entry, kind: Kind::Mod, old } } else { Fix::Extract { pack, entry, kind: Kind::Mod, old } }
            }
        });
        // Not when that very version is the one installed already.
        let installed_already = |v: &Remote| r.items.iter().any(|x| Some(&x.path) == old.as_ref() && x.current.as_ref().is_some_and(|c| c.version_id == v.version_id));
        d.alt = fitting.filter(|v| !matches!(d.state, State::Off(_)) && !installed_already(v)).map(|v| {
            let fix = match old {
                Some(o) => Fix::Update { kind: Kind::Mod, old: o.clone(), new: v.clone() },
                None => Fix::Install { project: v.project.clone(), kind: Kind::Mod, have: have.clone(), version: None },
            };
            (format!("{}{}", v.version, tag(&v.channel)), fix)
        });
        d.hows = vec![How::File];
        if d.off.is_some() {
            d.hows.push(How::Off);
        }
        if d.alt.is_some() {
            d.hows.push(How::Modrinth);
        }
        d.hows.push(How::Skip);
        d.how = match (&d.state, !d.problems.is_empty(), &d.alt) {
            (State::Same(_) | State::Older(_), _, _) => How::Skip,
            (_, false, _) => How::File,
            (_, true, Some(_)) => How::Modrinth,
            (_, true, None) => How::Skip,
        };
        if newer {
            d.how = How::Skip;
        }
    }
}

impl Dropped {
    fn new(item: Item, state: State) -> Dropped {
        Dropped { item, state, problems: Vec::new(), doubt: false, fixes: Vec::new(), notes: Vec::new(), how: How::Skip, hows: Vec::new(), file_fix: None, alt: None, extra: Vec::new(), with: Vec::new(), off: None, path: PathBuf::new() }
    }

    /// It can go in: it is read, and not the very file switched on already.
    fn ready(&self) -> bool {
        !matches!(self.state, State::Bad(_) | State::Have)
    }

    /// What comes with it as it is picked to go in.
    fn comes(&self) -> &[Extra] {
        match (self.how, &self.off) {
            (How::File, _) => &self.extra,
            (How::Off, Some(o)) => &o.extra,
            _ => &[],
        }
    }

    /// The other dropped files that have to go in for that.
    fn needs(&self) -> &[PathBuf] {
        match (self.how, &self.off) {
            (How::File, _) => &self.with,
            (How::Off, Some(o)) => &o.with,
            _ => &[],
        }
    }

    /// What goes into the batch for this file.
    fn chosen(&self) -> Vec<Fix> {
        match self.how {
            How::File | How::Off => self.comes().iter().map(|e| e.1.clone()).chain(self.file_fix.clone()).collect(),
            How::Modrinth => self.alt.iter().map(|(_, f)| f.clone()).collect(),
            How::Skip => Vec::new(),
        }
    }
}

/// `files[k]` was picked to go in or not: what it does not go in without goes with it, and none goes without what it needs.
fn tie(files: &mut [Dropped], k: usize) {
    if matches!(files[k].how, How::File | How::Off) {
        let with = files[k].needs().to_vec();
        files.iter_mut().filter(|d| d.how != How::File && with.contains(&d.path)).for_each(|d| d.how = How::File);
        return;
    }
    let gone = files[k].path.clone();
    files.iter_mut().filter(|d| d.needs().contains(&gone)).for_each(|d| d.how = How::Skip);
}

/// A dropped file's card: what it is, where it stands, what it would bring, and the choice.
fn drop_card(ui: &mut egui::Ui, d: &mut Dropped, game: &str) -> bool {
    let was = d.how;
    card(ui, |ui| {
        let it = &d.item;
        ui.horizontal_top(|ui| {
            let name = it.name().to_string();
            icon(ui, icon_of(it), &name, 44.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(egui::Label::new(RichText::new(&name).strong().size(17.0)).wrap()).tip(&it.file);
                let author = it.project.as_ref().map(|p| p.author.clone()).filter(|a| !a.is_empty()).or_else(|| it.local.authors.first().cloned());
                let version = version_of(it);
                let line = match (version.is_empty(), author) {
                    (false, Some(a)) => t!("dropped-by", version = version, author = &a),
                    (false, None) => t!("dropped-version", version = version),
                    (true, _) => it.file.clone(),
                };
                ui.label(RichText::new(line).small().weak());
                let about = about(it);
                if about != it.file {
                    ui.add(egui::Label::new(RichText::new(about).small().weak()).wrap());
                }
            });
        });
        ui.add_space(4.0);
        let say = |ui: &mut egui::Ui, color: egui::Color32, text: &str| {
            point(ui, color, RichText::new(text).color(color));
        };
        let plain_color = ui.visuals().text_color();
        match &d.state {
            State::Bad(why) => say(ui, *RED, why),
            State::Have => say(ui, *GREEN, &t!("dropped-have")),
            State::Off(_) => say(ui, plain_color, &t!("dropped-off")),
            State::Replaces(v) => say(ui, plain_color, &t!("dropped-replaces", version = v)),
            State::Same(v) => say(ui, *ORANGE, &t!("dropped-same", version = v)),
            State::Older(v) => say(ui, *ORANGE, &t!("dropped-older", version = v)),
            State::New => {}
        }
        if matches!(d.state, State::Bad(_) | State::Have) {
            return;
        }
        if d.problems.is_empty() && d.doubt {
            say(ui, *ORANGE, &t!("updating-parts"));
        } else if d.problems.is_empty() {
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Check, 16.0, GREEN);
                ui.label(RichText::new(t!("dropped-fits", game = game)).color(GREEN));
            });
        }
        // Red while it is picked to go in all the same.
        for text in &d.problems {
            say(ui, if d.how == How::File { *RED } else { *ORANGE }, &term::plain(text));
        }
        for f in &d.fixes {
            say(ui, *GREEN, &t!("dropped-fixes", problem = f));
        }
        for n in &d.notes {
            hint(ui, n);
        }
        if d.hows.len() > 1 {
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                for h in d.hows.clone() {
                    let label = match h {
                        How::File if matches!(d.state, State::Off(_)) => t!("dropped-how-on"),
                        How::File => t!("dropped-how-file"),
                        How::Off => t!("installing-off", name = d.off.as_ref().map_or("", |o| o.name.as_str())),
                        How::Modrinth => t!("dropped-how-modrinth", version = d.alt.as_ref().map_or("", |(v, _)| v.as_str())),
                        How::Skip => t!("dropped-how-skip"),
                    };
                    let r = ui.radio_value(&mut d.how, h, &label);
                    whose_for_reader(&r, &label, d.item.name());
                    ui.add_space(8.0);
                }
            });
        }
        if let Some(o) = d.off.as_ref().filter(|o| d.how == How::Off && !o.worlds.is_empty()) {
            say(ui, *ORANGE, &t!("main-worlds-risk", name = &o.name, place = crate::world::mods::place(&o.worlds)));
        }
        if !d.comes().is_empty() {
            ui.add_space(2.0);
            ui.label(RichText::new(t!("dropped-also")).weak());
            for (text, _) in d.comes() {
                point(ui, plain_color, text.as_str());
            }
        }
    });
    d.how != was
}

impl App {
    /// Mods dropped onto the window: read them and ask Modrinth in the background, then show what they would do.
    pub(crate) fn care_drop(&mut self, paths: Vec<PathBuf>) {
        self.care_sync();
        self.care.seq += 1;
        self.care.drop = Some(Stage::Reading(self.care.seq, paths.len()));
        self.care.queued = paths;
        self.care_start();
    }

    /// Starts reading the dropped files once there is a report to check them against.
    pub(crate) fn care_start(&mut self) {
        let Some(r) = self.report.as_ref().filter(|_| !self.care.queued.is_empty()) else { return };
        let (r, paths, seq) = (r.clone(), std::mem::take(&mut self.care.queued), self.care.seq);
        self.spawn(move || crate::Msg::Care(crate::game::care::Msg::Plan(seq, plan(paths, &r))));
    }

    pub(crate) fn drop_window(&mut self, ctx: &egui::Context) {
        let Some(drop) = &mut self.care.drop else { return };
        let game = self.report.as_ref().map(|r| r.profile.label()).unwrap_or_default();
        let mut answer: Option<bool> = None;
        let n = match &*drop {
            Stage::Reading(_, n) => *n,
            Stage::Ready(plan) => plan.files.len(),
        };
        let closed = dialog(ctx, "care-drop", 660.0, Some((Icon::Cube, *GREEN)), &t!("dropped-title", n = n), |ui| {
            ui.add_space(8.0);
            match drop {
                Stage::Reading(..) => {
                    ui.horizontal(|ui| {
                        crate::ui::spinner(ui);
                        ui.label(t!("dropped-reading"));
                    });
                    ui.add_space(8.0);
                    if ui.button(t!("common-cancel")).clicked() {
                        answer = Some(false);
                    }
                }
                Stage::Ready(plan) => {
                    if plan.no_loader {
                        banner(ui, ORANGE, &t!("dropped-careful"), &t!("dropped-no-loader"));
                    }
                    if plan.offline {
                        hint(ui, &t!("dropped-offline"));
                    }
                    if let Some(why) = &plan.unchecked {
                        hint(ui, why);
                    }
                    crate::ui::giving_way(ui, f32::INFINITY, |ui, room| {
                        egui::ScrollArea::vertical().max_height(room).roomy(ui, |ui| {
                            for k in 0..plan.files.len() {
                                if drop_card(ui, &mut plan.files[k], &game) {
                                    tie(&mut plan.files, k);
                                }
                            }
                        });
                    });
                    ui.add_space(6.0);
                    hint(ui, &t!("dropped-copy"));
                    ui.add_space(6.0);
                    let n = plan.files.iter().filter(|d| d.how != How::Skip).count();
                    if n == 0 && plan.files.iter().any(|d| d.hows.len() > 1) {
                        hint(ui, &t!("dropped-nothing")); // all of it skipped: say how to get the button back
                        ui.add_space(4.0);
                    }
                    ui.horizontal(|ui| {
                        // Nothing to put in (all of it is here already, or skipped): only «Закрыть».
                        if n > 0 {
                            let ok = primary(ui, true, &t!("dropped-ok", n = n), ACCENT);
                            if ok.clicked() {
                                answer = Some(true);
                            }
                        }
                        if ui.button(if n > 0 { t!("common-cancel") } else { t!("common-close") }).clicked() {
                            answer = Some(false);
                        }
                    });
                }
            }
        });
        if closed && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => {
                let mut fixes: Vec<Fix> = match self.care.drop.take() {
                    Some(Stage::Ready(plan)) => plan.files.iter().flat_map(Dropped::chosen).collect(),
                    _ => Vec::new(),
                };
                crate::each_once(&mut fixes);
                self.run(fixes);
            }
            Some(false) => {
                self.care.seq += 1;
                self.care.queued.clear();
                self.care.drop = None;
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A jar with a `fabric.mod.json`, written into `dir`.
    fn jar(dir: &Path, file: &str, meta: &str) -> PathBuf {
        let path = dir.join(file);
        crate::testkit::zip(&path, &[("fabric.mod.json", meta)]);
        path
    }

    fn item(file: &str, id: &str, ver: &str) -> Item {
        crate::testkit::item(file, crate::testkit::fabric(id, ver))
    }

    #[test]
    fn cancelled_drop_before_report_is_forgotten() {
        let ctx = egui::Context::default();
        let root = crate::testkit::game_folder("drop-cancel");
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.queue.pause();
        app.care_drop(vec![root.join("never-read.jar")]);
        assert!(!app.care.queued.is_empty());
        let mut win = crate::testkit::Window::new(&ctx, 1200.0, 800.0);
        win.settle(&mut app);
        win.draw_with(&mut app, vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        assert!(app.care.drop.is_none() && app.care.queued.is_empty());
    }

    /// Another mod's file has the dropped one's name in another case: on Windows it is the same name, and that mod would
    /// be put away to make room. Where these are two files, both fit.
    #[test]
    fn a_name_taken_in_another_case() {
        let mods = crate::testkit::temp("drop-case");
        fs::write(mods.join("Lib.jar"), "").unwrap();
        let there = Item { path: mods.join("Lib.jar"), ..item("Lib.jar", "one", "1.0") };
        let r = Report { items: vec![there], ..Default::default() };
        let files = stand(vec![Ok(item("lib.jar", "two", "1.0"))], &r);
        assert_eq!(matches!(files[0].0.state, State::Bad(_)), crate::testkit::one_case(&mods));
        assert!(matches!(stand(vec![Ok(item("Lib.jar", "two", "1.0"))], &r)[0].0.state, State::Bad(_)));
    }

    /// Dropped files: what each one is, where it stands, what it would bring, and what is ticked at first.
    #[test]
    fn dropped_files() {
        crate::i18n::set("ru");
        let dir = crate::testkit::temp("care-drop");
        let got = dir.join("downloads");
        let fine = jar(&got, "fine.jar", r#"{"schemaVersion":1,"id":"fine","name":"Fine","version":"1.0","depends":{"minecraft":"~26.3","needed":"*"}}"#);
        let old_game = jar(&got, "oldgame.jar", r#"{"schemaVersion":1,"id":"oldgame","version":"1.0","depends":{"minecraft":"1.20.1"}}"#);
        let newer = jar(&got, "kept-2.0.jar", r#"{"schemaVersion":1,"id":"kept","version":"2.0"}"#);
        let older = jar(&got, "older-0.5.jar", r#"{"schemaVersion":1,"id":"older","version":"0.5"}"#);
        let same = jar(&got, "same.jar", r#"{"schemaVersion":1,"id":"same","version":"1.0"}"#);
        let not_mod = got.join("notes.jar");
        fs::write(&not_mod, "not a zip").unwrap();
        crate::testkit::zip(&got.join("empty.jar"), &[("readme.txt", "")]);

        let mods = dir.join("game/mods");
        let installed = |file: &str, id: &str, ver: &str| Item { path: mods.join(file), ..item(file, id, ver) };
        let mut same_in = read_jar(&same, "fabric").unwrap();
        same_in.path = mods.join("same.jar");
        let r = Report { profile: crate::testkit::fabric_game(), items: vec![installed("kept-1.0.jar", "kept", "1.0"), installed("older-1.0.jar", "older", "1.0"), same_in], ..Default::default() };
        let read: Vec<Result<Item, (PathBuf, String)>> =
            [&fine, &old_game, &newer, &older, &same, &not_mod, &got.join("empty.jar")].iter().map(|p| read_jar(p, "fabric").map_err(|e| ((*p).clone(), e))).collect();
        let fit = Remote { project: "OG".into(), version: "2.0".into(), file: "oldgame-2.0.jar".into(), ..Default::default() };
        let mut old_game_item = read[1].as_ref().unwrap().clone();
        old_game_item.current = Some(Remote { project: "OG".into(), ..Default::default() });
        let mut read = read;
        read[1] = Ok(old_game_item);
        let fitting = HashMap::from([(read[1].as_ref().unwrap().local.sha1.clone(), fit)]);
        let plan = decide(read, &r, true, &fitting, |list| (list.into_iter().map(|(p, v)| (p, crate::testkit::fabric("needed", &v.version))).collect(), Vec::new()), |lack| {
            let options = vec![Remote { project: "NEED".into(), version: "3".into(), file: "needed-3.jar".into(), ..Default::default() }];
            lack.iter().filter(|l| l.id == "needed").map(|l| Found { id: l.id.clone(), project: "NEED".into(), title: "Needed".into(), sure: true, options: options.clone(), ..Default::default() }).collect()
        });
        let f = |file: &str| plan.files.iter().find(|d| d.item.file == file).unwrap();

        // Fits, but needs another mod: it is found on Modrinth and comes too.
        let d = f("fine.jar");
        assert_eq!((d.state.clone(), d.how), (State::New, How::File));
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        assert!(matches!(d.extra.as_slice(), [(_, Fix::Get { new, .. })] if new.project == "NEED"), "{:?}", d.extra);
        assert!(matches!(&d.file_fix, Some(Fix::Foreign { pack, entry, old: None, .. }) if pack == &got && entry == "fine.jar"));
        let fixes = d.chosen();
        assert_eq!(fixes.len(), 2);
        // Made for another game version: the version for this game is offered instead.
        let d = f("oldgame.jar");
        assert!(!d.problems.is_empty());
        assert_eq!(d.how, How::Modrinth);
        assert!(matches!(&d.alt, Some((v, Fix::Install { project, .. })) if v == "2.0" && project == "OG"));
        // A newer version than the one in: it goes in its place.
        let d = f("kept-2.0.jar");
        assert_eq!((d.state.clone(), d.how), (State::Replaces("1.0".into()), How::File));
        assert!(matches!(&d.file_fix, Some(Fix::Foreign { old: Some(o), .. }) if o == &mods.join("kept-1.0.jar")));
        // An older one: not ticked; the very same file: nothing to do; not mods: said so.
        assert_eq!((f("older-0.5.jar").state.clone(), f("older-0.5.jar").how), (State::Older("1.0".into()), How::Skip));
        assert_eq!((f("same.jar").state.clone(), f("same.jar").how), (State::Have, How::Skip));
        assert!(matches!(&f("notes.jar").state, State::Bad(why) if why.contains("не открывается")));
        assert!(matches!(&f("empty.jar").state, State::Bad(why) if why.contains("не мод")));
        assert!(!plan.no_loader);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A mod lacking already, told of with its name on Modrinth, is the same problem when a file is dropped without the
    /// internet: neither brought by the file nor solved by it. The file that brings that mod solves it.
    #[test]
    fn what_is_lacking_stays_what_it_was() {
        crate::i18n::set("ru");
        let dir = crate::testkit::temp("care-lacking");
        let any = jar(&dir, "any.jar", r#"{"schemaVersion":1,"id":"any","version":"1.0"}"#);
        let that = jar(&dir, "that.jar", r#"{"schemaVersion":1,"id":"needed","version":"1.0"}"#);
        let mut user = item("user.jar", "user", "1.0");
        user.local.depends = vec![model::Dep { id: "needed".into(), any: vec!["*".into()] }];
        let mut r = Report { profile: crate::testkit::fabric_game(), items: vec![user], ..Default::default() };
        scan::relations(&mut r);
        r.issues = checks::check(&r, &HashMap::from([("needed".to_string(), ("NEED".to_string(), "Needed".to_string()))])).0;
        for (file, solved) in [(&any, 0), (&that, 1)] {
            let plan = decide(vec![Ok(read_jar(file, "fabric").unwrap())], &r, false, &HashMap::new(), |_| Default::default(), |_| Vec::new());
            let d = &plan.files[0];
            assert_eq!((d.problems.len(), d.fixes.len()), (0, solved), "{:?} {:?}", d.problems, d.fixes);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// Two versions of one mod dropped together: only the newer goes in (both would take the place of the one
    /// installed). A file named as another mod's is not put in: that mod would be put away to make room.
    #[test]
    fn dropped_together() {
        crate::i18n::set("ru");
        let dir = crate::testkit::temp("care-together");
        let got = dir.join("downloads");
        let older = jar(&got, "fine-1.1.jar", r#"{"schemaVersion":1,"id":"fine","version":"1.1"}"#);
        let newer = jar(&got, "fine-1.2.jar", r#"{"schemaVersion":1,"id":"fine","version":"1.2"}"#);
        let named = jar(&got, "other.jar", r#"{"schemaVersion":1,"id":"fresh","version":"1.0"}"#);
        let mods = dir.join("game/mods");
        let installed = |file: &str, id: &str, ver: &str| Item { path: mods.join(file), ..item(file, id, ver) };
        let r = Report { profile: crate::testkit::fabric_game(), items: vec![installed("fine-1.0.jar", "fine", "1.0"), installed("other.jar", "other", "3.0")], ..Default::default() };
        let read = [&older, &newer, &named].iter().map(|p| read_jar(p, "fabric").map_err(|e| ((*p).clone(), e))).collect();
        let plan = decide(read, &r, false, &HashMap::new(), |_| Default::default(), |_| Vec::new());
        let f = |file: &str| plan.files.iter().find(|d| d.item.file == file).unwrap();
        assert_eq!((f("fine-1.2.jar").how, f("fine-1.1.jar").how), (How::File, How::Skip));
        assert!(!f("fine-1.1.jar").notes.is_empty());
        assert!(plan.files.iter().all(|d| d.problems.is_empty()));
        assert!(matches!(&f("other.jar").state, State::Bad(why) if why.contains("other")), "{:?}", f("other.jar").state);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Two dropped files of which one needs the other go in and stay out together. A mod in the way is offered to be
    /// switched off, and is not until the player picks that; an update a file needs comes with it.
    #[test]
    fn what_a_dropped_file_needs() {
        let dir = crate::testkit::temp("care-needs");
        let addon = jar(&dir, "addon.jar", r#"{"schemaVersion":1,"id":"addon","version":"1.0","depends":{"base":"*"}}"#);
        let base = jar(&dir, "base.jar", r#"{"schemaVersion":1,"id":"base","version":"1.0"}"#);
        let odd = jar(&dir, "odd.jar", r#"{"schemaVersion":1,"id":"odd","version":"1.0","breaks":{"voxel":"*"},"depends":{"lib":">=2"}}"#);
        let mods = dir.join("game/mods");
        let installed = |id: &str| Item { path: mods.join(format!("{id}.jar")), ..item(&format!("{id}.jar"), id, "1.0") };
        let mut lib = installed("lib");
        lib.update = Some(Remote { project: "LIB".into(), version: "2.0".into(), file: "lib-2.jar".into(), ..Default::default() });
        let r = Report { profile: crate::testkit::fabric_game(), items: vec![installed("voxel"), lib], ..Default::default() };
        let read = [&addon, &base, &odd].iter().map(|p| read_jar(p, "fabric").map_err(|e| ((*p).clone(), e))).collect();
        let peek = |list: Vec<(PathBuf, Remote)>| (list.into_iter().map(|(p, v)| (p, crate::testkit::fabric("lib", &v.version))).collect(), Vec::new());
        let mut plan = decide(read, &r, true, &HashMap::new(), peek, |_| Vec::new());
        let hows = |plan: &Plan| plan.files.iter().map(|d| d.how).collect::<Vec<_>>();
        assert_eq!(hows(&plan), [How::File, How::File, How::Skip]);
        assert!(plan.files[0].problems.is_empty() && plan.files[0].extra.is_empty(), "{:?}", plan.files[0].problems);
        plan.files[1].how = How::Skip;
        tie(&mut plan.files, 1);
        assert_eq!(hows(&plan), [How::Skip; 3]);
        plan.files[0].how = How::File;
        tie(&mut plan.files, 0);
        assert_eq!(hows(&plan), [How::File, How::File, How::Skip]);
        let d = &mut plan.files[2];
        assert!(d.problems.iter().any(|t| t.contains("voxel")), "{:?}", d.problems);
        d.how = How::Off;
        let fixes = d.chosen();
        assert!(matches!(&fixes[..], [Fix::Toggle { path, on: false, .. }, Fix::Update { new, .. }, Fix::Foreign { .. }] if path.ends_with("voxel.jar") && new.file == "lib-2.jar"), "{fixes:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Putting a dropped file in copies it: the player's file stays where it was; undone, the copy goes away.
    #[test]
    fn copy_keeps_the_players_file() {
        let dir = crate::testkit::temp("care-copy");
        let root = dir.join("game");
        let theirs = jar(&dir.join("downloads"), "fine.jar", r#"{"schemaVersion":1,"id":"fine","version":"1.0"}"#);
        jar(&root.join("mods"), "fine-0.9.jar", r#"{"schemaVersion":1,"id":"fine","version":"0.9"}"#);
        let fix = Fix::Extract { pack: dir.join("downloads"), entry: "fine.jar".into(), kind: Kind::Mod, old: Some(root.join("mods/fine-0.9.jar")) };
        let p = crate::testkit::fabric_game();
        let done = crate::apply::apply(&fix, &root, &p, "t", &Default::default()).unwrap();
        crate::game::changes::write_journal(&root, "t", &done.steps);
        assert!(theirs.is_file(), "the player's file stays");
        assert!(root.join("mods/fine.jar").is_file() && !root.join("mods/fine-0.9.jar").exists());
        crate::apply::apply(&Fix::Restore(crate::game::changes::backup_dir(&root).join("t")), &root, &p, "u", &Default::default()).unwrap();
        assert!(theirs.is_file() && root.join("mods/fine-0.9.jar").is_file() && !root.join("mods/fine.jar").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Real Modrinth, temp folder: Fabric API made for 1.20.1 dropped onto a 1.21.1 game. It is recognised, its
    /// problem is told, and the version for 1.21.1 is offered instead.
    #[test]
    #[ignore]
    fn drop_a_real_jar() {
        crate::i18n::set("ru");
        let dir = crate::testkit::temp("care-real");
        fs::create_dir_all(&dir).unwrap();
        let old = Profile { mc: "1.20.1".into(), loader: "fabric".into(), ..Default::default() };
        let v = net::modrinth::versions("fabric-api", Kind::Mod, &old).unwrap().remove(0);
        let path = dir.join(&v.file);
        fs::write(&path, net::fetch_bytes(&v.url, 64 << 20).unwrap()).unwrap();
        let r = Report { profile: Profile { mc: "1.21.1".into(), loader_ver: "0.16.0".into(), ..old }, online: Some(String::new()), ..Default::default() };
        let plan = plan(vec![path.clone(), path], &r);
        assert_eq!(plan.files.len(), 1, "the same file twice is read once");
        let d = &plan.files[0];
        assert!(d.item.current.is_some() && d.item.project.as_ref().is_some_and(|p| p.title == "Fabric API"));
        assert!(d.problems.iter().any(|t| t.contains("другой версии игры")), "{:?}", d.problems);
        assert!(matches!(&d.alt, Some((_, Fix::Install { project, .. })) if project == &v.project));
        assert_eq!(d.how, How::Modrinth);
        assert!(!plan.offline);
        let _ = fs::remove_dir_all(&dir);
    }
}
