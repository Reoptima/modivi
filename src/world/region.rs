//! Region files (`r.<x>.<z>.mca`): how the game keeps 32 × 32 chunks in one file. Read for the world's map, and
//! written anew without the chunks a trim takes away — every chunk that stays is copied byte for byte, and the new
//! file is read back and checked before it may replace the old one.
//!
//! The format (minecraft.wiki, "Region file format", and the game's `RegionFile`):
//! - two 4 KiB sectors of header: 1024 big-endian locations (3 bytes of sector offset, 1 byte of sector count) and
//!   1024 big-endian timestamps; chunk `i` is at `x = i % 32`, `z = i / 32` inside the region;
//! - a chunk: a big-endian length (of what follows, padding not counted), one byte of compression, the packed NBT;
//!   each chunk starts on a sector and is padded to whole sectors;
//! - compression 1 gzip, 2 zlib (what the game writes), 3 none, 4 LZ4 (since 24w04a), 127 a named custom one
//!   (since 24w05a, for servers); plus 128 when the chunk did not fit in 255 sectors and lies in `c.<x>.<z>.mcc`
//!   next to the region file, with the length field set to 1.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const SECTOR: usize = 4096;
const HEADER: usize = 2 * SECTOR;

/// No chunk unpacks to more than this; a bigger one is broken (or made to fill the memory), not read.
const UNPACKED_LIMIT: usize = 64 << 20;

/// Where a chunk is in its region file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slot {
    pub offset: u32, // in sectors from the start of the file; 0: no chunk
    pub sectors: u8,
    pub time: u32, // when the game last wrote it (seconds since 1970)
}

impl Slot {
    pub fn here(&self) -> bool {
        self.offset != 0 || self.sectors != 0
    }
}

/// The header: the 1024 slots. A file shorter than the header (the game was stopped while making it) has no chunks.
pub fn slots(b: &[u8]) -> Vec<Slot> {
    let at = |k: usize| b.get(k..k + 4).map_or(0, |s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]));
    (0..1024)
        .map(|i| {
            if b.len() < HEADER {
                return Slot::default();
            }
            let loc = at(i * 4);
            Slot { offset: loc >> 8, sectors: (loc & 0xFF) as u8, time: at(SECTOR + i * 4) }
        })
        .collect()
}

/// The slots of a region file, from its first 8 KiB.
pub fn read_slots(path: &Path) -> std::io::Result<Vec<Slot>> {
    let mut head = Vec::with_capacity(HEADER);
    fs::File::open(path)?.take(HEADER as u64).read_to_end(&mut head)?;
    Ok(slots(&head))
}

/// "r.-1.2.mca" -> (-1, 2).
pub fn coords(name: &str) -> Option<(i32, i32)> {
    let mut p = name.strip_prefix("r.")?.strip_suffix(".mca")?.split('.');
    let (x, z) = (p.next()?.parse().ok()?, p.next()?.parse().ok()?);
    p.next().is_none().then_some((x, z))
}

/// The region files of a folder (`region`, `entities`, `poi`): (region x, z, path, size in bytes).
pub fn files(dir: &Path) -> Vec<(i32, i32, PathBuf, u64)> {
    let mut out: Vec<(i32, i32, PathBuf, u64)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let (x, z) = coords(&e.file_name().to_string_lossy())?;
            let m = e.metadata().ok().filter(|m| m.is_file())?;
            Some((x, z, e.path(), m.len()))
        })
        .collect();
    out.sort_by_key(|f| (f.0, f.1));
    out
}

/// The file of a big chunk that did not fit in its region file.
pub fn external(dir: &Path, cx: i32, cz: i32) -> PathBuf {
    dir.join(format!("c.{cx}.{cz}.mcc"))
}

/// Why a chunk could not be read.
#[derive(Debug, PartialEq)]
pub enum Bad {
    Place,       // its place in the header is outside the file, or its length does not fit
    External,    // its .mcc file is missing or unreadable
    Compression(u8), // a compression the game does not have, or a server's own (127)
    Unpack,      // the packed bytes are broken
}

/// A chunk as it is stored: its compression (without the "external" flag) and its packed bytes, as they lie in the
/// region file's window (or, for a big chunk, as read from its .mcc file).
pub struct Raw<'a> {
    pub kind: u8,
    pub data: std::borrow::Cow<'a, [u8]>,
    pub external: bool, // it came from its .mcc file
}

/// A region file read a megabyte at a time: the chunks are read in the order they lie in it, so one read serves
/// many of them (a chunk read on its own is two calls into the system, and a big world has a million chunks).
pub struct Window {
    file: fs::File,
    pub len: u64,
    start: u64,
    buf: Vec<u8>,
    filled: usize,
    least: usize, // bytes read at a time
}

impl Window {
    /// `buf` is a buffer to reuse (from the region read before).
    pub fn open(path: &Path, buf: Vec<u8>) -> std::io::Result<Window> {
        Window::sized(path, buf, 1 << 20)
    }

    /// For a few chunks of the file: `least` bytes at a time.
    pub fn sized(path: &Path, buf: Vec<u8>, least: usize) -> std::io::Result<Window> {
        let file = fs::File::open(path)?;
        let len = file.metadata()?.len();
        Ok(Window { file, len, start: 0, buf, filled: 0, least })
    }

    pub fn into_buf(self) -> Vec<u8> {
        self.buf
    }

    /// `n` bytes at `at`; None past the end of the file.
    fn bytes(&mut self, at: u64, n: usize) -> Option<&[u8]> {
        if at.checked_add(n as u64)? > self.len {
            return None;
        }
        if at < self.start || at + n as u64 > self.start + self.filled as u64 {
            let want = (n.max(self.least) as u64).min(self.len - at) as usize;
            if self.buf.len() < want {
                self.buf.resize(want, 0);
            }
            self.file.seek(SeekFrom::Start(at)).ok()?;
            self.file.read_exact(&mut self.buf[..want]).ok()?;
            (self.start, self.filled) = (at, want);
        }
        let from = (at - self.start) as usize;
        Some(&self.buf[from..from + n])
    }
}

/// Bytes `at..at+4` as a big-endian length of what follows (the compression byte and the data).
fn length(b: &[u8]) -> Option<usize> {
    usize::try_from(i32::from_be_bytes(b.get(..4)?.try_into().ok()?)).ok()
}

/// Reads one chunk from an open region file; `dir`, `cx`, `cz` find the .mcc of a big one.
pub fn read_raw<'a>(w: &'a mut Window, slot: Slot, dir: &Path, cx: i32, cz: i32) -> Result<Raw<'a>, Bad> {
    let start = slot.offset as u64 * SECTOR as u64;
    let room = slot.sectors as usize * SECTOR;
    if slot.offset < 2 || slot.sectors == 0 {
        return Err(Bad::Place);
    }
    let head: [u8; 5] = w.bytes(start, 5).ok_or(Bad::Place)?.try_into().map_err(|_| Bad::Place)?;
    let len = length(&head).ok_or(Bad::Place)?;
    if len == 0 || len + 4 > room {
        return Err(Bad::Place);
    }
    let kind = head[4];
    if kind & 0x80 != 0 {
        let data = fs::read(external(dir, cx, cz)).map_err(|_| Bad::External)?;
        return Ok(Raw { kind: kind & 0x7F, data: data.into(), external: true });
    }
    let data = w.bytes(start + 5, len - 1).ok_or(Bad::Place)?;
    Ok(Raw { kind, data: data.into(), external: false })
}

/// A chunk's NBT, unpacked.
pub fn unpack(raw: &Raw) -> Result<Vec<u8>, Bad> {
    let mut out = Vec::new();
    unpack_into(raw, &mut out)?;
    Ok(out)
}

/// A chunk's NBT, unpacked into `out` (emptied first): a reader of many chunks keeps one buffer for all of them
/// instead of making and dropping a new one of a hundred kilobytes for each.
pub fn unpack_into(raw: &Raw, out: &mut Vec<u8>) -> Result<(), Bad> {
    out.clear();
    let read = |r: &mut dyn Read, out: &mut Vec<u8>| r.take(UNPACKED_LIMIT as u64 + 1).read_to_end(out).ok().filter(|&n| n <= UNPACKED_LIMIT);
    match raw.kind {
        1 => read(&mut flate2::read::GzDecoder::new(&raw.data[..]), out).ok_or(Bad::Unpack)?,
        2 => read(&mut flate2::read::ZlibDecoder::new(&raw.data[..]), out).ok_or(Bad::Unpack)?,
        3 => {
            out.extend_from_slice(&raw.data);
            0
        }
        4 => lz4_stream(&raw.data, out).ok_or(Bad::Unpack)?,
        k => return Err(Bad::Compression(k)),
    };
    Ok(())
}

/// The LZ4 the game writes: lz4-java's `LZ4BlockOutputStream`. Blocks of "LZ4Block", a token (0x10 stored, 0x20
/// LZ4, in the high half), the packed and the unpacked length and a checksum (little-endian), then the data; an
/// empty block ends it. The checksums are not looked at: the map only shows the chunk, and a trim copies it as is.
fn lz4_stream(mut b: &[u8], out: &mut Vec<u8>) -> Option<usize> {
    while !b.is_empty() {
        let head = b.get(..21)?;
        if &head[..8] != b"LZ4Block" {
            return None;
        }
        let le = |k: usize| usize::try_from(i32::from_le_bytes([head[k], head[k + 1], head[k + 2], head[k + 3]])).ok();
        let (packed, size) = (le(9)?, le(13)?);
        b = &b[21..];
        if packed == 0 && size == 0 {
            break;
        }
        if out.len() + size > UNPACKED_LIMIT {
            return None;
        }
        let data = b.get(..packed)?;
        b = &b[packed..];
        match head[8] & 0xF0 {
            0x10 if packed == size => out.extend_from_slice(data),
            0x20 => lz4_block(data, size, out)?,
            _ => return None,
        }
    }
    Some(out.len())
}

/// One LZ4 block (the plain block format: literals, then a match back into what is already written).
fn lz4_block(src: &[u8], size: usize, out: &mut Vec<u8>) -> Option<()> {
    let (start, mut i) = (out.len(), 0);
    let more = |i: &mut usize, mut n: usize| -> Option<usize> {
        if n == 15 {
            loop {
                let b = *src.get(*i)?;
                *i += 1;
                n += b as usize;
                if b != 255 {
                    break;
                }
            }
        }
        Some(n)
    };
    while i < src.len() {
        let token = src[i];
        i += 1;
        let lit = more(&mut i, (token >> 4) as usize)?;
        out.extend_from_slice(src.get(i..i + lit)?);
        i += lit;
        if i == src.len() {
            break; // the last sequence has only literals
        }
        let back = u16::from_le_bytes([*src.get(i)?, *src.get(i + 1)?]) as usize;
        i += 2;
        let len = more(&mut i, (token & 15) as usize)? + 4;
        if back == 0 || back > out.len() - start || out.len() - start + len > size {
            return None;
        }
        let from = out.len() - back;
        for k in 0..len {
            out.push(out[from + k]); // a match may overlap what it copies: byte by byte
        }
    }
    (out.len() - start == size).then_some(())
}

/// What `rewrite` found to do with a region file.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Same,               // none of its chunks is to go
    Gone,               // all of its chunks go: the whole file goes
    New(PathBuf, u64),  // the new file, written next to the old one and checked; how many bytes smaller
}

/// Why a region file was left as it is.
#[derive(Debug, PartialEq)]
pub enum Refused {
    Unreadable,  // the file could not be read
    Broken,      // a chunk that stays has a wrong place in the header: it could not be copied faithfully
    Changed,     // the file changed while it was being read (the game is writing)
    Unwritable,  // the new file could not be written next to it
    Differs,     // the new file, read back, is not what it should be
}

/// The temporary new file next to a region file.
pub fn temp_of(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.modivi-new"))
}

/// A chunk's stored bytes (its length field, compression byte and data), checked against its slot.
fn stored(b: &[u8], s: Slot) -> Option<&[u8]> {
    let start = s.offset as usize * SECTOR;
    if s.offset < 2 || s.sectors == 0 {
        return None;
    }
    let len = length(b.get(start..)?)?;
    if len == 0 || len + 4 > s.sectors as usize * SECTOR {
        return None;
    }
    b.get(start..start + 4 + len)
}

/// Writes region file `path` anew without the chunks `drop(i)` says go (`i` = x + 32 z inside the region), next to
/// it as `temp_of(path)`. Every chunk that stays is copied byte for byte with its timestamp; the file is read back
/// and compared chunk by chunk before it is called ready. The old file is not touched.
pub fn rewrite(path: &Path, drop: impl Fn(usize) -> bool) -> Result<Outcome, Refused> {
    let meta = |p: &Path| fs::metadata(p).ok().map(|m| (m.len(), m.modified().ok()));
    let before = meta(path).ok_or(Refused::Unreadable)?;
    let old = fs::read(path).map_err(|_| Refused::Unreadable)?;
    let slots = slots(&old);
    let (mut kept, mut dropped) = (Vec::new(), false);
    for (i, s) in slots.iter().enumerate().filter(|(_, s)| s.here()) {
        if drop(i) {
            dropped = true;
        } else {
            kept.push((i, stored(&old, *s).ok_or(Refused::Broken)?));
        }
    }
    if !dropped {
        return Ok(Outcome::Same);
    }
    if kept.is_empty() {
        return Ok(Outcome::Gone);
    }
    // The chunks in the order they had in the file, packed one after another.
    kept.sort_by_key(|(i, _)| slots[*i].offset);
    let mut new = vec![0u8; HEADER];
    for (i, bytes) in &kept {
        let (at, sectors) = (new.len() / SECTOR, bytes.len().div_ceil(SECTOR));
        new.extend_from_slice(bytes);
        new.resize(new.len().next_multiple_of(SECTOR), 0);
        new[i * 4..i * 4 + 4].copy_from_slice(&(((at as u32) << 8) | sectors as u32).to_be_bytes());
        new[SECTOR + i * 4..SECTOR + i * 4 + 4].copy_from_slice(&slots[*i].time.to_be_bytes());
    }
    let temp = temp_of(path);
    // A file of this name older than a few minutes is left by a trim cut short (Modivi closed between the writing and
    // the swap): kept, it would refuse this region for ever. A fresh one may be another Modivi's at work: left alone.
    let stale = fs::metadata(&temp).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|age| age.as_secs() > 600));
    if stale {
        let _ = fs::remove_file(&temp);
    }
    let mut f = fs::File::create_new(&temp).map_err(|_| Refused::Unwritable)?;
    let written = (|| {
        std::io::Write::write_all(&mut f, &new)?;
        f.sync_all()
    })();
    std::mem::drop(f);
    let fail = |why| {
        let _ = fs::remove_file(&temp);
        Err(why)
    };
    if written.is_err() {
        return fail(Refused::Unwritable);
    }
    if meta(path) != Some(before) {
        return fail(Refused::Changed);
    }
    // Read back from the disk and checked against the old file itself, not against what was meant to be written.
    let Ok(back) = fs::read(&temp) else { return fail(Refused::Differs) };
    let ok = back.len() % SECTOR == 0
        && slots_match(&old, &back, &slots, |i| kept.iter().any(|(k, _)| *k == i));
    if !ok {
        return fail(Refused::Differs);
    }
    Ok(Outcome::New(temp, old.len().saturating_sub(back.len()) as u64))
}

/// The new file holds exactly the chunks that stay, each byte for byte as in the old one and with its timestamp,
/// and nothing where the others were.
fn slots_match(old: &[u8], new: &[u8], before: &[Slot], stays: impl Fn(usize) -> bool) -> bool {
    let after = slots(new);
    (0..1024).all(|i| {
        if stays(i) {
            after[i].time == before[i].time && stored(new, after[i]).is_some_and(|b| Some(b) == stored(old, before[i]))
        } else {
            !after[i].here() && after[i].time == 0
        }
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    /// A made-up region file: chunk `i` gets `payload` stored with compression `kind` (128 and up: in a .mcc).
    pub(crate) fn region(chunks: &[(usize, u8, Vec<u8>, u32)]) -> Vec<u8> {
        let mut b = vec![0u8; HEADER];
        for (i, kind, data, time) in chunks {
            let at = b.len() / SECTOR;
            let body = if kind & 0x80 != 0 { Vec::new() } else { data.clone() };
            b.extend(((body.len() + 1) as i32).to_be_bytes());
            b.push(*kind);
            b.extend(&body);
            let sectors = (b.len() - at * SECTOR).div_ceil(SECTOR);
            b.resize(b.len().next_multiple_of(SECTOR), 0);
            b[i * 4..i * 4 + 4].copy_from_slice(&(((at as u32) << 8) | sectors as u32).to_be_bytes());
            b[SECTOR + i * 4..SECTOR + i * 4 + 4].copy_from_slice(&time.to_be_bytes());
        }
        b
    }

    pub(crate) fn zlib(b: &[u8]) -> Vec<u8> {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(b).unwrap();
        z.finish().unwrap()
    }

    fn read_all(path: &Path) -> Vec<Option<Result<Vec<u8>, Bad>>> {
        let (rx, rz) = coords(&path.file_name().unwrap().to_string_lossy()).unwrap();
        let slots = read_slots(path).unwrap();
        let mut w = Window::open(path, Vec::new()).unwrap();
        let dir = path.parent().unwrap();
        slots
            .iter()
            .enumerate()
            .map(|(i, s)| s.here().then(|| read_raw(&mut w, *s, dir, rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32).and_then(|r| unpack(&r))))
            .collect()
    }

    /// An LZ4 block made by hand: three literals, a match that overlaps itself, five more literals; then one with
    /// a literal run long enough to need an extra length byte.
    fn lz4_blocks() -> (Vec<u8>, Vec<u8>) {
        let mut stream = Vec::new();
        let mut block = |method: u8, packed: &[u8], size: usize| {
            stream.extend(b"LZ4Block");
            stream.push(method | 6);
            stream.extend((packed.len() as i32).to_le_bytes());
            stream.extend((size as i32).to_le_bytes());
            stream.extend(0i32.to_le_bytes()); // checksum: not checked
            stream.extend(packed);
        };
        let mut a = vec![0x35, b'a', b'b', b'c', 3, 0, 0x50];
        a.extend(b"xyzwv");
        block(0x20, &a, 17);
        let mut long = vec![0xF0, 5];
        long.extend(b"twenty letters, yes!");
        block(0x20, &long, 20);
        block(0x10, b"stored", 6);
        block(0x10, &[], 0); // the end
        let mut want = b"abcabcabcabcxyzwv".to_vec();
        want.extend(b"twenty letters, yes!stored");
        (stream, want)
    }

    #[test]
    fn every_compression_is_read() {
        let nbt = crate::world::nbt::write::file(crate::world::nbt::write::V::C(vec![("InhabitedTime", crate::world::nbt::write::V::L(42))]));
        let (lz4, lz4_plain) = lz4_blocks();
        let mut plain = Vec::new();
        lz4_stream(&lz4, &mut plain).unwrap();
        assert_eq!(plain, lz4_plain);
        let dir = crate::testkit::temp("region-read");
        let big = zlib(&nbt);
        fs::write(external(&dir, 32 + 4, -32), &big).unwrap(); // chunk 4 of region (1, -1)
        let file = region(&[
            (0, 1, crate::world::nbt::write::gzip(&nbt), 1),
            (1, 2, zlib(&nbt), 2),
            (2, 3, nbt.clone(), 3),
            (3, 4, lz4.clone(), 4),
            (4, 2 | 0x80, Vec::new(), 5),
            (5, 127, b"\x00\x09ex:secret".to_vec(), 6),
            (6, 2 | 0x80, Vec::new(), 7), // its .mcc is missing
            (7, 2, b"not zlib".to_vec(), 8),
        ]);
        let path = dir.join("r.1.-1.mca");
        fs::write(&path, &file).unwrap();
        let got = read_all(&path);
        for (i, g) in got.iter().enumerate().take(5) {
            assert_eq!(g.as_ref().unwrap().as_ref().ok(), Some(if i == 3 { &lz4_plain } else { &nbt }), "chunk {i}");
        }
        assert_eq!(got[5], Some(Err(Bad::Compression(127))));
        assert_eq!(got[6], Some(Err(Bad::External)));
        assert_eq!(got[7], Some(Err(Bad::Unpack)));
        assert!(got[8..].iter().all(Option::is_none));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A header that points past the end, a length longer than the chunk's sectors, a file shorter than the header:
    /// errors, not a crash or a read of something else.
    #[test]
    fn broken_places_are_errors() {
        let dir = crate::testkit::temp("region-broken");
        let mut file = region(&[(0, 3, vec![10, 0, 0, 0], 1), (1, 3, vec![10, 0, 0, 0], 1)]);
        file[4..8].copy_from_slice(&((900u32 << 8) | 1).to_be_bytes()); // chunk 1: far past the end
        let at = 2 * SECTOR;
        file[at..at + 4].copy_from_slice(&(SECTOR as i32 * 3).to_be_bytes()); // chunk 0: longer than its sector
        let path = dir.join("r.0.0.mca");
        fs::write(&path, &file).unwrap();
        let got = read_all(&path);
        assert_eq!((got[0].as_ref().unwrap().as_ref().err(), got[1].as_ref().unwrap().as_ref().err()), (Some(&Bad::Place), Some(&Bad::Place)));
        assert!(slots(&file[..100]).iter().all(|s| !s.here()), "shorter than the header: no chunks");
        assert_eq!(coords("r.-3.12.mca"), Some((-3, 12)));
        assert_eq!(coords("r.1.2.3.mca"), None);
        assert_eq!(coords("r.a.2.mca"), None);
        let _ = fs::remove_dir_all(&dir);
    }

    /// The new file keeps every other chunk byte for byte, with its timestamp, in whatever compression it had,
    /// and a chunk in a .mcc stays pointing at it. The old file is not touched.
    #[test]
    fn a_rewrite_keeps_the_rest_byte_for_byte() {
        let dir = crate::testkit::temp("region-rewrite");
        let (lz4, _) = lz4_blocks();
        let big: Vec<u8> = (0..9000u32).map(|i| (i * 7 % 251) as u8).collect(); // more than two sectors
        let chunks = vec![
            (0, 2, zlib(b"zero"), 100),
            (5, 1, crate::world::nbt::write::gzip(b"five"), 105),
            (31, 3, big.clone(), 131),
            (32, 4, lz4, 132),
            (1023, 2 | 0x80, Vec::new(), 999),
            (600, 2, zlib(b"goes"), 600),
            (601, 127, b"\x00\x02ex".to_vec(), 601),
        ];
        let old = region(&chunks);
        let path = dir.join("r.0.0.mca");
        fs::write(&path, &old).unwrap();
        let out = rewrite(&path, |i| i == 600 || i == 601).unwrap();
        let Outcome::New(temp, freed) = out else { panic!("{out:?}") };
        assert_eq!(fs::read(&path).unwrap(), old, "the old file is not touched");
        let new = fs::read(&temp).unwrap();
        assert_eq!(freed, (old.len() - new.len()) as u64);
        assert!(freed >= 2 * SECTOR as u64);
        let (a, b) = (slots(&old), slots(&new));
        for (i, ..) in &chunks {
            if *i == 600 || *i == 601 {
                assert!(!b[*i].here() && b[*i].time == 0);
            } else {
                assert_eq!(stored(&new, b[*i]), stored(&old, a[*i]), "chunk {i}");
                assert_eq!(b[*i].time, a[*i].time);
            }
        }
        assert_eq!(b.iter().filter(|s| s.here()).count(), 5);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rewrite_outcomes() {
        let dir = crate::testkit::temp("region-outcomes");
        let path = dir.join("r.0.0.mca");
        fs::write(&path, region(&[(3, 2, zlib(b"a"), 1), (4, 2, zlib(b"b"), 1)])).unwrap();
        assert_eq!(rewrite(&path, |i| i == 9), Ok(Outcome::Same), "nothing of it goes");
        assert_eq!(rewrite(&path, |_| true), Ok(Outcome::Gone));
        assert!(!temp_of(&path).exists());
        // A chunk that stays but cannot be copied faithfully: the file is left alone.
        let mut broken = region(&[(3, 2, zlib(b"a"), 1), (4, 2, zlib(b"b"), 1)]);
        broken[12..16].copy_from_slice(&((900u32 << 8) | 1).to_be_bytes());
        fs::write(&path, &broken).unwrap();
        assert_eq!(rewrite(&path, |i| i == 4), Err(Refused::Broken));
        // A broken chunk that goes anyway is no obstacle.
        assert!(matches!(rewrite(&path, |i| i == 3), Ok(Outcome::New(..))));
        // Its new file left beside it: fresh, it may be another Modivi's at work and the region is left; an hour old, it
        // is a leftover of a trim cut short and no reason to refuse the region for ever.
        assert_eq!(rewrite(&path, |i| i == 3), Err(Refused::Unwritable), "a fresh one is not taken over");
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        fs::File::options().write(true).open(temp_of(&path)).unwrap().set_modified(hour_ago).unwrap();
        assert!(matches!(rewrite(&path, |i| i == 3), Ok(Outcome::New(..))), "a leftover of a trim cut short");
        // An empty file (a game stopped while making it) has nothing to take.
        fs::write(&path, b"").unwrap();
        assert_eq!(rewrite(&path, |_| true), Ok(Outcome::Same));
        assert_eq!(rewrite(&dir.join("r.9.9.mca"), |_| true), Err(Refused::Unreadable));
        let _ = fs::remove_dir_all(&dir);
    }
}
