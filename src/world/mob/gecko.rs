//! The shapes of mods' mobs kept as files: "geo.json", as GeckoLib and Bedrock have them.

use super::place::M;
use serde_json::Value;

struct Bone {
    name: String,
    parent: Option<usize>,
    pivot: [f32; 3],
    turn: [f32; 3],
    cubes: Vec<Cube>,
}

struct Cube {
    at: [f32; 3],
    size: [f32; 3],
    grow: f32,
    pivot: [f32; 3],
    turn: [f32; 3],
    uv: [Option<[f32; 4]>; 6], // north, south, east, west, up, down: where and how big
}

pub struct Geo {
    pub skin: [f32; 2],
    bones: Vec<Bone>,
}

/// A side: its corner, the ways right and down, its place on the skin.
pub struct Face {
    pub o: [f32; 3],
    pub u: [f32; 3],
    pub v: [f32; 3],
    pub at: [f32; 2],
    pub size: [f32; 2],
}

fn three(v: &Value) -> [f32; 3] {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap_or(0.0) as f32)
}

impl Geo {
    pub fn parse(b: &[u8]) -> Option<Geo> {
        let j: Value = serde_json::from_slice(b).ok()?;
        let g = &j["minecraft:geometry"][0];
        let d = &g["description"];
        let size = |k: &str| d[k].as_f64().filter(|v| *v > 0.0).unwrap_or(64.0) as f32;
        let list = g["bones"].as_array()?;
        if list.len() > 2000 || list.iter().map(|b| b["cubes"].as_array().map_or(0, Vec::len)).sum::<usize>() > 5000 {
            return None; // no mob has so many
        }
        let names: Vec<&str> = list.iter().map(|b| b["name"].as_str().unwrap_or_default()).collect();
        let bones = list.iter().enumerate().map(|(n, b)| Bone {
            name: names[n].to_string(),
            parent: b["parent"].as_str().and_then(|p| names.iter().position(|x| *x == p)).filter(|p| *p != n),
            pivot: three(&b["pivot"]),
            turn: three(&b["rotation"]),
            cubes: b["cubes"].as_array().into_iter().flatten().map(|c| {
                let size = three(&c["size"]);
                let [w, h, d] = size.map(f32::floor);
                let uv = match &c["uv"] {
                    Value::Array(a) => {
                        let (u, v) = (a.first().and_then(Value::as_f64).unwrap_or(0.0) as f32, a.get(1).and_then(Value::as_f64).unwrap_or(0.0) as f32);
                        let mirror = c["mirror"].as_bool().or(b["mirror"].as_bool()).unwrap_or(false);
                        let all = [[u + d, v + d, w, h], [u + d + w + d, v + d, w, h], [u, v + d, d, h], [u + d + w, v + d, d, h], [u + d, v, w, d], [u + d + w, v + d, w, -d]];
                        let mut all = all.map(|[x, y, w, h]| if mirror { [x + w, y, -w, h] } else { [x, y, w, h] });
                        if mirror {
                            all.swap(2, 3);
                        }
                        all.map(Some)
                    }
                    f => ["north", "south", "east", "west", "up", "down"].map(|s| {
                        let (at, size) = (f[s]["uv"].as_array()?, f[s]["uv_size"].as_array()?);
                        let n = |a: &[Value], k: usize| a.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
                        Some([n(at, 0), n(at, 1), n(size, 0), n(size, 1)])
                    }),
                };
                Cube { at: three(&c["origin"]), size, grow: c["inflate"].as_f64().unwrap_or(0.0) as f32, pivot: if c["pivot"].is_array() { three(&c["pivot"]) } else { three(&b["pivot"]) }, turn: three(&c["rotation"]), uv }
            }).collect(),
        }).collect();
        Some(Geo { skin: [size("texture_width"), size("texture_height")], bones })
    }

    /// Turned round a point, as GeckoLib does it (its x goes the other way).
    fn round(m: &M, pivot: [f32; 3], turn: [f32; 3]) -> M {
        let p = [-pivot[0], pivot[1], pivot[2]];
        let r = turn.map(f32::to_radians);
        m.moved(p).turned(2, r[2]).turned(1, -r[1]).turned(0, -r[0]).moved(p.map(|v| -v))
    }

    /// A bone and those it hangs on, up to the first.
    fn chain<'a>(&'a self, b: &'a Bone) -> Vec<&'a Bone> {
        let mut chain = vec![b];
        while let Some(p) = chain.last().and_then(|b| b.parent).filter(|_| chain.len() < 64) {
            chain.push(&self.bones[p]);
        }
        chain
    }

    /// Where what bone `name` hangs on turns, as the game's own shapes have it (they stand on their heads, 24 sixteenths tall).
    pub fn hangs(&self, name: &str) -> Option<[f32; 3]> {
        let b = self.bones.iter().find(|b| b.name == name)?;
        let [x, y, z] = self.chain(b).last()?.pivot;
        Some([x, 24.0 - y, z])
    }

    /// The sides at `m` (its blocks): all of the mob's that stands there, or those of bone `of` and what hangs on it.
    pub fn faces(&self, m: &M, of: Option<&str>) -> Vec<Face> {
        let m = m.scaled([1.0 / 16.0; 3]);
        let mut out = Vec::new();
        for b in &self.bones {
            let chain = self.chain(b);
            if of.is_some_and(|of| !chain.iter().any(|b| b.name == of)) {
                continue;
            }
            // Its parents first.
            let m = chain.iter().rev().fold(m, |m, b| Self::round(&m, b.pivot, b.turn));
            for c in &b.cubes {
                let m = Self::round(&m, c.pivot, c.turn);
                let lo = [-(c.at[0] + c.size[0]) - c.grow, c.at[1] - c.grow, c.at[2] - c.grow];
                let hi = [-c.at[0] + c.grow, c.at[1] + c.size[1] + c.grow, c.at[2] + c.size[2] + c.grow];
                let ([x0, y0, z0], [x1, y1, z1]) = (lo, hi);
                let sides = [
                    ([x1, y1, z0], [x0, y1, z0], [x1, y0, z0]),
                    ([x0, y1, z1], [x1, y1, z1], [x0, y0, z1]),
                    ([x1, y1, z1], [x1, y1, z0], [x1, y0, z1]),
                    ([x0, y1, z0], [x0, y1, z1], [x0, y0, z0]),
                    ([x1, y1, z1], [x0, y1, z1], [x1, y1, z0]),
                    ([x1, y0, z0], [x0, y0, z0], [x1, y0, z1]),
                ];
                for (k, (o, r, d)) in sides.into_iter().enumerate() {
                    let Some([u, v, w, h]) = c.uv[k] else { continue };
                    let o = m.point(o);
                    let way = |p: [f32; 3]| {
                        let p = m.point(p);
                        [0, 1, 2].map(|k| p[k] - o[k])
                    };
                    out.push(Face { o, u: way(r), v: way(d), at: [u, v], size: [w, h] });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box() {
        let j = br#"{"minecraft:geometry":[{"description":{"texture_width":32,"texture_height":32},"bones":[
            {"name":"root","pivot":[0,0,0]},
            {"name":"body","parent":"root","pivot":[0,8,0],"rotation":[0,0,0],"cubes":[{"origin":[-2,4,-3],"size":[4,5,6],"uv":[0,0]}]}]}]}"#;
        let g = Geo::parse(j).unwrap();
        let f = g.faces(&M::at([0.0; 3]), None);
        assert_eq!((f.len(), g.skin), (6, [32.0, 32.0]));
        // The north side: 4 by 5 pixels, at the skin's (6, 6); its top at 9 sixteenths.
        assert_eq!((f[0].at, f[0].size, f[0].o), ([6.0, 6.0], [4.0, 5.0], [2.0 / 16.0, 9.0 / 16.0, -3.0 / 16.0]));
    }
}
