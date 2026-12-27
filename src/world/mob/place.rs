//! What lives and lies in a square, as faces for the graphics card: each mob's shape in its place, in its skin, turned as it
//! stands; a frame with its thing, a painting, a thing on the ground, a cart. All their pictures go on one sheet.

use super::being::Being;
use super::gecko;
use super::java::Java;
use super::shapes::{self, Cube, Part, Shape, Shapes};
use super::skins::{self, DYES, Skins};
use super::wear::{Layer, Wear};
use crate::world::stack::Stack;
use crate::world::textures::{Pictures, Shape as Look};
use crate::world::{entity, item_icon};
use std::collections::HashMap;
use std::sync::Arc;

/// What a face does: shines by itself, turns round and floats (a thing on the ground), always faces the eye.
pub const SHINES: u8 = 1;
pub const TURNS: u8 = 2;
pub const FACES: u8 = 4;

/// The sheet's width, and how tall it may get.
const WIDE: u32 = 1024;
const TALL: u32 = 3072;

/// What is in a square, made.
#[derive(Default)]
pub struct Things {
    pub faces: Vec<u8>,
    pub sheet: Vec<u8>, // RGBA
    pub size: [u32; 2],
    pub list: Vec<Thing>,
}

/// One of them: what it is, and the box it is in (the world's blocks), to point at.
pub struct Thing {
    pub being: Being,
    pub lo: [f32; 3],
    pub hi: [f32; 3],
}

/// The faces of a square take no more than this (bytes): a mod's shape may have any number of boxes.
const MOST: usize = 24 << 20;

type P = [f32; 3];

fn add(a: P, b: P) -> P {
    [0, 1, 2].map(|k| a[k] + b[k])
}

fn times(a: P, k: f32) -> P {
    a.map(|v| v * k)
}

/// Where a part is and how it is turned: its three ways and its place.
#[derive(Clone, Copy, Debug)]
pub struct M {
    x: P,
    y: P,
    z: P,
    t: P,
}

impl M {
    pub fn at(t: P) -> M {
        M { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], t }
    }

    fn way(&self, v: P) -> P {
        [0, 1, 2].map(|k| self.x[k] * v[0] + self.y[k] * v[1] + self.z[k] * v[2])
    }

    pub fn point(&self, v: P) -> P {
        add(self.way(v), self.t)
    }

    pub fn moved(&self, v: P) -> M {
        M { t: self.point(v), ..*self }
    }

    pub fn scaled(&self, s: P) -> M {
        M { x: times(self.x, s[0]), y: times(self.y, s[1]), z: times(self.z, s[2]), t: self.t }
    }

    /// Turned round its own axis `k` by `a` (radians).
    pub fn turned(&self, k: usize, a: f32) -> M {
        let (s, c) = a.sin_cos();
        let (p, q) = match k {
            0 => (self.y, self.z),
            1 => (self.z, self.x),
            _ => (self.x, self.y),
        };
        let (p2, q2) = (add(times(p, c), times(q, s)), add(times(q, c), times(p, -s)));
        match k {
            0 => M { y: p2, z: q2, ..*self },
            1 => M { z: p2, x: q2, ..*self },
            _ => M { x: p2, y: q2, ..*self },
        }
    }
}

/// How a mob's parts are drawn: which not, and how some are turned besides.
#[derive(Default)]
struct Stance<'a> {
    hidden: &'a [&'a str],
    turned: Vec<(String, P)>,
}

struct Skin {
    at: [u32; 2], // on the sheet
    size: [u32; 2],
}

struct Maker<'a> {
    p: &'a mut Pictures,
    shapes: &'a Shapes,
    skins: Skins,
    own: HashMap<String, Option<Arc<Shape>>>, // mods' mobs' shapes
    gecko: HashMap<String, Option<Arc<gecko::Geo>>>,
    wear: Wear,
    faces: Vec<u8>,
    sheet: Vec<u8>,
    put: HashMap<String, Option<(u32, u32, u32, u32)>>,
    shelf: [u32; 3], // the sheet's row being filled: how far along, its top, how tall
    light: u8,
    lo: P,
    hi: P,
}

/// Makes them. `light`: at a block of the world (the sky's, blocks'); `around`: the corner the faces are from.
pub fn make(beings: Vec<Being>, p: &mut Pictures, shapes: &Shapes, light: &dyn Fn([i32; 3]) -> u8, around: P) -> Things {
    let mut m = Maker { p, shapes, skins: Skins::default(), own: HashMap::new(), gecko: HashMap::new(), wear: Wear::default(), faces: Vec::new(), sheet: Vec::new(), put: HashMap::new(), shelf: [0; 3], light: 0xF0, lo: [0.0; 3], hi: [0.0; 3] };
    let mut list = Vec::new();
    for b in beings {
        // Lit as at its middle: its feet may be in a slab or a carpet.
        m.light = light([b.at[0].floor() as i32, (b.at[1] + 0.6).floor() as i32, b.at[2].floor() as i32]);
        (m.lo, m.hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        let at = [0, 1, 2].map(|k| (b.at[k] - around[k] as f64) as f32);
        let from = m.faces.len();
        m.being(&b, at, around);
        if m.faces.len() > from {
            list.push(Thing { lo: add(m.lo, around), hi: add(m.hi, around), being: b });
        }
    }
    let size = [WIDE, (m.sheet.len() / (WIDE as usize * 4)) as u32];
    Things { faces: m.faces, sheet: m.sheet, size, list }
}

impl Maker<'_> {
    /// A picture on the sheet (made once, by `key`).
    fn on_sheet(&mut self, key: &str, pixels: impl FnOnce(&mut Pictures) -> Option<(Vec<u8>, u32, u32)>) -> Option<Skin> {
        if let Some(k) = self.put.get(key) {
            return k.map(|(x, y, w, h)| Skin { at: [x, y], size: [w, h] });
        }
        let place = pixels(self.p).filter(|(px, w, h)| *w <= WIDE && *w > 0 && *h > 0 && px.len() == (w * h * 4) as usize).and_then(|(px, w, h)| {
            let [x, top, tall] = &mut self.shelf;
            if *x + w > WIDE {
                (*x, *top, *tall) = (0, *top + *tall, 0);
            }
            if *top + h > TALL {
                return None;
            }
            *tall = (*tall).max(h);
            let rows = ((*top + *tall) * WIDE * 4) as usize;
            if self.sheet.len() < rows {
                self.sheet.resize(rows, 0);
            }
            for (n, row) in px.chunks_exact((w * 4) as usize).enumerate() {
                let o = (((*top + n as u32) * WIDE + *x) * 4) as usize;
                self.sheet[o..o + row.len()].copy_from_slice(row);
            }
            let at = (*x, *top, w, h);
            *x += w;
            Some(at)
        });
        self.put.insert(key.to_string(), place);
        place.map(|(x, y, w, h)| Skin { at: [x, y], size: [w, h] })
    }

    fn texture(&mut self, id: &str) -> Option<Skin> {
        self.on_sheet(id, |p| {
            let img = p.any_image(id)?;
            Some((img.as_raw().clone(), img.width(), img.height()))
        })
    }

    /// A face (68 bytes; none past `MOST`): from corner `o` along `u` and `v`; on the sheet from `at` along `au` and `av` (pixels).
    #[allow(clippy::too_many_arguments)] // a face is all of these
    fn face(&mut self, o: P, u: P, v: P, at: [f32; 2], au: [f32; 2], av: [f32; 2], color: [u8; 4], does: u8, round: P) {
        if self.faces.len() >= MOST || ![o, u, v].iter().flatten().all(|n| n.is_finite()) {
            return;
        }
        for c in [o, add(o, u), add(o, v), add(add(o, u), v)] {
            for (k, v) in c.into_iter().enumerate() {
                self.lo[k] = self.lo[k].min(v);
                self.hi[k] = self.hi[k].max(v);
            }
        }
        for v in [o, u, v, round] {
            v.iter().for_each(|n| self.faces.extend_from_slice(&n.to_ne_bytes()));
        }
        for n in [at, au, av] {
            n.iter().for_each(|n| self.faces.extend_from_slice(&((n * 8.0).round() as i16).to_ne_bytes()));
        }
        self.faces.extend_from_slice(&color);
        self.faces.extend_from_slice(&[self.light >> 4, self.light & 15, does, 0]);
    }

    /// The faces of a part and of those on it.
    #[allow(clippy::too_many_arguments)] // a part is all of these
    fn part(&mut self, m: &M, part: &Part, skin: &Skin, of: [f32; 2], s: &Stance, color: [u8; 4], does: u8) {
        if s.hidden.contains(&part.name.as_str()) || self.faces.len() >= MOST {
            return;
        }
        let q = part.pose;
        let more = s.turned.iter().find(|t| t.0 == part.name).map(|t| t.1);
        let r = more.unwrap_or([q[3], q[4], q[5]]);
        let m = m.moved([q[0], q[1], q[2]]).turned(2, r[2]).turned(1, r[1]).turned(0, r[0]).scaled([q[6], q[7], q[8]]);
        for c in &part.cubes {
            self.cube(&m, c, skin, of, color, does);
        }
        for p in &part.parts {
            self.part(&m, p, skin, of, s, color, does);
        }
    }

    /// A box's six sides, on the skin as the game lays them.
    fn cube(&mut self, m: &M, c: &Cube, skin: &Skin, of: [f32; 2], color: [u8; 4], does: u8) {
        let lo = [0, 1, 2].map(|k| c.at[k] - c.grow[k]);
        let hi = [0, 1, 2].map(|k| c.at[k] + c.size[k] + c.grow[k]);
        let (mut x0, mut x1) = (lo[0], hi[0]);
        if c.mirror {
            std::mem::swap(&mut x0, &mut x1);
        }
        let ([_, y0, z0], [_, y1, z1]) = (lo, hi);
        let [dx, dy, dz] = c.size;
        let [u, v] = c.uv;
        // Each side: its corner with the picture's (left, top), where the picture goes right to and down to.
        let sides: [(P, P, P, [f32; 4]); 6] = [
            ([x0, y0, z1], [x1, y0, z1], [x0, y0, z0], [u + dz, v, u + dz + dx, v + dz]),
            ([x0, y1, z0], [x1, y1, z0], [x0, y1, z1], [u + dz + dx, v + dz, u + dz + dx + dx, v]),
            ([x0, y0, z0], [x1, y0, z0], [x0, y1, z0], [u + dz, v + dz, u + dz + dx, v + dz + dy]),
            ([x1, y0, z1], [x0, y0, z1], [x1, y1, z1], [u + dz + dx + dz, v + dz, u + dz + dx + dz + dx, v + dz + dy]),
            ([x0, y0, z1], [x0, y0, z0], [x0, y1, z1], [u, v + dz, u + dz, v + dz + dy]),
            ([x1, y0, z0], [x1, y0, z1], [x1, y1, z0], [u + dz + dx, v + dz, u + dz + dx + dz, v + dz + dy]),
        ];
        let k = [skin.size[0] as f32 / (of[0] * c.scale[0]), skin.size[1] as f32 / (of[1] * c.scale[1])];
        for (n, (o, right, down, r)) in sides.into_iter().enumerate() {
            if !c.sides[n] {
                continue;
            }
            let o2 = m.point(o);
            let way = |to: P| {
                let t = m.point(to);
                [0, 1, 2].map(|k| t[k] - o2[k])
            };
            let (du, dv) = (way(right), way(down));
            // A box with no thickness has sides with no size.
            let size = |p: P| p.iter().map(|v| v * v).sum::<f32>();
            if size(du) < 1e-9 || size(dv) < 1e-9 {
                continue;
            }
            let at = [skin.at[0] as f32 + r[0] * k[0], skin.at[1] as f32 + r[1] * k[1]];
            self.face(o2, du, dv, at, [(r[2] - r[0]) * k[0], 0.0], [0.0, (r[3] - r[1]) * k[1]], color, does, o2);
        }
    }

    /// A flat picture: its middle at `m`, `w` by `h` blocks, facing the way of its z.
    fn card(&mut self, m: &M, skin: &Skin, w: f32, h: f32, color: [u8; 4], does: u8) {
        let o = m.point([-w / 2.0, h / 2.0, 0.0]);
        let (u, v) = (m.way([w, 0.0, 0.0]), m.way([0.0, -h, 0.0]));
        let [sw, sh] = skin.size.map(|v| v as f32);
        self.face(o, u, v, skin.at.map(|v| v as f32), [sw, 0.0], [0.0, sh], color, does, m.t);
    }

    /// A block, its corner at the place of `m`, one unit a block.
    fn block(&mut self, m: &M, name: &str, state: &str, does: u8, round: P) -> bool {
        let b = self.p.block(name, state);
        let tint = match b.tint {
            Some(crate::world::draw::Tint::Fixed(c)) => c,
            Some(crate::world::draw::Tint::Grass) => crate::world::draw::GRASS,
            Some(crate::world::draw::Tint::Foliage) => crate::world::draw::FOLIAGE,
            _ => [255; 3],
        };
        let tile = |me: &mut Self, layer: u16| me.on_sheet(&format!("tile {layer}"), |p| Some((p.tile(layer).to_vec(), 16, 16)));
        let shade = |c: [u8; 3]| [c[0], c[1], c[2], 255];
        match b.shape {
            Look::Cube { sides, tinted, bounds, .. } => {
                let (y0, y1) = (bounds[0] as f32 / 16.0, bounds[1] as f32 / 16.0);
                let all: [(P, P, P); 6] = [
                    ([0.0, y1, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
                    ([0.0, y0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
                    ([1.0, y1, 1.0], [0.0, 0.0, -1.0], [0.0, y0 - y1, 0.0]),
                    ([0.0, y1, 0.0], [0.0, 0.0, 1.0], [0.0, y0 - y1, 0.0]),
                    ([0.0, y1, 1.0], [1.0, 0.0, 0.0], [0.0, y0 - y1, 0.0]),
                    ([1.0, y1, 0.0], [-1.0, 0.0, 0.0], [0.0, y0 - y1, 0.0]),
                ];
                for (n, (o, u, v)) in all.into_iter().enumerate() {
                    let Some(s) = sides[n].and_then(|l| tile(self, l)) else { continue };
                    let tall = if n < 2 { 16.0 } else { (y1 - y0) * 16.0 };
                    let at = [s.at[0] as f32, s.at[1] as f32 + if n < 2 { 0.0 } else { 16.0 - y1 * 16.0 }];
                    self.face(m.point(o), m.way(u), m.way(v), at, [16.0, 0.0], [0.0, tall], shade(if tinted[n] { tint } else { [255; 3] }), does, round);
                }
                true
            }
            Look::Model(faces) => {
                for f in &faces {
                    let Some(s) = tile(self, f.layer) else { continue };
                    let c = [0, 1, 2, 3].map(|i| m.point(times(f.quad.at(i), 1.0 / 16.0)));
                    let t = [0, 1, 2, 3].map(|i| f.quad.uv(i));
                    let sub = |a: P, b: P| [0, 1, 2].map(|k| a[k] - b[k]);
                    let at = [s.at[0] as f32 + t[0][0], s.at[1] as f32 + t[0][1]];
                    self.face(c[0], sub(c[3], c[0]), sub(c[1], c[0]), at, [t[3][0] - t[0][0], t[3][1] - t[0][1]], [t[1][0] - t[0][0], t[1][1] - t[0][1]], shade(if f.tinted { tint } else { [255; 3] }), does, round);
                }
                !faces.is_empty()
            }
            Look::Plant(l) => {
                let Some(s) = tile(self, l) else { return false };
                for (o, u) in [([0.0, 1.0, 0.0], [1.0, 0.0, 1.0]), ([0.0, 1.0, 1.0], [1.0, 0.0, -1.0])] {
                    self.face(m.point(o), m.way(u), m.way([0.0, -1.0, 0.0]), s.at.map(|v| v as f32), [16.0, 0.0], [0.0, 16.0], shade(tint), does, round);
                }
                true
            }
            _ => false,
        }
    }

    /// A thing's picture, as in a slot.
    fn icon(&mut self, s: &Stack) -> Option<Skin> {
        let key = format!("icon {} {:?} {:?} {:?}", s.id, s.model, s.dye, s.potion);
        self.on_sheet(&key, |p| Some((item_icon::icon(p, s)?, item_icon::SIDE as u32, item_icon::SIDE as u32)))
    }

    fn being(&mut self, b: &Being, at: P, around: P) {
        let Some((ns, path)) = b.id.split_once(':') else { return };
        let path = path.to_string();
        let white = [255; 4];
        let m = M::at(at);
        if ns == "minecraft" {
            match path.as_str() {
                "item" => return self.lying(b, at),
                "item_frame" | "glow_item_frame" => return self.frame(b, around, path.starts_with("glow")),
                "painting" => return self.painting(b, around),
                "experience_orb" => {
                    if let Some(s) = self.texture("minecraft:entity/experience/experience_orb").or_else(|| self.texture("minecraft:entity/experience_orb")) {
                        let one = Skin { at: s.at, size: [s.size[0] / 4, s.size[1] / 4] };
                        self.card(&m.moved([0.0, 0.2, 0.0]), &one, 0.3, 0.3, [170, 255, 60, 255], FACES | SHINES);
                    }
                    return;
                }
                "falling_block" | "tnt" | "block_display" => {
                    let (n, s) = b.state.clone().unwrap_or(("minecraft:tnt".into(), String::new()));
                    if path == "tnt" || b.state.is_some() {
                        self.block(&m.moved([-0.5, 0.0, -0.5]), &n, &s, 0, at);
                    }
                    return;
                }
                "marker" | "interaction" | "area_effect_cloud" | "text_display" | "item_display" | "lightning_bolt" | "fishing_bobber" | "leash_knot" => return,
                "player" => return self.player(b, &m),
                _ => {}
            }
        }
        if path == "armor_stand" && b.is.marker && b.worn.is_empty() {
            return;
        }
        // A mob in its skin; a mod's, by its own shape.
        let shape = self.shape(b, ns, &path);
        let skin = self.skins.of(self.p, b).and_then(|id| self.texture(&id));
        if let (Some(shape), Some(skin)) = (&shape, &skin) {
            return self.mob(b, &path, &m, shape, skin);
        }
        if let (Some(g), Some(skin)) = (self.geo(ns, &path), &skin) {
            let m = m.turned(1, (180.0 - b.yaw).to_radians());
            return self.geo_faces(&m, &g, skin, None, 0);
        }
        // A mod's kind of the game's own mob: in its shape ("skeleton_creeper").
        if let (None, Some(skin)) = (&shape, &skin) {
            let own = path.match_indices('_').find_map(|(n, _)| self.shapes.get(&format!("{}#main", &path[n + 1..])));
            if let Some(s) = own.filter(|s| s.skin[0] * skin.size[1] as f32 == s.skin[1] * skin.size[0] as f32).cloned() {
                return self.mob(b, &path, &m, &Arc::new(s), skin);
            }
        }
        // Nothing known of how it looks: its egg's picture says what it is.
        let egg = Stack { id: format!("{}_spawn_egg", b.id), n: 1, ..Default::default() };
        if let Some(s) = self.icon(&egg) {
            self.card(&m.moved([0.0, 0.6, 0.0]), &s, 0.8, 0.8, white, FACES);
        }
    }

    /// A player, in the skin the game gives those whose own it does not know.
    fn player(&mut self, b: &Being, m: &M) {
        let skins = skins::of_player(b.player.as_deref().unwrap_or_default());
        let Some((skin, slim)) = skins.into_iter().find_map(|(id, slim)| Some((self.texture(&id)?, slim))) else { return };
        let shape = self.shapes.get(if slim { "player_slim#main" } else { "player#main" }).cloned();
        if let Some(shape) = shape {
            self.mob(b, "player", m, &Arc::new(shape), &skin);
        }
    }

    fn shape(&mut self, b: &Being, ns: &str, path: &str) -> Option<Arc<Shape>> {
        let names = skins::shapes(b, path);
        let key = format!("{ns} {}", names.join(" "));
        if let Some(s) = self.own.get(&key) {
            return s.clone();
        }
        let found = if ns == "minecraft" { names.iter().find_map(|n| self.shapes.get(n)).cloned().map(Arc::new) } else { self.mods_shape(ns, path, b.baby).map(Arc::new) };
        self.own.insert(key, found.clone());
        found
    }

    /// A mod's mob's shape: made by the class named as the mob, as mods have it ("BirdModel" for a bird).
    fn mods_shape(&mut self, ns: &str, path: &str, baby: bool) -> Option<Shape> {
        const LAYER: &str = "()Lnet/minecraft/client/model/geom/builders/LayerDefinition;";
        let camel: String = path.split('_').flat_map(|w| {
            let mut l = w.chars();
            l.next().into_iter().flat_map(char::to_uppercase).chain(l).collect::<Vec<char>>()
        }).collect();
        let mut wanted = Vec::new();
        if baby {
            wanted.extend([format!("{camel}BabyModel"), format!("Baby{camel}Model")]);
        }
        wanted.extend([format!("{camel}Model"), format!("{camel}EntityModel"), format!("Adult{camel}Model"), format!("Model{camel}"), format!("{camel}RenderModel")]);
        let files = self.p.files(ns, "");
        let class = wanted.iter().find_map(|w| files.iter().find(|f| f.strip_suffix(".class").is_some_and(|f| f.rsplit('/').next() == Some(w.as_str()))))?;
        let class = class.trim_end_matches(".class").to_string();
        let p = &mut *self.p;
        let mut java = Java::new(|name: &str| p.read(ns, &format!("{name}.class")));
        let makers = java.makers(&class, LAYER);
        makers.iter().find_map(|m| shapes::shape(&java.run(&class, m, LAYER), &mut { shapes::ONE }))
    }

    fn geo(&mut self, ns: &str, path: &str) -> Option<Arc<gecko::Geo>> {
        let key = format!("{ns}:{path}");
        if let Some(g) = self.gecko.get(&key) {
            return g.clone();
        }
        let files = self.p.files(ns, &format!("assets/{ns}/"));
        let end = format!("/{path}.geo.json");
        let found = files.iter().find(|f| f.ends_with(&end) && (f.contains("/geo/") || f.contains("/geckolib/"))).cloned().and_then(|f| self.p.read(ns, &f)).and_then(|b| gecko::Geo::parse(&b)).map(Arc::new);
        self.gecko.insert(key, found.clone());
        found
    }

    /// The faces of such a shape, or of its bone `of` alone.
    fn geo_faces(&mut self, m: &M, g: &gecko::Geo, skin: &Skin, of: Option<&str>, does: u8) {
        let k = [skin.size[0] as f32 / g.skin[0], skin.size[1] as f32 / g.skin[1]];
        for f in g.faces(m, of) {
            let at = [skin.at[0] as f32 + f.at[0] * k[0], skin.at[1] as f32 + f.at[1] * k[1]];
            self.face(f.o, f.u, f.v, at, [f.size[0] * k[0], 0.0], [0.0, f.size[1] * k[1]], [255; 4], does, f.o);
        }
    }

    /// A mob that stands (or lies, hangs, swims) there, with what it wears.
    fn mob(&mut self, b: &Being, path: &str, at: &M, shape: &Arc<Shape>, skin: &Skin) {
        let turn = (180.0 - b.yaw).to_radians();
        // The game's shapes hang head down, a block and a half under where they stand.
        let stands = |k: f32| at.turned(1, turn).scaled([-k, -k, k]).moved([0.0, -1.501, 0.0]).scaled([1.0 / 16.0; 3]);
        let m = match path {
            p if p.ends_with("minecart") => at.moved([0.0, 0.375, 0.0]).turned(1, turn).scaled([-1.0 / 16.0, -1.0 / 16.0, 1.0 / 16.0]),
            p if p.ends_with("boat") || p.ends_with("raft") => at.moved([0.0, 0.375, 0.0]).turned(1, turn).scaled([-1.0 / 16.0, -1.0 / 16.0, 1.0 / 16.0]).turned(1, std::f32::consts::FRAC_PI_2),
            // A cushion lies along the blocks.
            "cushion" => at.turned(1, (180.0 - (b.yaw / 90.0).round() * 90.0).to_radians()).scaled([-1.0, -1.0, 1.0]).moved([0.0, -0.25, 0.0]).scaled([1.0 / 16.0; 3]),
            "end_crystal" => at.scaled([2.0 / 16.0; 3]).moved([0.0, -8.0, 0.0]),
            "arrow" | "spectral_arrow" | "trident" => at.turned(1, (b.yaw - 90.0).to_radians()).turned(2, b.pitch.to_radians()).scaled([1.0 / 16.0; 3]),
            "slime" | "magma_cube" => stands((b.size + 1).clamp(1, 16) as f32),
            "player" => stands(0.9375),
            "phantom" => stands(1.0 + 0.15 * b.size.clamp(0, 64) as f32),
            _ => stands(1.0),
        };
        let hidden: &[&str] = match path {
            "pillager" => &["arms"],
            "vindicator" | "evoker" => &["right_arm", "left_arm", "hat"],
            "illusioner" => &["right_arm", "left_arm"],
            "armor_stand" if !b.is.arms && b.is.plateless => &["right_arm", "left_arm", "base_plate"],
            "armor_stand" if !b.is.arms => &["right_arm", "left_arm"],
            "armor_stand" if b.is.plateless => &["base_plate"],
            "donkey" | "mule" | "llama" | "trader_llama" if !b.is.chested => &["left_chest", "right_chest"],
            "turtle" => &["egg_belly"],
            "armadillo" => &["cube"],
            "frog" => &["croaking_body"],
            "end_crystal" => &["base"],
            "player" => &["cloak", "ear"], // in the shapes before 1.21.2
            _ => &[],
        };
        let mut s = Stance { hidden, turned: Vec::new() };
        match path {
            "zombie" | "husk" | "drowned" | "zombie_villager" | "giant" => {
                for arm in ["right_arm", "left_arm"] {
                    s.turned.push((arm.to_string(), [-1.4, 0.0, 0.0]));
                }
            }
            "armor_stand" => s.turned = stance(b),
            _ => {
                if b.pitch.abs() > 1.0 {
                    s.turned.push(("head".to_string(), [b.pitch.to_radians(), 0.0, 0.0]));
                }
            }
        }
        if path == "player" {
            for (arm, slot, side) in [("right_arm", "mainhand", 1.0), ("left_arm", "offhand", -1.0)] {
                let holds = b.worn.iter().any(|w| w.0 == slot);
                s.turned.push((arm.to_string(), [if holds { -std::f32::consts::PI / 10.0 } else { 0.0 }, 0.0, 0.05 * side]));
            }
            // The skin's outer layer, where it does not hang on what it covers.
            for (over, on) in [("hat", "head"), ("right_sleeve", "right_arm"), ("left_sleeve", "left_arm")] {
                if let Some(t) = s.turned.iter().find(|t| t.0 == on).map(|t| t.1).filter(|_| shape.root.parts.iter().any(|p| p.name == over)) {
                    s.turned.push((over.to_string(), t));
                }
            }
        }
        // A head is turned only where it was not (a horse's is of other parts).
        s.turned.retain(|t| path == "armor_stand" || t.0 != "head" || shape.root.parts.iter().any(|p| p.name == "head" && p.pose[3..6] == [0.0; 3]));
        let white = [255u8; 4];
        let invisible = b.is.invisible;
        if !invisible {
            let tint = match path {
                "tropical_fish" => dyed(Some((b.number.unwrap_or(0) >> 16 & 255) as u8)),
                _ => white,
            };
            self.part(&m, &shape.root, skin, shape.skin, &s, tint, if path == "magma_cube" || path == "blaze" { SHINES } else { 0 });
            self.over(b, path, &m, shape, &s);
        }
        self.gear(b, path, &m, &s);
        self.worn(b, path, &m, &s, shape);
        if path.ends_with("minecart") {
            let what = match path {
                "chest_minecart" => Some(("minecraft:chest".to_string(), "facing=north".to_string())),
                "hopper_minecart" => Some(("minecraft:hopper".into(), String::new())),
                "furnace_minecart" => Some(("minecraft:furnace".into(), "facing=north".into())),
                "tnt_minecart" => Some(("minecraft:tnt".into(), String::new())),
                "spawner_minecart" => Some(("minecraft:spawner".into(), String::new())),
                "command_block_minecart" => Some(("minecraft:command_block".into(), "facing=north".into())),
                _ => None,
            };
            if let Some((n, st)) = what.or(b.state.clone()) {
                let inside = at.moved([0.0, 0.375, 0.0]).turned(1, turn).scaled([0.75; 3]).moved([-0.5, -0.375, -0.5]);
                self.block(&inside, &n, &st, 0, at.t);
            }
        }
    }

    /// What lies over its skin: wool, a trade's clothes, markings, eyes that shine.
    fn over(&mut self, b: &Being, path: &str, m: &M, shape: &Arc<Shape>, s: &Stance) {
        let baby = if b.baby { "_baby" } else { "" };
        let layer = |me: &mut Self, names: &[String], dir: &str, of: &[String], color: [u8; 4], does: u8| {
            let Some(skin) = me.skins.find(me.p, "minecraft", names, dir).and_then(|id| me.texture(&id)) else { return };
            let own = of.iter().find_map(|n| me.shapes.get(n)).cloned();
            let shape = own.as_ref().unwrap_or(shape);
            me.part(m, &shape.root, &skin, shape.skin, s, color, does);
        };
        let t = |n: &str| n.to_string();
        match path {
            "sheep" if !b.is.sheared => layer(self, &[format!("sheep_wool{baby}"), t("sheep_wool"), t("sheep_fur")], "sheep", &[format!("sheep{baby}#wool"), t("sheep#wool"), t("sheep#fur"), t("sheep_wool#main")], dyed(Some(b.color.unwrap_or(0))), 0),
            "villager" | "zombie_villager" => {
                let Some((land, work, _)) = &b.trade else { return };
                layer(self, std::slice::from_ref(land), "type", &[], [255; 4], 0);
                if !b.baby && !matches!(work.as_str(), "none" | "") {
                    layer(self, std::slice::from_ref(work), "profession", &[], [255; 4], 0);
                }
            }
            "horse" => {
                let marks = ["", "white", "whitefield", "whitedots", "blackdots"][(b.number.unwrap_or(0) >> 8 & 255).clamp(0, 4) as usize];
                if !marks.is_empty() {
                    layer(self, &[format!("horse_markings_{marks}{baby}"), format!("horse_markings_{marks}")], "horse", &[], [255; 4], 0);
                }
            }
            "drowned" => layer(self, &[format!("drowned_outer_layer{baby}"), t("drowned_outer_layer")], "zombie", &[format!("drowned{baby}#outer"), t("drowned#outer")], [255; 4], 0),
            "stray" | "bogged" => layer(self, &[format!("{path}_overlay")], "skeleton", &[format!("{path}#outer")], [255; 4], 0),
            "wolf" | "cat" if b.is.tame => layer(self, &[format!("{path}_collar{baby}"), format!("{path}_collar")], path, &[format!("{path}{baby}#collar")], dyed(Some(b.color.unwrap_or(14))), 0),
            "tropical_fish" => {
                let n = b.number.unwrap_or(0);
                let (kind, size) = if n & 255 == 0 { ("a", "small") } else { ("b", "large") };
                let pattern = (n >> 8 & 255).clamp(0, 5) + 1;
                layer(self, &[format!("tropical_{kind}_pattern_{pattern}")], "fish", &[format!("tropical_fish_{size}#pattern")], dyed(Some((n >> 24 & 255) as u8)), 0);
            }
            "spider" | "cave_spider" => layer(self, &[t("spider_eyes")], "spider", &[], [255; 4], SHINES),
            "enderman" | "phantom" | "creaking" => layer(self, &[format!("{path}_eyes")], path, &[], [255; 4], SHINES),
            "copper_golem" => layer(self, &[t("copper_golem_eyes")], path, &[], [255; 4], SHINES),
            "slime" => layer(self, &[t("slime")], "slime", &[t("slime#outer")], [255, 255, 255, 160], 0),
            "ender_dragon" => layer(self, &[t("dragon_eyes")], "enderdragon", &[], [255; 4], SHINES),
            _ => {}
        }
    }

    /// What an animal wears: a saddle, armour, a llama's rug, a harness.
    fn gear(&mut self, b: &Being, path: &str, m: &M, s: &Stance) {
        let baby = if b.baby { "_baby" } else { "" };
        let mob = if path == "zombie_nautilus" { "nautilus" } else { path };
        // The traders' own rug: no thing is it.
        let rug = (path == "trader_llama" && !b.worn.iter().any(|w| w.0 == "body")).then(|| ("body".to_string(), Stack { id: format!("minecraft:trader_llama{baby}"), ..Default::default() }));
        for (slot, what) in b.worn.iter().chain(&rug) {
            let (kind, of) = match (slot.as_str(), mob) {
                ("saddle", _) => (format!("{mob}_saddle"), vec![format!("{mob}{baby}#saddle"), format!("{mob}#saddle"), format!("{mob}_saddle#main")]),
                ("body", "horse") => ("horse_body".into(), vec!["horse_armor#main".into(), "horse#armor".into()]),
                ("body", "zombie_horse" | "skeleton_horse") => ("horse_body".into(), vec!["undead_horse_armor#main".into(), "horse_armor#main".into(), "horse#armor".into()]),
                ("body", "llama" | "trader_llama") => ("llama_body".into(), vec![format!("llama{baby}#decor"), "llama#decor".into()]),
                ("body", "wolf" | "nautilus") => (format!("{mob}_body"), vec![format!("{mob}_armor#main"), format!("{mob}#armor")]),
                ("body", "happy_ghast") => ("happy_ghast_body".into(), vec![format!("happy_ghast{baby}_harness#main")]),
                _ => continue,
            };
            let Some(mut shape) = of.iter().find_map(|n| self.shapes.get(n)).cloned() else { continue };
            // The goggles are up till someone rides.
            for g in shape.root.parts.iter_mut().filter(|p| p.name == "goggles") {
                (g.pose[1], g.pose[3]) = (9.0, -std::f32::consts::FRAC_PI_4);
            }
            for l in self.wear.layers(self.p, what, &kind, slot).iter() {
                if let Some(color) = l.color(what)
                    && let Some(skin) = self.texture(&l.id)
                {
                    self.part(m, &shape.root, &skin, shape.skin, s, color, 0);
                }
            }
        }
    }

    /// Armour on what is shaped as a person, and what it holds.
    fn worn(&mut self, b: &Being, path: &str, m: &M, s: &Stance, shape: &Shape) {
        let person = matches!(path, "player" | "armor_stand" | "zombie" | "husk" | "drowned" | "skeleton" | "stray" | "wither_skeleton" | "bogged" | "parched" | "piglin" | "piglin_brute" | "zombified_piglin" | "zombie_villager" | "giant");
        if !person {
            return;
        }
        let base = match path {
            "armor_stand" if b.is.small => "armor_stand_small",
            p => p,
        };
        for (slot, what) in &b.worn {
            let (name, bones): (&str, &[(&str, &str)]) = match slot.as_str() {
                "head" => ("helmet", &[("armorHead", "head")]),
                "chest" => ("chestplate", &[("armorBody", "body"), ("armorRightArm", "right_arm"), ("armorLeftArm", "left_arm")]),
                "legs" => ("leggings", &[("armorRightLeg", "right_leg"), ("armorLeftLeg", "left_leg")]),
                "feet" => ("boots", &[("armorRightBoot", "right_leg"), ("armorLeftBoot", "left_leg")]),
                _ => continue,
            };
            // A small stand wears what the grown do.
            let kind = match name {
                _ if b.baby && path != "armor_stand" && self.wear.babies(self.p) => "humanoid_baby",
                "leggings" => "humanoid_leggings",
                _ => "humanoid",
            };
            let layers = self.wear.layers(self.p, what, kind, slot);
            if !layers.is_empty() {
                self.armour(b, what, &layers, [base, name, kind], m, s);
            } else if !self.own_armour(b, what, bones, m, s, shape) && slot == "head" {
                // A head, a pumpkin: on the head as a block.
                let turn = s.turned.iter().find(|t| t.0 == "head").map_or([0.0; 3], |t| t.1);
                let head = m.turned(2, turn[2]).turned(1, turn[1]).turned(0, turn[0]).scaled([16.0 * 0.625, -16.0 * 0.625, 16.0 * 0.625]).moved([-0.5, 0.0, -0.5]);
                self.block(&head, &what.id, if what.id.ends_with("head") || what.id.ends_with("skull") { "rotation=8" } else { "facing=north" }, 0, m.t);
            }
            if slot == "chest" {
                self.wings(b, what, m);
            }
        }
        // What is in its hands: its picture, held along the arm.
        for (slot, what) in b.worn.iter().filter(|w| w.0.ends_with("hand")) {
            let right = slot == "mainhand";
            let Some(skin) = self.icon(what) else { continue };
            let turn = s.turned.iter().find(|t| t.0 == if right { "right_arm" } else { "left_arm" }).map_or([0.0; 3], |t| t.1);
            let side = if right { -1.0 } else { 1.0 };
            let arm = m.moved([5.0 * side, 2.0, 0.0]).turned(2, turn[2]).turned(1, turn[1]).turned(0, turn[0]);
            let hand = arm.moved([side, 9.5, -3.0]).turned(1, std::f32::consts::FRAC_PI_2).scaled([16.0, -16.0, 16.0]);
            self.card(&hand, &skin, 0.75, 0.75, [255; 4], 0);
        }
    }

    /// A piece of armour in the game's own shape. `of`: on whom, which piece, which kind of pictures.
    fn armour(&mut self, b: &Being, what: &Stack, layers: &[Layer], of: [&str; 3], m: &M, s: &Stance) {
        let [base, name, kind] = of;
        let baby = if b.baby { "_baby" } else { "" };
        let whole = if name == "leggings" { "inner_armor" } else { "outer_armor" };
        let names = [format!("{base}{baby}#{name}"), format!("{base}#{name}"), format!("player#{name}"), format!("{base}#{whole}"), format!("player#{whole}")];
        let Some((n, shape)) = names.iter().find_map(|n| self.shapes.get(n).map(|s| (n, s.clone()))) else { return };
        // The older games have all of it as one shape: what the piece does not cover is left out.
        let mut hidden: Vec<&str> = Vec::new();
        if n.ends_with(whole) {
            hidden.extend(match name {
                "helmet" => &["body", "right_arm", "left_arm", "right_leg", "left_leg"][..],
                "chestplate" => &["head", "hat", "right_leg", "left_leg"],
                "leggings" => &["head", "hat", "right_arm", "left_arm"],
                _ => &["head", "hat", "body", "right_arm", "left_arm"],
            });
        }
        let stance = Stance { hidden: &hidden, turned: s.turned.clone() };
        for l in layers {
            if let Some(color) = l.color(what)
                && let Some(skin) = self.texture(&l.id)
            {
                self.part(m, &shape.root, &skin, shape.skin, &stance, color, 0);
            }
        }
        let set = layers[0].id.rsplit('/').next().unwrap_or_default().split("_layer_").next().unwrap_or_default();
        // Babies' has none in the game.
        if let Some(over) = what.trim.as_ref().filter(|_| kind != "humanoid_baby").and_then(|t| self.trim(t, set, kind)) {
            self.part(m, &shape.root, &over, shape.skin, &stance, [255; 4], 0);
        }
    }

    /// A piece of a mod's armour with a shape of its own: its bones (`bones`: each with the body's part it goes with) put on
    /// that body, as the parts are turned. Not on babies: it is made for the grown.
    fn own_armour(&mut self, b: &Being, what: &Stack, bones: &[(&str, &str)], m: &M, s: &Stance, shape: &Shape) -> bool {
        let Some(own) = self.wear.own(self.p, &what.id).filter(|_| !b.baby) else { return false };
        let Some(g) = self.geo(what.id.split(':').next().unwrap_or_default(), &own.shape) else { return false };
        let Some(skin) = self.texture(&own.picture).filter(|s| s.size[0] as f32 * g.skin[1] == s.size[1] as f32 * g.skin[0]) else { return false };
        let mut over = vec![(skin, 0)];
        over.extend(self.texture(&format!("{}_glowmask", own.picture)).map(|s| (s, SHINES)));
        if let Some([material, _]) = &what.trim {
            // One picture for all patterns: of the set, or of all that have its shape.
            let dir = own.picture.rsplit_once('/').map_or("", |d| d.0);
            let of = [&own.set, &own.shape].map(|n| format!("{dir}/trim/{n}_generic"));
            over.extend(self.painted(&of, material, false).map(|s| (s, 0)));
        }
        let mut any = false;
        for (bone, part) in bones {
            let Some(from) = g.hangs(bone) else { continue };
            let q = shape.root.parts.iter().find(|p| p.name == *part).map_or([from[0], from[1], from[2], 0.0, 0.0, 0.0, 1.0, 1.0, 1.0], |p| p.pose);
            let r = s.turned.iter().find(|t| t.0 == *part).map_or([q[3], q[4], q[5]], |t| t.1);
            let at = m.moved([q[0], q[1], q[2]]).turned(2, r[2]).turned(1, r[1]).turned(0, r[0]).scaled([q[6], q[7], q[8]]).moved(from.map(|v| -v));
            let at = at.moved([0.0, 24.0, 0.0]).scaled([-16.0, -16.0, 16.0]); // the game's stand on their heads
            for (skin, does) in &over {
                self.geo_faces(&at, &g, skin, Some(bone), *does);
            }
            any = true;
        }
        any
    }

    /// Elytra on the back, folded.
    fn wings(&mut self, b: &Being, what: &Stack, m: &M) {
        let small = b.baby || b.is.small;
        let names = if small { &["elytra_baby#main", "elytra#main"][..] } else { &["elytra#main"] };
        let Some(shape) = names.iter().find_map(|n| self.shapes.get(*n)).cloned() else { return };
        for l in self.wear.layers(self.p, what, "wings", "chest").iter() {
            if let Some(color) = l.color(what)
                && let Some(skin) = self.texture(&l.id)
            {
                self.part(&m.moved([0.0, 0.0, 2.0]), &shape.root, &skin, shape.skin, &Stance::default(), color, 0);
            }
        }
    }

    /// An armour's trim: its pattern in the colours of its material, darker on armour of the same one. `of`: the armour's.
    fn trim(&mut self, [material, pattern]: &[String; 2], of: &str, kind: &str) -> Option<Skin> {
        let (pns, pname) = pattern.split_once(':').unwrap_or(("minecraft", pattern));
        // Since 1.21.2 and before.
        let old = if kind == "humanoid" { "" } else { "_leggings" };
        let of_kind = [format!("{pns}:trims/entity/{kind}/{pname}"), format!("{pns}:trims/models/armor/{pname}{old}")];
        self.painted(&of_kind, material, material.rsplit(':').next() == Some(of))
    }

    /// A trim's pattern (the first there is of `ids`) in the colours of `material`, the darker ones where it is on the `same`.
    fn painted(&mut self, ids: &[String], material: &str, same: bool) -> Option<Skin> {
        let (ns, name) = material.split_once(':').unwrap_or(("minecraft", material));
        self.on_sheet(&format!("trim {material} {ids:?} {same}"), |p| {
            let mut first = |ids: &[String]| ids.iter().find_map(|id| p.any_image(id));
            let mut img = first(ids)?;
            // Since 26.3 (`palettes`) and before.
            let from = first(&["minecraft:palettes/trim_base".into(), "minecraft:trims/color_palettes/trim_palette".into()])?;
            let of = |name: &str| [format!("{ns}:palettes/trim/{name}"), format!("{ns}:trims/color_palettes/{name}")];
            let to = same.then(|| first(&of(&format!("{name}_darker")))).flatten().or_else(|| first(&of(name)))?;
            let pairs: Vec<_> = from.pixels().zip(to.pixels()).collect();
            for px in img.pixels_mut().filter(|px| px.0[3] > 0) {
                if let Some((_, c)) = pairs.iter().find(|(k, _)| k.0[..3] == px.0[..3]) {
                    let a = (u32::from(px.0[3]) * u32::from(c.0[3]) / 255) as u8;
                    px.0 = [c.0[0], c.0[1], c.0[2], a];
                }
            }
            let (w, h) = img.dimensions();
            Some((img.into_raw(), w, h))
        })
    }

    /// A thing lying there: a block small, else its picture, turning as in the game.
    fn lying(&mut self, b: &Being, at: P) {
        let Some(what) = &b.item else { return };
        let mid = add(at, [0.0, 0.3, 0.0]);
        let is_block = self.p.item_models(&what.id).is_empty() || self.p.item_models(&what.id).iter().any(|m| m.0.contains("block/"));
        if is_block {
            let m = M::at(mid).scaled([0.28; 3]).moved([-0.5, -0.5, -0.5]);
            if self.block(&m, &what.id, "", TURNS, mid) {
                return;
            }
        }
        if let Some(s) = self.icon(what) {
            self.card(&M::at(add(at, [0.0, 0.35, 0.0])), &s, 0.5, 0.5, [255; 4], TURNS);
        }
    }

    /// The middle of what hangs on a block's side, and the way it faces: z out of the wall.
    fn hung(b: &Being, around: P, dir: usize) -> M {
        let (d, yaw): (P, f32) = match dir {
            0 => ([0.0, -1.0, 0.0], 0.0),
            1 => ([0.0, 1.0, 0.0], 0.0),
            2 => ([0.0, 0.0, -1.0], 180.0),
            3 => ([0.0, 0.0, 1.0], 0.0),
            4 => ([-1.0, 0.0, 0.0], -90.0),
            _ => ([1.0, 0.0, 0.0], 90.0),
        };
        let cell = b.block.map_or([0, 1, 2].map(|k| b.at[k].floor() as f32), |c| c.map(|v| v as f32));
        let mid = [0, 1, 2].map(|k| cell[k] - around[k] + 0.5 - d[k] * 0.5);
        let m = M::at(mid).turned(1, yaw.to_radians());
        match dir {
            0 => m.turned(0, std::f32::consts::FRAC_PI_2),
            1 => m.turned(0, -std::f32::consts::FRAC_PI_2),
            _ => m,
        }
    }

    fn frame(&mut self, b: &Being, around: P, glows: bool) {
        let m = Self::hung(b, around, b.facing.unwrap_or(3) as usize);
        let big = b.item.as_ref().is_some_and(|s| s.id.ends_with("filled_map"));
        if !b.is.invisible {
            if let Some(s) = self.texture("minecraft:block/birch_planks") {
                let half = if big { 0.5 } else { 0.375 };
                let wood = Skin { at: s.at, size: [16, 16] };
                self.card(&m.moved([0.0, 0.0, 1.0 / 16.0]), &wood, half * 2.0, half * 2.0, [255; 4], 0);
                // Its thin sides.
                for k in 0..4 {
                    let side = m.turned(2, k as f32 * std::f32::consts::FRAC_PI_2).moved([0.0, half, 1.0 / 32.0]).turned(0, -std::f32::consts::FRAC_PI_2);
                    self.card(&side, &Skin { at: s.at, size: [16, 1] }, half * 2.0, 1.0 / 16.0, [255; 4], 0);
                }
            }
            if let Some(s) = self.texture(if glows { "minecraft:block/glow_item_frame" } else { "minecraft:block/item_frame" }) {
                let inner = Skin { at: [s.at[0] + 3, s.at[1] + 3], size: [10, 10] };
                let w = if big { 0.875 } else { 0.625 };
                self.card(&m.moved([0.0, 0.0, 1.0 / 16.0 + 0.004]), &inner, w, w, [255; 4], if glows { SHINES } else { 0 });
            }
        }
        if let Some(what) = &b.item
            && let Some(s) = self.icon(what)
        {
            let w = if big { 0.875 } else { 0.5 };
            let turned = m.moved([0.0, 0.0, 1.0 / 16.0 + 0.02]).turned(2, -(b.turn as f32) * std::f32::consts::FRAC_PI_4);
            self.card(&turned, &s, w, w, [255; 4], if glows { SHINES } else { 0 });
        }
    }

    fn painting(&mut self, b: &Being, around: P) {
        let name = b.looks.first().cloned().unwrap_or("kebab".into());
        let (ns, asset, w, h) = self.p.painting(&name).unwrap_or(("minecraft".into(), name, 1, 1));
        let Some(s) = self.texture(&format!("{ns}:painting/{asset}")) else { return };
        // Which way it faces, by the four ways round: south, west, north, east.
        let dir = [3, 4, 2, 5][(b.facing.unwrap_or(0) & 3) as usize];
        let even = |n: u32| if n.is_multiple_of(2) { 0.5 } else { 0.0 };
        let m = Self::hung(b, around, dir).moved([even(w), even(h), 1.0 / 32.0]);
        self.card(&m, &s, w as f32, h as f32, [255; 4], 0);
    }
}

/// An armor stand's parts, as it stands (the game's own where it keeps none).
fn stance(b: &Being) -> Vec<(String, P)> {
    let own: [(&str, &str, P); 6] = [
        ("head", "head", [0.0; 3]),
        ("body", "body", [0.0; 3]),
        ("left_arm", "leftarm", [-10.0, 0.0, -10.0]),
        ("right_arm", "rightarm", [-15.0, 0.0, 10.0]),
        ("left_leg", "leftleg", [-1.0, 0.0, -1.0]),
        ("right_leg", "rightleg", [1.0, 0.0, 1.0]),
    ];
    own.into_iter().map(|(part, key, first)| (part.to_string(), b.pose.iter().find(|p| p.0 == key).map_or(first, |p| p.1).map(f32::to_radians))).collect()
}

/// A dye's colour.
fn dyed(n: Option<u8>) -> [u8; 4] {
    let [r, g, b] = n.and_then(|n| DYES.get(n as usize)).map_or([255; 3], |d| entity::dye(d));
    [r, g, b, 255]
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Turned and moved as the game does it: first moved, then turned in its place.
    #[test]
    fn turns() {
        let near = |a: P, b: P| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-5);
        let m = M::at([1.0, 2.0, 3.0]).turned(1, std::f32::consts::FRAC_PI_2);
        assert!(near(m.point([1.0, 0.0, 0.0]), [1.0, 2.0, 2.0]), "{:?}", m.point([1.0, 0.0, 0.0]));
        let m = M::at([0.0; 3]).turned(0, std::f32::consts::FRAC_PI_2);
        assert!(near(m.point([0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]));
        let m = M::at([0.0; 3]).turned(2, std::f32::consts::FRAC_PI_2).moved([2.0, 0.0, 0.0]);
        assert!(near(m.point([0.0; 3]), [0.0, 2.0, 0.0]));
    }

    pub fn cube(at: P, size: P) -> Cube {
        Cube { at, size, grow: [0.0; 3], uv: [0.0; 2], scale: [1.0; 2], mirror: false, sides: [true; 6] }
    }

    pub fn shape(parts: &[(&str, P, P, P)]) -> Shape {
        let parts = parts.iter().map(|&(name, [x, y, z], at, size)| Part { name: name.into(), pose: [x, y, z, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0], cubes: vec![cube(at, size)], parts: Vec::new() }).collect();
        Shape { root: Part { pose: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0], parts, ..Default::default() }, skin: [16.0; 2] }
    }

    /// Players in the skin the game has for them, in a made-up jar of the newest game and of an older one: turned as they stood,
    /// with their armour, its trim, elytra and what they hold; what the jar does not have is left out.
    #[test]
    fn players() {
        use crate::world::textures::tests::png;
        use std::io::Write;
        let person = shape(&[("head", [0.0; 3], [-4.0, -8.0, -4.0], [8.0; 3]), ("body", [0.0; 3], [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0])]);
        let legs = shape(&[("right_leg", [-1.9, 12.0, 0.0], [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0])]);
        let wings = shape(&[("left_wing", [5.0, 0.0, 0.0], [-10.0, 0.0, 0.0], [10.0, 20.0, 6.0])]);
        let shapes: Shapes = [("player#main", &person), ("player_slim#main", &person), ("player#leggings", &legs), ("zombie#main", &person), ("elytra#main", &wings)].map(|(k, s)| (k.to_string(), s.clone())).into();
        let one = |c: [u8; 4]| png(16, 16, move |_, _| c);
        // The palette's first colour is grey, the material's own yellow, its darker one brown.
        let (grey, yellow, brown, skin) = ([100, 100, 100, 255], [250, 200, 20, 255], [90, 60, 10, 255], [7, 77, 177, 255]);
        let armour = [30, 200, 200, 255];
        let new = [
            ("entity/player/slim/ari", skin), ("entity/zombie/zombie", skin), ("entity/equipment/humanoid_leggings/diamond", armour), ("entity/equipment/humanoid_leggings/gold", armour),
            ("entity/equipment/wings/elytra", [1, 2, 3, 255]), ("trims/entity/humanoid_leggings/coast", grey), ("palettes/trim_base", grey), ("palettes/trim/gold", yellow), ("palettes/trim/gold_darker", brown),
        ];
        let old = [
            ("entity/alex", skin), ("entity/zombie/zombie", skin), ("models/armor/diamond_layer_2", armour), ("models/armor/gold_layer_2", armour),
            ("entity/elytra", [1, 2, 3, 255]), ("trims/models/armor/coast_leggings", grey), ("trims/color_palettes/trim_palette", grey), ("trims/color_palettes/gold", yellow), ("trims/color_palettes/gold_darker", brown),
        ];
        let dir = crate::testkit::temp("mob-place-players");
        for (name, files) in [("new", &new[..]), ("old", &old[..]), ("bare", &new[..1])] {
            let jar = dir.join(format!("{name}.jar"));
            let mut z = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
            for (path, c) in files {
                z.start_file(format!("assets/minecraft/textures/{path}.png"), zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(&one(*c)).unwrap();
            }
            if name == "new" {
                for (set, kind) in [("diamond", "humanoid_leggings"), ("gold", "humanoid_leggings"), ("elytra", "wings")] {
                    z.start_file(format!("assets/minecraft/equipment/{set}.json"), zip::write::SimpleFileOptions::default()).unwrap();
                    z.write_all(format!(r#"{{"layers":{{"{kind}":[{{"texture":"minecraft:{set}"}}]}}}}"#).as_bytes()).unwrap();
                }
            }
            z.finish().unwrap();
            let mut p = Pictures::new(Some(&jar), &HashMap::new());
            let mut one = |b: Being| make(vec![b], &mut p, &shapes, &|_| 0xF0, [0.0; 3]);
            let has = |t: &Things, c: [u8; 4]| t.sheet.as_chunks::<4>().0.contains(&c);
            let trimmed = |id: &str| Stack { id: id.into(), trim: Some(["minecraft:gold".into(), "minecraft:coast".into()]), ..Default::default() };
            let elytra = || Stack { id: "minecraft:elytra".into(), ..Default::default() };
            let who = |id: &str, yaw: f32, worn: Vec<(&str, Stack)>| Being {
                id: id.into(), at: [8.0, 64.0, 8.0], yaw, player: Some("00000000-0000-0000-0000-000000000001".into()), worn: worn.into_iter().map(|(k, s)| (k.to_string(), s)).collect(), ..Default::default()
            };
            const FACE: usize = 68; // as `face` writes them
            let plain = one(who("minecraft:player", 0.0, vec![]));
            assert_eq!((plain.faces.len() / FACE, plain.list.len(), has(&plain, skin)), (12, 1, true), "{name}");
            // As tall as in the game: 32 sixteenths made a little smaller, the head up.
            assert!((plain.list[0].hi[1] - 64.0 - 2.0 * 0.9375).abs() < 0.02, "{name}: {:?}", plain.list[0].hi);
            for id in ["minecraft:player", "minecraft:zombie"] {
                if name == "bare" && id == "minecraft:zombie" {
                    continue;
                }
                let bare = one(who(id, 0.0, vec![])).faces.len() / FACE;
                // Elytra on the back: north of who looks south, east of who looks west.
                let (south, west) = (one(who(id, 0.0, vec![("chest", elytra())])), one(who(id, 90.0, vec![("chest", elytra())])));
                // Legs in diamond with golden trim, and in gold with the same: darker.
                let (diamond, gold) = (one(who(id, 0.0, vec![("legs", trimmed("minecraft:diamond_leggings"))])), one(who(id, 0.0, vec![("legs", trimmed("minecraft:golden_leggings"))])));
                let counts = [&south, &diamond, &gold].map(|t| t.faces.len() / FACE - bare);
                if name == "bare" {
                    assert_eq!(counts, [0; 3], "nothing of it in the jar");
                    continue;
                }
                assert_eq!(counts, [6, 12, 12], "{name} {id}: wings; leggings and their trim");
                assert!(8.0 - south.list[0].lo[2] > south.list[0].hi[2] - 8.0 && west.list[0].hi[0] - 8.0 > 8.0 - west.list[0].lo[0], "{name} {id}");
                assert!(has(&diamond, armour) && has(&diamond, yellow) && !has(&diamond, brown) && !has(&diamond, grey), "{name} {id}");
                assert!(has(&gold, brown) && !has(&gold, yellow), "{name} {id}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The head turned with the look: up and down, the body as it stood.
    #[test]
    fn a_players_look() {
        let dir = crate::testkit::temp("mob-look");
        let jar = dir.join("g.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
        z.start_file("assets/minecraft/textures/entity/player/slim/alex.png", zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut z, &crate::world::textures::tests::png(16, 16, |_, _| [9, 9, 9, 255])).unwrap();
        z.finish().unwrap();
        // A nose ahead of the head: down with the look, to the south.
        let shapes: Shapes = [("player_slim#main".to_string(), shape(&[("head", [0.0; 3], [-0.5, -4.0, -12.0], [1.0, 1.0, 12.0])]))].into();
        let mut p = Pictures::new(Some(&jar), &HashMap::new());
        let mut look = |yaw, pitch| {
            let b = Being { id: "minecraft:player".into(), yaw, pitch, player: Some("00000000-0000-0000-0000-000000000000".into()), ..Default::default() };
            let t = make(vec![b], &mut p, &shapes, &|_| 0xF0, [0.0; 3]);
            (t.list[0].lo, t.list[0].hi)
        };
        let (level, down, up, west) = (look(0.0, 0.0), look(0.0, 60.0), look(0.0, -60.0), look(90.0, 0.0));
        assert!(level.1[2] > 0.6 && level.0[2] > -0.1, "south: {level:?}");
        assert!(west.0[0] < -0.6 && west.1[0] < 0.1, "west: {west:?}");
        assert!(down.0[1] < level.0[1] - 0.4 && up.1[1] > level.1[1] + 0.4, "{down:?} {up:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
