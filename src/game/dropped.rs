//! A .jar dropped onto the window: it is read and recognised on Modrinth, then the checks run as if it were already
//! in place (the same way the pre-update check works). A window tells what it is, whether it fits and what it lacks;
//! the file is then copied in as an ordinary change with a backup and undo. The player's own file stays where it
//! was. What is kept for it lives in `care::Care`.

use crate::App;
use crate::ui::icons::{self, Icon};
use crate::net;
use crate::game::scan;
use crate::apply::Fix;
use crate::game::model::{Issue, Item, Kind, Level, Local, Profile, Remote, Report};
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

/// A change that goes with a dropped file: a mod it needs, a newer loader, another mod to update or take out.
#[derive(Clone, Debug)]
struct Extra {
    text: String,
    fix: Fix,
    on: bool,
}

/// One dropped file, read, with what putting it in would do.
pub struct Dropped {
    item: Item,             // as read from the file, with what Modrinth knows about it
    state: State,
    problems: Vec<Issue>,   // what it would bring (errors and warnings there are not now)
    fixes: Vec<String>,     // problems there are now that it would solve
    notes: Vec<String>,
    how: How,
    hows: Vec<How>,         // the choices offered
    file_fix: Option<Fix>,
    alt: Option<(String, Fix)>, // the version for this game on Modrinth: its number, and how it comes
    extra: Vec<Extra>,
}

/// What dropping files onto the window would do. Nothing changes until the player says so.
pub struct Plan {
    files: Vec<Dropped>,
    together: Vec<Issue>, // problems the dropped files bring only together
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
    let mut l = Local { size: meta.len(), mtime: meta.modified().map_or(0, crate::time::secs), ..Default::default() };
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
    let mut plan = decide(read, r, online, &fitting, |ids| if online { net::modrinth::resolve(ids) } else { HashMap::new() });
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

/// The checks of `checks::check`, as if these files were in place (each instead of the file in the pair, if any); each
/// problem with what it is known by (`checks::same_as`).
fn simulate(r: &Report, adds: &[(Item, Option<PathBuf>)], found: &HashMap<String, (String, String)>) -> (Vec<(String, Issue)>, Vec<String>) {
    let mut sim = r.clone();
    sim.crashes.clear();
    sim.items.retain(|it| !adds.iter().any(|(_, old)| old.as_deref() == Some(it.path.as_path())));
    sim.items.extend(adds.iter().map(|(it, _)| it.clone()));
    super::amend::apply(&mut sim);
    scan::relations(&mut sim);
    let (list, missing) = checks::check(&sim, found);
    (list.into_iter().map(|i| (checks::same_as(&sim.items, &i), i)).collect(), missing)
}

/// `plan` without the network: whether Modrinth answered, `fitting` (sha1 -> the version for this game) and
/// `resolve` (missing mod ids -> Modrinth projects) are handed in.
fn decide(
    read: Vec<Result<Item, (PathBuf, String)>>,
    r: &Report,
    online: bool,
    fitting: &HashMap<String, Remote>,
    resolve: impl Fn(&[String]) -> HashMap<String, (String, String)>,
) -> Plan {
    let mut files = stand(read, r);
    let newer = outdone(&files);
    let together = check_each(&mut files, &newer, r, resolve);
    offer(&mut files, &newer, r, online, fitting);
    Plan { files: files.into_iter().map(|(d, _)| d).collect(), together, offline: false, no_loader: r.profile.loader.is_empty(), unchecked: None }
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

/// The checks, as if each file were in on its own, then all together: what each file would bring and solve, and
/// what its problems' own buttons would do. What is missing is looked up once. The problems the files bring only
/// together.
fn check_each(files: &mut [(Dropped, Option<PathBuf>)], newer: &[bool], r: &Report, resolve: impl Fn(&[String]) -> HashMap<String, (String, String)>) -> Vec<Issue> {
    let adds: Vec<Option<(Item, Option<PathBuf>)>> = files.iter().map(|(d, old)| d.ready().then(|| (d.item.clone(), old.clone()))).collect();
    let all: Vec<(Item, Option<PathBuf>)> = adds.iter().zip(newer).filter(|(_, n)| !**n).filter_map(|(a, _)| a.clone()).collect();
    let alone: Vec<Option<_>> = adds.iter().map(|a| a.as_ref().map(|add| simulate(r, std::slice::from_ref(add), &HashMap::new()))).collect();
    let both = (all.len() > 1).then(|| simulate(r, &all, &HashMap::new()));
    let mut missing: Vec<String> = alone.iter().flatten().chain(&both).flat_map(|(_, m)| m.iter().cloned()).collect();
    missing.sort();
    missing.dedup();
    let found = if missing.is_empty() { HashMap::new() } else { resolve(&missing) };
    // Nothing found to add: the checks would come out the same, so they are not run again.
    let again = !found.is_empty();
    let now: HashMap<String, &str> = r.issues.iter().filter(|i| i.level != Level::Info).map(|i| (checks::same_as(&r.items, i), i.text.as_str())).collect();
    let installed = |path: &Path| r.items.iter().any(|x| x.path == path);
    let mut by_one: HashSet<String> = HashSet::new();
    for (((d, old), add), first) in files.iter_mut().zip(&adds).zip(alone) {
        let Some(add) = add else { continue };
        let issues = match first {
            Some((issues, _)) if !again => issues,
            _ => simulate(r, std::slice::from_ref(add), &found).0,
        };
        let after: HashSet<&String> = issues.iter().map(|(k, _)| k).collect();
        d.fixes = now.iter().filter(|(k, _)| !after.contains(k)).map(|(_, t)| t.to_string()).collect();
        d.fixes.sort();
        let new: Vec<(String, Issue)> = issues.into_iter().filter(|(k, i)| i.level != Level::Info && !now.contains_key(k)).collect();
        by_one.extend(new.iter().map(|(k, _)| k.clone()));
        d.problems = new.into_iter().map(|(_, i)| i).collect();
        // What the problems' own buttons do, where that is about something already installed (never the player's
        // file, nor the copy it replaces): mods to download and a newer loader ticked, the rest left to choose.
        for i in &d.problems {
            let Some((text, fix)) = &i.fix else { continue };
            let on = match fix {
                Fix::Install { .. } | Fix::Loader { .. } => true,
                Fix::Update { old: o, .. } if installed(o) && old.as_ref() != Some(o) => true,
                Fix::Backup(o) | Fix::Toggle { path: o, .. } if installed(o) && old.as_ref() != Some(o) => false,
                _ => continue,
            };
            if !d.extra.iter().any(|e| &e.text == text) {
                d.extra.push(Extra { text: text.clone(), fix: fix.clone(), on });
            }
        }
    }
    match both {
        Some((issues, _)) => {
            let issues = if again { simulate(r, &all, &found).0 } else { issues };
            issues.into_iter().filter(|(k, i)| i.level != Level::Info && !now.contains_key(k) && !by_one.contains(k)).map(|(_, i)| i).collect()
        }
        None => Vec::new(),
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
        // A problem with no ticked fix stops the file from going in by itself.
        let ticked = |text: &str| d.extra.iter().any(|e| e.on && e.text == text);
        let blocking = d.problems.iter().any(|i| i.level == Level::Error && !i.fix.as_ref().is_some_and(|(t, _)| ticked(t)));
        d.hows = vec![How::File];
        if d.alt.is_some() {
            d.hows.push(How::Modrinth);
        }
        d.hows.push(How::Skip);
        d.how = match (&d.state, blocking, &d.alt) {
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
        Dropped { item, state, problems: Vec::new(), fixes: Vec::new(), notes: Vec::new(), how: How::Skip, hows: Vec::new(), file_fix: None, alt: None, extra: Vec::new() }
    }

    /// It can go in: it is read, and not the very file switched on already.
    fn ready(&self) -> bool {
        !matches!(self.state, State::Bad(_) | State::Have)
    }

    /// What goes into the batch for this file.
    fn chosen(&self) -> Vec<Fix> {
        match self.how {
            How::File => self.file_fix.iter().cloned().chain(self.extra.iter().filter(|e| e.on).map(|e| e.fix.clone())).collect(),
            How::Modrinth => self.alt.iter().map(|(_, f)| f.clone()).collect(),
            How::Skip => Vec::new(),
        }
    }
}

/// A dropped file's card: what it is, where it stands, what it would bring, and the choice.
fn drop_card(ui: &mut egui::Ui, d: &mut Dropped, game: &str) {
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
        if d.problems.is_empty() {
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Check, 16.0, GREEN);
                ui.label(RichText::new(t!("dropped-fits", game = game)).color(GREEN));
            });
        }
        // A problem that a ticked change below takes care of is not as bad.
        let solved = |i: &Issue| d.how == How::File && i.fix.as_ref().is_some_and(|(t, _)| d.extra.iter().any(|e| e.on && &e.text == t));
        for i in &d.problems {
            say(ui, if i.level == Level::Error && !solved(i) { *RED } else { *ORANGE }, &i.text);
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
                        How::Modrinth => t!("dropped-how-modrinth", version = d.alt.as_ref().map_or("", |(v, _)| v.as_str())),
                        How::Skip => t!("dropped-how-skip"),
                    };
                    ui.radio_value(&mut d.how, h, label);
                    ui.add_space(8.0);
                }
            });
        }
        if d.how == How::File && !d.extra.is_empty() {
            ui.add_space(2.0);
            ui.label(RichText::new(t!("dropped-also")).weak());
            for e in &mut d.extra {
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    tick(ui, &mut e.on, e.text.as_str());
                });
            }
        }
    });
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
        let screen = ctx.content_rect().height();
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
                    let room = (screen - 260.0).max(160.0);
                    egui::ScrollArea::vertical().max_height(room).show(ui, |ui| {
                        for d in &mut plan.files {
                            drop_card(ui, d, &game);
                        }
                        if !plan.together.is_empty() {
                            ui.add_space(4.0);
                            ui.label(RichText::new(t!("dropped-together")).strong());
                            for i in &plan.together {
                                point(ui, if i.level == Level::Error { RED } else { ORANGE }, i.text.as_str());
                            }
                        }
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
        let plan = decide(read, &r, true, &fitting, |ids| ids.iter().filter(|i| *i == "needed").map(|i| (i.clone(), ("NEED".to_string(), "Needed".to_string()))).collect());
        let f = |file: &str| plan.files.iter().find(|d| d.item.file == file).unwrap();

        // Fits, but needs another mod: it is found on Modrinth and ticked to come too.
        let d = f("fine.jar");
        assert_eq!((d.state.clone(), d.how), (State::New, How::File));
        assert!(d.problems.iter().any(|i| i.text.contains("«Needed»")), "{:?}", d.problems);
        assert!(matches!(d.extra.as_slice(), [Extra { fix: Fix::Install { project, .. }, on: true, .. }] if project == "NEED"), "{:?}", d.extra);
        assert!(matches!(&d.file_fix, Some(Fix::Foreign { pack, entry, old: None, .. }) if pack == &got && entry == "fine.jar"));
        let fixes = d.chosen();
        assert_eq!(fixes.len(), 2);
        // Made for another game version: the version for this game is offered instead.
        let d = f("oldgame.jar");
        assert!(d.problems.iter().any(|i| i.level == Level::Error), "{:?}", d.problems);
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
            let plan = decide(vec![Ok(read_jar(file, "fabric").unwrap())], &r, false, &HashMap::new(), |_| HashMap::new());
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
        let plan = decide(read, &r, false, &HashMap::new(), |_| HashMap::new());
        let f = |file: &str| plan.files.iter().find(|d| d.item.file == file).unwrap();
        assert_eq!((f("fine-1.2.jar").how, f("fine-1.1.jar").how), (How::File, How::Skip));
        assert!(!f("fine-1.1.jar").notes.is_empty());
        assert!(plan.together.is_empty(), "{:?}", plan.together.iter().map(|i| &i.text).collect::<Vec<_>>());
        assert!(matches!(&f("other.jar").state, State::Bad(why) if why.contains("other")), "{:?}", f("other.jar").state);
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
        assert!(d.problems.iter().any(|i| i.level == Level::Error && i.text.contains("другой версии игры")), "{:?}", d.problems);
        assert!(matches!(&d.alt, Some((_, Fix::Install { project, .. })) if project == &v.project));
        assert_eq!(d.how, How::Modrinth);
        assert!(!plan.offline);
        let _ = fs::remove_dir_all(&dir);
    }
}
