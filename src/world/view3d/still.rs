//! A place of the world in pictures apart from the view, for «Итоги мира» (`recap`): its square and the land round it are
//! made in the background (`Ask::make`), then the graphics card has them (`Stage`) and draws them from wherever asked, each
//! time as a picture of its own. One place is there at a time.

use super::{CAVE, DAY, END, END_FOG, NETHER, NETHER_FOG, far, far_parts, part, sky};
use super::super::draw::{self, Colors, Kept};
use super::super::room::Room;
use super::super::solid::{Cam, Extent, Mesh, Square};
use super::Shape;
use eframe::glow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The square's side in chunks, and the rings of far land round it.
const SIDE: i32 = 16;
const RINGS: usize = far::CHOICES[1];
/// Regions read for the farther rings at most: what the map knows already is not read.
const MOST: usize = 40;
/// A place this far under the land's top is in a cave: what is deep under the land is made too.
const DEEP: f32 = 12.0;

/// The maps' tiles known, by the dimension: of the map, and those read here. They go with the window.
pub type Land = Arc<Mutex<HashMap<String, HashMap<(i32, i32), Kept>>>>;

/// A place to make.
pub struct Ask {
    pub world: PathBuf,
    pub dim: draw::Dim,
    pub at: [f32; 3], // its height NaN: the land's top there
    pub cut: (Option<i32>, Option<i32>), // of the dimension's map
    pub land: Land,
    pub threads: usize,
    pub stop: Arc<AtomicBool>,
}

/// A place made, for the card.
pub struct Model {
    mesh: Mesh,
    far: (Vec<u8>, Vec<crate::os::FarPart>),
    set: Set,
}

/// What is known of a place once the card has it.
struct Set {
    dim: String,
    origin: [f32; 3],
    size: [u32; 3],
    room: Room,
}

impl Ask {
    /// None: told to stop, or there is no land.
    pub fn make(self, mobs: u64, colors: &Colors) -> Option<Model> {
        let roofed = self.dim.id == NETHER;
        let cut = (self.cut.0.filter(|_| roofed), self.cut.1);
        let [x, y, z] = self.at;
        let square = Square::around((x.floor() as i32 >> 4, z.floor() as i32 >> 4), SIDE);
        let span = [square.x0 * 16, square.z0 * 16, (square.x0 + square.n) * 16, (square.z0 + square.n) * 16];
        let tiles = self.tiles(cut, colors);
        if self.stop.load(Ordering::Relaxed) {
            return None;
        }
        let what = Extent { slice: cut.0, depth: cut.1, roofed, deep: !roofed && top(&tiles, x, z).is_some_and(|t| t - y > DEEP), light: true, soft: true, things: true, ..Extent::default() };
        let made = super::Ask { id: 0, dim: self.dim.dir.clone(), square, what, world: self.world.clone(), dim_id: self.dim.id.clone(), players: Vec::new(), mobs }.make(colors);
        let mut mesh = made.mesh;
        if mesh.chunks == 0 || self.stop.load(Ordering::Relaxed) {
            return None;
        }
        let origin = [span[0] as f32, mesh.low as f32, span[1] as f32];
        let far = far::build(&tiles, cut, span, RINGS, &Default::default());
        let parts = far_parts(&far, span, &Shape { origin, ..Shape::default() });
        let set = Set { dim: self.dim.id, origin, size: mesh.size, room: std::mem::take(&mut mesh.room) };
        Some(Model { mesh, far: (far.faces, parts), set })
    }

    /// The tiles of the land round the place: what is not known is read, the near finer, of the far no more than `MOST`.
    fn tiles(&self, cut: (Option<i32>, Option<i32>), colors: &Colors) -> HashMap<(i32, i32), Kept> {
        let mut tiles = self.land.lock().ok().and_then(|l| l.get(&self.dim.id).cloned()).unwrap_or_default();
        tiles.retain(|_, k| (k.slice, k.depth) == cut);
        let (x, z) = (self.at[0], self.at[2]);
        // How far a region's nearest point is.
        let far = |r: &(i32, i32)| [(x, r.0), (z, r.1)].map(|(v, k)| (k as f32 * 512.0 - v).max(v - (k + 1) as f32 * 512.0).max(0.0)).into_iter().fold(0.0, f32::max);
        let has = |k: &(i32, i32), level: usize| tiles.get(k).is_some_and(|t| t.levels[level..].iter().any(Option::is_some));
        let near = far::edge(1) as f32;
        let mut left: Vec<((i32, i32), usize)> = Vec::new();
        for r in self.dim.regions.iter().filter(|r| far(r) < far::edge(RINGS) as f32) {
            let level = if far(r) < near { far::RINGS[0].0 } else { 0 };
            if !has(r, level) {
                left.push((*r, level));
            }
        }
        left.sort_by(|a, b| far(&a.0).total_cmp(&far(&b.0)));
        let fine = left.iter().filter(|l| l.1 > 0).count();
        left.truncate(fine.max(MOST));
        for d in draw::draw_all(&self.dim.dir, &left, cut, colors, false, self.threads, &self.stop) {
            let kept = tiles.entry(d.key).or_insert_with(|| Kept { slice: cut.0, depth: cut.1, ..Kept::default() });
            for (n, t) in d.tiles.into_iter().enumerate() {
                kept.levels[n].get_or_insert(t);
            }
        }
        if let Ok(mut l) = self.land.lock() {
            l.insert(self.dim.id.clone(), tiles.clone());
        }
        tiles
    }
}

/// The land's top at a block, by the finest tile there is.
fn top(tiles: &HashMap<(i32, i32), Kept>, x: f32, z: f32) -> Option<f32> {
    let kept = tiles.get(&((x / 512.0).floor() as i32, (z / 512.0).floor() as i32))?;
    let tile = kept.levels.iter().rev().flatten().find(|t| !t.heights.is_empty())?;
    let cell = |v: f32| ((v.rem_euclid(512.0) * tile.side as f32 / 512.0) as usize).min(tile.side - 1);
    tile.heights.get(cell(z) * tile.side + cell(x)).filter(|h| **h != i16::MIN).map(|h| *h as f32)
}

impl Model {
    /// Its blocks, and the box's corner in the world.
    pub fn room(&self) -> (&Room, [f32; 3]) {
        (&self.set.room, self.set.origin)
    }
}

/// A place on the graphics card.
pub struct Stage {
    scene: crate::os::Scene3d,
    set: Set,
}

impl Stage {
    /// Puts a place there, in the place of the `old` one. None: the window's OpenGL cannot draw it.
    pub fn new(gl: &Arc<glow::Context>, model: Model, old: Option<Stage>) -> Option<Stage> {
        let Model { mut mesh, far, set } = model;
        let quads: Vec<[i16; 20]> = mesh.quads.iter().map(|q| q.0).collect();
        let mut scene = crate::os::Scene3d::new(gl, &mesh.faces, mesh.counts, &quads, (&mesh.pictures, mesh.layers), old.map(|o| o.scene))?;
        scene.set_cells(std::mem::take(&mut mesh.cells), mesh.size);
        if !mesh.things.faces.is_empty() {
            scene.set_things(&mesh.things.faces, &mesh.things.sheet, mesh.things.size);
        }
        scene.set_far(&far.0, far.1);
        Some(Stage { scene, set })
    }

    /// The place as `cam` sees it, in the beautiful look, at that hour (none: as it is always lit).
    pub fn picture(&mut self, size: [i32; 2], cam: Cam, hour: Option<f32>, screen: Option<glow::Framebuffer>) -> Option<Vec<u8>> {
        let view = self.set.view(cam, hour, size[0] as f32 / size[1].max(1) as f32);
        self.scene.picture(size, &view, None, screen)
    }
}

impl Set {
    fn view(&self, cam: Cam, hour: Option<f32>, aspect: f32) -> crate::os::View3d {
        let (origin, eye) = (self.origin, cam.eye());
        let at = |k: usize| (eye[k] - origin[k]).floor() as i32;
        // How far the eyes are under the land, as `scene` has it for a flight.
        let depth = self.room.top(at(0), at(2)).map_or(0.0, |t| t as f32 + origin[1] + 1.0) - eye[1];
        let buried = self.room.roof(at(0), at(2)).map_or(depth, |y| y as f32 + origin[1] - eye[1]) - 4.0;
        let open = self.dim != NETHER && self.dim != END;
        let (air, dark) = match self.dim.as_str() {
            NETHER => (NETHER_FOG, 0.0),
            END => (END_FOG, 0.0),
            _ => (DAY, (buried / 12.0).clamp(0.0, 1.0)),
        };
        let (air, mut day) = sky::at(hour.filter(|_| open), air.map(part), if self.dim == NETHER { 0.62 } else { 0.5 }, 0.0);
        // A cave and the night are brighter than one finds them: a picture shows the place, not the dark.
        day.least = if self.dim == NETHER { 1.5 } else if dark > 0.5 { 2.2 } else { day.least * 1.25 / day.light.clamp(0.4, 1.0) };
        let shade = |c: [f32; 3]| [0, 1, 2].map(|k| c[k] * (1.0 - dark) + part(CAVE)[k] * dark * (0.3 + 0.7 * day.light));
        day.bodies = day.bodies.map(|b| b * (1.0 - dark));
        day.glow[3] *= 1.0 - dark;
        let ways = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].map(|p| cam.ray(p, aspect, 1.0).1);
        let (light, shadows) = sky::shines(&day);
        let drift = [origin[0].rem_euclid(6144.0), origin[2].rem_euclid(6144.0)];
        let beauty = crate::os::Beauty { grey: 0.0, rain: 0.0, snow: 0.0, light, shadows: if open { shadows } else { 0.0 }, clouds: 192.0 - origin[1], under: (buried / 6.0 + 0.5).clamp(0.0, 1.0), sky: open, drift, dives: false, wet: 0.0 };
        let reach = (far::edge(RINGS) * 2) as f32 * 0.75;
        crate::os::View3d {
            matrix: cam.matrix(origin, self.size, aspect, reach, 0.25, 1.0),
            sky: crate::os::Sky { top: shade(air[0]), back: shade(air[1]), ways },
            fade: [cam.at[0] - origin[0], cam.at[2] - origin[2], reach * 2.0 / 3.0],
            wet: false,
            deep: depth > -1.0,
            top: None,
            eye: [0, 1, 2].map(|k| eye[k] - origin[k]),
            origin,
            hole: [0.0, 0.0, self.size[0] as f32, self.size[2] as f32],
            tiles: Vec::new(),
            day,
            time: 3.0,
            wind: 1.5,
            sight: cam.sight(),
            beauty: Some(beauty),
            areas: 0,
            strong: false,
            clip: None,
            ghosts: Vec::new(),
            bare: false,
        }
    }
}

/// A picture wanted of a place on the card, and which it is for whoever asked.
#[derive(Clone, Debug)]
pub struct Shot<K> {
    pub key: K,
    pub size: [i32; 2],
    pub cam: Cam,
    pub hour: Option<f32>,
}

/// What the card is to do for the pictures and what it did: filled by the window, worked off as the window is painted.
pub struct Desk<K, W> {
    load: Option<(W, Box<Model>)>,
    stage: Option<(W, Stage)>,
    todo: std::collections::VecDeque<Shot<K>>,
    done: Vec<(K, Vec<u8>)>,
    used: Option<Instant>, // when the card last worked
    pub failed: bool, // the window's OpenGL cannot draw them
}

impl<K, W> Default for Desk<K, W> {
    fn default() -> Desk<K, W> {
        Desk { load: None, stage: None, todo: Default::default(), done: Vec::new(), used: None, failed: false }
    }
}

impl<K, W: PartialEq> Desk<K, W> {
    /// Puts the place `which` there instead of the one before.
    pub fn put(&mut self, which: W, model: Box<Model>) {
        self.load = Some((which, model));
        self.todo.clear();
    }

    /// Whether the place `which` is there.
    pub fn has(&self, which: W) -> bool {
        self.load.as_ref().map(|l| &l.0).or(self.stage.as_ref().map(|s| &s.0)) == Some(&which)
    }

    pub fn ask(&mut self, shot: Shot<K>) {
        self.todo.push_back(shot);
    }

    pub fn done(&mut self) -> Vec<(K, Vec<u8>)> {
        std::mem::take(&mut self.done)
    }

    pub fn idle(&self) -> bool {
        self.load.is_none() && self.todo.is_empty()
    }

    /// Takes the place off the card, where it stands idle for so long: it is over a hundred megabytes. How long it may
    /// stay yet, if it is there.
    pub fn rest(&mut self, long: Duration) -> Option<Duration> {
        let left = self.used.filter(|_| self.stage.is_some() && self.idle())?.elapsed();
        if left < long {
            return Some(long - left);
        }
        self.stage = None;
        None
    }

    /// A little of the work, so that the window goes on being drawn: a place put on the card, or pictures for a few
    /// hundredths of a second.
    pub fn work(&mut self, gl: &Arc<glow::Context>, screen: Option<glow::Framebuffer>) {
        self.used = Some(Instant::now());
        if let Some((n, model)) = self.load.take() {
            let old = self.stage.take().map(|s| s.1);
            self.stage = Stage::new(gl, *model, old).map(|s| (n, s));
            self.failed = self.stage.is_none();
            return;
        }
        let start = Instant::now();
        while start.elapsed().as_millis() < 14
            && let Some(shot) = self.todo.pop_front()
        {
            match self.stage.as_mut().and_then(|s| s.1.picture(shot.size, shot.cam, shot.hour, screen)) {
                Some(px) => self.done.push((shot.key, px)),
                None => self.failed = true,
            }
        }
    }
}

/// From where the sun shines at a time (the game's ticks).
pub fn sun(ticks: f32) -> [f32; 3] {
    sky::sun(ticks)
}
