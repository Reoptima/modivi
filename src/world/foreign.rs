//! Models of mods in formats other than the game's own (`textures.rs` reads the files): Bedrock geometry, which GeckoLib
//! and AzureLib draw blocks by, and Wavefront OBJ, which NeoForge and Forge load. Each becomes the same faces a model of
//! the game's does (`model.rs`); how they move is left out.

use super::model::{Face, Part, Point, Quad, SIDES, Span, around, edge, nearest, own_uv_corner};
use serde_json::Value;
use std::collections::HashMap;

/// A place of a picture: its number and where the part asked for is on it (as `textures::Pictures::piece`). The part is
/// in sixteenths of the whole texture.
pub type Place<'a> = &'a mut dyn FnMut([f32; 4]) -> (u16, [f32; 4]);

fn three(v: &Value) -> Point {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap_or(0.0) as f32)
}

/// A point turned about `pivot` by degrees about x, then y, then z.
fn turned(p: Point, pivot: Point, degrees: Point) -> Point {
    let mut v = [0, 1, 2].map(|k| p[k] - pivot[k]);
    for (axis, a) in degrees.iter().enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
        (v[i], v[j]) = (v[i] * c - v[j] * s, v[i] * s + v[j] * c);
    }
    [0, 1, 2].map(|k| v[k] + pivot[k])
}

/// A Bedrock model's faces, its middle over the block's, its front north; and the box around each of its cubes. `place`:
/// where a part of its texture is.
pub fn bedrock(json: &Value, place: Place) -> Option<(Vec<Face>, Vec<Span>)> {
    let g = json["minecraft:geometry"].as_array()?.first()?;
    let size = |k: &str| g["description"][k].as_f64().filter(|v| *v > 0.0).unwrap_or(64.0) as f32;
    let (tw, th) = (size("texture_width"), size("texture_height"));
    let bones = g["bones"].as_array()?;
    // Bedrock's east is the game's west: x goes the other way there, and turns about x and y with it.
    let pivot = |v: &Value| {
        let p = three(v);
        [-p[0], p[1], p[2]]
    };
    let degrees = |v: &Value| {
        let r = three(v);
        [-r[0], -r[1], r[2]]
    };
    let by_name: HashMap<&str, &Value> = bones.iter().filter_map(|b| Some((b["name"].as_str()?, b))).collect();
    let (mut faces, mut spans) = (Vec::new(), Vec::new());
    for bone in bones {
        // The bone and the ones it hangs on.
        let mut chain = vec![bone];
        while let Some(up) = chain.last().and_then(|b| b["parent"].as_str()).and_then(|n| by_name.get(n)).filter(|_| chain.len() < 16) {
            chain.push(up);
        }
        for cube in bone["cubes"].as_array().into_iter().flatten() {
            let (o, s) = (three(&cube["origin"]), three(&cube["size"]));
            let more = cube["inflate"].as_f64().unwrap_or(0.0) as f32;
            let from = [-(o[0] + s[0]) - more, o[1] - more, o[2] - more];
            let to = [-o[0] + more, o[1] + s[1] + more, o[2] + s[2] + more];
            let mirror = cube["mirror"].as_bool().or(bone["mirror"].as_bool()).unwrap_or(false);
            let put = |p: Point| {
                let mut p = turned(p, pivot(&cube["pivot"]), degrees(&cube["rotation"]));
                for b in &chain {
                    p = turned(p, pivot(&b["pivot"]), degrees(&b["rotation"]));
                }
                [p[0] + 8.0, p[1], p[2] + 8.0]
            };
            let corners: [Point; 8] = std::array::from_fn(|i| put([0, 1, 2].map(|a| if i >> a & 1 != 0 { to[a] } else { from[a] })));
            spans.push(around(&corners));
            for (k, side) in SIDES.iter().enumerate() {
                let (dx, dy, dz) = (s[0].floor(), s[1].floor(), s[2].floor());
                // Where the side's picture is, in pixels: of each side apart, or laid round as the game's entities have it.
                let r = match &cube["uv"] {
                    Value::Array(a) => {
                        let (u, v) = (a.first().and_then(Value::as_f64).unwrap_or(0.0) as f32, a.get(1).and_then(Value::as_f64).unwrap_or(0.0) as f32);
                        match k {
                            0 => [u + dz + dx, v + dz, u + dz, v],
                            1 => [u + dz + 2.0 * dx, v, u + dz + dx, v + dz],
                            2 => [u, v + dz, u + dz, v + dz + dy],
                            3 => [u + dz + dx, v + dz, u + 2.0 * dz + dx, v + dz + dy],
                            4 => [u + 2.0 * dz + dx, v + dz, u + 2.0 * (dz + dx), v + dz + dy],
                            _ => [u + dz, v + dz, u + dz + dx, v + dz + dy],
                        }
                    }
                    uv => {
                        let Some(f) = uv.get(*side).filter(|f| f["uv"].is_array()) else { continue };
                        let n = |v: &Value, i: usize| v[i].as_f64().map(|n| n as f32);
                        let (u, v) = (n(&f["uv"], 0).unwrap_or(0.0), n(&f["uv"], 1).unwrap_or(0.0));
                        let natural = match k {
                            0 | 1 => [dx, dz],
                            2 | 3 => [dz, dy],
                            _ => [dx, dy],
                        };
                        let (w, h) = (n(&f["uv_size"], 0).unwrap_or(natural[0]), n(&f["uv_size"], 1).unwrap_or(natural[1]));
                        if k < 2 { [u + w, v + h, u, v] } else { [u, v, u + w, v + h] }
                    }
                };
                let r = if mirror { [r[2], r[1], r[0], r[3]] } else { r };
                if r[0] == r[2] || r[1] == r[3] {
                    continue;
                }
                let (layer, r) = place([r[0] * 16.0 / tw, r[1] * 16.0 / th, r[2] * 16.0 / tw, r[3] * 16.0 / th]);
                let at = own_uv_corner(k, from, to).map(put);
                let Some(towards) = nearest(&at) else { continue };
                let uv = [[r[0], r[1]], [r[0], r[3]], [r[2], r[3]], [r[2], r[1]]];
                faces.push(Face { quad: Quad::new(at, uv), layer, tinted: false, light: towards as u8, edge: edge(&at, towards) });
            }
        }
    }
    (!faces.is_empty()).then_some((faces, spans))
}

/// A Wavefront model's faces (its points are in blocks), each of three or four corners, with the material each has.
pub fn obj(text: &str, flip_v: bool, mut place: impl FnMut(&str, [f32; 4]) -> (u16, [f32; 4])) -> Option<(Vec<Face>, Span)> {
    let (mut points, mut uvs): (Vec<Point>, Vec<[f32; 2]>) = (Vec::new(), Vec::new());
    let (mut faces, mut material) = (Vec::new(), String::new());
    let mut all: Vec<Point> = Vec::new();
    for line in text.lines() {
        let mut w = line.split_whitespace();
        let what = w.next().unwrap_or("");
        let rest: Vec<&str> = w.collect();
        let num = |i: usize| rest.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0);
        match what {
            "v" => points.push([num(0) * 16.0, num(1) * 16.0, num(2) * 16.0]),
            "vt" => uvs.push([num(0), if flip_v { 1.0 - num(1) } else { num(1) }]),
            "usemtl" => material = rest.join(" "),
            "f" => {
                let corner = |c: &&str| -> Option<(Point, [f32; 2])> {
                    let mut p = c.split('/');
                    let index = |s: Option<&str>, n: usize| -> Option<usize> {
                        let i: i64 = s?.parse().ok()?;
                        usize::try_from(if i < 0 { n as i64 + i } else { i - 1 }).ok().filter(|i| *i < n)
                    };
                    let at = points[index(p.next(), points.len())?];
                    Some((at, index(p.next(), uvs.len()).map_or([0.0, 0.0], |i| uvs[i])))
                };
                let c: Vec<(Point, [f32; 2])> = rest.iter().filter_map(corner).collect();
                if c.len() < 3 {
                    continue;
                }
                // Four corners at a time; a corner more than once where there are three.
                for k in (1..c.len() - 1).step_by(2) {
                    let four = [c[0], c[k], c[k + 1], c[(k + 2).min(c.len() - 1)]];
                    let at = four.map(|f| f.0);
                    if at.iter().flatten().any(|v| v.abs() > 120.0) {
                        continue;
                    }
                    // The picture repeats: the part of it between whole ones.
                    let base = [0, 1].map(|a| four.iter().map(|f| f.1[a]).fold(f32::INFINITY, f32::min).floor());
                    let uv = four.map(|f| [0, 1].map(|a| (f.1[a] - base[a]).clamp(0.0, 1.0) * 16.0));
                    let by = |a: usize, f: fn(f32, f32) -> f32, from: f32| uv.iter().fold(from, |m, p| f(m, p[a]));
                    let r = [by(0, f32::min, 16.0), by(1, f32::min, 16.0), by(0, f32::max, 0.0), by(1, f32::max, 0.0)];
                    let (layer, to) = place(&material, r);
                    let on = |v: f32, a: usize| if r[a + 2] > r[a] { to[a] + (v - r[a]) / (r[a + 2] - r[a]) * (to[a + 2] - to[a]) } else { to[a] };
                    let uv = uv.map(|p| [on(p[0], 0), on(p[1], 1)]);
                    let n = [at[0], at[1], at[2], if at[2] == at[3] { at[0] } else { at[3] }];
                    let Some(towards) = nearest(&at).or_else(|| nearest(&[n[0], n[1], n[2], n[2]])) else { continue };
                    all.extend(at);
                    faces.push(Face { quad: Quad::new(at, uv), layer, tinted: false, light: towards as u8, edge: edge(&at, towards) });
                }
            }
            _ => {}
        }
    }
    (!faces.is_empty()).then(|| (faces, around(&all)))
}

/// The pictures a Wavefront model's materials have, by their names: `map_Kd` of its material file ("ns:block/x", or
/// "#key" of the model's own textures).
pub fn materials(text: &str) -> HashMap<String, String> {
    let (mut out, mut name) = (HashMap::new(), String::new());
    for line in text.lines() {
        match line.trim().split_once(char::is_whitespace) {
            Some(("newmtl", n)) => name = n.trim().to_string(),
            Some(("map_Kd", m)) => {
                out.insert(name.clone(), m.trim().to_string());
            }
            _ => {}
        }
    }
    out
}

/// A sign's board and its post (or not, on a wall), of planks: older games and mods draw signs by code.
pub fn sign(wall: bool) -> Vec<Part> {
    let part = |at: Point, size: Point| Part::new([0, 0], at, size, vec![]);
    if wall { vec![part([0.0, 4.5, 14.0], [16.0, 8.0, 2.0])] } else { vec![part([0.0, 8.0, 7.0], [16.0, 8.0, 2.0]), part([7.0, 0.0, 7.0], [2.0, 8.0, 2.0])] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cube of a Bedrock model: east of its middle there it is west of it here, its front's picture upright.
    #[test]
    fn bedrock_cubes() {
        let json = serde_json::json!({"minecraft:geometry": [{"description": {"texture_width": 32, "texture_height": 32}, "bones": [
            {"name": "root", "pivot": [0, 0, 0]},
            {"name": "box", "parent": "root", "pivot": [0, 0, 0], "cubes": [{"origin": [2, 0, -3], "size": [4, 6, 2], "uv": {"north": {"uv": [8, 4], "uv_size": [4, 6]}, "up": {"uv": [0, 0], "uv_size": [4, 2]}}}]},
            {"name": "round", "pivot": [0, 4, 0], "cubes": [{"origin": [-1, 4, -1], "size": [2, 2, 2], "uv": [0, 16], "rotation": [0, 90, 0], "pivot": [0, 5, 0]}]}]}]});
        let mut asked = Vec::new();
        let (faces, spans) = bedrock(&json, &mut |r| {
            asked.push(r);
            (3, r)
        })
        .unwrap();
        assert_eq!((faces.len(), spans.len()), (2 + 6, 2));
        // x from -6 to -2, over the block's middle.
        assert_eq!(spans[0], [[2.0 / 16.0, 0.0, 5.0 / 16.0], [6.0 / 16.0, 6.0 / 16.0, 7.0 / 16.0]]);
        let north = faces.iter().find(|f| f.light == 5).unwrap();
        assert_eq!((north.quad.at(0), north.quad.uv(0), north.quad.uv(2)), ([6.0, 6.0, 5.0], [4.0, 2.0], [6.0, 5.0]));
        assert!(asked.contains(&[4.0, 2.0, 6.0, 5.0]));
        // Not a model: nothing.
        assert!(bedrock(&serde_json::json!({}), &mut |r| (0, r)).is_none());
    }

    /// A square and a triangle of a Wavefront model, with their materials.
    #[test]
    fn wavefront() {
        let mtl = materials("newmtl wood\nmap_Kd mod:block/wood\nnewmtl glass\n  map_Kd #glass\n");
        assert_eq!((mtl["wood"].as_str(), mtl["glass"].as_str()), ("mod:block/wood", "#glass"));
        let text = "mtllib a.mtl\nv 0 1 0\nv 0 1 1\nv 1 1 1\nv 1 1 0\nvt 0 0\nvt 0 1\nvt 1 1\nvt 1 0\nusemtl wood\nf 1/1 2/2 3/3 4/4\nusemtl glass\nf -4/1 -3/2 -2/3\nf 1 2\nf 9/9 1/1 2/2\n";
        let mut used = Vec::new();
        let (faces, span) = obj(text, false, |m, r| {
            used.push(m.to_string());
            (1, r)
        })
        .unwrap();
        assert_eq!((faces.len(), used), (2, vec!["wood".to_string(), "glass".to_string()]));
        assert_eq!((faces[0].edge, faces[0].light, faces[0].quad.at(2), faces[0].quad.uv(2)), (Some(0), 0, [16.0, 16.0, 16.0], [16.0, 16.0]));
        assert_eq!(span, [[0.0, 1.0, 0.0], [1.0, 1.0, 1.0]]);
        assert!(obj("", false, |_, r| (0, r)).is_none());
    }
}
