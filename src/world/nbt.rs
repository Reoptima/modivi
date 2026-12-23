//! NBT, Minecraft's binary format, read into a tree that borrows from the bytes: chunks, player files and
//! level.dat for the world's window, what a world remembers about mods (`world/mods.rs`), the game's list of servers.
//! A filter of names (`read_some`) steps over the rest without taking it apart.

use std::io::Read;
use std::path::Path;

/// One value. Arrays and texts are left as the bytes they are in the file: most are never looked at.
#[derive(Debug, Clone, PartialEq)]
pub enum Tag<'a> {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Bytes(&'a [u8]),
    Str(&'a [u8]),
    List(Vec<Tag<'a>>),
    Compound(Vec<(&'a [u8], Tag<'a>)>),
    Ints(&'a [u8]),
    Longs(&'a [u8]),
}

/// Nests deeper than this are not read (the game's own limit is 512).
const DEPTH: u16 = 512;

impl<'a> Tag<'a> {
    /// A compound's entry.
    pub fn get(&self, name: &str) -> Option<&Tag<'a>> {
        match self {
            Tag::Compound(e) => e.iter().find(|(n, _)| *n == name.as_bytes()).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The first of these entries that is there: a name the game changed over the years.
    pub fn any(&self, names: &[&str]) -> Option<&Tag<'a>> {
        names.iter().find_map(|n| self.get(n))
    }

    /// A whole number of any width.
    pub fn int(&self) -> Option<i64> {
        match *self {
            Tag::Byte(v) => Some(v as i64),
            Tag::Short(v) => Some(v as i64),
            Tag::Int(v) => Some(v as i64),
            Tag::Long(v) => Some(v),
            _ => None,
        }
    }

    /// Any number.
    pub fn num(&self) -> Option<f64> {
        match *self {
            Tag::Float(v) => Some(v as f64),
            Tag::Double(v) => Some(v),
            _ => self.int().map(|v| v as f64),
        }
    }

    /// A text (Java's modified UTF-8 is plain UTF-8 for everything but a few rare letters).
    pub fn text(&self) -> Option<std::borrow::Cow<'a, str>> {
        match *self {
            Tag::Str(b) => Some(String::from_utf8_lossy(b)),
            _ => None,
        }
    }

    /// A list's values; nothing for anything else.
    pub fn items(&self) -> &[Tag<'a>] {
        match self {
            Tag::List(v) => v,
            _ => &[],
        }
    }

    /// A value of a list of mixed types: since 1.21.5 the game wraps such values in a compound with one entry
    /// named "" (a palette of plain names and compounds with properties).
    pub fn unwrap(&self) -> &Tag<'a> {
        match self {
            Tag::Compound(e) if e.len() == 1 && e[0].0.is_empty() => &e[0].1,
            t => t,
        }
    }

    /// A long array, as numbers read when asked.
    pub fn longs(&self) -> Option<Longs<'a>> {
        match *self {
            Tag::Longs(b) => Some(Longs(b)),
            _ => None,
        }
    }

    /// An int array (positions: `[x, y, z]`).
    pub fn ints(&self) -> Option<Vec<i32>> {
        match *self {
            Tag::Ints(b) => Some(b.as_chunks::<4>().0.iter().map(|c| i32::from_be_bytes(*c)).collect()),
            _ => None,
        }
    }
}

/// The longs of a long array, still as bytes.
#[derive(Clone, Copy, Debug)]
pub struct Longs<'a>(&'a [u8]);

impl Longs<'_> {
    pub fn len(&self) -> usize {
        self.0.len() / 8
    }

    pub fn get(&self, i: usize) -> u64 {
        let b = &self.0[i * 8..i * 8 + 8];
        u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
    }
}

/// The root compound of an (unpacked) NBT file; None if it is cut short or not NBT.
pub fn read(b: &[u8]) -> Option<Tag<'_>> {
    read_some(b, |_| true)
}

/// The root compound, with only the entries whose names `want` keeps, at any depth: the rest is stepped over
/// without being taken apart. A chunk is mostly light, biomes and ticks that the window never looks at.
pub fn read_some(b: &[u8], want: fn(&[u8]) -> bool) -> Option<Tag<'_>> {
    let mut r = Reader { b, i: 0, want };
    (r.u8()? == 10).then_some(())?;
    r.str()?;
    r.value(10, 0)
}

/// The root compound like `read_some`, but the values of its list `list` go one by one to `each` and are not kept:
/// a structure's blueprint lists every block it has, and as one tree a big one is a few hundred thousand small
/// pieces of memory at once.
pub fn read_each<'a>(b: &'a [u8], want: fn(&[u8]) -> bool, list: &[u8], mut each: impl FnMut(Tag<'a>)) -> Option<Tag<'a>> {
    let mut r = Reader { b, i: 0, want };
    (r.u8()? == 10).then_some(())?;
    r.str()?;
    let mut e = Vec::new();
    loop {
        let t = r.u8()?;
        if t == 0 {
            break;
        }
        let name = r.str()?;
        if name == list && t == 9 {
            let (of, n) = (r.u8()?, r.len()?);
            let n = if of == 0 { 0 } else { n }; // a list of nothing
            if n > r.b.len() - r.i {
                return None;
            }
            for _ in 0..n {
                each(r.value(of, 2)?);
            }
        } else if want(name) {
            e.push((name, r.value(t, 1)?));
        } else {
            r.skip(t, 1)?;
        }
    }
    Some(Tag::Compound(e))
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
    want: fn(&[u8]) -> bool,
}

impl<'a> Reader<'a> {
    fn take(&mut self, k: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.i..self.i.checked_add(k)?)?;
        self.i += k;
        Some(s)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn n<const K: usize>(&mut self) -> Option<[u8; K]> {
        self.take(K)?.try_into().ok()
    }

    fn len(&mut self) -> Option<usize> {
        usize::try_from(i32::from_be_bytes(self.n()?)).ok()
    }

    fn str(&mut self) -> Option<&'a [u8]> {
        let k = u16::from_be_bytes(self.n()?);
        self.take(k as usize)
    }

    fn array(&mut self, size: usize) -> Option<&'a [u8]> {
        let n = self.len()?;
        self.take(n.checked_mul(size)?)
    }

    fn value(&mut self, tag: u8, depth: u16) -> Option<Tag<'a>> {
        if depth > DEPTH {
            return None;
        }
        Some(match tag {
            1 => Tag::Byte(self.u8()? as i8),
            2 => Tag::Short(i16::from_be_bytes(self.n()?)),
            3 => Tag::Int(i32::from_be_bytes(self.n()?)),
            4 => Tag::Long(i64::from_be_bytes(self.n()?)),
            5 => Tag::Float(f32::from_be_bytes(self.n()?)),
            6 => Tag::Double(f64::from_be_bytes(self.n()?)),
            7 => Tag::Bytes(self.array(1)?),
            8 => Tag::Str(self.str()?),
            9 => {
                let of = self.u8()?;
                let n = self.len()?;
                if of == 0 {
                    return Some(Tag::List(Vec::new())); // a list of nothing says nothing
                }
                // Every value takes at least a byte: a count that the rest of the file cannot hold is a lie, and
                // must not make room for billions of values.
                if n > self.b.len() - self.i {
                    return None;
                }
                let mut v = Vec::with_capacity(n);
                for _ in 0..n {
                    v.push(self.value(of, depth + 1)?);
                }
                Tag::List(v)
            }
            10 => {
                let mut e = Vec::new();
                loop {
                    let t = self.u8()?;
                    if t == 0 {
                        break;
                    }
                    let name = self.str()?;
                    if (self.want)(name) {
                        e.push((name, self.value(t, depth + 1)?));
                    } else {
                        self.skip(t, depth + 1)?;
                    }
                }
                Tag::Compound(e)
            }
            11 => Tag::Ints(self.array(4)?),
            12 => Tag::Longs(self.array(8)?),
            _ => return None,
        })
    }

    /// Steps over a value without building it.
    fn skip(&mut self, tag: u8, depth: u16) -> Option<()> {
        if depth > DEPTH {
            return None;
        }
        match tag {
            1 => self.take(1).map(drop),
            2 => self.take(2).map(drop),
            3 | 5 => self.take(4).map(drop),
            4 | 6 => self.take(8).map(drop),
            7 => self.array(1).map(drop),
            8 => self.str().map(drop),
            11 => self.array(4).map(drop),
            12 => self.array(8).map(drop),
            9 => {
                let of = self.u8()?;
                let n = self.len()?;
                // Fixed-size values are stepped over at once.
                let size = match of {
                    0 => return Some(()),
                    1 => 1,
                    2 => 2,
                    3 | 5 => 4,
                    4 | 6 => 8,
                    _ => {
                        for _ in 0..n {
                            self.skip(of, depth + 1)?;
                        }
                        return Some(());
                    }
                };
                self.take(n.checked_mul(size)?).map(drop)
            }
            10 => loop {
                let t = self.u8()?;
                if t == 0 {
                    return Some(());
                }
                self.str()?;
                self.skip(t, depth + 1)?;
            },
            _ => None,
        }
    }
}

/// A gzipped NBT file (player files, level.dat), unpacked; at most `limit` bytes.
pub fn gunzip_file(path: &Path, limit: u64) -> Option<Vec<u8>> {
    gunzip(std::fs::File::open(path).ok()?, limit)
}

/// The same from anywhere: a file inside a zip.
pub fn gunzip(from: impl std::io::Read, limit: u64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(from).take(limit + 1).read_to_end(&mut out).ok()?;
    (out.len() as u64 <= limit).then_some(out)
}

/// Writes NBT, for tests: made-up chunks, players and worlds.
#[cfg(test)]
pub mod write {
    pub enum V<'a> {
        B(i8),
        I(i32),
        L(i64),
        D(f64),
        S(&'a str),
        Ints(Vec<i32>),
        Longs(Vec<i64>),
        Bytes(Vec<u8>),
        List(u8, Vec<V<'a>>),
        C(Vec<(&'a str, V<'a>)>),
    }

    impl V<'_> {
        fn tag(&self) -> u8 {
            match self {
                V::B(_) => 1,
                V::I(_) => 3,
                V::L(_) => 4,
                V::D(_) => 6,
                V::Bytes(_) => 7,
                V::S(_) => 8,
                V::List(..) => 9,
                V::C(_) => 10,
                V::Ints(_) => 11,
                V::Longs(_) => 12,
            }
        }

        fn put(&self, out: &mut Vec<u8>) {
            match self {
                V::B(v) => out.push(*v as u8),
                V::I(v) => out.extend(v.to_be_bytes()),
                V::L(v) => out.extend(v.to_be_bytes()),
                V::D(v) => out.extend(v.to_be_bytes()),
                V::S(s) => text(out, s),
                V::Bytes(b) => {
                    out.extend((b.len() as i32).to_be_bytes());
                    out.extend(b);
                }
                V::Ints(v) => {
                    out.extend((v.len() as i32).to_be_bytes());
                    v.iter().for_each(|x| out.extend(x.to_be_bytes()));
                }
                V::Longs(v) => {
                    out.extend((v.len() as i32).to_be_bytes());
                    v.iter().for_each(|x| out.extend(x.to_be_bytes()));
                }
                V::List(of, v) => {
                    out.push(*of);
                    out.extend((v.len() as i32).to_be_bytes());
                    v.iter().for_each(|x| x.put(out));
                }
                V::C(e) => {
                    for (name, v) in e {
                        out.push(v.tag());
                        text(out, name);
                        v.put(out);
                    }
                    out.push(0);
                }
            }
        }
    }

    /// A text, as the game writes it: its length in two bytes, then its letters.
    fn text(out: &mut Vec<u8>, text: &str) {
        out.extend((text.len() as u16).to_be_bytes());
        out.extend(text.as_bytes());
    }

    /// A whole file: the root compound with an empty name.
    pub fn file(root: V) -> Vec<u8> {
        let mut out = vec![10];
        text(&mut out, "");
        root.put(&mut out);
        out
    }

    pub fn gzip(b: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(b).unwrap();
        gz.finish().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::write::{V, file};
    use super::*;

    #[test]
    fn reads_a_tree() {
        let b = file(V::C(vec![
            ("InhabitedTime", V::L(7997)),
            ("Status", V::S("minecraft:full")),
            ("pos", V::Ints(vec![8857, 95, -8615])),
            ("data", V::Longs(vec![1, -1])),
            ("palette", V::List(10, vec![V::C(vec![("", V::S("minecraft:stone"))]), V::C(vec![("id", V::S("minecraft:ladder"))])])),
            ("none", V::List(0, vec![])),
        ]));
        let t = read(&b).unwrap();
        assert_eq!(t.get("InhabitedTime").and_then(Tag::int), Some(7997));
        assert_eq!(t.get("Status").and_then(Tag::text).as_deref(), Some("minecraft:full"));
        assert_eq!(t.get("pos").and_then(Tag::ints), Some(vec![8857, 95, -8615]));
        let longs = t.get("data").and_then(Tag::longs).unwrap();
        assert_eq!((longs.len(), longs.get(1)), (2, u64::MAX));
        let p = t.get("palette").unwrap().items();
        assert_eq!(p[0].unwrap().text().as_deref(), Some("minecraft:stone"));
        assert!(p[1].unwrap().get("id").is_some(), "a compound with properties stays one");
        assert!(t.get("none").unwrap().items().is_empty());
        // Only some entries: the rest is stepped over, nested ones too, and what is kept is the same.
        let some = read_some(&b, |n| n != b"data" && n != b"id").unwrap();
        assert!(some.get("data").is_none() && some.get("pos") == t.get("pos"));
        assert_eq!(some.get("palette").unwrap().items()[1], Tag::Compound(vec![]));
        assert!(read_some(&b[..b.len() - 1], |_| false).is_none(), "cut short: still nothing");
        // A list given value by value: the same values, and the rest of the root without it.
        let mut each = Vec::new();
        let rest = read_each(&b, |_| true, b"palette", |v| each.push(v)).unwrap();
        assert_eq!(&each[..], t.get("palette").unwrap().items());
        assert!(rest.get("palette").is_none() && rest.get("pos") == t.get("pos"));
        assert!(read_each(&b[..b.len() - 1], |_| true, b"palette", |_| {}).is_none());
        // Cut short anywhere: nothing, not a part.
        for cut in [1, 10, b.len() / 2, b.len() - 1] {
            assert!(read(&b[..cut]).is_none(), "cut at {cut}");
        }
    }

    /// A list that says it holds two billion values in a small file is refused before room is made for them,
    /// and so is a nest deeper than the game's own limit.
    #[test]
    fn lies_are_refused() {
        let mut b = vec![10, 0, 0, 9, 0, 1, b'x', 10];
        b.extend(i32::MAX.to_be_bytes());
        b.extend([0, 0]);
        assert!(read(&b).is_none());
        let mut deep = vec![10, 0, 0];
        for _ in 0..600 {
            deep.extend([10, 0, 1, b'a']);
        }
        deep.extend(std::iter::repeat_n(0, 601));
        assert!(read(&deep).is_none());
    }
}
