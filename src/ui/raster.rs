//! Words and shapes laid out by egui apart from the window and painted by the processor into a picture: as big as the picture
//! is, whatever the window's own size, and none of its letters go into the window's texture.

use eframe::egui::{self, ColorImage, TextureId, epaint, pos2};
use std::collections::HashMap;

pub struct Raster {
    pub ctx: egui::Context,
    textures: HashMap<TextureId, (ColorImage, bool)>, // and whether it is drawn pixel by pixel
    size: egui::Vec2, // in points
    scale: f32,
}

impl Raster {
    /// For pictures of `size` points, `scale` pixels each.
    pub fn new(size: egui::Vec2, scale: f32) -> Raster {
        let ctx = egui::Context::default();
        crate::i18n::fonts(&ctx, crate::i18n::current());
        super::emoji::setup(&ctx);
        ctx.set_theme(egui::Theme::Dark);
        Raster { ctx, textures: HashMap::new(), size, scale }
    }

    /// The picture's size in pixels.
    pub fn pixels(&self) -> [usize; 2] {
        [self.size.x, self.size.y].map(|v| (v * self.scale).round() as usize)
    }

    /// Paints what `add` draws over `px`: the picture's pixels (`pixels`), RGBA with nothing seen through.
    pub fn paint(&mut self, px: &mut [u8], mut add: impl FnMut(&egui::Painter)) {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, self.size);
        let mut input = egui::RawInput { screen_rect: Some(screen), max_texture_side: Some(4096), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(self.scale);
        let mut out = self.ctx.run_ui(input, |ui| add(ui.painter()));
        for (id, delta) in out.textures_delta.set.drain().flat_map(|(id, all)| all.into_iter().map(move |d| (id, d))) {
            let egui::ImageData::Color(img) = &delta.image;
            match (delta.pos, self.textures.get_mut(&id)) {
                (Some([x, y]), Some((all, _))) => {
                    for (j, row) in img.pixels.chunks_exact(img.width().max(1)).enumerate() {
                        let k = (j + y) * all.width() + x;
                        all.pixels[k..k + row.len()].copy_from_slice(row);
                    }
                }
                _ => {
                    self.textures.insert(id, ((**img).clone(), delta.options.magnification == egui::TextureFilter::Nearest));
                }
            }
        }
        for id in out.textures_delta.free.drain() {
            self.textures.remove(&id);
        }
        let [w, h] = self.pixels();
        for one in self.ctx.tessellate(out.shapes, self.scale) {
            let epaint::Primitive::Mesh(mesh) = one.primitive else { continue };
            let Some((texture, near)) = self.textures.get(&mesh.texture_id) else { continue };
            let clip = one.clip_rect * self.scale;
            let side = |v: f32, most: usize| (v.round().max(0.0) as usize).min(most);
            let clip = [side(clip.left(), w), side(clip.top(), h), side(clip.right(), w), side(clip.bottom(), h)];
            for t in mesh.indices.as_chunks::<3>().0 {
                triangle(px, w, clip, [0, 1, 2].map(|k| mesh.vertices[t[k] as usize]), self.scale, texture, *near);
            }
        }
    }
}

/// One triangle: the pixels whose middle is in it, so two that share an edge share no pixel.
fn triangle(px: &mut [u8], w: usize, clip: [usize; 4], v: [epaint::Vertex; 3], scale: f32, texture: &ColorImage, near: bool) {
    let p = v.map(|v| pos2(v.pos.x * scale, v.pos.y * scale));
    let (a, b) = (p[1] - p[0], p[2] - p[0]);
    let det = a.x * b.y - a.y * b.x;
    if det.abs() < 1e-9 {
        return;
    }
    let first = |v: f32| (v - 0.5).ceil().max(0.0) as usize; // the first pixel whose middle is not before `v`
    let (low, high) = p.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.y), m.1.max(p.y)));
    let one = (v[0].uv == v[1].uv && v[1].uv == v[2].uv).then(|| texel(texture, v[0].uv, true));
    let even = v[0].color == v[1].color && v[1].color == v[2].color;
    for y in first(low).max(clip[1])..first(high).min(clip[3]) {
        let mid = y as f32 + 0.5;
        // Where the line through the pixels' middles goes in and out.
        let (mut from, mut to) = (f32::MAX, f32::MIN);
        for (m, n) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
            if (m.y <= mid) != (n.y <= mid) {
                let x = m.x + (mid - m.y) / (n.y - m.y) * (n.x - m.x);
                (from, to) = (from.min(x), to.max(x));
            }
        }
        for x in first(from.min(1e6)).max(clip[0])..first(to).min(clip[2]) {
            let d = pos2(x as f32 + 0.5, mid) - p[0];
            let i = ((d.x * b.y - d.y * b.x) / det).clamp(0.0, 1.0);
            let j = ((a.x * d.y - a.y * d.x) / det).clamp(0.0, 1.0 - i);
            let mix = |f: &dyn Fn(usize) -> f32| f(0) * (1.0 - i - j) + f(1) * i + f(2) * j;
            let c = one.unwrap_or_else(|| texel(texture, pos2(mix(&|k| v[k].uv.x), mix(&|k| v[k].uv.y)), near));
            let tint = |n: usize| if even { v[0].color[n] as f32 } else { mix(&|k| v[k].color[n] as f32) };
            let alpha = tint(3) * c[3] / 255.0;
            if alpha <= 0.0 && c[..3].iter().all(|c| *c <= 0.0) {
                continue;
            }
            let at = (y * w + x) * 4;
            for n in 0..3 {
                px[at + n] = (tint(n) * c[n] / 255.0 + px[at + n] as f32 * (1.0 - alpha / 255.0)).round().min(255.0) as u8;
            }
        }
    }
}

fn texel(t: &ColorImage, uv: egui::Pos2, near: bool) -> [f32; 4] {
    let [w, h] = t.size;
    let at = |x: usize, y: usize| t.pixels[y.min(h - 1) * w + x.min(w - 1)].to_array().map(f32::from);
    if near {
        return at((uv.x * w as f32) as usize, (uv.y * h as f32) as usize);
    }
    let (x, y) = ((uv.x * w as f32 - 0.5).max(0.0), (uv.y * h as f32 - 0.5).max(0.0));
    let (i, j) = (x as usize, y as usize);
    let (dx, dy) = (x.fract(), y.fract());
    let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
    std::array::from_fn(|n| (a[n] * (1.0 - dx) + b[n] * dx) * (1.0 - dy) + (c[n] * (1.0 - dx) + d[n] * dx) * dy)
}

/// A picture of `w` × `h` made to fill `to` whole: cut in the middle, made smaller or bigger evenly. RGBA.
pub fn cover(px: Vec<u8>, w: u32, h: u32, to: [u32; 2]) -> Option<Vec<u8>> {
    let img = image::RgbaImage::from_raw(w, h, px)?;
    let k = (w as f64 / to[0] as f64).min(h as f64 / to[1] as f64);
    let (cw, ch) = (((to[0] as f64 * k).round() as u32).clamp(1, w), ((to[1] as f64 * k).round() as u32).clamp(1, h));
    if (cw, ch) == (to[0], to[1]) && (w, h) == (cw, ch) {
        return Some(img.into_raw());
    }
    let part = image::imageops::crop_imm(&img, (w - cw) / 2, (h - ch) / 2, cw, ch).to_image();
    drop(img);
    // Smaller: of all the pixels that fall in one; bigger: the game's squares stay squares when it is by much.
    let out = if k >= 1.0 { image::imageops::thumbnail(&part, to[0], to[1]) } else { image::imageops::resize(&part, to[0], to[1], if k < 0.5 { image::imageops::FilterType::Nearest } else { image::imageops::FilterType::Triangle }) };
    Some(out.into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, vec2};

    /// A square is painted where it is, its pixels once each (its two triangles share an edge), and what is half seen
    /// through lets half of what is under it through; words leave a mark.
    #[test]
    fn painted_by_the_processor() {
        let mut r = Raster::new(vec2(40.0, 20.0), 2.0);
        assert_eq!(r.pixels(), [80, 40]);
        let mut px = [200, 200, 200, 255].repeat(80 * 40);
        r.ctx.global_style_mut(|s| s.visuals.window_shadow = egui::Shadow::NONE);
        r.paint(&mut px, |p| {
            let mut m = egui::Mesh::default();
            m.add_colored_rect(egui::Rect::from_min_size(pos2(5.0, 5.0), vec2(10.0, 10.0)), Color32::from_black_alpha(128));
            p.add(m);
        });
        let at = |px: &[u8], x: usize, y: usize| px[(y * 80 + x) * 4];
        for (x, y) in (0..40).flat_map(|y| (0..80).map(move |x| (x, y))) {
            let inside = (10..30).contains(&x) && (10..30).contains(&y);
            assert_eq!(at(&px, x, y), if inside { 100 } else { 200 }, "{x} {y}");
        }
        let was = px.clone();
        r.paint(&mut px, |p| {
            p.text(pos2(22.0, 4.0), egui::Align2::LEFT_TOP, "M", egui::FontId::proportional(12.0), Color32::WHITE);
        });
        assert!(px.chunks(4).zip(was.chunks(4)).filter(|(a, b)| a != b).count() > 20);
    }

    /// Any picture fills the place: its middle, nothing pulled out of shape.
    #[test]
    fn covers_whole() {
        // A tall one, its top and bottom rows red.
        let mut px = [0, 255, 0, 255].repeat(16 * 40);
        px[..64].copy_from_slice(&[255, 0, 0, 255].repeat(16));
        px[16 * 39 * 4..].copy_from_slice(&[255, 0, 0, 255].repeat(16));
        let out = cover(px, 16, 40, [32, 18]).unwrap();
        assert_eq!(out.len(), 32 * 18 * 4);
        assert!(out.chunks(4).all(|c| c == [0, 255, 0, 255]));
        assert!(cover(vec![0; 3], 5, 5, [2, 2]).is_none());
    }
}
