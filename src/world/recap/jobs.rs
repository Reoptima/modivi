//! What the picture's window has made in the background: the player's numbers, the places, each place's square, the map, the
//! picture itself; and what comes of it.

use super::card::{self, Press, Sheet};
use super::numbers::{self, Number};
use super::places::{self, Kind, Place};
use super::{Back, Look, Print, Recap, SMALL, Said, THREADS, What, above, angle, own};
use crate::ui::raster;
use crate::world::advancements::feats;
use crate::world::draw::{Colors, Dim};
use crate::world::view3d::still::{self, Land, Model};
use crate::world::{Win, layers, marks};
use eframe::egui::{self, ColorImage};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// A place's square to make for the card.
pub struct Square {
    pub world: PathBuf,
    pub dim: Dim,
    pub at: [f32; 3],
    pub cut: (Option<i32>, Option<i32>),
    pub land: Land,
    pub threads: usize,
    pub stop: Arc<AtomicBool>,
    pub rate: bool, // the ways to look at it are to be found too
}

pub(in crate::world) enum Job {
    Player { world: PathBuf, who: String, file: Option<PathBuf> },
    Places(places::Ask),
    Square(What, Square),
    Above(above::Ask),
    Whole(What, Look, Vec<u8>),
    Own(Vec<u8>, u32, u32),
    Print { press: Box<Press>, back: Option<Arc<Vec<u8>>>, want: Print },
    Out { press: Box<Press>, back: Option<Arc<Vec<u8>>>, sheet: Sheet, copy: bool },
}

/// A background whole (RGB) and small.
pub struct Ground(Arc<Vec<u8>>, ColorImage);

pub enum Told {
    Player(Vec<Number>, Option<i64>),
    Places(Vec<Place>),
    /// The place's square and, asked for, the ways to look at it; none: there is nothing there.
    Square(What, Option<Box<Model>>, Option<Vec<angle::Angle>>),
    Whole(What, Option<Look>, Ground),
    Shot(Option<Result<Ground, String>>), // none: the player took none
    Print(Box<Press>, Box<Print>, ColorImage),
    Copy(Box<Press>, ColorImage),
    Saved(Box<Press>, Result<PathBuf, String>),
}

impl Job {
    pub fn make(self, world: &str, colors: &Colors) -> Told {
        match self {
            Job::Player { world, who, file } => {
                let stats = marks::stats(&world, &who);
                Told::Player(stats.as_ref().map(numbers::read).unwrap_or_default(), file.and_then(|f| feats::first(&f)))
            }
            Job::Places(ask) => Told::Places(ask.make(colors)),
            Job::Square(what, s) => {
                let (at, roofed) = (s.at, s.dim.id == marks::NETHER);
                let ask = still::Ask { world: s.world, dim: s.dim, at, cut: s.cut, land: s.land, threads: s.threads, stop: s.stop };
                let Some(model) = ask.make(crate::world::mob::era(), colors) else { return Told::Square(what, None, s.rate.then(Vec::new)) };
                let ways = s.rate.then(|| {
                    let (room, origin) = model.room();
                    let aim = angle::aim(room, origin, at, roofed);
                    angle::angles(room, origin, aim)
                });
                Told::Square(what, Some(Box::new(model)), ways)
            }
            Job::Above(ask) => Told::Whole(What::Map, None, Ground::of(ask.make(colors))),
            Job::Whole(what, look, px) => Told::Whole(what, Some(look), Ground::of(rgb(&px))),
            Job::Own(px, w, h) => match raster::cover(px, w, h, card::PIXELS) {
                Some(px) => Told::Whole(What::Own, None, Ground::of(rgb(&px))),
                None => Told::Shot(None),
            },
            Job::Print { mut press, back, want } => {
                let px = press.make(back.as_deref().map(Vec::as_slice), &want.sheet, colors);
                let small = card::small(&px, 4, card::PIXELS, want.size);
                Told::Print(press, Box::new(want), small)
            }
            Job::Out { mut press, back, sheet, copy } => {
                let px = press.make(back.as_deref().map(Vec::as_slice), &sheet, colors);
                let [w, h] = card::PIXELS;
                if copy {
                    return Told::Copy(press, ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px));
                }
                Told::Saved(press, save(&crate::os::downloads(), world, &rgb(&px)))
            }
        }
    }
}

impl Ground {
    fn of(px: Vec<u8>) -> Ground {
        let small = card::small(&px, 3, card::PIXELS, SMALL.map(|v| v as usize));
        Ground(Arc::new(px), small)
    }
}

fn rgb(px: &[u8]) -> Vec<u8> {
    px.as_chunks::<4>().0.iter().flat_map(|c| [c[0], c[1], c[2]]).collect()
}

/// Writes the picture (RGB) into the folder under a name nothing there has.
pub fn save(dir: &Path, world: &str, px: &[u8]) -> Result<PathBuf, String> {
    let path = layers::free_name(dir, world, &t!("recap-file")).ok_or_else(|| t!("world_layers-picture-none"))?;
    let [w, h] = card::PIXELS;
    let mut file = std::io::Cursor::new(Vec::new());
    image::write_buffer_with_format(&mut file, px, w, h, image::ExtendedColorType::Rgb8, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    std::fs::write(&path, file.into_inner()).map_err(|e| crate::fault::told(&e.to_string()))?;
    Ok(path)
}

/// The player's own screenshot as a background.
pub fn screenshot(path: &Path) -> Result<Ground, String> {
    // A screen's width is a few thousand pixels: a picture past this would take gigabytes of memory to open.
    const MOST: u64 = 80_000_000;
    let open = || image::ImageReader::open(path).and_then(image::ImageReader::with_guessed_format);
    let kind = || t!("recap-shot-kind");
    let (w, h) = open().map_err(|e| crate::fault::told(&e.to_string()))?.into_dimensions().map_err(|_| kind())?;
    if w as u64 * h as u64 > MOST {
        return Err(t!("recap-shot-big"));
    }
    let px = open().map_err(|e| crate::fault::told(&e.to_string()))?.decode().map_err(|_| kind())?.into_rgba8().into_raw();
    raster::cover(px, w, h, card::PIXELS).map(|px| Ground::of(rgb(&px))).ok_or_else(kind)
}

/// What is to be made in the background now for the window.
pub(in crate::world) fn all(w: &mut Win) -> Vec<Job> {
    let Some(mut r) = w.recap.take() else { return Vec::new() };
    let threads = if w.live.gives_way() { 1 } else { THREADS };
    let mut out = Vec::new();
    if !r.asked && w.dims.is_some() {
        r.asked = true;
        begin(w, &mut r, threads, &mut out);
    }
    out.extend(own::taken(w, &mut r));
    if r.own.is_none() {
        out.extend(r.drive(threads));
        out.extend(r.print());
    }
    w.recap = Some(r);
    out
}

/// The window has just opened: the player's numbers are read and the places looked for.
fn begin(w: &Win, r: &mut Recap, threads: usize, out: &mut Vec<Job>) {
    let who = r.whose.as_ref().map(|p| p.uuid.clone()).unwrap_or_default();
    out.push(Job::Player { world: w.dir.clone(), who: who.clone(), file: r.whose.as_ref().and_then(|p| p.file.clone()) });
    let mut dims = Vec::new();
    for dim in w.dims.iter().flatten() {
        let cut = w.cut_of(&dim.id);
        let mut seen = places::Seen { dim: dim.clone(), cut, kept: w.kept_of(&dim.id, cut.1), known: Vec::new(), stays: places::Stays::new() };
        // What the map knows of it is not read again.
        if let Some(m) = w.map.as_ref().filter(|m| m.dim.id == dim.id) {
            for (key, area) in m.areas.iter().filter(|a| !m.stale.contains(a.0)) {
                places::stays(*key, area, &mut seen.stays);
                seen.known.push(*key);
            }
            if let Ok(mut land) = r.land.lock() {
                land.insert(dim.id.clone(), m.tiles.iter().filter(|t| (t.1.slice, t.1.depth) == cut && !m.stale.contains(t.0)).map(|t| (*t.0, t.1.clone())).collect());
            }
        }
        r.dims.push((dim.clone(), cut));
        dims.push(seen);
    }
    let (player, spawn) = places::Ask::of(&w.layer, &who);
    out.push(Job::Places(places::Ask { world: w.dir.clone(), who, player, spawn, dims, land: r.land.clone(), threads, stop: r.stop.clone() }));
}

impl Recap {
    /// The places are known: a background of each, the map, and what the player may take themselves.
    fn places(&mut self, all: Vec<Place>, w: &Win) -> Vec<Job> {
        self.known = true;
        self.pass = all.iter().map(|p| What::Place(p.kind)).collect();
        self.backs = all.iter().map(|p| Back::new(What::Place(p.kind), Some((p.dim, p.at)))).collect();
        // The map round home; without one, round the place loved, the last, the world's spawn, else where it is looked at.
        let round = [Kind::Home, Kind::Loved, Kind::Last, Kind::Start].iter().find_map(|k| all.iter().find(|p| p.kind == *k));
        let round = round.map(|p| (p.dim, (p.at[0] as f64, p.at[2] as f64))).or_else(|| w.map.as_ref().map(|m| (w.dim, (m.view.x, m.view.z))));
        let mut out = Vec::new();
        if let Some((k, at)) = round
            && let Some((dim, cut)) = self.dims.get(k).cloned()
        {
            self.backs.push(Back::new(What::Map, Some((k, [at.0 as f32, f32::NAN, at.1 as f32]))));
            self.backs.push(Back::new(What::Own, None));
            let threads = if w.live.gives_way() { 1 } else { THREADS };
            out.push(Job::Above(above::Ask { dim, at, cut, sight: w.fair.on.then_some(w.fair.sight), threads, stop: self.stop.clone() }));
        }
        self.backs.push(Back::new(What::Shot, None));
        if self.flat {
            self.flatten();
        }
        out
    }

    fn small(&mut self, ctx: &egui::Context, what: What, img: ColorImage) {
        let [w, h] = SMALL.map(|v| v as usize);
        let strip = self.strip.get_or_insert_with(|| ctx.load_texture("recap-strip", ColorImage::filled([w * 6, h], egui::Color32::from_rgb(24, 28, 40)), egui::TextureOptions::LINEAR));
        strip.set_partial([what.slot() * w, 0], img, egui::TextureOptions::LINEAR);
    }

    fn ground(&mut self, ctx: &egui::Context, what: What, look: Option<Look>, g: Ground) {
        let Some(b) = self.back_mut(what) else { return };
        if look.is_some() && b.asked == look {
            b.asked = None;
        }
        // Another side was wanted meanwhile: that one comes yet.
        if b.look != look {
            return;
        }
        b.has = look;
        b.came(g.0);
        self.small(ctx, what, g.1);
    }
}

/// What was made has come; more to make because of it.
pub(in crate::world) fn arrived(w: &mut Win, id: u64, told: Told, ctx: &egui::Context) -> Vec<Job> {
    let Some(mut r) = w.recap.take_if(|r| r.id == id) else { return Vec::new() };
    let mut out = Vec::new();
    match told {
        Told::Player(numbers, first) => (r.numbers, r.first) = (Some(numbers), first),
        Told::Places(all) => out = r.places(all, w),
        Told::Square(what, model, ways) => {
            r.making = None;
            let open = |r: &Recap, b: &Back| b.place.is_some_and(|p| r.dims[p.0].0.id != marks::NETHER && r.dims[p.0].0.id != marks::END);
            if let Some(ways) = ways {
                let sky = r.back(what).is_some_and(|b| open(&r, b)) && ways.iter().any(|a| !a.under);
                r.back_mut(what).into_iter().for_each(|b| b.ways(ways.clone(), sky));
            }
            let some = r.back(what).is_some_and(|b| !b.rated.is_empty());
            r.ready = model.filter(|_| some && !r.flat).map(|m| (what, m));
        }
        Told::Whole(what, look, g) => {
            r.ground(ctx, what, look, g);
            if what == What::Own {
                r.chosen = Some(what);
            }
        }
        Told::Shot(got) => {
            r.picking = false;
            match got {
                Some(Ok(g)) => {
                    r.ground(ctx, What::Shot, None, g);
                    (r.chosen, r.bad) = (Some(What::Shot), None);
                }
                Some(Err(e)) => r.bad = Some(e),
                None => {}
            }
        }
        Told::Print(press, print, img) => {
            r.press = Some(press);
            r.print = Some(*print);
            match &mut r.shown {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                None => r.shown = Some(ctx.load_texture("recap", img, egui::TextureOptions::LINEAR)),
            }
        }
        Told::Copy(press, img) => {
            r.press = Some(press);
            ctx.copy_image(img);
            r.said = Some(Said::Copied);
        }
        Told::Saved(press, how) => {
            r.press = Some(press);
            r.said = Some(match how {
                Ok(path) => Said::Saved(path),
                Err(e) => Said::Failed(e),
            });
        }
    }
    w.recap = Some(r);
    out
}
