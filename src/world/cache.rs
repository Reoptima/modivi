//! The summary of a world's regions, kept on the disk between openings of its window: for each region file what the
//! trim needs (`cut::Area`) and its smallest picture. Reading a big world takes from seconds to minutes; its summary
//! is read in a few hundredths of a second, and only the regions whose files changed since are read again.
//!
//! One file per dimension, in `modivi/maps/` of the game folder: about 13 KB a region before packing, 2–3 KB after.
//! A region is taken from it only while its files (land, creatures, points of interest) have the size and time they
//! had; the whole summary is not used with another Modivi, other mods or another game's jar (colours and the
//! blueprints of structures come from them), nor for another height of the map.

use crate::world::cut::Area;
use crate::world::draw::{Gap, Tile};
use eframe::egui::Color32;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What the file starts with; the number goes up when what is kept, or how it is worked out, changes.
const MAGIC: &[u8; 8] = b"MDVMAP07";

/// A region as the summary keeps it.
pub struct Entry {
    pub key: (i32, i32),
    pub area: Box<Area>,
    pub tile: Tile, // the smallest picture, at the summary's height
}

/// The summaries hold for these: this Modivi, and the game's jar and mod files (by their size and time).
pub fn key(jars: &[PathBuf]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (MAGIC, env!("CARGO_PKG_VERSION")).hash(&mut h);
    for j in jars {
        let m = std::fs::metadata(j).ok();
        (j, m.as_ref().map(|m| m.len()), m.and_then(|m| m.modified().ok())).hash(&mut h);
    }
    h.finish()
}

/// The summary of dimension `dim` of world folder `world` (`home`: the game's `modivi` folder).
pub fn path(home: &Path, world: &Path, dim: &str) -> PathBuf {
    let world = world.file_name().unwrap_or_default().to_string_lossy();
    home.join("maps").join(format!("{world}.{}.bin", dim.replace([':', '/', '\\'], "_")))
}

fn time(t: Option<SystemTime>) -> (u64, u32) {
    t.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or((0, 0), |d| (d.as_secs(), d.subsec_nanos()))
}

/// A region file's size and time now (0 when it is not there).
fn now_of(path: &Path) -> (u64, (u64, u32)) {
    std::fs::metadata(path).map_or((0, (0, 0)), |m| (m.len(), time(m.modified().ok())))
}

/// The lists the regions' facts number into (`Area::biome`, `Area::starts`): the window's, as they were.
pub struct Lists {
    pub biomes: Vec<String>,
    pub structures: Vec<String>,
}

fn put_list(raw: &mut Vec<u8>, list: &[String]) {
    raw.extend((list.len() as u32).to_le_bytes());
    for s in list {
        raw.extend((s.len() as u16).to_le_bytes());
        raw.extend(s.as_bytes());
    }
}

fn take_list(r: &mut Bytes) -> Option<Vec<String>> {
    (0..r.u32()?).map(|_| r.u16().and_then(|n| r.take(n as usize)).map(|b| String::from_utf8_lossy(b).into_owned())).collect()
}

/// The summary as bytes, before packing: `regions` are (region, its facts, its smallest picture); `span`: the lowest
/// and highest block of the dimension's chunks. Made where the regions are (a copy of them), packed and written
/// elsewhere (`write`).
pub fn summary(key: u64, slice: Option<i32>, span: (i32, i32), lists: &Lists, regions: &[((i32, i32), &Area, &Tile)]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(4096 + regions.len() * 16_500);
    raw.extend(MAGIC);
    raw.extend(key.to_le_bytes());
    raw.push(slice.is_some() as u8);
    raw.extend(slice.unwrap_or(0).to_le_bytes());
    raw.extend(span.0.to_le_bytes());
    raw.extend(span.1.to_le_bytes());
    put_list(&mut raw, &lists.biomes);
    put_list(&mut raw, &lists.structures);
    raw.extend((regions.len() as u32).to_le_bytes());
    for ((rx, rz), a, t) in regions {
        raw.extend(rx.to_le_bytes());
        raw.extend(rz.to_le_bytes());
        let (secs, nanos) = time(a.modified);
        raw.extend(a.len.to_le_bytes());
        raw.extend(secs.to_le_bytes());
        raw.extend(nanos.to_le_bytes());
        raw.extend(a.big.to_le_bytes());
        for (len, _) in &a.beside {
            raw.extend(len.to_le_bytes());
        }
        a.inhabited.iter().for_each(|v| raw.extend(v.to_le_bytes()));
        raw.extend(a.sectors);
        raw.extend(a.finds);
        raw.extend(a.state);
        for (_, sectors) in &a.beside {
            raw.extend(&sectors[..]);
        }
        a.saved.iter().for_each(|v| raw.extend(v.to_le_bytes()));
        raw.extend(a.biome);
        raw.extend((a.starts.len() as u32).to_le_bytes());
        for (name, bb) in &a.starts {
            raw.extend(name.to_le_bytes());
            bb.iter().for_each(|v| raw.extend(v.to_le_bytes()));
        }
        raw.extend((a.spawners.len() as u32).to_le_bytes());
        a.spawners.iter().flatten().for_each(|v| raw.extend(v.to_le_bytes()));
        raw.extend((t.side as u32).to_le_bytes());
        t.px.iter().for_each(|c| raw.extend(c.to_array()));
        // The land's heights (for the 3D view's far land); none known: i16::MIN.
        (0..t.px.len()).for_each(|i| raw.extend(t.heights.get(i).copied().unwrap_or(i16::MIN).to_le_bytes()));
        // The air under the land's top, where there is any (most worlds: nowhere).
        raw.extend((t.gaps.len() as u32).to_le_bytes());
        for (at, g) in &t.gaps {
            raw.extend(at.to_le_bytes());
            raw.extend(g.under.to_le_bytes());
            raw.extend(g.ground.to_le_bytes());
            raw.extend(g.color);
        }
    }
    raw
}

/// Packs a summary and writes it next to the old one, then puts it in its place.
pub fn write(path: &Path, raw: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("bin.new");
    let mut z = flate2::write::DeflateEncoder::new(std::io::BufWriter::new(std::fs::File::create(&temp)?), flate2::Compression::fast());
    z.write_all(raw)?;
    z.finish()?.flush()?;
    std::fs::rename(&temp, path)
}

/// Reads the summary of the regions of dimension folder `dim`: the ones whose files are as they were, if the summary
/// was made with `key` at height `slice`; the span it kept. The biomes and structures are numbered anew by `biome`
/// and `structure` (the window's lists). Nothing for a summary that is not there or not right.
pub fn load(path: &Path, key: u64, slice: Option<i32>, dim: &Path, mut biome: impl FnMut(&str) -> u8, mut structure: impl FnMut(&str) -> u16) -> Option<(Vec<Entry>, (i32, i32))> {
    let packed = std::fs::read(path).ok()?;
    let mut raw = Vec::new();
    flate2::read::DeflateDecoder::new(&packed[..]).take(256 << 20).read_to_end(&mut raw).ok()?;
    let mut r = Bytes(&raw);
    (r.take(8)? == MAGIC && r.u64()? == key).then_some(())?;
    let (has, at) = (r.take(1)?[0] == 1, r.i32()?);
    (if has { Some(at) } else { None } == slice).then_some(())?;
    let span = (r.i32()?, r.i32()?);
    // The numbers in the file, as the window numbers them now.
    let biomes: Vec<u8> = take_list(&mut r)?.iter().map(|b| biome(b)).collect();
    let structures: Vec<u16> = take_list(&mut r)?.iter().map(|s| structure(s)).collect();
    let mut out = Vec::new();
    for _ in 0..r.u32()? {
        let (rx, rz) = (r.i32()?, r.i32()?);
        let mut a = Box::new(Area::default());
        a.len = r.u64()?;
        let (secs, nanos) = (r.u64()?, r.u32()?);
        // Spoilt on the disk it may be no time at all: adding that up would close Modivi at every opening of the world.
        a.modified = if secs > 0 { Some(UNIX_EPOCH.checked_add(Duration::from_secs(secs))?.checked_add(Duration::from_nanos(nanos.into()))?) } else { None };
        a.big = r.u64()?;
        let lens = [r.u64()?, r.u64()?];
        for v in a.inhabited.iter_mut() {
            *v = u32::from_le_bytes(r.take(4)?.try_into().ok()?);
        }
        a.sectors.copy_from_slice(r.take(1024)?);
        a.finds.copy_from_slice(r.take(1024)?);
        a.state.copy_from_slice(r.take(1024)?);
        for (b, len) in a.beside.iter_mut().zip(lens) {
            b.0 = len;
            b.1.copy_from_slice(r.take(1024)?);
        }
        for v in a.saved.iter_mut() {
            *v = r.u16()?;
        }
        for (v, &b) in a.biome.iter_mut().zip(r.take(1024)?) {
            *v = if b == 0 { 0 } else { biomes.get(b as usize - 1).copied().unwrap_or(0) };
        }
        for _ in 0..r.u32()? {
            let name = structures.get(r.u16()? as usize).copied().unwrap_or(0);
            a.starts.push((name, [r.i32()?, r.i32()?, r.i32()?, r.i32()?, r.i32()?, r.i32()?]));
        }
        for _ in 0..r.u32()? {
            a.spawners.push([r.i32()?, r.i32()?, r.i32()?]);
        }
        let side = r.u32()? as usize;
        let px: Vec<Color32> = r.take(side.checked_mul(side * 4)?)?.as_chunks::<4>().0.iter().map(|c| Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3])).collect();
        let heights: Vec<i16> = r.take(side * side * 2)?.as_chunks::<2>().0.iter().map(|h| i16::from_le_bytes(*h)).collect();
        let n = r.u32()? as usize;
        let gaps: Vec<(u32, Gap)> = r
            .take(n.checked_mul(11)?)?
            .as_chunks::<11>()
            .0
            .iter()
            .map(|g| (u32::from_le_bytes([g[0], g[1], g[2], g[3]]), Gap { under: i16::from_le_bytes([g[4], g[5]]), ground: i16::from_le_bytes([g[6], g[7]]), color: [g[8], g[9], g[10]] }))
            .collect();
        if !gaps.is_sorted_by_key(|g| g.0) || gaps.last().is_some_and(|g| g.0 as usize >= side * side) {
            return None; // not as written
        }
        // Only while its files are as they were.
        let name = format!("r.{rx}.{rz}.mca");
        let same = now_of(&dim.join("region").join(&name)) == (a.len, (secs, nanos))
            && crate::world::cut::FOLDERS[1..].iter().enumerate().all(|(k, f)| now_of(&dim.join(f).join(&name)).0 == a.beside[k].0);
        if same && secs > 0 {
            out.push(Entry { key: (rx, rz), area: a, tile: Tile { side, px, heights, gaps } });
        }
    }
    Some((out, span))
}

/// Bytes read one after another.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = (self.0.get(..n)?, self.0.get(n..)?);
        self.0 = b;
        Some(a)
    }

    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A summary spoilt on the disk, with no time where a region file's time was: nothing is taken from it.
    #[test]
    fn a_time_that_is_none() {
        let w = crate::testkit::temp("summary-time");
        let tile = Tile { side: 0, px: vec![], heights: vec![], gaps: vec![] };
        let mut raw = summary(7, None, (0, 1), &Lists { biomes: vec![], structures: vec![] }, &[((0, 0), &Area::default(), &tile)]);
        let at = 8 + 8 + 1 + 4 + 8 + 4 + 4 + 4 + 8 + 8; // the head, the empty lists, how many regions; its place and size
        raw[at..at + 12].fill(0xFF);
        write(&w.join("x.bin"), &raw).unwrap();
        assert!(load(&w.join("x.bin"), 7, None, &w, |_| 0, |_| 0).is_none());
        let _ = std::fs::remove_dir_all(&w);
    }

    /// A made-up dimension of two region files: its summary written and read back the same; a region whose file
    /// changed since is read again (left out); another key or height, or a broken file, give nothing.
    #[test]
    fn summaries_kept_and_checked() {
        let w = crate::testkit::temp("summary");
        let dim = w.join("world");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        let chunk = crate::world::chunk::tests::chunk_118(7997, "minecraft:full", true, vec![]);
        for name in ["r.0.0.mca", "r.1.0.mca"] {
            std::fs::write(dim.join("region").join(name), crate::world::region::tests::region(&[(0, 2, crate::world::region::tests::zlib(&chunk), 1)])).unwrap();
        }
        let mut areas = [crate::world::cut::Area::scan(&dim, 0, 0, None, |_, _, _, _| {}), crate::world::cut::Area::scan(&dim, 1, 0, None, |_, _, _, _| {})];
        // Its biome and structure as the window numbered them then: second in its lists.
        (areas[0].biome[0], areas[0].starts, areas[0].spawners) = (2, vec![(1, [1, 2, 30, 40, -60, 70])], vec![[5, 6, 7]]);
        let lists = Lists { biomes: vec!["minecraft:plains".into(), "minecraft:desert".into()], structures: vec!["a:x".into(), "minecraft:village_plains".into()] };
        let tile = Tile { side: 32, px: (0..1024).map(|i| Color32::from_rgb(i as u8, 2, 3)).collect(), heights: (0..1024).map(|i| i as i16 - 64).collect(), gaps: vec![(5, Gap { under: 280, ground: 62, color: [1, 2, 3] }), (900, Gap { under: 40, ground: i16::MIN, color: [4, 5, 6] })] };
        let file = path(&w.join("modivi"), &w.join("saves/Мир 1"), "minecraft:overworld");
        assert!(file.ends_with("maps/Мир 1.minecraft_overworld.bin"));
        write(&file, &summary(7, None, (-64, 320), &lists, &[((0, 0), &areas[0], &tile), ((1, 0), &areas[1], &tile)])).unwrap();
        // Now the window numbers the desert 1 and the village 5.
        let load = |key, slice| load(&file, key, slice, &dim, |b| if b == "minecraft:desert" { 1 } else { 9 }, |s| if s == "minecraft:village_plains" { 5 } else { 0 });
        let (got, span) = load(7, None).unwrap();
        assert_eq!((got.len(), span), (2, (-64, 320)));
        let a = &got[0].area;
        assert_eq!((a.inhabited[0], a.finds[0], a.state[0], a.len, a.modified), (7997, crate::world::chunk::DIAMOND, areas[0].state[0], areas[0].len, areas[0].modified));
        assert_eq!((a.saved[0], a.biome[0], a.biome[1], &a.starts[..], &a.spawners[..]), (areas[0].saved[0], 1, 0, &[(5, [1, 2, 30, 40, -60, 70])][..], &[[5, 6, 7]][..]));
        assert_eq!((&got[0].tile.px, &got[0].tile.heights, &got[0].tile.gaps), (&tile.px, &tile.heights, &tile.gaps));
        assert!(load(8, None).is_none() && load(7, Some(40)).is_none(), "another key or height");
        // A region file written since: read again.
        std::fs::write(dim.join("region/r.1.0.mca"), crate::world::region::tests::region(&[(0, 2, crate::world::region::tests::zlib(&chunk), 1), (1, 2, crate::world::region::tests::zlib(&chunk), 1)])).unwrap();
        let (got, _) = load(7, None).unwrap();
        assert_eq!(got.iter().map(|e| e.key).collect::<Vec<_>>(), [(0, 0)]);
        std::fs::write(&file, b"not a summary").unwrap();
        assert!(load(7, None).is_none());
        let _ = std::fs::remove_dir_all(&w);
    }

    /// A region file held by another program while it is read is not kept in the summary as read (it would look
    /// empty until the file changes): the next opening reads it again.
    #[cfg(windows)]
    #[test]
    fn a_busy_region_is_read_again() {
        use std::os::windows::fs::OpenOptionsExt;
        let w = crate::testkit::temp("summary-busy");
        let dim = w.join("world");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        let chunk = crate::world::chunk::tests::chunk_118(7997, "minecraft:full", true, vec![]);
        let land = dim.join("region/r.0.0.mca");
        std::fs::write(&land, crate::world::region::tests::region(&[(0, 2, crate::world::region::tests::zlib(&chunk), 1)])).unwrap();
        let lists = Lists { biomes: Vec::new(), structures: Vec::new() };
        let tile = Tile { side: 1, px: vec![Color32::BLACK], heights: Vec::new(), gaps: Vec::new() };
        let file = w.join("modivi/maps/world.bin");
        let kept = |a: &Area| {
            write(&file, &summary(7, None, (0, 0), &lists, &[((0, 0), a, &tile)])).unwrap();
            load(&file, 7, None, &dim, |_| 0, |_| 0).unwrap().0.len()
        };
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&land).unwrap(); // nobody else may read it
        let busy = Area::scan(&dim, 0, 0, None, |_, _, _, _| {});
        drop(held);
        assert_eq!(kept(&busy), 0);
        assert_eq!(kept(&Area::scan(&dim, 0, 0, None, |_, _, _, _| {})), 1);
        let _ = std::fs::remove_dir_all(&w);
    }
}
