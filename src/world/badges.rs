//! The structures' signs on a world's map: a round badge at a structure's middle, as seed maps and map mods mark
//! them (Chunkbase, World Explorer, Xaero's add-ons), instead of a frame around all of its land. The game's kinds are
//! drawn here in code, a few shapes each, in the style of Modivi's icons (`ui/icons.rs`); no file of the game's. A
//! mod's structure carries the mod's own icon in the same ring (the shared icon textures, `ui::images`), or the first
//! letter of its name when there is none. One under the land has its ring dashed, as its frame was.

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, pos2, vec2};
use std::f32::consts::TAU;

/// The game's kinds of structures, each with its own drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Glyph {
    Village,
    Outpost,
    DesertTemple,
    JungleTemple,
    WitchHut,
    Igloo,
    Mansion,
    Monument,
    AncientCity,
    TrailRuins,
    OceanRuins,
    Shipwreck,
    Treasure,
    RuinedPortal,
    Mineshaft,
    Stronghold,
    TrialChambers,
    Camp,
    Fortress,
    Bastion,
    Fossil,
    EndCity,
}

/// All of them, in the order a legend lists them: the Overworld's on the land, under it, then the other dimensions'.
#[cfg(test)]
pub(super) const ALL: [Glyph; 22] = [
    Glyph::Village,
    Glyph::Outpost,
    Glyph::DesertTemple,
    Glyph::JungleTemple,
    Glyph::WitchHut,
    Glyph::Igloo,
    Glyph::Mansion,
    Glyph::Camp,
    Glyph::TrailRuins,
    Glyph::RuinedPortal,
    Glyph::Treasure,
    Glyph::Shipwreck,
    Glyph::OceanRuins,
    Glyph::Monument,
    Glyph::Mineshaft,
    Glyph::Stronghold,
    Glyph::TrialChambers,
    Glyph::AncientCity,
    Glyph::Fortress,
    Glyph::Bastion,
    Glyph::Fossil,
    Glyph::EndCity,
];

/// The game's kind of a structure by its id ("minecraft:village_plains" -> `Village`): the start of the id that tells
/// it. None: not one of the game's (a mod's, or a datapack's put in the game's namespace).
pub(super) fn glyph(id: &str) -> Option<Glyph> {
    const STARTS: [(&str, Glyph); 22] = [
        ("village", Glyph::Village),
        ("pillager_outpost", Glyph::Outpost),
        ("desert_pyramid", Glyph::DesertTemple),
        ("jungle_pyramid", Glyph::JungleTemple),
        ("swamp_hut", Glyph::WitchHut),
        ("igloo", Glyph::Igloo),
        ("mansion", Glyph::Mansion),
        ("monument", Glyph::Monument),
        ("ancient_city", Glyph::AncientCity),
        ("trail_ruins", Glyph::TrailRuins),
        ("ocean_ruin", Glyph::OceanRuins),
        ("shipwreck", Glyph::Shipwreck),
        ("buried_treasure", Glyph::Treasure),
        ("ruined_portal", Glyph::RuinedPortal),
        ("mineshaft", Glyph::Mineshaft),
        ("stronghold", Glyph::Stronghold),
        ("trial_chambers", Glyph::TrialChambers),
        ("abandoned_camp", Glyph::Camp),
        ("fortress", Glyph::Fortress),
        ("bastion", Glyph::Bastion),
        ("nether_fossil", Glyph::Fossil),
        ("end_city", Glyph::EndCity),
    ];
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    STARTS.into_iter().find(|(s, _)| ns == "minecraft" && path.starts_with(s)).map(|(_, g)| g)
}

/// A badge's colours: dark inside, the structures' gold ring, a light drawing. Seen on snow and sand by its inside, on
/// the deep ocean and the Nether's rock by its ring; it stays quieter than the players' bright signs.
pub(super) const FILL: Color32 = Color32::from_rgb(30, 32, 40);
pub(super) const RING: Color32 = Color32::from_rgb(255, 222, 140);
const INK: Color32 = Color32::from_rgb(250, 240, 218);
const EDGE: Color32 = Color32::from_black_alpha(170); // a thin line around the ring: it stands out from land of its own colour

/// The size of the words on a badge: the map's labels' (`layers::map_label`), so no new letters in the font texture.
const FONT: f32 = 12.5;

/// What is in a badge: one of the game's drawings, a mod's icon (its texture and the part of it), or a letter on a
/// colour.
#[derive(Clone, Copy)]
pub(super) enum Face {
    Game(Glyph),
    Picture(egui::TextureId, Rect),
    Letter(char, Color32), // `ui::first_letter` on `ui::letter_color`
}

/// A badge of radius `r` at `at`: `under` the land, its ring dashed. `k`: how strong (fainter while finding lights
/// others).
pub(super) fn badge(p: &egui::Painter, at: Pos2, r: f32, face: Face, under: bool, k: f32) {
    let c = |c: Color32| c.gamma_multiply(k);
    let ring = (r * 0.16).max(1.5);
    p.circle_filled(at, r + 0.8, c(EDGE));
    p.circle_filled(at, r, c(FILL));
    let inner = r - ring;
    match face {
        Face::Game(g) => {
            let side = inner * 1.5;
            draw(p, Rect::from_center_size(at, vec2(side, side)), g, c(INK), c(FILL));
        }
        Face::Picture(texture, uv) => {
            let rect = Rect::from_center_size(at, vec2(inner * 2.0, inner * 2.0));
            let round = egui::CornerRadius::same(inner.round().clamp(0.0, 255.0) as u8);
            p.add(egui::epaint::RectShape::filled(rect, round, Color32::WHITE.gamma_multiply(k)).with_texture(texture, uv));
        }
        Face::Letter(ch, color) => {
            p.circle_filled(at, inner, c(color));
            p.text(at, egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(FONT), c(Color32::WHITE));
        }
    }
    let mid = r - ring / 2.0;
    if under {
        // Eight dashes round the ring, a little more than half of it: as the frames under the land were dashed.
        p.circle_stroke(at, mid, Stroke::new(ring, c(FILL)));
        for d in 0..8 {
            let a0 = d as f32 * TAU / 8.0 - TAU / 4.0 + TAU / 64.0;
            let pts: Vec<Pos2> = (0..=6).map(|i| a0 + TAU / 8.0 * 0.62 * i as f32 / 6.0).map(|a| at + vec2(a.cos(), a.sin()) * mid).collect();
            p.add(Shape::line(pts, Stroke::new(ring, c(RING))));
        }
    } else {
        p.circle_stroke(at, mid, Stroke::new(ring, c(RING)));
    }
}

/// How many more structures a badge stands for ("+3"), on a small round plate over its ring at the top right, of the
/// badge's own colours: it sits on the badge with a shadow under it, as a button stands out (notification badges, the
/// counts of map apps' clusters). Past 99, "99+".
pub(super) fn more(p: &egui::Painter, at: Pos2, r: f32, n: usize, k: f32) {
    let c = |c: Color32| c.gamma_multiply(k);
    let (plate, galley) = more_plate(p, at, r, n);
    let h = plate.height();
    p.rect_filled(plate.translate(vec2(0.0, 1.5)).expand(1.0), h / 2.0 + 1.0, c(Color32::from_black_alpha(120)));
    p.rect(plate, h / 2.0, c(FILL), Stroke::new(1.2, c(RING)), egui::StrokeKind::Inside);
    p.rect_stroke(plate, h / 2.0, Stroke::new(0.8, c(EDGE)), egui::StrokeKind::Outside);
    p.galley(plate.center() - galley.size() / 2.0, galley, c(INK));
}

/// Where the "+n" plate of a badge at `at` is (the pointer on it is on the badge), and its words.
pub(super) fn more_plate(p: &egui::Painter, at: Pos2, r: f32, n: usize) -> (Rect, std::sync::Arc<egui::Galley>) {
    let text = if n > 99 { "99+".to_string() } else { format!("+{n}") };
    let galley = p.layout_no_wrap(text, egui::FontId::proportional(FONT), INK);
    let h = galley.size().y.max(FONT);
    let w = (galley.size().x + 6.0).max(h);
    // Over the ring at its top right: the drawing stays in sight.
    (Rect::from_min_size(at + vec2(r * 0.4, -r - h * 0.55), vec2(w, h)), galley)
}

/// Draws the game's kind `g` into the square `rect`: `ink` for the shapes, `hole` for what is cut in them (doors,
/// windows: the badge's inside).
pub(super) fn draw(p: &egui::Painter, rect: Rect, g: Glyph, ink: Color32, hole: Color32) {
    let s = rect.width().min(rect.height());
    let o = rect.center() - vec2(s, s) / 2.0;
    let at = |x: f32, y: f32| pos2(o.x + x * s, o.y + y * s);
    let block = |x0: f32, y0: f32, x1: f32, y1: f32, color: Color32| {
        p.rect_filled(Rect::from_min_max(at(x0, y0), at(x1, y1)), 0.0, color);
    };
    let poly = |pts: &[(f32, f32)], color: Color32| {
        p.add(Shape::convex_polygon(pts.iter().map(|&(x, y)| at(x, y)).collect(), color, Stroke::NONE));
    };
    let line = |pts: &[(f32, f32)], w: f32, color: Color32| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), Stroke::new(w * s, color)));
    };
    let disc = |x: f32, y: f32, r: f32, color: Color32| {
        p.circle_filled(at(x, y), r * s, color);
    };
    let arc = |x: f32, y: f32, r: f32, from: f32, to: f32| -> Vec<(f32, f32)> {
        (0..=16).map(|i| from + (to - from) * i as f32 / 16.0).map(|a| (x + r * a.cos(), y + r * a.sin())).collect()
    };
    let waves = |y: f32| {
        let pts: Vec<(f32, f32)> = (0..=20).map(|i| i as f32 / 20.0).map(|t| (0.06 + 0.88 * t, y + 0.05 * (t * TAU * 2.0).sin())).collect();
        line(&pts, 0.1, ink);
    };
    match g {
        Glyph::Village => {
            // Two houses, the nearer one in front of the other.
            block(0.58, 0.58, 0.92, 0.9, ink);
            poly(&[(0.5, 0.6), (0.75, 0.36), (1.0, 0.6)], ink);
            poly(&[(-0.04, 0.52), (0.29, 0.16), (0.62, 0.52)], hole);
            block(0.04, 0.46, 0.56, 0.94, hole);
            block(0.08, 0.48, 0.5, 0.9, ink);
            poly(&[(0.02, 0.5), (0.29, 0.2), (0.56, 0.5)], ink);
            block(0.23, 0.66, 0.35, 0.9, hole);
        }
        Glyph::Outpost => {
            // A watchtower with its deck and a banner over it.
            block(0.32, 0.42, 0.68, 0.94, ink);
            block(0.18, 0.32, 0.82, 0.44, ink);
            line(&[(0.5, 0.33), (0.5, 0.04)], 0.08, ink);
            poly(&[(0.52, 0.05), (0.8, 0.05), (0.8, 0.25), (0.66, 0.21), (0.52, 0.25)], ink);
            block(0.45, 0.54, 0.55, 0.72, hole);
        }
        Glyph::DesertTemple => {
            // A pyramid with a band of colour round it and its door.
            poly(&[(0.0, 0.9), (0.5, 0.14), (1.0, 0.9)], ink);
            block(0.0, 0.54, 1.0, 0.61, hole);
            block(0.43, 0.72, 0.57, 0.9, hole);
            block(0.47, 0.34, 0.53, 0.44, hole);
        }
        Glyph::JungleTemple => {
            // Three tiers of stone, the stairs up the middle.
            block(0.04, 0.68, 0.96, 0.9, ink);
            block(0.16, 0.46, 0.84, 0.68, ink);
            block(0.3, 0.24, 0.7, 0.46, ink);
            block(0.38, 0.1, 0.62, 0.24, ink);
            block(0.44, 0.3, 0.56, 0.9, hole);
            for y in [0.36, 0.5, 0.6, 0.74, 0.84] {
                block(0.44, y, 0.56, y + 0.04, ink);
            }
        }
        Glyph::WitchHut => {
            // The witch's hat: its brim, the crooked cone, a band.
            block(0.04, 0.76, 0.96, 0.88, ink);
            poly(&[(0.24, 0.78), (0.6, 0.18), (0.78, 0.78)], ink);
            poly(&[(0.57, 0.24), (0.66, 0.08), (0.9, 0.2), (0.68, 0.3)], ink);
            block(0.28, 0.62, 0.74, 0.7, hole);
        }
        Glyph::Igloo => {
            // A dome of snow with its round door.
            let mut dome = arc(0.5, 0.88, 0.47, 0.5 * TAU, TAU);
            dome.insert(0, (0.03, 0.9));
            dome.push((0.97, 0.9));
            poly(&dome, ink);
            disc(0.5, 0.66, 0.14, hole);
            block(0.36, 0.66, 0.64, 0.9, hole);
            line(&[(0.1, 0.66), (0.3, 0.66)], 0.05, hole);
            line(&[(0.7, 0.66), (0.9, 0.66)], 0.05, hole);
            line(&[(0.24, 0.46), (0.76, 0.46)], 0.05, hole);
        }
        Glyph::Mansion => {
            // A wide house of two floors under one roof, a gable in the middle.
            block(0.06, 0.44, 0.94, 0.9, ink);
            poly(&[(0.0, 0.46), (0.18, 0.2), (0.82, 0.2), (1.0, 0.46)], ink);
            poly(&[(0.34, 0.22), (0.5, 0.04), (0.66, 0.22)], ink);
            for (x, y) in [(0.14, 0.52), (0.31, 0.52), (0.59, 0.52), (0.76, 0.52), (0.14, 0.7), (0.76, 0.7)] {
                block(x, y, x + 0.1, y + 0.1, hole);
            }
            block(0.42, 0.68, 0.58, 0.9, hole);
        }
        Glyph::Camp => {
            // A tent of poles crossed at the top, its door open.
            poly(&[(0.08, 0.88), (0.5, 0.2), (0.92, 0.88)], ink);
            line(&[(0.5, 0.24), (0.34, 0.04)], 0.08, ink);
            line(&[(0.5, 0.24), (0.66, 0.04)], 0.08, ink);
            poly(&[(0.34, 0.88), (0.5, 0.5), (0.66, 0.88)], hole);
        }
        Glyph::TrailRuins => {
            // A decorated pot, as dug up there: square in the body, a short neck, a pattern on its side.
            block(0.3, 0.08, 0.7, 0.18, ink);
            block(0.38, 0.16, 0.62, 0.3, ink);
            p.rect_filled(Rect::from_min_max(at(0.14, 0.28), at(0.86, 0.94)), 0.12 * s, ink);
            poly(&[(0.5, 0.44), (0.66, 0.61), (0.5, 0.78), (0.34, 0.61)], hole);
            poly(&[(0.5, 0.52), (0.58, 0.61), (0.5, 0.7), (0.42, 0.61)], ink);
        }
        Glyph::RuinedPortal => {
            // A portal's frame with a corner broken off, a block of it fallen beside, a little of its purple left.
            block(0.3, 0.46, 0.7, 0.84, super::portal_view::COLOR.gamma_multiply(0.85));
            let w = 0.16;
            line(&[(0.58, 0.12), (0.24, 0.12), (0.24, 0.9), (0.76, 0.9), (0.76, 0.46)], w, ink);
            block(0.8, 0.1, 0.96, 0.26, ink);
            block(0.64, 0.28, 0.8, 0.42, ink);
        }
        Glyph::Treasure => {
            // A chest: its lid, the seam, the lock.
            block(0.08, 0.26, 0.92, 0.86, ink);
            block(0.08, 0.44, 0.92, 0.5, hole);
            block(0.43, 0.38, 0.57, 0.58, ink);
            block(0.47, 0.44, 0.53, 0.52, hole);
        }
        Glyph::Shipwreck => {
            // A hull on its side and its broken mast with what is left of the sail.
            poly(&[(0.04, 0.54), (0.96, 0.62), (0.8, 0.88), (0.16, 0.84)], ink);
            line(&[(0.44, 0.58), (0.6, 0.06)], 0.08, ink);
            poly(&[(0.58, 0.14), (0.82, 0.3), (0.52, 0.42)], ink);
        }
        Glyph::OceanRuins => {
            // Two broken columns over the water.
            poly(&[(0.16, 0.26), (0.24, 0.2), (0.3, 0.28), (0.38, 0.18), (0.38, 0.72), (0.16, 0.72)], ink);
            poly(&[(0.56, 0.42), (0.66, 0.36), (0.78, 0.44), (0.78, 0.72), (0.56, 0.72)], ink);
            block(0.1, 0.66, 0.9, 0.74, ink);
            waves(0.88);
        }
        Glyph::Monument => {
            // A temple of tiers over the water.
            block(0.06, 0.5, 0.94, 0.72, ink);
            block(0.22, 0.3, 0.78, 0.5, ink);
            block(0.38, 0.12, 0.62, 0.3, ink);
            block(0.44, 0.58, 0.56, 0.72, hole);
            block(0.17, 0.58, 0.27, 0.66, hole);
            block(0.73, 0.58, 0.83, 0.66, hole);
            waves(0.88);
        }
        Glyph::Mineshaft => {
            // A minecart on its rail.
            poly(&[(0.06, 0.28), (0.94, 0.28), (0.82, 0.7), (0.18, 0.7)], ink);
            block(0.14, 0.36, 0.86, 0.44, hole);
            disc(0.32, 0.76, 0.11, ink);
            disc(0.68, 0.76, 0.11, ink);
            line(&[(0.02, 0.94), (0.98, 0.94)], 0.08, ink);
        }
        Glyph::Stronghold => {
            // An eye of ender: what leads to it.
            disc(0.5, 0.5, 0.44, ink);
            p.circle_stroke(at(0.5, 0.5), 0.31 * s, Stroke::new(0.06 * s, hole));
            let lid = |up: f32| -> Vec<(f32, f32)> { (0..=12).map(|i| i as f32 / 12.0).map(|t| (0.5 + up * 0.13 * (t * std::f32::consts::PI).sin(), 0.2 + 0.6 * t)).collect() };
            let mut slit = lid(1.0);
            slit.extend(lid(-1.0).into_iter().rev());
            poly(&slit, hole);
        }
        Glyph::TrialChambers => {
            // A key, as the chambers' vaults open with.
            p.circle_stroke(at(0.32, 0.32), 0.18 * s, Stroke::new(0.12 * s, ink));
            line(&[(0.45, 0.45), (0.9, 0.9)], 0.12, ink);
            line(&[(0.74, 0.74), (0.86, 0.62)], 0.1, ink);
            line(&[(0.62, 0.62), (0.72, 0.52)], 0.1, ink);
        }
        Glyph::AncientCity => {
            // The great frame at the city's middle, its horns up.
            let w = 0.13;
            line(&[(0.24, 0.92), (0.24, 0.36), (0.76, 0.36), (0.76, 0.92)], w, ink);
            line(&[(0.24, 0.4), (0.12, 0.24), (0.14, 0.06)], w * 0.9, ink);
            line(&[(0.76, 0.4), (0.88, 0.24), (0.86, 0.06)], w * 0.9, ink);
            block(0.4, 0.56, 0.6, 0.92, ink);
        }
        Glyph::Fortress => {
            // A bridge of the Nether's brick: battlements over arches.
            block(0.02, 0.3, 0.98, 0.46, ink);
            for x in [0.02, 0.29, 0.57, 0.84] {
                block(x, 0.18, x + 0.14, 0.3, ink);
            }
            for x in [0.08, 0.42, 0.76] {
                block(x, 0.46, x + 0.16, 0.92, ink);
            }
        }
        Glyph::Bastion => {
            // A piglin's snout and its tusks.
            p.rect_filled(Rect::from_min_max(at(0.14, 0.24), at(0.86, 0.7)), 0.12 * s, ink);
            disc(0.36, 0.47, 0.08, hole);
            disc(0.64, 0.47, 0.08, hole);
            poly(&[(0.16, 0.92), (0.2, 0.66), (0.34, 0.68)], ink);
            poly(&[(0.84, 0.92), (0.8, 0.66), (0.66, 0.68)], ink);
        }
        Glyph::Fossil => {
            // A bone.
            let (a, b) = ((0.27, 0.73), (0.73, 0.27));
            line(&[a, b], 0.16, ink);
            for (x, y, dx, dy) in [(a.0, a.1, -1.0, 1.0), (b.0, b.1, 1.0, -1.0)] {
                disc(x + dx * 0.02 - 0.08, y + dy * 0.02 - 0.08, 0.11, ink);
                disc(x + dx * 0.02 + 0.08, y + dy * 0.02 + 0.08, 0.11, ink);
            }
        }
        Glyph::EndCity => {
            // A tower of the End: floors wider than its stem, the top one the widest, a horn at each of its corners.
            block(0.42, 0.2, 0.58, 0.94, ink);
            block(0.24, 0.8, 0.76, 0.94, ink);
            block(0.24, 0.52, 0.76, 0.62, ink);
            block(0.08, 0.22, 0.92, 0.34, ink);
            block(0.08, 0.06, 0.18, 0.22, ink);
            block(0.82, 0.06, 0.92, 0.22, ink);
            block(0.45, 0.82, 0.55, 0.94, hole);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind of the game's has a drawing, told by the id's start; a mod's or the game's unknown ones have none.
    #[test]
    fn kinds_by_id() {
        assert_eq!(glyph("minecraft:village_snowy"), Some(Glyph::Village));
        assert_eq!(glyph("minecraft:abandoned_camp_pale_garden"), Some(Glyph::Camp));
        assert_eq!(glyph("minecraft:desert_pyramid"), Some(Glyph::DesertTemple));
        assert_eq!(glyph("minecraft:jungle_pyramid"), Some(Glyph::JungleTemple));
        assert_eq!(glyph("minecraft:ruined_portal_nether"), Some(Glyph::RuinedPortal));
        assert_eq!(glyph("mineshaft_mesa"), Some(Glyph::Mineshaft), "no namespace: the game's");
        assert_eq!(glyph("betterdungeons:village"), None);
        assert_eq!(glyph("minecraft:my_pack_tower"), None);
        let drawn: std::collections::HashSet<Glyph> = ALL.into_iter().collect();
        assert_eq!(drawn.len(), ALL.len());
    }
}
