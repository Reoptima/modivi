//! The map's 3D view (`solid.rs` makes its mesh, `os::Scene3d` draws it with the window's own OpenGL): a square of chunks
//! around the point the camera looks at, in the map's place, the far land around it (`far.rs`). One turns round a point of
//! the land as a map is moved, or flies and walks in it as in the game (`moves.rs`); what the map has over it is over this
//! too, with what 3D adds (`plates.rs`), and its marks stand in the land (`signs.rs`). When the point leaves the square's
//! middle, a new square is made around it in the background, with its far land, and both take the old ones' place in one
//! frame (`controls.md` of the pilot). A frame is drawn only while the camera moves (or the land's pictures do); the
//! graphics card's buffers go when the view closes, or the window.

mod chest;
pub(super) mod chest_loot;
mod chest_view;
mod gate;
mod hud;
mod lods;
mod moves;
mod panel;
mod plan_view;
mod plates;
mod signs;
mod sky;
pub(super) mod still;
mod study;
mod study_view;
mod travel;
pub(super) mod vault_view;
mod xray_view;

pub(super) use chest::{At, Made as ChestMade, arrived as chest_arrived, close as close_chest, given as loot_given, open as look_into, open_marked as look_marked, peek_at as peek, peeked, shut_found};
pub(super) use chest_view::{over_view as chest_over, small as peek_ui};
pub(super) use gate::{of as gate_of, over_view as gate_over, step as gate_step};
pub(super) use hud::{Made as Peeked, arrived as pointed};
pub(super) use lods::{arrived as lod_arrived, asks as lod_asks};
pub(super) use study::Found as StudyFound;
pub(super) use study_view::arrived as study_arrived;
pub(super) use panel::{WIDE as PANEL, close as close_panel, is_open as panel_open, name as panel_name, show as show_panel, toggle as toggle_panel};

use super::draw::Colors;
use super::far;
use super::marks::{END, NETHER, Player};
use sky::Hour;
use super::room::{Body, Room};
use super::solid::{self, Cam, Extent, Gate, Mesh, Square};
use super::spawn;
use super::textures::{Moving, Pictures};
use super::{View, Win};
use eframe::egui::{self, Color32, Rect, pos2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The sides of the square one can choose, in chunks.
const SIDES: [i32; 2] = [8, 16];

/// How long the camera glides to a step, to a place asked for, and tilts from the map's view down to the land and back.
const GLIDE: f32 = 0.18;
const GO: f32 = 0.45;
const TILT_IN: f32 = 0.6;
/// The camera's pitch over the map: as near straight down as it goes (straight down has no "up" to turn by).
const OVER: f32 = 1.55;
/// In flight the camera looks at a point this far ahead of its eyes (blocks), and turns round its eyes.
const LOOK: f32 = 1.0;

/// A square written by the game since is made again this often at most (seconds).
const AGAIN: f64 = 8.0;

/// How often the land's moving pictures change (seconds): the game's fastest are twice that.
const TICK: f64 = 0.1;

/// Flying instead of turning round a point: the camera is the eyes. Through blocks, or with a body (its feet in the world's
/// blocks): walking, or soaring between blocks as in the game's creative mode (`soars`). `caught`: the mouse turns the eyes
/// (it is hidden and kept in the view, as the game has it) until Esc; `caught_in`: the frame it was caught in. `space`:
/// when Space was last pressed.
#[derive(Clone, Copy)]
struct Fly {
    speed: f32,
    body: Option<Body>,
    soars: bool,
    caught: bool,
    caught_in: u64,
    space: f64,
}

impl Fly {
    fn new() -> Fly {
        Fly { speed: moves::FLY[0], body: None, soars: false, caught: false, caught_in: 0, space: f64::MIN }
    }

    /// Whether a click in frame `frame` is the caught mouse's, at the block in the middle. Not the click that caught it:
    /// as in the game, that one only catches the mouse.
    fn aims(&self, frame: u64) -> bool {
        self.caught && self.caught_in != frame
    }
}

/// The mouse caught: hidden, kept in the view, turning the eyes. `grabbed` keeps the window it is caught in: however the
/// view goes, it is given back there (`give_back`).
fn catch(ctx: &egui::Context, f: &mut Fly, grabbed: &mut Option<egui::Context>) {
    (f.caught, f.caught_in) = (true, ctx.cumulative_frame_nr());
    *grabbed = Some(ctx.clone());
    ctx.send_viewport_cmd(egui::ViewportCommand::CursorGrab(egui::CursorGrab::Confined));
    ctx.send_viewport_cmd(egui::ViewportCommand::CursorVisible(false));
}

/// The view no longer holds the mouse (it closed, it opened anew, the window closed): given back, if it was caught. Let go
/// since already (Esc, another window in front), it is given back once more, which does nothing.
fn give_back(s: &mut Solid) {
    if let Some(ctx) = s.grabbed.take() {
        let_go(&ctx);
    }
}

/// A new id for what is asked in the background (a square, its far land, a container, a block pointed at, the far
/// tiles), one count for the whole program: what comes for a closed window never matches what the next one asks.
fn fresh() -> u64 {
    static ASKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

/// Looking nearer, as through a spyglass: while a key is held (or the button pressed), smoothly there and back; the wheel
/// says how much nearer.
#[derive(Clone, Copy)]
struct Zoom {
    now: f32,
    by: f32,
    held: bool,
    kept: bool,   // the button is pressed
    copied: bool, // C held with Ctrl: it comes as «Copy» (`moves::keys`)
}

impl Zoom {
    const NONE: Zoom = Zoom { now: 1.0, by: 4.0, held: false, kept: false, copied: false };

    fn on(&self) -> bool {
        self.held || self.kept
    }

    /// A step of `dt` seconds towards where it goes; whether it is not there yet.
    fn step(&mut self, dt: f32) -> bool {
        let to = if self.on() { self.by } else { 1.0 };
        let gap = (to / self.now).ln();
        if gap.abs() < 0.004 {
            self.now = to;
            return false;
        }
        let t = if crate::ui::anim(1.0) > 0.0 { 1.0 - (-dt * 11.0).exp() } else { 1.0 };
        self.now *= (gap * t).exp();
        true
    }
}

/// The mouse given back: shown and free again.
fn let_go(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::CursorGrab(egui::CursorGrab::None));
    ctx.send_viewport_cmd(egui::ViewportCommand::CursorVisible(true));
}

/// The block under the pointer (flying, in the middle of the view): where in the world, since when, and what it is
/// once read (`solid::pointed`, asked for once the pointer rests on it a moment). `done`: the read came back, `what` is
/// None if there was nothing to tell.
struct Point {
    at: [i32; 3],
    since: f64,
    asked: Option<u64>, // by which ask
    done: bool,
    what: Option<solid::Pointed>,
}

/// How long the pointer rests on a block before it is read, and how far it is looked for (blocks).
const REST: f64 = 0.12;
const REACH: f32 = 512.0;

/// The sky above and the haze at the horizon, as the game has them by day (the sky of plains, the world's fog); the
/// Nether's haze (its wastes' fog, 0x330808) and the End's dark are the same all round.
const DAY: [Color32; 2] = [Color32::from_rgb(0x78, 0xA7, 0xFF), Color32::from_rgb(0xC0, 0xD8, 0xFF)];
const NETHER_FOG: [Color32; 2] = [Color32::from_rgb(0x33, 0x08, 0x08); 2];
const END_FOG: [Color32; 2] = [Color32::from_rgb(0x18, 0x13, 0x18); 2];

/// What is behind everything when one looks from under the land: the dark of caves, but not so dark that one cannot make
/// out the rock before it.
const CAVE: Color32 = Color32::from_rgb(0x3A, 0x3E, 0x49);

/// A colour as the shaders take it.
fn part(c: Color32) -> [f32; 3] {
    [c.r(), c.g(), c.b()].map(|v| v as f32 / 255.0)
}

/// The camera at `eye`, looking that way (`yaw`, `pitch` as the camera's own).
fn looking(eye: [f32; 3], yaw: f32, pitch: f32) -> Cam {
    let pitch = pitch.clamp(-1.55, 1.55);
    let (sy, cy, sp, cp) = (yaw.sin(), yaw.cos(), pitch.sin(), pitch.cos());
    Cam { yaw, pitch, dist: LOOK, at: [eye[0] - LOOK * cp * sy, eye[1] - LOOK * sp, eye[2] - LOOK * cp * cy] }
}

/// How the land is shown, as chosen (kept in the settings): the square's side in chunks, how far the far land goes
/// (`far::CHOICES`), whether the game's light lies on it, whether its pictures move.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Looks {
    side: i32,
    reach: usize,
    fine: usize, // how fine the far land is (`lods::REACH`)
    light: bool,
    moving: bool,
    things: bool, // mobs, stands, frames, things on the ground
    hour: Hour,
    fancy: bool, // the beautiful look (`os::fancy`)
    weather: Weather,
    roof: bool, // the Nether's roof of bedrock: left out, one sees out of its caves upwards
}

/// What the sky is like in the beautiful look.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Weather {
    Clear,
    Cloudy,
    Rain,
    Snow,
}

impl Weather {
    const ALL: [Weather; 4] = [Weather::Clear, Weather::Cloudy, Weather::Rain, Weather::Snow];

    /// How much the sky is covered, how hard it rains, how it snows.
    fn falls(self) -> [f32; 3] {
        match self {
            Weather::Clear => [0.0, 0.0, 0.0],
            Weather::Cloudy => [0.6, 0.0, 0.0],
            Weather::Rain => [0.95, 1.0, 0.0],
            Weather::Snow => [0.8, 0.0, 1.0],
        }
    }
}

impl Looks {
    /// As one finds it.
    const USUAL: Looks = Looks { side: SIDES[1], reach: 3, fine: 1, light: true, moving: false, things: true, hour: Hour::Plain, fancy: false, weather: Weather::Clear, roof: false };

    fn of(v: &serde_json::Value) -> Looks {
        let u = Looks::USUAL;
        Looks {
            side: v["side"].as_i64().map(|n| n as i32).filter(|n| SIDES.contains(n)).unwrap_or(u.side),
            reach: v["reach"].as_u64().map_or(u.reach, |n| (n as usize).clamp(1, far::CHOICES.len())),
            fine: v["fine"].as_u64().map_or(u.fine, |n| (n as usize).min(lods::REACH.len() - 1)),
            light: v["light"].as_bool().unwrap_or(u.light),
            moving: v["moving"].as_bool().unwrap_or(u.moving),
            things: v["things"].as_bool().unwrap_or(u.things),
            hour: v["hour"].as_i64().map_or(u.hour, Hour::of),
            fancy: v["fancy"].as_bool().unwrap_or(u.fancy),
            weather: v["weather"].as_u64().and_then(|n| Weather::ALL.get(n as usize)).copied().unwrap_or(u.weather),
            roof: v["roof"].as_bool().unwrap_or(u.roof),
        }
    }

    fn kept(&self) -> serde_json::Value {
        serde_json::json!({"side": self.side, "reach": self.reach, "fine": self.fine, "light": self.light, "moving": self.moving, "things": self.things, "hour": self.hour.kept(), "fancy": self.fancy, "weather": self.weather as u64, "roof": self.roof})
    }
}

/// The 3D view's state in the world's window.
pub(super) struct Solid {
    pub(super) open: Option<Open>,
    pub(super) ask: Option<Ask>, // a mesh to make in the background (`App::world_frame` takes it)
    pub(super) chest_ask: Option<chest::Ask>, // a container or a player to look into, too
    pub(super) look_ask: Option<chest::Ask>,  // and one finding tells of beside its list
    look: Option<chest::Peek>,                // what is in that
    pub(super) aim: Option<(String, [f32; 3])>, // a place to look right at: its dimension, where
    pub(super) wanted: bool,                  // the view is to be opened once that dimension is shown
    chest: Option<chest::Chest>,              // what one looks into (over the map as well)
    pub(super) peek_ask: Option<hud::Ask>,    // a block pointed at, to read
    hud: hud::Hud,                            // what is told of it
    tiles: lods::Tiles,                       // the far land's tiles of blocks
    through: Option<gate::Through>,           // on the way through a portal
    landing: Option<gate::Landing>,           // where one comes out, once the land there is made
    pub(super) roof_cut: Option<i32>,         // the Nether's height cut, 3D's own: the map's is always there
    told: Option<(String, f64)>,              // said over the view till then (why a portal leads nowhere)
    panel: bool,                              // «Вид в 3D» is open over the view
    shoot: bool,                              // a picture of the view is asked for
    shot: Arc<Mutex<Option<Shot>>>,           // made, to be written
    looks: Looks,
    grabbed: Option<egui::Context>, // the window whose mouse was caught (`catch`), to give it back there
    pub(super) chosen: Option<serde_json::Value>, // the looks chosen now: `App::world_frame` keeps them in the settings
    pub(super) study: study_view::Study,          // «Изучить»
    pub(super) xray: bool,                        // «Рентген» (`xray_view`)
}

impl Solid {
    /// Whether one looks into something.
    pub(super) fn chest_open(&self) -> bool {
        self.chest.is_some()
    }

    /// For the game in `root`: as chosen the last time.
    pub(super) fn new(root: &Path) -> Solid {
        Solid { open: None, ask: None, chest_ask: None, look_ask: None, look: None, aim: None, wanted: false, chest: None, peek_ask: None, hud: Default::default(), tiles: Default::default(), through: None, landing: None, roof_cut: None, told: None, panel: false, shoot: false, shot: Arc::default(), looks: Looks::of(&crate::game::prefs::setting(root, crate::game::prefs::MAP_3D)), grabbed: None, chosen: None, study: Default::default(), xray: false }
    }
}

impl Drop for Solid {
    /// The world's window closed (or another world's opened in its place), from 3D too: the mouse is given back and the
    /// mobs' shapes go, as when 3D is left.
    fn drop(&mut self) {
        give_back(self);
        super::mob::forget();
    }
}

/// A picture of the view: its pixels, its size.
type Shot = (Vec<u8>, u32, u32);

/// What to make in the background: the square of a dimension. Fair play does not hide anything in 3D.
pub(super) struct Ask {
    id: u64,
    dim: PathBuf,
    square: Square,
    what: Extent,
    world: PathBuf, // its folder: the rules of where monsters can appear
    dim_id: String, // "minecraft:overworld"
    players: Vec<Player>, // who stands there, where their signs are shown
    mobs: u64,      // the mobs' shapes as they were when it was asked (`mob::era`): let go since, it does not keep them
}

impl Ask {
    pub(super) fn make(self, colors: &Colors) -> Made {
        let t = Instant::now();
        // The blocks' pictures from the player's game and mods, in memory only while this square is made.
        let (game, mods) = colors.jars();
        let mut pictures = Pictures::new(game, mods);
        // The world's rules as they are now: read each time, `level.dat` is small.
        let facts = self.what.spawn.then(|| spawn::Facts::read(&self.world));
        let rules = facts.as_ref().map(|f| spawn::Rules::of(f, &self.dim_id));
        let mut mesh = solid::build(&self.dim, self.square, self.what, colors, &mut pictures, rules.as_ref());
        if (self.what.things || !self.players.is_empty()) && mesh.chunks > 0 {
            let mut beings = if self.what.things { super::mob::being::read(&self.dim, self.square) } else { Vec::new() };
            beings.extend(self.players.iter().filter_map(|p| super::mob::being::player(&self.world, p)));
            let origin = [self.square.x0 * 16, mesh.low, self.square.z0 * 16];
            let [w, h, _] = mesh.size.map(|v| v as i32);
            let lights = std::mem::take(&mut mesh.lights);
            let light = |at: [i32; 3]| {
                let [x, y, z] = [0, 1, 2].map(|k| at[k] - origin[k]);
                let inside = (0..w).contains(&x) && (0..h).contains(&y) && (0..w).contains(&z);
                if inside { lights.get(((z * w + x) * h + y) as usize).copied().unwrap_or(0xF0) } else { 0xF0 }
            };
            mesh.things = super::mob::place::make(beings, &mut pictures, &super::mob::shapes_of(game, self.mobs), &light, origin.map(|v| v as f32));
        }
        mesh.lights = Vec::new();
        Made { id: self.id, square: self.square, mesh, facts, took: t.elapsed() }
    }
}

/// A mesh made, for the view that asked for it.
pub(crate) struct Made {
    id: u64,
    square: Square,
    mesh: Mesh,
    facts: Option<spawn::Facts>,
    took: Duration,
}

pub(super) struct Open {
    id: u64,        // the square shown
    dim: String,    // of which dimension
    at: (i32, i32), // its middle chunk
    n: i32,         // and its side
    pub(super) what: Extent, // and what is made of it
    players: Vec<Player>,            // and who stands there
    pub(super) shape: Option<Shape>, // the mesh's box and counts, once it is made
    next: Option<Next>,              // the square around where the camera went, being made
    cam: Cam,
    from: Cam,
    goal: Cam,
    since: f64, // when the camera set out for `goal`
    secs: f32,  // and how long it takes (before `ui::anim`)
    lift: f32,  // how much steeper it looks than asked, to stay over the land (`moves::lift`)
    intro: bool,         // shown yet? The first frame starts from the map's own view and tilts down
    before: Option<i32>, // the map's own height cut before the view opened: fair play gives it back
    closing: bool,       // going back up to the map's view, then to the map
    fly: Option<Fly>,    // flying (or walking) instead of turning round a point
    pressed: moves::Pressed, // the plates' buttons, as they were in the frame before
    map_view: View,          // the map's own view the last time: another means one asked to be shown a place
    point: Option<Point>,                              // the block pointed at
    thing: Option<usize>,                              // or what lives or lies there (`Shape::things`)
    time: f64,                                         // of what moves: it stands while Modivi is not in front
    seen: sky::Seen,                                   // the time of day and the weather, on their way to those chosen
    zoom: Zoom,                                        // looking nearer
    travel: Option<travel::Travel>,                    // on its way to a place asked for
    waiting: Option<FarMade>,                          // the land there, made before the flight's middle
    stale: bool,                                       // the game wrote some of the square's chunks since
    made_at: f64,                                      // when the square was last asked for
    landing: Option<gate::Landing>,                    // one comes out of a portal here
    eye_was: [f32; 3],                                 // the eyes a frame ago
    in_gate: bool,                                     // in a portal already: it leads nowhere till one is out of it
    pub(super) gpu: Arc<Mutex<Gpu>>,
    cut: Option<i32>,                   // the height cut on the card (`Room::cut`)
    far_seen: u64,                      // the map's tiles the far land was made of (`Map::drawn`)
    far_at: f64,                        // when it was last asked for
    far_busy: bool,                     // being made in the background
    pub(super) far_ask: Option<FarAsk>, // to make (`App::world_frame` takes it)
    far_id: u64,                        // the square the far land being made is for
    pub(super) far: Option<(usize, f64)>, // what it takes on the graphics card, how long it took to make (ms)
    ground: Option<far::Ground>,          // the far land's highest points: the camera stays over them
}

/// A square made for where the camera went: shown with its far land, both at once, once both are made.
struct Next {
    id: u64,
    at: (i32, i32),
    n: i32,       // its side: the size chosen may have changed
    what: Extent, // and what is made of it
    players: Vec<Player>,
    made: Option<(Mesh, Shape)>,
    far_asked: bool,
}

/// The far land to make in the background: of a copy of the map's tiles under it (`Kept` holds its tiles in `Arc`s:
/// the copy is cheap), around a square (world blocks).
pub(crate) struct FarAsk {
    id: u64,
    tiles: HashMap<(i32, i32), super::draw::Kept>,
    cut: (Option<i32>, Option<i32>),
    span: [i32; 4],
    count: usize, // rings
    blocks: far::Blocks, // the tiles of blocks made: their land is left out
}

impl FarAsk {
    pub(super) fn make(self) -> FarMade {
        let t = Instant::now();
        let far = far::build(&self.tiles, self.cut, self.span, self.count, &self.blocks);
        FarMade { id: self.id, far, span: self.span, blocks: self.blocks, took: t.elapsed() }
    }
}

/// The far land made, for the view that asked for it.
pub(crate) struct FarMade {
    id: u64,
    far: far::Far,
    span: [i32; 4],
    blocks: far::Blocks,
    took: Duration,
}

/// What is known of a mesh made (it is on the graphics card, or on its way there).
#[derive(Default)]
pub(super) struct Shape {
    size: [u32; 3],
    origin: [f32; 3], // the box's corner in the world (its points are from there)
    bottom: i32,      // the world's bottom there: a frame of «Изучить» goes no lower before the box is made deep
    middle: f32,      // the land's mean height in the world
    room: Room,       // its blocks: to walk on, to point at, to cut
    pub(super) faces: usize,
    pub(super) water: usize,
    pub(super) layers: usize,   // pictures
    pub(super) pictures: usize, // what they take on the graphics card
    pub(super) bytes: usize,
    pub(super) chunks: usize,
    pub(super) took: Duration,
    gates: Vec<([i32; 3], Gate)>, // portals' blocks
    things: Vec<super::mob::place::Thing>, // what lives and lies there, to point at
    pub(super) areas: Arc<spawn::Areas>,   // where monsters can appear (`Extent::spawn`)
    pub(super) facts: Option<spawn::Facts>, // and what the world's files say of it
    pub(super) counts: Option<(Option<i32>, bool, [usize; 2])>, // how many of each kind are drawn: at a cut, with the deep ones
}

/// What the paint callback holds: the mesh until it is put on the card, then the card's scene.
#[derive(Default)]
pub(super) struct Gpu {
    pending: Option<Mesh>,
    pending_far: Option<(Vec<u8>, Vec<crate::os::FarPart>)>, // the far land's faces, each ring's part of them
    pending_caps: Option<(Vec<u8>, usize)>,                  // what a height cut goes through (`Room::caps`)
    pending_inside: Option<Vec<u8>>,                         // the frame of «Изучить» inside (`Room::inside`)
    moving: Vec<(Moving, usize)>,                            // the pictures that move, and the frame each shows
    pub(super) scene: Option<crate::os::Scene3d>,
    pub(super) failed: bool, // the window's OpenGL cannot draw it
}

impl Open {
    /// The square shown, in the world's blocks: west, north, east, south.
    fn span(&self) -> [i32; 4] {
        let s = Square::around(self.at, self.n);
        [s.x0 * 16, s.z0 * 16, (s.x0 + s.n) * 16, (s.z0 + s.n) * 16]
    }
}

/// The map's middle chunk.
fn middle(map: &super::Map) -> (i32, i32) {
    ((map.view.x.floor() as i32) >> 4, (map.view.z.floor() as i32) >> 4)
}

/// The map's «3D» button: the view around chunk `at`, or the map's middle; not begun anew while its square there is
/// being made (the map stays till then), as M does not.
pub(super) fn from_map(w: &mut Win, at: Option<(i32, i32)>) {
    let Some(map) = w.map.as_ref() else { return };
    let at = at.unwrap_or_else(|| middle(map));
    if w.solid.open.as_ref().is_some_and(|o| o.dim == map.dim.id && o.at == at) {
        return;
    }
    open(w, Some(at));
}

/// Opens the view around chunk `at`, or the map's middle; open already (another dimension): anew there.
pub(super) fn open(w: &mut Win, at: Option<(i32, i32)>) {
    let Some(map) = w.map.as_ref() else { return };
    let at = at.unwrap_or_else(|| middle(map));
    let (dim, view, slice) = (map.dim.id.clone(), map.view, map.slice);
    let fly = w.solid.open.take().and_then(|o| o.fly);
    let Some(id) = ask(w, at, fly.is_some()) else { return };
    let what = wanted(w, fly.is_some());
    let players = standing(w, Square::around(at, w.solid.looks.side)).cloned().collect();
    let landing = w.solid.landing.take();
    // The mouse stays caught only through a portal, as in the game; a view opened anew otherwise starts without it.
    if !landing.is_some_and(|l| l.caught()) {
        give_back(&mut w.solid);
    }
    let cam = Cam { yaw: 0.6, pitch: 0.75, dist: 0.0, at: [0.0; 3] }; // `arrived` sees it whole
    let n = w.solid.looks.side;
    w.solid.open = Some(Open { id, dim, at, n, what, players, shape: None, next: None, cam, from: cam, goal: cam, since: 0.0, secs: GLIDE, lift: 0.0, intro: true, before: slice, closing: false, fly: None, pressed: Default::default(), map_view: view, point: None, thing: None, time: 1.0, seen: Default::default(), zoom: Zoom::NONE, travel: None, waiting: None, stale: false, made_at: 0.0, landing, eye_was: [0.0; 3], in_gate: false, gpu: Arc::default(), cut: None, far_seen: u64::MAX, far_at: 0.0, far_busy: false, far_ask: None, far_id: 0, far: None, ground: None });
    w.keys_to_map = true; // the arrows move the view at once
}

/// Closes the view: the card's buffers go with it, the mouse is given back, a way through a portal ends here. The map
/// keeps the height cut chosen here, but in fair play: there the map has none of its own.
pub(super) fn leave(w: &mut Win) {
    w.solid.chest = None;
    (w.solid.aim, w.solid.wanted) = (None, false);
    (w.solid.roof_cut, w.solid.panel) = (None, false);
    (w.solid.through, w.solid.landing) = (None, None);
    give_back(&mut w.solid);
    w.solid.xray = false; // for this time in 3D: the next opens without it
    study_view::close(w); // so is «Изучить»; its points and frame stay
    hud::leave(w);
    super::mob::forget();
    w.solid.tiles.clear();
    if let (Some(o), Some(m)) = (w.solid.open.take(), w.map.as_mut()) {
        if w.fair.on && o.dim == m.dim.id {
            m.slice = o.before;
        }
        (m.requeue, m.dirty) = (true, true); // the map asks for its own tiles again
    }
}

/// Asks for the square around chunk `at` (of the side chosen) to be made: its id.
fn ask(w: &mut Win, at: (i32, i32), fly: bool) -> Option<u64> {
    let what = wanted(w, fly);
    let map = w.map.as_ref()?;
    let square = Square::around(at, w.solid.looks.side);
    let players = standing(w, square).cloned().collect();
    let id = fresh();
    w.solid.ask = Some(Ask { id, dim: map.dim.dir.clone(), square, what, world: w.dir.clone(), dim_id: map.dim.id.clone(), players, mobs: super::mob::era() });
    Some(id)
}

/// The players who stand in a square of the map's dimension, where the map shows their signs.
fn standing(w: &Win, sq: Square) -> impl Iterator<Item = &Player> {
    let dim = w.map.as_ref().filter(|_| w.layers.marks).map(|m| m.dim.id.as_str());
    let inside = move |v: f64, from: i32| v >= f64::from(from * 16) && v < f64::from((from + sq.n) * 16);
    w.layer.players.iter().filter(move |p| p.pos[1].is_finite() && inside(p.pos[0], sq.x0) && inside(p.pos[2], sq.z0) && Some(p.dim.as_str()) == dim)
}

/// What to make of a square now: flying, cut (the cut opens caves however deep), with «Изучить» open (its frame goes
/// down to the ore) or with «Рентген» on, what is deep under the land too, and with a cut the box's walls all the way down.
/// «Рентген» leaves the ground out and all as bright as by day: no light, no beautiful look. The Nether's roof only if chosen.
fn wanted(w: &Win, fly: bool) -> Extent {
    let xray = xray_view::on(w);
    let soft = w.solid.looks.fancy && !xray;
    let (light, things, spawn) = ((w.solid.looks.light || soft) && !xray, w.solid.looks.things, w.layers.spawn);
    w.map.as_ref().map_or(Extent::default(), |m| {
        let roofed = m.dim.id == NETHER;
        let cut = cut(w).is_some();
        let deep = !roofed && (fly || cut || w.solid.study.on || xray);
        Extent { slice: m.slice.filter(|_| roofed), depth: m.depth, roofed, deep, walls: cut, light, soft, things, spawn, xray, roof: roofed && w.solid.looks.roof }
    })
}

/// What is there of the square: with the beautiful look switched off, its light is no longer on the card. Where monsters
/// can appear stays made, hidden, till the square is made anew.
fn still(has: Extent, looks: &Looks) -> Extent {
    Extent { soft: has.soft && looks.fancy, ..has }
}

/// Whether the square is to be made anew at once: what is there already stays till it moves, only more is asked for.
fn more(has: Extent, what: Extent) -> bool {
    (what.deep && !has.deep) || (what.walls && !has.walls) || what.light != has.light || (what.soft && !has.soft) || what.things != has.things || (what.spawn && !has.spawn) || what.xray != has.xray || what.roof != has.roof
}

/// The height the view is cut at: the map's; under the Nether's roof its own.
fn cut(w: &Win) -> Option<i32> {
    let m = w.map.as_ref()?;
    if m.dim.id == NETHER { w.solid.roof_cut } else { m.slice }
}

/// The height cut of the map's tiles the far land is made of: the Nether's, always cut under its roof. Elsewhere the land's
/// top: a cut takes the far land away (it would be the caves' floors).
fn far_cut(map: &super::Map) -> (Option<i32>, Option<i32>) {
    (map.slice.filter(|_| map.dim.id == NETHER), map.depth)
}

/// Each far ring's part of the far land, placed in the box's blocks of `shape` (its corner at `span`'s).
fn far_parts(f: &far::Far, span: [i32; 4], shape: &Shape) -> Vec<crate::os::FarPart> {
    let low = shape.origin[1] as i32;
    let pieces = |p: &far::Part| p.pieces.iter().map(|q| (q.first as i32, q.count as i32, [[q.from[0] as f32, 0.0, q.from[1] as f32], [q.to[0] as f32, q.top as f32, q.to[1] as f32]])).collect();
    f.parts.iter().map(|p| crate::os::FarPart { scale: [p.cell as f32, p.high as f32, p.cell as f32], shift: [(p.x0 - span[0]) as f32, (-64 - low) as f32, (p.z0 - span[1]) as f32], pieces: pieces(p) }).collect()
}

/// The far land made: to the view, if it still wants it. For the square shown, in its place; for the next square, the
/// two together take the old ones' place.
pub(super) fn far_arrived(w: &mut Win, made: FarMade, now: f64) {
    let Some(o) = w.solid.open.as_mut() else { return };
    let took = made.took.as_secs_f64() * 1000.0;
    if made.id == o.far_id {
        o.far_busy = false;
    }
    // On a flight, the land it leaves stays till its middle.
    if o.travel.as_ref().is_some_and(|t| !t.over()) && o.next.as_ref().is_some_and(|n| n.id == made.id) {
        o.waiting = Some(made);
        return;
    }
    if made.id == o.id || o.next.as_ref().is_some_and(|n| n.id == made.id) {
        w.solid.tiles.shown = made.blocks.clone(); // the rings are without them now
    }
    if made.id == o.id {
        let Some(shape) = o.shape.as_ref() else { return };
        let parts = far_parts(&made.far, made.span, shape);
        o.far = Some((made.far.bytes(), took));
        o.ground = made.far.ground;
        if let Ok(mut g) = o.gpu.lock() {
            g.pending_far = Some((made.far.faces, parts));
        }
    } else if o.next.as_ref().is_some_and(|n| n.id == made.id) {
        let Some(Next { id, at, n, what, players, made: Some((mesh, shape)), .. }) = o.next.take() else { return };
        let parts = far_parts(&made.far, made.span, &shape);
        // Another size: as far for it as the camera was for the old one.
        let dist = o.goal.dist * n as f32 / o.n as f32;
        let same = at == o.at && n == o.n; // made anew: the camera stays as it is
        (o.id, o.at, o.n, o.what, o.players) = (id, at, n, what, players);
        o.far = Some((made.far.bytes(), took));
        o.ground = made.far.ground;
        // The camera stays where it is in the world; it looks at the new land's height, gliding there.
        if o.fly.is_none() && !same {
            let goal = Cam { at: [o.goal.at[0], shape.middle, o.goal.at[2]], dist, ..o.goal }.kept(shape.size);
            match o.travel.as_mut() {
                Some(t) => t.aim(goal),
                None => (o.from, o.since, o.secs) = (o.cam, now, GLIDE),
            }
            o.goal = goal;
        }
        o.shape = Some(shape);
        o.cut = None; // its caps anew
        o.far_seen = u64::MAX; // its finer tiles asked for, the far land made again as they come
        if let Ok(mut g) = o.gpu.lock() {
            (g.pending, g.pending_far, g.pending_caps) = (Some(mesh), Some((made.far.faces, parts)), None);
        }
    }
}

/// A mesh made: to the view, if it still wants it.
pub(super) fn arrived(w: &mut Win, made: Made) {
    if w.solid.open.is_none() {
        return;
    }
    // Named by their mods before one points at them.
    super::things::met(w, made.mesh.things.list.iter().flat_map(|t| t.being.ids()));
    let Some(o) = w.solid.open.as_mut() else { return };
    let mut m = made.mesh;
    let origin = [(made.square.x0 * 16) as f32, m.low as f32, (made.square.z0 * 16) as f32];
    let room = std::mem::take(&mut m.room);
    let shape = Shape { size: m.size, origin, bottom: m.bottom, middle: m.low as f32 + m.middle, room, faces: m.faces(), water: m.water_faces(), layers: m.layers, pictures: m.picture_bytes(), bytes: m.bytes(), chunks: m.chunks, took: made.took, gates: std::mem::take(&mut m.gates), things: std::mem::take(&mut m.things.list), areas: m.areas.clone(), facts: made.facts, counts: None };
    if let Some(n) = o.next.as_mut().filter(|n| n.id == made.id) {
        n.made = Some((m, shape)); // waits for its far land
        return;
    }
    if made.id != o.id {
        return;
    }
    // The camera where it was, or seeing the whole box the first time, looking at its middle.
    let middle = [origin[0] + m.size[0] as f32 / 2.0, shape.middle, origin[2] + m.size[2] as f32 / 2.0];
    let cam = if o.goal.dist > 0.0 { Cam { at: middle, ..o.goal } } else { Cam::start(m.size, middle) };
    let mut cam = cam.kept(m.size);
    if let Some(l) = o.landing.take() {
        // Out of a portal: no tilt from the map's view.
        let (at, fly, inside) = gate::come_out(l, &shape);
        (cam, o.fly, o.in_gate, o.intro) = (at, fly, inside, false);
        o.eye_was = cam.eye();
        o.map_view = w.map.as_ref().map_or(o.map_view, |m| m.view);
    }
    (o.cam, o.from, o.goal) = (cam, cam, cam);
    if let Ok(mut g) = o.gpu.lock() {
        *g = Gpu { pending: Some(m), ..Default::default() };
    }
    o.shape = Some(shape);
    // Its far land at once: the view is shown when both are made (`ready`).
    if let Some(map) = w.map.as_mut() {
        ask_far(o, map, (o.id, o.at, o.n), rings(w.solid.looks.reach), w.solid.tiles.made(), 0.0);
    }
}

/// The game wrote these chunks: the square is made again, if they are in it, and the tiles that have them.
pub(super) fn written(s: &mut Solid, chunks: &[(i32, i32)]) {
    s.tiles.written(chunks);
    if let Some(o) = s.open.as_mut() {
        let sq = Square::around(o.at, o.n);
        o.stale |= chunks.iter().any(|c| (sq.x0..sq.x0 + sq.n).contains(&c.0) && (sq.z0..sq.z0 + sq.n).contains(&c.1));
    }
}

/// The game wrote the mobs and things of these chunks: only the square shows them.
pub(super) fn moved(s: &mut Solid, chunks: &[(i32, i32)]) {
    if let Some(o) = s.open.as_mut().filter(|o| o.what.things) {
        let sq = Square::around(o.at, o.n);
        o.stale |= chunks.iter().any(|c| (sq.x0..sq.x0 + sq.n).contains(&c.0) && (sq.z0..sq.z0 + sq.n).contains(&c.1));
    }
}

/// Another dimension is shown: the view opens there as well; one that was closing is left at once.
pub(super) fn follow_dim(w: &mut Win) {
    let shown = w.map.as_ref().map(|m| m.dim.id.as_str());
    if w.solid.open.as_ref().is_some_and(|o| o.closing && shown.is_some_and(|d| d != o.dim)) {
        leave(w);
        w.keys_to_map = true;
        return;
    }
    let here = w.map.as_ref().filter(|m| m.ready).map(|m| m.dim.id.as_str());
    let other = w.solid.open.as_ref().is_some_and(|o| here.is_some_and(|h| h != o.dim));
    let asked = here.is_some() && w.solid.wanted && w.solid.aim.as_ref().is_some_and(|a| Some(a.0.as_str()) == here);
    if other || asked {
        w.solid.wanted = false;
        open(w, None);
    }
}

/// Whether the view can be shown in the map's place: its square and far land made (the map stays until then).
pub(super) fn ready(w: &Win) -> bool {
    let here = w.map.as_ref().map(|m| m.dim.id.as_str());
    w.solid.open.as_ref().is_some_and(|o| Some(o.dim.as_str()) == here && o.shape.is_some() && (o.far.is_some() || !o.far_busy))
}

/// The cards beside the view make room for the portal planner's: «Изучить» closes, the panel too.
pub(super) fn make_room(w: &mut Win) {
    study_view::close(w);
    w.solid.panel = false;
}

/// The square shown in 3D, if the view is open in the map's dimension.
pub(super) fn square(w: &Win) -> Option<Square> {
    let o = w.solid.open.as_ref().filter(|_| ready(w))?;
    Some(Square::around(o.at, o.n))
}

/// Flying: whether the mouse is caught; None: turning round a point, or no view.
pub(super) fn flight(w: &Win) -> Option<bool> {
    w.solid.open.as_ref().filter(|_| ready(w))?.fly.map(|f| f.caught)
}

/// The block pointed at (under the pointer; flying, in the middle), and its name in the game's words once read.
pub(super) fn pointed_at(w: &Win) -> Option<(Option<String>, [i32; 3])> {
    hud::pointed(w)
}

/// The block the 3D view looks at (flying: the eyes), if it is open in the map's dimension.
pub(super) fn look_point(w: &Win) -> Option<[i32; 3]> {
    let o = w.solid.open.as_ref().filter(|_| ready(w))?;
    let p = if o.fly.is_some() { o.cam.eye() } else { o.cam.at };
    Some(p.map(|v| v.floor() as i32))
}

/// To block `at` of dimension `k`, through the Nether's swirl (the portal planner's «Показать»).
pub(super) fn show_through(ctx: &egui::Context, w: &mut Win, k: usize, at: [i32; 3]) {
    let now = ctx.input(|i| i.time);
    gate::go_to(ctx, w, k, at, now);
}

/// Asks for the far land around square `at` (made for build `id`) of the map's tiles as they are now.
fn ask_far(o: &mut Open, map: &mut super::Map, (id, at, n): (u64, (i32, i32), i32), count: usize, blocks: far::Blocks, now: f64) {
    let square = Square::around(at, n);
    let span = [square.x0 * 16, square.z0 * 16, (square.x0 + square.n) * 16, (square.z0 + square.n) * 16];
    // Only the regions under the far land, of its cut.
    let cut = far_cut(map);
    let regions = far::regions(span, count - 1);
    let tiles = regions.iter().filter_map(|k| map.tiles.get(k).filter(|t| (t.slice, t.depth) == cut).map(|t| (*k, t.clone()))).collect();
    o.far_ask = Some(FarAsk { id, tiles, cut, span, count, blocks });
    (o.far_seen, o.far_at, o.far_busy, o.far_id) = (map.drawn, now, true, id);
}

/// How many far rings choice `reach` (`Looks::reach`) shows: three at most where the card's depth is not reversed
/// (`os::depth_reversed`), else farther faces would flicker through those before them.
fn rings(reach: usize) -> usize {
    far::count(reach).min(if crate::os::depth_reversed() { far::RINGS.len() } else { 3 })
}

/// Looking straight down at `at` from as high as the map shows blocks as big (`scale`: points a block) in a view `high`
/// points high, north up, as the map is.
fn over(at: [f32; 3], scale: f64, high: f32, size: [u32; 3]) -> Cam {
    let dist = (high / scale.max(1e-3) as f32) / (2.0 * 25f32.to_radians().tan());
    Cam { yaw: 0.0, pitch: OVER, dist, at }.kept(size)
}

/// The land's top right under (or over) the eye, in the world: of the blocks where it is over them, else of the far land,
/// as finely as it is known (not the highest around: that would lift the camera away near any hill). Under a roof, the floor
/// of the cave the eye is in, or of the first one over it.
fn land(o: &Open, e: [f32; 3]) -> Option<f32> {
    let s = o.shape.as_ref()?;
    let b = [(e[0] - s.origin[0]).floor() as i32, (e[2] - s.origin[2]).floor() as i32];
    if o.what.roofed && s.room.over(b[0] as f32, b[1] as f32) {
        let y = if e[1].is_finite() { e[1] } else { s.middle };
        return s.room.floor([b[0], (y - s.origin[1]).floor() as i32, b[1]]).map(|y| y as f32 + s.origin[1]);
    }
    match s.room.top(b[0], b[1]) {
        Some(y) => Some(y as f32 + s.origin[1] + 1.0),
        None => o.ground.as_ref()?.top(e[0], e[2]).map(|h| h as f32 + 1.0),
    }
}

/// The far land the camera looks at: its block (x, z), how far it is.
fn looked_at(o: &Open, cam: Cam) -> Option<((i32, i32), f32)> {
    let eye = cam.eye();
    let d = cam.ray([0.0, 0.0], 1.0, 1.0).1;
    let mut t = 64.0;
    while t < 3400.0 {
        let p = [0, 1, 2].map(|k| eye[k] + d[k] * t);
        if land(o, p).is_some_and(|y| p[1] < y) {
            return Some(((p[0] as i32, p[2] as i32), t));
        }
        t *= 1.02;
    }
    None
}

/// The camera as the view is drawn from: lifted over the land where it would be in it.
fn shown(o: &Open) -> Cam {
    Cam { pitch: (o.cam.pitch + if o.fly.is_some() { 0.0 } else { o.lift }).min(OVER), ..o.cam }
}

/// The view in the map's place: `resp` is the map's own (drags, the wheel, the keyboard's focus).
pub(super) fn ui(ui: &mut egui::Ui, w: &mut Win, rect: Rect, resp: &egui::Response, now: f64) {
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Image, true, t!("world_map-3d-view")));
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(t!("world_map-3d-view.tip")));
    if std::mem::take(&mut w.keys_to_map) {
        resp.request_focus();
    }
    let ctx = ui.ctx().clone();
    intro(w, rect, now);
    let close = moves::go(ui, w, rect, resp, now);
    xray_view::keys(&ctx, w, resp);
    if let Some((kind, at)) = w.solid.open.as_mut().and_then(gate::crossed) {
        gate::enter(&ctx, w, kind, at, now);
    }
    follow(&ctx, w, now);
    let matrix = scene(ui, w, rect, now);
    signs::over_view(ui, w, rect, resp, matrix, now);
    study_view::over_view(ui, w, rect, matrix);
    plan_view::over_view(ui, w, rect, matrix);
    let close = plates::over_view(ui, w, rect, now) | close;
    chest_view::over_view(ui, w, rect);
    super::trader_view::over_view(ui, w, rect);
    // The map's round corners, kept by a frame over the view's square ones.
    let fill = ui.visuals().window_fill;
    ui.painter().rect_stroke(rect.expand(4.0), 16.0, egui::Stroke::new(8.0, fill), egui::StrokeKind::Middle);
    leaving(&ctx, w, rect, close, now);
    let caught = w.solid.open.as_ref().and_then(|o| o.fly).is_some_and(|f| f.caught);
    if resp.hovered() && !caught {
        let put = crate::world::put_view::putting(w).is_some();
        ctx.set_cursor_icon(if resp.dragged() { egui::CursorIcon::Grabbing } else if put { egui::CursorIcon::Crosshair } else { egui::CursorIcon::Grab });
    }
}

/// The first frame: the camera over the map's middle, as the map showed it, tilts down to the land.
fn intro(w: &mut Win, rect: Rect, now: f64) {
    let Some(o) = w.solid.open.as_mut() else { return };
    if std::mem::take(&mut o.intro)
        && let (Some(map), Some(s)) = (w.map.as_ref(), o.shape.as_ref())
    {
        let top = over([map.view.x as f32, s.middle, map.view.z as f32], map.view.scale, rect.height(), s.size);
        (o.cam, o.from, o.since, o.secs) = (top, top, now, TILT_IN);
        o.map_view = map.view;
    }
}

/// Closing: up to the map's view over the point one looks at, north up, then the map there.
fn leaving(ctx: &egui::Context, w: &mut Win, rect: Rect, mut close: bool, now: f64) {
    let scale = w.map.as_ref().map_or(1.0, |m| m.view.scale);
    let Some(o) = w.solid.open.as_mut() else { return };
    if close
        && let Some(s) = o.shape.as_ref()
        && !o.closing
        && crate::ui::anim(TILT_IN) > 0.0
    {
        let g = shown(o);
        let yaw = (g.yaw / std::f32::consts::TAU).round() * std::f32::consts::TAU; // the nearest way round to north
        let up = Cam { yaw, ..over(g.at, scale, rect.height(), s.size) };
        (o.cam, o.from, o.goal, o.since, o.secs, o.closing, o.lift) = (g, g, up, now, TILT_IN, true, 0.0);
        close = false;
        ctx.request_repaint();
    }
    let up = o.closing && o.cam == o.goal;
    if (close || up || o.closing)
        && let Some(f) = o.fly.as_mut().filter(|f| f.caught)
    {
        f.caught = false;
        let_go(ctx);
    }
    if close || up {
        let at = o.cam.at;
        leave(w);
        w.keys_to_map = true;
        if let Some(m) = w.map.as_mut() {
            (m.view.x, m.view.z) = (at[0] as f64, at[2] as f64); // where one went in 3D
        }
    }
}

/// The square follows the point one looks at, and what is wanted of it: another size, its depth, its light. Its far land
/// follows the map's tiles.
fn follow(ctx: &egui::Context, w: &mut Win, now: f64) {
    let looks = w.solid.looks;
    let Some(o) = w.solid.open.as_mut() else { return };
    // Once it is a quarter of the side from the square's middle, a new square is made around it (one at a time).
    let chunk = ((o.goal.at[0].floor() as i32) >> 4, (o.goal.at[2].floor() as i32) >> 4);
    let (fly, free) = (o.fly.is_some(), o.shape.is_some() && o.next.is_none());
    let moved = (chunk.0 - o.at.0).abs() >= o.n / 4 || (chunk.1 - o.at.1).abs() >= o.n / 4;
    // The far land around: made of the map's tiles; the map's readers are asked for finer ones near the square, and it
    // is made again when they come (at most twice a second). A next square made gets its own at once.
    let next = o.next.as_ref().filter(|n| n.made.is_some() && !n.far_asked).map(|n| (n.id, n.at, n.n));
    let (far_id, far_at, far_n) = next.unwrap_or((o.id, o.at, o.n));
    let square = Square::around(far_at, far_n);
    let span = [square.x0 * 16, square.z0 * 16, (square.x0 + square.n) * 16, (square.z0 + square.n) * 16];
    if o.shape.is_some()
        && let Some(map) = w.map.as_mut()
    {
        if std::mem::take(&mut map.requeue) || o.far_seen == u64::MAX {
            // The rings made of finer tiles than the summary's ask the map's readers for them.
            let rings: Vec<(Vec<(i32, i32)>, usize)> = (0..rings(looks.reach)).filter(|&k| far::RINGS[k].0 > 0).map(|k| (far::regions(span, k), far::RINGS[k].0)).collect();
            let cut = far_cut(map);
            super::map::read_far(map, &rings, cut);
        }
        if (next.is_some() || map.drawn != o.far_seen || w.solid.tiles.changed) && !o.far_busy {
            // For the map's finer tiles at most twice a second; for tiles of blocks, which come many, less often.
            let each = if map.drawn != o.far_seen { 0.5 } else { 1.5 };
            if next.is_some() || now - o.far_at >= each {
                w.solid.tiles.changed = false;
                ask_far(o, map, (far_id, far_at, far_n), rings(looks.reach), w.solid.tiles.made(), now);
                if let Some(n) = o.next.as_mut().filter(|_| next.is_some()) {
                    n.far_asked = true;
                }
            } else {
                ctx.request_repaint_after(Duration::from_secs_f64((each - (now - o.far_at)).max(0.02)));
            }
        }
    }
    o.what = still(o.what, &looks);
    let (has, n) = (o.what, o.n);
    let what = wanted(w, fly);
    // «Изучить» closed: what it made deep goes at once, not when the square moves.
    let lighter = study_view::lighter(&mut w.solid.study, has.deep && !what.deep);
    // Their signs switched on or off: at once. They moved, or changed what they wear: as what the game writes.
    let players = w.solid.open.as_ref().map(|o| {
        let now = || standing(w, Square::around(o.at, o.n));
        (now().next().is_none() != o.players.is_empty(), !now().eq(&o.players))
    });
    let (shown, changed) = players.unwrap_or_default();
    let more = more(has, what) || n != looks.side || lighter || shown;
    let Some(o) = w.solid.open.as_mut() else { return };
    o.stale |= changed;
    // Written by the game since: the same square anew, not too often.
    let again = o.stale && o.travel.is_none() && now - o.made_at > AGAIN;
    let chunk = if again && !moved { o.at } else { chunk };
    if free
        && (moved || more || again)
        && let players = standing(w, Square::around(chunk, looks.side)).cloned().collect()
        && let Some(id) = ask(w, chunk, fly)
        && let Some(o) = w.solid.open.as_mut()
    {
        (o.stale, o.made_at) = (false, now);
        o.next = Some(Next { id, at: chunk, n: looks.side, what, players, made: None, far_asked: false });
    }
}

/// The scene drawn; the matrix it is seen by.
fn scene(ui: &egui::Ui, w: &mut Win, rect: Rect, now: f64) -> Option<[f32; 16]> {
    let (looks, slice) = (w.solid.looks, cut(w));
    let pull = gate::pull(w, now);
    // «Изучить» with only the ore shown in its frame: what is hidden there, and what is shown in its place when it changed.
    let shown_now = w.solid.open.as_ref().and_then(|o| Some((o.shape.as_ref()?.origin, (Arc::as_ptr(&o.gpu) as usize, o.shape.as_ref()?.faces))));
    let clip = shown_now.and_then(|(origin, _)| study_view::clip(w, origin));
    let inner = shown_now.and_then(|(origin, card)| study_view::inside_wanted(w, origin, card));
    let dim = w.map.as_ref().map(|m| m.dim.id.clone()).unwrap_or_default();
    let ghosts = plan_view::ghosts(w);
    let o = w.solid.open.as_mut()?;
    let cam = shown(o);
    let eye = cam.eye();
    // In flight, how far under the land's top the eyes are: from there what is deep under it is seen too, and the
    // way to the caves' dark colour goes by a few blocks.
    let depth = o.fly.map_or(f32::MIN, |_| land(o, eye).or(o.shape.as_ref().map(|s| s.middle)).unwrap_or(0.0) - eye[1]);
    // The sky's colours go by what hides it: not by leaves, nor by the floor over one's head — but in the rock itself, by all.
    let buried = o.fly.map_or(0.0, |_| {
        if o.shape.as_ref().is_some_and(|s| s.room.hard([0, 1, 2].map(|k| (eye[k] - s.origin[k]).floor() as i32))) {
            return depth;
        }
        let roof = o.shape.as_ref().and_then(|s| s.room.roof((eye[0] - s.origin[0]).floor() as i32, (eye[2] - s.origin[2]).floor() as i32).map(|y| y as f32 + s.origin[1]));
        roof.map_or(depth, |y| y - eye[1]) - 4.0
    });
    let water = o.fly.and(o.shape.as_ref()).and_then(|s| s.room.water([0, 1, 2].map(|k| eye[k] - s.origin[k])));
    let s = o.shape.as_mut().filter(|s| s.faces > 0 || o.far.is_some())?;
    // The height cut, at once as its slider goes: the card cuts the land, what it goes through is made here.
    // Till what is deep under the land is made, no lower than the box's floor.
    s.room.cut = slice.map(|y| (y - s.origin[1] as i32).max(if o.what.deep { i32::MIN } else { 0 }));
    let caps = (s.room.cut != o.cut).then(|| s.room.caps());
    let inner = inner.map(|(f, cells)| s.room.inside(f.lo, f.hi, &cells));
    o.cut = s.room.cut;
    // How many cells of each kind are drawn: counted again only when the cut or the depth changes.
    let deep_drawn = depth > -1.0 || o.cut.is_some();
    if !s.areas.cells.is_empty() && s.counts.is_none_or(|c| (c.0, c.1) != (o.cut, deep_drawn)) {
        s.counts = Some((o.cut, deep_drawn, s.areas.count(o.cut.map(|c| c + 2), deep_drawn)));
    }
    // The scene goes as far as the far land's last ring: its corners from the box's middle.
    let reach = (far::edge(rings(looks.reach)) * 2) as f32 * 0.75;
    // What is nearer than this is not drawn: walking, one stands right against a wall.
    let near = o.fly.map_or(0.5, |f| if f.body.is_some() { 0.1 } else { 0.25 });
    let aspect = rect.width() / rect.height().max(1.0);
    let zoom = pull * o.zoom.now * o.travel.as_ref().map_or(1.0, |t| t.zoom());
    let matrix = cam.matrix(s.origin, s.size, aspect, if o.far.is_some() { reach } else { 0.0 }, near, zoom);
    let (air, dark) = match dim.as_str() {
        NETHER => (NETHER_FOG, 0.0),
        END => (END_FOG, 0.0),
        _ => (DAY, (buried / 12.0).clamp(0.0, 1.0)),
    };
    // The time of day: where there is one. It is the sky's: the light of the Nether and the End does not change.
    let hour = if matches!(dim.as_str(), NETHER | END) { None } else { looks.hour.ticks(w.layer.time) };
    let fancy = looks.fancy && o.what.soft;
    let open_sky = !matches!(dim.as_str(), NETHER | END);
    let falls = fancy.then(|| if open_sky { looks.weather.falls() } else { [0.0; 3] });
    if o.seen.step(now, hour, falls, crate::ui::calm()) {
        ui.ctx().request_repaint();
    }
    let (hour, falls) = (o.seen.ticks(), o.seen.falls());
    let (air, mut day) = sky::at(hour, air.map(part), if dim == NETHER { 0.62 } else { 0.5 }, falls[0]);
    if fancy {
        // The beautiful look's own: the Nether is lit all over, what is dark is darker.
        day.least = if dim == NETHER { 1.5 } else { day.least * 1.25 };
    } else if (!looks.light && hour.is_none()) || o.what.xray {
        day.least = 1.0; // all as bright
    }
    let (mut air, mut dark) = (air, dark);
    if let Some(c) = water {
        // Under water: its own colour all round, deeper by night.
        let c = c.map(|v| v as f32 / 255.0 * (0.14 + 0.36 * day.light));
        (air, dark) = ([[c[0] * 1.15, c[1] * 1.25, c[2] * 1.15], [c[0] * 0.75, c[1] * 0.85, c[2] * 0.85]], 0.0);
        (day.bodies, day.glow[3]) = ([0.0; 3], 0.0);
    }
    let shade = |c: [f32; 3]| [0, 1, 2].map(|k| c[k] * (1.0 - dark) + part(CAVE)[k] * dark * (0.3 + 0.7 * day.light));
    if dark > 0.0 {
        day.bodies = day.bodies.map(|b| b * (1.0 - dark));
        day.glow[3] *= 1.0 - dark;
    }
    let sky = crate::os::Sky { top: shade(air[0]), back: shade(air[1]), ways: [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].map(|p| cam.ray(p, aspect, zoom).1) };
    // Looking nearer, the land looked at is made finer: its cells a few pixels big.
    if o.zoom.on()
        && let Some((at, far)) = looked_at(o, cam)
    {
        let blocks = far * 2.0 * 25f32.to_radians().tan() / (zoom * rect.height() * ui.ctx().pixels_per_point()) * 3.5;
        let v = if blocks < 1.5 { 0 } else if blocks < 3.0 { 1 } else { 2 };
        w.solid.tiles.focus = Some((at, v, now + 4.0));
    }
    let o = w.solid.open.as_mut()?;
    let s = o.shape.as_mut()?;
    // The far land's tiles in sight: not those wholly on the far side of one of the view's planes.
    let origin = s.origin;
    let tiles = w.solid.tiles.in_sight(&|min, max| {
        (0..4).any(|plane| {
            let (axis, sign) = (plane / 2, if plane % 2 == 0 { 1.0 } else { -1.0 });
            let d: [f32; 4] = std::array::from_fn(|c| matrix[c * 4 + 3] + sign * matrix[c * 4 + axis]);
            // The box's corner nearest to the plane's inside.
            let p: [f32; 3] = std::array::from_fn(|k| if d[k] >= 0.0 { max[k] - origin[k] } else { min[k] - origin[k] });
            d[0] * p[0] + d[1] * p[1] + d[2] * p[2] + d[3] < 0.0
        })
    });
    // Nothing moves while Modivi is not before the player's eyes: the game beside it needs the card.
    let moves = looks.moving && !crate::ui::calm() && ui.input(|i| i.focused);
    let time = if moves { now } else { o.time };
    o.time = time;
    let beauty = fancy.then(|| {
        let (light, shadows) = sky::shines(&day);
        let under = if water.is_some() { 1.0 } else { (buried / 6.0 + 0.5).clamp(0.0, 1.0) };
        crate::os::Beauty { grey: falls[0], rain: falls[1], snow: falls[2], light, shadows: if open_sky { shadows * (1.0 - 0.88 * falls[0]) } else { 0.0 }, clouds: 192.0 - origin[1], under: if o.fly.is_some() { under } else { 0.0 }, sky: open_sky && o.fly.is_some(), drift: [origin[0].rem_euclid(6144.0), origin[2].rem_euclid(6144.0)], dives: water.is_some(), wet: o.seen.wet() }
    });
    let view = crate::os::View3d { matrix, sky, fade: if water.is_some() { [eye[0] - s.origin[0], eye[2] - s.origin[2], 74.0] } else { [cam.at[0] - s.origin[0], cam.at[2] - s.origin[2], reach * 2.0 / 3.0] }, wet: water.is_some(), deep: depth > -1.0 || o.cut.is_some(), top: o.cut.map(|y| y as f32 + 1.0), eye: [0, 1, 2].map(|k| eye[k] - origin[k]), origin: s.origin, hole: [0.0, 0.0, s.size[0] as f32, s.size[2] as f32], tiles, day, time: (time % 3600.0) as f32, wind: if !looks.moving || crate::ui::calm() { 0.0 } else if fancy { 1.5 + falls[1] } else { 1.0 }, sight: cam.sight(), beauty, areas: shown_areas(w.layers.spawn, w.layers.spawn_night, o.what.spawn), strong: crate::ui::contrast(), clip, ghosts, bare: o.what.xray };
    let card = w.solid.tiles.card.clone();
    // The game's ticks, for the pictures that move: not with less motion.
    let moving = moves;
    let tick = if looks.moving && !crate::ui::calm() { (time * 20.0) as u64 } else { 0 };
    let gpu = o.gpu.clone();
    if let Some(caps) = caps
        && let Ok(mut g) = gpu.lock()
    {
        g.pending_caps = Some(caps);
    }
    if let Some(inner) = inner
        && let Ok(mut g) = gpu.lock()
    {
        g.pending_inside = Some(inner);
    }
    if moving && fancy {
        ui.ctx().request_repaint_after(Duration::from_secs_f64(1.0 / 60.0)); // waves, clouds, leaves: no more often
    } else if moving && gpu.lock().is_ok_and(|g| !g.moving.is_empty()) {
        ui.ctx().request_repaint_after(Duration::from_secs_f64(TICK));
    }
    // A picture asked for: as the view is, finer, without what is over it.
    let shoot = std::mem::take(&mut w.solid.shoot).then(|| {
        let px = rect.size() * ui.ctx().pixels_per_point();
        let k = (3840.0 / px.x).clamp(1.0, 2.0);
        ([(px.x * k) as i32, (px.y * k) as i32], w.solid.shot.clone())
    });
    let repaint = ui.ctx().clone();
    let draw = eframe::egui_glow::CallbackFn::new(move |info, painter| {
        let Ok(mut g) = gpu.lock() else { return };
        if let Some(mut mesh) = g.pending.take() {
            let quads: Vec<[i16; 20]> = mesh.quads.iter().map(|q| q.0).collect();
            let old = g.scene.take(); // what it keeps from square to square
            g.scene = crate::os::Scene3d::new(painter.gl(), &mesh.faces, mesh.counts, &quads, (&mesh.pictures, mesh.layers), old);
            if let Some(s) = g.scene.as_mut() {
                s.set_cells(std::mem::take(&mut mesh.cells), mesh.size);
            }
            if let Some(s) = g.scene.as_mut().filter(|_| !mesh.areas.cells.is_empty()) {
                // Those the sky's air reaches first: the deep ones are drawn only with what is deep under the land.
                let deep = |c: &&[u16; 4]| c[3] & spawn::DEEP != 0;
                let cells: Vec<[u16; 4]> = mesh.areas.cells.iter().filter(|c| !deep(c)).chain(mesh.areas.cells.iter().filter(deep)).copied().collect();
                s.set_areas(&cells, mesh.areas.cells.iter().filter(|c| !deep(c)).count());
            }
            if let Some(s) = g.scene.as_mut().filter(|_| !mesh.things.faces.is_empty()) {
                s.set_things(&mesh.things.faces, &mesh.things.sheet, mesh.things.size);
            }
            g.moving = std::mem::take(&mut mesh.moving).into_iter().map(|m| (m, 0)).collect();
            let failed = g.scene.is_none();
            if std::mem::replace(&mut g.failed, failed) != failed {
                repaint.request_repaint(); // to say so
            }
        }
        let Ok(mut card) = card.lock() else { return };
        lods::to_card(&mut card, painter.gl());
        let (far, caps, inner) = (g.pending_far.take(), g.pending_caps.take(), g.pending_inside.take());
        let Gpu { scene: Some(scene), moving, .. } = &mut *g else { return };
        if let Some((faces, parts)) = far {
            scene.set_far(&faces, parts);
        }
        if let Some((faces, land)) = caps {
            scene.set_caps(&faces, land);
        }
        if let Some(faces) = inner {
            scene.set_inside(&faces);
        }
        let mut frames: Vec<(u16, &[u8])> = Vec::new();
        for (m, shown) in moving.iter_mut() {
            let frame = m.at(tick);
            if std::mem::replace(shown, frame) != frame
                && let Some(levels) = m.frames.get(frame)
            {
                frames.push((m.layer, levels));
            }
        }
        if !frames.is_empty() {
            scene.animate(&frames);
        }
        if let Some((size, shot)) = &shoot
            && let Some(raw) = scene.picture(*size, &view, card.lods.as_ref(), painter.intermediate_fbo())
            && let Ok(mut s) = shot.lock()
        {
            *s = Some((raw, size[0] as u32, size[1] as u32));
            repaint.request_repaint();
        }
        scene.paint(&info, &view, card.lods.as_ref(), painter.intermediate_fbo());
    });
    ui.painter().add(egui::PaintCallback { rect, callback: Arc::new(draw) });
    if let Some(t) = &o.travel {
        t.paint(ui.painter(), rect, Color32::from_rgb((sky.back[0] * 255.0) as u8, (sky.back[1] * 255.0) as u8, (sky.back[2] * 255.0) as u8));
    }
    Some(matrix)
}

/// The kinds of «Где могут появиться монстры» to draw (`os::View3d::areas`): with the layer on and made, always, and at
/// night when that is asked for too.
fn shown_areas(on: bool, night: bool, made: bool) -> u32 {
    if on && made { spawn::ALWAYS as u32 | if night { spawn::NIGHT as u32 } else { 0 } } else { 0 }
}

/// The view is to be drawn as a picture of its own.
pub(super) fn shoot(w: &mut Win) {
    w.solid.shoot = true;
}

/// That picture, once the card has drawn it: RGBA, its width and height.
pub(super) fn shot(w: &Win) -> Option<(Vec<u8>, u32, u32)> {
    w.solid.shot.lock().ok()?.take()
}

/// A picture of the view made: where to write it. `App::world_frame` writes it in the background.
pub(super) fn pictured(w: &mut Win) -> Option<super::layers::Picture> {
    let (raw, wide, high) = shot(w)?;
    let dim = w.map.as_ref().map(|m| super::dim_name(&m.dim.id)).unwrap_or_default();
    let path = super::layers::free_name(&crate::share::pack::downloads_dir(), &w.name, &format!("{dim} 3D"))?;
    Some((raw, wide, high, path))
}

/// The picture is written: told over the view.
pub(super) fn told(w: &mut Win, text: String, now: f64) {
    if w.solid.open.is_some() {
        w.solid.told = Some((text, now + 3.5));
    }
}

/// A point of the world on the screen, and how far it is from the eyes; none behind them.
fn on_screen(matrix: &[f32; 16], origin: [f32; 3], rect: Rect, v: [f32; 3]) -> Option<(egui::Pos2, f32)> {
    let q = [v[0] - origin[0], v[1] - origin[1], v[2] - origin[2], 1.0];
    let c: [f32; 4] = std::array::from_fn(|r| (0..4).map(|k| matrix[k * 4 + r] * q[k]).sum());
    (c[3] > 0.01).then(|| (pos2(rect.center().x + c[0] / c[3] * rect.width() / 2.0, rect.center().y - c[1] / c[3] * rect.height() / 2.0), c[3]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_keyboard_centre_hits_a_real_chest_and_returns_to_map() {
        use egui::Key;
        for fly in [false, true] {
            let root = crate::testkit::game_folder(if fly { "risk-fly" } else { "risk-orbit" });
            let world = super::super::solid::tests::dim(if fly { "risk-chest-fly" } else { "risk-chest-orbit" },
                &[(0, 0, vec![(8, 4, 8, "minecraft:stone"), (8, 5, 8, "minecraft:chest")])]);
            crate::game::prefs::save_setting(&root, crate::game::prefs::WORLD_FAIR, serde_json::json!({world.to_string_lossy(): false}));
            let ctx = egui::Context::default();
            let mut app = crate::App::before_check(&ctx, root);
            app.open_world(&world);
            let mut win = crate::testkit::Window::new(&ctx, 1280., 820.);
            let key = |key| [true, false].map(|pressed| egui::Event::Key { key, pressed, physical_key: None, repeat: false, modifiers: Default::default() }).into();
            win.until(&mut app, 10., |tree| crate::testkit::node(tree, &t!("world_map-map")).is_some());
            for _ in 0..400 {
                win.draw(&mut app);
                if app.world.win.as_ref().unwrap().map.as_ref().is_some_and(|m| m.ready) { break; }
                std::thread::sleep(Duration::from_millis(10));
            }
            let w = app.world.win.as_mut().unwrap();
            w.map.as_mut().unwrap().go_to(crate::world::View { x: 8., z: 8., scale: 1. }, 0.);
            w.keys_to_map = true;
            win.settle(&mut app);
            win.draw_with(&mut app, key(Key::M));
            win.until(&mut app, 15., |tree| crate::testkit::node(tree, &t!("world_map-3d-view")).is_some());
            let w = app.world.win.as_mut().unwrap();
            assert!(ready(w));
            let o = w.solid.open.as_mut().unwrap();
            let cam = Cam { yaw: 0., pitch: 1.54, dist: 12., at: [8.5, 5.5, 8.5] };
            (o.intro, o.cam, o.from, o.goal, o.secs, o.lift) = (false, cam, cam, cam, 0., 0.);
            if fly { o.fly = Some(Fly::new()); }
            let shape = o.shape.as_ref().unwrap();
            let (eye, dir) = cam.ray([0., 0.], 1.6, 1.);
            let local = [0,1,2].map(|i| eye[i] - shape.origin[i]);
            let (hit, _) = shape.room.ray_past(local, dir, 100., &|_| false).expect("real geometry");
            assert_eq!([0,1,2].map(|i| hit[i]+shape.origin[i] as i32), [8,5,8]);
            win.draw_with(&mut app, vec![egui::Event::PointerGone]);
            for _ in 0..200 {
                win.draw(&mut app);
                if app.world.win.as_ref().unwrap().solid.open.as_ref().unwrap().point.as_ref().is_some_and(|p| p.done) { break; }
                std::thread::sleep(Duration::from_millis(5));
            }
            let point = app.world.win.as_ref().unwrap().solid.open.as_ref().unwrap().point.as_ref();
            assert_eq!(point.map(|p| p.at), Some([8,5,8]), "fly={fly}");
            win.draw_with(&mut app, key(Key::Enter));
            assert!(app.world.win.as_ref().unwrap().solid.chest_open());
            win.draw_with(&mut app, key(Key::Escape));
            let back = win.settle(&mut app);
            assert!(!app.world.win.as_ref().unwrap().solid.chest_open());
            assert!(back.nodes.iter().any(|(id, n)| *id == back.focus && n.label() == Some(&t!("world_map-3d-view"))));
            win.draw_with(&mut app, key(Key::M));
            let tree = win.settle(&mut app);
            assert!(crate::testkit::node(&tree, &t!("world_map-map")).is_some());
            assert!(app.world.win.as_ref().unwrap().solid.open.is_none());
        }
    }

    /// Players stand in the view where their signs are: only those of its square and dimension, and not with the signs off;
    /// who moved is stood anew.
    #[test]
    fn players_where_their_signs_are() {
        use crate::world::nbt::write::{V, file, gzip};
        let root = crate::testkit::game_folder("view3d-players");
        let world = super::super::solid::tests::dim("view3d-players", &[(0, 0, vec![(8, 4, 8, "minecraft:stone")])]);
        std::fs::create_dir_all(world.join("players/data")).unwrap();
        let save = |n: u32, dim: &str, x: f64| {
            let t = file(V::C(vec![("Pos", V::List(6, vec![V::D(x), V::D(5.0), V::D(8.5)])), ("Dimension", V::S(dim))]));
            std::fs::write(world.join(format!("players/data/00000000-0000-0000-0000-00000000000{n}.dat")), gzip(&t)).unwrap();
        };
        save(1, "minecraft:overworld", 8.5);
        save(2, "minecraft:overworld", 9000.0);
        save(3, "minecraft:the_nether", 8.5);
        crate::game::prefs::save_setting(&root, crate::game::prefs::WORLD_FAIR, serde_json::json!({world.to_string_lossy(): false}));
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root);
        app.open_world(&world);
        let mut win = crate::testkit::Window::new(&ctx, 1280., 820.);
        let mut wait = |app: &mut crate::App, what: &str, done: &dyn Fn(&Win) -> bool| {
            for _ in 0..1000 {
                win.draw(app);
                if done(app.world.win.as_ref().unwrap()) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            panic!("{what}");
        };
        wait(&mut app, "the map and the players", &|w| w.map.as_ref().is_some_and(|m| m.ready) && w.layer.players.len() == 3);
        let shown = |w: &Win| w.solid.open.as_ref().filter(|o| o.shape.is_some() && o.next.is_none()).map(|o| o.players.iter().map(|p| (p.uuid.ends_with('1'), p.pos[0])).collect::<Vec<_>>());
        app.world.win.as_mut().unwrap().layers.marks = true;
        open(app.world.win.as_mut().unwrap(), Some((0, 0)));
        wait(&mut app, "one stands there", &|w| shown(w) == Some(vec![(true, 8.5)]));
        app.world.win.as_mut().unwrap().layers.marks = false;
        wait(&mut app, "none with the signs off", &|w| shown(w) == Some(vec![]));
        app.world.win.as_mut().unwrap().layers.marks = true;
        wait(&mut app, "back with them", &|w| shown(w) == Some(vec![(true, 8.5)]));
        let w = app.world.win.as_mut().unwrap();
        w.layer.players.iter_mut().find(|p| p.uuid.ends_with('1')).unwrap().pos[0] = 7.5;
        w.solid.open.as_mut().unwrap().made_at = f64::MIN; // long ago
        wait(&mut app, "who moved", &|w| shown(w) == Some(vec![(true, 7.5)]));
    }

    /// The looks chosen are kept and read back; what is not one of them is as usual.
    #[test]
    fn looks_kept() {
        // The beautiful look: its light is made with it, stays while it is on, and is made again when it is switched on again.
        let (off, on) = (Looks::USUAL, Looks { fancy: true, ..Looks::USUAL });
        let (plain, soft) = (Extent { light: true, ..Extent::default() }, Extent { light: true, soft: true, ..Extent::default() });
        assert!(more(still(plain, &on), soft) && !more(still(soft, &on), soft));
        assert!(!more(still(soft, &off), plain) && more(still(still(soft, &off), &on), soft));
        // The Nether's roof is made, or left out, at once.
        let (bare, roof) = (Extent { roofed: true, ..Extent::default() }, Extent { roofed: true, roof: true, ..Extent::default() });
        assert!(more(bare, roof) && more(roof, bare) && !more(still(roof, &Looks::USUAL), roof));
        for l in [Looks::USUAL, Looks { side: SIDES[0], reach: 1, fine: 0, light: false, things: false, ..Looks::USUAL }, Looks { moving: true, fancy: true, hour: Hour::At(11600), weather: Weather::Snow, roof: true, ..Looks::USUAL }] {
            assert_eq!(Looks::of(&l.kept()), l);
        }
        assert_eq!(Looks::of(&serde_json::Value::Null), Looks::USUAL);
        assert_eq!(Looks::of(&serde_json::json!({"side": 5, "reach": 9, "fine": 7, "light": "no"})), Looks { fine: lods::REACH.len() - 1, reach: far::CHOICES.len(), ..Looks::USUAL });
    }

    /// In flight the click that catches the mouse only catches it, as in the game; the caught mouse's next click is at the
    /// block in the middle. In frames of egui (the first one lays the view out): caught as `moves::mouse` catches, asked as
    /// `signs::over_view` asks.
    #[test]
    fn the_catching_click_only_catches() {
        let ctx = egui::Context::default();
        let mut f = Fly::new();
        let at = pos2(50.0, 50.0);
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let mut aimed = Vec::new();
        for click in [false, true, false, true] {
            let events = if click { vec![egui::Event::PointerMoved(at), press(true), press(false)] } else { Vec::new() };
            ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                let resp = ui.interact(ui.max_rect(), egui::Id::unique("view"), egui::Sense::click_and_drag());
                if !f.caught && resp.clicked_by(egui::PointerButton::Primary) {
                    catch(ui.ctx(), &mut f, &mut None);
                }
                aimed.push(f.aims(ui.ctx().cumulative_frame_nr()) && resp.clicked_by(egui::PointerButton::Primary));
            }).textures_delta.clear();
        }
        assert!(f.caught);
        assert_eq!(aimed, [false, false, false, true]);
    }

    /// A world's window over a world of two dimensions of one empty region each (in a temp folder), its map showing the
    /// Overworld: enough for the view to open (nothing is read).
    pub(super) fn window(name: &str) -> (crate::App, PathBuf) {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder(name);
        let world = root.join("saves/W");
        for d in ["region", "DIM-1/region"] {
            std::fs::create_dir_all(world.join(d)).unwrap();
            std::fs::write(world.join(d).join("r.0.0.mca"), vec![0u8; 8192]).unwrap();
        }
        std::fs::write(world.join("level.dat"), b"x").unwrap();
        let mut app = crate::App::before_check(&egui::Context::default(), root.clone());
        app.open_world(&world);
        app.world.win.as_mut().unwrap().dims = Some(crate::world::draw::dims(&world));
        app.world_show_dim(0, None);
        (app, root)
    }

    /// What is sent to the window in a frame where `f` is done.
    fn commands(ctx: &egui::Context, f: impl FnOnce()) -> Vec<egui::ViewportCommand> {
        let mut f = Some(f);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {
            if let Some(f) = f.take() {
                f();
            }
        });
        out.textures_delta.clear();
        out.viewport_output.remove(&egui::ViewportId::ROOT).map(|v| v.commands).unwrap_or_default()
    }

    /// Whether the mouse is shown and free again.
    fn freed(c: &[egui::ViewportCommand]) -> bool {
        c.iter().any(|c| matches!(c, egui::ViewportCommand::CursorVisible(true))) && c.iter().any(|c| matches!(c, egui::ViewportCommand::CursorGrab(egui::CursorGrab::None)))
    }

    /// Flying in the view open, the mouse caught.
    fn caught(ctx: &egui::Context, w: &mut Win) {
        commands(ctx, || {
            let f = w.solid.open.as_mut().unwrap().fly.insert(Fly::new());
            catch(ctx, f, &mut w.solid.grabbed);
        });
    }

    /// The mouse caught in flight is given back however the view goes: left, opened anew somewhere else, the world's
    /// window closed with it. Through a portal it stays caught, as in the game.
    #[test]
    fn the_mouse_comes_back() {
        let (mut app, root) = window("3d-mouse");
        let ctx = egui::Context::default();
        let w = app.world.win.as_mut().unwrap();
        open(w, Some((0, 0)));
        caught(&ctx, w);
        assert!(freed(&commands(&ctx, || leave(w))), "3D left");
        open(w, Some((0, 0)));
        caught(&ctx, w);
        assert!(freed(&commands(&ctx, || open(w, Some((5, 5))))), "opened anew");
        caught(&ctx, w);
        let through = commands(&ctx, || {
            gate::go_to(&ctx, w, 0, [3, 70, 3], 0.0);
            gate::step(&ctx, w, 5.0);
        });
        assert!(!freed(&through) && w.solid.open.as_ref().is_some_and(|o| o.landing.is_some_and(|l| l.caught())), "through a portal");
        assert!(freed(&commands(&ctx, || app.world.win = None)), "the window closed");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// No half way: 3D left on the way through a portal, the other side is not opened after it; back to the map while the
    /// swirl closes, one is not taken through; closing as another dimension is shown, the view is left.
    #[test]
    fn no_half_way() {
        let (mut app, root) = window("3d-half-way");
        let ctx = egui::Context::default();
        let w = app.world.win.as_mut().unwrap();
        open(w, Some((0, 0)));
        gate::go_to(&ctx, w, 1, [0, 70, 0], 0.0);
        assert!(gate::step(&ctx, w, 5.0) && w.solid.landing.is_some() && w.go.take().is_some(), "the Nether asked for");
        leave(w);
        assert!(w.solid.through.is_none() && w.solid.landing.is_none());
        assert!(!gate::step(&ctx, w, 6.0), "nothing goes on over the map");
        open(w, Some((0, 0)));
        gate::go_to(&ctx, w, 1, [0, 70, 0], 10.0);
        w.solid.open.as_mut().unwrap().closing = true;
        assert!(!gate::step(&ctx, w, 15.0) && w.solid.through.is_none() && w.go.is_none(), "back to the map meanwhile");
        app.world_show_dim(1, None);
        let w = app.world.win.as_mut().unwrap();
        follow_dim(w);
        assert!(w.solid.open.is_none(), "left, not half closed");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The map's «3D» button while the square is being made there does not begin it anew; for another place it does.
    #[test]
    fn asked_once() {
        let (mut app, root) = window("3d-asked-once");
        let w = app.world.win.as_mut().unwrap();
        from_map(w, None);
        let id = w.solid.open.as_ref().map(|o| o.id);
        assert!(w.solid.ask.take().is_some() && id.is_some());
        from_map(w, None);
        assert!(w.solid.ask.is_none() && w.solid.open.as_ref().map(|o| o.id) == id, "the same place");
        from_map(w, Some((7, 7)));
        assert!(w.solid.ask.is_some(), "another place");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Изучить» is for one time in 3D, as x-ray is: off once 3D is left, and the next square is not made deep for it.
    #[test]
    fn study_does_not_stay() {
        let (mut app, root) = window("3d-study");
        let w = app.world.win.as_mut().unwrap();
        open(w, Some((0, 0)));
        study_view::toggle(w);
        assert!(w.solid.study.on && wanted(w, false).deep);
        leave(w);
        assert!(!w.solid.study.on && !wanted(w, false).deep);
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// What a closed world's window asked for never lands in the next one's: a square made for the one before is not
    /// taken for the square asked now, which is.
    #[test]
    fn nothing_from_the_window_before() {
        let (mut before, root) = window("3d-before");
        let w = before.world.win.as_mut().unwrap();
        open(w, Some((0, 0)));
        let made = w.solid.ask.take().unwrap().make(&w.colors);
        drop(before);
        let (mut app, root2) = window("3d-after");
        let w = app.world.win.as_mut().unwrap();
        open(w, Some((0, 0)));
        arrived(w, made);
        assert!(w.solid.open.as_ref().is_some_and(|o| o.shape.is_none()), "the window before's");
        let own = w.solid.ask.take().unwrap().make(&w.colors);
        arrived(w, own);
        assert!(w.solid.open.as_ref().is_some_and(|o| o.shape.is_some()), "its own");
        drop(app);
        for r in [root, root2] {
            let _ = std::fs::remove_dir_all(&r);
        }
    }
}
