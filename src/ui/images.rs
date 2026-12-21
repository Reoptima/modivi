//! Pictures from the internet — mod icons, screenshots, images in descriptions — for egui.
//! Fetched with the same TLS as everything else, a few at a time, and made small before they reach the screen:
//! a picture in memory takes width × height × 4 bytes, and Modrinth icons are often 512 px or more.
//! The wanted size rides in the address: "…#icon" (128 px), "…#thumb" (360 px), anything else at most 1280 px.
//! A picture for `egui::Image` (and `Context::try_load_texture`) is decoded and made small once, and its pixels go
//! once its texture is made (`reduce_texture_memory`). Icons and an article's pictures are asked for as bytes:
//! made small and kept as PNG. Icons are kept on disk too (small, unchanging) and appear at once next time. Icons
//! not shown for three months leave the disk by themselves, and the folder never grows past 20 MB.

use eframe::egui::{
    self,
    load::{Bytes, BytesLoadResult, BytesLoader, BytesPoll, ImageLoadResult, ImageLoader, ImagePoll, LoadError, SizeHint},
};
use sha1::{Digest, Sha1};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

const WORKERS: usize = 6;
const MAX_BYTES: u64 = 15 << 20;

enum Slot<T> {
    Pending,
    Ready(T),
    Failed(String),
}

impl<T: Clone> Slot<T> {
    /// What a loader says about it; None: not asked for yet.
    fn poll(slot: Option<&Slot<T>>) -> Option<Result<Option<T>, LoadError>> {
        Some(match slot? {
            Slot::Ready(t) => Ok(Some(t.clone())),
            Slot::Failed(e) => Err(LoadError::Loading(e.clone())),
            Slot::Pending => Ok(None),
        })
    }
}

#[derive(Default)]
struct State {
    bytes: HashMap<String, Slot<Arc<[u8]>>>,
    pictures: HashMap<String, Slot<Arc<egui::ColorImage>>>,
    queue: VecDeque<(String, bool)>, // an address, and whether it is wanted decoded
    workers: usize,
}

#[derive(Clone)]
pub struct WebImages {
    cache_dir: PathBuf,
    state: Arc<Mutex<State>>,
}

impl WebImages {
    /// Lets `egui::Image::new("https://…")` work anywhere in the app.
    pub fn install(ctx: &egui::Context, cache_dir: PathBuf) {
        let dir = cache_dir.clone();
        std::thread::spawn(move || prune(&dir));
        let web = WebImages { cache_dir, state: Arc::default() };
        ctx.add_bytes_loader(Arc::new(web.clone()));
        ctx.add_image_loader(Arc::new(web));
        ctx.options_mut(|o| o.reduce_texture_memory = true);
    }

    /// Queues an address and starts a worker, unless enough are at work.
    fn ask(&self, s: &mut State, ctx: &egui::Context, uri: &str, decoded: bool) {
        s.queue.push_back((uri.into(), decoded));
        if s.workers < WORKERS {
            s.workers += 1;
            let (state, dir, ctx) = (self.state.clone(), self.cache_dir.clone(), ctx.clone());
            std::thread::spawn(move || work(state, dir, ctx));
        }
    }
}

/// Removes icons not shown for three months, then the oldest ones while the folder is over 20 MB.
/// A file's time says when the icon was last shown (see `load`).
fn prune(dir: &Path) {
    const LIMIT: u64 = 20 << 20;
    let old = SystemTime::now() - Duration::from_secs(90 * 86400);
    let mut files: Vec<(SystemTime, u64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((m.modified().ok()?, m.len(), e.path()))
        })
        .collect();
    files.sort(); // oldest first
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    for (time, size, path) in files {
        if time > old && total <= LIMIT {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= size;
        }
    }
}

/// Where an icon is kept on disk (icons only: small and unchanging).
fn disk_path(dir: &std::path::Path, uri: &str) -> Option<PathBuf> {
    uri.ends_with("#icon").then(|| dir.join(format!("{:x}", Sha1::digest(uri.as_bytes()))))
}

/// A picture read (turned as its photo says), made to fit `max` × `max` when it is bigger.
fn read_small(bytes: &[u8], max: u32) -> Option<image::DynamicImage> {
    use image::ImageDecoder;
    let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?.into_decoder().ok()?;
    let turn = decoder.orientation().ok()?;
    let mut img = image::DynamicImage::from_decoder(decoder).ok()?;
    img.apply_orientation(turn);
    Some(if img.width() > max || img.height() > max { img.thumbnail(max, max) } else { img })
}

/// The bytes made small, as PNG; small ones, and anything that cannot be read, stay as they are.
fn shrink(bytes: Vec<u8>, max: u32) -> Vec<u8> {
    let Ok(img) = image::load_from_memory(&bytes) else { return bytes };
    if img.width() <= max && img.height() <= max {
        return bytes;
    }
    let mut out = Vec::new();
    match img.thumbnail(max, max).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png) {
        Ok(()) => out,
        Err(_) => bytes,
    }
}

/// A picture's pixels as egui keeps them.
fn pixels(img: image::DynamicImage) -> Arc<egui::ColorImage> {
    let rgba = img.into_rgba8(); // no copy when it is RGBA already
    Arc::new(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

/// Takes queued addresses one by one until none are left.
#[allow(clippy::while_let_loop)] // `let … else` lets the lock go at once; in `while let` a guard taken in the
// condition would live through the body, which locks again
fn work(state: Arc<Mutex<State>>, dir: PathBuf, ctx: egui::Context) {
    loop {
        let Some((uri, decoded)) = state.lock().ok().and_then(|mut s| s.queue.pop_front()) else { break };
        let (url, max) = match uri.rsplit_once('#') {
            Some((url, "icon")) => (url, 128),
            Some((url, "thumb")) => (url, 360),
            _ => (uri.as_str(), 1280),
        };
        let got = crate::net::fetch_bytes(url, MAX_BYTES);
        if decoded {
            let picture = got.and_then(|b| read_small(&b, max).map(pixels).ok_or_else(|| t!("images-error")));
            if let Ok(mut s) = state.lock() {
                s.pictures.insert(uri, picture.map_or_else(Slot::Failed, Slot::Ready));
            }
        } else {
            let got = got.map(|b| shrink(b, max));
            if let (Ok(bytes), Some(path)) = (&got, disk_path(&dir, &uri)) {
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(path, bytes);
            }
            if let Ok(mut s) = state.lock() {
                s.bytes.insert(uri, got.map_or_else(Slot::Failed, |b| Slot::Ready(b.into())));
            }
        }
        ctx.request_repaint();
    }
    if let Ok(mut s) = state.lock() {
        s.workers -= 1;
    }
}

impl BytesLoader for WebImages {
    fn id(&self) -> &str {
        egui::generate_loader_id!(WebImages)
    }

    fn load(&self, ctx: &egui::Context, uri: &str) -> BytesLoadResult {
        if !uri.starts_with("https://") {
            return Err(LoadError::NotSupported);
        }
        let ready = |bytes| BytesPoll::Ready { size: None, bytes: Bytes::Shared(bytes), mime: None };
        let Ok(mut s) = self.state.lock() else { return Err(LoadError::Loading(t!("images-error"))) };
        if let Some(got) = Slot::poll(s.bytes.get(uri)) {
            return got.map(|b| b.map_or(BytesPoll::Pending { size: None }, ready));
        }
        if let Some((bytes, path)) = disk_path(&self.cache_dir, uri).and_then(|p| Some((std::fs::read(&p).ok()?, p))) {
            // Mark it as used, so `prune` keeps it.
            let _ = std::fs::File::options().write(true).open(&path).and_then(|f| f.set_modified(SystemTime::now()));
            let bytes: Arc<[u8]> = bytes.into();
            s.bytes.insert(uri.into(), Slot::Ready(bytes.clone()));
            return Ok(ready(bytes));
        }
        s.bytes.insert(uri.into(), Slot::Pending);
        self.ask(&mut s, ctx, uri, false);
        Ok(BytesPoll::Pending { size: None })
    }

    fn forget(&self, uri: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.bytes.remove(uri);
        }
    }

    fn forget_all(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.bytes.clear();
        }
    }

    fn byte_size(&self) -> usize {
        self.state.lock().map_or(0, |s| s.bytes.values().map(|v| if let Slot::Ready(b) = v { b.len() } else { 0 }).sum())
    }
}

/// `egui::Image` adds a frame's number to a GIF's or WebP's address ("…#0"); only the first frame is shown.
fn first_frame(uri: &str) -> &str {
    uri.rsplit_once('#').filter(|(_, n)| n.parse::<usize>().is_ok()).map_or(uri, |(u, _)| u)
}

impl ImageLoader for WebImages {
    fn id(&self) -> &str {
        concat!(module_path!(), "::WebPictures")
    }

    fn load(&self, ctx: &egui::Context, uri: &str, _: SizeHint) -> ImageLoadResult {
        let uri = first_frame(uri);
        if !uri.starts_with("https://") {
            return Err(LoadError::NotSupported);
        }
        let Ok(mut s) = self.state.lock() else { return Err(LoadError::Loading(t!("images-error"))) };
        if let Some(got) = Slot::poll(s.pictures.get(uri)) {
            return got.map(|p| p.map_or(ImagePoll::Pending { size: None }, |image| ImagePoll::Ready { image }));
        }
        s.pictures.insert(uri.into(), Slot::Pending);
        self.ask(&mut s, ctx, uri, true);
        Ok(ImagePoll::Pending { size: None })
    }

    fn forget(&self, uri: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.pictures.remove(first_frame(uri));
        }
    }

    fn forget_all(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.pictures.clear();
        }
    }

    fn byte_size(&self) -> usize {
        self.state.lock().map_or(0, |s| s.pictures.values().map(|v| if let Slot::Ready(p) = v { p.pixels.len() * 4 } else { 0 }).sum())
    }
}

// ---------- shared textures for all icons ----------

/// Graphics drivers spend about a megabyte on every texture, however small: a hundred separate icons
/// cost ~100 MB. So icons are packed into a few shared textures, "pages" of 4 × 16 cells, and a page is made only
/// once the one before is full: a screen with a dozen icons takes one page of ~2.4 MB, not the ~9.4 MB of all 256
/// cells. Pages, not one texture made taller: an icon's pixels are let go once they are in the texture, and egui
/// cannot copy one texture into another, so a taller one would have to read every icon again. Pages of one size:
/// a page more costs the driver little (measured: 134 icons on three pages took ~2 MB less than on one texture of
/// 256 cells), less than bigger steps would leave empty.
const SLOT: usize = 96;
const COLS: usize = 16;
const ROWS: usize = 4;
const CELLS: usize = COLS * ROWS; // on a page
const PAGES: usize = 4; // at most: 256 icons

#[derive(Default)]
struct Atlas {
    pages: Vec<egui::TextureHandle>,
    slots: HashMap<String, Option<usize>>, // the cell, counted over all pages; None: this icon cannot be shown
    next: usize,
}

static ATLAS: std::sync::LazyLock<Mutex<Atlas>> = std::sync::LazyLock::new(Default::default);

/// Where cell `i` (counted over all pages) is: its page, and its cell there. None past the last page.
fn place(i: usize) -> Option<(usize, usize)> {
    (i < PAGES * CELLS).then_some((i / CELLS, i % CELLS))
}

/// The part of a page that holds its cell `k`.
fn cell_uv(k: usize) -> egui::Rect {
    let (w, h) = (1.0 / COLS as f32, 1.0 / ROWS as f32);
    egui::Rect::from_min_size(egui::pos2((k % COLS) as f32 * w, (k / COLS) as f32 * h), egui::vec2(w, h))
}

impl Atlas {
    /// The page with cell `i` and the part of it with the cell.
    fn shown(&self, i: usize) -> Option<(egui::TextureId, egui::Rect)> {
        let (page, k) = place(i)?;
        Some((self.pages.get(page)?.id(), cell_uv(k)))
    }
}

/// The same for an icon already in a shared texture, and only then: nothing is loaded. For a window that must
/// not bring a texture in by itself (the search over the first page, which keeps them out on purpose).
pub fn icon_shown(url: &str) -> Option<(egui::TextureId, egui::Rect)> {
    let atlas = ATLAS.lock().ok()?;
    atlas.shown((*atlas.slots.get(url)?)?)
}

/// The shared texture with this icon and the part of it with the icon, once the icon has arrived.
pub fn icon(ctx: &egui::Context, url: &str) -> Option<(egui::TextureId, egui::Rect)> {
    let mut atlas = ATLAS.lock().ok()?;
    if let Some(slot) = atlas.slots.get(url) {
        return atlas.shown((*slot)?);
    }
    if ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("tour-offline")).unwrap_or_default()) {
        return None;
    }
    let bytes = match ctx.try_load_bytes(&format!("{url}#icon")) {
        Ok(BytesPoll::Ready { bytes, .. }) => bytes,
        Ok(BytesPoll::Pending { .. }) => return None,
        Err(_) => {
            atlas.slots.insert(url.into(), None);
            return None;
        }
    };
    put(&mut atlas, ctx, url, &bytes)
}

/// Puts a picture into the next free cell, making its page when it is the first cell there.
fn put(atlas: &mut Atlas, ctx: &egui::Context, url: &str, bytes: &[u8]) -> Option<(egui::TextureId, egui::Rect)> {
    let i = atlas.next;
    let Some(((page, k), picture)) = place(i).and_then(|p| Some((p, image::load_from_memory(bytes).ok()?))) else {
        atlas.slots.insert(url.into(), None); // full, or not a picture: the caller draws a letter
        return None;
    };
    // Fit into the cell (bigger or smaller), keeping a 1 px clear edge so cells do not bleed into each other.
    let fit = (SLOT - 2) as u32;
    let small = picture.resize(fit, fit, image::imageops::FilterType::Triangle).to_rgba8();
    let (w, h) = (small.width() as usize, small.height() as usize);
    let (x0, y0) = ((SLOT - w) / 2, (SLOT - h) / 2);
    let mut pixels = egui::ColorImage::filled([SLOT, SLOT], egui::Color32::TRANSPARENT);
    for (n, px) in small.pixels().enumerate() {
        let [r, g, b, a] = px.0;
        pixels.pixels[(y0 + n / w) * SLOT + x0 + n % w] = egui::Color32::from_rgba_unmultiplied(r, g, b, a);
    }
    let options = egui::TextureOptions::LINEAR;
    if page == atlas.pages.len() {
        let blank = egui::ColorImage::filled([SLOT * COLS, SLOT * ROWS], egui::Color32::TRANSPARENT);
        atlas.pages.push(ctx.load_texture(format!("icons-{page}"), blank, options));
    }
    let texture = &mut atlas.pages[page];
    texture.set_partial([k % COLS * SLOT, k / COLS * SLOT], pixels, options);
    let id = texture.id();
    atlas.next += 1;
    atlas.slots.insert(url.into(), Some(i));
    Some((id, cell_uv(k)))
}

// ---------- the pictures of an article ----------

/// At most this many bytes of an article's textures are kept: four or five pictures as wide as the window.
const SHELF_BUDGET: usize = 12 << 20;
/// Pictures decoded at once: each needs its full size in memory for a moment.
const SHELF_WORKERS: usize = 2;

/// The pictures of an article window. Each one is decoded in the background, made no wider than it is drawn,
/// and put straight into a texture of its own: unlike egui's loaders, no copy of its pixels stays in memory
/// (egui keeps the decoded picture next to its texture). Past `SHELF_BUDGET`, the picture drawn longest ago is
/// let go, and loads again when it is scrolled back to. Dropping the shelf (the window closes) lets go of all.
///
/// The bytes come through egui's loaders: pictures built into the program (`Context::include_bytes`) are there at
/// once and cost nothing; pictures from the web come through `WebImages`.
#[derive(Default)]
pub struct Shelf {
    shared: Arc<Mutex<Shared>>,
    drawn: HashMap<String, f64>,              // when each picture was last asked for
    came: HashMap<String, f64>,               // when its texture was first seen, for it to fade in
    sizes: HashMap<String, Option<egui::Vec2>>, // each picture's own size in pixels (None: not a picture)
}

#[derive(Default)]
struct Shared {
    got: HashMap<String, Got>,
    queue: VecDeque<(String, Bytes, u32)>,
    workers: usize,
}

enum Got {
    Loading,
    Ready(egui::TextureHandle, u32), // and how wide it was asked to be
    Failed,
}

impl Shelf {
    /// A picture's own size in pixels. Known at once for pictures built into the program; for pictures from the web
    /// only once they have come (they are not fetched just to be measured).
    pub fn size(&mut self, ctx: &egui::Context, uri: &str) -> Option<egui::Vec2> {
        if let Some(s) = self.sizes.get(uri) {
            return *s;
        }
        if uri.starts_with("https://") {
            return None;
        }
        match ctx.try_load_bytes(uri) {
            Ok(BytesPoll::Ready { bytes, .. }) => self.measure(uri, &bytes),
            _ => None,
        }
    }

    fn measure(&mut self, uri: &str, bytes: &[u8]) -> Option<egui::Vec2> {
        let size = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok()).map(|(w, h)| egui::vec2(w as f32, h as f32));
        self.sizes.insert(uri.into(), size);
        size
    }

    /// The picture's texture, and since when it is there; None while it loads (it is asked for here). `px`: how wide
    /// it is drawn, in pixels: the texture is made no wider (the picture's own width at most).
    pub fn get(&mut self, ctx: &egui::Context, uri: &str, px: u32, now: f64) -> Option<(egui::TextureHandle, f64)> {
        match self.drawn.get_mut(uri) {
            Some(t) => *t = now,
            None => drop(self.drawn.insert(uri.into(), now)),
        }
        // A little to spare: the cover comes closer, and the window may be a few points wider next time.
        let px = px.next_multiple_of(128).clamp(128, 2048);
        let own = self.sizes.get(uri).copied().flatten().map_or(u32::MAX, |s| s.x as u32);
        let shown = match self.shared.lock().ok()?.got.get_mut(uri) {
            // Drawn wider than it was made (a wider window, bigger text): made again, if the picture has more to
            // give. This one shows meanwhile.
            Some(Got::Ready(t, made)) => {
                let again = px > *made && *made < own;
                if again {
                    *made = px;
                }
                Some((t.clone(), again))
            }
            Some(_) => return None,
            None => None,
        };
        if let Some((t, false)) = shown {
            return Some((t, self.came(uri, now)));
        }
        match ctx.try_load_bytes(uri) {
            Ok(BytesPoll::Ready { bytes, .. }) => {
                if !self.sizes.contains_key(uri) {
                    self.measure(uri, &bytes);
                }
                let mut s = self.shared.lock().ok()?;
                if shown.is_none() {
                    s.got.insert(uri.into(), Got::Loading);
                }
                s.queue.push_back((uri.into(), bytes, px));
                if s.workers < SHELF_WORKERS {
                    s.workers += 1;
                    let (shared, ctx) = (self.shared.clone(), ctx.clone());
                    std::thread::spawn(move || shelf_work(shared, ctx));
                }
            }
            Ok(BytesPoll::Pending { .. }) => {} // the loader asks for a frame when it comes
            Err(_) if shown.is_none() => {
                if let Ok(mut s) = self.shared.lock() {
                    s.got.insert(uri.into(), Got::Failed);
                }
            }
            Err(_) => {}
        }
        let t = shown?.0;
        Some((t, self.came(uri, now)))
    }

    /// Since when a picture's texture is there, for it to fade in.
    fn came(&mut self, uri: &str, now: f64) -> f64 {
        match self.came.get(uri) {
            Some(&t) => t,
            None => {
                self.came.insert(uri.into(), now);
                now
            }
        }
    }

    /// The picture cannot be shown (not found, not a picture).
    pub fn failed(&self, uri: &str) -> bool {
        self.shared.lock().is_ok_and(|s| matches!(s.got.get(uri), Some(Got::Failed)))
    }

    /// After a frame: past the budget, the pictures drawn longest ago (and not just now) are let go.
    pub fn trim(&mut self, now: f64) {
        let Ok(mut s) = self.shared.lock() else { return };
        let mut total: usize = s.got.values().map(|g| if let Got::Ready(t, _) = g { t.byte_size() } else { 0 }).sum();
        if total <= SHELF_BUDGET {
            return;
        }
        let mut old: Vec<(f64, String)> = s.got.iter().filter(|(_, g)| matches!(g, Got::Ready(..))).map(|(u, _)| (self.drawn.get(u).copied().unwrap_or(0.0), u.clone())).filter(|(t, _)| *t < now - 0.5).collect();
        old.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, uri) in old {
            if total <= SHELF_BUDGET {
                break;
            }
            if let Some(Got::Ready(t, _)) = s.got.remove(&uri) {
                total -= t.byte_size();
            }
            self.came.remove(&uri);
        }
    }
}

/// Decodes queued pictures one by one until none are left.
#[allow(clippy::while_let_loop)] // `let … else` lets the lock go at once; in `while let` a guard taken in the
// condition would live through the body, which locks again
fn shelf_work(shared: Arc<Mutex<Shared>>, ctx: egui::Context) {
    loop {
        let Some((uri, bytes, px)) = shared.lock().ok().and_then(|mut s| s.queue.pop_front()) else { break };
        // The window closed meanwhile: nothing to make.
        let got = if Arc::strong_count(&shared) > 1 { decode(&bytes, px).map(|img| ctx.load_texture(&uri, img, egui::TextureOptions::LINEAR)) } else { None };
        if let Ok(mut s) = shared.lock() {
            match got {
                Some(t) => drop(s.got.insert(uri, Got::Ready(t, px))),
                // Made again sharper and failed: the one there stays.
                None if matches!(s.got.get(&uri), Some(Got::Ready(..))) => {}
                None => drop(s.got.insert(uri, Got::Failed)),
            }
        }
        ctx.request_repaint();
    }
    if let Ok(mut s) = shared.lock() {
        s.workers -= 1;
    }
}

/// A picture's pixels, no wider than `max` (nor taller than twice that).
fn decode(bytes: &[u8], max: u32) -> Option<egui::ColorImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = if img.width() > max || img.height() > max * 2 { img.resize(max, max * 2, image::imageops::FilterType::Triangle) } else { img };
    let rgba = img.into_rgba8(); // no copy when it is RGBA already
    Some(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture is made no wider than it is drawn, keeping its shape; a small one stays as it is.
    #[test]
    fn article_pictures_shrink() {
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(1000, 500, image::Rgba([10, 200, 90, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        assert_eq!(decode(&png, 640).unwrap().size, [640, 320]);
        assert_eq!(decode(&png, 2048).unwrap().size, [1000, 500]);
        assert!(decode(b"not a picture", 640).is_none());
        // Its size is read from the header alone, before it is decoded.
        assert_eq!(Shelf::default().measure("news:x.png", &png), Some(egui::vec2(1000.0, 500.0)));
    }

    /// A picture for egui is read once into pixels: made to fit, and turned as its photo says (EXIF, as a phone
    /// writes it). A GIF's or WebP's frame number is not part of its address.
    #[test]
    fn pictures_fit_and_turn() {
        use image::ImageEncoder;
        let png = |w: u32, h: u32, exif: Option<Vec<u8>>| {
            let mut out = Vec::new();
            let mut enc = image::codecs::png::PngEncoder::new(&mut out);
            if let Some(e) = exif {
                enc.set_exif_metadata(e).unwrap();
            }
            enc.write_image(&vec![200; (w * h * 4) as usize], w, h, image::ExtendedColorType::Rgba8).unwrap();
            out
        };
        // Orientation 6: shown a quarter turn clockwise.
        let turned = vec![b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0];
        let size = |b: &[u8], max| read_small(b, max).map(|i| (i.width(), i.height()));
        assert_eq!(size(&png(400, 100, None), 1280), Some((400, 100)));
        assert_eq!(size(&png(4000, 1000, None), 1280), Some((1280, 320)));
        assert_eq!(size(&png(400, 100, Some(turned.clone())), 1280), Some((100, 400)));
        assert_eq!(size(&png(4000, 1000, Some(turned)), 1280), Some((320, 1280)), "a big one too");
        assert!(read_small(b"not a picture", 128).is_none());
        assert_eq!(first_frame("https://x/a.gif#0"), "https://x/a.gif");
        assert_eq!(first_frame("https://x/a.png#thumb"), "https://x/a.png#thumb");
    }

    /// Without a window: textures are made and let go of within the budget, the oldest first.
    #[test]
    fn article_pictures_stay_within_budget() {
        let ctx = egui::Context::default();
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(1024, 1024, image::Rgba([0, 0, 0, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let png: &'static [u8] = Box::leak(png.into_boxed_slice());
        let mut shelf = Shelf::default();
        for i in 0..5 {
            let uri = format!("bytes://{i}.png");
            ctx.include_bytes(uri.clone(), png);
            let since = std::time::Instant::now();
            while shelf.get(&ctx, &uri, 1024, i as f64).is_none() {
                assert!(since.elapsed() < Duration::from_secs(20) && !shelf.failed(&uri), "{uri} loads");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        // Five pictures of 4 MB: the two drawn first go.
        shelf.trim(10.0);
        let kept: Vec<bool> = (0..5).map(|i| shelf.shared.lock().unwrap().got.contains_key(&format!("bytes://{i}.png"))).collect();
        assert_eq!(kept, [false, false, true, true, true]);
        assert_eq!(shelf.size(&ctx, "bytes://0.png"), Some(egui::vec2(1024.0, 1024.0)), "its size is still known");
        drop(shelf); // the window closes: all go
    }

    /// Drawn wider later (a wider window, bigger text), a picture is made again sharper, up to its own width.
    #[test]
    fn article_pictures_sharpen_when_drawn_wider() {
        let ctx = egui::Context::default();
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(1000, 500, image::Rgba([0, 0, 0, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        ctx.include_bytes("bytes://wide.png", Box::leak(png.into_boxed_slice()) as &'static [u8]);
        let mut shelf = Shelf::default();
        let mut wait = |px: u32, wide: usize| {
            let since = std::time::Instant::now();
            while shelf.get(&ctx, "bytes://wide.png", px, 0.0).is_none_or(|(t, _)| t.size()[0] != wide) {
                assert!(since.elapsed() < Duration::from_secs(20), "made {wide} wide for {px}");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        wait(200, 256);
        wait(900, 1000);
    }

    /// Icons fill one page after another, and a page is made only once the one before is full.
    #[test]
    fn icon_pages() {
        assert_eq!([0, 63, 64, 130, 255].map(place), [Some((0, 0)), Some((0, 63)), Some((1, 0)), Some((2, 2)), Some((3, 63))]);
        assert_eq!(place(256), None);
        // Cell 17 of a page of 4 rows: the second in the second row.
        assert_eq!(cell_uv(17), egui::Rect::from_min_size(egui::pos2(1.0 / 16.0, 0.25), egui::vec2(1.0 / 16.0, 0.25)));
        assert_eq!(cell_uv(63).max, egui::pos2(1.0, 1.0), "the last cell ends at the page's corner");

        let ctx = egui::Context::default();
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 30, 30, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let mut atlas = Atlas::default();
        let put_all = |atlas: &mut Atlas, from: usize, to: usize| (from..to).for_each(|n| assert!(put(atlas, &ctx, &n.to_string(), &png).is_some()));
        let sizes = |a: &Atlas| a.pages.iter().map(|t| t.size()).collect::<Vec<_>>();
        assert!(put(&mut atlas, &ctx, "broken", b"not a picture").is_none());
        assert!(atlas.pages.is_empty(), "no page for a picture that cannot be read");
        put_all(&mut atlas, 0, 1);
        assert_eq!(sizes(&atlas), [[1536, 384]], "the first icon makes a page of 4 rows, not the whole texture");
        assert_eq!(atlas.shown(0), Some((atlas.pages[0].id(), cell_uv(0))));
        put_all(&mut atlas, 1, 64);
        assert_eq!(atlas.pages.len(), 1);
        ctx.tex_manager().write().take_delta().clear(); // no renderer here to take them
        put_all(&mut atlas, 64, 82);
        assert_eq!(sizes(&atlas), [[1536, 384]; 2], "the 65th icon makes the second page");
        assert_eq!(atlas.shown(atlas.slots["81"].unwrap()), Some((atlas.pages[1].id(), cell_uv(17))));
        let mut delta = ctx.tex_manager().write().take_delta();
        let last = delta.set.get(&atlas.pages[1].id()).and_then(|d| d.last()).map(|d| d.pos);
        delta.clear();
        assert_eq!(last, Some(Some([96, 96])), "cell 17 of the second page is drawn there");
        put_all(&mut atlas, 82, 129);
        assert_eq!(sizes(&atlas), [[1536, 384]; 3], "past 128 icons, a third page");
        put_all(&mut atlas, 129, 256);
        assert_eq!(sizes(&atlas), [[1536, 384]; 4]);
        assert!(put(&mut atlas, &ctx, "256", &png).is_none(), "all full: the first letter is drawn");
        assert_eq!((atlas.slots["256"], atlas.slots["broken"]), (None, None));
    }

    #[test]
    fn forgets_old_icons() {
        let dir = crate::testkit::temp("icons");
        let ago = |days: u64| SystemTime::now() - Duration::from_secs(days * 86400);
        for (name, days) in [("fresh", 1), ("month", 30), ("old", 100)] {
            let f = std::fs::File::create(dir.join(name)).unwrap();
            f.set_modified(ago(days)).unwrap();
        }
        prune(&dir);
        let left: Vec<bool> = ["fresh", "month", "old"].iter().map(|n| dir.join(n).exists()).collect();
        assert_eq!(left, [true, true, false]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
