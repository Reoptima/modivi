//! The shapes of the game's mobs: boxes hung on each other, as the game's own code makes them (`java.rs` runs it). They are told
//! apart by what they hold, not by their names: before 26.1 the game's names are a jumble.

use super::java::{Java, Obj, V};
use crate::game::jar::{Jar, entry};
use std::collections::HashMap;
use std::rc::Rc;

/// A box: where it starts and its size (sixteenths of a block), how much it is blown up, where it is on the skin, whether
/// mirrored, which of its sides are there (down, up, north, south, west, east).
#[derive(Clone, Debug, PartialEq)]
pub struct Cube {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub grow: [f32; 3],
    pub uv: [f32; 2],
    pub scale: [f32; 2],
    pub mirror: bool,
    pub sides: [bool; 6],
}

/// A part: its name, where it hangs and how it is turned (x, y, z; turns round x, y, z; scales), its boxes, the parts on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub name: String,
    pub pose: [f32; 9],
    pub cubes: Vec<Cube>,
    pub parts: Vec<Part>,
}

/// A mob's layer: its parts and its skin's size.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub root: Part,
    pub skin: [f32; 2],
}

/// All the layers the game knows, by "cow#main".
pub type Shapes = HashMap<String, Shape>;

const LISTED: &str = "net/minecraft/client/model/geom/LayerDefinitions";
const MAP: &str = "()Ljava/util/Map;";

/// The shapes of the game whose jar it is.
pub fn read(jar: &mut Jar) -> Shapes {
    let class = if entry(jar, &format!("{LISTED}.class")).is_some() { LISTED.to_string() } else { jumbled(jar).unwrap_or_default() };
    let mut java = Java::new(|name: &str| entry(jar, &format!("{name}.class")));
    let mut out = Shapes::new();
    let mut left = ALL;
    for m in java.makers(&class, MAP) {
        let whole = java.run(&class, &m, MAP);
        let mut lists: Vec<Vec<(V, V)>> = vec![whole.map()];
        // Where its end did not run, what it had put in.
        lists.extend(java.built.iter().map(|b| V::Obj(b.clone()).map()));
        for (k, v) in lists.into_iter().max_by_key(Vec::len).unwrap_or_default() {
            if let (Some(name), Some(shape)) = (place(&k), shape(&v, &mut left)) {
                out.insert(name, shape);
            }
        }
    }
    out
}

/// The class that lists the layers, where names are a jumble: the one with a long method that gives a map and takes nothing.
fn jumbled(jar: &mut Jar) -> Option<String> {
    let names: Vec<String> = jar.file_names().flatten().filter(|n| n.ends_with(".class") && !n.contains('/')).map(|n| n.trim_end_matches(".class").to_string()).collect();
    let mut best = (2000, None);
    for n in names {
        let Some(data) = entry(jar, &format!("{n}.class")) else { continue };
        // Looked at closely only where it can be.
        if !data.windows(MAP.len()).any(|w| w == MAP.as_bytes()) {
            continue;
        }
        let len = super::java::longest(&data, MAP);
        if len > best.0 {
            best = (len, Some(n));
        }
    }
    best.1
}

/// What an object holds: none of those that shapes are made of has many.
fn fields(o: &Rc<Obj>) -> Vec<V> {
    o.fields.borrow().iter().take(64).map(|f| f.1.clone()).collect()
}

fn floats(v: &V) -> Vec<f32> {
    v.obj().map_or(Vec::new(), |o| fields(o).iter().map_while(|f| if let V::Float(n) = f { Some(*n) } else { None }).collect())
}

/// The boxes and parts of all the game's shapes at most, and of one.
const ALL: usize = 400_000;
pub const ONE: usize = 20_000;

/// "cow#main" of a layer's place: an id (its space and path) and the layer's name.
fn place(v: &V) -> Option<String> {
    let f = fields(v.obj()?);
    let layer = f.iter().find_map(V::text)?.to_string();
    let id: Vec<V> = f.iter().find_map(V::obj).map(fields)?;
    let words: Vec<&str> = id.iter().filter_map(V::text).collect();
    let [space, path] = words[..] else { return None };
    Some(if space == "minecraft" { format!("{path}#{layer}") } else { format!("{space}:{path}#{layer}") })
}

/// `left`: how many boxes and parts there may be yet.
pub fn shape(v: &V, left: &mut usize) -> Option<Shape> {
    let f = fields(v.obj()?);
    let mut objects = f.iter().filter_map(V::obj);
    let (mesh, skin) = (objects.next()?, objects.next()?);
    let size: Vec<f32> = fields(skin).iter().filter_map(|n| if let V::Int(n) = n { Some(*n as f32) } else { None }).collect();
    let [w, h] = size[..] else { return None };
    let root = part("root", fields(mesh).iter().find(|f| f.obj().is_some())?, 0, left)?;
    Some(Shape { root, skin: [w, h] })
}

fn part(name: &str, v: &V, depth: usize, left: &mut usize) -> Option<Part> {
    *left = left.checked_sub(1)?;
    if depth > 24 {
        return None;
    }
    let mut p = Part { name: name.to_string(), pose: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0], ..Default::default() };
    for f in fields(v.obj()?) {
        let n = floats(&f);
        if n.len() >= 6 {
            for (to, n) in p.pose.iter_mut().zip(n) {
                *to = n;
            }
            continue;
        }
        let (cubes, parts) = (f.list(), f.map());
        *left = left.checked_sub(cubes.len() + parts.len())?;
        p.cubes.extend(cubes.iter().filter_map(cube));
        p.parts.extend(parts.iter().filter_map(|(k, v)| part(k.text()?, v, depth + 1, left)));
    }
    Some(p)
}

fn cube(v: &V) -> Option<Cube> {
    let mut c = Cube { at: [0.0; 3], size: [0.0; 3], grow: [0.0; 3], uv: [0.0; 2], scale: [1.0; 2], mirror: false, sides: [true; 6] };
    let (mut boxes, mut pairs) = (0, 0);
    for f in fields(v.obj()?) {
        let n = floats(&f);
        let shown = f.list();
        if let V::Int(n) = f {
            c.mirror = n != 0;
        } else if let [x, y, z] = n[..] {
            // Its start, its size, how much it is blown up: in this order.
            if let Some(to) = [&mut c.at, &mut c.size, &mut c.grow].into_iter().nth(boxes) {
                *to = [x, y, z];
            }
            boxes += 1;
        } else if let [u, v] = n[..] {
            *(if pairs == 0 { &mut c.uv } else { &mut c.scale }) = [u, v];
            pairs += 1;
        } else if !shown.is_empty() {
            c.sides = [false; 6];
            for s in shown {
                let name = s.obj().and_then(|o| o.field("name")).and_then(|n| n.text().map(str::to_lowercase)).unwrap_or_default();
                match ["down", "up", "north", "south", "west", "east"].iter().position(|d| *d == name) {
                    Some(k) => c.sides[k] = true,
                    None => {
                        c.sides = [true; 6]; // not known which
                        break;
                    }
                }
            }
        }
    }
    (boxes >= 2).then_some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::mob::java::Data;
    use std::cell::RefCell;

    /// A part that is its own part: no more of it than one shape may have.
    #[test]
    fn its_own_part() {
        let obj = |fields: Vec<V>, data: Data| Rc::new(Obj { class: "T".into(), fields: RefCell::new(fields.into_iter().enumerate().map(|(k, v)| (Rc::from(format!("{k}")), v)).collect()), data: RefCell::new(data) });
        let map = obj(Vec::new(), Data::None);
        let root = obj(vec![V::Obj(map.clone())], Data::None);
        *map.data.borrow_mut() = Data::Map((0..9).map(|k| (V::Str(format!("{k}").into()), V::Obj(root.clone()))).collect());
        let (mesh, skin) = (obj(vec![V::Obj(root.clone())], Data::None), obj(vec![V::Int(64), V::Int(64)], Data::None));
        let layer = V::Obj(obj(vec![V::Obj(mesh), V::Obj(skin)], Data::None));
        let mut left = ONE;
        shape(&layer, &mut left);
        assert!(left < 20, "{left}");
        *map.data.borrow_mut() = Data::None; // not to hold itself
    }

    /// The real game's mobs, where its jar is on this computer (`MODIVI_JAR`).
    #[test]
    #[ignore]
    fn the_games_own() {
        let path = std::env::var("MODIVI_JAR").unwrap();
        let t = std::time::Instant::now();
        let mut jar = crate::game::jar::open_jar(std::path::Path::new(&path)).unwrap();
        let s = read(&mut jar);
        println!("{} layers in {:?}", s.len(), t.elapsed());
        let mut names: Vec<_> = s.keys().filter(|k| k.ends_with("#main")).cloned().collect();
        names.sort();
        println!("{}", names.join(" "));
        fn count(p: &Part) -> usize {
            p.cubes.len() + p.parts.iter().map(count).sum::<usize>()
        }
        for n in ["cow#main", "villager#main", "armor_stand#main", "spider#main", "creeper#main", "sheep#main", "horse#main", "zombie#main"] {
            println!("{n}: {:?}", s.get(n).map(|s| (count(&s.root), s.skin, s.root.parts.iter().map(|p| (p.name.clone(), p.pose, p.cubes.len())).collect::<Vec<_>>())));
        }
        println!("empty: {:?}", s.iter().filter(|(_, s)| count(&s.root) == 0).map(|(k, _)| k).collect::<Vec<_>>());
        println!("{:?}", s.get("cow#main").map(|s| &s.root.parts[0].cubes));
    }
}
