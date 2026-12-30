//! Modivi — a small window that keeps the mods, resource packs and shaders of a regular Minecraft
//! installation in order (the official launcher, no separate instances). Written for people who are
//! not technical: plain words, one clear button per problem, and everything can be undone.
//!
//! This file holds the app's state, the frame (side menu, page, what is drawn over it) and the batches of changes;
//! `screens` draws the pages and the windows over them, `ui` the shared look.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
mod i18n; // first: its `t!` is used everywhere below
mod access;
mod apply;
mod fault;
mod game;
mod launcher;
mod matching;
mod mcp;
mod net;
mod no_window;
mod os;
mod own_crash;
mod own_server;
mod place;
mod queue;
mod screens;
mod sha256;
mod share;
mod stage;
mod start;
#[cfg(test)]
mod testkit;
mod time;
mod ui;
mod world;

use eframe::egui::{self, Button, Color32, RichText, vec2};
use apply::Fix;
use game::model::{Choice, Item, Kind, Level, Profile, Report};
use game::{care, changes, crash, model, options, prefs, scan};
use launcher::{others, quiz_view, starter_view};
use net::update_view;
use screens::dialogs::Confirm;
use screens::{catalog, crashes, dialogs, games, history, home, incoming, lists, mod_page, more, search, server, settings, setup, space, support, tour, updating, upgrade};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use ui::*;

enum Msg {
    Report(PathBuf, u64, Box<Report>, bool), // a game read: its folder, which reading (`ROUND`), and whether final (after Modrinth). Boxed: a report is big, the other messages small
    Queue(queue::Event),                     // a task of the queue: files coming, waiting, done
    Games(games::Played),                    // when the official launcher's versions were played, for «Какую игру показать»
    Page(mod_page::Msg), // a project's page, its versions with what changed in each, a file's versions
    Known(String, Result<Vec<net::Known>, String>),  // what the mods' authors know about a crash
    Crashes(PathBuf, u64, crash::Stamp, Vec<crash::Group>), // the crashes read again (`crash::Watch`): the game folder, the report `scans` they are for, the files read
    RollbackFailed(u64, String),
    Running(PathBuf, PathBuf, bool), // whether the game is open (`App::game_probe`): its folder, jar and answer
    Updates(u64, Box<(game::together::Read, game::together::Study, Option<game::install::Loader>)>), // which updates go in and which not, for their question
    Ahead(u64, Option<game::ahead::Count>), // which updates go in, counted before anyone asks
    Files(u64, bool), // after so many reports: whether the game's files changed since the last one
    Counted(game::ahead::Count),            // the same, by the question about all of them
    Log(String),
    Failed(String, String), // a failure's line for the log, and the error as it came, for its «Подробности»
    Upgrade(upgrade::Msg), // the newer game versions, and what is out for the one picked
    Wait(screens::wait::Came), // «Жду новую версию игры»: the day's answer
    Beside(screens::beside::Came), // «Поставить рядом»: what the old game has to take along
    Update(update_view::Event), // Modivi's own new version: found, downloaded, opened
    Search(catalog::Msg), // a page of the catalog, its categories, a mod checked before it goes in
    Finder(search::Built), // what the search window (Ctrl+K) looks through, made ready
    Care(care::Msg), // dropped mods read, similar mods found
    Incoming(incoming::Got), // files picked in the system's window or dropped, sorted by what they are
    Space(space::Event), // the disk counted («Место на диске»)
    History(history::Read), // «Что менял Modivi»: the batches read, then the room each takes
    Profiles(Vec<Profile>, usize, String), // after a new Fabric Loader was added: the versions, the task's now, and the task's before
    Quiz(quiz_view::Msg), // «Подобрать моды»: the loaders' numbers, what fits the game
    Sharing(share::view::Msg), // a pack to take, the window's picture, Wi-Fi news
    Friends(server::Event),                 // a friend's server answered; a world being given
    World(world::Msg),                      // the world's window: a world read, a region drawn, a trim done
    MoveWorlds(world::copies_move::Came),   // the worlds for the question before a move of the game, or its undo
    MoveLost(u64, Vec<String>),             // the worlds that undo cannot put back: their copies are deleted
    Tune(u64, settings::Target, Option<settings::Loaded>), // a mod's or a shader pack's settings, read
    Options(options::Msg),                            // options.txt read (the keys), mods for speed found
    Memory(setup::MemoryRead), // how much the launcher lets the game take, and the computer has
    Access(access::System),                           // the system's accessibility settings, read again
    Place(place::view::Event), // Modivi in the Start menu, and its file moved to a lasting place
    Own(own_server::view::Msg),                       // «Свой сервер»: a folder picked, the server read, its answer
    Ai(mcp::plan_view::Msg), // an AI app's plan found and worked out, one being connected
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Home, // «Моя игра»: can one play, what to do, the worlds
    Mods,
    Libraries, // shown under the mods, as "helpers"
    Packs,
    Shaders,
    Datapacks,
    Crashes,
    Upgrade,
    Catalog,
    More, // everything not needed every day
    Space, // «Место на диске», from «Ещё»
    Access, // «Специальные возможности», from «Ещё»
    Settings, // «Настройки», from «Ещё» and the gear at the top of the menu
    Share,    // «Поделиться сборкой», from «Ещё»
    Quiz,     // «Подобрать моды», from the first page, «Найти новое», «Ещё» and Ctrl+K
    OwnServer, // «Свой сервер», from «Ещё», «Поделиться сборкой» and Ctrl+K
}

/// The menu row a page belongs to: the four lists are one row («Мои моды»), the new game version is in «Ещё».
fn menu_of(tab: Tab) -> Tab {
    match tab {
        Tab::Mods | Tab::Libraries | Tab::Packs | Tab::Shaders | Tab::Datapacks => Tab::Mods,
        Tab::Upgrade | Tab::More | Tab::Space | Tab::Access | Tab::Settings | Tab::Share | Tab::OwnServer => Tab::More,
        Tab::Quiz => Tab::Catalog,
        t => t,
    }
}

struct App {
    // The game shown.
    root: PathBuf,                // its folder: the official launcher's (`prefs::main_root`) or another launcher's game's
    profiles: Vec<Profile>,       // the official launcher's versions
    sel: usize,
    games: Vec<others::Instance>, // other launchers' games
    game: Option<usize>,          // the one of them shown, else the official launcher's version `sel`
    play: Play,
    report: Option<Report>,
    scans: u64,     // reports made or changed so far: what is worked out from the report is kept until this changes
    reading: bool,  // the game shown is being read (not by a task: by the start, «Проверить снова», another game picked)
    fresh: u64,     // the reading (`ROUND`) the report shown is from: an older one that comes later is dropped
    // The changes: one task (a batch) at a time.
    queue: queue::Queue,
    log: Vec<String>,
    picker: games::Picker, // «Какую игру показать»
    // The pages.
    tab: Tab,
    home: home::Home,          // what the first page keeps between frames
    lists: lists::Lists,       // «Мои моды»: the list shown, its search, filter, order and ticks
    page: mod_page::Pages,     // a mod's page and what it loads
    known: crashes::Known,     // what the mods' authors know about each crash
    catalog: catalog::Catalog, // «Найти новое»
    upgrade: upgrade::Upgrade, // «Новая версия игры»: which mods are out for a newer game
    beside: screens::beside::Beside, // a newer game version put beside this one: its question, and what came of it
    wait: screens::wait::Waiting, // «Жду новую версию игры»: the mods waited for, and what of them is out
    space: space::Space,       // «Место на диске»: what takes room, what can be freed
    more: more::More,          // «Ещё»: where «Назад» of each page behind it goes
    tune: Option<settings::Tune>, // a mod's or a shader pack's own settings, over the page
    opts: options::Screens,    // the keys and "the game is slow", over the page
    // Over the page.
    finder: search::Finder,         // the search over everything (Ctrl+K)
    ask: dialogs::Ask,              // a question before a change
    ahead: screens::ahead::Ahead,   // the updates counted before anyone asks
    setup: setup::Setup,            // «Настройки» of Modivi: the language read, the game's memory
    history: history::History,      // «Что менял Modivi»: the batches, with their sizes
    viewer: Option<(Vec<(String, String)>, usize)>, // screenshots at full size
    toast: dialogs::Toasts,         // "done, undo" at the bottom
    menu_width: f32,              // how wide the side menu is now: a message is in the middle of what is left
    care: care::Care,               // dropped mods, pins, similar mods
    incoming: incoming::Incoming,   // files picked in the system's window, a picture pasted by the button
    sharing: share::view::Sharing,  // «Поделиться»: a pack as a file, a picture or over Wi-Fi, and taking one
    friends: server::Friends,       // «Игра с друзьями»: friends' servers, a world given with its mods
    world: world::WorldWin,         // a world's window: its map, players and trimming
    starter: starter_view::Starter, // a first start with mods, and what the launcher will start
    quiz: quiz_view::Quiz,          // «Подобрать моды»: the answers, what fits, the offer on the first page
    own: own_server::view::OwnServer, // «Свой сервер»: the server folders, the one shown with its mods and answer
    update: update_view::Update,    // Modivi's own new version
    place: place::view::Place,      // Modivi in the Start menu, and where its own file lies
    support: support::Support,      // a quiet way to support Modivi: the card on «Ещё», a rare note
    ai: mcp::plan_view::Ai,         // the player's AI apps: what they may do, and what one asks for
    own_crash: own_crash::view::OwnCrash, // Modivi closed last time because of an error of its own: one line on the first page
    tour: Option<tour::Tour>,
    learning: tour::Learning,
    spots: HashMap<&'static str, egui::Rect>, // where things are on screen, for the tour to point at
    // The window.
    look: ui::Look,                     // the theme and the text size
    waits: ui::Waits,                   // which kinds of deleting wait a few seconds before their button opens
    access: access::view::Access,       // «Специальные возможности»: what the system has on, what is picked, the welcome
    window: Option<(egui::Vec2, bool)>, // last size and "maximized", saved on exit
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
    ctx: egui::Context,
}

/// The game shown, for «Играть»: whether it is open (looked at every few seconds), how to open its launcher, and its
/// crashes as they come.
struct Play {
    running: bool,
    probed: f64,  // when it was last looked at
    asking: bool, // its answer is still coming (`App::game_probe`)
    launcher: Option<(PathBuf, Vec<String>)>,
    crashes: crash::Watch,
    untold: Option<String>, // a crash came while the window was behind: said when it is come back to
}

impl Play {
    fn new(launcher: Option<(PathBuf, Vec<String>)>) -> Play {
        Play { running: false, probed: -10.0, asking: false, launcher, crashes: Default::default(), untold: None } // looked at in the first frame
    }
}

fn main() -> eframe::Result {
    let given = start::Given::read(std::env::args_os().skip(1));
    let root = given.root.unwrap_or_else(game_dir);
    prefs::set_main(&root); // the settings are read from here, whichever game is shown
    if given.mcp {
        mcp::serve(&root); // before all that writes or opens a window
        return Ok(());
    }
    if !given.check {
        own_crash::watch(&root);
    }
    i18n::init(&root); // first: everything the program says is in the player's language
    if given.check {
        print_report(&root);
        return Ok(());
    }
    own_crash::words();
    // Before the settings are touched: they are the open window's.
    if !start::only(&root, &given.files) {
        return Ok(());
    }
    os::mark_open();
    #[cfg(windows)]
    let _barred = os::direct3d::bar_strangers();
    #[cfg(windows)]
    if given.direct3d
        && let Err(why) = os::direct3d::ready(&os::direct3d::folder(&root))
    {
        os::direct3d::answer(&why);
        return Ok(());
    }
    // Not in a Modivi opened again because its window had not: without the card chosen, or without OpenGL at all.
    let card = if given.again || given.direct3d { None } else { prefs::card_to_ask(&root) };
    if let Some(fast) = card {
        os::ask_card(fast); // before the window, whose OpenGL it is for
    }
    os::name_program();
    // The window opens as big as it was last time.
    let win = prefs::setting(&root, prefs::WINDOW);
    let size = |k: &str, min: f64| win[k].as_f64().filter(|v| (min..=20000.0).contains(v)).map(|v| v as f32);
    let (w, h) = (size("w", 900.0).unwrap_or(1280.0), size("h", 560.0).unwrap_or(820.0));
    // On macOS the app has its own icon, sharp at every size (`AppIcon.icns`); one given here would take its place in the Dock.
    let icon = if cfg!(target_os = "macos") { egui::IconData::default() } else { egui::IconData { rgba: app_icon::rgba(64), width: 64, height: 64 } };
    let viewport = egui::ViewportBuilder::default()
        .with_title("Modivi")
        .with_icon(icon)
        .with_inner_size([w, h])
        .with_min_inner_size([900.0, 560.0])
        .with_maximized(win["maximized"].as_bool().unwrap_or(false));
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    let folder = root.clone();
    let moved = given.moved.map(|from| (from, given.desktop));
    let closed = eframe::run_native("Modivi", opts, Box::new(|cc| Ok(Box::new(App::new(cc, root, given.files, moved)))));
    if let Err(e) = &closed {
        start::no_window(&folder, e, card.is_some());
    }
    closed
}

/// Where the official launcher keeps the game on each system.
fn game_dir() -> PathBuf {
    let var = |v: &str| std::env::var_os(v).map(PathBuf::from).unwrap_or_default();
    if cfg!(windows) {
        var("APPDATA").join(".minecraft")
    } else if cfg!(target_os = "macos") {
        var("HOME").join("Library/Application Support/minecraft")
    } else {
        // The launcher from Flatpak keeps the game in its own box.
        let usual = var("HOME").join(".minecraft");
        let flatpak = var("HOME").join(".var/app/com.mojang.Minecraft/.minecraft");
        if !usual.is_dir() && flatpak.is_dir() { flatpak } else { usual }
    }
}

/// `modivi --check [folder]` prints the same checks as text.
fn print_report(root: &Path) {
    let (profiles, sel) = scan::profiles(root);
    let p = profiles.get(sel).cloned().unwrap_or_default();
    scan::full_scan(root, &p, |r, done| {
        if !done {
            return;
        }
        let count = |t| r.items.iter().filter(|i| in_tab(t, i)).count();
        let known = r.items.iter().filter(|i| i.current.is_some()).count();
        let sep = t!("common-list-sep");
        println!("{}", t!("main-check-head", folder = root.display().to_string(), game = p.label(), ms = r.ms as u64));
        let (mods, libraries, packs, shaders, datapacks) = (count(Tab::Mods), count(Tab::Libraries), count(Tab::Packs), count(Tab::Shaders), count(Tab::Datapacks));
        println!("{}", t!("main-check-counts", mods = mods, libraries = libraries, packs = packs, shaders = shaders, datapacks = datapacks, known = known));
        if let Some(e) = r.online.as_deref().filter(|e| !e.is_empty()) {
            println!("{}", t!("main-check-offline", error = e));
        }
        // The first column is 8 letters wide, whatever the language.
        let levels = [t!("main-check-error"), t!("main-check-warning"), t!("main-check-info")];
        for i in &r.issues {
            let mut fix = i.fix.as_ref().map(|f| format!("  [{}]", f.0)).unwrap_or_default();
            if let Some(url) = &i.link {
                let page = match &i.site {
                    Some(s) => t!("main-check-site", loader = &s.loader, url = url),
                    None => t!("main-check-page", url = url),
                };
                fix.push_str(&format!("  [{page}]"));
            }
            println!("{:<8} {}{fix}", levels[i.level as usize], i.text);
        }
        for it in &r.items {
            if let Some(u) = &it.update {
                let bulk = if safe_update(it).is_some() { String::new() } else { format!("  ({})", t!("main-check-not-in-all")) };
                println!("{:<8} {}: {}{}{bulk}", t!("main-check-update"), it.name(), u.version, tag(&u.channel));
            }
        }
        for g in &r.crashes {
            let c = g.newest();
            let names: Vec<String> = c.suspects.iter().map(|s| if s.engine { format!("({})", s.name) } else { s.name.clone() }).collect();
            let back = if g.came_back { format!("  [{}]", t!("main-check-came-back")) } else { String::new() };
            let calm = if g.quiet() {
                let text = if c.source == crash::Source::Startup { t!("pages-crash-started") } else { t!("main-check-quiet", n = g.calm) };
                format!("  [{text}]{back}")
            } else { back };
            let on = c.target.as_ref().map(|t| format!(" | {} {} {}", t.what, t!("common-quote", text = &t.name), t.id)).unwrap_or_default();
            let suspects = t!("main-check-suspects", names = names.join(&sep));
            println!("{:<8} {} ×{} {} | {}{on} | {suspects}{calm}", t!("main-check-crash"), c.time, g.crashes.len(), c.title, c.error);
            if let Some(ch) = &g.changed {
                let list: Vec<String> = ch.list.iter().map(|c| format!("{} {}->{}", c.name, c.then.as_deref().unwrap_or("-"), c.now.as_deref().unwrap_or("-"))).collect();
                let changed = if list.is_empty() { t!("main-check-unchanged", game = &ch.calm) } else { t!("main-check-changed", game = &ch.calm, list = list.join(&sep)) };
                println!("         {changed}");
            }
            for a in crash::advice(g) {
                let button = if a.help.is_some() { format!("  [{}]", t!("main-check-button")) } else { String::new() };
                println!("         - {}{button}", a.text);
            }
        }
    });
}

fn in_tab(tab: Tab, it: &Item) -> bool {
    match tab {
        Tab::Mods => it.kind == Kind::Mod && !model::is_library(it),
        Tab::Libraries => model::is_library(it),
        Tab::Packs => it.kind == Kind::Pack,
        Tab::Shaders => it.kind == Kind::Shader,
        Tab::Datapacks => it.kind == Kind::Datapack,
        Tab::Home | Tab::Crashes | Tab::Upgrade | Tab::Catalog | Tab::More | Tab::Space | Tab::Access | Tab::Settings | Tab::Share | Tab::Quiz | Tab::OwnServer => false,
    }
}

/// The same as the page of a tab shows them: the libraries are under the mods.
fn on_page(tab: Tab, it: &Item) -> bool {
    in_tab(tab, it) || (tab == Tab::Mods && in_tab(Tab::Libraries, it))
}

fn is_list(tab: Tab) -> bool {
    matches!(tab, Tab::Mods | Tab::Libraries | Tab::Packs | Tab::Shaders | Tab::Datapacks)
}

/// What «Играть» opens: the official launcher, or the launcher another launcher's game belongs to.
fn launcher_of(p: Option<&Profile>) -> Option<(PathBuf, Vec<String>)> {
    match p {
        Some(p) if !p.official() => others::program(&p.launcher),
        _ => launcher::official::program(),
    }
}

/// Which of the launcher's versions `list` is shown after a task for `p`. `came`: the game and version of a loader that
/// went in: into `p`'s own file, or as a new version made for it. One that did not go in changes nothing, even where
/// another version has the same loader. `last`: the one the launcher used last, when `p` is gone.
fn shown_after(list: &[Profile], last: usize, p: &Profile, came: Option<&(String, String)>) -> usize {
    let own = list.iter().position(|x| x.id == p.id);
    let fits = |x: &Profile| came.is_some_and(|(mc, ver)| &x.mc == mc && x.loader == p.loader && &x.loader_ver == ver);
    own.filter(|&i| fits(&list[i])).or_else(|| list.iter().position(fits)).or(own).unwrap_or(last)
}

/// The official launcher's version picked once its versions are read again after a task (`before`: the versions so far,
/// `was`: the task's version before, `sel`: its version now): the task's new one if the one picked was the task's or
/// the task brought it (a first start with mods), else the one picked as it was (another game may be shown meanwhile,
/// and it does not change by itself).
fn follow(list: &[Profile], before: &[Profile], picked: Option<&str>, was: &str, sel: usize) -> usize {
    let brought = !before.iter().any(|p| p.id == was) && list.get(sel).is_some_and(|p| p.id == was);
    match picked {
        Some(id) if id != was && !brought => list.iter().position(|p| p.id == id).unwrap_or(sel),
        _ => sel,
    }
}

/// Which reading of a game this is, counted as each one starts: a report from an earlier reading that comes after a
/// later one (a task's check and «Проверить снова» at once) is dropped.
static ROUND: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn round() -> u64 {
    ROUND.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The question when changes are for a server that is running: «Проверить снова» asks again, once it is stopped.
fn running_ask(s: &own_server::Server) -> Confirm {
    Confirm {
        title: t!("own_server-running", name = s.name()),
        ok: t!("own_server-running.ok"),
        notes: vec![t!("own_server-running.note")],
        at: Some(s.clone()),
        ..Default::default()
    }
}

fn update_fix(it: &Item) -> Option<Fix> {
    it.update.as_ref().map(|u| Fix::Update { kind: it.kind, old: it.path.clone(), new: u.clone() })
}

/// "Update all" skips files that are switched off. Which channels count is a setting (see `Report::channel`).
fn safe_update(it: &Item) -> Option<Fix> {
    it.enabled.then(|| update_fix(it))?
}

/// One change of a batch in a line of its question, by the names the list knows. What has no line of its own is said
/// as its problem's button says it («Скачать «Balm»»).
/// Each change once: two problems of one mod may both switch it off, and a second time would fail; two may both update
/// one library, and the two downloads would share its `.part`.
fn each_once(fixes: &mut Vec<Fix>) {
    let mut once = Vec::with_capacity(fixes.len());
    fixes.retain(|f| if once.contains(f) { false } else { once.push(f.clone()); true });
}

/// What a change is, for its batch's line in «Что менял Modivi» (`changes::Said`): what it is about, the versions before
/// and after, the problem it mends (the one whose button it is). Worked out as it is asked, while the report shows how
/// things are. An undo is told by what it undoes, turned round.
fn said_of(r: &Report, root: &Path, f: &Fix, keys: Option<&crate::game::keys::Found>) -> Vec<changes::Said> {
    use changes::Said;
    let find = |p: &PathBuf| r.items.iter().find(|it| &it.path == p);
    let why = r.issues.iter().find(|i| i.fix.as_ref().is_some_and(|(_, g)| g == f)).map(|i| i.text.clone()).unwrap_or_default();
    let said = |name: String, from: String, to: String| Said { name, from, to, why: why.clone(), ..Default::default() };
    let of = |it: &Item, to: &str| said(it.name().to_string(), version_of(it).to_string(), to.to_string());
    match f {
        Fix::Update { old, new, .. } => find(old).map(|it| of(it, &new.version)).into_iter().collect(),
        Fix::Rollback(req) => vec![said(req.name.clone(), req.from.clone(), req.new.version.clone())],
        // A folder inside `mods`, a stray file: no mod of the report, so by its own name.
        Fix::Backup(path) if find(path).is_none() && !why.is_empty() => vec![said(path.file_name().unwrap_or_default().to_string_lossy().into_owned(), String::new(), String::new())],
        Fix::Toggle { path, .. } | Fix::Backup(path) | Fix::Disable(path) => find(path).map(|it| of(it, "")).into_iter().collect(),
        Fix::Install { project, .. } => {
            let name = r.items.iter().find_map(|it| it.current.as_ref().filter(|c| &c.project == project).map(|_| it.name().to_string())).unwrap_or_default();
            (!name.is_empty()).then(|| said(name, String::new(), String::new())).into_iter().collect()
        }
        Fix::Loader { version, mc } => {
            let game = (*mc != r.profile.mc).then(|| said("Minecraft".into(), r.profile.mc.clone(), mc.clone()));
            game.into_iter().chain([said(model::loader_title(&r.profile.loader), r.profile.loader_ver.clone(), version.clone())]).collect()
        }
        Fix::Memory { gb, .. } => {
            let from = launcher::official::memory(root, &r.profile).map(|mb| (mb / 1024).to_string()).unwrap_or_default();
            vec![said(String::new(), from, gb.to_string())]
        }
        // A settings file: what the editor (or the problem) said of it, with the problem it mends.
        Fix::Write { said: what, .. } => what.iter().map(|s| Said { why: if s.why.is_empty() { why.clone() } else { s.why.clone() }, ..s.clone() }).collect(),
        // The game's own settings: each value as it is now and as it becomes; a key binding by its action and keys, as
        // the window of keys names them.
        Fix::Options(set) => {
            let text = options::read(root).unwrap_or_default();
            set.iter().map(|(k, v)| {
                let was = options::get(&text, k).unwrap_or_default();
                let (setting, from, to) = match (k.strip_prefix("key_"), keys) {
                    (Some(action), Some(f)) => {
                        let key = |s: &str| { let (key, modifier) = s.split_once(':').unwrap_or((s, "")); f.key_name(key, modifier) };
                        (f.name(action), key(was), key(v))
                    }
                    _ => (screens::history::option_name(k), was.to_string(), v.clone()),
                };
                Said { setting, from, to, why: why.clone(), ..Default::default() }
            }).collect()
        }
        Fix::Restore(batch) => changes::batch(batch).map(|b| b.said).unwrap_or_default().into_iter().map(|s| Said { from: s.to, to: s.from, why: String::new(), ..s }).collect(),
        _ => Vec::new(),
    }
}

/// A copy made for another change is not a change of its own in the toast.
fn report_success(f: &Fix, fixes: &[Fix]) -> bool {
    !matches!(f, Fix::CopyWorld { .. }) || fixes.iter().all(|f| matches!(f, Fix::CopyWorld { .. }))
}

/// Files that will no longer supply their mods to the game.
fn leaving(r: &Report, fixes: &[Fix]) -> Vec<usize> {
    let find = |p: &PathBuf| r.items.iter().position(|it| &it.path == p);
    fixes
        .iter()
        .filter_map(|f| match f {
            Fix::Toggle { path, on: false, .. } | Fix::Backup(path) => find(path),
            _ => None,
        })
        .collect()
}

/// Files going away, what needs them, and the worlds to offer to copy.
fn warnings(r: &Report, fixes: &[Fix]) -> (Vec<usize>, Vec<String>, Vec<world::mods::World>) {
    let leaving = leaving(r, fixes);
    let mut warn: Vec<String> = queue::needed(r, fixes)
        .into_iter()
        .map(|(i, users)| t!("main-needed-by", name = r.items[i].name(), users = short_list(&users.iter().map(|&j| r.items[j].name()).collect::<Vec<_>>(), 6)))
        .collect();
    let (lines, worlds) = world::mods::losses(r, &leaving, &[]);
    warn.extend(lines);
    (leaving, warn, worlds)
}

impl queue::Title {
    fn text(&self) -> String {
        match self {
            Self::Remove(name, file) => t!("main-change-remove", name = name, file = file),
            Self::Toggle(name, true) => t!("main-change-on", name = name),
            Self::Toggle(name, false) => t!("main-change-off", name = name),
            Self::Rollback(name, from, to) => t!("main-update-line", name = name, from = from, to = to),
            Self::Update(name, version, channel) => t!("main-change-update", name = name, to = format!("{version}{}", tag(channel))),
            Self::Options(true) => t!("main-task-distance"),
            Self::Options(false) => t!("main-task-key"),
            Self::Config(file) => t!("main-change-config", file = file),
            Self::Install(name) => t!("main-task-install", name = name),
            Self::NewGame(name) => t!("main-task-new-install", name = name),
            Self::Move(mc) => t!("main-task-move", mc = mc),
            Self::CopyWorld(name) => t!("main-task-copy-world", name = name),
            Self::WorldBack(name) => t!("main-task-world-back", name = name),
            Self::Installs(n) => t!("main-task-installs", n = *n),
            Self::Updates(n) => t!("main-task-updates", n = *n),
            Self::Changes(n) => t!("main-task-changes", n = *n),
            Self::Undo => t!("main-task-undo"),
            Self::Caption(lang, label, fallback) => if *lang == crate::i18n::current() { label.clone() } else { fallback.text() },
            Self::Other => t!("main-change-other"),
        }
    }
}

impl queue::Reason {
    fn text(&self) -> String {
        match self {
            Self::None => String::new(),
            Self::Undo(n) => t!("main-why-undo-before", n = *n),
            Self::Copies => t!("main-why-copies-before"),
            Self::Version(was, now) => t!("main-why-version", was = was, now = now),
            Self::Needed(name, users) => t!("main-why-needed", name = name, users = short_list(&users.iter().map(String::as_str).collect::<Vec<_>>(), 6)),
        }
    }
}

fn change_title(r: &Report, root: &Path, f: &Fix) -> queue::Title {
    use queue::Title;
    let name = |p: &PathBuf| r.items.iter().find(|it| &it.path == p).map_or_else(|| changes::name(p), |it| it.name().to_string());
    match f {
        Fix::Backup(p) => Title::Remove(name(p), changes::name(p)),
        Fix::Toggle { path, on, .. } => Title::Toggle(name(path), *on),
        Fix::Enable(req) => Title::Toggle(name(&req.path), true),
        Fix::Rollback(req) => Title::Rollback(req.name.clone(), req.from.clone(), req.new.version.clone()),
        Fix::Update { old, new, .. } => Title::Update(name(old), new.version.clone(), new.channel.clone()),
        Fix::Options(values) => Title::Options(values.iter().any(|(k, _)| matches!(k.as_str(), "renderDistance" | "simulationDistance"))),
        Fix::Write { path, .. } => Title::Config(path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")),
        Fix::CopyWorld { world } => Title::CopyWorld(world_name(r, world)),
        Fix::WorldBack { world, .. } => Title::WorldBack(world_name(r, world)),
        _ => {
            let fallback = match f {
                Fix::Install { kind, .. } => unnamed(*kind),
                _ => Title::Other,
            };
            match r.issues.iter().find_map(|i| i.fix.as_ref().filter(|(_, g)| g == f)) {
                Some((button, _)) => Title::Caption(crate::i18n::current(), button.clone(), Box::new(fallback)),
                None => Title::Other,
            }
        }
    }
}

/// The world in folder `dir` of `saves`, by its name in the game.
fn world_name(r: &Report, dir: &str) -> String {
    r.worlds.iter().find(|w| w.name == dir).map_or(dir, |w| w.shown()).to_string()
}

/// An install whose project has no name here: never Modrinth's id for it.
fn unnamed(kind: Kind) -> queue::Title {
    if kind == Kind::Mod { queue::Title::Installs(1) } else { queue::Title::Changes(1) }
}

fn change_line(r: &Report, root: &Path, f: &Fix) -> String {
    change_title(r, root, f).text()
}

impl App {
    fn new(cc: &eframe::CreationContext, root: PathBuf, files: Vec<PathBuf>, moved: Option<(PathBuf, bool)>) -> Self {
        os::card_asked();
        #[cfg(windows)]
        os::direct3d::opened();
        os::catch_quit();
        let ctx = cc.egui_ctx.clone();
        let come = move || {
            for forward in [egui::ViewportCommand::Minimized(false), egui::ViewportCommand::Focus] {
                ctx.send_viewport_cmd(forward);
            }
            ctx.request_repaint();
        };
        let home = root.clone();
        std::thread::spawn(move || launcher::fresh::sweep_all(&home));
        let mut app = App::before_check(&cc.egui_ctx, root.clone());
        start::listen(&root, come, app.ai.bell(&cc.egui_ctx));
        app.ai_listens();
        // The launcher selected at startup can have its own options.txt.
        if app.game.is_some() {
            let before = i18n::current();
            let selected = i18n::init(&app.root);
            if selected != before {
                i18n::fonts(&cc.egui_ctx, selected);
            }
        }
        app.setup.card = cc.gl.as_ref().map(|gl| os::card(gl)).unwrap_or_default();
        own_crash::card(&app.setup.card);
        app.incoming.given = files;
        app.place.moved_from(moved);
        if let (Some(gl), Some(get)) = (&cc.gl, &cc.get_proc_address) {
            os::find_clip_control(gl, &**get); // the 3D view's depth, exact far away
        }
        app.run(Vec::new());
        app
    }

    /// The window's state for the game in `root`, before its first check.
    fn before_check(egui_ctx: &egui::Context, root: PathBuf) -> Self {
        crate::i18n::fonts(egui_ctx, crate::i18n::current());
        ui::setup(egui_ctx);
        images::WebImages::install(egui_ctx, prefs::shared(&root).join("icons"));
        let (profiles, sel) = scan::profiles(&root);
        let games = launcher::games(&root);
        let unmade = launcher::fresh::unmade(&root);
        let starter = starter_view::Starter::load(&root);
        // The game shown last time. At first the official launcher's; without it, the other launcher's played last.
        let game = match prefs::setting(&root, prefs::GAME).as_str() {
            Some(dir) => games.iter().position(|g| g.dir == Path::new(dir)),
            None => (profiles.is_empty() && !games.is_empty()).then_some(0),
        };
        let root = game.map_or(root, |k| games[k].dir.clone());
        let launcher = launcher_of(game.map_or(profiles.get(sel), |k| Some(&games[k].profile)));
        let (tx, rx) = mpsc::channel();
        let ctx = egui_ctx.clone();
        let support = support::Support::start(&root);
        let place = place::view::Place::start(&root, support.returning());
        let own_crash = own_crash::view::OwnCrash::start(&root);
        let ai = mcp::plan_view::Ai::load(&root);
        let update = update_view::Update::start(&root);
        let learning = tour::Learning::load(&root);
        let tour = (prefs::setting(&root, prefs::TOUR).is_null() && !learning.paused()).then(tour::Tour::new); // opens by itself once
        let big = prefs::setting(&root, prefs::PRECHECK_BIG).as_bool().unwrap_or(false);
        let precheck = prefs::setting(&root, prefs::PRECHECK).as_bool().unwrap_or(true); // 0.1-1 MB a mod, a few MB for the biggest: worth it
        crate::net::set_auto(prefs::setting(&root, prefs::PARTS).as_bool().unwrap_or(true));
        let look = ui::Look::load(&root);
        let waits = ui::Waits::load(&root);
        let access = access::view::Access::load(&root, look.text);
        access.put(egui_ctx);
        look.apply(egui_ctx, access.system.text_step()); // before the first frame: its letters go into the font texture at their size
        let left = queue::left(&root); // work Modivi did not finish last time: the history knows all of it only then
        let last = changes::newest(&root).map(|b| (b, 0.0));
        let known = crashes::Known::load(&root);
        App {
            root,
            profiles,
            sel,
            games,
            game,
            report: None,
            scans: 0,
            home: home::Home { last, ..Default::default() },
            reading: false,
            fresh: 0,
            queue: { let mut q = queue::Queue::new(left); q.unmade = unmade; q },
            picker: Default::default(),
            log: Vec::new(),
            tab: Tab::Home,
            lists: Default::default(),
            finder: Default::default(),
            care: care::Care::default(),
            incoming: incoming::Incoming::default(),
            page: Default::default(),
            viewer: None,
            ask: dialogs::Ask { precheck, ..Default::default() },
            ahead: screens::ahead::Ahead::new(big),
            history: Default::default(),
            sharing: Default::default(),
            friends: Default::default(),
            world: Default::default(),
            tune: None,
            opts: Default::default(),
            upgrade: Default::default(),
            beside: Default::default(),
            wait: Default::default(),
            play: Play::new(launcher),
            catalog: Default::default(),
            setup: Default::default(),
            starter,
            quiz: Default::default(),
            own: Default::default(),
            space: Default::default(),
            more: Default::default(),
            spots: HashMap::new(),
            tour,
            learning,
            window: None,
            toast: Default::default(),
            menu_width: ui::MENU_WIDE,
            update,
            look,
            waits,
            access,
            known,
            place,
            support,
            own_crash,
            ai,
            tx,
            rx,
            ctx,
        }
    }

    /// The game shown: its version and loader, and whose it is.
    fn profile(&self) -> Option<&Profile> {
        match self.game {
            Some(k) => self.games.get(k).map(|g| &g.profile),
            None => self.profiles.get(self.sel),
        }
    }

    /// Shows another game: the official launcher's (None; its version is `sel`) or another launcher's. Everything
    /// read from the one before is let go, and the new one is checked.
    fn switch_game(&mut self, game: Option<usize>) {
        let game = game.filter(|&k| k < self.games.len());
        self.game = game;
        self.root = game.map_or_else(prefs::main_root, |k| self.games[k].dir.clone());
        let saved = game.map_or(serde_json::Value::Null, |k| self.games[k].dir.to_string_lossy().into());
        prefs::save_setting(&self.root, prefs::GAME, saved);
        self.play = Play::new(launcher_of(self.profile()));
        self.close_page();
        self.report = None;
        self.lists.checked.clear();
        self.home.notes = Default::default();
        self.tune = None;
        self.opts = Default::default(); // another game: another options.txt
        self.page.versions_of = None;
        self.page.going = None;
        self.reset_upgrade();
        self.page.forget_news(); // another game has other versions of the mods
        (self.queue.left, self.fresh) = (queue::left(&self.root), 0);
        self.home = home::Home { last: changes::newest(&self.root).map(|b| (b, 0.0)), ..Default::default() };
        self.lan_game_shown();
        self.catalog.game_changed();
        self.run(Vec::new());
    }

    /// Sends the window a message from any thread; the window wakes up to show it.
    fn sender(&self) -> impl Fn(Msg) + Clone + Send + Sync + 'static {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        move |m| {
            let _ = tx.send(m);
            ctx.request_repaint();
        }
    }

    /// Runs `job` off the UI thread and delivers its message.
    fn spawn(&self, job: impl FnOnce() -> Msg + Send + 'static) {
        let send = self.sender();
        std::thread::spawn(move || send(job()));
    }

    /// Puts fixes for the game shown in the queue; no fixes: reads the game again.
    fn run(&mut self, fixes: Vec<Fix>) {
        self.run_at(None, fixes);
    }

    /// Puts fixes for the game shown (`at` None) or for a server's folder («Свой сервер») in the queue. A running server
    /// is asked about first (`own_held`); an open game is not: the task waits until it is closed. No fixes: the game is
    /// read again.
    fn run_at(&mut self, at: Option<own_server::Server>, fixes: Vec<Fix>) {
        if fixes.is_empty() {
            return self.check();
        }
        if fixes.len() > 1 && fixes.iter().any(|f| matches!(f, Fix::Rollback(_))) {
            let (back, rest): (Vec<_>, Vec<_>) = fixes.into_iter().partition(|f| matches!(f, Fix::Rollback(_)));
            // Worlds are copied before an older version comes: with no copy it does not.
            if at.is_none() && !rest.is_empty() && rest.iter().all(|f| matches!(f, Fix::CopyWorld { .. })) {
                let game = self.game_at(None, &rest);
                let copies = self.enqueue_as(game.clone(), rest, None, None);
                for f in back { self.enqueue_as(game.clone(), vec![f], None, Some(copies)); }
                return;
            }
            if !rest.is_empty() { self.run_at(at.clone(), rest); }
            for f in back { self.run_at(at.clone(), vec![f]); }
            return;
        }
        let some = !fixes.iter().all(|f| matches!(f, Fix::Clean(c) if c.anytime()));
        // A running server holds its mods: a new set would work only after a restart, and a half-done one not at all.
        match at {
            Some(s) if some => self.own_held(s, Vec::new(), fixes),
            at => {
                let game = self.game_at(at, &fixes);
                self.enqueue(game, fixes);
            }
        }
    }

    /// Several undos at once, a task each in the order given (the newest first), each with its title. Each has a backup
    /// folder of its own: in one, a file that two of them move aside (a settings file both changed) would be kept once,
    /// the second copy over the first. And each starts only once the one before went whole (`Queue::may_start`). A
    /// server's are asked about first, as `run_at`'s. `game`: not the one shown.
    fn run_each(&mut self, at: Option<own_server::Server>, game: Option<queue::Game>, each: Vec<(String, Fix)>) {
        match at {
            Some(s) => {
                let (titles, fixes) = each.into_iter().unzip();
                self.own_held(s, titles, fixes);
            }
            None => self.enqueue_each(None, game, each),
        }
    }

    /// `run_each`'s tasks, into the queue.
    fn enqueue_each(&mut self, at: Option<own_server::Server>, game: Option<queue::Game>, each: Vec<(String, Fix)>) {
        let mut before = None;
        for (title, f) in each {
            let game = game.clone().unwrap_or_else(|| self.game_at(at.clone(), std::slice::from_ref(&f)));
            before = Some(self.enqueue_as(game, vec![f], Some(title.into()), before));
        }
    }

    /// Where fixes for the game shown (`at` None) or for a server's folder go.
    fn game_at(&self, at: Option<own_server::Server>, fixes: &[Fix]) -> queue::Game {
        match at {
            Some(s) => queue::Game { root: s.root.clone(), p: s.profile.clone(), name: s.name(), at: Some(s) },
            None => {
                let shown = self.profile().cloned().unwrap_or_default();
                // A first start with mods: the fixes are for the new installation, not for the game shown.
                let (p, name) = match self.quiz.batch(&shown, fixes) {
                    Some(new) => (new.clone(), new.label()),
                    None => (shown, self.game_name()),
                };
                queue::Game { root: self.root.clone(), p, at: None, name }
            }
        }
    }

    /// The report of a game a task works in, as last read: the shown one's, a server's, or one kept for the queue.
    fn report_of(&self, g: &queue::Game) -> Option<&Report> {
        match &g.at {
            Some(_) => self.own.report(),
            None if self.shows(&g.root, &g.p.id) => self.report.as_ref(),
            None => self.queue.reports.get(&g.root).filter(|r| r.profile == g.p),
        }
    }

    /// Modivi is at work: a task of the queue, or the game shown being read. Not a reason to turn buttons off (a change
    /// goes into the queue), but to hold back what would get in the way: a window of its own, a note.
    fn busy(&self) -> bool {
        self.queue.busy() || self.reading
    }

    /// Whether the game in `root` at version `profile` is the one shown.
    fn shows(&self, root: &Path, profile: &str) -> bool {
        self.root == root && self.profile().is_some_and(|p| p.id == profile)
    }

    /// A task at the end of the queue; it starts when the ones before it are done.
    fn enqueue(&mut self, game: queue::Game, fixes: Vec<Fix>) {
        self.enqueue_as(game, fixes, None, None);
    }

    /// The same with a title of its own, and after task `after` (it starts only once that one went whole); its id.
    fn enqueue_as(&mut self, game: queue::Game, fixes: Vec<Fix>, title: Option<queue::Title>, after: Option<u64>) -> u64 {
        let r = self.report_of(&game);
        let items = r.map_or(&[][..], |r| &r.items[..]);
        // Switching on and off is not in the journal: its undo is switching back. Worked out now, while the report still
        // shows how things are.
        let undo = (fixes.iter().filter_map(|f| dialogs::switch_back(f, items)).collect(), fixes.iter().any(|f| matches!(f, Fix::Restore(_))));
        let title = title.unwrap_or_else(|| self.task_title(r, &game.root, &fixes));
        // What its removals break as the question told it: what more they break when its turn comes is asked about.
        let asked = r.map(|r| queue::needed_names(r, &fixes)).unwrap_or_default();
        let agreed = self.ask.agreed.iter().cloned().chain(r.map(|r| queue::needed_keys(r, &fixes)).unwrap_or_default()).collect();
        let said: Vec<(Fix, changes::Said)> = r.map(|r| fixes.iter().flat_map(|f| said_of(r, &game.root, f, self.opts.seen.as_ref().map(|s| &s.keys)).into_iter().map(|s| (f.clone(), s))).collect()).unwrap_or_default();
        // An undo that takes mods out of worlds: its own undo offers the worlds back too.
        let undone = fixes.iter().find_map(|f| if let Fix::Restore(p) = f { Some(p) } else { None }).filter(|_| fixes.iter().any(|f| matches!(f, Fix::CopyWorld { .. })));
        let removal = if let Some(p) = undone {
            vec![(p.clone(), fixes.iter().filter_map(|f| if let Fix::CopyWorld { world } = f { Some(world.clone()) } else { None }).collect())]
        } else { r.filter(|_| game.at.is_none() && fixes.iter().all(|f| matches!(f, Fix::Backup(_) | Fix::CopyWorld { .. })))
            .map(|r| {
                world::mods::risks(r, &leaving(r, &fixes)).into_iter().map(|(i, worlds)| {
                    (r.items[i].path.clone(), worlds.iter().map(|w| w.name.clone()).collect())
                }).collect()
            }).unwrap_or_default() };
        // It goes: the rows it changes are ticked no more (in the game's lists, among its notes and a server's plugins).
        lists::untick(&mut self.lists.checked, &fixes);
        lists::untick(&mut self.home.notes.ticked, &fixes);
        self.own.untick(&fixes);
        // An AI app's plan knows this itself: it may be for a game that is not shown.
        let (said, removal, ai) = match self.ask.ai.take() {
            Some(a) => (a.said, a.removal, Some((a.id, a.alone))),
            None => (said, removal, None),
        };
        let id = self.queue.push(title, game, fixes, undo);
        if let Some(t) = self.queue.get(id) {
            (t.removal, t.ai) = (removal, ai);
            (t.asked, t.after, t.said, t.agreed) = (asked, after, said, agreed);
        }
        self.next_task();
        id
    }

    /// Starts the next task, if none runs: its fixes off the UI thread (mods six at a time), the undo journal after
    /// each, then its game read again.
    fn next_task(&mut self) {
        let Some(id) = self.queue.next_up().map(|t| t.id) else { return };
        // One of several undos at once whose one before did not go whole: it and the rest wait for the player.
        if !self.queue.may_start(id) {
            return self.next_task();
        }
        let (profiles, shown) = (&self.profiles, self.sel);
        let mut check_trim = None;
        let Some(t) = self.queue.get(id) else { return };
        // The official launcher's version the task was asked for is gone: a task before it moved the game (a new
        // loader). The same game and loader: on with the new version; another game: the player decides.
        if queue::gone(&t.game, &t.fixes, profiles) {
            match profiles.iter().find(|p| p.mc == t.game.p.mc && p.loader == t.game.p.loader) {
                Some(p) => t.game.p = p.clone(),
                // A world is copied or put back the same in any version: only which game may be open is another one.
                None if queue::worlds_only(&t.fixes) && let Some(p) = profiles.iter().find(|p| p.loader == t.game.p.loader).or(profiles.get(shown)) => t.game.p = p.clone(),
                None => {
                    let now = profiles.iter().find(|p| p.loader == t.game.p.loader).or(profiles.get(shown)).map_or_else(String::new, |p| p.mc.clone());
                    if let [Fix::Restore(path)] = t.fixes.as_slice() {
                        // Only the worker reads the journal, never the UI thread.
                        check_trim = Some((path.clone(), now));
                    } else {
                        (t.state, t.why) = (queue::State::Decide, queue::Reason::Version(t.game.p.mc.clone(), now));
                        return self.next_task();
                    }
                }
            }
        }
        let (id, game, asked) = (t.id, t.game.clone(), t.fixes.clone());
        if let Some(r) = self.report_of(&game) {
            let (fixes, now) = (queue::replan(&asked, r), queue::needed_names(r, &asked));
            let before = game::checks::keys(r).into_iter().map(|(k, _)| k).collect();
            let Some(t) = self.queue.get(id) else { return };
            let new = queue::needed_new(&t.asked, now);
            if let Some((name, users)) = new.first() {
                (t.state, t.why) = (queue::State::Decide, queue::Reason::Needed(name.clone(), users.clone()));
                return self.next_task();
            }
            t.fixes = fixes;
            // Of a server, only the one shown is known.
            if game.at.is_none() || self.own.shows(&game.root) {
                t.before.get_or_insert(before);
            }
        }
        let Some(t) = self.queue.get(id) else { return };
        t.state = queue::State::Runs;
        let removal = t.removal.clone();
        let (fixes, said, agreed, ai) = (t.fixes.clone(), t.said.clone(), t.agreed.clone(), t.ai.clone());
        let what = if t.undo.1 { changes::What::Undo } else if matches!(fixes.as_slice(), [Fix::Rollback(_)]) {
            changes::What::Rollback
        } else {
            changes::What::Change
        };
        let shown = game.at.is_none() && self.shows(&game.root, &game.p.id);
        let shared = {
            let items = self.report_of(&game).map_or(&[][..], |r| &r.items[..]);
            if shown {
                lists::note_updates(&self.ctx, items, &fixes);
            }
            crate::apply::Shared::of(items).knowing(self.catalog.names.clone())
        };
        if shown {
            // The problems as they are now: the ones gone after this fold away on the first page.
            self.home.fixing = self.report.as_ref().map(|r| game::causes::problems(r).iter().map(|c| (c.key(), c.title(r))).collect());
        }
        self.toast.seen = self.log.len();
        let loader = fixes.iter().find_map(|f| match f {
            Fix::Loader { version, mc } => Some((mc.clone(), version.clone())),
            _ => None,
        });
        let undo_of_batch = fixes.iter().any(|f| matches!(f, Fix::Restore(_)));
        // An undo may take a launcher version away or bring one back.
        let undo = game.p.official() && fixes.iter().any(|f| matches!(f, Fix::Restore(_)));
        let send = self.sender();
        let tell = {
            let send = send.clone();
            move |e| send(Msg::Queue(e))
        };
        // A server's own running is asked about before; a game holds its files while it is open.
        let (root, p, server) = (game.root.clone(), game.p.clone(), game.at.clone());
        let held = move || server.as_ref().map_or_else(|| scan::game_running(&root, &p), own_server::Server::running);
        let mut shared = shared.watched(self.queue.watcher(id, tell, held));
        shared.regions_only = check_trim.is_some();
        shared.agreed = agreed;
        let own_round = self.own.round();
        std::thread::spawn(move || {
            let (root, at) = (game.root.clone(), game.at.clone());
            if let Some((path, now)) = check_trim && !changes::trim_only(&root, &path) {
                return send(Msg::Queue(queue::Event::MissingVersion(id, game.p.mc.clone(), now)));
            }
            let job = crate::apply::Job { stamp: crate::apply::stamp_in(&root), root: root.clone(), p: game.p.clone(), what, fixes };
            send(Msg::Queue(queue::Event::Started(id, changes::backup_dir(&root).join(&job.stamp))));
            let went = std::sync::Mutex::new(Vec::new()); // the fixes that went: their batch tells them
            let told = |f: &Fix, r: Result<String, String>| {
                if r.is_ok() && let Ok(mut w) = went.lock() {
                    w.push(f.clone());
                }
                send(Msg::Queue(queue::Event::Tried(id, Box::new(f.clone()), r.is_ok())));
                send(match r {
                    Ok(_) if !report_success(f, &job.fixes) => return,
                    Ok(line) => Msg::Log(line),
                    Err(e) if matches!(f, Fix::Rollback(_)) => Msg::RollbackFailed(id, e),
                    Err(e) => Msg::Failed(t!("main-failed-error", error = crate::fault::told(&e)), e),
                });
            };
            let ran = crate::apply::run(&job, &shared, &told);
            if !ran.held.is_empty() {
                if matches!(ran.held[..], [Fix::WorldBack { .. }, ..]) {
                    send(Msg::Log(t!("main-worlds-stopped")));
                } else if loader.is_some() {
                    send(Msg::Log(t!("main-switch-stopped")));
                }
                // Not done either: «Не получилось» counts them, and «Повторить» tries them again with the loader.
                for f in &ran.held {
                    send(Msg::Queue(queue::Event::Tried(id, Box::new(f.clone()), false)));
                }
            }
            if !ran.kept.is_empty() {
                for k in &ran.kept {
                    send(Msg::Log(k.text()));
                    // «Повторить» tries them again, with the files that came.
                    for f in &k.fixes {
                        send(Msg::Queue(queue::Event::Tried(id, Box::new(f.clone()), false)));
                    }
                }
                send(Msg::Queue(queue::Event::Kept(id, ran.kept)));
            }
            let batch = ran.changed.then(|| changes::backup_dir(&root).join(&job.stamp));
            if let (Some(b), Ok(went)) = (&batch, went.lock()) {
                let lines: Vec<changes::Said> = said.iter().filter(|(f, _)| went.contains(f)).map(|(_, s)| s.clone()).collect();
                if !lines.is_empty() {
                    changes::add_said(b, &lines);
                }
                if let Some(to) = went.iter().find_map(|f| if let Fix::Loader { mc, .. } = f { Some(mc).filter(|mc| **mc != job.p.mc) } else { None }) {
                    changes::add_move(b, &changes::Move { from: job.p.mc.clone(), to: to.clone(), copies: world::copies::as_now(&root) });
                } else {
                    world::copies::record_removal(&root, b, removal, &went);
                }
            }
            if let (Some(ai), Ok(went)) = (&ai, went.lock()) {
                mcp::plan_view::carried(&root, ai, batch.as_deref(), &went, undo_of_batch);
            }
            if ran.journal_failed {
                send(Msg::Failed(t!("main-failed-error", error = t!("queue-journal-error")), changes::backup_dir(&root).join(&job.stamp).display().to_string()));
            }
            send(Msg::Queue(queue::Event::Applied(id, queue::Applied { journal_failed: ran.journal_failed, batch, failed: ran.failed, dangers: ran.dangers, freed: ran.freed })));
            if at.is_some() {
                own_server::scan(&root, &job.p, |r, done| send(Msg::Own(own_server::view::Msg::Report(own_round, root.clone(), Box::new(r), done))));
                return send(Msg::Queue(queue::Event::Checked(id)));
            }
            // A new Fabric Loader is a new launcher version: check the mods against it (whichever version the
            // launcher used last). If it did not come, stay with the version that was chosen. After an undo the
            // versions are read again too.
            let own = (!job.p.install.is_empty()).then(|| job.p.launcher_home(&root));
            let p = if let Some(home) = own.filter(|_| loader.is_some() || undo) {
                launcher::starter::own_folders(&home).into_iter().map(|g| g.profile).find(|x| x.install == job.p.install).unwrap_or(job.p.clone())
            } else if job.p.official() && (loader.is_some() || undo) {
                let (mut list, last) = scan::profiles(&root);
                let came = loader.filter(|_| went.lock().is_ok_and(|w| w.iter().any(|f| matches!(f, Fix::Loader { .. }))));
                let sel = shown_after(&list, last, &job.p, came.as_ref());
                if let Some(p) = list.get_mut(sel)
                    && (came.is_some() || (p.id == job.p.id && !job.p.unconfirmed))
                {
                    p.unconfirmed = false;
                }
                let p = list.get(sel).cloned().unwrap_or(job.p.clone());
                send(Msg::Profiles(list, sel, job.p.id.clone()));
                p
            } else {
                job.p.clone()
            };
            let n = round();
            scan::full_scan(&root, &p, |r, done| send(Msg::Report(root.clone(), n, Box::new(r), done)));
            send(Msg::Queue(queue::Event::Checked(id)));
        });
    }

    /// Reads the game shown again, off the UI thread.
    fn check(&mut self) {
        let p = self.profile().cloned().unwrap_or_default();
        self.reading = true;
        self.ahead.quiet = false;
        let (root, send) = (self.root.clone(), self.sender());
        let n = round();
        self.fresh = n;
        std::thread::spawn(move || {
            scan::full_scan(&root, &p, |r, done| send(Msg::Report(root.clone(), n, Box::new(r), done)));
        });
    }

    /// What a task is, in a few words, for «Ход работы»: one change as its line in a question says it, else what the
    /// changes are together.
    fn task_title(&self, r: Option<&Report>, root: &Path, fixes: &[Fix]) -> queue::Title {
        use queue::Title;
        let all = |f: fn(&Fix) -> bool| fixes.iter().all(f);
        let ups = fixes.iter().filter(|f| matches!(f, Fix::Update { kind: Kind::Mod, .. })).count();
        match fixes {
            _ if fixes.iter().any(|f| matches!(f, Fix::Restore(_))) => Title::Undo, // with it, what switches back and the worlds
            [Fix::NewInstall { name, .. }, ..] => Title::NewGame(name.clone()),
            [Fix::Carry(c), ..] => Title::NewGame(c.name.clone()),
            _ if let Some(mc) = r.and_then(|r| fixes.iter().find_map(|f| if let Fix::Loader { mc, .. } = f { Some(mc).filter(|mc| **mc != r.profile.mc) } else { None })) => Title::Move(mc.clone()),
            [one @ Fix::Install { project, kind, .. }] => self.catalog.name_of(project)
                .map(Title::Install)
                .or_else(|| r.map(|r| change_title(r, root, one)).filter(|t| !matches!(t, Title::Other)))
                .or_else(|| crate::game::speed::known(project).map(|(name, _)| Title::Install(name.into())))
                .unwrap_or_else(|| unnamed(*kind)),
            [one] => r.map_or(Title::Changes(1), |r| change_title(r, root, one)),
            // With them, the mods their new versions need.
            _ if ups > 0 && all(|f| matches!(f, Fix::Update { kind: Kind::Mod, .. } | Fix::Get { kind: Kind::Mod, .. })) => Title::Updates(ups),
            _ if all(|f| matches!(f, Fix::Install { kind: Kind::Mod, .. } | Fix::Get { kind: Kind::Mod, .. })) => Title::Installs(fixes.len()),
            _ => Title::Changes(fixes.len()),
        }
    }

    /// Runs fixes, but asks first when it matters: updates (to show what is new), files that other mods
    /// need, several files going to the backup at once, a new Fabric or Quilt Loader, the game's memory.
    fn request(&mut self, fixes: Vec<Fix>) {
        self.request_at(None, fixes);
    }

    /// The same for the game shown (`at` None) or for a server's folder («Свой сервер»).
    fn request_at(&mut self, at: Option<own_server::Server>, mut fixes: Vec<Fix>) {
        let Some(r) = (if at.is_some() { self.own.report() } else { self.report.as_ref() }) else { return };
        each_once(&mut fixes);
        // A saved queue from before rollback had a distinct operation stored it as Update.
        // Route recognised older releases through the same mandatory gate as the versions window.
        if at.is_none() {
            for f in &mut fixes {
                if let Fix::Update { kind: Kind::Mod, old, new } = f
                    && let Some(it) = r.items.iter().find(|it| it.path == *old)
                    && it.current.as_ref().is_some_and(|v| v.project == new.project && v.date > new.date && v.version != new.version)
                {
                    let Some(back) = game::rollback::Request::make(it, &r.profile, new.clone(), true) else {
                        self.failed(t!("versions-unchecked"), String::new());
                        return;
                    };
                    *f = back;
                }
            }
        }
        // Restored tasks can contain several independent returns. Ask about each explicitly,
        // then run one at a time, reading the folder again after each change.
        if fixes.iter().any(|f| matches!(f, Fix::Rollback(_))) {
            let single = fixes.len() == 1;
            let count = fixes.len();
            let older: Vec<_> = fixes.iter().filter_map(|f| if let Fix::Rollback(req) = f { Some((r.items.iter().position(|it| it.path == req.old)?, 0)) } else { None }).collect();
            let (mut warn, risk) = if at.is_none() { world::mods::losses(r, &[], &older) } else { Default::default() };
            warn.push(t!("versions-risk"));
            let choices = fixes.into_iter().map(|fix| {
                let text = change_line(r, &self.root, &fix);
                Choice { look: None, group: "", text, more: String::new(), on: single, fix }
            }).collect();
            let worlds = self.removal_worlds(risk);
            self.ask.open = Some(Confirm {
                worlds,
                title: if single { t!("main-back-files", n = 1) } else { t!("main-changes", n = count) },
                counted: if single { None } else { Some(|n| t!("main-changes", n = n)) },
                ok: if single { t!("main-back-files.ok") } else { t!("main-changes.ok") },
                warn, notes: vec![t!("main-rollback-check")], choices,
                ..Default::default()
            });
            return;
        }
        // Mods to put in and nothing else: as from the catalog, by what they bring.
        let known = at.is_none() && self.ask.precheck && !r.profile.loader.is_empty() && !self.checking() && self.ask.open.is_none();
        let new: Option<Vec<_>> = fixes.iter().map(|f| match f {
            Fix::Install { project, kind: Kind::Mod, version, .. } => Some((project.clone(), version.clone())),
            _ => None,
        }).collect();
        if let Some(projects) = new.filter(|list| known && !list.is_empty()) {
            let mut have: Vec<String> = fixes.iter().filter_map(|f| if let Fix::Install { have, .. } = f { Some(have) } else { None }).flatten().cloned().collect();
            have.sort_unstable();
            have.dedup();
            have.retain(|id| !projects.iter().any(|(p, _)| p == id));
            self.log.push(t!("updating-checking", what = "new"));
            let order = game::install::Order { kind: Kind::Mod, projects, have };
            return self.check_first(screens::installing::For::Set, String::new(), order, fixes);
        }
        let root = at.as_ref().map_or_else(|| self.root.clone(), |s| s.root.clone());
        // The rest of a batch that asks about one thing (the loader, the memory): said a line each under it.
        let rest = |one: &Fix| fixes.iter().filter(|f| *f != one).map(|f| (change_line(r, &root, f), String::new())).collect();
        if let Some(f @ Fix::Loader { version, .. }) = fixes.iter().find(|f| matches!(f, Fix::Loader { .. })) {
            let loader = model::loader_title(&r.profile.loader);
            self.ask.open = Some(Confirm {
                title: t!("main-loader", loader = &loader, version = version),
                ok: t!("main-loader.ok"),
                notes: vec![
                    if net::loaders::renews(&r.profile) { t!("main-loader.note-own", name = model::loader_name(&r.profile.loader)) } else { t!("main-loader.note", name = model::loader_name(&r.profile.loader)) },
                    t!("main-close-launcher"),
                ],
                lines: rest(f),
                fixes,
                ..Default::default()
            });
            return;
        }
        if let Some(f @ Fix::Memory { gb, .. }) = fixes.iter().find(|f| matches!(f, Fix::Memory { .. })) {
            self.ask.open = Some(Confirm {
                title: t!("main-memory", gb = *gb),
                ok: t!("main-memory.ok"),
                notes: vec![t!("main-memory.note"), t!("main-close-launcher")],
                lines: rest(f),
                fixes,
                ..Default::default()
            });
            return;
        }
        let find = |p: &PathBuf| r.items.iter().position(|it| &it.path == p);
        let (leaving, warn, risk) = warnings(r, &fixes);
        // Updates are shown one per line with what is new, and each can be unticked.
        let (ups, fixes): (Vec<Fix>, Vec<Fix>) = fixes.into_iter().partition(|f| matches!(f, Fix::Update { .. }));
        // An older version picked in the versions window: a way back, not an update (dated as the versions window
        // splits them).
        let back = !ups.is_empty()
            && ups.iter().all(|f| matches!(f, Fix::Update { old, new, .. } if find(old).and_then(|i| r.items[i].current.as_ref()).is_some_and(|c| new.date < c.date)));
        let choices: Vec<Choice> = ups.into_iter().map(|f| updating::choice(r, f, true)).collect();
        let updates = (!back && !choices.is_empty()).then(|| updating::Updates::new(&choices));
        let backups = fixes.iter().filter(|f| matches!(f, Fix::Backup(_))).count();
        // A folder inside `mods` is no file of the list: the question names it too, with what the note says of it.
        let folders: Vec<(String, Face)> = fixes
            .iter()
            .filter_map(|f| {
                let Fix::Backup(p) = f else { return None };
                let (path, n) = r.nested.iter().find(|(d, _)| d == p)?;
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let title = t!("pages-notes-folder", folder = &name, mods = t!("scan-folder-mods"));
                Some((String::new(), Face { title, job: t!("pages-notes-folder.why", n = *n), letter: name.into_owned(), ..Default::default() }))
            })
            .collect();
        // So is a stray file: the mods' list has none of them.
        let strays = fixes.iter().filter_map(|f| {
            let Fix::Backup(p) = f else { return None };
            let title = changes::name(&r.stray.iter().find(|(_, s)| s == p)?.1);
            Some((String::new(), Face { letter: title.clone(), title, ..Default::default() }))
        });
        let strays: Vec<(String, Face)> = strays.collect();
        // A problem Modivi cannot mend has a button that switches its mod off: in «Исправить всё» that comes unticked, under
        // a heading of its own, so nothing is switched off unsaid; the problems with no button at all are counted.
        let off = |f: &Fix| r.issues.iter().any(|i| i.off && i.fix.as_ref().is_some_and(|(_, g)| g == f));
        let unfixed = game::causes::problems(r).iter().filter(|c| c.fixes().is_empty()).count();
        // One card's own button for several files: the player asked for just that, so all are ticked.
        let asked = fixes.iter().all(off);
        let kept = fixes.len() > 1 && fixes.iter().all(|f| matches!(f, Fix::Toggle { on: true, .. }) && r.issues.iter().any(|i| i.fix.as_ref().is_some_and(|(_, g)| g == f)));
        // Several kinds of change at once («Исправить всё»: a spare copy out, a missing mod in, an update): each is a
        // ticked line of the question, so none is done unsaid.
        let kinds: HashSet<_> = choices.iter().map(|c| &c.fix).chain(&fixes).map(|f| (std::mem::discriminant(f), matches!(f, Fix::Toggle { on: true, .. }))).collect();
        let several = kept || fixes.iter().any(|f| matches!(f, Fix::Enable(_))) || kinds.len() > 1 || (fixes.len() > 1 && fixes.iter().any(|f| matches!(f, Fix::Install { .. } | Fix::Write { .. }) || off(f)));
        if warn.is_empty() && choices.is_empty() && backups < 2 && !several {
            self.run_at(at, fixes);
            return;
        }
        let (title, ok, lines, choices, fixes) = if several {
            let last = ts!("main-group-off");
            // A change of a mod of the game says it with the mod's picture and words; others (a mod to get) by their line.
            let look = |f: &Fix| match f {
                Fix::Backup(p) | Fix::Toggle { path: p, .. } => find(p).map(|i| model::Look { name: change_line(r, &root, f), letter: r.items[i].name().to_string(), ..model::Look::of(&r.items[i], String::new()) }),
                _ => None,
            };
            let mut all: Vec<Choice> = fixes.iter().filter(|f| !off(f)).map(|f| Choice { look: look(f), group: "", text: change_line(r, &root, f), more: String::new(), on: true, fix: f.clone() }).collect();
            all.extend(choices);
            all.extend(fixes.iter().filter(|f| off(f)).map(|f| Choice { look: look(f), group: last, text: change_line(r, &root, f), more: String::new(), on: asked, fix: f.clone() }));
            let ticked = all.iter().filter(|c| c.on).count().max(1);
            (t!("main-changes", n = ticked), t!("main-changes.ok"), Vec::new(), all, Vec::new())
        } else if back {
            (t!("main-back-files", n = choices.len()), t!("main-back-files.ok"), Vec::new(), choices, fixes)
        } else if !choices.is_empty() {
            (t!("main-update-files", n = choices.len(), kind = game::ahead::called(choices.iter().filter_map(updating::kind))), t!("main-update-files.ok"), Vec::new(), choices, fixes)
        } else if backups > 0 {
            let title = if folders.is_empty() { t!("main-remove-files", n = backups) } else { t!("main-remove-some", n = backups) };
            (title, t!("main-remove-files.ok"), Vec::new(), choices, fixes)
        } else {
            (t!("main-off-files", n = leaving.len()), t!("main-off-files.ok"), Vec::new(), choices, fixes)
        };
        // What goes away (or is switched off), as the list shows it: picture, name, what it does.
        let faces: Vec<(String, Face)> = if several || !lines.is_empty() || !choices.is_empty() {
            Vec::new()
        } else {
            leaving.iter().map(|&i| (String::new(), face_of(&model::Look::of(&r.items[i], version_of(&r.items[i]).to_string())))).chain(folders).chain(strays).collect()
        };
        let danger = !warn.is_empty();
        let notes = if several && unfixed > 0 { vec![t!("main-changes-left", n = unfixed)] } else { Vec::new() };
        // Updates: what changed in them (always: a little text), and which of them go in (if the setting is on).
        let news = choices.iter().filter_map(|c| if let Fix::Update { kind, new, .. } = &c.fix { Some((new.project.clone(), *kind)) } else { None }).collect();
        self.want_news(news);
        let worlds = if at.is_none() && !several && choices.is_empty() {
            self.removal_worlds(risk)
        } else {
            None
        };
        self.ask.open = Some(Confirm { title, worlds, counted: if several { Some(|n| t!("main-changes", n = n)) }
            else if back { Some(|n| t!("main-back-files", n = n)) }
            else { None }, ok, danger, warn, notes, lines, faces, choices, updates, fixes, at, ..Default::default() });
        self.look_updates();
    }

    /// The side menu: the name, the language, search, help and settings buttons under it, and five rows (the light
    /// behind the chosen one slides). Beside the buttons, quiet, the version. The language button is a globe and the settings' a gear, so they are found even
    /// in a language one cannot read. The compact menu (`ui::compact`) has no name, and the four buttons go under each
    /// other.
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let narrow = ui::compact(ui.available_width());
        if narrow {
            ui.add_space(10.0);
        } else {
            ui.add_space(18.0);
            ui::menu_logo(ui, 6.0).tip(t!("main-logo-tip"));
            ui.add_space(4.0);
            ui.label(RichText::new(t!("main-tagline")).small().weak());
            ui.add_space(8.0);
        }
        // Under the name, not beside it: four buttons of 32 points do not fit there.
        let mut buttons = |ui: &mut egui::Ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            let lang = ui::icon_button(ui, Icon::Globe).tip(t!("main-lang-tip"));
            name_for_reader(&lang, || t!("main-lang-tip"));
            self.spots.insert("lang", lang.rect);
            let mut pick = None;
            let open = egui::Popup::menu(&lang).show(|ui| {
                ui.set_min_width(220.0);
                pick = setup::language_list(ui, &self.root, &mut self.setup.chosen);
            });
            if open.is_none() && self.tab != Tab::Settings && self.tour.is_none() {
                self.setup.chosen = None; // read again next time: the game's language may have changed meanwhile
            }
            if let Some(code) = pick {
                self.set_language(ui.ctx(), code);
            }
            self.find_button(ui); // the search (Ctrl+K)
            let help = ui::icon_button(ui, Icon::Help).tip(t!("main-help-tip"));
            name_for_reader(&help, || t!("main-help-tip"));
            self.spots.insert("help", help.rect);
            if help.clicked() {
                self.open_help();
            }
            // «Настройки» at the top, as the gear: found by its icon even in a language one cannot read. Playful, it
            // turns a tooth (45°) as the pointer comes on; the globe stays still: it means the language alone.
            let turn = |k: Option<f32>| k.map_or(0.0, |k| std::f32::consts::TAU / 8.0 * ease(k));
            let gear = ui::turning(ui, |ui, k| ui::icon_button_with(ui, icons::atom_moved(Icon::Gear, 18.0, false, vec2(0.0, 0.0), turn(k)))).tip(t!("setup-title"));
            name_for_reader(&gear, || t!("setup-title"));
            self.spots.insert("setup", gear.rect);
            if gear.clicked() {
                self.open_settings();
            }
            if !narrow && net::update_view::menu_version(ui) {
                self.open_updates();
            }
        };
        if narrow {
            ui.vertical_centered(|ui| buttons(ui));
        } else {
            ui.horizontal(|ui| buttons(ui));
        }
        ui.add_space(if narrow { 8.0 } else { 14.0 });

        let r = self.report.as_ref();
        let problems = r.map_or(0, |r| game::causes::problems(r).len());
        let crashes = r.map_or(0, |r| r.crashes.iter().filter(|g| g.on_home()).count());
        let mods = r.map_or(0, |r| r.items.iter().filter(|i| in_tab(Tab::Mods, i)).count());
        let n = |k: usize, c: Color32| (k > 0).then(|| (k.to_string(), c));
        // How many mods is no news: in the compact menu, where a count is a dot, it is left out.
        let mods = if narrow { None } else { n(mods, Color32::from_rgb(88, 94, 106)) };
        let entries = [
            (Tab::Home, Icon::Home, t!("main-nav-home"), n(problems, *ORANGE)),
            (Tab::Mods, Icon::Cube, t!("main-nav-build"), mods),
            (Tab::Catalog, Icon::Search, t!("main-nav-catalog"), None),
            (Tab::Crashes, Icon::Bolt, t!("main-nav-crashes"), n(crashes, *ORANGE)),
            (Tab::More, Icon::Dots, t!("main-nav-more"), None),
        ];
        let lit = menu_of(self.tour.as_ref().map_or_else(|| self.page.shown.as_ref().map_or(self.tab, |p| p.back), tour::Tour::page));
        let top = ui.cursor().top();
        let slot = ui.painter().add(egui::Shape::Noop);
        let mut light = None;
        for (tab, icon, label, badge) in entries {
            if tab == Tab::More {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 13.0), egui::Sense::hover());
                ui.painter().hline((r.left() + 10.0)..=(r.right() - 10.0), r.center().y, ui.visuals().widgets.noninteractive.bg_stroke);
            }
            let item = nav_item(ui, lit == tab, icon, &label, badge);
            if lit == tab {
                light = Some(item.rect);
            }
            self.spots.insert(tour::spot(tab), item.rect);
            if item.clicked() {
                self.close_page();
                self.tune_leave(); // with changes not saved, their question first
                self.opts.open = None;
                // «Мои моды» opens the list that was shown there last.
                self.tab = if tab == Tab::Mods { self.lists.tab } else { tab };
            }
        }
        nav_light(ui, slot, top, light);
        if self.tour.is_none() { self.update_note(ui); } // a newer Modivi, quietly
        ui.add_space(if narrow { 8.0 } else { 12.0 });
    }

    /// At the bottom of the menu, on every page but the first: which game, and «Играть». In the compact menu the
    /// button alone, the game in its tip.
    fn play_card(&mut self, ui: &mut egui::Ui) {
        let risk = self.report.as_ref().is_some_and(|r| r.issues.iter().any(|i| i.level == Level::Error));
        let label = if risk { t!("pages-home-play-anyway") } else { t!("main-play") };
        if ui::compact(ui.available_width()) {
            ui.vertical_centered(|ui| self.play_button(ui, vec2(ui.available_width(), 40.0), label, !risk));
            return;
        }
        egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(14.0).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.game_button(ui);
            ui.vertical_centered(|ui| self.play_button(ui, vec2(ui.available_width(), 40.0), label, !risk));
        });
    }

    /// The button that opens the official launcher. `main`: the big green one; otherwise a plain one
    /// («Всё равно играть» next to a fix that comes first).
    fn play_button(&mut self, ui: &mut egui::Ui, size: egui::Vec2, text: String, main: bool) {
        if self.play.launcher.is_none() {
            // Not found on this computer: the button is there all the same, grey, and says so.
            let why = t!("main-play-none", launcher = self.launcher_words().0);
            let b = Button::new((icons::atom(Icon::Play, if main { 17.0 } else { 13.0 }), text.as_str()));
            let b = ui.add_enabled(false, b.min_size(size).corner_radius(12.0)).on_disabled_hover_text(why.as_str());
            b.ctx.accesskit_node_builder(b.id, |n| {
                n.set_label(text.as_str());
                n.set_description(why);
            });
            return;
        }
        let (launcher, game) = self.launcher_words();
        // Worked out only while the pointer (or the keyboard's focus) is on the button, or a screen reader listens.
        let (report, running) = (self.report.as_ref(), self.play.running);
        let words = || {
            let errors = report.map_or(0, |r| game::causes::problems(r).iter().filter(|c| c.level() == Level::Error).count());
            let lost = report.map(world::mods::lacking).unwrap_or_default();
            if running {
                t!("main-play-running")
            } else if let (Some(r), Some((ns, off, worlds))) = (report, lost.first()) {
                let name = off.map_or(ns.as_str(), |i| r.items[i].name());
                t!("main-play-lost", place = world::mods::place(worlds), name = name, launcher = &launcher)
            } else if errors > 0 {
                t!("main-play-errors", n = errors, launcher = &launcher)
            } else {
                t!("main-play-ready", launcher = &launcher, game = &game)
            }
        };
        let narrow = ui::compact(size.x);
        // Work on this game in the queue: «Играть» opens the launcher once it is done (a press again: not). Paused, it
        // opens at once: the old versions are in place until new ones have come whole.
        let after = !running && !self.queue.paused && self.queue.busy_with(&self.root);
        let text = if running { t!("main-play.open") } else { text };
        let words = || match (after, self.queue.play_after) {
            (true, false) => t!("main-play-after"),
            (true, true) => t!("main-play-after-set"),
            _ => words(),
        };
        let tip = |ui: &mut egui::Ui| {
            if narrow {
                ui.strong(self.game_name()); // said above the button in the wide menu
            }
            ui.label(words());
        };
        // Playful: pressed, the triangle pushes forward 4 points and springs back («поехали»). One button shows at a
        // time (the first page's, or the menu's), so one key does.
        let push = egui::Id::unique("play-push");
        let ahead = kicked(ui.ctx(), push, play(POP)).map_or(0.0, |k| if k < 0.35 { 4.0 * ease(k / 0.35) } else { 4.0 * (1.0 - spring((k - 0.35) / 0.65)) });
        let mark = if after && self.queue.play_after { Icon::Clock } else { Icon::Play }; // waits for the queue
        let triangle = |size: f32, white: bool| icons::atom_moved(mark, size, white, vec2(ahead, 0.0), 0.0);
        let b = match main {
            true if narrow => filled(Button::new(triangle(17.0, true)), ACCENT),
            false if narrow => Button::new(triangle(16.0, false)),
            true => green_button_with(triangle(17.0, true), RichText::new(text.as_str()).size(if size.y > 46.0 { 21.0 } else { 17.0 })),
            false => Button::new((triangle(13.0, false), text.as_str())),
        };
        let play = ui.add_enabled(!running, b.min_size(size).corner_radius(12.0)).tip_ui(tip).on_disabled_hover_ui(tip);
        play.ctx.accesskit_node_builder(play.id, |n| {
            n.set_label(text.as_str()); // the compact menu's button has its icon alone
            n.set_description(words());
        });
        if play.clicked() {
            kick(ui.ctx(), push);
            match after {
                true => self.queue.play_after = !self.queue.play_after,
                false => self.launch_game(),
            }
        }
    }

    /// Which launcher opens, as the texts say it ("official" is the official one), and the game's name in it.
    fn launcher_words(&self) -> (String, String) {
        match self.game.and_then(|k| self.games.get(k)) {
            Some(g) => (g.profile.launcher.clone(), g.name.clone()),
            None => ("official".to_string(), String::new()),
        }
    }

    /// «Играть»: opens the launcher of the game shown, and says so.
    fn launch_game(&mut self) {
        let Some((exe, args)) = self.play.launcher.clone() else { return };
        let launcher = self.launcher_words().0;
        let started = std::process::Command::new(exe).args(args).spawn();
        match started {
            Ok(_) => self.log.push(t!("main-launcher-opening", launcher = &launcher)),
            Err(e) => self.failed(t!("main-launcher-failed", launcher = &launcher), e.to_string()),
        }
    }

    /// The game shown, in a few words: the official launcher's version, or another launcher's game by its name.
    fn game_name(&self) -> String {
        match self.game.and_then(|k| self.games.get(k)) {
            Some(g) => t!("main-game-instance", name = &g.name, launcher = games::whose(&g.profile)),
            None if self.profile().is_some_and(|p| p.unconfirmed) => t!("games-title"),
            None => self.profiles.get(self.sel).map_or_else(|| t!("main-game.none"), Profile::label),
        }
    }

    /// The game to check, «Проверить снова», and how the last check went. On the first page. The list has the
    /// official launcher's versions, then the games of other launchers, each launcher under its name.
    fn game_picker(&mut self, ui: &mut egui::Ui) {
        let mut refresh = false;
        let mut picker = None; // where the button is, for the tour
        ui.horizontal_wrapped(|ui| {
            // The game shown; pressed, the window with every game (`screens/games.rs`).
            let tip = if self.games.is_empty() { t!("main-game.tip") } else { t!("main-game.tip-others") };
            let b = ui.add_enabled(self.profiles.len() + self.games.len() > 0, Button::new((self.game_name(), icons::atom(Icon::Down, 13.0))));
            name_for_reader(&b, || t!("main-game-named", game = self.game_name()));
            picker = Some(b.rect);
            if b.tip(tip).clicked() {
                self.open_games();
            }
            refresh = again_button(ui, self.reading);
            if let Some(r) = &self.report {
                // Seconds with one decimal: the decimal sign is the text's business.
                let (whole, tenths) = tenths(r.ms as f64 / 1000.0);
                // One line: in a narrow window it moves under the buttons whole rather than breaking in two.
                ui.add(egui::Label::new(RichText::new(t!("main-checked", n = r.items.len(), whole = whole, tenths = tenths)).small().weak()).extend());
                if let Some(e) = r.told().filter(|e| !e.is_empty()) {
                    let text = match net::silence(e) {
                        net::Silence::Net => t!("main-offline"),
                        net::Silence::Down => t!("main-offline-down"),
                        net::Silence::Closed => t!("main-offline-closed"),
                        net::Silence::Busy => t!("main-offline-busy"),
                        net::Silence::Old => t!("main-offline-old"),
                        net::Silence::Clock => t!("main-offline-clock"),
                        net::Silence::Swapped => t!("main-offline-swapped"),
                    };
                    // The list shows what Modrinth said last time: when that was, then the error itself.
                    let tip = match r.remembered {
                        Some(at) => format!("{}\n{e}", t!("main-offline-remembered", ago = ago(time::now().saturating_sub(at)))),
                        None => e.to_string(),
                    };
                    // On a row of its own when the rest of this one is too short, and wrapped there when even a whole
                    // row is (Japanese in a narrow window ran past the window's edge).
                    let text = RichText::new(text).small().color(ORANGE);
                    let wide = egui::WidgetText::from(text.clone()).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Small).size().x;
                    if wide > ui.available_size_before_wrap().x {
                        ui.end_row();
                    }
                    ui.add(egui::Label::new(text).wrap()).tip(tip);
                }
            }
        });
        if let Some(r) = picker {
            self.spots.insert("game", r);
        }
        if refresh {
            self.games_again();
        }
    }

    /// Shows the game picked in «Какую игру показать»: another launcher's (`pick.0`), or a version of the official
    /// launcher's (`pick.1`).
    fn pick_game(&mut self, pick: (Option<usize>, usize)) {
        if self.tune_pick_game(pick) { return; }
        let before = (self.game, self.sel);
        // Even the provisional first row is a real choice when clicked.
        let confirmed = pick.0.is_none() && self.profiles.get_mut(pick.1).is_some_and(|p| std::mem::take(&mut p.unconfirmed));
        if pick.0 != before.0 {
            self.sel = pick.1;
            return self.switch_game(pick.0);
        }
        if pick.1 != before.1 || confirmed {
            self.sel = pick.1;
            self.home.replacement = None;
            self.page.versions_of = None;
            self.page.going = None;
            self.lan_game_shown();
            self.lists.checked.clear();
            self.report = None; // do not search or check an install with the previous profile while reading
            self.catalog.game_changed();
            self.reset_upgrade();
            self.page.forget_news(); // another game version has other versions of the mods
            self.run(Vec::new());
        }
    }

    fn content(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        // A new page comes in softly: it fades in and rises a little, so it is plain that the page changed.
        // When it came is kept for the first page too: its parts come in one after another (`home::arrival`).
        let now = ui.input(|i| i.time);
        // The lists' own tabs (mods, packs…) are one page: their row of tabs stays and its light slides, the list
        // under it comes in by itself (`App::build`).
        let page = if is_list(self.tab) { Tab::Mods } else { self.tab };
        let key = page as u32 * 4 + self.page.shown.is_some() as u32 * 2 + self.tune.is_some() as u32;
        let since = since(ui.ctx(), egui::Id::unique("page-in"), key);
        let secs = anim(0.28);
        let t = if secs > 0.0 { ease((now - since) as f32 / secs) } else { 1.0 };
        if t < 1.0 {
            ui.multiply_opacity(t);
            ui.add_space((1.0 - t) * 14.0);
            ui.ctx().request_repaint();
        }
        if self.play.running {
            banner(ui, ORANGE, &t!("main-running"), &t!("main-running.text"));
        }
        if self.tune.is_some() {
            self.tune_view(ui, fixes);
            return;
        }
        if self.page.shown.is_some() {
            self.page_ui(ui, fixes);
            return;
        }
        if self.opts.open.is_some() {
            self.options_view(ui, fixes);
            return;
        }
        match self.tab {
            Tab::Upgrade => {
                page_scroll(ui, "upgrade", |ui| self.upgrade(ui));
            }
            Tab::Catalog => {
                if let Some((project, author)) = self.catalog(ui, fixes) {
                    let back = Tab::Catalog;
                    self.open_page(mod_page::Page { item: None, project, kind: self.catalog.installs_as(), author, back, from: None });
                }
            }
            Tab::More => {
                page_scroll(ui, "more", |ui| self.more(ui));
            }
            Tab::Access => {
                page_scroll(ui, "access", |ui| self.access_page(ui));
            }
            Tab::Settings => {
                page_scroll(ui, "settings", |ui| self.settings_page(ui, fixes));
            }
            Tab::Share => {
                page_scroll(ui, "share", |ui| self.share_page(ui));
            }
            Tab::OwnServer => {
                page_scroll(ui, "own-server", |ui| self.own_page(ui));
            }
            _ if self.report.is_none() => {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    if self.tour.is_none() { crate::ui::spinner(ui); }
                    ui.label(t!("main-loading"));
                });
            }
            Tab::Home => {
                page_scroll(ui, "home", |ui| self.home(ui, fixes));
            }
            Tab::Quiz => self.quiz_page(ui), // its bar stays at the foot: the page scrolls inside
            Tab::Space => {
                page_scroll(ui, "space", |ui| self.space_page(ui));
            }
            Tab::Crashes => self.crashes_page(ui, fixes),
            // A part of its own: the panel's is as wide as the panel already, and cannot be narrowed (`page_width`).
            _ => _ = ui.scope(|ui| self.build(ui, fixes)),
        }
        // The settings button in a list row.
        if let Some(t) = settings::asked(ui.ctx()).and_then(|p| settings::target_of(self.report.as_ref()?, &p)) {
            self.open_tune(t);
        }
    }
}

impl App {
    /// The window opens as big as it is now next time.
    fn keep_size(&self) {
        if let Some((size, max)) = self.window {
            prefs::save_setting(&self.root, prefs::WINDOW, serde_json::json!({ "w": size.x.round(), "h": size.y.round(), "maximized": max }));
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.keep_size();
        queue::keep(&self.queue.undone());
        self.reopened();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.close_unseen(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if ui::look_frame(ui.ctx(), &mut self.look, self.access.system.text_step()) {
            self.look.save(&self.root);
        }
        // The biggest letters of the main screen (the counters) go into egui's font texture before it is sent to
        // the video card the first time, so the texture starts as tall as it will be. Made taller later, the
        // texture is made anew, and the video driver keeps ~18 MB more for about ten seconds.
        static WARM: std::sync::Once = std::sync::Once::new();
        WARM.call_once(|| {
            ui.ctx().fonts_mut(|f| f.layout_no_wrap("0123456789".into(), egui::FontId::proportional(34.0), Color32::WHITE));
        });
        // Where things are is noted again each frame: the tour must not point at a place of a page now gone.
        self.spots.clear();
        while let Ok(m) = self.rx.try_recv() {
            self.message(m);
        }
        let ctx = ui.ctx().clone();
        // A lesson has its own UI tree. No normal keyboard shortcuts, windows, page transitions,
        // probes, picker or drop handling run underneath it. Existing workers still deliver messages.
        if self.tour.is_some() && self.queue.close == queue::Close::Asking {
            self.queue_close(&ctx);
            if self.queue.close == queue::Close::No { ctx.request_repaint(); }
            return;
        }
        if self.learning_frame(ui) {
            self.frame_drawn();
            self.queue_close(&ctx);
            return;
        }
        self.upkeep(&ctx);
        self.access_frame(&ctx); // the system's settings read again when the window is come back to
        self.ahead_frame(&ctx); // and the game's files looked at, or Modrinth asked again
        self.games_frame(&ctx); // and the installations
        self.ai_frame(&ctx); // and what an AI app left
        // Ctrl+K: the search over everything (its window is drawn here too, so a pick shows in this very frame).
        self.finder_frame(&ctx);
        self.ctrl_f(&ctx);
        self.incoming_frame(&ctx);

        let mut fixes = Vec::new();
        self.panels(ui, &mut fixes);
        self.windows(&ctx, &mut fixes);
        self.world_frame(&ctx);
        self.learning.save_dismissals(&ctx, &self.root);
        self.care_ui(&ctx);
        self.toast_ui(&ctx);
        self.games_window(&ctx);
        self.queue_close(&ctx);
        incoming::drop_shade(&ctx);
        self.follow_links(&ctx);
        if !fixes.is_empty() {
            self.request(fixes);
        }
        self.incoming_pick(frame);
        self.recap_pick(frame);
        self.own_pick(frame);
        self.way_pick(frame);
        ui::focus_back(&ctx); // after every window of the frame is drawn
    }
}

impl App {
    /// What the background work sent.
    fn message(&mut self, m: Msg) {
        match m {
            Msg::Report(root, n, r, done) => self.report_arrived(root, n, r, done),
            Msg::Log(l) => self.log.push(l),
            Msg::RollbackFailed(id, raw) => {
                let reason = crate::fault::told(&raw);
                if let Some(t) = self.queue.tasks.iter().find(|t| t.id == id && t.game.root == self.root)
                    && let [Fix::Rollback(req)] = t.fixes.as_slice()
                    && self.profile() == Some(&req.profile)
                {
                    self.home.replacement = Some(Box::new(screens::replacement::Outcome { req: req.clone(), result: Err(reason.clone()) }));
                }
                self.failed(t!("main-failed-error", error = reason), raw);
            }
            Msg::Failed(line, raw) => self.failed(line, raw),
            Msg::Queue(e) => self.queue_event(e),
            Msg::Games(p) => self.games_came(p),
            Msg::Known(key, found) => self.known_came(key, found),
            Msg::Crashes(root, scans, at, groups) => self.crashes_came(root, scans, at, groups),
            Msg::Running(root, jar, open) => self.running_came(root, jar, open),
            Msg::Page(m) => self.page_msg(m),
            Msg::Ahead(round, count) => self.ahead_came(round, count),
            Msg::Files(scans, changed) => self.files_came(scans, changed),
            Msg::Counted(count) => self.ahead_learn(count),
            Msg::Updates(id, came) => self.updates_came(id, *came),
            Msg::Upgrade(m) => self.upgrade_msg(m),
            Msg::Wait(came) => self.wait_came(came),
            Msg::Beside(came) => self.beside_came(came),
            Msg::Update(e) => self.update_event(e),
            Msg::Place(e) => self.place_event(e),
            Msg::Search(m) => self.catalog_msg(m),
            Msg::Finder(b) => self.finder_built(b),
            Msg::Care(m) => self.care_msg(m),
            Msg::Incoming(got) => self.incoming_got(got),
            Msg::Space(e) => self.space_msg(e),
            Msg::History(r) => self.history_msg(r),
            Msg::Profiles(mut list, sel, was) => {
                let previous = self.profile().cloned();
                let picked = self.profiles.get(self.sel);
                self.sel = follow(&list, &self.profiles, picked.map(|p| p.id.as_str()), &was, sel);
                if let Some(p) = list.get_mut(self.sel)
                    && picked.is_some_and(|old| old.id == p.id && !old.unconfirmed)
                {
                    p.unconfirmed = false;
                }
                self.profiles = list;
                self.reset_upgrade();
                if self.profile() != previous.as_ref() {
                    self.report = None;
                    self.catalog.game_changed();
                    self.page.forget_news(); // another game version has other versions of the mods
                }
            }
            Msg::Quiz(m) => self.quiz_msg(m),
            Msg::Sharing(m) => self.sharing_msg(m),
            Msg::Friends(e) => self.friends_event(e),
            Msg::World(m) => self.world_msg(m),
            Msg::MoveWorlds(came) => self.move_worlds_came(came),
            Msg::MoveLost(id, worlds) => self.move_lost_came(id, worlds),
            Msg::Tune(round, target, loaded) => self.tune_answer(round, target, loaded),
            Msg::Options(m) => self.options_msg(m),
            Msg::Memory(m) => self.memory_read(m),
            Msg::Access(s) => self.access_came(s),
            Msg::Own(m) => self.own_msg(m),
            Msg::Ai(m) => self.ai_msg(m),
        }
    }

    /// A report came: a first look (`done` false) or the full one, after Modrinth.
    fn report_came(&mut self, mut r: Box<Report>, done: bool) {
        if let (false, Some(old)) = (done, &self.report)
            && old.profile == r.profile
        {
            r.keep_from(old);
        }
        self.starter_mark(&mut r); // the launcher about to start another game is a problem too
        if let (true, Some(before)) = (done, &self.home.fixing) {
            // Problems gone after a batch of changes: their cards fold away instead of vanishing.
            let now = self.ctx.input(|i| i.time);
            let left: Vec<String> = game::causes::problems(&r).iter().map(game::causes::Card::key).collect();
            let gone = before.iter().filter(|(key, _)| !left.contains(key)).map(|(_, title)| (title.clone(), now));
            self.home.faded.extend(gone);
            self.home.fixing = None;
        }
        // Shown as they are: told about are only crashes the watch reads again (`crashes_came`).
        self.known.mark(&self.root, &r.profile, &mut r.crashes);
        self.play.crashes.news(&r.crashes);
        // The number stays while it is counted anew (`ahead_frame`).
        if let (true, Some(old)) = (done, &self.report) && old.profile == r.profile {
            r.ahead = old.ahead.clone();
        }
        self.report = Some(*r);
        self.scans += 1;
        if done {
            self.reading = false;
            self.lan_scanned();
            self.options_scanned();
            self.space_scanned(); // the disk, counted in the background
            self.quiz_scanned(); // a loader put in by its own installer: back to «Подобрать моды»
            self.updates_scanned();
            self.ahead_scanned();
        }
    }

    /// A game read: shown when it is the game shown and no later reading of it came already; else kept for the queue's
    /// next task in that game, or let go.
    fn report_arrived(&mut self, root: PathBuf, n: u64, r: Box<Report>, done: bool) {
        self.told_after(&root, &r);
        if self.root == root && n < self.fresh {
            return; // before updating even the installation's version
        }
        // An installation with a folder of its own after a new loader: its version is as the report has it now.
        if !r.profile.install.is_empty()
            && let Some(g) = self.games.iter_mut().find(|g| g.dir == root && g.profile.install == r.profile.install)
        {
            let moved = g.profile.mc != r.profile.mc;
            g.profile = r.profile.clone();
            if moved && self.root == root {
                self.reset_upgrade(); // the newer versions are others now
            }
        }
        // check() scans an empty installation with the default profile. Only its own reply can finish it.
        let matches = match self.profile() {
            Some(p) => p == &r.profile,
            None => self.reading && n == self.fresh && r.profile == Profile::default(),
        };
        if self.root == root && matches {
            self.fresh = n;
            self.report_came(r, done);
        } else if done && self.queue.busy_with(&root) {
            self.queue.reports.insert(root, *r);
        }
    }

    /// What a task's worker sent: its files and waits go to the queue; its end shows its message and starts the next.
    fn queue_event(&mut self, e: queue::Event) {
        let ended = match &e {
            queue::Event::Applied(id, a) => {
                self.support.applied(*id, a);
                Some((*id, a.batch.clone(), a.failed, a.dangers.clone(), a.freed))
            }
            _ => None,
        };
        let checked = if let queue::Event::Checked(id) = &e { Some(*id) } else { None };
        let deferred = matches!(e, queue::Event::MissingVersion(..));
        self.queue.on(e);
        if deferred { self.next_task(); }
        self.queue_forget();
        if let Some((id, batch, failed, dangers, freed)) = ended {
            self.task_applied(id, batch, failed, dangers, freed);
        }
        if let Some(id) = checked {
            self.support.checked(&self.root, id, &self.queue.tasks);
            self.told_over(id);
            self.lan_scanned(); // a friend's pack put in: its task is over now
            self.queue.reports.retain(|root, _| self.queue.tasks.iter().any(|t| t.active() && &t.game.root == root));
            // «Играть после установки»: the shown game's work is done.
            if self.queue.play_after && !self.queue.busy_with(&self.root) {
                self.queue.play_after = false;
                self.launch_game();
            }
            self.next_task();
        }
    }

    /// The backup folders whose rest a task took up (a pause): their journals offer it no more at the next start. Written
    /// off the window's thread; closed before that, the next start offers it once all the same (`queue::left`).
    pub(crate) fn queue_forget(&mut self) {
        let folders = std::mem::take(&mut self.queue.forget);
        if !folders.is_empty() {
            std::thread::spawn(move || folders.iter().for_each(|b| changes::forget_left(b)));
        }
    }

    /// A task's fixes are done: its backup (if it moved files), how many fixes failed, the files the antivirus kept out.
    fn task_applied(&mut self, id: u64, batch: Option<PathBuf>, failed: usize, dangers: Vec<String>, freed: u64) {
        let Some(t) = self.queue.tasks.iter().find(|t| t.id == id) else { return };
        let (game, total, undo, holds) = (t.game.clone(), t.fixes.len(), t.undo.clone(), t.holds());
        let stopped = t.stopped();
        let rollback = match t.fixes.as_slice() {
            [Fix::Rollback(req)] if game.root == self.root && self.profile() == Some(&req.profile) => Some(req.clone()),
            _ => None,
        };
        self.lan_blocked(id, &dangers);
        self.ask.danger.extend(dangers); // their window says why they did not go in
        self.setup.memory.forget(); // the launcher's settings may have changed
        self.tune_applied(id); // the settings shown may have been saved or put back
        let now = self.ctx.input(|i| i.time);
        match batch.as_deref().and_then(changes::batch) {
            _ if game.at.is_some() || game.root != self.root => {} // the first page tells only the game shown
            Some(b) => self.home.last = Some((b, now)),
            // Nothing new to undo; but a cleaning may have taken the newest change away.
            None if self.home.last.as_ref().is_some_and(|(b, _)| !b.path.is_dir()) => self.home.last = changes::newest(&self.root).map(|b| (b, now)),
            None => {}
        }
        self.history_changed(); // an undo, or a backup deleted
        self.ai_look(); // what an AI app did by itself may be taken back
        // An installation made or taken away: the list of games is read again (one taken away while shown gives way).
        if self.queue.tasks.iter().any(|t| t.id == id && t.fixes.iter().any(|f| f.makes_game() || matches!(f, Fix::Unmake { .. }))) {
            self.games_again();
        }
        // Paused with work left: the line above the page says so; a note "done" would not be true.
        if !holds && let Some(req) = rollback {
            if let Some(path) = &batch && failed == 0 {
                self.home.replacement = Some(Box::new(screens::replacement::Outcome { req, result: Ok(path.clone()) }));
                if matches!(self.tab, Tab::Home | Tab::Mods | Tab::Libraries) {
                    self.close_page();
                    self.tab = Tab::Home;
                }
            }
            if self.home.replacement.as_ref().is_some_and(|o| o.result.is_err()) {
                self.toast.raw = None;
                self.toast.seen = self.log.len();
                return;
            }
        }
        if self.move_not_started(id) || self.beside_done(id, holds || stopped) {
            // Its window says more than the message would.
            (self.toast.raw, self.toast.seen) = (None, self.log.len());
        } else if !holds && !(stopped && batch.is_none()) {
            self.done_toast(id, batch, failed, total, undo, game, freed);
        }
    }

    /// Looked at every frame, cheaply: whether the game is open (every few seconds, off the window's thread), a new
    /// Modivi (once a day), the window's size.
    fn upkeep(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if now - self.play.probed > 4.0 {
            self.play.probed = now;
            self.game_probe(now); // and, with its answer, whether it left a new crash
            self.starter_probe(); // and what the launcher will start
        }
        self.crash_untold(ctx);
        ctx.request_repaint_after(std::time::Duration::from_secs(4));
        self.update_frame();
        self.wait_frame();
        // A maximized window keeps the size it had before, for next time.
        if let Some((size, max)) = ctx.input(|i| i.viewport().inner_rect.map(|r| (r.size(), i.viewport().maximized.unwrap_or(false)))) {
            let keep = if max { self.window.map_or(size, |w| w.0) } else { size };
            self.window = Some((keep, max));
        }
    }

    /// Whether the game shown is open, asked off the window's thread: where its jar is held, Windows' Restart Manager
    /// tells who holds it, and that takes a tenth of a second (Modivi's own reading holds it too: the 3D view's
    /// pictures, a scan). The answer comes as `Msg::Running`, and the crashes are looked at with it (`crash_probe`).
    fn game_probe(&mut self, now: f64) {
        let Some(p) = self.profile().cloned() else {
            self.play.running = false;
            return self.crash_probe(now);
        };
        if std::mem::replace(&mut self.play.asking, true) {
            return; // the answer to the look before is still coming
        }
        let root = self.root.clone();
        self.spawn(move || {
            let open = scan::game_running(&root, &p);
            let jar = p.game_jar(&root);
            Msg::Running(root, jar, open)
        });
    }

    /// Whether the game is open, as `game_probe` asked; of a game shown no more, let go.
    fn running_came(&mut self, root: PathBuf, jar: PathBuf, open: bool) {
        self.play.asking = false;
        if root == self.root && self.profile().is_some_and(|p| p.game_jar(&root) == jar) {
            self.play.running = open;
            self.crash_probe(self.ctx.input(|i| i.time));
        }
    }

    /// Ctrl+F: the search box of the list (or of the catalog, or of the settings shown). A world's window has a search
    /// of its own (`map::keys`).
    fn ctrl_f(&mut self, ctx: &egui::Context) {
        if self.world.is_open() || self.tour.is_some() || ctx.memory(|m| m.top_modal_layer().is_some())
            || !ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F))
        {
            return;
        }
        let id = if self.tune.is_some() {
            "tune-search"
        } else {
            if self.page.shown.is_some() || !(is_list(self.tab) || self.tab == Tab::Catalog) {
                self.close_page();
                self.tab = self.lists.tab;
            }
            self.opts.open = None;
            "search"
        };
        ctx.memory_mut(|m| m.request_focus(egui::Id::unique(id)));
    }

    /// The side menu (with «Играть» at its foot but on the first page), the line above the page, and the page.
    fn panels(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        // The menu as wide as its words, or, when they do not fit under each other in a low window (text made big,
        // say), compact: the icons alone (a scroll bar covered it). Told by the height the wide menu
        // took when it was last drawn, with «Играть» under it on every page, so the menu does not change with the page.
        let tall = egui::Id::unique("nav-tall");
        let (menu, card) = ui.ctx().data(|d| d.get_temp::<(f32, f32)>(tall)).unwrap_or_default();
        // The first page has no «Играть» at the foot: till it is drawn on another page, its height is worked out.
        // Else the menu, wide on the first page at start, turned compact once another page was opened.
        let card = if card == 0.0 && self.play.launcher.is_some() { play_card_height(ui) } else { card };
        // Keep room for the list and its filters on a small display. In a tall
        // window there is room for wrapped controls and the menu labels again.
        let compact = (ui.available_width() <= 940.0 && ui.available_height() <= 620.0) || menu + card > ui.available_height();
        let (width, pad) = if compact { (ui::MENU_COMPACT, 12) } else { (ui::MENU_WIDE, 14) };
        self.menu_width = width;
        let side = egui::Frame::new().fill(side_fill(ui)).inner_margin(egui::Margin::symmetric(pad, 0));
        egui::Panel::left("nav").exact_size(width).resizable(false).frame(side).show(ui, |ui| {
            let mut card_now = card;
            if self.tour.is_none() && (self.tab != Tab::Home || self.page.shown.is_some()) && self.play.launcher.is_some() {
                let pad = egui::Frame::new().inner_margin(egui::Margin { left: 0, right: 0, top: 8, bottom: if compact { 10 } else { 14 } });
                let around = ui.clip_rect();
                let shown = egui::Panel::bottom("nav-play").frame(pad).show_separator_line(false).show(ui, |ui| {
                    ui::room(ui, around);
                    self.play_card(ui)
                });
                card_now = shown.response.rect.height();
            }
            // No scroll bar here: it covered the menu. In a window too low even for the compact menu the wheel still
            // scrolls, and a soft fade at the bottom shows there is more below.
            let out = egui::ScrollArea::vertical().id_salt("nav").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).roomy(ui, |ui| self.sidebar(ui));
            if !compact && (out.content_size.y, card_now) != (menu, card) {
                ui.ctx().data_mut(|d| d.insert_temp(tall, (out.content_size.y, card_now)));
                ui.ctx().request_discard("the side menu's height"); // the compact one, if it does not fit, from this frame
            }
            let below = out.content_size.y - out.inner_rect.height() - out.state.clamped_offset().y;
            if below > 1.0 {
                let r = out.inner_rect;
                fade(ui.painter(), egui::Rect::from_min_max(egui::pos2(r.left() - 14.0, r.bottom() - 44.0), egui::pos2(r.right() + 14.0, r.bottom())), side_fill(ui));
            }
        });
        if self.tour.is_some() && !ui.is_enabled() {
            let body = egui::Frame::new().fill(ui.visuals().panel_fill).inner_margin(egui::Margin::symmetric(28, 14));
            egui::CentralPanel::default().frame(body).show(ui, |ui| self.learning_page(ui));
            return;
        }
        let top = egui::Frame::new().fill(ui.visuals().panel_fill).inner_margin(egui::Margin::symmetric(28, 2));
        egui::Panel::top("top").frame(top).show_separator_line(false).show(ui, |ui| self.queue_line(ui));
        let body = egui::Frame::new().fill(ui.visuals().panel_fill).inner_margin(egui::Margin { left: 28, right: 28, top: 2, bottom: 12 });
        egui::CentralPanel::default().frame(body).show(ui, |ui| self.content(ui, fixes));
    }
}

/// «Проверить снова», on the first page and over each list. Whether it was pressed: the game is read again then
/// (`App::games_again`), and the page stays as it is.
fn again_button(ui: &mut egui::Ui, reading: bool) -> bool {
    ui.add_enabled(!reading, Button::new((icons::atom(Icon::Refresh, 15.0), t!("main-refresh")))).tip(t!("main-refresh.tip")).clicked()
}

/// How tall «Играть» at the foot of the wide menu is (`App::play_card` in `App::panels`): the frame around it, the
/// game's name and the button.
fn play_card_height(ui: &egui::Ui) -> f32 {
    8.0 + 14.0 + 2.0 * 12.0 + ui.text_style_height(&egui::TextStyle::Small) + ui.spacing().item_spacing.y + 40.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::accesskit::{Action, Node, Role, TreeUpdate};

    /// What a screen reader is given (AccessKit, as it is built while a reader listens): on the first page, in the
    /// list of mods, in «Специальные возможности», in its welcome and in a world's window every place Tab can reach
    /// has a name. A switch, a tick box, a row or a button of an icon without one is only "button" or "check box" to
    /// the one who listens.
    #[test]
    fn every_stop_has_a_name() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("reader-names");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        // Never another launcher's game, no tour, no update check, the lists over the map open.
        let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","world_lists":true,"access":{"welcomed":true}}"#;
        std::fs::write(root.join("modivi/settings.json"), settings).unwrap();
        // A world of two dimensions, a region file each (what is in the chunk does not matter here).
        let region = crate::world::region::tests::region(&[(0, 2, crate::world::region::tests::zlib(b"x"), 1)]);
        for dim in ["region", "DIM-1/region"] {
            std::fs::create_dir_all(root.join("saves/Мир").join(dim)).unwrap();
            std::fs::write(root.join("saves/Мир").join(dim).join("r.0.0.mca"), &region).unwrap();
        }
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut sodium = crate::testkit::item("mods/sodium-0.6.jar", crate::testkit::fabric("sodium", "0.6"));
        sodium.local.name = "Sodium".into();
        let mut off = crate::testkit::item("mods/appleskin-3.0.jar.disabled", crate::testkit::fabric("appleskin", "3.0"));
        off.enabled = false;
        let mut api = crate::testkit::item("mods/fabric-api-0.120.jar", crate::testkit::fabric("fabric-api", "0.120"));
        api.library = true;
        let pack = Item { kind: Kind::Pack, path: "resourcepacks/Faithful.zip".into(), file: "Faithful.zip".into(), enabled: true, ..Default::default() };
        let shader = Item { kind: Kind::Shader, path: "shaderpacks/BSL.zip".into(), file: "BSL.zip".into(), enabled: true, ..Default::default() };
        let issue = model::Issue { cause: None, level: model::Level::Warn, text: "Лишняя копия".into(), fix: Some(("Убрать".into(), Fix::Backup("mods/sodium-0.6.jar".into()))), link: None, site: None, off: false };
        let world = world::mods::World { name: "Мир".into(), known: true, played: 1, ..Default::default() };
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![sodium, off, api, pack, shader], issues: vec![issue], worlds: vec![world], online: Some(String::new()), ..Default::default() });
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let named = |n: &Node| n.label().is_some_and(|l| !l.trim().is_empty()) || !n.labelled_by().is_empty() || (n.role() == Role::Label && n.value().is_some());
        let unnamed = |t: &TreeUpdate| -> Vec<String> {
            t.nodes.iter().filter(|(_, n)| n.supports_action(Action::Focus) && !named(n)).map(|(_, n)| format!("{:?} at {:?}", n.role(), n.bounds())).collect()
        };
        let stops = |t: &TreeUpdate| t.nodes.iter().filter(|(_, n)| n.supports_action(Action::Focus)).count();

        for _ in 0..3 {
            draw(&mut app, Vec::new());
        }
        let home = draw(&mut app, Vec::new());
        assert!(stops(&home) > 10, "the first page has its buttons");
        assert_eq!(unnamed(&home), Vec::<String>::new(), "the first page");

        (app.tab, app.lists.tab) = (Tab::Mods, Tab::Mods);
        draw(&mut app, Vec::new());
        let list = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&list), Vec::<String>::new(), "the list of mods");
        let label = |t: &TreeUpdate, role: Role| t.nodes.iter().filter(|(_, n)| n.role() == role).filter_map(|(_, n)| n.label().map(str::to_string)).collect::<Vec<_>>();
        assert!(label(&list, Role::Switch).contains(&"Sodium".to_string()), "a mod's switch says the mod: {:?}", label(&list, Role::Switch));
        assert!(label(&list, Role::Button).iter().any(|l| l == "appleskin, 3.0, выключен"), "a row says its mod, version and that it is off");
        assert!(label(&list, Role::Tab).iter().any(|l| l.starts_with("Моды, ")), "the tabs say their counts");
        let named_so = |t: &TreeUpdate, name: &str| t.nodes.iter().any(|(_, n)| n.label() == Some(name));

        // «Ещё»: each card says its name.
        app.tab = Tab::More;
        draw(&mut app, Vec::new());
        let more = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&more), Vec::<String>::new(), "«Ещё»");
        assert!(named_so(&more, &crate::game::space::tile().0), "a card of «Ещё» says its name");
        assert!(named_so(&more, &t!("setup-title")), "the gear at the top of the menu");
        // «Настройки» and «Поделиться сборкой», pages now; one named selection for the three methods.
        for (tab, what) in [(Tab::Settings, "«Настройки»"), (Tab::Share, "«Поделиться сборкой»")] {
            app.sub_page(tab);
            draw(&mut app, Vec::new());
            let page = draw(&mut app, Vec::new());
            assert_eq!(unnamed(&page), Vec::<String>::new(), "{what}");
            if tab == Tab::Share {
                let picks = label(&page, Role::Button).into_iter().filter(|l| l.ends_with(&t!("sharing-pick"))).collect::<std::collections::BTreeSet<_>>();
                assert_eq!(picks.len(), 1, "{picks:?}");
                assert_eq!(label(&page, Role::RadioButton).len(), 3);
            }
        }

        // «Настройки модов»: each mod or shader pack a button by its name.
        app.open_tune(settings::Target::All);
        draw(&mut app, Vec::new());
        let tune = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&tune), Vec::<String>::new(), "«Настройки модов»");
        assert!(label(&tune, Role::Button).contains(&"BSL".to_string()), "the shader pack's row: {:?}", label(&tune, Role::Button));
        app.tune = None;

        // «Свой сервер»: a server with a mod only for the game, the comparison and its groups.
        let mut hud = crate::testkit::item("server/mods/hud.jar", crate::testkit::fabric("hud", "1.0"));
        hud.local.env = "client".into();
        let extra = model::Issue { cause: None, level: model::Level::Warn, text: t!("scan-client-only", name = "hud"), fix: Some((t!("scan-fix-remove"), Fix::Backup("server/mods/hud.jar".into()))), link: None, site: None, off: false };
        let sodium_there = crate::testkit::item("server/mods/sodium-0.5.jar", crate::testkit::fabric("sodium", "0.5"));
        let server = own_server::Server { root: root.join("server"), engine: own_server::Engine::Fabric, profile: crate::testkit::fabric_game(), eula: Some(false), port: 25565, ..Default::default() };
        let sr = Report { profile: crate::testkit::fabric_game(), items: vec![hud, sodium_there], copy_of: vec![None, None], issues: vec![extra], ..Default::default() };
        app.own.show(server, sr);
        app.sub_page(Tab::OwnServer);
        draw(&mut app, Vec::new());
        let own = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&own), Vec::<String>::new(), "«Свой сервер»");
        assert!(named_so(&own, &t!("own_server-to-server")) && named_so(&own, &t!("own_server-eula-read")), "its buttons");
        // A word with a dotted line is reached by Tab, and a reader hears it (a label's words are its value) and what
        // it means.
        let address = own.nodes.iter().find(|(_, n)| n.value() == Some("127.0.0.1:25565")).map(|(_, n)| n);
        assert_eq!(address.and_then(|n| n.description()), Some(crate::i18n::text("term-address", None).as_str()), "the address explains itself");
        assert!(address.is_some_and(|n| n.supports_action(Action::Focus)), "Tab reaches it");

        // «Специальные возможности»: the same choices in each part are told apart by the part's name.
        app.tab = Tab::Access;
        draw(&mut app, Vec::new());
        let section = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&section), Vec::<String>::new(), "«Специальные возможности»");
        assert!(named_so(&section, "Контрастный режим: Как в системе") && named_so(&section, "Размер текста: 200%"));
        assert!(label(&section, Role::Switch).contains(&"Сообщения не исчезают сами".to_string()));

        // The welcome, as when the system has all of it on: named, each tick saying what it is for, «Продолжить» with
        // the keys. Enter closes it, and it is not shown again.
        app.access.wish.welcomed = false;
        app.access_came(access::System { contrast: true, text: 1.25, calm: true, notice: Some(30), reader: true, keys: false });
        assert!(app.access.welcoming());
        draw(&mut app, Vec::new());
        let welcome = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&welcome), Vec::<String>::new(), "the welcome");
        assert!(named_so(&welcome, "Специальные возможности"), "the welcome's name");
        let ticks: Vec<String> = label(&welcome, Role::CheckBox).into_iter().filter(|l| l.starts_with("Использовать в Modivi: ")).collect();
        assert!(ticks.len() == 4 && ticks.contains(&"Использовать в Modivi: Контрастный режим".to_string()), "{ticks:?}");
        let focused = welcome.nodes.iter().find(|(id, _)| *id == welcome.focus).and_then(|(_, n)| n.label());
        assert_eq!(focused, Some("Продолжить"), "«Продолжить» has the keys");
        let enter = egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        draw(&mut app, vec![enter]);
        assert!(!app.access.welcoming() && app.access.wish.welcomed, "Enter closed it for good");
        app.access_came(access::System::default()); // the usual look again

        // A world without level.dat opens as survival, in fair play, which has no slice; with fair play off, as
        // remembered for the world, the height's slider is there.
        let world = root.join("saves/Мир");
        crate::game::prefs::save_setting(&root, crate::game::prefs::WORLD_FAIR, serde_json::json!({ world.to_string_lossy(): false }));
        app.open_world(&world);
        let map = (0..6000).find_map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            let t = draw(&mut app, Vec::new());
            t.nodes.iter().any(|(_, n)| n.role() == Role::Slider).then_some(t)
        });
        // Once read, the map is drawn with what is over it: its height's slider among the rest.
        let map = map.expect("the world's map came, with its controls");
        assert_eq!(unnamed(&map), Vec::<String>::new(), "the world's window");
        assert!(label(&map, Role::Slider).contains(&"Высота".to_string()), "the height's slider is named");
        assert!(label(&map, Role::Image).contains(&"Карта мира".to_string()), "the map is named");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The line above the page says that a pack is being read (no note with a tick that goes away), until its answer
    /// comes; a failure at the bottom stays until it is closed, a plain message goes by itself.
    #[test]
    fn the_line_says_a_pack_is_read_and_failures_stay() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("line-pack");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        let mut win = crate::testkit::Window::new(&ctx, 1280.0, 820.0);
        app.sharing.reading = true;
        let t = win.settle(&mut app);
        assert!(crate::testkit::node(&t, &t!("queue-line-pack")).is_some(), "the line says it");
        app.sharing_msg(share::view::Msg::Plan(0, Err("io: No connection could be made (os error 10061)".into())));
        assert!(!app.sharing.reading);
        let failure = app.log.last().cloned().unwrap();
        assert!(failure.starts_with("Не получилось открыть сборку") && !failure.contains("os error"), "said in words: {failure}");
        let t = win.settle(&mut app);
        assert!(crate::testkit::node(&t, &t!("queue-line-pack")).is_none(), "and no more");
        assert!(crate::testkit::node(&t, &t!("ui-details")).is_some(), "the error as it came is under «Подробности»");
        win.later(120.0);
        let t = win.settle(&mut app);
        assert!(crate::testkit::node(&t, &failure).is_some(), "the failure is still there");
        // A file of this computer that failed is no network's: it is told in its own words, the system's under «Подробности».
        app.toast.now = None;
        let held = std::io::Error::from_raw_os_error(if cfg!(windows) { 32 } else { 26 }).to_string();
        app.sharing_msg(share::view::Msg::Plan(0, Err(held.clone())));
        let said = app.log.last().cloned().unwrap();
        assert!(said.contains(&t!("fault-held")) && !said.contains("os error") && !said.contains("Modrinth"), "{said}");
        let t = win.settle(&mut app);
        assert!(crate::testkit::node(&t, &said).is_some() && crate::testkit::node(&t, &t!("ui-details")).is_some(), "the system's words under «Подробности»");
        app.toast.now = None;
        app.log.push(t!("sharing-copied"));
        win.settle(&mut app);
        win.later(120.0);
        let t = win.settle(&mut app);
        assert!(crate::testkit::node(&t, &t!("sharing-copied")).is_none(), "a plain message went");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The installations read again (Modivi's window come back to): a new one comes into the list, and the one shown
    /// stays shown though its place in the list moved, and though the list was read without it while its folder is
    /// still there (a launcher's list read short).
    #[test]
    fn installations_read_again_keep_the_one_shown() {
        let root = crate::testkit::game_folder("games-again");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let inst = |name: &str| others::Instance { name: name.into(), dir: root.join(name), profile: crate::testkit::fabric_game(), played: 0 };
        (app.games, app.game) = (vec![inst("A")], Some(0));
        app.games_listed(vec![inst("B"), inst("A")]);
        assert_eq!(app.games.len(), 2);
        assert_eq!(app.game, Some(1), "still «A»");
        std::fs::create_dir_all(root.join("A")).unwrap();
        app.games_listed(vec![inst("B")]);
        assert_eq!(app.game.map(|k| app.games[k].name.as_str()), Some("A"), "read short: «A» stays");
        assert_eq!(app.root, root, "the same game, nothing switched");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A screen reader hears what a button is for where its words alone do not say it: the arrow that unfolds what is
    /// new in an update, «Не ставить» of a task in «Ход работы»; no stop is left without a name.
    #[test]
    fn buttons_say_what_they_are_for() {
        use eframe::egui::accesskit::{Action, Role};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("named-buttons");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        let mut win = crate::testkit::Window::new(&ctx, 1280.0, 820.0);
        let line = "Sodium: с 0.9.0 до 0.9.4".to_string();
        let choice = |text: &str| Choice { look: None, group: "", text: text.into(), more: "Быстрее рисует воду.".into(), fix: Fix::Backup(root.join("mods/s.jar")), on: true };
        app.ask.open = Some(Confirm { title: "Обновить 2 файла?".into(), ok: "Обновить".into(), choices: vec![choice(&line), choice("Iris: с 1 до 2")], ..Default::default() });
        let t = win.settle(&mut app);
        let unnamed: Vec<String> = t.nodes.iter().filter(|(_, n)| n.supports_action(Action::Focus) && n.label().is_none_or(|l| l.trim().is_empty()) && n.labelled_by().is_empty() && n.value().is_none()).map(|(_, n)| format!("{:?}", n.role())).collect();
        assert_eq!(unnamed, Vec::<String>::new(), "every stop has a name");
        assert!(crate::testkit::node(&t, &t!("windows-news-of", name = &line)).is_some_and(|n| n.role() == Role::Button), "the arrow says whose news it unfolds");
        app.ask.open = None;
        let g = queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: "26.3".into() };
        let nothing = root.join("mods/nothing.jar");
        let a = app.queue.push("Обновить 4 мода".into(), g.clone(), vec![Fix::Backup(nothing.clone())], Default::default());
        app.queue.get(a).unwrap().state = queue::State::Runs;
        app.queue.push("Поставить Xaero's World Map".into(), g, vec![Fix::Backup(nothing)], Default::default());
        app.queue.open = true;
        let t = win.settle(&mut app);
        // The task is said as the panel says it (here with its game, which is not the one shown).
        let named = t!("queue-button-named", button = t!("queue-remove"), task = "Поставить Xaero's World Map");
        let start = named.trim_end_matches('»');
        assert!(t.nodes.iter().any(|(_, n)| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with(start))), "«{named}»");
        app.queue.tasks.clear();
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Closed while paused (no question then), the work held is kept and offered at the next start.
    #[test]
    fn closing_while_paused_keeps_the_work() {
        let root = crate::testkit::game_folder("paused-close");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let g = queue::Game { root: root.clone(), p: app.profile().cloned().unwrap_or_default(), at: None, name: String::new() };
        app.queue.push("Обновить".into(), g, vec![Fix::Backup(root.join("mods/a.jar"))], Default::default());
        app.queue.pause();
        assert!(!app.queue.busy(), "nothing at work: closing asks nothing");
        eframe::App::on_exit(&mut app, None);
        let l = queue::left(&root).expect("kept for next time");
        assert_eq!(l.tasks.len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Closed while a game is only read again after its task: nothing is asked, and what is not done is still kept: the
    /// rest of a task paused before its first change, and a task waiting for the player. Not a task done whole or
    /// cancelled.
    #[test]
    fn closing_while_the_game_is_read_keeps_the_work() {
        let root = crate::testkit::game_folder("read-close");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        let g = queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: String::new() };
        let fix = |name: &str| Fix::Backup(root.join("mods").join(name));
        let q = &mut app.queue;
        let paused = q.push("Обновить".into(), g.clone(), vec![fix("a.jar")], Default::default());
        q.get(paused).unwrap().state = queue::State::Runs;
        q.pause();
        q.on(queue::Event::Applied(paused, Default::default()));
        for (name, state) in [("b.jar", queue::State::Decide), ("cancelled.jar", queue::State::Stopped)] {
            let id = q.push("Убрать".into(), g.clone(), vec![fix(name)], Default::default());
            q.get(id).unwrap().state = state;
        }
        assert!(q.running().is_some() && !q.cut_short(), "closing asks nothing");
        eframe::App::on_exit(&mut app, None);
        let kept = |root: &Path| queue::left(root).map_or_else(Vec::new, |l| l.tasks.iter().flat_map(|t| t.fixes.clone()).collect());
        assert_eq!(kept(&root), [fix("a.jar"), fix("b.jar")]);
        // Done whole, one of its fixes without luck: «Готово» offers to try that again, the next start does not.
        std::fs::remove_file(crate::game::prefs::home(&root).join("queue.json")).unwrap();
        let q = &mut app.queue;
        q.tasks.clear();
        let done = q.push("Обновить".into(), g, vec![fix("a.jar"), fix("b.jar")], Default::default());
        q.get(done).unwrap().state = queue::State::Runs;
        q.on(queue::Event::Tried(done, Box::new(fix("a.jar")), true));
        q.on(queue::Event::Tried(done, Box::new(fix("b.jar")), false));
        q.on(queue::Event::Applied(done, Default::default()));
        eframe::App::on_exit(&mut app, None);
        assert_eq!(kept(&root), []);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An update in its question is the mod as the lists show it: its tick says the whole line to a screen reader, and
    /// «Что нового» beside it says whose news it is.
    #[test]
    fn an_update_is_shown_as_its_mod() {
        use eframe::egui::accesskit::Role;
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("update-face");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut sodium = crate::testkit::item("mods/sodium-0.9.0.jar", crate::testkit::fabric("sodium", "0.9.0"));
        sodium.local.name = "Sodium".into();
        sodium.project = Some(model::Project { title: "Sodium".into(), description: "Рисует быстрее.".into(), ..Default::default() });
        sodium.current = Some(model::Remote { project: "AANobbMI".into(), date: "2026-10-01".into(), ..Default::default() });
        let new = model::Remote { project: "AANobbMI".into(), version: "0.9.4".into(), channel: "release".into(), date: "2026-11-01".into(), changelog: "Быстрее рисует воду.".into(), ..Default::default() };
        let path = sodium.path.clone();
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![sodium], online: Some(String::new()), ..Default::default() });
        app.ask.precheck = false;
        app.request(vec![Fix::Update { kind: Kind::Mod, old: path, new }]);
        let choice = app.ask.open.as_ref().and_then(|c| c.choices.first()).cloned().expect("a question");
        let look = choice.look.clone().expect("the mod's look");
        assert_eq!((look.name.as_str(), look.about.as_str()), ("Sodium", "Рисует быстрее."));
        let mut win = crate::testkit::Window::new(&ctx, 1280.0, 820.0);
        let t = win.settle(&mut app);
        assert!(crate::testkit::node(&t, &choice.text).is_some_and(|n| n.role() == Role::CheckBox), "the tick says the line");
        assert!(crate::testkit::node(&t, &t!("windows-news-of", name = "Sodium")).is_some(), "«Что нового» says whose");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The keyboard and windows over the page: a question takes the focus as it opens, so Tab and a screen reader are
    /// in it at once, and gives it back to the page's button on Esc; in «Что менял Modivi» Tab goes along an entry
    /// from left to right, «Вернуть как было» before the bin.
    #[test]
    fn the_keyboard_goes_into_windows() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("reader-windows");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#;
        std::fs::write(root.join("modivi/settings.json"), settings).unwrap();
        // One change to undo: a mod that went to the backup.
        std::fs::create_dir_all(root.join("modivi/backup/2026-11-19_10-00-00/mods")).unwrap();
        std::fs::write(root.join("modivi/backup/2026-11-19_10-00-00/mods/old.jar"), b"jar").unwrap();
        changes::write_journal(&root, "2026-11-19_10-00-00", &[changes::Undo { dir: "mods".into(), old: Some("old.jar".into()), ..Default::default() }]);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let key = |key: egui::Key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        let focused = |t: &TreeUpdate| t.nodes.iter().find(|(id, _)| *id == t.focus).and_then(|(_, n)| n.label()).unwrap_or_default().to_string();
        app.tab = Tab::More;
        for _ in 0..3 {
            draw(&mut app, Vec::new());
        }
        // Tab to something on the page, then a question opens over it.
        let mut page = String::new();
        for _ in 0..3 {
            page = focused(&draw(&mut app, vec![key(egui::Key::Tab)]));
        }
        assert!(!page.is_empty(), "Tab reached the page");
        app.ask.open = Some(Confirm { title: "Убрать 2 файла?".into(), ok: "Убрать".into(), fixes: Vec::new(), ..Default::default() });
        let mut inside = String::new();
        for _ in 0..3 {
            inside = focused(&draw(&mut app, Vec::new()));
        }
        assert!(["Убрать", "Отмена", "Закрыть"].contains(&inside.as_str()), "the focus is in the question, on «{inside}»");
        draw(&mut app, vec![key(egui::Key::Escape)]);
        draw(&mut app, Vec::new());
        assert!(app.ask.open.is_none(), "Esc closed the question");
        assert_eq!(focused(&draw(&mut app, Vec::new())), page, "the focus is back where it was");

        app.open_history();
        let listed = (0..6000).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            draw(&mut app, Vec::new());
            app.history.sized()
        });
        assert!(listed, "the history was read");
        let mut order = Vec::new();
        for _ in 0..12 {
            order.push(focused(&draw(&mut app, vec![key(egui::Key::Tab)])));
        }
        let at = |start: &str| order.iter().position(|l| l.starts_with(start)).unwrap_or_else(|| panic!("«{start}» in {order:?}"));
        assert!(at("Управлять копиями") < at("Вернуть как было: "), "{order:?}");
        assert!(!order.iter().any(|s| s.starts_with("Удалить копию навсегда: ")), "{order:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The pages behind «Ещё»: each has «Назад», which takes the keyboard's focus as the page opens (a screen reader
    /// listens here), and its title as a heading; «Назад», Alt+← and the mouse's back button each go back to «Ещё».
    /// «Игра тормозит» has the same head as «Клавиши»; it is left out, as it asks Modrinth as it opens.
    #[test]
    fn pages_go_back() {
        use eframe::egui::accesskit::{ActionRequest, TreeId};
        crate::i18n::set("ru");
        let root = crate::testkit::temp("pages-back");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#;
        std::fs::write(root.join("modivi/settings.json"), settings).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        app.upgrade.versions = Some(Ok(Vec::new())); // not asked of Fabric's server
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        type Open = fn(&mut App);
        let pages: [(String, Open); 8] = [
            (t!("keys-title"), |a| a.opts.open = Some(options::Screen::Keys)),
            (t!("settings-all-title"), |a| a.open_tune(settings::Target::All)),
            (t!("pages-tab-upgrade"), |a| a.sub_page(Tab::Upgrade)),
            (t!("space-title"), |a| a.open_space()),
            (t!("access-title"), |a| a.open_access()),
            (t!("setup-title"), |a| a.open_settings()),
            (t!("sharing-title"), |a| a.sub_page(Tab::Share)),
            (t!("own_server-title"), |a| a.sub_page(Tab::OwnServer)),
        ];
        let back = t!("common-back");
        for way in ["button", "Alt+←", "mouse"] {
            for (title, open) in &pages {
                app.tab = Tab::More;
                draw(&mut app, Vec::new());
                open(&mut app);
                draw(&mut app, Vec::new());
                let t = draw(&mut app, Vec::new());
                assert!(t.nodes.iter().any(|(_, n)| n.role() == Role::Heading && n.label() == Some(title.as_str())), "«{title}» is a heading");
                let focused = t.nodes.iter().find(|(id, _)| *id == t.focus).and_then(|(_, n)| n.label());
                assert_eq!(focused, Some(back.as_str()), "«{title}»: the focus on «Назад»");
                let event = match way {
                    "button" => egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: t.focus, data: None }),
                    "Alt+←" => egui::Event::Key { key: egui::Key::ArrowLeft, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::ALT },
                    _ => egui::Event::PointerButton { pos: egui::pos2(900.0, 500.0), button: egui::PointerButton::Extra1, pressed: true, modifiers: Default::default() },
                };
                draw(&mut app, vec![event]);
                draw(&mut app, Vec::new());
                assert!(app.tab == Tab::More && app.tune.is_none() && app.opts.open.is_none(), "«{title}»: {way} went back");
            }
        }
        // Opened from elsewhere, «Назад» goes back there.
        app.tab = Tab::Crashes;
        app.open_space();
        draw(&mut app, Vec::new());
        let key = egui::Event::Key { key: egui::Key::ArrowLeft, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::ALT };
        draw(&mut app, vec![key]);
        assert!(app.tab == Tab::Crashes, "back to the crashes it was opened from");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// One press is one step back: two «Назад» drawn in one frame do not both go (the mouse's back button is not
    /// consumed as a key is), and a mod's page opened over «Новая версия игры» goes back to it, not further.
    #[test]
    fn one_press_one_step_back() {
        crate::i18n::set("ru");
        let extra = || egui::Event::PointerButton { pos: egui::pos2(900.0, 500.0), button: egui::PointerButton::Extra1, pressed: true, modifiers: Default::default() };
        let alt_left = || egui::Event::Key { key: egui::Key::ArrowLeft, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::ALT };
        // Two «Назад» in one frame, as a page over a page could have them.
        let bare = egui::Context::default();
        let mut time = 0.0;
        let mut both = |events: Vec<egui::Event>| -> usize {
            time += 0.1;
            let mut went = 0;
            let input = egui::RawInput { time: Some(time), events, ..Default::default() };
            let mut out = bare.run_ui(input, |ui| went += [ui::back_button(ui, "a"), ui::back_button(ui, "b")].into_iter().filter(|b| *b).count());
            out.textures_delta.clear();
            went
        };
        both(Vec::new());
        assert_eq!(both(vec![extra()]), 1, "the mouse's back button: one step");
        assert_eq!(both(vec![alt_left()]), 1, "Alt+←: one step");
        assert_eq!(both(Vec::new()), 0);

        let root = crate::testkit::temp("one-step-back");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#;
        std::fs::write(root.join("modivi/settings.json"), settings).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        app.upgrade.versions = Some(Ok(Vec::new())); // not asked of Fabric's server
        let mut frame = eframe::Frame::_new_kittest();
        let mut draw = |app: &mut App, events: Vec<egui::Event>| {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
        };
        app.tab = Tab::More;
        draw(&mut app, Vec::new());
        app.sub_page(Tab::Upgrade);
        draw(&mut app, Vec::new());
        // A mod's page over it (no project: nothing is asked of Modrinth).
        app.page.shown = Some(mod_page::Page { item: None, project: String::new(), kind: Kind::Mod, author: String::new(), back: Tab::Upgrade, from: None });
        draw(&mut app, Vec::new());
        draw(&mut app, vec![extra()]);
        draw(&mut app, Vec::new());
        assert!(app.page.shown.is_none() && app.tab == Tab::Upgrade, "back on «Новая версия игры», not further");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// While a list is open over a page (a drop-down here; the languages under the globe are one too), Alt+← and the
    /// mouse's back button only close it; the next press goes back.
    #[test]
    fn back_keys_close_a_list_first() {
        use eframe::egui::accesskit::{ActionRequest, TreeId};
        crate::i18n::set("ru");
        let root = crate::testkit::temp("back-closes-list");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#;
        std::fs::write(root.join("modivi/settings.json"), settings).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        app.upgrade.versions = Some(Ok(vec![("26.4".into(), true)])); // a list to pick from, not asked of Fabric's server
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        app.tab = Tab::More;
        draw(&mut app, Vec::new());
        app.sub_page(Tab::Upgrade);
        let presses = [
            egui::Event::Key { key: egui::Key::ArrowLeft, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::ALT },
            egui::Event::PointerButton { pos: egui::pos2(900.0, 500.0), button: egui::PointerButton::Extra1, pressed: true, modifiers: Default::default() },
        ];
        for press in &presses {
            draw(&mut app, Vec::new());
            let t = draw(&mut app, Vec::new());
            let list = t.nodes.iter().find(|(_, n)| n.label() == Some(t!("upgrade-target").as_str())).map(|(id, _)| *id).expect("the versions' list");
            draw(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: list, data: None })]);
            draw(&mut app, Vec::new());
            assert!(egui::Popup::is_any_open(&ctx), "the list is open");
            draw(&mut app, vec![press.clone()]);
            draw(&mut app, Vec::new());
            assert!(!egui::Popup::is_any_open(&ctx) && app.tab == Tab::Upgrade, "{press:?} only closed the list");
        }
        draw(&mut app, vec![presses[0].clone()]);
        draw(&mut app, Vec::new());
        assert!(app.tab == Tab::More, "the next press goes back");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Tab never leaves the window's edge behind: what it reaches scrolls into sight, on every page and in the menu, in
    /// the smallest window. egui does not scroll by itself: in «Ещё» and «Настройки» the focus went on unseen.
    #[test]
    fn tab_stays_in_sight() {
        crate::i18n::set("ru");
        let mut lost: Vec<String> = Vec::new();
        for (height, tabs) in [(560.0, &[(Tab::More, "Ещё"), (Tab::Settings, "Настройки"), (Tab::Access, "Доступность"), (Tab::Share, "Поделиться")][..]), (330.0, &[(Tab::More, "Ещё")])] {
            let root = crate::testkit::game_folder(&format!("tab-in-sight-{height}"));
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
            let mut w = crate::testkit::Window::new(&ctx, 900.0, height);
            for &(tab, title) in tabs {
                app.sub_page(tab);
                app.tab = tab;
                w.settle(&mut app);
                let (mut stops, mut first) = (0, None);
                for _ in 0..150 {
                    w.draw_with(&mut app, vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
                    let t = w.settle(&mut app);
                    let Some(r) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { continue };
                    if first == Some(r.id) {
                        break;
                    }
                    first.get_or_insert(r.id);
                    stops += 1;
                    if !r.interact_rect.expand(1.0).contains_rect(r.rect) {
                        let name = t.nodes.iter().find(|(id, _)| *id == t.focus).and_then(|(_, n)| n.label()).unwrap_or_default().to_string();
                        lost.push(format!("{title} {height}: «{name}» {:?}", r.rect));
                    }
                }
                assert!(stops > 8, "{title}: Tab goes round, {stops} stops");
            }
            let _ = std::fs::remove_dir_all(root);
        }
        assert!(lost.is_empty(), "{} out of sight:\n{}", lost.len(), lost.join("\n"));
    }

    /// In a window too low for the side menu's words, the menu is compact: its rows the icons alone, each still named
    /// for a screen reader (and its tip), «Играть» too; in a tall window the words come back.
    #[test]
    fn a_low_window_has_the_compact_menu() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("reader-compact");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#;
        std::fs::write(root.join("modivi/settings.json"), settings).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        app.play.launcher = Some((PathBuf::from("launcher.exe"), Vec::new())); // «Играть» at the foot of the menu
        app.tab = Tab::More;
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, height: f32| -> TreeUpdate {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, height));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let tab_width = |t: &TreeUpdate, name: &str| {
            t.nodes.iter().find(|(_, n)| n.role() == Role::Tab && n.label().is_some_and(|l| l.starts_with(name))).and_then(|(_, n)| n.bounds()).map(|b| b.x1 - b.x0)
        };
        let named = |n: &Node| n.label().is_some_and(|l| !l.trim().is_empty()) || !n.labelled_by().is_empty();
        for _ in 0..3 {
            draw(&mut app, 420.0);
        }
        let low = draw(&mut app, 420.0);
        assert!(tab_width(&low, &t!("main-nav-build")).is_some_and(|w| w < 100.0), "the compact menu in a low window");
        let unnamed: Vec<String> = low.nodes.iter().filter(|(_, n)| n.supports_action(Action::Focus) && !named(n)).map(|(_, n)| format!("{:?} at {:?}", n.role(), n.bounds())).collect();
        assert_eq!(unnamed, Vec::<String>::new());
        assert!(low.nodes.iter().any(|(_, n)| n.role() == Role::Button && n.label() == Some("Играть")), "«Играть» is named");
        draw(&mut app, 900.0);
        let tall = draw(&mut app, 900.0);
        assert!(tab_width(&tall, &t!("main-nav-build")).is_some_and(|w| w > 200.0), "the words come back in a tall window");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The menu is the same on every page, whatever the window's height: at start on the first page (no «Играть» at
    /// its foot) it was wide where the other pages, with «Играть», needed it compact, and it changed as one left.
    /// The card's height worked out for the first page is the one drawn on the others.
    #[test]
    fn the_menu_does_not_change_with_the_page() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("menu-same");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#;
        std::fs::write(root.join("modivi/settings.json"), settings).unwrap();
        for height in (400..=760).step_by(15) {
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
            app.play.launcher = Some((PathBuf::from("launcher.exe"), Vec::new()));
            ctx.enable_accesskit();
            let mut frame = eframe::Frame::_new_kittest();
            let mut time = 0.0;
            let mut width = |app: &mut App| {
                let mut w = None;
                for _ in 0..3 {
                    time += 0.5;
                    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, height as f32));
                    let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), ..Default::default() };
                    let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
                    out.textures_delta.clear();
                    let t = out.platform_output.accesskit_update.take().expect("AccessKit is on");
                    w = t.nodes.iter().find(|(_, n)| n.role() == Role::Tab && n.label().is_some_and(|l| l.starts_with("Ещё"))).and_then(|(_, n)| n.bounds()).map(|b| (b.x1 - b.x0).round());
                }
                w.expect("the menu's «Ещё»")
            };
            let first = width(&mut app);
            app.tab = Tab::More;
            let more = width(&mut app);
            app.tab = Tab::Home;
            let back = width(&mut app);
            assert!(first == more && more == back, "{height} points high: the menu {first}, {more}, {back} wide");
            // Drawn wide on «Ещё», the card was measured: as tall as worked out.
            let drawn = ctx.data(|d| d.get_temp::<(f32, f32)>(egui::Id::unique("nav-tall"))).map(|t| t.1);
            if more > 200.0 {
                let mut worked_out = 0.0;
                ctx.run_ui(egui::RawInput::default(), |ui| worked_out = play_card_height(ui)).textures_delta.clear();
                assert!(drawn.is_some_and(|d| (d - worked_out).abs() < 1.0), "drawn {drawn:?}, worked out {worked_out}");
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Tab goes from left to right through the buttons on the right of a problem («Сайт мода», then «Убрать») and
    /// of «Мои моды»'s title («Мод из файла…», then «Добавить новое»): egui adds that side from its right end.
    #[test]
    fn tab_reads_the_buttons_left_to_right() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("tab-left-to-right");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let issue = model::Issue { cause: None, level: Level::Error, text: "Мод только для игры".into(), fix: Some((t!("scan-fix-remove"), Fix::Backup("mods/a.jar".into()))), link: Some("https://example.com".into()), site: None, off: false };
        app.report = Some(Report { profile: crate::testkit::fabric_game(), issues: vec![issue], online: Some(String::new()), ..Default::default() });
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut order = |app: &mut App| -> Vec<String> {
            let mut seen = Vec::new();
            for k in 0..40 {
                time += 0.5;
                let events = if k < 3 { Vec::new() } else { vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }] };
                let input = egui::RawInput { time: Some(time), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1280.0, 820.0))), events, ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
                out.textures_delta.clear();
                let t = out.platform_output.accesskit_update.take().expect("AccessKit is on");
                seen.extend(t.nodes.iter().find(|(id, _)| *id == t.focus).and_then(|(_, n)| n.label()).map(str::to_string));
            }
            seen
        };
        let at = |seen: &[String], label: String| seen.iter().position(|l| *l == label).unwrap_or_else(|| panic!("«{label}» in {seen:?}"));
        let home = order(&mut app);
        assert!(at(&home, t!("pages-issue-mod-page")) < at(&home, t!("scan-fix-remove")), "{home:?}");
        (app.tab, app.lists.tab) = (Tab::Mods, Tab::Mods);
        let build = order(&mut app);
        assert!(at(&build, t!("pages-build-file")) < at(&build, t!("pages-build-add")), "{build:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Modrinth's silence said on the first page stays inside the window when the window is narrow: the note went on
    /// in one line past its edge (Japanese at 900 points).
    #[test]
    fn the_note_of_modrinth_wraps() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("offline-note");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some("http status: 403".into()), ..Default::default() });
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let note = t!("main-offline-closed");
        let mut right = None;
        for time in 1..5 {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(640.0, 700.0));
            let input = egui::RawInput { time: Some(time as f64), screen_rect: Some(screen), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(&mut app, ui, &mut frame));
            out.textures_delta.clear();
            let t = out.platform_output.accesskit_update.take().expect("AccessKit is on");
            right = t.nodes.iter().find(|(_, n)| n.value() == Some(note.as_str())).and_then(|(_, n)| n.bounds()).map(|b| b.x1);
        }
        assert!(right.is_some_and(|r| r <= 640.0 - 28.0), "the note ends at {right:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn decisions_survive_normal_exit() {
        let root = crate::testkit::game_folder("decision-exit");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        let game = queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: String::new() };
        let old = Fix::Backup(root.join("mods/old.jar"));
        let new = Fix::Backup(root.join("mods/new.jar"));
        queue::keep(&[(game.clone(), String::new(), vec![old.clone()])]);
        app.queue.pause();
        app.queue.push("test".into(), game, vec![new.clone()], Default::default());
        app.queue.tasks[0].state = queue::State::Decide;
        app.queue.go_on();
        eframe::App::on_exit(&mut app, None);
        let left = queue::left(&root).unwrap();
        assert_eq!(left.tasks.iter().flat_map(|t| t.fixes.clone()).collect::<Vec<_>>(), [old, new]);
    }

    /// After a task's versions are read again, the version picked follows the task's only when it was the task's: another
    /// one picked meanwhile (another game shown) stays as it was.
    #[test]
    fn old_profile_results_do_not_replace_a_choice() {
        let root = crate::testkit::game_folder("profile-result");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        let fabric = crate::testkit::fabric_game();
        let neo = Profile { id: "neo".into(), mc: "1.21".into(), loader: "neoforge".into(), ..Default::default() };
        app.profiles = vec![fabric.clone(), neo.clone()];
        app.sel = 0;
        app.game = None;
        app.fresh = 4;
        app.reading = true;
        let report = |profile| Box::new(Report { profile, ..Default::default() });
        app.report_arrived(root.clone(), 3, report(fabric.clone()), true);
        app.report_arrived(root.clone(), 5, report(neo.clone()), true);
        app.report_arrived(root.clone(), 6, report(Profile { unconfirmed: true, ..fabric.clone() }), true);
        app.running_came(root.clone(), neo.game_jar(&root), true);
        assert!(!app.play.running && app.report.is_none() && app.reading);
        app.message(Msg::Profiles(vec![neo, Profile { unconfirmed: true, ..fabric.clone() }], 0, "neo".into()));
        assert_eq!(app.profile(), Some(&fabric));
        assert_eq!(app.sel, 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_version_picked_stays() {
        let p = |id: &str| Profile { id: id.into(), ..Default::default() };
        let (list, before) = ([p("a"), p("b-new")], [p("a"), p("b-old"), p("gone")]);
        assert_eq!(follow(&list, &before, Some("b-old"), "b-old", 1), 1, "the task's: its new version");
        assert_eq!(follow(&list, &before, Some("a"), "b-old", 1), 0, "another one: stays");
        assert_eq!(follow(&list, &before, Some("gone"), "b-old", 1), 1, "gone: the task's");
        assert_eq!(follow(&list, &before, None, "b-old", 1), 1);
        assert_eq!(follow(&list, &before[..1], Some("a"), "b-new", 1), 1, "a first start with mods: the version it brought");
        assert_eq!(follow(&list[..1], &before[..1], Some("a"), "b-new", 0), 0, "it did not come");
    }

    #[test]
    fn a_loader_that_did_not_come_leaves_the_version_shown() {
        let p = |id: &str, ver: &str| Profile { id: id.into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: ver.into(), ..Default::default() };
        let (own, other) = (p("mine", "0.19"), p("fabric-loader-0.20-26.3", "0.20"));
        let came = ("26.3".to_string(), "0.20".to_string());
        let list = [other.clone(), own.clone()];
        assert_eq!(shown_after(&list, 0, &own, None), 1, "the launcher was open: still the player's own");
        assert_eq!(shown_after(&list, 1, &own, Some(&came)), 0, "it came as a version of its own");
        assert_eq!(shown_after(&[other.clone(), p("mine", "0.20")], 0, &own, Some(&came)), 1, "it went into the player's");
        assert_eq!(shown_after(&[other], 0, &own, None), 0, "gone: the launcher's last");
    }

    /// «Доставить остальные» goes through the usual question (several files at once here), not straight into the
    /// queue; and only the shown version's work.
    #[test]
    fn work_left_is_asked_about() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("left-asked");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false}"#).unwrap();
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        let items = ["mods/a.jar", "mods/b.jar"].map(|f| crate::testkit::fabric_mod(f, f, "1", &[], &[]));
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: items.to_vec(), ..Default::default() });
        let fixes = vec![Fix::Backup("mods/a.jar".into()), Fix::Backup("mods/b.jar".into())];
        let saved = |profile: &str| queue::Saved { title: String::new(), profile: profile.into(), fixes: fixes.clone() };
        let l = queue::Left { root: root.clone(), batch: None, tasks: vec![saved("another"), saved("x")] };
        app.deliver_left(&l, "another-version");
        assert!(app.ask.open.is_none() && app.queue.tasks.is_empty(), "nothing of another version");
        app.deliver_left(&l, "x");
        assert!(app.ask.open.is_some(), "asked first");
        assert!(app.queue.tasks.is_empty(), "nothing went in unasked");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An install left from last time keeps its name: Modrinth's id is all that is known of the project by now.
    #[test]
    fn install_left_keeps_its_name() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("left-named");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), ..Default::default() });
        let fix = Fix::Install { project: "A8aBF1Xa".into(), kind: Kind::Pack, have: Vec::new(), version: None };
        let saved = queue::Saved { title: "Поставить rotrBLOCKS".into(), profile: "x".into(), fixes: vec![fix] };
        let l = queue::Left { root: root.clone(), batch: None, tasks: vec![saved] };
        app.queue.pause(); // it waits there: nothing runs
        assert!(!app.deliver_left(&l, "x"), "one install is not asked about");
        assert_eq!(app.queue.tasks[0].title.text(), "Поставить rotrBLOCKS");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The line of work names what goes in as the player saw it: from the catalog, a page or the versions window by the
    /// name pressed, from «Быстрее» by the mod's own. With no name known, how many, never Modrinth's id.
    #[test]
    fn an_install_is_never_named_by_its_id() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("install-names");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), ..Default::default() });
        app.ask.precheck = false;
        let get = |project: &str, kind| Fix::Install { project: project.into(), kind, have: Vec::new(), version: None };
        let title = |app: &App, fixes: &[Fix]| app.task_title(app.report.as_ref(), &root, fixes).text();
        assert_eq!(title(&app, &[get("A8aBF1Xa", Kind::Pack)]), "1 изменение");
        assert_eq!(title(&app, &[get("A8aBF1Xa", Kind::Mod)]), "Поставить 1 мод");
        assert_eq!(title(&app, &[get("AANobbMI", Kind::Mod)]), "Поставить Sodium");
        app.install_checked("A8aBF1Xa".into(), Kind::Pack, "rotrBLOCKS".into(), None, &mut Vec::new());
        assert_eq!(title(&app, &[get("A8aBF1Xa", Kind::Pack)]), "Поставить rotrBLOCKS");
        // A batch with a resource pack in it is not «2 мода».
        assert_eq!(title(&app, &[get("a", Kind::Mod), get("b", Kind::Mod)]), "Поставить 2 мода");
        assert_eq!(title(&app, &[get("a", Kind::Mod), get("b", Kind::Pack)]), "2 изменения");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// What each change says of itself for «Что менял Modivi», as it is asked: the versions before and after, the
    /// problem whose button it is, and an undo told by what it undoes turned round.
    #[test]
    fn changes_say_what_and_why() {
        use changes::Said;
        let root = crate::testkit::temp("said-of");
        let mut sodium = crate::testkit::item("mods/sodium-0.5.8.jar", crate::testkit::fabric("sodium", "0.5.8"));
        sodium.local.name = "Sodium".into();
        let mut iris = crate::testkit::item("mods/iris-1.8.jar", crate::testkit::fabric("iris", "1.8"));
        iris.local.name = "Iris".into();
        let off = Fix::Toggle { kind: Kind::Mod, path: "mods/iris-1.8.jar".into(), on: false };
        let issue = model::Issue { level: Level::Error, text: "«Iris» не работает вместе с «Sodium»".into(), fix: Some(("Выключить".into(), off.clone())), link: None, site: None, off: true, cause: None };
        let r = Report { profile: crate::testkit::fabric_game(), items: vec![sodium, iris], issues: vec![issue], ..Default::default() };
        let up = Fix::Update { kind: Kind::Mod, old: "mods/sodium-0.5.8.jar".into(), new: model::Remote { version: "0.6.0".into(), ..Default::default() } };
        assert_eq!(said_of(&r, &root, &up, None), [Said { name: "Sodium".into(), from: "0.5.8".into(), to: "0.6.0".into(), why: String::new(), ..Default::default() }]);
        assert_eq!(said_of(&r, &root, &off, None), [Said { name: "Iris".into(), from: "1.8".into(), to: String::new(), why: "«Iris» не работает вместе с «Sodium»".into(), ..Default::default() }]);
        let loader = Fix::Loader { version: "0.21.0".into(), mc: "26.3".into() };
        assert_eq!(said_of(&r, &root, &loader, None), [Said { name: "Fabric Loader".into(), from: "0.20.1".into(), to: "0.21.0".into(), why: String::new(), ..Default::default() }]);
        // An undo of that update: told turned round.
        let step = changes::Undo { dir: "mods".into(), old: Some("sodium-0.5.8.jar".into()), new: Some("sodium-0.6.0.jar".into()), ..Default::default() };
        changes::write_journal(&root, "b", &[step]);
        let batch = changes::backup_dir(&root).join("b");
        changes::add_said(&batch, &said_of(&r, &root, &up, None));
        assert_eq!(said_of(&r, &root, &Fix::Restore(batch), None), [Said { name: "Sodium".into(), from: "0.6.0".into(), to: "0.5.8".into(), why: String::new(), ..Default::default() }]);
        // The game's own settings: each value as it is now and as it becomes.
        std::fs::write(crate::game::options::path(&root), "renderDistance:12\nfov:0.0\n").unwrap();
        let far = crate::game::options::change(&[("renderDistance", "8")]);
        assert_eq!(said_of(&r, &root, &far, None), [Said { setting: t!("speed-distance"), from: "12".into(), to: "8".into(), ..Default::default() }]);
        std::fs::write(crate::game::options::path(&root), "key_key.jump:key.keyboard.space\n").unwrap();
        let jump = crate::game::options::change(&[("key_key.jump", "key.keyboard.j")]);
        let keys = crate::game::keys::Found::default();
        assert_eq!(said_of(&r, &root, &jump, Some(&keys)), [Said { setting: keys.name("key.jump"), from: "SPACE".into(), to: "J".into(), ..Default::default() }]);
        // A settings file: what its editor (or the problem) said of it, with the problem it mends.
        let broken = Fix::Write { path: root.join("config/iris.properties"), text: String::new(), before: None, mode: crate::apply::WriteMode::Reset, said: vec![Said { name: "Iris".into(), ..Default::default() }] };
        let mut r = r;
        r.issues.push(model::Issue { level: Level::Error, text: "Файл настроек сломан".into(), fix: Some(("Создать заново".into(), broken.clone())), link: None, site: None, off: false, cause: None });
        assert_eq!(said_of(&r, &root, &broken, None), [Said { name: "Iris".into(), why: "Файл настроек сломан".into(), ..Default::default() }]);
        // A folder inside `mods`, no mod of the report.
        let folder = Fix::Backup("mods/old".into());
        assert_eq!(said_of(&r, &root, &folder, None), []);
        r.issues.push(model::Issue { level: Level::Info, text: "Игра туда не смотрит".into(), fix: Some(("Убрать".into(), folder.clone())), link: None, site: None, off: false, cause: None });
        assert_eq!(said_of(&r, &root, &folder, None), [Said { name: "old".into(), why: "Игра туда не смотрит".into(), ..Default::default() }]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The question before a new loader says what happens: a new version beside, or the loader changed in the version's own
    /// file, for one made by hand.
    #[test]
    fn a_new_loader_says_where_it_goes() {
        let root = crate::testkit::game_folder("loader-question");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        for (id, attr) in [("fabric-loader-0.20.1-26.3", false), ("With friends", true)] {
            let p = Profile { id: id.into(), loader_here: true, ..crate::testkit::fabric_game() };
            (app.profiles, app.sel) = (vec![p.clone()], 0);
            app.report = Some(Report { profile: p, ..Default::default() });
            app.request(vec![Fix::Loader { version: "0.21.0".into(), mc: "26.3".into() }]);
            let notes = app.ask.open.take().unwrap().notes;
            assert_eq!(notes[0], if attr { t!("main-loader.note-own", name = "Fabric") } else { t!("main-loader.note", name = "Fabric") }, "{id}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Доставить остальные», then «Отмена» (Esc) in its question: nothing is lost, the card is back and the work is still
    /// kept on the disk for the next start. Only «yes» forgets it there.
    #[test]
    fn work_left_stays_after_cancel() {
        use eframe::egui::accesskit::{Action, ActionRequest, TreeId};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("left-cancel");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.profiles = vec![crate::testkit::fabric_game()];
        let items = ["mods/a.jar", "mods/b.jar"].map(|f| crate::testkit::fabric_mod(f, f, "1", &[], &[]));
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: items.to_vec(), copy_of: vec![None; 2], online: Some(String::new()), ..Default::default() });
        let game = queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: String::new() };
        queue::keep(&[(game, "Убрать".into(), vec![Fix::Backup("mods/a.jar".into()), Fix::Backup("mods/b.jar".into())])]);
        let saved = root.join("modivi/queue.json");
        app.queue.left = queue::left(&root);
        app.queue.pause(); // what goes in waits there: nothing runs
        let mut w = crate::testkit::Window::new(&ctx, 1707.0, 996.0);
        let click = |w: &mut crate::testkit::Window, app: &mut App, name: &str| {
            let t = w.settle(app);
            let (id, _) = t.nodes.iter().find(|(_, n)| n.label() == Some(name)).unwrap_or_else(|| panic!("«{name}» is there"));
            w.draw_with(app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]);
            w.settle(app);
        };
        click(&mut w, &mut app, &t!("queue-left-go"));
        assert!(app.ask.open.is_some(), "asked first");
        let esc = egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        w.draw_with(&mut app, vec![esc]);
        w.settle(&mut app);
        std::thread::sleep(std::time::Duration::from_millis(300)); // a forgetting would be off the window's thread
        assert!(app.ask.open.is_none() && app.queue.tasks.is_empty());
        assert!(app.queue.left.is_some(), "the card is back");
        assert!(saved.is_file(), "still kept for the next start");
        // Asked again, and «yes» this time: it goes into the queue and is kept no more.
        click(&mut w, &mut app, &t!("queue-left-go"));
        click(&mut w, &mut app, &t!("main-remove-files.ok"));
        assert!(!app.queue.tasks.is_empty(), "in the queue");
        let gone = (0..3000).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            !saved.exists()
        });
        assert!(gone, "forgotten once it went in");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Исправить всё» with what it mends queued already and only «Выключить» left cannot be pressed (one fix goes
    /// unasked); with something to mend it passes a mod's «Выключить» once, though two of its problems have it, and asks.
    #[test]
    fn fix_all_never_switches_off_unasked() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("fix-all-off");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false}"#).unwrap();
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        app.ask.precheck = false;
        let jade = crate::testkit::fabric_mod("mods/jade.jar", "jade", "1.0", &[], &[]);
        let off = Fix::Toggle { path: jade.path.clone(), on: false, kind: Kind::Mod };
        let install = Fix::Install { project: "balm".into(), kind: Kind::Mod, have: Vec::new(), version: None };
        let issue = |fix: &Fix, off: bool| model::Issue { cause: None, level: Level::Error, text: String::new(), fix: Some((String::new(), fix.clone())), link: None, site: None, off };
        let issues = vec![issue(&install, false), issue(&off, true), issue(&off, true)];
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![jade], issues, ..Default::default() });
        let r = app.report.as_ref().unwrap();
        assert_eq!(crate::screens::home::fix_all(r, std::slice::from_ref(&install)), None, "only «Выключить» left: not pressable");
        let all = crate::screens::home::fix_all(r, &[]).expect("something to mend");
        assert_eq!(all, [install.clone(), off.clone()], "«Выключить» once");
        app.request(vec![install, off.clone(), off]);
        let c = app.ask.open.as_ref().expect("asked");
        assert_eq!(c.choices.len(), 2, "{:?}", c.choices.iter().map(|ch| &ch.text).collect::<Vec<_>>());
        assert!(c.choices.iter().any(|ch| matches!(ch.fix, Fix::Toggle { .. }) && !ch.on), "unticked");
        assert!(app.queue.tasks.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Исправить всё» with a spare copy, a missing mod and an update asks once, and each change is a ticked line of
    /// the question: none is done unsaid.
    #[test]
    fn fix_all_says_every_change() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("fix-all-lines");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false}"#).unwrap();
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        app.ask.precheck = false;
        app.page.news.insert("lithium".into(), Ok(Vec::new())); // what is new in it: known, not asked
        let install = Fix::Install { project: "balm".into(), kind: Kind::Mod, have: Vec::new(), version: None };
        let issue = model::Issue { cause: None, level: Level::Error, text: String::new(), fix: Some((t!("scan-fix-download", name = "Balm"), install.clone())), link: None, site: None, off: false };
        let items = ["mods/sodium-old.jar", "mods/sodium.jar"].map(|f| crate::testkit::fabric_mod(f, "sodium", "0.6", &[], &[]));
        let lithium = crate::testkit::fabric_mod("mods/lithium.jar", "lithium", "0.1", &[], &[]);
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: [items.to_vec(), vec![lithium]].concat(), issues: vec![issue], ..Default::default() });
        let new = model::Remote { project: "lithium".into(), version: "0.2".into(), ..Default::default() };
        app.request(vec![Fix::Backup("mods/sodium-old.jar".into()), install, Fix::Update { kind: Kind::Mod, old: "mods/lithium.jar".into(), new }]);
        let c = app.ask.open.as_ref().expect("a question");
        assert_eq!(c.title, "Сделать 3 изменения?");
        let lines: Vec<(&str, &str)> = c.choices.iter().map(|ch| (ch.group, ch.text.as_str())).collect();
        assert_eq!(lines, [("", "Убрать «sodium» (sodium-old.jar)"), ("", "Скачать «Balm»"), ("", "lithium: с 0.1 до 0.2")]);
        assert!(c.choices.iter().all(|ch| ch.on) && c.fixes.is_empty(), "all ticked, nothing besides");
        let _ = std::fs::remove_dir_all(&root);
    }
}
