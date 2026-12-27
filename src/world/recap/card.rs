//! The picture itself: the background darkened where the words are, over it the world's name, the achievements chosen, the
//! numbers. Laid out in points of its own, `SIZE`, whatever the window is; the words are painted by the processor, so what the
//! window shows is what is saved. Words that are long in some language get smaller letters or more lines, they are not cut.

use super::super::advancements::feats::{Badges, Feat};
use super::super::draw::Colors;
use crate::ui::raster::Raster;
use eframe::egui::{self, Color32, FontId, Galley, Rect, epaint, pos2, vec2};
use std::sync::Arc;

pub const SIZE: egui::Vec2 = vec2(1200.0, 675.0);
/// The picture's size in pixels: 1920 × 1080.
pub const PIXELS: [u32; 2] = [1920, 1080];
const SCALE: f32 = 1.6;

const DARK: [u8; 3] = [10, 13, 24];
const LEFT: f32 = 52.0;
const ROOM: f32 = SIZE.x - LEFT * 2.0;
const WHITE: Color32 = Color32::WHITE;
const QUIET: Color32 = Color32::from_rgb(213, 218, 230);
const WARM: Color32 = Color32::from_rgb(255, 227, 194);
const GOLD: Color32 = Color32::from_rgb(255, 210, 122);

/// What is on the picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub over: String, // over the name: what the picture is
    pub name: String, // the world's
    pub about: String, // whose, and from when till when
    pub done: Option<(String, String)>, // how many achievements: the number, its words
    pub feats: Vec<Feat>,
    pub numbers: Vec<(String, String)>, // each and the words under it
}

/// Makes the pictures, one after another: what words and badges it has drawn stays for the next.
pub struct Press {
    raster: Raster,
    badges: Badges,
}

impl Default for Press {
    fn default() -> Press {
        Press { raster: Raster::new(SIZE, SCALE), badges: Badges::default() }
    }
}

impl Press {
    /// The picture over `back` (RGB, `PIXELS`; none: a plain dark one): RGBA.
    pub fn make(&mut self, back: Option<&[u8]>, sheet: &Sheet, colors: &Colors) -> Vec<u8> {
        let title = title(&self.fonts(), sheet);
        let mut px = shaded(back, title.rect());
        loop {
            // The badges' pictures are asked for as they are painted: with new ones, all anew.
            let was = (!sheet.feats.is_empty()).then(|| px.clone());
            let badges = &self.badges;
            self.raster.paint(&mut px, |p| paint(p, sheet, badges));
            match was {
                Some(was) if self.badges.fill(&self.raster.ctx, colors) => px = was,
                _ => return px,
            }
        }
    }

    /// A painter to lay words out with before anything is painted.
    fn fonts(&mut self) -> egui::Painter {
        self.raster.paint(&mut [], |_| ());
        egui::Painter::new(self.raster.ctx.clone(), egui::LayerId::background(), Rect::from_min_size(egui::Pos2::ZERO, SIZE))
    }
}

// ---------- the words ----------

fn words(p: &egui::Painter, text: &str, size: f32, color: Color32, width: f32, rows: usize) -> Arc<Galley> {
    let mut job = epaint::text::LayoutJob::simple(text.to_string(), FontId::proportional(size), color, width);
    job.wrap.max_rows = rows;
    p.layout_job(job)
}

/// Whether a word was cut in two at a row's end, or the text at its own.
fn cut(g: &Galley) -> bool {
    // Japanese and Chinese go on to the next row anywhere.
    let letter = |c: char| c.is_alphabetic() && (c as u32) < 0x2E80 || ('\u{AC00}'..='\u{D7A3}').contains(&c);
    let rows: Vec<String> = g.rows.iter().map(|r| r.text()).collect();
    g.elided || g.rows.iter().zip(rows.windows(2)).any(|(r, w)| !r.ends_with_newline && w[0].chars().last().is_some_and(letter) && w[1].chars().next().is_some_and(letter))
}

/// The first of the sizes and numbers of rows in which the words stand whole; the last, if in none.
fn fitted(p: &egui::Painter, text: &str, color: Color32, width: f32, ways: &[(f32, usize)]) -> Arc<Galley> {
    let mut last = None;
    for &(size, rows) in ways {
        let g = words(p, text, size, color, width, rows);
        if !cut(&g) {
            return g;
        }
        last = Some(g);
    }
    last.unwrap_or_else(|| words(p, text, 12.0, color, width, 1))
}

struct Title {
    over: Arc<Galley>,
    name: Arc<Galley>,
    about: Arc<Galley>,
}

fn title(p: &egui::Painter, s: &Sheet) -> Title {
    // Beside the number at the right, if it is there.
    let room = ROOM - if s.done.is_some() { 300.0 } else { 0.0 };
    Title {
        over: words(p, &s.over, 20.0, WARM, room, 1),
        name: fitted(p, &s.name, WHITE, room, &[(64.0, 1), (54.0, 1), (46.0, 1), (46.0, 2), (38.0, 2), (32.0, 3), (26.0, 4)]),
        about: fitted(p, &s.about, Color32::from_rgb(240, 230, 223), room, &[(22.0, 1), (19.0, 1), (19.0, 2)]),
    }
}

impl Title {
    fn rect(&self) -> Rect {
        let wide = [&self.over, &self.name, &self.about].iter().map(|g| g.size().x).fold(0.0, f32::max);
        Rect::from_min_size(pos2(LEFT, 42.0), vec2(wide, self.over.size().y + self.name.size().y + 4.0 + self.about.size().y))
    }

    fn paint(self, p: &egui::Painter) {
        let mut y = 42.0;
        for (g, gap) in [(self.over, 0.0), (self.name, 4.0), (self.about, 0.0)] {
            let at = pos2(LEFT, y);
            y += g.size().y + gap;
            // A soft shadow: the land under it may be of any colour.
            for (off, k) in [(vec2(0.0, 3.0), 50), (vec2(1.0, 2.0), 60), (vec2(-1.0, 2.0), 60), (vec2(0.0, 1.0), 90)] {
                p.galley_with_override_text_color(at + off, g.clone(), Color32::from_black_alpha(k));
            }
            p.galley(at, g, WHITE);
        }
    }
}

fn paint(p: &egui::Painter, s: &Sheet, badges: &Badges) {
    title(p, s).paint(p);
    if let Some((n, about)) = &s.done {
        let n = words(p, n, 48.0, GOLD, 300.0, 1);
        let about = fitted(p, about, WHITE, 130.0, &[(16.0, 2), (15.0, 3), (13.5, 4)]);
        let size = vec2(n.size().x + 14.0 + about.size().x + 40.0, n.size().y.max(about.size().y) + 14.0);
        let r = Rect::from_min_size(pos2(SIZE.x - LEFT - size.x, 46.0), size);
        p.rect_filled(r, 14.0, dark(0.68));
        p.galley(pos2(r.left() + 20.0, r.center().y - n.size().y / 2.0), n.clone(), WHITE);
        p.galley(pos2(r.left() + 34.0 + n.size().x, r.center().y - about.size().y / 2.0), about, WHITE);
    }
    let mut foot = SIZE.y - 54.0;
    if !s.numbers.is_empty() {
        foot -= numbers(p, &s.numbers, foot) + 24.0;
    }
    if !s.feats.is_empty() {
        feats(p, &s.feats, foot, badges);
    }
    let home = words(p, "modivi.me", 17.0, QUIET, 300.0, 1);
    let at = pos2(SIZE.x - LEFT - home.size().x, SIZE.y - 14.0 - home.size().y);
    logo(p, pos2(at.x - 29.0, at.y + home.size().y / 2.0 - 8.75));
    p.galley(at, home, QUIET);
}

fn dark(alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(DARK[0], DARK[1], DARK[2], (alpha * 255.0) as u8)
}

/// The first letter of Modivi, as the program's own icon has it.
fn logo(p: &egui::Painter, at: egui::Pos2) {
    for (x, y) in crate::ui::logo_cells().0.into_iter().filter(|c| c.0 < 5) {
        p.rect_filled(Rect::from_min_size(at + vec2(x as f32, y as f32) * 2.5, vec2(2.5, 2.5)), 0.0, crate::ui::logo_color(y));
    }
}

/// The numbers in a row whose foot is at `foot`; how high it is.
fn numbers(p: &egui::Painter, all: &[(String, String)], foot: f32) -> f32 {
    const GAP: f32 = 24.0;
    let many = all.len() as f32;
    let big: Vec<Arc<Galley>> = all.iter().map(|n| words(p, &n.0, 44.0, WHITE, f32::INFINITY, 1)).collect();
    let sum = |under: &[Arc<Galley>]| big.iter().zip(under).map(|(a, b)| a.size().x.max(b.size().x)).sum::<f32>();
    // The words under them on one line; where they do not go in, on two and three, as narrow as they must be.
    let mut under: Vec<Arc<Galley>> = all.iter().map(|n| words(p, &n.1, 18.0, QUIET, f32::INFINITY, 1)).collect();
    if sum(&under) + GAP * (many - 1.0) > ROOM {
        let mut most = 240.0;
        while sum(&under) + GAP * (many - 1.0) > ROOM && most > 60.0 {
            most -= 8.0;
            under = all.iter().map(|n| fitted(p, &n.1, QUIET, most, &[(18.0, 2), (16.5, 2), (16.5, 3), (15.0, 3), (14.0, 4)])).collect();
        }
    }
    let gap = if all.len() > 1 { ((ROOM - sum(&under)) / (many - 1.0)).min(84.0) } else { 0.0 };
    // Letters stand in the middle of their line: the space over and under them is not part of the row.
    let (one, two) = (big.iter().map(|g| g.size().y).fold(0.0, f32::max) - 12.0, under.iter().map(|g| g.size().y).fold(0.0, f32::max));
    let (mut x, top) = (LEFT, foot - one - two);
    for (a, b) in big.into_iter().zip(under) {
        let wide = a.size().x.max(b.size().x);
        p.galley(pos2(x, top - 6.0), a, WHITE);
        p.galley(pos2(x, top + one), b, QUIET);
        x += wide + gap;
    }
    one + two
}

/// The achievements in a row whose foot is at `foot`.
fn feats(p: &egui::Painter, all: &[Feat], foot: f32, badges: &Badges) {
    const GAP: f32 = 12.0;
    const BADGE: f32 = 52.0;
    let many = all.len() as f32;
    let wide = ((ROOM - GAP * (many - 1.0)) / many).min(270.0);
    let room = wide - 12.0 * 3.0 - BADGE;
    let text = |f: &Feat| {
        let name = fitted(p, &f.title, WHITE, room, &[(17.0, 2), (15.5, 2), (15.5, 3), (14.0, 3), (13.0, 4), (12.0, 5)]);
        (name, Some(f.day()).filter(|d| !d.is_empty()).map(|d| fitted(p, &d, QUIET, room, &[(15.0, 1), (13.5, 1), (13.5, 2)])))
    };
    let texts: Vec<_> = all.iter().map(text).collect();
    let high = |t: &(Arc<Galley>, Option<Arc<Galley>>)| t.0.size().y + t.1.as_ref().map_or(0.0, |d| d.size().y);
    let row = texts.iter().map(high).fold(BADGE, f32::max) + 20.0;
    for (k, (f, t)) in all.iter().zip(texts).enumerate() {
        let r = Rect::from_min_size(pos2(LEFT + (wide + GAP) * k as f32, foot - row), vec2(wide, row));
        p.rect_filled(r, 14.0, dark(0.62));
        badges.paint(p, pos2(r.left() + 12.0 + BADGE / 2.0, r.center().y), BADGE, f);
        let (left, top) = (r.left() + 24.0 + BADGE, r.center().y - high(&t) / 2.0);
        let under = top + t.0.size().y;
        p.galley(pos2(left, top), t.0, WHITE);
        if let Some(day) = t.1 {
            p.galley(pos2(left, under), day, QUIET);
        }
    }
}

// ---------- the background ----------

/// How light a colour is to the eye, 0 to 1 (WCAG).
fn light(c: [f32; 3]) -> f32 {
    let one = |v: f32| if v <= 10.3 { v / 255.0 / 12.92 } else { ((v / 255.0 + 0.055) / 1.055).powf(2.4) };
    one(c[0]) * 0.2126 + one(c[1]) * 0.7152 + one(c[2]) * 0.0722
}

/// The background as the words need it (RGBA): darker to the bottom and the left, and round the title as much as the land
/// there is light. `title`: where that is, in points.
fn shaded(back: Option<&[u8]>, title: Rect) -> Vec<u8> {
    let [w, h] = PIXELS.map(|v| v as usize);
    let Some(back) = back.filter(|b| b.len() == w * h * 3) else {
        // None yet: a quiet dark one, a little lighter at the top.
        let row = |y: usize| {
            let k = 1.0 - y as f32 / h as f32;
            [16.0 + 20.0 * k, 20.0 + 26.0 * k, 32.0 + 40.0 * k].map(|v| v as u8)
        };
        return (0..h).flat_map(|y| { let [r, g, b] = row(y); [r, g, b, 255].repeat(w) }).collect();
    };
    let ramp = |v: f32, stops: &[(f32, f32)]| {
        let k = stops.iter().position(|s| s.0 >= v).unwrap_or(stops.len() - 1).max(1);
        let (a, b) = (stops[k - 1], stops[k]);
        a.1 + (b.1 - a.1) * ((v - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
    };
    let down: Vec<f32> = (0..h).map(|y| 1.0 - ramp(y as f32 / h as f32, &[(0.0, 0.35), (0.30, 0.0), (0.52, 0.0), (0.74, 0.85), (1.0, 0.95)])).collect();
    let across: Vec<f32> = (0..w).map(|x| 1.0 - ramp(x as f32 / w as f32, &[(0.0, 0.5), (0.45, 0.0), (1.0, 0.0)])).collect();
    // How dark the place of the title must be for its smallest words to read: by the lightest tenth of it.
    let r = [title.left(), title.top(), title.right(), title.bottom()].map(|v| (v * SCALE) as usize);
    let mut seen: Vec<([f32; 3], f32)> = Vec::new();
    for (x, y) in (r[1]..r[3].min(h)).step_by(6).flat_map(|y| (r[0]..r[2].min(w)).step_by(6).map(move |x| (x, y))) {
        let k = down[y] * across[x];
        let c = [0, 1, 2].map(|n| back[(y * w + x) * 3 + n] as f32 * k + DARK[n] as f32 * (1.0 - k));
        seen.push((c, light(c)));
    }
    seen.sort_by(|a, b| a.1.total_cmp(&b.1));
    let brightest = seen.get(seen.len() * 9 / 10).map_or([0.0; 3], |s| s.0);
    let reads = |a: f32| {
        let under = light([0, 1, 2].map(|n| brightest[n] * (1.0 - a) + DARK[n] as f32 * a));
        (light([240.0, 230.0, 223.0]) + 0.05) / (under + 0.05) >= 4.5
    };
    let round = (0..=16).map(|k| k as f32 * 0.05).find(|a| reads(*a)).unwrap_or(0.8);
    let soft = |v: f32, end: f32, over: f32| { let k = 1.0 - ((v - end) / over).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) };
    let col: Vec<f32> = (0..w).map(|x| soft(x as f32 / SCALE, title.right() + 10.0, 260.0)).collect();
    let mut out = vec![255u8; w * h * 4];
    for (y, (from, to)) in back.chunks_exact(w * 3).zip(out.chunks_exact_mut(w * 4)).enumerate() {
        let around = round * soft(y as f32 / SCALE, title.bottom() + 6.0, 150.0);
        for (x, (a, b)) in from.as_chunks::<3>().0.iter().zip(to.as_chunks_mut::<4>().0).enumerate() {
            let k = down[y] * across[x] * (1.0 - around * col[x]);
            for n in 0..3 {
                b[n] = (a[n] as f32 * k + DARK[n] as f32 * (1.0 - k) + 0.5) as u8;
            }
        }
    }
    out
}

/// A picture of any size to look at, RGB: smaller than the whole one, each of its pixels of all that fall in it.
pub fn small(px: &[u8], channels: usize, from: [u32; 2], to: [usize; 2]) -> egui::ColorImage {
    let [w, h] = from.map(|v| v as usize);
    let [tw, th] = [to[0].clamp(1, w), to[1].clamp(1, h)];
    let mut out = Vec::with_capacity(tw * th);
    for y in 0..th {
        let (y0, y1) = (y * h / th, ((y + 1) * h).div_ceil(th));
        for x in 0..tw {
            let (x0, x1) = (x * w / tw, ((x + 1) * w).div_ceil(tw));
            let mut sum = [0u32; 3];
            for row in y0..y1 {
                for c in px[(row * w + x0) * channels..(row * w + x1) * channels].chunks_exact(channels) {
                    (0..3).for_each(|n| sum[n] += c[n] as u32);
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            out.push(Color32::from_rgb((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8));
        }
    }
    egui::ColorImage::new([tw, th], out)
}
