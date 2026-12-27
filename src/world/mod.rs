//! The window of one world («Настроить / проверить» on its card): a map from the region files with a height slice
//! and where players spent time, the players and their places, Xaero's waypoints and what is worth keeping; trimming
//! the land nobody stayed in, with protection, a preview, pins and picks by hand, a question with a wait, a backup
//! and undo from the history; and the world's space by parts (`space.rs` draws that).
//!
//! The marks are a layer of their own (`marks.rs`): a timeline of the world can add its events there later.
//!
//! This file is the window itself: its state, its messages, reading a dimension, the frame. Its parts live in files
//! of their own, as child modules (they share the window's state), each with its own texts (`i18n/*/<file>.ftl`):
//! - `world/map.rs` — the map: moving and zooming, reading what is on screen, its picture, the controls over it;
//! - `world/layers.rs` — what the map shows over its colours, the signs of things, the legend, the map as a picture;
//!   `world/badges.rs` draws the structures' badges (the game's kinds in code, a mod's icon or letter);
//! - `world/side.rs` — the lists of what is in the world (on a plate over the map) and the cards (a chunk's, a player's);
//! - `world/find.rs` — finding things in the world (players, marks, kinds of structures, biomes, coordinates) and
//!   lighting all of a kind on the map; `world/kinds.rs` makes the kinds of structures and names them;
//! - `world/trim/` — trimming the land: its ways and «Настроить» (`ways.rs`), marking by hand with Ctrl+Z (`hand.rs`);
//! - `world/copies.rs` — copies of the whole world, as the game makes them, and the world put back from one;
//!   `world/copies_view.rs` — their tab and the question; `world/copies_move.rs` — the worlds copied before the game
//!   moves to another version and offered back when that is undone;
//! - `world/copies_all.rs` — the copies of all worlds, and which of them may be deleted; `world/copies_all_view.rs` — their
//!   list on «Место на диске» and the question before they go;
//! - `world/advancements/` — «Достижения»: what the game and the mods set to achieve, how far each player is;
//! - `world/mob/` — what lives and lies in a square, in 3D: read from the world, in the shapes the player's own game and mods
//!   give it.
//! - `world/portal.rs` — the Nether portals and where each leads, as the game works it out; `world/portal_view.rs` draws
//!   them, the pairs and «Где строить портал», the planner of a portal that leads both ways.

mod advancements;
mod badges;
mod blocks;
mod blocks_view;
mod card;
mod census;
pub(crate) mod copies_move;
pub(crate) mod copies_all_view;
pub(crate) mod copies_view;
mod entity;
mod fair;
mod far;
mod find;
mod foreign;
mod foresee;
mod hint;
mod hint_view;
mod item_icon;
mod kinds;
mod layers;
mod live;
mod lod;
mod loot;
mod map;
mod mob;
mod model;
mod naming;
mod owners;
mod owners_view;
mod ride_view;
mod portal;
mod portal_view;
mod put_view;
mod recap;
mod room;
mod route;
mod route_view;
mod side;
mod solid;
mod spawn;
mod spawn_view;
mod stack;
mod tags;
mod textures;
mod thing_icons;
mod things;
mod things_view;
mod trade;
mod trader_view;
mod trim;
mod vault;
mod view3d;

pub mod cache;
pub mod chunk;
pub mod copies;
pub mod copies_all;
pub mod cut;
pub mod draw;
pub mod extra;
pub mod marks;
pub mod mods;
pub mod nbt;
pub mod region;
pub mod structures;

use crate::ui::icons::Icon;
use marks::{Kind, Layer, Mark};
use cut::{Area, Pos};
use crate::ui::{Roomy, Tip, chip_icon, size_text};
use draw::{Colors, Dim, Drawn, Kept, Readers};
use crate::App;
use crate::game::model::Profile;
use crate::own_server::Server;
use eframe::egui::{self, Color32, RichText, vec2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub enum Msg {
    // A world read: its dimensions, marks, the heights to start at, the game's names of biomes, items and blocks;
    // whether it has land only in the oldest format (`draw::old_format`).
    Info(PathBuf, Vec<Dim>, Box<Layer>, HashMap<String, Option<i32>>, HashMap<String, String>, fair::Fair, bool, (u64, crate::game::space::Maker)),
    Drawn(PathBuf, Box<Drawn>),                                   // a region read (the dimension's folder)
    TrimReading(PathBuf, String),
    Step(PathBuf, usize, usize),                                  // trimming the world: region files done, of all
    Trimmed(PathBuf, Box<cut::Done>, Vec<String>),               // the world, how it went, its batches (one a dimension)
    Ready(PathBuf, Box<Ready>),                                   // what is known before reading (the dimension's folder)
    Picture(PathBuf, String),                                     // the map saved as a picture (the world): the words to show
    Solid(Box<view3d::Made>),                                 // a square's mesh for the 3D view (`solid.rs`)
    SpawnTops(Box<spawn_view::Made>),                         // where monsters can appear on the map's chunks in sight
    Chest(Box<view3d::ChestMade>),                                // what is in a container, or with a player
    Far(Box<view3d::FarMade>),                                // the far land around it (`far.rs`)
    Lod(u64, lod::Key, Option<Box<lod::Tile>>),                  // a tile of the far land (of which view)
    Live(Box<live::Changes>),                                     // what the game wrote to the world since
    Pointed(Box<view3d::Peeked>),                                 // the block pointed at in 3D, read
    Study(Box<view3d::StudyFound>),                               // what the frame of «Изучить» holds
    Census(PathBuf, Box<census::Told>),                           // the things and mobs of a file of the world
    Named(PathBuf, Box<(HashMap<String, String>, HashMap<String, String>)>), // the mods' words for them
    ThingIcons(PathBuf, thing_icons::Made),                       // their pictures
    Foresee(PathBuf, Box<foresee::Book>),                         // what its traders will offer
    Loot(PathBuf, Box<things::LootMade>),                         // what the game will put in containers nobody opened yet
    Cut(PathBuf, things_view::Cut),                               // where the map is cut to show a place found
    Copies(PathBuf, Box<copies_view::Read>),                      // the world's copies on the disk
    Advancements(PathBuf, advancements::Told),                    // what there is to achieve, what the players have
    Recap(u64, Box<recap::Told>),                                 // made for the picture of the world (of which opening)
}

/// What a dimension's map knows at once: the regions kept from the last time (`worldcache`), and which chunks every
/// region file has (from their headers: the world's outline).
pub struct Ready {
    kept: Vec<crate::world::cache::Entry>,
    span: Option<(i32, i32)>,
    outline: HashMap<(i32, i32), cut::Bits>,
}

/// The world's window, while it is open.
#[derive(Default)]
pub struct WorldWin {
    win: Option<Box<Win>>,
    worker: Option<std::thread::JoinHandle<()>>,
    ask_exit: bool,
    after_stop: bool,
    sure: bool, // closing without the marks was said yes to: not asked again as the window closes
}

impl Drop for WorldWin {
    fn drop(&mut self) {
        // Also cover programmatic shutdown (e.g. restart after an update).
        if let Some(worker) = self.worker.take() {
            if let Some(w) = &self.win {
                w.trim.stop();
            }
            let _ = worker.join();
        }
    }
}

impl WorldWin {
    /// A trim runs, or chunks are marked for one.
    pub(crate) fn unfinished(&self) -> bool {
        self.win.as_ref().is_some_and(|w| w.trim.trimming.is_some() || w.trim.marked_anywhere())
    }

    /// Whether closing now is asked about here first: not once it was said yes to.
    pub(crate) fn asks(&self) -> bool {
        !self.sure && self.unfinished()
    }

    /// Pass an approved exit on to the queue only after the worker has sent its result.
    pub(crate) fn exit_requested(&mut self, ctx: &egui::Context) -> bool {
        let request = ctx.input(|i| i.viewport().close_requested());
        let Some(w) = self.win.as_mut() else { return request };
        let running = w.trim.trimming.is_some();
        if request && !self.sure && (running || w.trim.marked_anywhere()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.ask_exit = true;
            w.trim.discard = false;
        }
        if self.after_stop {
            if running {
                return false;
            }
            self.after_stop = false;
            self.ask_exit = w.trim.marked_anywhere();
            if !self.ask_exit {
                return true;
            }
        }
        if !self.ask_exit {
            return request;
        }
        match trim::Trim::confirm(ctx, running, &w.name) {
            Some(true) if running => {
                w.trim.stop();
                self.after_stop = true;
                self.ask_exit = false;
                ctx.request_repaint();
            }
            Some(true) => {
                self.ask_exit = false;
                self.sure = true;
                return true;
            }
            Some(false) => self.ask_exit = false,
            None => {}
        }
        false
    }

    /// The window stays open after all (the queue was asked about next): the marks are asked about again.
    pub(crate) fn stays(&mut self) {
        self.sure = false;
    }

    /// Whether a world's window is open: the page under it keeps its keys to itself then.
    pub(crate) fn is_open(&self) -> bool {
        self.win.is_some()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Map,
    Advancements,
    Trim,
    Copies,
    Space,
}

/// Where the map looks: the block at its middle, and screen points per block.
#[derive(Clone, Copy, PartialEq)]
struct View {
    x: f64,
    z: f64,
    scale: f64,
}

struct Win {
    dir: PathBuf,
    name: String,
    tab: Tab,
    dims: Option<Vec<Dim>>, // None: being read
    old: bool,              // no dimension to show, but land in the oldest format (`draw::old_format`)
    layer: Layer,
    starts: HashMap<String, Option<i32>>, // the height each dimension's map starts at (None: the land's top)
    dim: usize,
    map: Option<Map>,
    colors: Arc<Colors>,
    own: bool,                       // the world is in the game shown (its backups and history are that game's)
    summary: Option<(PathBuf, u64)>, // the game's `modivi` folder and the key of the regions' summaries (own worlds)
    words: HashMap<String, String>,  // the game's names: "biome.minecraft.plains" -> "Равнины"
    mods: HashMap<String, String>,   // a mod's namespace -> its name (for the structures of mods)
    icons: HashMap<String, String>,  // and its icon's address, "" for none (their badges on the map)
    player: Option<(String, marks::Details)>, // the player whose card is open: their UUID, what their files tell
    picture: Option<String>,         // where the map was saved as a picture, or why it was not
    save: Option<Option<layers::Picture>>, // a picture to write, in the background
    go: Option<(usize, Option<View>)>, // a dimension to show once this frame is drawn, and where to look in it
    panel: bool,                       // the layers' panel is open over the map
    bare: bool,                        // F1: all over the map hidden, as the game's F1 hides its screen (not kept)
    lists: bool,                      // the lists of what is in the world are open over the map (kept: `world_lists`)
    moves: Option<bool>,               // the buttons that move the view as chosen (kept: `world_moves`); None: as `needs` says
    needs: bool,                       // the player may need help to get about (`Access::needs`), put in each frame
    hint_shown: bool,                  // the hint at the bottom of the map and 3D view shown (kept: `world_hints`)
    keys_to_map: bool,                 // the window just opened: the keyboard goes to the map, whose keys move it
    game: PathBuf,                     // the game folder shown: where the window's choices are kept
    server: Option<PathBuf>,           // the folder of the server whose world it is («Свой сервер»): only looked at
    // The parts' own state, each kept in its file.
    layers: layers::Layers, // what the map shows over its colours
    find: find::Find,       // finding things
    space_checked: bool,
    trim: trim::Trim,       // the trim's rules, its plan, marking by hand
    copies: copies_view::Copies,
    portals: portal_view::Portals,
    fair: fair::Fair, // fair play: what a survival player could know themselves (`world/fair.rs`)
    solid: view3d::Solid, // the map in 3D
    spawn_tops: spawn_view::Tops, // «Где могут появиться монстры» on the map up close
    live: live::Live,     // the world is being played
    things: things::Things,            // the things, mobs and traders of the world, once wanted
    trader: Option<trader_view::Shown>, // a trader's window
    foresee: foresee::Foresee,         // what traders will offer
    loot: Arc<loot::Engine>,           // the world's packs: what chests and traders draw from
    hints: hint::Hints,                // the hints the game does not give, asked about first
    hunt: blocks_view::Hunt,           // a block found all over the world
    advancements: advancements::State, // what the game and the mods set to achieve
    recap: Option<Box<recap::Recap>>,  // «Итоги мира», the picture of the world
    tabs_wide: f32,                    // how wide the tabs are in one row
}

impl Win {
    /// The folder of the game, or of the server (true), that the world is played in: its mods, its players' names.
    fn whose(&self) -> (&Path, bool) {
        self.server.as_ref().map_or((&self.game, false), |s| (s, true))
    }

    /// The cut a dimension's map opens with: the height, and how deep under it. In fair play none under the land; the Nether
    /// where players were.
    fn cut_of(&self, id: &str) -> (Option<i32>, Option<i32>) {
        let start = self.starts.get(id).copied().flatten();
        (if self.fair.on { fair::slice(id, start) } else { start }, fair::depth(id, self.fair.on))
    }

    /// The summary kept of a dimension's regions as they are cut to `depth`: the file and its key.
    fn kept_of(&self, id: &str, depth: Option<i32>) -> Option<(PathBuf, u64)> {
        self.summary.as_ref().map(|(home, key)| (cache::path(home, &self.dir, id), cut_key(*key, depth)))
    }
}

/// One dimension on the map: its readers, what was read, where the map looks.
struct Map {
    dim: Dim,
    present: HashSet<(i32, i32)>,
    stale: HashSet<(i32, i32)>, // written by the game since: to read again
    readers: Readers,
    tiles: HashMap<(i32, i32), Kept>,
    areas: HashMap<(i32, i32), Box<Area>>,
    span: Option<(i32, i32)>, // the lowest and highest block seen
    slice: Option<i32>,
    depth: Option<i32>,           // how far under the slice floors are looked for (fair play's Nether: `fair::depth`)
    view: View,
    texture: Option<egui::TextureHandle>,
    shown: Option<(f64, f64, f64, [usize; 2], usize)>, // what the texture shows: (x0, z0, blocks a texel, size, tile level)
    dirty: bool,
    composed: f64,
    requeue: bool,
    visible: HashSet<(i32, i32)>, // the regions on screen: only a change in them is drawn again
    changed: HashSet<(i32, i32)>, // regions on screen with new tiles: their part of the picture is made again
    finds: [usize; 7],            // chunks with each kind of find, counted as the regions come
    ready: bool,                  // the summary and the outline came: reading may start
    outline: HashMap<(i32, i32), cut::Bits>, // the chunks each region file has, shown until it is read
    opened: Option<i32>,          // the height the map opened at: the summary keeps pictures of that one
    opened_depth: Option<i32>,    // and how deep under it (`depth`)
    fresh: usize,                 // regions read from their files since the summary was last written
    biomes: Vec<usize>,           // chunks of each biome (by `Area::biome`)
    biome_colors: Vec<Color32>,   // their colours on the map
    picked: Option<Pos>,          // the chunk clicked: its card
    copied: f64,                  // when the chunk's coordinates were copied (said for a moment)
    fair: fair::Field,            // fair play's fog and "came near", made in the background
    fly: Option<Fly>,             // on its way to another view (`Map::go_to`)
    drawn: u64,                   // tiles that came from the readers so far: the 3D view's far land is made again then
}

/// The summary's key for a cut looked at to `depth` (`fair::depth`): another than the plain cut's, so neither is taken
/// for the other.
fn cut_key(key: u64, depth: Option<i32>) -> u64 {
    depth.map_or(key, |d| key ^ 0x6465_7074_6800_0000 ^ d as u64)
}

/// How long a playful motion of the map lasts — a sign growing under the pointer, the chunk's frame snapping on, a drop
/// of ink on fair play's paper: none with the playful touches off or less motion (`ui::play`). All of them ask here.
fn play(secs: f32) -> f32 {
    crate::ui::play(secs)
}

/// The map on its way to a view (`Map::go_to`): from where, to where, when it set out (its first frame), how long.
#[derive(Clone, Copy)]
struct Fly {
    from: View,
    to: View,
    start: Option<f64>,
    secs: f64,
}

impl Map {
    /// The map goes to `to`: flies there in `secs` (out a little and back in when far: one sees where it went), or is
    /// there at once with less motion. The flight shows where the map went: it stays with the playful touches off.
    fn go_to(&mut self, to: View, secs: f32) {
        let secs = crate::ui::anim(secs) as f64;
        if secs > 0.0 {
            self.fly = Some(Fly { from: self.view, to, start: None, secs });
        } else {
            (self.view, self.fly) = (to, None);
        }
        (self.dirty, self.requeue) = (true, true);
    }

    /// Where the map is going: the end of its flight, else where it is.
    fn target(&self) -> View {
        self.fly.map_or(self.view, |f| f.to)
    }
}

/// A region's facts counted in (or out of) the window's totals: the finds, the biomes.
fn count(map: &mut Map, a: &Area, add: bool) {
    let step = |c: &mut usize| *c = if add { *c + 1 } else { c.saturating_sub(1) };
    for f in a.finds.iter().filter(|f| **f != 0) {
        for (k, c) in map.finds.iter_mut().enumerate() {
            if f >> k & 1 == 1 {
                step(c);
            }
        }
    }
    for (i, &b) in a.biome.iter().enumerate().filter(|(_, b)| **b != 0) {
        if a.state[i] & cut::HERE != 0 {
            if map.biomes.len() <= b as usize {
                map.biomes.resize(b as usize + 1, 0);
            }
            step(&mut map.biomes[b as usize]);
        }
    }
}

/// A region tile of more than the smallest size is kept only while there is room: about this many bytes in all.
const BUDGET: usize = 24 << 20;

impl App {
    /// Opens the window of the world in `dir`; other screens (the main page's world cards, «Место на диске») open it
    /// with this. The world is read in the background.
    pub(crate) fn open_world(&mut self, dir: &Path) {
        self.world_open_in(dir, None);
    }

    /// The same for the world of a server in a folder of this computer («Свой сервер»), with the server's mods. It is only
    /// looked at: nothing here writes to it.
    pub(crate) fn open_server_world(&mut self, s: &Server) {
        if let Some(dir) = &s.world {
            self.world_open_in(dir, Some(s));
        }
    }

    /// A game of version `mc` the player has, its folder first: the one shown, else the official launcher's, which has the
    /// game's words in every language, else another launcher's.
    fn game_of(&self, mc: &str) -> Option<(PathBuf, Profile)> {
        let main = crate::game::prefs::main_root();
        let shown = self.profile().map(|p| (&self.root, p));
        let all = shown.into_iter().chain(self.profiles.iter().map(|p| (&main, p))).chain(self.games.iter().map(|g| (&g.dir, &g.profile)));
        all.filter(|(_, p)| !mc.is_empty() && p.mc == mc).find(|(root, p)| p.game_jar(root).is_file()).map(|(root, p)| (root.clone(), p.clone()))
    }

    fn world_open_in(&mut self, dir: &Path, server: Option<&Server>) {
        if self.world.win.as_ref().is_some_and(|w| w.trim.trimming.is_some() || w.trim.marked_anywhere()) {
            return;
        }
        // The game's jar gives the blocks their colours: the version shown now (any version's textures will do). A server has
        // neither them nor the words: they are of the player's game of its version, if there is one.
        let shown = || self.profile().map(|p| (self.root.clone(), p.clone()));
        let same = server.and_then(|s| self.game_of(&s.profile.mc));
        let looks = same.clone().or_else(shown);
        // What there is to achieve and what lies in chests: of the game the world is played in.
        let rules = match server {
            Some(s) => same.or_else(|| Some((s.root.clone(), Profile { jar: Some(s.data()?), ..s.profile.clone() }))),
            None => looks.clone(),
        };
        let game = looks.as_ref().map(|(root, p)| p.game_jar(root));
        let report = match server {
            Some(s) => self.own.report().filter(|_| self.own.shows(&s.root)),
            None => self.report.as_ref(),
        };
        let mods = report.map_or_else(Vec::new, |r| {
            r.items.iter().filter(|it| it.kind == crate::game::model::Kind::Mod && it.enabled).map(|it| (it.path.clone(), it.local.content.clone())).collect()
        });
        // In a game without a loader the mods do nothing: no slots of theirs, nothing of theirs in chests, no far sight.
        // Their pictures and names are still read: the world may have been played with them.
        let plain = server.map(|s| &s.profile).or(self.profile()).is_some_and(Profile::plain);
        // The mods' data packs, by the ids that name them.
        let packs: Vec<loot::packs::Mod> = report.filter(|_| !plain).map_or_else(Vec::new, |r| {
            let on = r.items.iter().filter(|it| it.kind == crate::game::model::Kind::Mod && it.enabled && !it.local.id.is_empty());
            on.map(|it| loot::packs::Mod { id: it.local.id.clone(), path: it.path.clone() }).collect()
        });
        let achieve = advancements::From::of(rules.clone(), looks.clone(), report, &packs);
        // The far-render mods of the player's game (Voxy, Distant Horizons): how far they see, for fair play.
        let on = |r: &crate::game::model::Report| -> HashSet<String> {
            r.items.iter().filter(|it| it.kind == crate::game::model::Kind::Mod && it.enabled).flat_map(|it| it.local.content.iter().cloned()).collect()
        };
        let (ids, alone) = (self.report.as_ref().map(on).unwrap_or_default(), self.profile().is_some_and(Profile::plain));
        // The mods' names and icons by their namespaces: what a structure of a mod is called after, and its badge; whom a
        // thing found comes from (`@mod`).
        let (named, icons): (HashMap<String, String>, HashMap<String, String>) = report.map_or_else(Default::default, |r| {
            let mods = r.items.iter().filter(|it| it.kind == crate::game::model::Kind::Mod);
            let icon = |it: &crate::game::model::Item| it.project.as_ref().map_or_else(String::new, |p| p.icon.clone());
            let claims: Vec<owners::Claim> = mods.map(|it| owners::Claim { id: &it.local.id, name: it.name().to_string(), icon: icon(it), content: &it.local.content, things: &it.local.things }).collect();
            owners::by_namespace(&claims)
        });
        let folder = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let own = server.is_none() && dir.parent().and_then(Path::parent) == Some(self.root.as_path());
        // Named as the game names it (level.dat's name, known from the scan), else by its folder; a server's, which is
        // "world" nearly always, as its server.
        let shown = self.report.as_ref().filter(|_| own).and_then(|r| r.worlds.iter().find(|w| w.name == folder)).map(|w| w.shown().to_string());
        let name = server.map(Server::name).or(shown).unwrap_or(folder);
        // The regions' summaries are kept for worlds of the game shown, and in a server's folder for its own, for these
        // files: their colours and blueprints.
        let home = crate::game::prefs::home(server.map_or(&self.root, |s| &s.root));
        let jars: Vec<PathBuf> = game.iter().cloned().chain(mods.iter().map(|m| m.0.clone())).collect();
        let summary = (own || server.is_some()).then(|| (home.clone(), crate::world::cache::key(&jars)));
        let colors = Colors::new(game.clone(), mods, dir);
        if plain {
            let _ = colors.extras.set(Vec::new());
        }
        self.world.win = Some(Box::new(Win {
            dir: dir.to_path_buf(),
            name,
            tab: Tab::Map,
            dims: None,
            old: false,
            layer: Layer::default(),
            starts: HashMap::new(),
            dim: 0,
            map: None,
            colors: Arc::new(colors),
            own,
            summary,
            words: HashMap::new(),
            mods: named,
            icons,
            player: None,
            picture: None,
            save: None,
            go: None,
            panel: false,
            bare: false,
            keys_to_map: true,
            lists: crate::game::prefs::setting(&self.root, crate::game::prefs::WORLD_LISTS).as_bool().unwrap_or(false),
            moves: crate::game::prefs::setting(&self.root, crate::game::prefs::WORLD_MOVES).as_bool(),
            needs: false,
            hint_shown: crate::game::prefs::setting(&self.root, crate::game::prefs::WORLD_HINTS).as_bool().unwrap_or(true),
            game: self.root.clone(),
            server: server.map(|s| s.root.clone()),
            layers: layers::Layers::load(&self.root),
            find: Default::default(),
            space_checked: false,
            trim: Default::default(),
            copies: Default::default(),
            portals: Default::default(),
            fair: Default::default(),
            solid: view3d::Solid::new(&self.root),
            spawn_tops: Default::default(),
            live: Default::default(),
            things: Default::default(),
            trader: None,
            foresee: Default::default(),
            loot: Arc::new({
                let e = loot::Engine::new(rules, packs, dir.to_path_buf(), Some(home));
                e.game(self.play.running);
                e
            }),
            hints: Default::default(),
            hunt: Default::default(),
            advancements: advancements::State::new(achieve),
            recap: None,
            tabs_wide: 0.0,
        }));
        if let Some(w) = self.world.win.as_mut() {
            portal_view::from_layers(w); // the portals' switch as it was left
            w.live.open = server.is_some() && self.own.running(); // known from its page: out of its way from the first file
        }
        let (dir, game_dir, server) = (dir.to_path_buf(), self.root.clone(), server.map(|s| s.root.clone()));
        self.spawn(move || {
            let dims = if server.is_some() { draw::server_dims(&dir) } else { draw::dims(&dir) };
            let old = dims.is_empty() && draw::old_format(&dir);
            let fair = fair::start(&game_dir, &dir, &|id: &str| !alone && ids.contains(id));
            // How far the game and the mods make finished land around a player: the usual trim keeps that much.
            let land = crate::game::space::far(&game_dir, &|id: &str| ids.contains(id)).land();
            let layer = marks::read(&dir, server.as_ref().unwrap_or(&game_dir), server.is_some());
            // The game's own names of biomes, items and blocks, in the language shown (English if it has none).
            let lang = |code: &str| looks.as_ref().and_then(|(root, p)| crate::game::jar::game_lang(root, p, code));
            let words: HashMap<String, String> = lang(crate::i18n::game_code())
                .or_else(|| lang("en_us"))
                .map(|b| crate::game::jar::lang_map(&b).into_iter().filter(|(k, _)| ["biome.", "item.", "block.", "entity.", "merchant.level.", "jukebox_song.", "enchantment."].iter().any(|p| k.starts_with(p))).collect())
                .unwrap_or_default();
            // Each dimension's map starts at the height of the player last there if they were under the land (in a
            // cave, not in a house: `draw::underground`), else on its top, as minimap mods do.
            let mut starts = HashMap::new();
            for d in &dims {
                let p = layer.players.iter().find(|p| p.dim == d.id);
                let start = match p {
                    Some(p) if d.id == marks::NETHER || draw::underground(&d.dir, p.pos[0].floor() as i32, p.pos[1].floor() as i32, p.pos[2].floor() as i32) => Some(p.pos[1].floor() as i32 + 1),
                    _ if d.id == marks::NETHER => Some(100), // under the roof of bedrock
                    _ => None,
                };
                starts.insert(d.id.clone(), start);
            }
            crate::Msg::World(Msg::Info(dir, dims, Box::new(layer), starts, words, fair, old, land))
        });
    }

    pub(crate) fn world_msg(&mut self, m: Msg) {
        let now = self.ctx.input(|i| i.time);
        match m {
            Msg::Info(dir, dims, layer, starts, words, fair, old, land) => {
                let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) else { return };
                (w.dims, w.layer, w.starts, w.words, w.fair, w.old) = (Some(dims), *layer, starts, words, fair, old);
                w.trim.set_far(land);
                self.world_show_dim(0, None);
            }
            Msg::Drawn(dim, d) => {
                let Some(map) = self.world.win.as_mut().and_then(|w| w.map.as_mut()).filter(|m| m.dim.dir == dim) else { return };
                let d = *d;
                if d.span.0 <= d.span.1 {
                    map.span = Some(map.span.map_or(d.span, |s| (s.0.min(d.span.0), s.1.max(d.span.1))));
                }
                let seen = map.visible.contains(&d.key);
                let stale = map.stale.remove(&d.key);
                if let Some(a) = d.area.filter(|_| stale || !map.areas.contains_key(&d.key)) {
                    if let Some(old) = map.areas.remove(&d.key) {
                        count(map, &old, false);
                    }
                    count(map, &a, true);
                    map.areas.insert(d.key, a);
                    map.fresh += 1;
                    if let Some(w) = self.world.win.as_mut() {
                        w.trim.changed += 1;
                    }
                }
                let Some(map) = self.world.win.as_mut().and_then(|w| w.map.as_mut()) else { return };
                if (d.slice, d.depth) == (map.slice, map.depth) {
                    let kept = map.tiles.entry(d.key).or_default();
                    if (kept.slice, kept.depth) != (d.slice, d.depth) {
                        *kept = Kept { slice: d.slice, depth: d.depth, ..Default::default() };
                    }
                    for (k, t) in d.tiles.into_iter().enumerate() {
                        kept.levels[k] = Some(t);
                    }
                    kept.used = now;
                    map.drawn += 1;
                    forget_tiles(map);
                }
                // A region off the screen (the rest of the world, read for the trim) changes nothing on it.
                if seen {
                    map.changed.insert(d.key);
                }
                map.requeue = true;
                self.world_summary();
            }
            Msg::Ready(dim, r) => self.world_ready(&dim, *r, now),
            Msg::Copies(dir, read) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    w.copies.arrived(*read);
                }
            }
            Msg::Advancements(dir, told) => {
                let ctx = self.ctx.clone();
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    w.advancements.arrived(&ctx, told);
                }
            }
            Msg::Recap(id, told) => {
                let ctx = self.ctx.clone();
                let more = self.world.win.as_mut().map_or_else(Vec::new, |w| recap::arrived(w, id, *told, &ctx));
                self.recap_jobs(more, id);
            }
            Msg::Solid(made) => {
                if let Some(w) = self.world.win.as_mut() {
                    view3d::arrived(w, *made);
                }
            }
            Msg::SpawnTops(made) => {
                if let Some(w) = self.world.win.as_mut() {
                    spawn_view::arrived(w, *made);
                }
            }
            Msg::Far(made) => {
                if let Some(w) = self.world.win.as_mut() {
                    view3d::far_arrived(w, *made, now);
                }
            }
            Msg::Chest(made) => {
                let ctx = self.ctx.clone();
                if let Some(w) = self.world.win.as_mut() {
                    view3d::chest_arrived(w, &ctx, *made);
                }
            }
            Msg::Lod(view, key, tile) => {
                if let Some(w) = self.world.win.as_mut() {
                    view3d::lod_arrived(w, view, key, tile.map(|t| *t));
                }
            }
            Msg::Live(c) => {
                if let Some(w) = self.world.win.as_mut() {
                    live::changed(w, *c);
                }
            }
            Msg::Census(dir, told) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    things::arrived(w, *told);
                }
            }
            Msg::Named(dir, words) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    things::named(w, *words);
                }
            }
            Msg::ThingIcons(dir, made) => {
                let ctx = self.ctx.clone();
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    w.things.icons.arrived(&ctx, made);
                }
            }
            Msg::Cut(dir, c) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    things_view::cut(w, c);
                }
            }
            Msg::Foresee(dir, book) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    foresee::arrived(w, *book);
                }
            }
            Msg::Loot(dir, made) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    things::loot_arrived(w, *made);
                }
            }
            Msg::Pointed(made) => {
                let ctx = self.ctx.clone();
                if let Some(w) = self.world.win.as_mut() {
                    view3d::pointed(w, &ctx, *made);
                }
            }
            Msg::Study(found) => {
                let ctx = self.ctx.clone();
                if let Some(w) = self.world.win.as_mut() {
                    view3d::study_arrived(w, &ctx, *found);
                }
            }
            Msg::Picture(dir, text) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    w.picture = Some(text.clone());
                    view3d::told(w, text, now);
                }
            }
            Msg::TrimReading(dir, dim) => {
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    w.trim.reading(dim);
                }
            }
            Msg::Step(dir, n, all) => {
                // Only the world being trimmed: another opened meanwhile is not.
                if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                    w.trim.progress_step(n, all);
                }
            }
            Msg::Trimmed(dir, done, stamps) => self.world_trimmed(&dir, *done, &stamps, now),
        }
    }

    /// Where what is read of the world's things goes: to the window, told of at most a few times a second.
    fn census_to(&self) -> impl Fn(census::Told) + Clone + Send + 'static {
        let (tx, ctx, dir) = (self.tx.clone(), self.ctx.clone(), self.world.win.as_ref().map(|w| w.dir.clone()).unwrap_or_default());
        move |told| {
            let _ = tx.send(crate::Msg::World(Msg::Census(dir.clone(), Box::new(told))));
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
    }

    /// Shows dimension `k` of the open world: its own readers, tiles and facts. The map looks at `look`, else at the
    /// player last there, else at the world's spawn, else at the middle of the land.
    fn world_show_dim(&mut self, k: usize, look: Option<View>) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        let Some(w) = self.world.win.as_mut() else { return };
        let game = self.play.running || w.live.open;
        let Some(d) = w.dims.as_ref().and_then(|d| d.get(k)).cloned() else { return };
        w.dim = k;
        w.map = None; // the readers of the one before stop
        w.trim.new_dim(k);
        w.find.new_dim();
        let key = d.dir.clone();
        // A region for the screen is shown at once; the rest of the world, read for the trim, wakes the window at most
        // once a second (each waking is a frame through the video driver, and a big world has hundreds of regions).
        let to = move |drawn: Drawn| {
            let seen = drawn.seen;
            let _ = tx.send(crate::Msg::World(Msg::Drawn(key.clone(), Box::new(drawn))));
            if seen { ctx.request_repaint() } else { ctx.request_repaint_after(std::time::Duration::from_secs(1)) }
        };
        // While the game is open, the world is read by one reader at the lowest priority (and the screen's fine tiles by
        // two), so the game keeps its cores; closed, by several at once (`draw::Readers`).
        let readers = Readers::start(d.dir.clone(), w.colors.clone(), game, to);
        let view = look.unwrap_or_else(|| {
            let newest = w.layer.marks.iter().filter(|m| m.kind == Kind::Player && m.dim == d.id).max_by_key(|m| m.when);
            let spawn = w.layer.marks.iter().find(|m| m.kind == Kind::Spawn && m.dim == d.id);
            let (x, z) = match newest.or(spawn) {
                Some(m) => (m.x as f64, m.z as f64),
                None => {
                    let (sx, sz) = d.regions.iter().fold((0i64, 0i64), |a, r| (a.0 + r.0 as i64, a.1 + r.1 as i64));
                    let n = d.regions.len().max(1) as f64;
                    (sx as f64 / n * 512.0 + 256.0, sz as f64 / n * 512.0 + 256.0)
                }
            };
            View { x, z, scale: 0.5 }
        });
        // In fair play no cut under the land; the Nether where players were.
        let (slice, depth) = w.cut_of(&d.id);
        // Before the rest of the world is read: the regions kept from the last time, and the outline from the region
        // files' headers (a few hundredths of a second for a world of 800 regions).
        let (dir, regions, colors) = (d.dir.clone(), d.regions.clone(), w.colors.clone());
        // The summary keeps pictures of one cut: one looked at to a depth is kept apart (its own key).
        let file = w.kept_of(&d.id, depth);
        w.map = Some(Map {
            present: d.regions.iter().copied().collect(),
            stale: HashSet::new(),
            dim: d,
            readers,
            tiles: HashMap::new(),
            areas: HashMap::new(),
            span: None,
            slice,
            depth,
            view,
            texture: None,
            shown: None,
            dirty: true,
            composed: 0.0,
            requeue: true,
            visible: HashSet::new(),
            changed: HashSet::new(),
            finds: [0; 7],
            ready: false,
            outline: HashMap::new(),
            opened: slice,
            opened_depth: depth,
            fresh: 0,
            biomes: Vec::new(),
            biome_colors: Vec::new(),
            picked: None,
            copied: 0.0,
            fair: Default::default(),
            fly: None,
            drawn: 0,
        });
        self.spawn(move || {
            // The summary's biomes and structures numbered as this window numbers them.
            let biome = |b: &str| colors.biomes.lock().map_or(0, |mut l| l.id(b)).checked_add(1).filter(|&k| k < 256).map_or(0, |k| k as u8);
            let structure = |s: &str| colors.structures.lock().map_or(0, |mut l| l.id(s));
            let kept = file.and_then(|(path, key)| crate::world::cache::load(&path, key, slice, &dir, biome, structure));
            let (kept, span) = kept.map_or((Vec::new(), None), |(k, s)| (k, Some(s)));
            let outline = regions
                .iter()
                .filter_map(|&(rx, rz)| {
                    let slots = crate::world::region::read_slots(&dir.join("region").join(format!("r.{rx}.{rz}.mca"))).ok()?;
                    let mut b = cut::Bits::default();
                    (0..1024).filter(|&i| slots[i].here()).for_each(|i| b.set(i));
                    Some(((rx, rz), b))
                })
                .collect();
            crate::Msg::World(Msg::Ready(dir, Box::new(Ready { kept, span, outline })))
        });
    }

    /// The regions known before reading came: they are shown and counted as if read, and the rest is read.
    fn world_ready(&mut self, dim: &Path, r: Ready, now: f64) {
        let Some(w) = self.world.win.as_mut() else { return };
        let Some(map) = w.map.as_mut().filter(|m| m.dim.dir == dim) else { return };
        for e in r.kept {
            if map.areas.contains_key(&e.key) {
                continue; // read already (on the screen)
            }
            count(map, &e.area, true);
            map.areas.insert(e.key, e.area);
            let kept = map.tiles.entry(e.key).or_default();
            if (kept.slice, kept.depth) == (map.slice, map.depth) && kept.levels[0].is_none() {
                (kept.levels[0], kept.used) = (Some(Arc::new(e.tile)), now);
            }
        }
        if let Some(s) = r.span {
            map.span = Some(map.span.map_or(s, |m| (m.0.min(s.0), m.1.max(s.1))));
        }
        map.outline = r.outline;
        (map.ready, map.requeue, map.dirty) = (true, true, true);
        w.trim.changed += 1;
        self.world_summary();
    }

    /// Once every region is known and some were read from their files: the summary written again for the next time,
    /// packed and written in the background (made here: a copy of about 13 KB a region).
    fn world_summary(&mut self) {
        let Some(w) = self.world.win.as_mut() else { return };
        let (Some((home, key)), Some(map)) = (&w.summary, w.map.as_mut()) else { return };
        if !map.ready || map.fresh == 0 || map.areas.len() < map.present.len() {
            return;
        }
        map.fresh = 0;
        let regions: Vec<((i32, i32), &Area, &draw::Tile)> = map
            .areas
            .iter()
            .filter_map(|(k, a)| Some((*k, &**a, map.tiles.get(k).filter(|t| (t.slice, t.depth) == (map.opened, map.opened_depth))?.levels[0].as_deref()?)))
            .collect();
        let list = |n: &std::sync::Mutex<crate::world::chunk::Names>| n.lock().map(|n| n.list.clone()).unwrap_or_default();
        let lists = crate::world::cache::Lists { biomes: list(&w.colors.biomes), structures: list(&w.colors.structures) };
        let raw = crate::world::cache::summary(cut_key(*key, map.opened_depth), map.opened, map.span.unwrap_or((0, 0)), &lists, &regions);
        let path = crate::world::cache::path(home, &w.dir, &map.dim.id);
        std::thread::spawn(move || {
            let _ = crate::world::cache::write(&path, &raw); // only a summary: not written, the world is read again
        });
    }

    /// The world's window, over the page.
    pub(crate) fn world_frame(&mut self, ctx: &egui::Context) {
        let census_to = self.census_to();
        let Some(mut w) = self.world.win.take() else { return };
        recap::own::tick(&mut w);
        if self.trim_panel(&mut w, ctx) {
            self.world.win = Some(w);
            return;
        }
        let now = ctx.input(|i| i.time);
        w.live.game = self.play.running; // looked at every few seconds by the main page
        if let Some(m) = &w.map {
            m.readers.game(w.live.gives_way());
        }
        w.loot.game(w.live.gives_way());
        w.needs = self.access.needs(self.look.text);
        if let Some(wait) = things::tell(&mut w, now) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
        let screen = ctx.content_rect();
        let size = vec2((screen.width() - 56.0).max(600.0), (screen.height() - 48.0).max(340.0));
        let v = ctx.global_style().visuals.clone();
        let frame = egui::Frame::new().fill(v.window_fill).stroke(v.window_stroke).shadow(v.window_shadow).corner_radius(16.0).inner_margin(egui::Margin::same(18));
        let mut close = false;
        let running = self.play.running;
        let (job, mut act) = (self.world_job(&w.dir), None);
        let resp = egui::Modal::new(egui::Id::unique("world")).area(crate::ui::modal_area(ctx, "world", &w.name)).frame(frame).show(ctx, |ui| {
            ui.set_width(size.x - 36.0);
            ui.set_height(size.y - 36.0);
            // The window's size is known: what is in it does not change it. A part taller than it was the frame before (the
            // trim's summary) made the window stand aside of its place for a frame, and a click then went past what it was over.
            let inside = egui::Rect::from_min_size(ui.max_rect().min, size - vec2(36.0, 36.0));
            ui.advance_cursor_after_rect(inside);
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(inside));
            close = head(ui, &w);
            ui.add_space(6.0);
            // One row, in a narrow window as many as it takes.
            let wide = ui.available_width();
            let row = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(w.tabs_wide > wide);
            let mut taken = 0.0;
            ui.allocate_ui_with_layout(vec2(wide, ui.spacing().interact_size.y), row, |ui| {
                // A server's world is only looked at: the rest would change it, or a copy of it.
                let all = [(Tab::Map, Icon::Map, t!("world-tab-map")), (Tab::Advancements, Icon::Cup, t!("world-tab-advancements")), (Tab::Trim, Icon::Trash, t!("world-tab-trim")), (Tab::Copies, Icon::Copy, t!("world-tab-copies")), (Tab::Space, Icon::Folder, t!("world-tab-space"))];
                let shown = if w.server.is_some() { 2 } else { all.len() };
                for (tab, icon, text) in all.into_iter().take(shown) {
                    let info = match tab {
                        Tab::Map if w.server.is_some() => t!("world-map-about"),
                        Tab::Map => t!("tour-worlds.text"),
                        Tab::Advancements => t!("world-advancements-about"),
                        Tab::Trim => format!("{}\n\n{}", t!("tour-maphelp"), t!("world_trim-ask-backup")),
                        Tab::Copies => t!("world-copies-about"),
                        Tab::Space => t!("space-about"),
                    };
                    let button = chip_icon(ui, w.tab == tab, Some(icon), text).tip(info.clone());
                    taken += button.rect.width() + if taken > 0.0 { ui.spacing().item_spacing.x } else { 0.0 };
                    ui.ctx().accesskit_node_builder(button.id, |node| node.set_description(info));
                    if button.clicked() && w.tab != tab {
                        w.trim.cancel_frame();
                        w.tab = tab;
                        w.copies.look_again();
                        w.advancements.look_again();
                        view3d::leave(&mut w); // 3D is the map tab's
                        if let Some(m) = w.map.as_mut() {
                            (m.dirty, m.requeue) = (true, true); // the trim's colours come and go with its tab
                        }
                    }
                }
                if w.tab == Tab::Advancements {
                    advancements::controls(ui, &mut w, true);
                }
            });
            if (taken > wide) != (w.tabs_wide > wide) {
                ctx.request_discard("the tabs measured");
            }
            w.tabs_wide = taken;
            if w.tab == Tab::Advancements {
                advancements::controls(ui, &mut w, false);
            }
            ui.add_space(8.0);
            match w.tab {
                Tab::Advancements => advancements::tab(ui, &mut w),
                Tab::Copies => {
                    let shown = egui::ScrollArea::vertical().id_salt("world-copies").auto_shrink(false).roomy(ui, |ui| copies_view::tab(ui, &mut w, job, running));
                    act = shown.inner;
                }
                Tab::Space => {
                    egui::ScrollArea::vertical().auto_shrink(false).roomy(ui, |ui| self.world_space_ui(ui, &w.dir, &mut w.space_checked));
                }
                // The map's tab is the map alone, its lists on a plate over it (`map::controls`); the trim's
                // tab keeps its settings beside the map.
                Tab::Map => {
                    let room = ui.available_size().max(vec2(240.0, 200.0));
                    map::map_ui(ui, &mut w, room, now);
                }
                Tab::Trim => {
                    let side = 320.0;
                    let room = ui.available_size();
                    ui.horizontal_top(|ui| {
                        let map_size = vec2((room.x - side - 14.0).max(240.0), room.y.max(200.0));
                        map::map_ui(ui, &mut w, map_size, now);
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.set_width(side);
                            if room.y < w.trim.foot + 140.0 {
                                egui::ScrollArea::vertical().id_salt("world-small").max_height(room.y).roomy(ui, |ui| {
                                    trim::side(ui, &mut w, now);
                                    if trim::foot(ui, &mut w, running, self.queue.busy()) {
                                        w.trim.asking = Some(now);
                                    }
                                });
                                return;
                            }
                            // The trim's summary and button stay under its settings, however far they are scrolled.
                            let scroll = egui::ScrollArea::vertical().id_salt("world-side").auto_shrink([false, false]).max_height((room.y - w.trim.foot).max(120.0));
                            scroll.roomy(ui, |ui| trim::side(ui, &mut w, now));
                            let top = ui.cursor().top();
                            if trim::foot(ui, &mut w, running, self.queue.busy()) {
                                w.trim.asking = Some(now);
                            }
                            let foot = ui.cursor().top() - top + 4.0;
                            if (foot - w.trim.foot).abs() > 0.5 {
                                ui.ctx().request_discard("the trim's summary measured");
                            }
                            w.trim.foot = foot;
                        });
                    });
                }
            }
        });
        let asking = w.trim.asking.is_some() || w.hints.asking.is_some() || w.copies.asking() || w.recap.is_some();
        recap::show(ctx, &mut w);
        if w.tab == Tab::Copies {
            act = copies_view::ask(ctx, &mut w, running).or(act);
            if w.own && w.copies.wants(ctx.input(|i| i.focused), job.is_some()) {
                let dir = w.dir.clone();
                self.spawn(move || {
                    let read = Box::new(copies_view::Read::of(&dir));
                    crate::Msg::World(Msg::Copies(dir, read))
                });
            }
        }
        close |= self.world_copies(&w.dir, act);
        if let Some(since) = w.trim.asking {
            let was = self.waits;
            let answer = trim::ask(ctx, &mut w, now - since, &mut self.waits);
            if self.waits != was {
                self.waits.save(&self.root);
            }
            match answer {
                Some(true) => {
                    w.trim.asking = None;
                    self.world.win = Some(w);
                    self.world_trim();
                    return;
                }
                Some(false) => w.trim.asking = None,
                None => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        if w.hints.asking.is_some() {
            let was = self.waits;
            let answer = hint_view::ask(ctx, &mut w, now, &mut self.waits);
            if self.waits != was {
                self.waits.save(&self.root);
            }
            if answer.is_none() {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
        blocks_view::tick(&mut w, ctx);
        close |= self.space.leave_world(); // the mod's settings were opened from the space tab
        if !self.world.ask_exit && !self.world.after_stop {
            if w.trim.discard {
                match trim::Trim::confirm(ctx, false, &w.name) {
                    Some(true) => return,
                    Some(false) => w.trim.discard = false,
                    None => {}
                }
            } else if !asking && (close || resp.should_close()) {
                if !w.trim.marked_anywhere() {
                    return;
                }
                w.trim.discard = true;
                ctx.request_repaint();
            }
        }
        // While the game is open, it keeps its cores and its disk.
        let gives_way = w.live.gives_way();
        let way = move || {
            if gives_way {
                crate::os::give_way(true);
            }
        };
        if let Some(ask) = w.solid.ask.take() {
            let colors = w.colors.clone();
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Solid(Box::new(ask.make(&colors))))
            });
        }
        if let Some(ask) = w.spawn_tops.ask.take() {
            let colors = w.colors.clone();
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::SpawnTops(Box::new(ask.make(&colors))))
            });
        }
        if let Some(ask) = w.solid.open.as_mut().and_then(|o| o.far_ask.take()) {
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Far(Box::new(ask.make())))
            });
        }
        if let Some(ask) = w.solid.chest_ask.take() {
            let (colors, words) = (w.colors.clone(), w.words.clone());
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Chest(Box::new(ask.make(&colors, &words))))
            });
        }
        // Before the view is written as a picture of its own: it may be taken for the picture of the world.
        let made_for = w.recap.as_ref().map(|r| r.id());
        let jobs = recap::jobs(&mut w);
        if let Some(p) = view3d::pictured(&mut w) {
            let dir = w.dir.clone();
            self.spawn(move || crate::Msg::World(Msg::Picture(dir, layers::save_picture(Some(p)))));
        }
        // Once what is pulled is let go: not at every step of it.
        if !ctx.input(|i| i.pointer.any_down())
            && let Some(looks) = w.solid.chosen.take()
        {
            crate::game::prefs::save_setting(&self.root, crate::game::prefs::MAP_3D, looks);
        }
        for ask in view3d::lod_asks(&mut w, now) {
            let colors = w.colors.clone();
            self.spawn(move || {
                crate::os::give_way(gives_way);
                let (view, key) = (ask.view, ask.key);
                crate::Msg::World(Msg::Lod(view, key, ask.make(&colors).map(Box::new)))
            });
        }
        things::start(&mut w, census_to);
        let dir = w.dir.clone();
        advancements::shown(&mut w);
        for ask in advancements::asks(&mut w, ctx, now) {
            let dir = dir.clone();
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Advancements(dir, ask.make()))
            });
        }
        if let Some(ask) = things::ask_names(&mut w) {
            let (colors, dir) = (w.colors.clone(), dir.clone());
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Named(dir, Box::new(ask.make(&colors))))
            });
        }
        if let Some(ask) = w.things.icons.ask() {
            let (colors, dir) = (w.colors.clone(), dir.clone());
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::ThingIcons(dir, thing_icons::make(ask, &colors)))
            });
        }
        if let Some(ask) = w.things.level.take() {
            let dir = dir.clone();
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Cut(dir, ask.find()))
            });
        }
        if let Some(ask) = things::loot_ask(&mut w) {
            let dir = dir.clone();
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Loot(dir, Box::new(ask.make())))
            });
        }
        if let Some(ask) = foresee::ask(&mut w) {
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Foresee(dir, Box::new(ask.make())))
            });
        }
        if let Some(ask) = w.solid.look_ask.take() {
            let (colors, words) = (w.colors.clone(), w.words.clone());
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Chest(Box::new(ask.make(&colors, &words))))
            });
        }
        if let Some(ask) = live::ask(&mut w, now) {
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Live(Box::new(ask.look())))
            });
        }
        if w.live.open {
            ctx.request_repaint_after(std::time::Duration::from_secs(4)); // looked at again
        }
        if let Some(ask) = w.solid.study.ask.take() {
            let colors = w.colors.clone();
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Study(Box::new(ask.make(&colors))))
            });
        }
        if let Some(ask) = w.solid.peek_ask.take() {
            let (colors, words) = (w.colors.clone(), w.words.clone());
            self.spawn(move || {
                way();
                crate::Msg::World(Msg::Pointed(Box::new(ask.make(&colors, &words))))
            });
        }
        if let Some(p) = w.save.take() {
            let dir = w.dir.clone();
            self.spawn(move || crate::Msg::World(Msg::Picture(dir, layers::save_picture(p))));
        }
        map::note_typing(ctx); // Esc next frame in a field typed in is the field's
        let go = w.go.take();
        self.world.win = Some(w);
        if let Some(id) = made_for {
            self.recap_jobs(jobs, id);
        }
        if let Some((k, look)) = go {
            self.world_show_dim(k, look);
        }
    }
}

impl App {
    /// What the picture of the world is to have made.
    fn recap_jobs(&mut self, jobs: Vec<recap::Job>, id: u64) {
        let Some(w) = &self.world.win else { return };
        let gives_way = w.live.gives_way();
        for job in jobs {
            let (name, colors) = (w.name.clone(), w.colors.clone());
            self.spawn(move || {
                if gives_way {
                    crate::os::give_way(true);
                }
                crate::Msg::World(Msg::Recap(id, Box::new(job.make(&name, &colors))))
            });
        }
    }

    /// At the end of the frame: the system's window for one's own screenshot as the picture's background, over Modivi. It
    /// waits for the player off the window's thread.
    pub(crate) fn recap_pick(&mut self, frame: &eframe::Frame) {
        let Some((id, title, start)) = self.world.win.as_mut().and_then(|w| recap::wants_shot(w)) else { return };
        let picker = crate::os::Picker::new(Some(frame), &title, &start, &[("PNG, JPG".into(), &["png", "jpg", "jpeg"])]);
        self.spawn(move || {
            let got = picker.pick(false).first().map(|p| recap::screenshot(p));
            crate::Msg::World(Msg::Recap(id, Box::new(recap::Told::Shot(got))))
        });
    }
}

/// The bigger tiles of regions not looked at for longest go first, while they take more than the budget.
fn forget_tiles(map: &mut Map) {
    let mut total: usize = map.tiles.values().map(|k| k.bytes() - k.levels[0].as_ref().map_or(0, |t| t.px.len() * 4)).sum();
    if total <= BUDGET {
        return;
    }
    let mut order: Vec<((i32, i32), f64)> = map.tiles.iter().map(|(k, v)| (*k, v.used)).collect();
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (key, _) in order {
        if total <= BUDGET * 3 / 4 {
            break;
        }
        if let Some(k) = map.tiles.get_mut(&key) {
            for level in k.levels.iter_mut().skip(1) {
                if let Some(t) = level.take() {
                    total = total.saturating_sub(t.px.len() * 4);
                }
            }
        }
    }
}

/// The window's head: the world's name, its folder, closing. True: close.
fn head(ui: &mut egui::Ui, w: &Win) -> bool {
    let mut close = false;
    crate::ui::sides(
        ui,
        |ui| {
            crate::ui::icons::show(ui, Icon::Map, 26.0, *crate::ui::GREEN);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(egui::Label::new(RichText::new(&w.name).size(22.0).strong()).truncate());
                let bytes: u64 = w.dims.as_ref().map_or(0, |d| d.iter().map(|d| d.bytes).sum());
                let sub = match (&w.dims, &w.server) {
                    (Some(_), None) => t!("world-head-land", size = size_text(bytes)),
                    (Some(_), Some(_)) => t!("world-head-server", size = size_text(bytes)),
                    (None, _) => t!("world-reading"),
                };
                ui.add(egui::Label::new(RichText::new(sub).weak()).truncate());
            });
        },
        |ui| {
            if ui.add(egui::Button::new((crate::ui::icons::atom(Icon::Folder, 16.0), t!("world-open-folder")))).clicked() {
                crate::os::open(&w.dir);
            }
            close = ui.button(t!("common-close")).clicked();
        },
    );
    close
}

// ---------- words the parts share ----------

/// The name of a dimension, as the game calls it.
fn dim_name(id: &str) -> String {
    match id {
        marks::OVERWORLD => t!("world-dim-overworld"),
        marks::NETHER => t!("world-dim-nether"),
        marks::END => t!("world-dim-end"),
        other => other.to_string(),
    }
}

/// What a mark is, in words.
fn mark_text(m: &Mark) -> String {
    let who = if m.who.is_empty() { t!("world-player-unknown") } else { m.who.clone() };
    match m.kind {
        Kind::Player => t!("world-mark-player", name = who),
        Kind::Respawn => t!("world-mark-respawn", name = who),
        Kind::Death => t!("world-mark-death", name = who),
        Kind::Spawn => t!("world-mark-spawn"),
        Kind::Waypoint if m.death => t!("world-mark-xaero-death"),
        Kind::Waypoint => t!("world-mark-waypoint", name = &m.who),
    }
}

/// A chunk's size in words (`draw::sectors_of`): one in a .mcc file of its own is more than a region file holds.
fn size_words(a: &cut::Area, i: usize) -> String {
    if a.state[i] & cut::BIG != 0 { t!("world-here-size-big") } else { t!("world-here-size", size = size_text(a.sectors[i] as u64 * 4096)) }
}

/// The finds of a chunk, in words.
fn finds_text(f: u8) -> Vec<String> {
    use crate::world::chunk::*;
    let all = [
        (BEACON, t!("world-find-beacon")),
        (DIAMOND, t!("world-find-diamond")),
        (NETHERITE, t!("world-find-netherite")),
        (SHULKER, t!("world-find-shulker")),
        (ITEMS, t!("world-find-items")),
        (PORTAL, t!("world-find-portal")),
        (OPENED, t!("world-find-opened")),
    ];
    all.into_iter().filter(|(b, _)| f & b != 0).map(|(_, text)| text).collect()
}

/// Finds `f` as a line of their own: the first with a capital letter ("Сундук или бочка с вещами, портал Незера").
fn finds_line(f: u8) -> String {
    use crate::world::chunk::*;
    let firsts = [
        (BEACON, t!("world-find-beacon.line")),
        (DIAMOND, t!("world-find-diamond.line")),
        (NETHERITE, t!("world-find-netherite.line")),
        (SHULKER, t!("world-find-shulker.line")),
        (ITEMS, t!("world-find-items.line")),
        (PORTAL, t!("world-find-portal.line")),
        (OPENED, t!("world-find-opened.line")),
    ];
    let mut words = finds_text(f);
    // `finds_text` keeps the same order: its first is the first here.
    if let (Some(first), Some((_, line))) = (words.first_mut(), firsts.into_iter().find(|(b, _)| f & b != 0)) {
        *first = line;
    }
    words.join(", ")
}

fn minutes_text(ticks: u64) -> String {
    let m = ticks / cut::MINUTE;
    if m >= 60 { t!("world-hours", n = m / 60) } else { t!("world-minutes", n = m) }
}

/// When the game last saved a chunk, in words: the day is all the region file keeps of it.
fn days_ago(day: u16) -> String {
    match draw::today().saturating_sub(day) {
        0 => t!("world-legend-today"),
        d => crate::ui::ago(d as u64 * 86_400),
    }
}

/// An item's or a block's name as the game says it in the language shown ("item.minecraft.diamond", else
/// "block.minecraft.chest"); else from its id.
fn item_name(words: &HashMap<String, String>, id: &str) -> String {
    let own = stands_for(id);
    let (ns, path) = own.as_deref().unwrap_or(id).split_once(':').unwrap_or(("minecraft", id));
    words.get(&format!("item.{ns}.{path}")).or_else(|| words.get(&format!("block.{ns}.{path}"))).cloned().unwrap_or_else(|| plain(path))
}

/// The game's block a mod's one stands for, by its id: "easyanvils:minecraft/anvil" -> "minecraft:anvil".
fn stands_for(id: &str) -> Option<String> {
    id.split_once(':').and_then(|(_, path)| path.strip_prefix("minecraft/")).map(|p| format!("minecraft:{}", p.trim_start_matches("minecraft/")))
}

/// A biome's name as the game says it in the language shown ("biome.minecraft.plains"); else from its id.
fn biome_name(words: &HashMap<String, String>, id: &str) -> String {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    words.get(&format!("biome.{ns}.{}", path.replace('/', "."))).cloned().unwrap_or_else(|| plain(path))
}

/// A structure's name: the game's own kinds in words of their own (the game names no structure), a mod's from its id
/// with the mod's name.
fn structure_name(id: &str, mods: &HashMap<String, String>) -> String {
    if let Some((_, kind)) = kinds::game_kind(id) {
        return t!("world-structure", kind = kind);
    }
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    match mods.get(ns) {
        Some(m) => t!("world-structure-mod", name = plain(path), mod_name = m),
        None => plain(path),
    }
}

/// "minecraft:snowy_taiga" or "crypt/corridor" -> "Snowy taiga", "Corridor": a name for an id the game gives no words.
fn plain(id: &str) -> String {
    let s = id.rsplit([':', '/']).next().unwrap_or(id).replace('_', " ");
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    use eframe::egui;

    #[test]
    fn a_close_request_waits_for_trim() {
        let root = crate::testkit::game_folder("trim-close");
        let world = root.join("saves/W");
        std::fs::create_dir_all(world.join("region")).unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&world);
        app.world.win.as_mut().unwrap().trim.trimming = Some((1, 3));
        let frame = |app: &mut crate::App, close| {
            let mut input = egui::RawInput::default();
            if close {
                input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().events.push(egui::ViewportEvent::Close);
            }
            let mut out = ctx.run_ui(input, |_| {
                app.world_frame(&ctx);
                app.queue_close(&ctx);
            });
            out.textures_delta.clear();
            out.viewport_output[&egui::ViewportId::ROOT].commands.clone()
        };
        for _ in 0..2 {
            let cmds = frame(&mut app, true);
            assert!(cmds.iter().any(|c| matches!(c, egui::ViewportCommand::CancelClose)));
            assert!(!cmds.iter().any(|c| matches!(c, egui::ViewportCommand::Close)));
            assert!(app.world.ask_exit);
        }
        app.world.after_stop = true;
        app.world.ask_exit = false;
        assert!(!frame(&mut app, false).iter().any(|c| matches!(c, egui::ViewportCommand::Close)));
        app.world_trimmed(&world, super::cut::Done { cancelled: true, ..Default::default() }, &[], 1.0);
        assert!(frame(&mut app, false).iter().any(|c| matches!(c, egui::ViewportCommand::Close)));
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }

    /// Closing with chunks marked is asked about once: after «Закрыть» the window closes, though the marks are still there.
    #[test]
    fn a_close_with_marks_is_asked_once() {
        use egui::accesskit::{Action, ActionRequest, TreeId};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("marks-close");
        let world = root.join("saves/W");
        std::fs::create_dir_all(world.join("region")).unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&world);
        app.world.win.as_mut().unwrap().trim.rules.keep.insert((0, 0));
        assert!(app.world.unfinished());
        // As the window library does: a close asked for by the program comes back as a request in the next frame.
        let frame = |app: &mut crate::App, close: bool, events| {
            let mut input = egui::RawInput { events, ..Default::default() };
            if close {
                input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().events.push(egui::ViewportEvent::Close);
            }
            let mut out = ctx.run_ui(input, |_| app.queue_close(&ctx));
            out.textures_delta.clear();
            let cmds = &out.viewport_output[&egui::ViewportId::ROOT].commands;
            let has = |c: &egui::ViewportCommand| cmds.contains(c);
            (has(&egui::ViewportCommand::Close), has(&egui::ViewportCommand::CancelClose), out.platform_output.accesskit_update.take().unwrap())
        };
        assert!(frame(&mut app, true, Vec::new()).1, "asked");
        let (_, _, tree) = frame(&mut app, false, Vec::new());
        let id = tree.nodes.iter().find(|(_, n)| n.label() == Some(t!("common-close").as_str())).unwrap().0;
        let yes = egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None });
        assert!(frame(&mut app, false, vec![yes]).0, "«Закрыть» closes");
        let (_, cancelled, _) = frame(&mut app, true, Vec::new());
        assert!(!cancelled && !app.world.ask_exit, "not asked again");
        app.world.stays();
        assert!(frame(&mut app, true, Vec::new()).1, "asked anew when the window stayed");
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }

    /// Asked to close while its window is not seen, Modivi draws no frame to ask in: it stays, comes up and asks there.
    /// With nothing to lose, or once closing was said yes to, it closes as it is.
    #[test]
    fn a_close_unseen_is_asked_when_seen() {
        use egui::ViewportCommand::{CancelClose, Close, Focus, Minimized};
        let root = crate::testkit::game_folder("close-unseen");
        let world = root.join("saves/W");
        std::fs::create_dir_all(world.join("region")).unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let input = |close: bool, unseen: bool| {
            let mut input = egui::RawInput::default();
            let window = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
            (window.minimized, window.occluded) = (Some(false), Some(unseen));
            window.events.extend(close.then_some(egui::ViewportEvent::Close));
            input
        };
        // As the window library does it: the logic alone, no page.
        let unseen = |app: &mut crate::App| ctx.run_logic(&input(true, true), |ctx| app.close_unseen(ctx)).viewport_commands.remove(&egui::ViewportId::ROOT).unwrap_or_default();
        let seen = |app: &mut crate::App, close| {
            let mut out = ctx.run_ui(input(close, false), |ui| {
                app.close_unseen(ui.ctx());
                app.queue_close(&ctx);
            });
            out.textures_delta.clear();
            out.viewport_output[&egui::ViewportId::ROOT].commands.clone()
        };
        assert_eq!(unseen(&mut app), [], "nothing to lose");
        app.open_world(&world);
        app.world.win.as_mut().unwrap().trim.rules.keep.insert((0, 0));
        assert_eq!(unseen(&mut app), [CancelClose, Minimized(false), Focus]);
        assert!(!app.world.ask_exit, "no frame to ask in yet");
        assert!(seen(&mut app, false).contains(&Close), "seen again: asked to close anew");
        assert!(seen(&mut app, true).contains(&CancelClose) && app.world.ask_exit);
        assert!(!seen(&mut app, false).contains(&Close), "once");
        app.world.sure = true;
        assert_eq!(unseen(&mut app), [], "said yes to");
        assert!(!seen(&mut app, true).contains(&CancelClose));
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }

    /// The slots mods add to a player's are a game's with a loader: in one without, there are none, though the mods lie
    /// in the same folder.
    #[test]
    fn no_slots_of_mods_without_a_loader() {
        let root = crate::testkit::game_folder("world-plain");
        for (id, json) in [("26.3", crate::testkit::MOJANG), ("fabric-loader-0.20.1-26.3", r#"{"inheritsFrom":"26.3"}"#)] {
            crate::testkit::version(&root, id, json);
        }
        let world = root.join("saves/w");
        std::fs::create_dir_all(world.join("region")).unwrap();
        let jar = root.join("mods/trinkets.jar");
        std::fs::create_dir_all(root.join("mods")).unwrap();
        let mut z = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
        for (name, text) in [("slots/chest/cape", r#"{"order": 1}"#), ("entities/player", r#"{"entities": ["player"], "slots": ["chest/cape"]}"#)] {
            z.start_file(format!("data/trinkets/{name}.json"), zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut z, text.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let mut trinkets = crate::testkit::fabric_mod("trinkets.jar", "trinkets", "4.2.1", &[], &[]);
        (trinkets.path, trinkets.local.content) = (jar, vec!["trinkets".into()]);
        let mut app = crate::App::before_check(&egui::Context::default(), root.clone());
        for (id, slots) in [("26.3", 0), ("fabric-loader-0.20.1-26.3", 1)] {
            app.sel = app.profiles.iter().position(|p| p.id == id).unwrap();
            app.report = Some(crate::game::model::Report { profile: app.profiles[app.sel].clone(), items: vec![trinkets.clone()], ..Default::default() });
            app.open_world(&world);
            let colors = app.world.win.take().unwrap().colors.clone();
            let found = colors.extras.get_or_init(|| super::extra::read(&colors, &world, "en_us"));
            assert_eq!(found.len(), slots, "{id}: {found:?}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The world of «Свой сервер» opens from its page to be looked at: the map with the dimensions a server for plugins keeps
    /// beside it, its players' achievements by the server's own files, none of them the reader's; no trimming, no copies,
    /// and not a byte changed in it. Without a world there is no button.
    #[test]
    fn a_servers_world_is_only_looked_at() {
        use crate::testkit::{self, node};
        use crate::world::nbt::write::{V, file, gzip};
        use crate::world::region::tests::{region, zlib};
        crate::i18n::set("ru");
        let game = testkit::game_folder("server-world-game");
        let root = testkit::temp("server-world");
        let put = |path: &str, bytes: &[u8]| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        };
        put("server.properties", "level-name=Лето\nserver-port=25565\n".as_bytes());
        testkit::zip(&root.join("server.jar"), &[("META-INF/MANIFEST.MF", "Manifest-Version: 1.0\r\nMain-Class: net.minecraft.bundler.Main\r\n"), ("version.json", r#"{"id":"26.3"}"#)]);
        let apple = r#"{"display":{"title":{"translate":"t"},"description":"","icon":{"id":"minecraft:apple"}},"criteria":{"a":{"trigger":"minecraft:tick"},"b":{"trigger":"minecraft:tick"}}}"#;
        testkit::zip(&root.join("versions/26.3/server-26.3.jar"), &[("version.json", r#"{"id":"26.3"}"#), ("data/minecraft/advancement/apple.json", apple), ("assets/minecraft/lang/en_us.json", r#"{"t":"Apple"}"#)]);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, game.clone());
        app.games.clear(); // a real one of this computer, of the same version, would lend its jar
        let mut win = testkit::Window::new(&ctx, 1280.0, 820.0);
        let show = |app: &mut crate::App| {
            let crate::own_server::Look::Server(s) = crate::own_server::look(&root) else { panic!() };
            let r = crate::game::scan::scan_local(&root, &s.profile);
            app.own.show(*s, r);
            app.tab = crate::Tab::OwnServer;
        };
        show(&mut app);
        assert!(node(&win.settle(&mut app), &t!("own_server-world")).is_none(), "no world yet");

        let (ada, bo) = ("00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002");
        put("usercache.json", format!(r#"[{{"name":"Ada","uuid":"{ada}"}},{{"name":"Bo","uuid":"{bo}"}}]"#).as_bytes());
        // Brought from the game: level.dat still tells whose it was there.
        let host = V::Ints(crate::world::trade::uuid(ada).unwrap().to_vec());
        put("Лето/level.dat", &gzip(&file(V::C(vec![("Data", V::C(vec![("singleplayer_uuid", host), ("Version", V::C(vec![("Name", V::S("26.3"))]))]))]))));
        let land = region(&[(0, 2, zlib(&crate::world::chunk::tests::chunk_118(0, "minecraft:full", true, Vec::new())), 1)]);
        put("Лето/region/r.0.0.mca", &land);
        put("Лето_nether/DIM-1/region/r.0.0.mca", &land);
        for who in [ada, bo] {
            put(&format!("Лето/players/data/{who}.dat"), &gzip(&file(V::C(vec![("Pos", V::List(6, vec![V::D(8.0), V::D(64.0), V::D(8.0)]))]))));
        }
        put(&format!("Лето/players/advancements/{ada}.json"), br#"{"minecraft:apple":{"criteria":{"a":"2026-11-01 12:00:00 +0000"},"done":false}}"#);
        let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        std::fs::File::options().write(true).open(root.join(format!("Лето/players/data/{bo}.dat"))).unwrap().set_modified(old).unwrap();
        let files = || {
            fn walk(dir: &std::path::Path, out: &mut std::collections::BTreeMap<std::path::PathBuf, Vec<u8>>) {
                for e in std::fs::read_dir(dir).unwrap().flatten() {
                    if e.path().is_dir() { walk(&e.path(), out) } else { out.insert(e.path(), std::fs::read(e.path()).unwrap()); }
                }
            }
            let mut out = Default::default();
            walk(&root, &mut out);
            out.retain(|p, _| !p.starts_with(root.join("modivi")));
            out
        };
        let before = files();
        show(&mut app);
        win.press(&mut app, &t!("own_server-world"));
        let t = win.settle(&mut app);
        assert!(node(&t, &t!("world-tab-map")).is_some() && node(&t, &t!("world-tab-advancements")).is_some());
        for gone in [t!("world-tab-trim"), t!("world-tab-copies"), t!("world-tab-space")] {
            assert!(node(&t, &gone).is_none(), "{gone}");
        }
        let start = std::time::Instant::now();
        while app.world.win.as_ref().unwrap().dims.is_none() || app.world.win.as_ref().unwrap().layer.players.is_empty() {
            assert!(start.elapsed().as_secs() < 20, "read");
            win.draw(&mut app);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let w = app.world.win.as_ref().unwrap();
        assert_eq!(w.dims.iter().flatten().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["minecraft:overworld", "minecraft:the_nether"]);
        assert_eq!(w.layer.players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Ada", "Bo"]);
        assert!(w.layer.host.is_none() && !w.own && w.server.is_some());
        let bytes = w.dims.iter().flatten().map(|d| d.bytes).sum();
        assert!(node(&win.settle(&mut app), &t!("world-head-server", size = crate::ui::size_text(bytes))).is_some(), "said to be a server's");
        win.press(&mut app, &t!("world-tab-advancements"));
        let has = |t: &egui::accesskit::TreeUpdate, name: &str| t.nodes.iter().any(|(_, n)| n.label().or(n.value()).is_some_and(|l| l.contains(name)));
        let t = win.until(&mut app, 20.0, |t| has(t, "Чьи достижения: Ada") && has(t, "Apple, Minecraft. 1 из 2"));
        assert!(has(&t, "Чьи достижения: Ada"), "who was there last is first");
        assert!(has(&t, "Apple, Minecraft. 1 из 2"), "the server's own jar tells what there is, in English");
        win.press(&mut app, &t!("common-close"));
        assert!(!app.world.is_open());
        assert!(files() == before, "nothing of the server's is changed");
        drop(app);
        for d in [game, root] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// A world with no land the map can read says so instead of "reading" for ever: none saved at all, or land only
    /// in the format of the games before 1.2 (McRegion).
    #[test]
    fn a_world_without_land_says_so() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("world-no-land");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#).unwrap();
        for w in ["Пусто", "Старый"] {
            std::fs::create_dir_all(root.join("saves").join(w).join("region")).unwrap();
            std::fs::write(root.join("saves").join(w).join("level.dat"), b"x").unwrap();
        }
        std::fs::write(root.join("saves/Старый/region/r.0.0.mcr"), b"old").unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        for (world, want) in [("Пусто", t!("world_map-empty")), ("Старый", t!("world_map-empty.old"))] {
            app.open_world(&root.join("saves").join(world));
            let mut said = false;
            for _ in 0..300 {
                time += 0.05;
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1707.0, 996.0));
                let mut out = ctx.run_ui(egui::RawInput { time: Some(time), screen_rect: Some(screen), ..Default::default() }, |ui| eframe::App::ui(&mut app, ui, &mut frame));
                out.textures_delta.clear();
                let tree = out.platform_output.accesskit_update.take().expect("AccessKit is on");
                if tree.nodes.iter().any(|(_, n)| n.label() == Some(want.as_str())) {
                    said = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert!(said, "{world}: «{want}»");
            app.world.win = None;
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
