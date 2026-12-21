//! The game's chance, as loot draws it: the calls of its `RandomSource` that tables, enchanting and filling make. A
//! container keeps the number its loot is drawn from (`LootTableSeed`); the game makes `LegacyRandomSource` of it, the
//! generator of `java.util.Random` (26.3: `LootContext.Builder.withOptionalRandomSeed`, `RandomSource.create`). Trades draw
//! from the world's sequences, `XoroshiroRandomSource`.

/// What is drawn. One code (item functions, enchanting, filling) runs over each of the game's generators.
pub trait Random {
    /// `nextInt(bound)`: 0..bound; `bound` above 0.
    fn int(&mut self, bound: i32) -> i32;
    /// `nextFloat`: 0 up to 1, not 1.
    fn float(&mut self) -> f32;
    /// `nextBoolean`.
    fn boolean(&mut self) -> bool;
    /// `nextLong`: only to hold the generators against the game's numbers.
    #[cfg(test)]
    fn long(&mut self) -> i64;
}

/// `Mth.nextInt`: from `min` to `max`, both in; nothing is drawn when they are one number (or upside down). None where
/// the game would fail (a span wider than an `int`).
pub fn between<R: Random + ?Sized>(r: &mut R, min: i32, max: i32) -> Option<i32> {
    if min >= max {
        return Some(min);
    }
    let span = max.wrapping_sub(min).wrapping_add(1);
    (span > 0).then(|| r.int(span) + min)
}

/// `Mth.nextFloat`: from `min` up to `max`; nothing drawn when they are one number.
pub fn between_f<R: Random + ?Sized>(r: &mut R, min: f32, max: f32) -> f32 {
    if min >= max { min } else { r.float() * (max - min) + min }
}

/// `Util.shuffle`: from the end, each place swapped with one before it or itself.
pub fn shuffle<T, R: Random + ?Sized>(list: &mut [T], r: &mut R) {
    for i in (2..=list.len()).rev() {
        let to = r.int(i as i32) as usize;
        list.swap(i - 1, to);
    }
}

/// `LegacyRandomSource`: a 48-bit linear congruential generator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Java(i64);

const MULTIPLIER: i64 = 0x5_DEEC_E66D;
const MASK: i64 = (1 << 48) - 1;

impl Java {
    pub fn new(seed: i64) -> Java {
        Java((seed ^ MULTIPLIER) & MASK)
    }

    fn next(&mut self, bits: u32) -> i32 {
        self.0 = self.0.wrapping_mul(MULTIPLIER).wrapping_add(0xB) & MASK;
        (self.0 >> (48 - bits)) as i32
    }
}

impl Random for Java {
    fn int(&mut self, bound: i32) -> i32 {
        if bound & (bound - 1) == 0 {
            return ((bound as i64 * self.next(31) as i64) >> 31) as i32;
        }
        loop {
            let sample = self.next(31);
            let modulo = sample % bound;
            // The game draws again where the last span would be short of `bound` (the sum overflows an `int`).
            if sample.wrapping_sub(modulo).wrapping_add(bound - 1) >= 0 {
                return modulo;
            }
        }
    }

    fn float(&mut self) -> f32 {
        self.next(24) as f32 / (1 << 24) as f32
    }

    fn boolean(&mut self) -> bool {
        self.next(1) != 0
    }

    #[cfg(test)]
    fn long(&mut self) -> i64 {
        let upper = self.next(32) as i64;
        let lower = self.next(32) as i64;
        (upper << 32).wrapping_add(lower)
    }
}

/// `XoroshiroRandomSource`: Xoroshiro128++, as the world's sequences draw (trades, since 26.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xoroshiro {
    pub a: u64,
    pub b: u64,
}

impl Xoroshiro {
    pub fn next(&mut self) -> u64 {
        let (a, mut b) = (self.a, self.b);
        let out = a.wrapping_add(b).rotate_left(17).wrapping_add(a);
        b ^= a;
        (self.a, self.b) = (a.rotate_left(49) ^ b ^ (b << 21), b.rotate_left(28));
        out
    }
}

impl Random for Xoroshiro {
    /// Lemire's way: the high half of a 64-bit product, drawn again where the low half falls short.
    fn int(&mut self, bound: i32) -> i32 {
        let n = bound.max(1) as u32;
        let mut m = (self.next() as u32) as u64 * n as u64;
        if (m as u32) < n {
            let least = n.wrapping_neg() % n;
            while (m as u32) < least {
                m = (self.next() as u32) as u64 * n as u64;
            }
        }
        (m >> 32) as i32
    }

    fn float(&mut self) -> f32 {
        (self.next() >> 40) as f32 * 5.960_464_5e-8
    }

    fn boolean(&mut self) -> bool {
        self.next() & 1 != 0
    }

    #[cfg(test)]
    fn long(&mut self) -> i64 {
        self.next() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Drawn by the game's own `LegacyRandomSource` and `Util.shuffle` (jar 26.3): bounds of every kind (one, powers of
    /// two, the largest), floats by their bits.
    #[test]
    fn as_the_game_draws() {
        let all: [(i64, [i32; 7], u32, bool, i64, u32); 8] = [
            (0, [24, 13, 1, 0, 15, 331_840_526, 1_182_054_491], 1_039_114_536, true, -4_029_974_628_518_736_597, 1_048_669_152),
            (1, [24, 1, 1, 0, 54, 38_907_452, 714_504_434], 1_059_629_957, true, -5_335_911_890_708_011_662, 1_042_048_736),
            (42, [17, 0, 0, 0, 70, 1_011_543_762, 595_021_505], 1_060_449_413, true, 1_684_641_590_762_760_125, 1_055_329_070),
            (-1, [14, 7, 0, 0, 4, 645_099_219, 894_294_477], 1_053_585_290, true, 1_042_927_417_093_027_072, 1_050_581_462),
            (123_456_789_012_345, [25, 8, 2, 0, 85, 901_257_434, 185_864_260], 1_064_142_663, true, 7_299_428_211_789_683_775, 1_058_915_687),
            (i64::MIN, [24, 13, 1, 0, 15, 331_840_526, 1_182_054_491], 1_039_114_536, true, -4_029_974_628_518_736_597, 1_048_669_152),
            (25_214_903_917, [0, 0, 2, 0, 66, 98_065_498, 198_207_689], 1_056_535_688, true, 8_382_817_066_531_525_874, 1_062_522_761),
            (-6_913_924_466_390_046_935, [15, 15, 0, 0, 59, 547_024_630, 133_518_809], 1_054_085_738, false, 351_948_164_422_505_795, 1_050_913_818),
        ];
        for (seed, ints, f, b, l, f2) in all {
            let mut r = Java::new(seed);
            let got: Vec<i32> = [27, 16, 3, 1, 100, 1 << 30, i32::MAX].iter().map(|&n| r.int(n)).collect();
            assert_eq!(got, ints, "seed {seed}");
            assert_eq!((r.float().to_bits(), r.boolean(), r.long(), r.float().to_bits()), (f, b, l, f2), "seed {seed}");
        }
        let mut slots: Vec<i32> = (0..27).collect();
        shuffle(&mut slots, &mut Java::new(42));
        assert_eq!(slots, [9, 3, 2, 10, 16, 26, 5, 12, 1, 21, 4, 24, 15, 0, 6, 22, 14, 11, 13, 18, 8, 19, 25, 20, 23, 7, 17]);
    }

    /// One number, or upside down: nothing drawn; a span wider than an `int`: none, as the game would fail.
    #[test]
    fn spans() {
        let mut r = Java::new(7);
        let before = r;
        assert_eq!((between(&mut r, 3, 3), between(&mut r, 5, 1), between_f(&mut r, 2.0, 2.0)), (Some(3), Some(5), 2.0));
        assert_eq!(r, before);
        assert_eq!(between(&mut r, i32::MIN, i32::MAX), None);
        let n = between(&mut r, -2, 2).unwrap();
        assert!((-2..=2).contains(&n));
    }
}
