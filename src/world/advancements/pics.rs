//! The small pictures of «Достижения», out of the player's own files: the game's frames, what lies behind its pages, players'
//! heads, cats' and wolves', a square of a biome's ground. Made in the background, all in one texture (a texture each costs the
//! driver a megabyte), drawn pixel by pixel. The things' and blocks' own are `thing_icons.rs`'s.

use super::defs::Frame;
use crate::world::draw::{Colors, Tint, tint_kind};
use crate::world::mob::skins;
use crate::world::textures::{Biome, Pictures};
use eframe::egui::{self, Color32, Rect, pos2, vec2};
use image::{RgbaImage, imageops};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// A picture's place in the texture, and places a side: a megabyte in all, made with the first picture.
const CELL: usize = 32;
const ROW: usize = 16;

/// A frame's side in the game's pixels, and where the thing in it begins: 16 more.
pub const FRAME: usize = 26;
pub const IN: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pic {
    Frame(u8, bool), // which (`frame`), got
    Back(String),
    Head([String; 2]),    // a player's: the files their skin may be in (`head`)
    Look(String, String), // of a kind of cat, wolf or frog
    Ground(String),       // of a biome
}

pub fn frame(f: Frame, got: bool) -> Pic {
    Pic::Frame(f as u8, got)
}

/// A player's head in the skin the game gives those whose own it does not know: a few for all, whoever wears them.
pub fn head(uuid: &str) -> Pic {
    Pic::Head(skins::of_player(uuid).map(|s| s.0))
}

/// Made: a square's side and pixels; none: it has no picture.
pub type Made = Vec<(Pic, Option<(usize, Vec<u8>)>)>;

#[derive(Default)]
pub struct Pics {
    texture: Option<egui::TextureHandle>,
    at: HashMap<Pic, Option<(usize, usize)>>, // its place and side
    next: usize,
    wanted: RefCell<Vec<Pic>>,
    asked: RefCell<HashSet<Pic>>,
    busy: bool,
}

/// A picture as it lies in the texture.
#[derive(Clone, Copy)]
pub struct Shown {
    pub texture: egui::TextureId,
    pub uv: Rect,
    pub side: usize,
}

impl Pics {
    /// A picture: `Err(true)`, there is none; `Err(false)`, not made yet (it is now asked for).
    pub fn get(&self, ctx: &egui::Context, pic: &Pic) -> Result<Shown, bool> {
        match (self.at.get(pic), &self.texture) {
            (Some(Some((n, side))), Some(t)) => {
                let all = (ROW * CELL) as f32;
                let min = pos2((n % ROW * CELL) as f32 / all, (n / ROW * CELL) as f32 / all);
                Ok(Shown { texture: t.id(), uv: Rect::from_min_size(min, egui::Vec2::splat(*side as f32 / all)), side: *side })
            }
            (Some(None), _) => Err(true),
            _ => {
                if self.asked.borrow_mut().insert(pic.clone()) {
                    self.wanted.borrow_mut().push(pic.clone());
                    ctx.request_repaint();
                }
                Err(false)
            }
        }
    }

    /// Draws it in `r`, its corners cut round.
    pub fn paint(&self, p: &egui::Painter, r: Rect, pic: &Pic, round: f32, tint: Color32) -> bool {
        let Ok(s) = self.get(p.ctx(), pic) else { return false };
        let brush = egui::epaint::Brush { fill_texture_id: s.texture, uv: s.uv };
        p.add(egui::epaint::RectShape { brush: Some(std::sync::Arc::new(brush)), ..egui::epaint::RectShape::filled(r, round, tint) });
        true
    }

    pub fn ask(&mut self) -> Option<Vec<Pic>> {
        let mut wanted = self.wanted.borrow_mut();
        if self.busy || wanted.is_empty() {
            return None;
        }
        self.busy = true;
        Some(std::mem::take(&mut wanted))
    }

    pub fn arrived(&mut self, ctx: &egui::Context, made: Made) {
        self.busy = false;
        for (pic, px) in made {
            let Some((side, px)) = px else {
                self.at.insert(pic, None);
                continue;
            };
            if self.next >= ROW * ROW {
                // Full: anew, with what is in sight now.
                self.at.retain(|_, n| n.is_none());
                self.asked.borrow_mut().retain(|k| self.at.contains_key(k));
                self.next = 0;
            }
            let all = ROW * CELL;
            let texture = self.texture.get_or_insert_with(|| ctx.load_texture("advancement-pictures", egui::ColorImage::filled([all, all], Color32::TRANSPARENT), egui::TextureOptions::NEAREST));
            texture.set_partial([self.next % ROW * CELL, self.next / ROW * CELL], egui::ColorImage::from_rgba_unmultiplied([side, side], &px), egui::TextureOptions::NEAREST);
            self.at.insert(pic, Some((self.next, side)));
            self.next += 1;
        }
    }
}

/// The pictures of `all`, in the background.
pub fn make(all: Vec<Pic>, colors: &Colors) -> Made {
    let (game, mods) = colors.jars();
    let mut p = Pictures::new(game, mods);
    all.into_iter()
        .map(|pic| {
            let img = match &pic {
                Pic::Frame(f, got) => framed(&mut p, *f, *got),
                Pic::Back(id) => p.any_image(id).map(|i| small(&i)),
                Pic::Head(files) => face(&mut p, files),
                Pic::Look(mob, look) => muzzle(&mut p, mob, look),
                Pic::Ground(id) => ground(&mut p, id),
            };
            let img = img.filter(|i| i.width() == i.height() && i.width() as usize <= CELL);
            (pic, img.map(|i| (i.width() as usize, i.into_raw())))
        })
        .collect()
}

/// A square no bigger than its place: a bigger one made smaller, of one not square its first.
fn small(i: &RgbaImage) -> RgbaImage {
    let side = i.width().min(i.height()).max(1);
    let one = imageops::crop_imm(i, 0, 0, side, side).to_image();
    if side as usize <= CELL { one } else { imageops::thumbnail(&one, CELL as u32, CELL as u32) }
}

/// A frame: a picture each since 1.20.2, before that all in one.
fn framed(p: &mut Pictures, f: u8, got: bool) -> Option<RgbaImage> {
    let name = ["task", "goal", "challenge"][f.min(2) as usize];
    p.any_image(&format!("minecraft:gui/sprites/advancements/{name}_frame_{}", if got { "obtained" } else { "unobtained" })).map(|i| small(&i)).or_else(|| {
        let all = p.any_image("minecraft:gui/advancements/widgets")?;
        (all.width() == 256).then(|| imageops::crop_imm(&all, [0, 52, 26][f.min(2) as usize], if got { 128 } else { 154 }, FRAME as u32, FRAME as u32).to_image())
    })
}

/// A player's head from the front, with what is worn over it.
fn face(p: &mut Pictures, files: &[String]) -> Option<RgbaImage> {
    let skin = files.iter().find_map(|f| p.any_image(f))?;
    let k = skin.width() / 64;
    let part = |x: u32| (skin.height() >= 16 * k && k > 0).then(|| imageops::crop_imm(&skin, x * k, 8 * k, 8 * k, 8 * k).to_image());
    let mut out = part(8)?;
    imageops::overlay(&mut out, &part(40)?, 0, 0);
    Some(small(&out))
}

/// A frog from the front: the head and the two eyes over it, each a box of its own in the skin.
fn frog(p: &mut Pictures, ns: &str, name: &str) -> Option<RgbaImage> {
    let skin = [format!("{ns}:entity/frog/frog_{name}"), format!("{ns}:entity/frog/{name}_frog")].iter().find_map(|f| p.any_image(f)).filter(|s| s.width() >= 16 && s.height() >= 25)?;
    let mut out = RgbaImage::new(7, 7);
    for ((x, y, w, h), at) in [((9, 22, 7, 3), (0, 3)), ((3, 3, 3, 2), (0, 1)), ((3, 8, 3, 2), (4, 1))] {
        imageops::replace(&mut out, &imageops::crop_imm(&skin, x, y, w, h).to_image(), at.0, at.1);
    }
    Some(out)
}

/// A cat's or a wolf's head from the front, in a square.
fn muzzle(p: &mut Pictures, mob: &str, look: &str) -> Option<RgbaImage> {
    let (ns, name) = look.split_once(':')?;
    let mob = mob.rsplit(':').next()?;
    // Where the front of the head is in the skin, and its size (`cat`, `wolf`: the same since 1.14).
    let (x, y, w, h) = match mob {
        "cat" => (5, 5, 5, 4),
        "wolf" => (4, 4, 6, 6),
        "frog" => return frog(p, ns, name),
        _ => return None,
    };
    let kind = if mob == "wolf" { "_tame" } else { "" };
    let files = [format!("{ns}:entity/{mob}/{mob}_{name}{kind}"), format!("{ns}:entity/{mob}/{name}"), format!("{ns}:entity/{mob}/{mob}{kind}")];
    let skin = files.iter().take(if name == "pale" { 3 } else { 2 }).find_map(|f| p.any_image(f)).filter(|s| s.width() >= 16 && s.height() >= 16)?;
    let face = imageops::crop_imm(&skin, x, y, w, h).to_image();
    // The colour of its brow around it, so that it fills the square.
    let mut out = RgbaImage::from_pixel(w.max(h), w.max(h), *face.get_pixel(w / 2, 0));
    imageops::overlay(&mut out, &face, 0, (w.max(h) - h) as i64);
    Some(out)
}

/// The ground of the game's biomes as one knows them: a texture, and another over so many tenths of it. `grass` and `water`
/// are of the biome's own colour, and so are leaves.
const GROUND: [(&str, &str, &str, u8); 64] = [
    ("badlands", "terracotta", "orange_terracotta", 3),
    ("bamboo_jungle", "jungle_leaves", "bamboo_block", 3),
    ("basalt_deltas", "basalt_top", "blackstone_top", 5),
    ("beach", "sand", "water", 3),
    ("birch_forest", "birch_leaves", "", 0),
    ("cherry_grove", "cherry_leaves", "", 0),
    ("cold_ocean", "water", "", 0),
    ("crimson_forest", "crimson_nylium", "", 0),
    ("dappled_forest", "orange_poplar_leaves", "yellow_poplar_leaves", 4),
    ("dark_forest", "dark_oak_leaves", "", 0),
    ("deep_cold_ocean", "water", "", 0),
    ("deep_dark", "sculk", "", 0),
    ("deep_frozen_ocean", "packed_ice", "water", 4),
    ("deep_lukewarm_ocean", "water", "", 0),
    ("deep_ocean", "water", "", 0),
    ("desert", "sand", "", 0),
    ("dripstone_caves", "dripstone_block", "", 0),
    ("end_barrens", "end_stone", "", 0),
    ("end_highlands", "end_stone", "chorus_plant", 2),
    ("end_midlands", "end_stone", "", 0),
    ("eroded_badlands", "orange_terracotta", "red_sand", 3),
    ("flower_forest", "grass", "flowering_azalea_leaves", 4),
    ("forest", "oak_leaves", "", 0),
    ("frozen_ocean", "ice", "water", 4),
    ("frozen_peaks", "snow", "packed_ice", 5),
    ("frozen_river", "ice", "", 0),
    ("grove", "snow", "spruce_leaves", 2),
    ("ice_spikes", "blue_ice", "", 0),
    ("jagged_peaks", "snow", "stone", 3),
    ("jungle", "jungle_leaves", "", 0),
    ("lukewarm_ocean", "water", "", 0),
    ("lush_caves", "moss_block", "", 0),
    ("mangrove_swamp", "mangrove_leaves", "mud", 3),
    ("meadow", "grass", "", 0),
    ("mushroom_fields", "mycelium_top", "", 0),
    ("nether_wastes", "netherrack", "", 0),
    ("ocean", "water", "", 0),
    ("old_growth_birch_forest", "birch_leaves", "grass", 3),
    ("old_growth_pine_taiga", "podzol_top", "spruce_leaves", 3),
    ("old_growth_spruce_taiga", "podzol_top", "spruce_leaves", 6),
    ("pale_garden", "pale_moss_block", "pale_oak_leaves", 4),
    ("plains", "grass", "", 0),
    ("river", "water", "", 0),
    ("savanna", "grass", "acacia_leaves", 3),
    ("savanna_plateau", "acacia_leaves", "", 0),
    ("snowy_beach", "snow", "sand", 5),
    ("snowy_plains", "snow", "", 0),
    ("snowy_slopes", "snow", "stone", 1),
    ("snowy_taiga", "snow", "spruce_leaves", 5),
    ("soul_sand_valley", "soul_sand", "soul_soil", 4),
    ("sparse_jungle", "grass", "jungle_leaves", 4),
    ("stony_peaks", "stone", "calcite", 5),
    ("stony_shore", "stone", "gravel", 4),
    ("sulfur_caves", "sulfur", "", 0),
    ("sunflower_plains", "grass", "yellow_wool", 3),
    ("swamp", "grass", "water", 4),
    ("taiga", "spruce_leaves", "", 0),
    ("warm_ocean", "water", "", 0),
    ("warped_forest", "warped_nylium", "", 0),
    ("windswept_forest", "oak_leaves", "stone", 3),
    ("windswept_gravelly_hills", "gravel", "stone", 3),
    ("windswept_hills", "grass", "stone", 5),
    ("windswept_savanna", "grass", "coarse_dirt", 4),
    ("wooded_badlands", "red_sand", "oak_leaves", 4),
];

/// A square of a biome's ground: the game's as in `GROUND`, any other's by the game's own tags and its warmth.
fn ground(p: &mut Pictures, id: &str) -> Option<RgbaImage> {
    let (ns, path) = id.split_once(':')?;
    let (base, over, tenths) = match GROUND.iter().find(|g| ns == "minecraft" && g.0 == path) {
        Some(g) => (g.1, g.2, g.3),
        None => other(p, ns, path),
    };
    let colors = p.biome(id);
    let deep = path.starts_with("deep_");
    let mut out = block(p, base, colors, deep)?;
    if let Some(top) = Some(over).filter(|o| !o.is_empty()).and_then(|o| block(p, o, colors, deep)) {
        // In patches of four pixels, the same every time: its name tells which.
        let mut n = path.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
        for k in 0..16 {
            n = n.wrapping_mul(1_103_515_245).wrapping_add(12345);
            if (n >> 16) % 10 < tenths as u32 {
                let (x, y) = (k % 4 * 4, k / 4 * 4);
                imageops::overlay(&mut out, &imageops::crop_imm(&top, x, y, 4, 4).to_image(), x as i64, y as i64);
            }
        }
    }
    Some(out)
}

/// The ground of a biome of a mod: water, sand and the like by the game's tags the mod puts it in, else by how warm and dry
/// it is.
fn other(p: &mut Pictures, ns: &str, path: &str) -> (&'static str, &'static str, u8) {
    const TAGS: [(&str, (&str, &str, u8)); 11] = [
        ("is_ocean", ("water", "", 0)),
        ("is_river", ("water", "", 0)),
        ("is_nether", ("netherrack", "", 0)),
        ("is_end", ("end_stone", "", 0)),
        ("is_badlands", ("red_sand", "terracotta", 5)),
        ("is_beach", ("sand", "", 0)),
        ("is_taiga", ("spruce_leaves", "grass", 3)),
        ("is_jungle", ("jungle_leaves", "", 0)),
        ("is_savanna", ("grass", "acacia_leaves", 3)),
        ("is_forest", ("oak_leaves", "grass", 3)),
        ("is_mountain", ("stone", "grass", 4)),
    ];
    let id = format!("{ns}:{path}");
    let own = |p: &mut Pictures, tag: &str| {
        let b = p.read(ns, &format!("data/minecraft/tags/worldgen/biome/{tag}.json"));
        b.and_then(|b| crate::game::jar::json(&b)).is_some_and(|j| j["values"].as_array().into_iter().flatten().any(|v| v.as_str().or(v["id"].as_str()) == Some(&id)))
    };
    let file = p.read(ns, &format!("data/{ns}/worldgen/biome/{path}.json")).and_then(|b| crate::game::jar::json(&b)).unwrap_or_default();
    let warm = file["temperature"].as_f64().unwrap_or(0.8);
    if let Some(t) = TAGS.iter().find(|t| own(p, t.0)) {
        return if warm < 0.15 && t.1.0 != "water" { ("snow", t.1.0, 4) } else { t.1 };
    }
    match file["has_precipitation"].as_bool().unwrap_or(true) {
        _ if warm < 0.15 => ("snow", "", 0),
        false if warm > 1.0 => ("sand", "", 0),
        _ => ("grass", "", 0),
    }
}

/// A block's own texture, 16 a side, in the colours the biome gives it.
fn block(p: &mut Pictures, name: &str, biome: Biome, deep: bool) -> Option<RgbaImage> {
    let (file, tint) = match name {
        "grass" => ("grass_block_top", Some(Tint::Grass)),
        "water" => ("water_still", Some(Tint::Water)),
        n => (n, tint_kind(&format!("minecraft:{n}"))),
    };
    let img = p.any_image(&format!("minecraft:block/{file}"))?;
    let mut img = imageops::crop_imm(&img, 0, 0, img.width().min(16), img.height().min(16)).to_image();
    if (img.width(), img.height()) != (16, 16) {
        return None;
    }
    let shade = if deep && name == "water" { 0.7 } else { 1.0 };
    let by = tint.map_or([255; 3], |t| biome.of(t)).map(|c| c as f32 / 255.0 * shade);
    // Under leaves it is dark, not empty.
    let under = [0.35, 0.42, 0.25].map(|k| k * 60.0);
    for px in img.pixels_mut() {
        let k = px.0[3] as f32 / 255.0;
        for c in 0..3 {
            px.0[c] = (px.0[c] as f32 * by[c] * k + under[c] * (1.0 - k)) as u8;
        }
        px.0[3] = 255;
    }
    Some(img)
}

/// The size a frame of about `points` is drawn at so that its pixels are as many of the screen's each; a small one, where
/// that would be far from the size wanted, one and a half.
pub fn sharp(ctx: &egui::Context, points: f32) -> f32 {
    let ppp = ctx.pixels_per_point();
    let k = points * ppp / FRAME as f32;
    let k = if (1.2..1.75).contains(&k) { 1.5 } else { k.round().max(1.0) };
    k * FRAME as f32 / ppp
}

/// A length of `points` in whole pixels of the screen.
pub fn whole(ctx: &egui::Context, points: f32) -> f32 {
    let ppp = ctx.pixels_per_point();
    (points * ppp).round().max(1.0) / ppp
}

/// `r` with its corner on a pixel of the screen.
pub fn on_grid(ctx: &egui::Context, r: Rect) -> Rect {
    let ppp = ctx.pixels_per_point();
    Rect::from_min_size(pos2((r.min.x * ppp).round() / ppp, (r.min.y * ppp).round() / ppp), vec2(r.width(), r.height()))
}
