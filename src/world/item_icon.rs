//! The pictures of things, as they lie in the game's slots: a flat thing's layers one over another, a block's model seen
//! from a corner, drawn here pixel by pixel (no graphics card: they are made in the background, a few dozen at a time).

use super::draw::{FOLIAGE, GRASS, Tint};
use super::model::{self, Face, Point, Quad};
use super::stack::Stack;
use super::textures::{Pictures, Shape, TILE};
use serde_json::Value;

/// A picture's side in pixels: three for each of a texture's sixteen.
pub const SIDE: usize = 48;

/// How a model is turned, moved and sized in a slot ("display", "gui"), as the game's blocks have it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    turn: Point,
    by: Point,
    scale: Point,
}

const BLOCK: Slot = Slot { turn: [30.0, 225.0, 0.0], by: [0.0; 3], scale: [0.625; 3] };

/// No more boxes of a model are drawn.
const MOST: usize = 1000;

/// How bright each side of a model is in a slot: lit from above and the left.
const LIT: [f32; 6] = [1.0, 0.5, 0.6, 0.6, 0.8, 0.8];

/// What makes a thing's picture another: what it is, its dye, its potion, a look of its own.
pub fn key(s: &Stack) -> String {
    format!("{}|{:?}|{:?}|{:?}", s.id, s.dye, s.potion, s.model)
}

/// A thing's picture, `SIDE` × `SIDE` RGBA; None where its files are not found (or the game draws it by code).
pub fn icon(p: &mut Pictures, s: &Stack) -> Option<Vec<u8>> {
    let path = s.id.rsplit(':').next().unwrap_or(&s.id).to_string();
    let mut models = s.model.as_ref().map(|m| p.item_models(m)).unwrap_or_default();
    if models.is_empty() {
        models = p.item_models(&s.id);
    }
    let mut faces = Vec::new();
    let mut lies = None;
    for (n, (model, by)) in models.iter().enumerate() {
        let (textures, elements, ids) = p.chain(model);
        if n == 0 {
            lies = slot(p, &ids);
        }
        for e in elements.as_ref().and_then(Value::as_array).into_iter().flatten().take(MOST) {
            if faces.len() > MOST * 6 {
                break;
            }
            faces.extend(model::boxed(e, (0, 0, false), |t, part| p.named_piece(&textures, t, part, true)).faces.into_iter().map(|f| moved(f, *by)));
        }
    }
    if !faces.is_empty() {
        return Some(render(p, &faces, lies.unwrap_or(BLOCK), tint(&s.id, s, 0)));
    }
    if let Some((model, _)) = models.first() {
        let (textures, _, _) = p.chain(model);
        let mut out: Option<Vec<u8>> = None;
        for n in 0..5 {
            let Some(id) = super::textures::resolve(&textures, &format!("#layer{n}")) else { break };
            let Some(layer) = p.picture(&id) else { continue };
            let by = tint(&s.id, s, n);
            lay(out.get_or_insert_with(|| vec![0; SIDE * SIDE * 4]), p.tile(layer), by);
        }
        if out.is_some() {
            return out;
        }
    }
    if s.id == "minecraft:shield"
        && let Some(Shape::Model(faces)) = p.drawn(&super::entity::shield()).map(|b| b.shape)
    {
        return Some(render(p, &faces, lies.unwrap_or(BLOCK), [255; 3]));
    }
    // No model of its own: its block's, looking at one as the game has it in a slot.
    let state = match &path {
        _ if lies.is_none() => "",
        p if p.ends_with("chest") || p.ends_with("statue") => "facing=south",
        p if p.ends_with("_head") || p.ends_with("_skull") => "rotation=8",
        _ => "",
    };
    let block = p.block(&s.id, state);
    let by = match block.tint {
        Some(Tint::Fixed(c)) => c,
        _ => tint(&s.id, s, 0),
    };
    let faces = match block.shape {
        Shape::Model(f) => f,
        Shape::Cube { sides, tinted, turns, bounds } => cube(sides, tinted, turns, bounds),
        Shape::Plant(l) => {
            let mut out = vec![0; SIDE * SIDE * 4];
            lay(&mut out, p.tile(l), if block.tint.is_some() { GRASS } else { [255; 3] });
            return Some(out);
        }
        _ => return None,
    };
    (faces.iter().any(|f| f.layer != 0)).then(|| render(p, &faces, lies.unwrap_or(BLOCK), by))
}

/// A face moved by so many blocks.
fn moved(f: Face, by: [f32; 3]) -> Face {
    if by == [0.0; 3] {
        return f;
    }
    let at = [0, 1, 2, 3].map(|i| {
        let p = f.quad.at(i);
        [0, 1, 2].map(|k| p[k] + by[k] * 16.0)
    });
    Face { quad: Quad::new(at, [0, 1, 2, 3].map(|i| f.quad.uv(i))), ..f }
}

/// The outline of an empty slot: the first of these textures there is, white by how solid it is. Some mods paint the
/// slot's own grey under the drawing (Spell Engine), which made a white square of it: that colour is left out.
pub fn outline(p: &mut Pictures, ids: &[String]) -> Option<Vec<u8>> {
    let layer = ids.iter().find_map(|id| p.picture(id))?;
    let mut out = vec![0; SIDE * SIDE * 4];
    lay(&mut out, p.tile(layer), [255; 3]);
    let all = out.as_chunks_mut::<4>().0;
    if all.iter().all(|px| px[3] == 255) {
        let mut colours: Vec<([u8; 4], usize)> = Vec::new();
        for px in all.iter() {
            match colours.iter_mut().find(|c| c.0 == *px) {
                Some(c) => c.1 += 1,
                None => colours.push((*px, 1)),
            }
        }
        let ground = colours.iter().max_by_key(|c| c.1).map(|c| c.0);
        all.iter_mut().filter(|px| Some(**px) == ground).for_each(|px| px[3] = 0);
    }
    for px in all {
        px[..3].fill(255);
    }
    Some(out)
}

/// What colours a thing's layer `n`: the game's own rules (leather by its dye, a potion by what it does).
fn tint(id: &str, s: &Stack, n: usize) -> [u8; 3] {
    let path = id.rsplit(':').next().unwrap_or(id);
    let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
    match path {
        p if p.starts_with("leather_") && n == 0 => rgb(s.dye.unwrap_or(0xA0_65_40)),
        "wolf_armor" if n == 1 => s.dye.map_or([255; 3], rgb),
        "potion" | "splash_potion" | "lingering_potion" | "tipped_arrow" if n == 0 => rgb(potion(s.potion.as_deref())),
        "grass_block" | "short_grass" | "grass" | "fern" | "tall_grass" | "large_fern" | "bush" | "sugar_cane" => GRASS,
        "spruce_leaves" => [0x61, 0x99, 0x61],
        "birch_leaves" => [0x80, 0xA7, 0x55],
        "oak_leaves" | "jungle_leaves" | "acacia_leaves" | "dark_oak_leaves" | "mangrove_leaves" | "vine" => FOLIAGE,
        "lily_pad" => [0x20, 0x80, 0x30],
        _ => [255; 3],
    }
}

/// A potion's colour, by the effect it is named after.
fn potion(id: Option<&str>) -> u32 {
    let path = id.map_or("water", |i| i.rsplit(':').next().unwrap_or(i));
    match path.trim_start_matches("long_").trim_start_matches("strong_") {
        "healing" => 0xF8_24_23,
        "harming" => 0xA9_65_6A,
        "regeneration" => 0xCD_5C_AB,
        "swiftness" => 0x33_EB_FF,
        "slowness" => 0x8B_AF_E0,
        "strength" => 0xFF_C7_00,
        "weakness" => 0x48_4D_48,
        "poison" => 0x87_A3_63,
        "fire_resistance" => 0xFF_99_00,
        "night_vision" => 0xC2_FF_66,
        "invisibility" => 0xF6_F6_F6,
        "leaping" => 0xFD_FF_84,
        "water_breathing" => 0x98_DA_C0,
        "slow_falling" => 0xF3_CF_B9,
        "turtle_master" => 0x8D_82_E6,
        "luck" => 0x59_C1_06,
        _ => 0x38_5D_C6,
    }
}

/// How a model lies in a slot, by the nearest of `ids` (its file and its parents') that says so.
fn slot(p: &mut Pictures, ids: &[String]) -> Option<Slot> {
    ids.iter().find_map(|id| {
        let m = p.model(id)?;
        let gui = m["display"]["gui"].as_object()?;
        let three = |k: &str, or: f32| gui.get(k).map_or([or; 3], |v| [0, 1, 2].map(|i| v[i].as_f64().unwrap_or(or as f64) as f32));
        Some(Slot { turn: three("rotation", 0.0), by: three("translation", 0.0), scale: three("scale", 1.0) })
    })
}

/// A whole block's faces.
fn cube(sides: [Option<u16>; 6], tinted: [bool; 6], turns: [u8; 6], [low, high]: [u8; 2]) -> Vec<Face> {
    (0..6)
        .filter_map(|k| {
            let at = model::own_uv_corner(k, [0.0, low as f32, 0.0], [16.0, high as f32, 16.0]);
            let (top, bottom) = if k < 2 { (0.0, 16.0) } else { (16.0 - high as f32, 16.0 - low as f32) };
            let mut uv = [[0.0, top], [0.0, bottom], [16.0, bottom], [16.0, top]];
            uv.rotate_left(turns[k] as usize % 4);
            Some(Face { quad: Quad::new(at, uv), layer: sides[k]?, tinted: tinted[k], light: k as u8, edge: None })
        })
        .collect()
}

/// A flat picture over what is there, three pixels for each of its.
fn lay(out: &mut [u8], tile: &[u8], by: [u8; 3]) {
    for y in 0..SIDE {
        for x in 0..SIDE {
            let t = &tile[(y * TILE / SIDE * TILE + x * TILE / SIDE) * 4..][..4];
            if t[3] >= 16 {
                let o = &mut out[(y * SIDE + x) * 4..][..4];
                blend(o, [0, 1, 2].map(|k| (t[k] as u16 * by[k] as u16 / 255) as u8), t[3]);
            }
        }
    }
}

fn blend(o: &mut [u8], c: [u8; 3], a: u8) {
    let (a, b) = (a as u32, o[3] as u32 * (255 - a as u32) / 255);
    for k in 0..3 {
        o[k] = ((c[k] as u32 * a + o[k] as u32 * b) / (a + b).max(1)) as u8;
    }
    o[3] = (a + b) as u8;
}

/// A model's faces as they lie in a slot: the nearest pixel of each seen.
fn render(p: &Pictures, faces: &[Face], slot: Slot, by: [u8; 3]) -> Vec<u8> {
    let mut out = vec![0u8; SIDE * SIDE * 4];
    let mut near = vec![f32::NEG_INFINITY; SIDE * SIDE];
    let k = SIDE as f32 / 16.0;
    let put = |q: Point| -> Point {
        let mut v = [0, 1, 2].map(|a| (q[a] - 8.0) * slot.scale[a]);
        // About z, then y, then x, as the game turns it.
        for axis in [2, 1, 0] {
            let (s, c) = slot.turn[axis].to_radians().sin_cos();
            let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
            (v[i], v[j]) = (v[i] * c - v[j] * s, v[i] * s + v[j] * c);
        }
        [(v[0] + slot.by[0] + 8.0) * k, (8.0 - v[1] - slot.by[1]) * k, v[2]]
    };
    for f in faces {
        let at = [0, 1, 2, 3].map(|i| put(f.quad.at(i)));
        let uv = [0, 1, 2, 3].map(|i| f.quad.uv(i));
        let tile = p.tile(f.layer);
        let light = LIT[f.light as usize % 6];
        for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
            let area = (at[b][0] - at[a][0]) * (at[c][1] - at[a][1]) - (at[b][1] - at[a][1]) * (at[c][0] - at[a][0]);
            if area >= -1e-3 {
                continue; // edge on, or seen from behind (y goes down here)
            }
            let span = |n: usize| {
                let lo = [a, b, c].iter().map(|&i| at[i][n]).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize;
                let hi = [a, b, c].iter().map(|&i| at[i][n]).fold(f32::NEG_INFINITY, f32::max).ceil().clamp(0.0, SIDE as f32) as usize;
                lo..hi
            };
            for y in span(1) {
                for x in span(0) {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let w = |i: usize, j: usize| ((at[j][0] - at[i][0]) * (py - at[i][1]) - (at[j][1] - at[i][1]) * (px - at[i][0])) / area;
                    let (wa, wb) = (w(b, c), w(c, a));
                    let wc = 1.0 - wa - wb;
                    if wa < -1e-4 || wb < -1e-4 || wc < -1e-4 {
                        continue;
                    }
                    let mix = |v: [f32; 3]| v[0] * wa + v[1] * wb + v[2] * wc;
                    let z = mix([at[a][2], at[b][2], at[c][2]]);
                    let (u, v) = (mix([uv[a][0], uv[b][0], uv[c][0]]), mix([uv[a][1], uv[b][1], uv[c][1]]));
                    let texel = |t: f32| (t.rem_euclid(16.0) as usize).min(TILE - 1);
                    // The picture's last edge is its last pixel, not its first again.
                    let t = &tile[(texel(v.min(15.999)) * TILE + texel(u.min(15.999))) * 4..][..4];
                    let i = y * SIDE + x;
                    if t[3] < 16 || z < near[i] - 1e-4 {
                        continue;
                    }
                    let c = [0, 1, 2].map(|n| (t[n] as f32 * light * if f.tinted { by[n] as f32 / 255.0 } else { 1.0 }) as u8);
                    if t[3] > 200 {
                        near[i] = z;
                    }
                    blend(&mut out[i * 4..][..4], c, t[3]);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn at(icon: &[u8], x: usize, y: usize) -> [u8; 4] {
        icon[(y * SIDE + x) * 4..][..4].try_into().unwrap()
    }

    /// An empty slot's drawing, on nothing or on the slot's own grey: only the drawing is left.
    #[test]
    fn the_outline_of_an_empty_slot() {
        use crate::world::textures::tests::png;
        let dir = crate::testkit::temp("slot-outline");
        let jar = dir.join("m.jar");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
        for (name, ground) in [("clear", [0; 4]), ("grey", [139, 139, 139, 255])] {
            z.start_file(format!("assets/m/textures/{name}.png"), zip::write::SimpleFileOptions::default()).unwrap();
            let px = png(16, 16, |x, y| if x == 5 { [85, 85, 85, 255] } else if (x, y) == (9, 9) && ground[3] > 0 { [106, 106, 106, 255] } else { ground });
            std::io::Write::write_all(&mut z, &px).unwrap();
        }
        z.finish().unwrap();
        let mut p = Pictures::new(None, &HashMap::from([("m".to_string(), vec![jar])]));
        for name in ["m:clear", "m:grey"] {
            let o = outline(&mut p, &["m:none".into(), name.into()]).unwrap();
            assert_eq!((at(&o, 5 * 3, 20), at(&o, 0, 0)[3], at(&o, 40, 40)[3]), ([255; 4], 0, 0), "{name}");
        }
        assert_eq!(at(&outline(&mut p, &["m:grey".into()]).unwrap(), 28, 28), [255; 4]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A block from a corner: its top brighter than its sides, nothing outside it; a flat thing pixel by pixel; leather in
    /// its own colour or its dye.
    #[test]
    fn blocks_and_flat_things() {
        let dir = crate::testkit::temp("item-icons");
        let mut p = Pictures::new(Some(&crate::world::textures::tests::jar(&dir)), &HashMap::new());
        let of = |id: &str| Stack { id: id.into(), n: 1, ..Default::default() };
        let stone = icon(&mut p, &of("minecraft:stone")).unwrap();
        assert_eq!((stone.len(), at(&stone, 0, 0)[3], at(&stone, 24, 24)[3]), (SIDE * SIDE * 4, 0, 255));
        let (top, left) = (at(&stone, 24, 10), at(&stone, 14, 30));
        assert!(top[0] > left[0] && left[3] == 255, "{top:?} {left:?}");
        let grass = icon(&mut p, &of("minecraft:short_grass")).unwrap();
        assert!(at(&grass, 2, 2)[3] == 0 && at(&grass, 40, 2)[3] == 255, "its left half is a hole");
        assert!(at(&icon(&mut p, &of("minecraft:chest")).unwrap(), 24, 24)[3] == 255, "a chest, by its thing's boxes");
        assert!(icon(&mut p, &of("minecraft:nothing_such")).is_none());
        assert_eq!(tint("minecraft:leather_boots", &Stack { dye: Some(0x112233), ..Default::default() }, 0), [0x11, 0x22, 0x33]);
        assert_eq!(tint("minecraft:leather_boots", &Stack::default(), 1), [255; 3]);
        assert_eq!(potion(Some("minecraft:long_swiftness")), potion(Some("swiftness")));
    }
}
