//! Things the game draws by its code, not by a block model, whose pictures are too big or oddly made for `model::thing`:
//! banners, hanging signs, a dragon's head, a conduit, a decorated pot, a copper golem's statue, a shield. Their boxes are the game's own
//! (`BannerModel`, `DragonHeadModel`, …), written as a block model's elements.

use super::model::Point;
use serde_json::{Value, json};

/// Such a thing: its boxes, its textures (each by the names it has had), how many quarter turns it stands at, the colour of its
/// tinted sides, whether one walks into it.
pub struct Thing {
    pub boxes: Vec<Value>,
    pub textures: Vec<Vec<String>>,
    pub y: u8,
    pub tint: Option<[u8; 3]>,
    pub solid: bool,
}

/// What a thing's boxes are made with: where a point of the game's model (its y goes down) is in the block, the size of the
/// picture, which of the textures it is.
struct Maker<'a> {
    place: &'a dyn Fn(Point) -> Point,
    image: [f32; 2],
    texture: usize,
    turn: f32, // degrees about the block's middle, over the quarter turns
}

impl Maker<'_> {
    /// A box of the game's model: where its part of the picture begins, its lowest corner and size. Its front looks south,
    /// as `place` turns the model over about x.
    fn part(&self, tex: [f32; 2], at: Point, size: Point, tinted: bool) -> Value {
        let (a, b) = ((self.place)(at), (self.place)([0, 1, 2].map(|k| at[k] + size[k])));
        let from = [0, 1, 2].map(|k| a[k].min(b[k]));
        let to = [0, 1, 2].map(|k| a[k].max(b[k]));
        let ([u, v], [w, h, d]) = (tex, size);
        let side = |l: f32, t: f32, r: f32, b: f32| {
            let [kx, ky] = self.image.map(|s| 16.0 / s);
            let mut f = json!({"uv": [l * kx, t * ky, r * kx, b * ky], "texture": format!("#{}", self.texture)});
            if tinted {
                f["tintindex"] = json!(0);
            }
            f
        };
        let mut out = json!({
            "from": from,
            "to": to,
            "faces": {
                "up": side(u + d, v, u + d + w, v + d),
                "down": side(u + d + w, v, u + d + w * 2.0, v + d),
                "west": side(u, v + d, u + d, v + d + h),
                "south": side(u + d, v + d, u + d + w, v + d + h),
                "east": side(u + d + w, v + d, u + d * 2.0 + w, v + d + h),
                "north": side(u + d * 2.0 + w, v + d, u + (d + w) * 2.0, v + d + h),
            },
        });
        if self.turn != 0.0 {
            out["rotation"] = json!({"origin": [8.0, 8.0, 8.0], "axis": "y", "angle": self.turn});
        }
        out
    }
}

/// The quarter turns from south to where a thing on a wall looks.
fn facing(f: &str) -> u8 {
    match f {
        "south" => 0,
        "west" => 1,
        "east" => 3,
        _ => 2,
    }
}

/// How a standing thing is turned: the quarters, and the rest in degrees.
fn standing(rotation: &str) -> (u8, f32) {
    let r: u8 = rotation.parse().unwrap_or(0);
    (r / 4 % 4, -22.5 * (r % 4) as f32)
}

/// The dye a block is named by ("light_blue_banner").
pub fn dye(name: &str) -> [u8; 3] {
    match name {
        "orange" => [0xF9, 0x80, 0x1D],
        "magenta" => [0xC7, 0x4E, 0xBD],
        "light_blue" => [0x3A, 0xB3, 0xDA],
        "yellow" => [0xFE, 0xD8, 0x3D],
        "lime" => [0x80, 0xC7, 0x1F],
        "pink" => [0xF3, 0x8B, 0xAA],
        "gray" => [0x47, 0x4F, 0x52],
        "light_gray" => [0x9D, 0x9D, 0x97],
        "cyan" => [0x16, 0x9C, 0x9C],
        "purple" => [0x89, 0x32, 0xB8],
        "blue" => [0x3C, 0x44, 0xAA],
        "brown" => [0x83, 0x54, 0x32],
        "green" => [0x5E, 0x7C, 0x16],
        "red" => [0xB0, 0x2E, 0x26],
        "black" => [0x1D, 0x1D, 0x21],
        _ => [0xF9, 0xFF, 0xFE],
    }
}

/// The thing `path` of `ns` in state `prop`; None: not one of these (all but hanging signs are the game's).
pub fn of<'a>(ns: &str, path: &str, prop: &dyn Fn(&str) -> &'a str) -> Option<Thing> {
    let names = |all: &[&str]| all.iter().map(|n| format!("minecraft:entity/{n}")).collect::<Vec<_>>();
    if let Some(of) = path.strip_suffix("_hanging_sign") {
        let wall = of.ends_with("_wall");
        let wood = of.trim_end_matches("_wall");
        let (y, turn) = if wall { (facing(prop("facing")), 0.0) } else { standing(prop("rotation")) };
        let place = |[x, y, z]: Point| [8.0 + x, 10.0 - y, 8.0 - z];
        let m = Maker { place: &place, image: [64.0, 32.0], texture: 0, turn };
        let mut boxes = vec![m.part([0.0, 12.0], [-7.0, 0.0, -1.0], [14.0, 10.0, 2.0], false)];
        if wall {
            boxes.push(m.part([0.0, 0.0], [-8.0, -6.0, -2.0], [16.0, 2.0, 4.0], false));
        }
        if prop("attached") == "true" {
            boxes.push(m.part([14.0, 6.0], [-6.0, -6.0, 0.0], [12.0, 6.0, 0.0], false));
        } else {
            // Each of the two chains is two strips crossed; seen from the front they are as wide.
            for x in [-6.5, 3.5] {
                boxes.push(m.part([0.0, 6.0], [x, -6.0, 0.0], [3.0, 6.0, 0.0], false));
            }
        }
        return Some(Thing { boxes, textures: vec![vec![format!("{ns}:entity/signs/hanging/{wood}")]], y, tint: None, solid: false });
    }
    if ns != "minecraft" {
        return None;
    }
    if let Some(of) = path.strip_suffix("_banner") {
        let wall = of.ends_with("_wall");
        let (y, turn) = if wall { (facing(prop("facing")), 0.0) } else { standing(prop("rotation")) };
        let place = |[x, y, z]: Point| [8.0 + x / 1.5, -y / 1.5, 8.0 - z / 1.5];
        let m = Maker { place: &place, image: [64.0, 64.0], texture: 0, turn };
        let (bar, flag) = if wall { ([-10.0, -20.5, 9.5], [-10.0, -20.5, 8.5]) } else { ([-10.0, -44.0, -1.0], [-10.0, -44.0, -2.0]) };
        let mut boxes = vec![m.part([0.0, 42.0], bar, [20.0, 2.0, 2.0], false), m.part([0.0, 0.0], flag, [20.0, 40.0, 1.0], true)];
        if !wall {
            boxes.push(m.part([44.0, 0.0], [-1.0, -42.0, -1.0], [2.0, 42.0, 2.0], false));
        }
        return Some(Thing { boxes, textures: vec![names(&["banner/banner_base", "banner_base"])], y, tint: Some(dye(of.trim_end_matches("_wall"))), solid: false });
    }
    match path {
        "dragon_head" | "dragon_wall_head" => {
            let wall = path == "dragon_wall_head";
            // Standing, a head looks north by its first turn; on a wall it hangs a quarter up.
            let (y, turn) = if wall { (facing(prop("facing")), 0.0) } else { standing(prop("rotation")) };
            let y = if wall { y } else { (y + 2) % 4 };
            let (up, back) = if wall { (4.0, 4.0) } else { (0.0, 0.0) };
            let place = |[x, y, z]: Point| [8.0 + x * 0.75, up - (y * 0.75 - 7.987), 8.0 - back - z * 0.75];
            let m = Maker { place: &place, image: [256.0, 256.0], texture: 0, turn };
            let boxes = vec![
                m.part([176.0, 44.0], [-6.0, -1.0, -24.0], [12.0, 5.0, 16.0], false),
                m.part([112.0, 30.0], [-8.0, -8.0, -10.0], [16.0, 16.0, 16.0], false),
                m.part([0.0, 0.0], [-5.0, -12.0, -4.0], [2.0, 4.0, 6.0], false),
                m.part([0.0, 0.0], [3.0, -12.0, -4.0], [2.0, 4.0, 6.0], false),
                m.part([112.0, 0.0], [-5.0, -3.0, -22.0], [2.0, 2.0, 4.0], false),
                m.part([112.0, 0.0], [3.0, -3.0, -22.0], [2.0, 2.0, 4.0], false),
                m.part([176.0, 65.0], [-6.0, 4.0, -24.0], [12.0, 4.0, 16.0], false),
            ];
            Some(Thing { boxes, textures: vec![names(&["enderdragon/dragon"])], y, tint: None, solid: true })
        }
        "conduit" => {
            let place = |[x, y, z]: Point| [8.0 + x, 8.0 - y, 8.0 - z];
            let m = Maker { place: &place, image: [32.0, 16.0], texture: 0, turn: 0.0 };
            Some(Thing { boxes: vec![m.part([0.0, 0.0], [-3.0; 3], [6.0; 3], false)], textures: vec![names(&["conduit/base"])], y: 0, tint: None, solid: true })
        }
        "decorated_pot" => {
            let place = |[x, y, z]: Point| [x, 37.0 - y, 16.0 - z];
            let m = Maker { place: &place, image: [32.0, 32.0], texture: 0, turn: 0.0 };
            let wall = json!({"uv": [1, 0, 15, 16], "texture": "#1"});
            let body = json!({"from": [1, 0, 1], "to": [15, 16, 15], "faces": {
                "north": wall, "south": wall, "west": wall, "east": wall,
                "up": {"uv": [0, 6.5, 7, 13.5], "texture": "#0"}, "down": {"uv": [7, 6.5, 14, 13.5], "texture": "#0"},
            }});
            let boxes = vec![body, m.part([0.0, 5.0], [5.0, 20.0, 5.0], [6.0, 1.0, 6.0], false), m.part([0.0, 0.0], [4.0, 17.0, 4.0], [8.0, 3.0, 8.0], false)];
            Some(Thing { boxes, textures: vec![names(&["decorated_pot/decorated_pot_base"]), names(&["decorated_pot/decorated_pot_side"])], y: 0, tint: None, solid: true })
        }
        p if p.ends_with("copper_golem_statue") => {
            let worn = ["exposed", "weathered", "oxidized"].iter().find(|w| p.contains(*w)).map_or(String::new(), |w| format!("_{w}"));
            let place = |[x, y, z]: Point| [8.0 + x, -y, 8.0 - z];
            let m = Maker { place: &place, image: [64.0, 64.0], texture: 0, turn: 0.0 };
            let boxes = [
                ([0.0, 15.0], [-4.0, -11.0, -3.0], [8.0, 6.0, 6.0]),
                ([0.0, 0.0], [-4.0, -16.0, -5.0], [8.0, 5.0, 10.0]),
                ([56.0, 0.0], [-1.0, -13.0, -6.0], [2.0, 3.0, 2.0]),
                ([37.0, 8.0], [-1.0, -20.0, -1.0], [2.0, 4.0, 2.0]),
                ([37.0, 0.0], [-2.0, -24.0, -2.0], [4.0, 4.0, 4.0]),
                ([36.0, 16.0], [-7.0, -12.0, -2.0], [3.0, 10.0, 4.0]),
                ([50.0, 16.0], [4.0, -12.0, -2.0], [3.0, 10.0, 4.0]),
                ([0.0, 27.0], [-4.0, -5.0, -2.0], [4.0, 5.0, 4.0]),
                ([16.0, 27.0], [0.0, -5.0, -2.0], [4.0, 5.0, 4.0]),
            ];
            let boxes = boxes.map(|(tex, at, size)| m.part(tex, at, size, false)).to_vec();
            Some(Thing { boxes, textures: vec![names(&[&format!("copper_golem/copper_golem{worn}")])], y: facing(prop("facing")), tint: None, solid: true })
        }
        _ => None,
    }
}

/// A shield, as it lies in a slot.
pub fn shield() -> Thing {
    let place = |[x, y, z]: Point| [x, -y, -z];
    let m = Maker { place: &place, image: [64.0, 64.0], texture: 0, turn: 0.0 };
    let boxes = vec![m.part([0.0, 0.0], [-6.0, -11.0, -2.0], [12.0, 22.0, 1.0], false), m.part([26.0, 0.0], [-1.0, -3.0, -1.0], [2.0, 6.0, 6.0], false)];
    let names = ["shield/shield_base_nopattern", "shield_base_nopattern"].map(|n| format!("minecraft:entity/{n}"));
    Thing { boxes, textures: vec![names.to_vec()], y: 0, tint: None, solid: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A banner stands on its pole, its cloth in front of it to the south, by its dye; on a wall its bar is against it.
    #[test]
    fn banners_and_others() {
        let none = |_: &str| "";
        let b = of("minecraft", "light_blue_banner", &none).unwrap();
        let end = |v: &Value, k: &str, i: usize| v[k][i].as_f64().unwrap();
        assert_eq!((b.boxes.len(), b.y, b.tint), (3, 0, Some([0x3A, 0xB3, 0xDA])));
        assert!((end(&b.boxes[2], "to", 1) - 28.0).abs() < 1e-3 && end(&b.boxes[2], "from", 1) == 0.0, "the pole, 42 of its own at two thirds");
        assert!(end(&b.boxes[1], "from", 2) > 8.0 && b.boxes[1]["faces"]["south"]["tintindex"] == 0);
        let turned = of("minecraft", "red_banner", &|k| if k == "rotation" { "5" } else { "" }).unwrap();
        assert_eq!((turned.y, turned.boxes[0]["rotation"]["angle"].as_f64()), (1, Some(-22.5)));
        let w = of("minecraft", "white_wall_banner", &|k| if k == "facing" { "east" } else { "" }).unwrap();
        assert!((w.y, w.boxes.len()) == (3, 2) && end(&w.boxes[0], "from", 2) < 0.5);
        assert_eq!(of("minecraft", "dragon_wall_head", &|_| "north").unwrap().y, 2);
        assert!(of("minecraft", "waxed_exposed_copper_golem_statue", &none).unwrap().textures[0][0].ends_with("_exposed"));
        let sign = of("m", "plum_wall_hanging_sign", &|k| if k == "facing" { "south" } else { "" }).unwrap();
        assert_eq!((sign.boxes.len(), sign.textures[0][0].as_str()), (4, "m:entity/signs/hanging/plum"));
        assert!(end(&sign.boxes[1], "to", 1) == 16.0 && of("m", "red_banner", &none).is_none());
        assert!(of("minecraft", "stone", &none).is_none() && of("minecraft", "conduit", &none).is_some() && of("minecraft", "decorated_pot", &none).is_some());
    }
}
