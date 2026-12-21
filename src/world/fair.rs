//! «Честная игра» (fair play, as Xaero's maps call it): the world's map as a survival player could know it themselves.
//! The land as far as they could see from where players were (farther, a fog that hides it), the structures they came
//! near; no cut under the land, nothing under it, no spawners. The Nether as map mods show it while one runs there: cut
//! at the height players were at, its slider kept (it has no land's top: a roof of bedrock). Not a lock: one
//! click shows everything. It is there so nothing is seen by chance. On by itself in survival, adventure and hardcore
//! worlds (`level.dat`); the choice is remembered for each world.

use crate::game::space::Far;
use crate::world::cut::{Area, HERE, Pos};
use crate::world::marks::NETHER;
use crate::world::nbt::{self, Tag};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};

/// Around the chunks with players' time (`Area::inhabited`), this many more chunks count as "came near": the game adds
/// that time unevenly around a player (a base measured: up to 6–7 chunks from it, with gaps).
pub const NEAR: u32 = 4;

/// The fog over land players could not see, at its thickest (of 255): it hides the land.
const THICK: u8 = 255;

/// Before the fog is first made: all of it thick, nothing near — nothing shown by chance while it is made.
pub static UNKNOWN: LazyLock<Near> = LazyLock::new(Near::default);

/// The height a dimension's map is cut at in fair play: none (the land's top); the Nether where players were
/// (`start`, as the map opens it), else under its roof.
pub fn slice(dim: &str, start: Option<i32>) -> Option<i32> {
    (dim == NETHER).then(|| start.unwrap_or(100))
}

/// In fair play's Nether the map looks down from its height no deeper than this, as map mods' cave mode does: the lava
/// sea far under the floor one walks on, and caves behind the rock, stay dark.
pub const NETHER_DEPTH: i32 = 32;

/// How far under the slice a dimension's map looks for floors: in fair play's Nether `NETHER_DEPTH`, else as deep as
/// it goes.
pub fn depth(dim: &str, on: bool) -> Option<i32> {
    (on && dim == NETHER).then_some(NETHER_DEPTH)
}

/// A world's fair play: on or off, and how far its player sees (chunks).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fair {
    pub on: bool,
    pub sight: u32,
    /// Played as survival, adventure or hardcore (`by_mode`): a hint the game does not give spoils something there
    /// (`world/hint.rs` asks first); in creative there is nothing to find.
    pub survival: bool,
}

/// Fair play for `world` of the game in `game`: as chosen for it before, else by its game mode; the player's sight from
/// the game's settings and the far-render mods (`has`: whether a mod is there, by its id).
pub fn start(game: &Path, world: &Path, has: &dyn Fn(&str) -> bool) -> Fair {
    let chosen = crate::game::prefs::setting(game, crate::game::prefs::WORLD_FAIR)[key(world)].as_bool();
    let survival = by_mode(world);
    Fair { on: chosen.unwrap_or(survival), sight: sight(&crate::game::space::far(game, has)), survival }
}

/// Remembers the choice for this world (a click's worth: a small file written once).
pub fn remember(game: &Path, world: &Path, on: bool) {
    let mut all = crate::game::prefs::setting(game, crate::game::prefs::WORLD_FAIR);
    if !all.is_object() {
        all = serde_json::json!({});
    }
    all[key(world)] = on.into();
    crate::game::prefs::save_setting(game, crate::game::prefs::WORLD_FAIR, all);
}

fn key(world: &Path) -> String {
    world.to_string_lossy().into_owned()
}

/// Survival (0), adventure (2) and hardcore start in fair play; creative (1) and spectator (3) do not. A world whose
/// `level.dat` does not say: as survival, the game's own start. Cheats on do not change it: fair play is not against
/// cheating.
pub fn by_mode(world: &Path) -> bool {
    let Some(bytes) = nbt::gunzip_file(&world.join("level.dat"), 64 << 20) else { return true };
    let Some(root) = nbt::read(&bytes) else { return true };
    let Some(d) = root.get("Data") else { return true };
    // Hardcore: under `difficulty_settings` since 26.x, on its own before.
    let hardcore = d.get("hardcore").or_else(|| d.get("difficulty_settings").and_then(|s| s.get("hardcore"))).and_then(Tag::int) == Some(1);
    hardcore || !matches!(d.get("GameType").and_then(Tag::int), Some(1 | 3))
}

/// How far the player sees, in chunks: the game's render distance, or a far-render mod's (Voxy, Distant Horizons),
/// whichever is farther; the game's own default (12) when nothing says.
pub fn sight(far: &Far) -> u32 {
    [far.view.or(Some(12)), far.voxy, far.dh].into_iter().flatten().max().unwrap_or(12).min(u16::MAX as u64 / 4) as u32
}

/// Where players were in a region: its chunks with players' time.
pub fn been(a: &Area) -> [u64; 16] {
    let mut bits = [0u64; 16];
    for i in (0..1024).filter(|&i| a.inhabited[i] > 0 && a.state[i] & HERE != 0) {
        bits[i / 64] |= 1 << (i % 64);
    }
    bits
}

/// Each chunk's fog and whether players came near it, for the regions of one dimension (`make`).
#[derive(Default)]
pub struct Near {
    regions: HashMap<(i32, i32), Region>,
}

struct Region {
    fog: Fog,
    near: Option<Box<[u64; 16]>>, // the chunks players came near (none: no such chunk)
}

/// A region's fog: most regions are all clear or all thick, so only the others keep one for each chunk.
pub enum Fog {
    Clear,
    Thick,
    Each(Box<[u8; 1024]>),
}

impl Fog {
    /// The fog over the region's chunk `i`, of 255.
    pub fn at(&self, i: usize) -> u8 {
        match self {
            Fog::Clear => 0,
            Fog::Thick => THICK,
            Fog::Each(f) => f[i],
        }
    }
}

impl Near {
    /// The fog over region `key`; none for a region it was not made for (read since): to be taken as thick.
    pub fn region_fog(&self, key: (i32, i32)) -> Option<&Fog> {
        self.regions.get(&key).map(|r| &r.fog)
    }

    /// The fog over chunk `i` of region `key` (0: clear; a region it was not made for: thick).
    pub fn fog(&self, key: (i32, i32), i: usize) -> u8 {
        self.region_fog(key).map_or(THICK, |f| f.at(i))
    }

    /// Whether chunk (`cx`, `cz`) is lost in the fog: farther than the player could see, by more than half the fade.
    pub fn fogged(&self, (cx, cz): Pos) -> bool {
        self.fog((cx >> 5, cz >> 5), (cx & 31) as usize + 32 * (cz & 31) as usize) >= THICK / 2
    }

    /// Whether players came near chunk (`cx`, `cz`).
    pub fn near(&self, (cx, cz): Pos) -> bool {
        let i = (cx & 31) as usize + 32 * (cz & 31) as usize;
        self.regions.get(&(cx >> 5, cz >> 5)).and_then(|r| r.near.as_ref()).is_some_and(|b| b[i / 64] >> (i % 64) & 1 == 1)
    }

    /// Whether players came near a structure of box `bb` (blocks: x0, z0, x1, z1, y0, y1): near any of its chunks.
    pub fn came_near(&self, bb: &[i32; 6]) -> bool {
        (bb[0] >> 4..=bb[2] >> 4).any(|cx| (bb[1] >> 4..=bb[3] >> 4).any(|cz| self.near((cx, cz))))
    }
}

#[cfg(test)]
impl Near {
    /// Region 0, 0 all in sight, and players came near these chunks of it.
    pub fn by(chunks: &[Pos]) -> Near {
        let mut near = Box::new([0u64; 16]);
        for (cx, cz) in chunks {
            let i = (cx + 32 * cz) as usize;
            near[i / 64] |= 1 << (i % 64);
        }
        Near { regions: HashMap::from([((0, 0), Region { fog: Fog::Clear, near: Some(near) })]) }
    }
}

/// What the background makes, and what it was made for: the regions read and the sight.
type Slot = Arc<Mutex<Option<Near>>>;
type Made = (usize, u32);

/// A dimension's fog and "came near", made again in the background as its regions are read (`Field::keep_up`).
#[derive(Default)]
pub struct Field {
    pub near: Option<Near>,
    pub made: u32,          // how many times it was made: what was counted with it is counted again
    made_for: Made, // the regions read and the sight it was made with
    job: Option<(Slot, Made)>,
    asked: f64,
}

impl Field {
    /// Takes what the background made; starts making it again when more regions are read or the sight changed, at
    /// most once a second (`wake` asks for a frame when it is made). True when it changed.
    pub fn keep_up(&mut self, areas: &HashMap<(i32, i32), Box<Area>>, sight: u32, now: f64, wake: impl Fn() + Send + 'static) -> bool {
        let mut changed = false;
        if let Some((slot, made_for)) = &self.job
            && let Some(near) = slot.lock().ok().and_then(|mut s| s.take())
        {
            (self.near, self.made_for, self.job) = (Some(near), *made_for, None);
            self.made += 1;
            changed = true;
        }
        let want = (areas.len(), sight);
        if self.job.is_none() && self.made_for != want && !areas.is_empty() && (self.near.is_none() || now - self.asked >= 1.0) {
            self.asked = now;
            let been: HashMap<(i32, i32), [u64; 16]> = areas.iter().map(|(k, a)| (*k, been(a))).collect();
            let present: Vec<(i32, i32)> = areas.keys().copied().collect();
            let slot = Arc::new(Mutex::new(None));
            let back = slot.clone();
            std::thread::spawn(move || {
                let near = make(&been, &present, sight);
                if let Ok(mut s) = back.lock() {
                    *s = Some(near);
                }
                wake();
            });
            self.job = Some((slot, want));
        }
        changed
    }

    /// How long till the fog is made again, when it is behind the regions read and waits for its second (`keep_up`): the
    /// window asks for a frame then, or the last regions to come would stay in the fog till the mouse moves.
    pub fn due(&self, areas: &HashMap<(i32, i32), Box<Area>>, sight: u32, now: f64) -> Option<f64> {
        (self.job.is_none() && self.near.is_some() && self.made_for != (areas.len(), sight)).then(|| (1.0 - (now - self.asked)).max(0.0))
    }
}

/// Fog: none as far as the player sees, then thicker over a quarter of that (at least 8 chunks), then thick.
fn fade(sight: u32) -> u32 {
    (sight / 4).max(8)
}

fn fog_at(d: u32, sight: u32) -> u8 {
    let f = fade(sight);
    if d <= sight {
        0
    } else if d >= sight + f {
        THICK
    } else {
        (THICK as u32 * (d - sight) / f) as u8
    }
}

/// Regions a side of the squares the distances are counted in.
const SQUARE: i32 = 32;

/// The fog and "came near" of the regions `present`, from where players were (`been`, by region), for a player who
/// sees `sight` chunks. Distances are counted chunk by chunk (a chamfer: 3 straight, 4 across, about the true distance)
/// in squares of 32 × 32 regions, each with a margin as wide as the thick fog begins, so a world in far-apart parts
/// costs only its parts.
pub fn make(been: &HashMap<(i32, i32), [u64; 16]>, present: &[(i32, i32)], sight: u32) -> Near {
    let reach = sight + fade(sight); // farther, all is thick: nothing to count
    let margin = (reach as i32 + 31) / 32;
    let mut squares: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    for &r in present {
        squares.entry((r.0.div_euclid(SQUARE), r.1.div_euclid(SQUARE))).or_default().push(r);
    }
    let mut out = Near::default();
    for ((sx, sz), regions) in squares {
        let (rx0, rz0) = (sx * SQUARE - margin, sz * SQUARE - margin);
        let side_r = SQUARE + 2 * margin;
        let side = (side_r * 32) as usize;
        let mut d = vec![u16::MAX; side * side];
        let mut any = false;
        for rx in rx0..rx0 + side_r {
            for rz in rz0..rz0 + side_r {
                let Some(bits) = been.get(&(rx, rz)) else { continue };
                for i in (0..1024).filter(|i| bits[i / 64] >> (i % 64) & 1 == 1) {
                    let (x, z) = ((rx - rx0) as usize * 32 + i % 32, (rz - rz0) as usize * 32 + i / 32);
                    d[z * side + x] = 0;
                    any = true;
                }
            }
        }
        if any {
            chamfer(&mut d, side);
        }
        for r in regions {
            let (ox, oz) = ((r.0 - rx0) as usize * 32, (r.1 - rz0) as usize * 32);
            let mut fog = Box::new([0u8; 1024]);
            let mut near = Box::new([0u64; 16]);
            for i in 0..1024 {
                let chunks = d[(oz + i / 32) * side + ox + i % 32] as u32 / 3;
                fog[i] = fog_at(chunks, sight);
                if chunks <= NEAR {
                    near[i / 64] |= 1 << (i % 64);
                }
            }
            let fog = if fog.iter().all(|&f| f == 0) {
                Fog::Clear
            } else if fog.iter().all(|&f| f == THICK) {
                Fog::Thick
            } else {
                Fog::Each(fog)
            };
            let near = near.iter().any(|&b| b != 0).then_some(near);
            out.regions.insert(r, Region { fog, near });
        }
    }
    out
}

/// Distances from the zeros of `d` (a square `side` across), in thirds of a chunk, two passes.
fn chamfer(d: &mut [u16], side: usize) {
    let step = |d: &[u16], at: usize, by: u16| d[at].saturating_add(by);
    for z in 0..side {
        for x in 0..side {
            let mut v = d[z * side + x];
            if x > 0 {
                v = v.min(step(d, z * side + x - 1, 3));
            }
            if z > 0 {
                v = v.min(step(d, (z - 1) * side + x, 3));
                if x > 0 {
                    v = v.min(step(d, (z - 1) * side + x - 1, 4));
                }
                if x + 1 < side {
                    v = v.min(step(d, (z - 1) * side + x + 1, 4));
                }
            }
            d[z * side + x] = v;
        }
    }
    for z in (0..side).rev() {
        for x in (0..side).rev() {
            let mut v = d[z * side + x];
            if x + 1 < side {
                v = v.min(step(d, z * side + x + 1, 3));
            }
            if z + 1 < side {
                v = v.min(step(d, (z + 1) * side + x, 3));
                if x + 1 < side {
                    v = v.min(step(d, (z + 1) * side + x + 1, 4));
                }
                if x > 0 {
                    v = v.min(step(d, (z + 1) * side + x - 1, 4));
                }
            }
            d[z * side + x] = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::{V, file, gzip};

    /// Regions read while the fog waits for its second: the window is told when to make it again, not left idle with the
    /// last regions in the fog; nothing to wait for while it is being made, or once it is made for all of them.
    #[test]
    fn the_fog_catches_up() {
        let mut f = Field::default();
        let one: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::default())].into();
        assert!(f.keep_up(&one, 8, 10.0, || {}) || f.job.is_some(), "made for the first region");
        assert_eq!(f.due(&one, 8, 10.2), None, "being made");
        for _ in 0..500 {
            if f.keep_up(&one, 8, 10.3, || {}) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(f.due(&one, 8, 10.3), None, "made for all read");
        let two: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::default()), ((1, 0), Box::default())].into();
        assert!(!f.keep_up(&two, 8, 10.4, || {}) && f.job.is_none(), "within its second: not yet");
        let wait = f.due(&two, 8, 10.4).expect("a frame is asked");
        assert!((wait - 0.6).abs() < 1e-9, "{wait}");
    }

    /// Survival, adventure and hardcore start in fair play; creative and spectator do not; a world without its
    /// `level.dat` as survival. Hardcore is read where 26.x keeps it and where older versions did.
    #[test]
    fn starts_by_the_game_mode() {
        let dir = crate::testkit::temp("fair-mode");
        let world = |name: &str, data: Vec<(&str, V)>| {
            let w = dir.join(name);
            std::fs::create_dir_all(&w).unwrap();
            std::fs::write(w.join("level.dat"), gzip(&file(V::C(vec![("Data", V::C(data))])))).unwrap();
            w
        };
        assert!(by_mode(&world("survival", vec![("GameType", V::I(0))])));
        assert!(by_mode(&world("adventure", vec![("GameType", V::I(2))])));
        assert!(!by_mode(&world("creative", vec![("GameType", V::I(1))])));
        assert!(!by_mode(&world("spectator", vec![("GameType", V::I(3))])));
        assert!(by_mode(&world("hardcore", vec![("GameType", V::I(1)), ("hardcore", V::B(1))])));
        assert!(by_mode(&world("hardcore-26", vec![("GameType", V::I(3)), ("difficulty_settings", V::C(vec![("hardcore", V::B(1))]))])));
        assert!(by_mode(&dir.join("nothing")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The farthest of the game's render distance and the far-render mods'; the game's default when nothing says.
    #[test]
    fn sees_as_far_as_its_settings() {
        assert_eq!(sight(&Far { view: Some(10), voxy: Some(218), ..Default::default() }), 218);
        assert_eq!(sight(&Far { view: Some(10), dh: Some(256), ..Default::default() }), 256);
        assert_eq!(sight(&Far { view: Some(16), ..Default::default() }), 16);
        assert_eq!(sight(&Far::default()), 12);
    }

    /// Players were in one chunk: chunks within `NEAR` of it are near, the land clear as far as the player sees, then
    /// a fog thickening over a quarter of that, then thick; a region far off all thick; a structure near or not.
    #[test]
    fn fog_and_near_around_where_players_were() {
        let mut bits = [0u64; 16];
        bits[0] = 1; // chunk (0, 0)
        let been = HashMap::from([((0, 0), bits)]);
        let n = make(&been, &[(0, 0), (1, 0), (40, 0)], 16);
        assert!(n.near((0, 0)) && n.near((4, 0)) && n.near((3, 2)));
        assert!(!n.near((5, 0)) && !n.near((4, 4)), "farther than NEAR");
        assert_eq!(n.fog((0, 0), 16), 0, "chunk (16, 0): as far as the player sees");
        assert!((1..THICK).contains(&n.fog((0, 0), 18)), "chunk (18, 0): in the fog's edge");
        assert_eq!(n.fog((0, 0), 24), THICK, "chunk (24, 0): past sight and its fade (8)");
        assert_eq!(n.fog((40, 0), 0), THICK, "a region far off");
        assert_eq!(n.fog((7, 7), 0), THICK, "a region it was not made for: nothing shown by chance");
        assert!(UNKNOWN.fogged((0, 0)) && !UNKNOWN.near((0, 0)));
        assert!(n.came_near(&[60, 60, 200, 200, 0, 80]) && !n.came_near(&[200, 0, 300, 50, 0, 80]));
        // A world in two far-apart parts: each counted on its own, both right.
        let far = HashMap::from([((0, 0), bits), ((1000, 0), bits)]);
        let n = make(&far, &[(0, 0), (1000, 0)], 16);
        assert!(n.near((0, 0)) && n.near((32_000, 0)) && n.fog((1000, 0), 0) == 0);
    }
}
