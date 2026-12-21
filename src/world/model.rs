//! The shapes of blocks for the 3D view (`textures.rs` reads the files, `solid.rs` places the faces): the boxes of a
//! block's model made into faces as the game bakes them — where each corner is and which point of the picture it has,
//! with the box's own turn, the turn the blockstate gives the model and the picture's turn on a face. Also the boxes of
//! things the game draws without a block model (chests, shulker boxes): those take their pictures from one big one, laid
//! out as the game's entity models lay theirs.
//!
//! Checked against the game's own code (26.3: `FaceBakery`, `CuboidRotation`, `ModelPart.Cube`, `ChestModel`).

use serde_json::Value;

/// A point of a block in sixteenths of it, from its lowest, north-western corner.
pub type Point = [f32; 3];

/// A box in blocks: its lowest and highest corners.
pub type Span = [[f32; 3]; 2];

/// Each side's way out (`solid.rs`'s order: up, down, east, west, south, north), and the ways a side's picture goes
/// along and down on it: u × v pointing inwards.
pub const OUT: [[i32; 3]; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
pub const ALONG: [[i32; 3]; 6] = [[1, 0, 0], [1, 0, 0], [0, 0, -1], [0, 0, 1], [1, 0, 0], [-1, 0, 0]];
pub const DOWN: [[i32; 3]; 6] = [[0, 0, 1], [0, 0, -1], [0, -1, 0], [0, -1, 0], [0, -1, 0], [0, -1, 0]];

/// The sides of a block in that order, as models name them.
pub const SIDES: [&str; 6] = ["up", "down", "east", "west", "south", "north"];

/// A face's four corners, counter-clockwise from outside, and the point of the picture each has, as the graphics card
/// reads them (`os::Scene3d`): x, y, z and u of each corner, then the four v; 4096 a block and a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Quad(pub [i16; 20]);

impl Quad {
    /// From corners and points of a picture in sixteenths.
    pub(super) fn new(at: [Point; 4], uv: [[f32; 2]; 4]) -> Quad {
        let fixed = |v: f32| (v * 256.0).round() as i16;
        let mut q = [0; 20];
        for i in 0..4 {
            for a in 0..3 {
                q[i * 4 + a] = fixed(at[i][a]);
            }
            q[i * 4 + 3] = fixed(uv[i][0]);
            q[16 + i] = fixed(uv[i][1]);
        }
        Quad(q)
    }

    /// Corner `i`, in sixteenths of a block.
    pub fn at(&self, i: usize) -> Point {
        [0, 1, 2].map(|a| self.0[i * 4 + a] as f32 / 256.0)
    }

    /// The point of the picture corner `i` has, in sixteenths of it.
    pub fn uv(&self, i: usize) -> [f32; 2] {
        [self.0[i * 4 + 3] as f32 / 256.0, self.0[16 + i] as f32 / 256.0]
    }
}

/// A face of a model, in its place in the block.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub quad: Quad,
    pub layer: u16, // its picture's number (0: none, the block's colour)
    pub tinted: bool,
    pub light: u8, // the side whose light it has
    pub edge: Option<u8>, // the side of the block it lies on: a whole block beside that side hides it
}

/// A box of a model: its faces, and where it is in the block (to walk into, to point at). `leans`: turned by the model
/// itself, not lying along the block.
pub struct Boxed {
    pub faces: Vec<Face>,
    pub span: Span,
    pub leans: bool,
}

/// A way turned as a blockstate turns its model: `x` quarter turns about the east axis (north goes down), then `y`
/// about the vertical (north goes east).
pub fn turn(mut v: [i32; 3], x: u8, y: u8) -> [i32; 3] {
    for _ in 0..x {
        v = [v[0], v[2], -v[1]];
    }
    for _ in 0..y {
        v = [-v[2], v[1], v[0]];
    }
    v
}

/// A point of a block turned so, about the block's middle.
pub fn spin(p: Point, x: u8, y: u8) -> Point {
    let mut v = p.map(|c| c - 8.0);
    for _ in 0..x {
        v = [v[0], v[2], -v[1]];
    }
    for _ in 0..y {
        v = [-v[2], v[1], v[0]];
    }
    v.map(|c| c + 8.0)
}

/// Where side `k` of a model goes when the model is turned (`x`, `y` quarter turns), and how many quarter turns
/// clockwise its picture is turned there.
pub fn turned(k: usize, x: u8, y: u8) -> (usize, u8) {
    let to = OUT.iter().position(|&o| o == turn(OUT[k], x, y)).unwrap_or(k);
    let (u, v) = (turn(ALONG[k], x, y), turn(DOWN[k], x, y));
    let back = |a: [i32; 3]| a.map(|c| -c);
    let quarter = if u == ALONG[to] && v == DOWN[to] {
        0
    } else if u == DOWN[to] && v == back(ALONG[to]) {
        1
    } else if u == back(ALONG[to]) && v == back(DOWN[to]) {
        2
    } else {
        3
    };
    (to, quarter)
}

/// Three numbers of a JSON array.
fn three(v: &Value) -> Point {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap_or(0.0) as f32)
}

/// A box's own turn (`rotation`): about which point, and the ways its axes go (columns), made longer where it asks for
/// that ("rescale": a leaning plane reaches the block's corners).
fn own_turn(e: &Value) -> Option<(Point, [[f32; 3]; 3])> {
    let r = e["rotation"].as_object()?;
    let num = |k: &str| r.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    // About each axis, in turn: x, then y, then z (one of them in the older form).
    let mut angles = [num("x"), num("y"), num("z")];
    if let Some(axis) = r.get("axis").and_then(Value::as_str) {
        angles = ["x", "y", "z"].map(|a| if a == axis { num("angle") } else { 0.0 });
    }
    if angles == [0.0; 3] {
        return None;
    }
    let spun = |mut v: [f32; 3]| {
        for (axis, a) in angles.iter().enumerate() {
            let (s, c) = a.to_radians().sin_cos();
            let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
            (v[i], v[j]) = (v[i] * c - v[j] * s, v[i] * s + v[j] * c);
        }
        v
    };
    let mut axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(spun);
    if r.get("rescale").and_then(Value::as_bool).unwrap_or(false) {
        axes = axes.map(|a| {
            let longest = a.iter().fold(0.0f32, |m, c| m.max(c.abs())).max(1e-3);
            a.map(|c| c / longest)
        });
    }
    let origin = r.get("origin").map_or([8.0; 3], three);
    Some((origin, axes))
}

/// The side a face looks most towards, by the way out of it.
pub(super) fn nearest(at: &[Point; 4]) -> Option<usize> {
    let way = |a: Point, b: Point| [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let (u, v) = (way(at[0], at[1]), way(at[0], at[3]));
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let dot = |o: [i32; 3]| (0..3).map(|k| o[k] as f32 * n[k]).sum::<f32>();
    let (k, best) = OUT.iter().map(|&o| dot(o)).enumerate().max_by(|a, b| a.1.total_cmp(&b.1))?;
    (best > 1e-4).then_some(k)
}

/// The side of the block a face lies on, if all of it does.
pub(super) fn edge(at: &[Point; 4], side: usize) -> Option<u8> {
    let (axis, sign) = OUT[side].iter().enumerate().find(|o| *o.1 != 0).map(|(a, s)| (a, *s))?;
    let plane = if sign > 0 { 16.0 } else { 0.0 };
    at.iter().all(|p| (p[axis] - plane).abs() < 0.01).then_some(side as u8)
}

/// The corners of a box's side `k`, from the picture's upper left, down, right and up again.
pub(super) fn own_uv_corner(k: usize, from: Point, to: Point) -> [Point; 4] {
    let corner = |right: bool, low: bool| {
        [0, 1, 2].map(|a| {
            let way = OUT[k][a] + if right { ALONG[k][a] } else { -ALONG[k][a] } + if low { DOWN[k][a] } else { -DOWN[k][a] };
            if way > 0 { to[a] } else { from[a] }
        })
    };
    [corner(false, false), corner(false, true), corner(true, true), corner(true, false)]
}

/// Faces turned as a blockstate turns a model (`x`, `y` quarter turns).
pub fn turned_faces(faces: &[Face], x: u8, y: u8) -> Vec<Face> {
    faces
        .iter()
        .map(|f| {
            let at = [0, 1, 2, 3].map(|i| spin(f.quad.at(i), x, y));
            let mut q = f.quad;
            for (i, p) in at.iter().enumerate() {
                for (a, v) in p.iter().enumerate() {
                    q.0[i * 4 + a] = (v * 256.0).round() as i16;
                }
            }
            let light = turned(f.light as usize, x, y).0 as u8;
            Face { quad: q, light, edge: edge(&at, light as usize), ..*f }
        })
        .collect()
}

/// A box turned so.
pub fn turned_span(s: &Span, x: u8, y: u8) -> Span {
    let corners: [Point; 8] = std::array::from_fn(|i| spin([0, 1, 2].map(|a| s[i >> a & 1][a] * 16.0), x, y));
    around(&corners)
}

/// The points of the picture a face has by itself: what the world would show there, as if the picture lay over it.
fn own_uv(k: usize, from: Point, to: Point) -> [f32; 4] {
    match k {
        0 => [from[0], from[2], to[0], to[2]],
        1 => [from[0], 16.0 - to[2], to[0], 16.0 - from[2]],
        2 => [16.0 - to[2], 16.0 - to[1], 16.0 - from[2], 16.0 - from[1]],
        3 => [from[2], 16.0 - to[1], to[2], 16.0 - from[1]],
        4 => [from[0], 16.0 - to[1], to[0], 16.0 - from[1]],
        _ => [16.0 - to[0], 16.0 - to[1], 16.0 - from[0], 16.0 - from[1]],
    }
}

/// Whether face `f` of side `k` of a box shows its picture just as the world would lay it: then blocks' faces side by
/// side can be one face with the picture repeated.
pub fn plain_uv(k: usize, e: &Value, f: &Value) -> bool {
    f.get("uv").is_none_or(|uv| {
        let own = own_uv(k, three(&e["from"]), three(&e["to"]));
        (0..4).all(|i| (uv[i].as_f64().unwrap_or(0.0) as f32 - own[i]).abs() < 0.01)
    })
}

/// A box of a model (`elements` of its file) made into faces: turned as it says itself, then as the blockstate turns the
/// model (`x`, `y` quarter turns; `locked`: the pictures stay as they lie in the world, "uvlock"). `picture`: the number
/// of the picture a face names, and where on it the part of it the face shows is.
pub fn boxed(e: &Value, (x, y, locked): (u8, u8, bool), mut picture: impl FnMut(&str, [f32; 4]) -> (u16, [f32; 4])) -> Boxed {
    let (from, to) = (three(&e["from"]), three(&e["to"]));
    let own = own_turn(e);
    let place = |p: Point| {
        let p = match &own {
            Some((o, axes)) => {
                let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
                [0, 1, 2].map(|k| o[k] + axes[0][k] * d[0] + axes[1][k] * d[1] + axes[2][k] * d[2])
            }
            None => p,
        };
        spin(p, x, y)
    };
    let shade = e["shade_direction_override"].as_str().and_then(|s| SIDES.iter().position(|n| *n == s));
    let shaded = e["shade"].as_bool().unwrap_or(true);
    let mut faces = Vec::new();
    for (k, side) in SIDES.iter().enumerate() {
        let f = &e["faces"][*side];
        if !f.is_object() {
            continue;
        }
        let at = own_uv_corner(k, from, to).map(place);
        let Some(towards) = nearest(&at) else { continue };
        let r = match f["uv"].as_array() {
            Some(uv) => [0, 1, 2, 3].map(|i| uv.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32),
            None => own_uv(k, from, to),
        };
        let (layer, r) = f["texture"].as_str().map_or((0, r), |t| picture(t, r));
        let quarter = (f["rotation"].as_i64().unwrap_or(0) / 90).rem_euclid(4) as usize;
        let mut uv = [0, 1, 2, 3].map(|i| match (i + quarter) % 4 {
            0 => [r[0], r[1]],
            1 => [r[0], r[3]],
            2 => [r[2], r[3]],
            _ => [r[2], r[1]],
        });
        if locked {
            // As if the picture lay over the world where the face went: turned back about its middle.
            let (to, _) = turned(k, x, y);
            let (u, v) = (turn(ALONG[k], x, y), turn(DOWN[k], x, y));
            let dot = |a: [i32; 3], b: [i32; 3]| (0..3).map(|i| a[i] * b[i]).sum::<i32>() as f32;
            uv = uv.map(|[a, b]| {
                let (a, b) = (a - 8.0, b - 8.0);
                [8.0 + a * dot(u, ALONG[to]) + b * dot(v, ALONG[to]), 8.0 + a * dot(u, DOWN[to]) + b * dot(v, DOWN[to])]
            });
        }
        let light = shade.unwrap_or(if shaded { towards } else { 0 }) as u8;
        faces.push(Face { quad: Quad::new(at, uv), layer, tinted: f.get("tintindex").is_some(), light, edge: edge(&at, towards) });
    }
    let corners: [Point; 8] = std::array::from_fn(|i| place([0, 1, 2].map(|a| if i >> a & 1 != 0 { to[a] } else { from[a] })));
    Boxed { faces, span: around(&corners), leans: own.is_some() }
}

/// The box around points, in blocks.
pub(super) fn around(points: &[Point]) -> Span {
    let by = |f: fn(f32, f32) -> f32, from: f32| [0, 1, 2].map(|k| points.iter().fold(from, |m, p| f(m, p[k] / 16.0)));
    [by(f32::min, f32::INFINITY), by(f32::max, f32::NEG_INFINITY)]
}

/// Whether the faces close the block on all six sides: whole blocks made of six parts (a mushroom's, a bookshelf's).
pub fn closed(faces: &[Face]) -> bool {
    (0..6).all(|side| {
        faces.iter().any(|f| {
            f.edge == Some(side) && {
                let s = around(&[0, 1, 2, 3].map(|i| f.quad.at(i)));
                (0..3).all(|k| OUT[side as usize][k] != 0 || (s[0][k] < 0.01 && s[1][k] > 0.99))
            }
        })
    })
}

/// A box of a thing the game draws by an entity model: where its part of the big picture begins, its lowest corner and
/// size in the model's sixteenths, and the sides not drawn (`SIDES`' numbers).
pub struct Part {
    tex: [u32; 2],
    at: Point,
    size: Point,
    without: Vec<usize>,
}

impl Part {
    pub fn new(tex: [u32; 2], at: Point, size: Point, without: Vec<usize>) -> Part {
        Part { tex, at, size, without }
    }
}

/// A side of such a box (`SIDES`' number): its four corners (bit 0: the higher x, bit 1: y, bit 2: z), where its
/// rectangle on the big picture begins, in widths of the box (x, y, z) across and down, and which two of them it has; the
/// first corner has the rectangle's upper right, then upper left, lower left, lower right (`over`: lower for upper).
struct PartSide {
    side: usize,
    corners: [usize; 4],
    begin: [[u32; 3]; 2],
    sizes: [usize; 2],
    over: bool,
}

const PART_SIDES: [PartSide; 6] = [
    PartSide { side: 1, corners: [5, 4, 0, 1], begin: [[0, 0, 1], [0, 0, 0]], sizes: [0, 2], over: false },
    PartSide { side: 0, corners: [3, 2, 6, 7], begin: [[1, 0, 1], [0, 0, 0]], sizes: [0, 2], over: true },
    PartSide { side: 3, corners: [0, 4, 6, 2], begin: [[0, 0, 0], [0, 0, 1]], sizes: [2, 1], over: false },
    PartSide { side: 5, corners: [1, 0, 2, 3], begin: [[0, 0, 1], [0, 0, 1]], sizes: [0, 1], over: false },
    PartSide { side: 2, corners: [5, 1, 3, 7], begin: [[1, 0, 1], [0, 0, 1]], sizes: [2, 1], over: false },
    PartSide { side: 4, corners: [4, 5, 7, 6], begin: [[1, 0, 2], [0, 0, 1]], sizes: [0, 1], over: false },
];

/// The rectangles of the big picture that a thing's boxes show (x, y, width, height), a side each, in the order
/// `thing` takes them.
pub fn rects(parts: &[Part]) -> Vec<[u32; 4]> {
    let mut out = Vec::new();
    for p in parts {
        let s = p.size.map(|v| v as u32);
        let sum = |w: [u32; 3]| w[0] * s[0] + w[1] * s[1] + w[2] * s[2];
        for f in &PART_SIDES {
            if !p.without.contains(&f.side) {
                out.push([p.tex[0] + sum(f.begin[0]), p.tex[1] + sum(f.begin[1]), s[f.sizes[0]], s[f.sizes[1]]]);
            }
        }
    }
    out
}

/// A thing's faces: `place` puts a point of its model (sixteenths) in the block, `pictures` says where each rectangle of
/// `rects` is: its picture's number and its upper left corner there. Also the box around each of its boxes.
pub fn thing(parts: &[Part], place: impl Fn(Point) -> Point, pictures: &[(u16, [u32; 2])]) -> (Vec<Face>, Vec<Span>) {
    let (mut faces, mut spans) = (Vec::new(), Vec::new());
    let rects = rects(parts);
    let mut k = 0;
    for p in parts {
        let corners: [Point; 8] = std::array::from_fn(|i| place([0, 1, 2].map(|a| p.at[a] + if i >> a & 1 != 0 { p.size[a] } else { 0.0 })));
        spans.push(around(&corners));
        for f in &PART_SIDES {
            if p.without.contains(&f.side) {
                continue;
            }
            let ([.., w, h], (layer, [x, y])) = (rects[k], pictures[k]);
            k += 1;
            let (l, r, t, b) = (x as f32, (x + w) as f32, y as f32, (y + h) as f32);
            let (t, b) = if f.over { (b, t) } else { (t, b) };
            let mut at = f.corners.map(|i| corners[i]);
            let mut uv = [[r, t], [l, t], [l, b], [r, b]];
            // Outside is where the corners go counter-clockwise.
            let Some(mut towards) = nearest(&at) else { continue };
            let middle = [0, 1, 2].map(|a| corners.iter().map(|c| c[a]).sum::<f32>() / 8.0);
            let out = (0..3).map(|a| OUT[towards][a] as f32 * (at[0][a] - middle[a])).sum::<f32>();
            if out < 0.0 {
                at.reverse();
                uv.reverse();
                towards ^= 1;
            }
            faces.push(Face { quad: Quad::new(at, uv), layer, tinted: false, light: towards as u8, edge: edge(&at, towards) });
        }
    }
    (faces, spans)
}

/// What is taken of a picture of 16 × 16 that smaller rectangles are put on: rows, filled from the top.
#[derive(Default)]
pub struct Shelves(Vec<[u32; 3]>); // each row's top, height and how far it is filled

impl Shelves {
    /// Puts a rectangle (width, height) where there is room: its upper left corner.
    pub fn put(&mut self, [w, h]: [u32; 2]) -> Option<[u32; 2]> {
        if let Some(r) = self.0.iter_mut().find(|r| r[1] >= h && r[2] + w <= 16) {
            r[2] += w;
            return Some([r[2] - w, r[0]]);
        }
        let top = self.0.last().map_or(0, |r| r[0] + r[1]);
        (top + h <= 16 && w <= 16).then(|| {
            self.0.push([top, h, w]);
            [0, top]
        })
    }
}

/// Where rectangles (width, height, at most 16) go on as few pictures of 16 × 16 as a simple way finds (the highest
/// first). Each one's picture (from 0) and its upper left corner; how many pictures.
pub fn pack(sizes: &[[u32; 2]]) -> (Vec<(usize, [u32; 2])>, usize) {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((sizes[i][1], sizes[i][0])));
    let mut out = vec![(0, [0, 0]); sizes.len()];
    let mut pictures: Vec<Shelves> = Vec::new();
    for i in order {
        let put = pictures.iter_mut().enumerate().find_map(|(n, p)| p.put(sizes[i]).map(|at| (n, at)));
        out[i] = put.unwrap_or_else(|| {
            let mut p = Shelves::default();
            let at = p.put(sizes[i]).unwrap_or_default();
            pictures.push(p);
            (pictures.len() - 1, at)
        });
    }
    (out, pictures.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lantern's body: each face shows the part of the picture its model names, not what lies over it in the world; a
    /// leaning plane (a cross) is where the game's 45° with "rescale" puts it.
    #[test]
    fn faces_as_the_game_bakes_them() {
        let e = serde_json::json!({"from": [5, 0, 5], "to": [11, 7, 11], "faces": {"up": {"uv": [0, 9, 6, 15], "texture": "#l"}, "north": {"uv": [0, 2, 6, 9], "texture": "#l"}, "west": {"uv": [0, 2, 6, 9], "texture": "#l", "rotation": 180}}});
        let b = boxed(&e, (0, 0, false), |_, r| (7, r));
        assert_eq!(b.faces.len(), 3);
        // North, seen from outside: its upper left corner is the eastern one.
        let north = b.faces.iter().find(|f| f.light == 5).unwrap();
        assert_eq!(north.quad.at(0), [11.0, 7.0, 5.0]);
        assert_eq!([0, 1, 2, 3].map(|i| north.quad.uv(i)), [[0.0, 2.0], [0.0, 9.0], [6.0, 9.0], [6.0, 2.0]]);
        assert!(north.edge.is_none() && north.layer == 7);
        let west = b.faces.iter().find(|f| f.light == 3).unwrap();
        assert_eq!(west.quad.uv(0), [6.0, 9.0], "turned over");
        assert_eq!(b.span, [[5.0 / 16.0, 0.0, 5.0 / 16.0], [11.0 / 16.0, 7.0 / 16.0, 11.0 / 16.0]]);
        // A cross's plane: from corner to corner of the block (0.8 in from them, as its model is).
        let e = serde_json::json!({"from": [0.8, 0, 8], "to": [15.2, 16, 8], "rotation": {"origin": [8, 8, 8], "axis": "y", "angle": 45, "rescale": true}, "shade_direction_override": "up", "faces": {"north": {"texture": "#c"}}});
        let b = boxed(&e, (0, 0, false), |_, r| (1, r));
        let at = |i: usize| b.faces[0].quad.at(i).map(|v| (v * 10.0).round() / 10.0);
        assert!(b.leans && b.faces[0].light == 0);
        assert_eq!((at(0), at(2)), ([15.2, 16.0, 0.8], [0.8, 0.0, 15.2]));
        // Turned a quarter by the blockstate (y 90): the east side of the plane goes south.
        let b = boxed(&e, (0, 1, false), |_, r| (1, r));
        assert_eq!(b.faces[0].quad.at(0).map(|v| (v * 10.0).round() / 10.0), [15.2, 16.0, 15.2]);
    }

    /// Rectangles put on pictures: none over another, each inside its picture.
    #[test]
    fn packing_keeps_apart() {
        let sizes = [[14, 14], [14, 10], [14, 5], [14, 14], [14, 10], [14, 5], [2, 4], [1, 4], [2, 1]];
        let (places, n) = pack(&sizes);
        assert_eq!(n, 4);
        for (i, (&[w, h], &(p, [x, y]))) in sizes.iter().zip(&places).enumerate() {
            assert!(x + w <= 16 && y + h <= 16 && p < n);
            for (&[w2, h2], &(p2, [x2, y2])) in sizes.iter().zip(&places).skip(i + 1) {
                assert!(p != p2 || x + w <= x2 || x2 + w2 <= x || y + h <= y2 || y2 + h2 <= y);
            }
        }
    }
}
