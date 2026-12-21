//! The biome of a place as loot sees it (`LocationCheck`, `LocationPredicate.biomes`): the game asks `BiomeManager.getBiome`,
//! which does not take the 4 × 4 × 4 cell the block is in but one of the eight around it, picked by a number made from the
//! world's seed. So borders between biomes are not straight; a chest near one may count as of the other biome.

use crate::world::nbt::{self, Tag};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// `BiomeManager.obfuscateSeed`: SHA-256 of the seed's 8 bytes, its first 8 bytes (both little-endian, as Guava's
/// `hashLong` and `asLong`).
pub fn zoom_seed(seed: i64) -> i64 {
    let h = sha256(&seed.to_le_bytes());
    i64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]])
}

/// `BiomeManager.getBiome`: the cell (in quarters of blocks) whose biome block `at` has.
pub fn cell(zoom: i64, [x, y, z]: [i32; 3]) -> [i32; 3] {
    let (ax, ay, az) = (x.wrapping_sub(2), y.wrapping_sub(2), z.wrapping_sub(2));
    let (px, py, pz) = (ax >> 2, ay >> 2, az >> 2);
    let (fx, fy, fz) = (f64::from(ax & 3) / 4.0, f64::from(ay & 3) / 4.0, f64::from(az & 3) / 4.0);
    let (mut best, mut least) = (0, f64::INFINITY);
    for i in 0..8 {
        let (ex, ey, ez) = (i & 4 == 0, i & 2 == 0, i & 1 == 0);
        let c = [if ex { px } else { px + 1 }, if ey { py } else { py + 1 }, if ez { pz } else { pz + 1 }];
        let d = [if ex { fx } else { fx - 1.0 }, if ey { fy } else { fy - 1.0 }, if ez { fz } else { fz - 1.0 }];
        let far = fiddled(zoom, c, d);
        if least > far {
            (best, least) = (i, far);
        }
    }
    [if best & 4 == 0 { px } else { px + 1 }, if best & 2 == 0 { py } else { py + 1 }, if best & 1 == 0 { pz } else { pz + 1 }]
}

/// `BiomeManager.getFiddledDistance`: how far a cell's corner is, moved a little by the cell's own numbers. The sum in the
/// game's order: the same doubles, the same ties.
fn fiddled(zoom: i64, [x, y, z]: [i32; 3], [dx, dy, dz]: [f64; 3]) -> f64 {
    let mut r = zoom;
    for c in [x, y, z, x, y, z] {
        r = next(r, i64::from(c));
    }
    let fx = fiddle(r);
    r = next(r, zoom);
    let fy = fiddle(r);
    r = next(r, zoom);
    let fz = fiddle(r);
    let sq = |v: f64| v * v;
    sq(dz + fz) + sq(dy + fy) + sq(dx + fx)
}

/// `LinearCongruentialGenerator.next`.
fn next(r: i64, c: i64) -> i64 {
    r.wrapping_mul(r.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407)).wrapping_add(c)
}

/// `BiomeManager.getFiddle`.
fn fiddle(r: i64) -> f64 {
    ((r >> 24).rem_euclid(1024) as f64 / 1024.0 - 0.5) * 0.9
}

/// The biomes of one dimension's saved chunks, as loot asks for them; each chunk read once.
pub struct Biomes {
    dim: PathBuf,
    zoom: Option<i64>, // none: the world's seed is not known
    chunks: RefCell<Chunks>,
}

/// The chunks read, by where they are: their bytes, none where there is none.
type Chunks = HashMap<(i32, i32), Option<Vec<u8>>>;

impl Biomes {
    pub fn new(dim: &Path, seed: Option<i64>) -> Biomes {
        Biomes { dim: dim.to_path_buf(), zoom: seed.map(zoom_seed), chunks: RefCell::new(HashMap::new()) }
    }

    /// The biome block `at` has for the game; none where it is not saved (a chunk not made yet) or the seed is not known.
    pub fn at(&self, at: [i32; 3]) -> Option<String> {
        let [x, y, z] = cell(self.zoom?, at);
        let key = (x >> 2, z >> 2);
        let mut chunks = self.chunks.borrow_mut();
        let bytes = chunks.entry(key).or_insert_with(|| crate::world::solid::chunk_of(&self.dim, key.0, key.1)).as_deref()?;
        noise(&nbt::read(bytes)?, [x, y, z])
    }
}

/// `ChunkAccess.getNoiseBiome`: a cell's biome; above and below the chunk, that of its top or bottom cells.
fn noise(c: &Tag, [x, y, z]: [i32; 3]) -> Option<String> {
    let sections = c.get("Level").unwrap_or(c).get("sections")?.items();
    let ys = sections.iter().filter(|s| s.get("biomes").is_some()).filter_map(|s| s.get("Y").and_then(Tag::int));
    let (low, high) = ys.fold((i64::MAX, i64::MIN), |(l, h), y| (l.min(y), h.max(y)));
    if low > high {
        return None;
    }
    let y = i64::from(y).clamp(low * 4, high * 4 + 3) as i32;
    crate::world::chunk::biome(c, (x & 3) as usize * 4, y * 4, (z & 3) as usize * 4).map(|b| b.into_owned())
}

/// SHA-256 (FIPS 180-4).
fn sha256(b: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut m = b.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend((b.len() as u64 * 8).to_be_bytes());
    for part in m.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (k, c) in part.as_chunks::<4>().0.iter().enumerate() {
            w[k] = u32::from_be_bytes(*c);
        }
        for k in 16..64 {
            let s0 = w[k - 15].rotate_right(7) ^ w[k - 15].rotate_right(18) ^ (w[k - 15] >> 3);
            let s1 = w[k - 2].rotate_right(17) ^ w[k - 2].rotate_right(19) ^ (w[k - 2] >> 10);
            w[k] = w[k - 16].wrapping_add(s0).wrapping_add(w[k - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for k in 0..64 {
            let t1 = hh.wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25)).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[k]).wrapping_add(w[k]);
            let t2 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (hh, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (o, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *o = o.wrapping_add(v);
        }
    }
    let mut out = [0; 32];
    for (k, v) in h.iter().enumerate() {
        out[k * 4..k * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashed_as_written() {
        let hex = |h: [u8; 32]| h.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex(sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(hex(sha256(long)), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }

    /// As the game's `BiomeManager` (26.3, with its Guava) gave them.
    #[test]
    fn zoomed_as_the_game_zooms() {
        for (seed, zoom) in [(0, 8794265229978523055), (1, -6467378160175308932), (-1, 6759447113877070610), (123456789, -5458710421630621949), (i64::MIN, 6374347445474471398)] {
            assert_eq!(zoom_seed(seed), zoom, "{seed}");
        }
        let z = zoom_seed(0);
        assert_eq!(cell(z, [-59420, 271, 97652]), [-14855, 67, 24412]);
        assert_eq!(cell(z, [24694, -20, 69668]), [6173, -6, 17417]);
    }

    /// A biome read from the chunk of the cell the game picks: the next chunk's near a border; the top cell's above the
    /// world.
    #[test]
    fn read_where_the_game_reads() {
        use crate::world::nbt::write::V;
        use crate::world::region;
        let dir = crate::testkit::temp("loot-biomes");
        std::fs::create_dir_all(dir.join("region")).unwrap();
        let chunk = |x: i32, name: &'static str| {
            let biomes = || V::C(vec![("palette", V::List(8, vec![V::S(name)]))]);
            let sections = (-4..20).map(|y| V::C(vec![("Y", V::B(y as i8)), ("biomes", biomes())])).collect();
            crate::world::nbt::write::file(V::C(vec![("xPos", V::I(x)), ("zPos", V::I(0)), ("sections", V::List(10, sections))]))
        };
        let (a, b) = (region::tests::zlib(&chunk(0, "a:one")), region::tests::zlib(&chunk(1, "a:two")));
        std::fs::write(dir.join("region/r.0.0.mca"), region::tests::region(&[(0, 2, a, 1), (1, 2, b, 1)])).unwrap();
        let biomes = Biomes::new(&dir, Some(5));
        let zoom = zoom_seed(5);
        let mut seen = [false; 2];
        for x in 12..20 {
            for y in [-70, 0, 64, 400] {
                let c = cell(zoom, [x, y, 6]);
                let want = if c[0] >> 2 == 0 { "a:one" } else { "a:two" };
                assert_eq!(biomes.at([x, y, 6]).as_deref(), Some(want), "{x} {y}");
                seen[(c[0] >> 2) as usize] = true;
            }
        }
        assert_eq!(seen, [true, true]);
        assert_eq!(biomes.at([40, 64, 6]), None, "a chunk not saved");
        assert_eq!(Biomes::new(&dir, None).at([3, 64, 6]), None, "no seed");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
