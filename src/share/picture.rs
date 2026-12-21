//! Bytes in a picture, to share a pack through a chat: black and white cells in a frame, with Reed–Solomon
//! error correction, so the picture still reads after a messenger squeezes it into a JPEG. It is read back from
//! a pasted picture or a screenshot: the frame is found anywhere in it, at any size (but not turned or skewed —
//! a photo of a screen is not what this is for).
//!
//! From the outside in: a margin, a frame one cell thick, a ring one cell thick, then the grid. The frame and the
//! cells that are on are dark on light, or light on dark (Modivi draws its picture green on dark, like itself).
//! The grid's top row and left column go on, off, on… (on in the corner): they tell its width and height.
//! All the other cells are the bits.

/// A grid of `w` × `h` cells (both odd), row by row, without the frame and ring.
pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub dark: Vec<bool>,
}

/// White cells around the frame in a finished picture.
pub const MARGIN: usize = 3;
const MIN_H: usize = 11;
const MAX_W: usize = 199; // with 6-pixel cells the picture stays under 1280 pixels, so Telegram does not shrink it

impl Grid {
    /// The drawing with the frame and ring: (w + 4) × (h + 4) cells, the frame's corner at (0, 0).
    pub fn size(&self) -> (usize, usize) {
        (self.w + 4, self.h + 4)
    }

    pub fn at(&self, x: usize, y: usize) -> bool {
        let (tw, th) = self.size();
        if x == 0 || y == 0 || x == tw - 1 || y == th - 1 {
            return true;
        }
        if x == 1 || y == 1 || x == tw - 2 || y == th - 2 {
            return false;
        }
        self.dark[(y - 2) * self.w + x - 2]
    }
}

/// Flips cells in a fixed pattern that looks like noise, so empty space does not look like a broken picture.
fn mask(x: usize, y: usize) -> bool {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h & 1 == 1
}

/// The byte blocks of a grid: (length, parity bytes of it).
fn blocks(w: usize, h: usize) -> Vec<(usize, usize)> {
    let total = (w - 1) * (h - 1) / 8;
    let b = total.div_ceil(255);
    (0..b).map(|i| total / b + usize::from(i < total % b)).map(|n| (n, (n / 4).max(2))).collect()
}

fn room(w: usize, h: usize) -> usize {
    blocks(w, h).iter().map(|(n, p)| n - p).sum()
}

/// A number in as few bytes as it needs: 7 bits a byte, the top bit says "more".
pub fn write_varint(mut n: usize, out: &mut Vec<u8>) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// A number written by `write_varint`, and how many bytes it took (five at most: a 32-bit number).
pub fn read_varint(b: &[u8]) -> Option<(usize, usize)> {
    let mut n = 0usize;
    for (i, &byte) in b.iter().enumerate().take(5) {
        n |= ((byte & 0x7F) as usize) << (7 * i);
        if byte & 0x80 == 0 {
            return Some((n, i + 1));
        }
    }
    None
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |mut c, &b| {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 == 1 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
        c
    })
}

/// Use the encoder’s exact capacity without generating its error-correction blocks in the preview.
pub(super) fn fits(payload: &[u8]) -> bool {
    let mut prefix = Vec::new();
    write_varint(payload.len(), &mut prefix);
    dimensions(prefix.len() + payload.len() + 4).is_some()
}

fn dimensions(len: usize) -> Option<(usize, usize)> {
    (MIN_H..).step_by(2).map(|h| ((h * 4 / 3) | 1, h)).take_while(|&(w, _)| w <= MAX_W).find(|&(w, h)| room(w, h) >= len)
}

pub fn encode(payload: &[u8]) -> Option<Grid> {
    let mut data = Vec::new();
    write_varint(payload.len(), &mut data);
    data.extend_from_slice(payload);
    data.extend_from_slice(&crc32(payload).to_le_bytes());
    let (w, h) = dimensions(data.len())?;
    data.resize(room(w, h), 0);
    let mut words = Vec::new();
    let mut at = 0;
    for (n, p) in blocks(w, h) {
        words.push(rs::encode(&data[at..at + n - p], p));
        at += n - p;
    }
    // Interleaved: a smudge on the picture spreads over all the blocks instead of ruining one.
    let longest = words.iter().map(Vec::len).max().unwrap_or(0);
    let bytes: Vec<u8> = (0..longest).flat_map(|i| words.iter().filter_map(move |word| word.get(i).copied())).collect();
    let mut dark = vec![false; w * h];
    let mut bit = 0;
    for y in 0..h {
        for x in 0..w {
            dark[y * w + x] = if y == 0 {
                x % 2 == 0
            } else if x == 0 {
                y % 2 == 0
            } else {
                let on = bytes.get(bit / 8).is_some_and(|b| b >> (7 - bit % 8) & 1 == 1);
                bit += 1;
                on ^ mask(x, y)
            };
        }
    }
    Some(Grid { w, h, dark })
}

/// The payload from the grid's cells, or None when there are too many mistakes to fix.
fn decode(w: usize, h: usize, dark: &[bool]) -> Option<Vec<u8>> {
    let mut bits = Vec::with_capacity((w - 1) * (h - 1));
    for y in 1..h {
        for x in 1..w {
            bits.push(dark[y * w + x] ^ mask(x, y));
        }
    }
    let bl = blocks(w, h);
    let mut bytes = bits.as_chunks::<8>().0.iter().map(|c| c.iter().fold(0u8, |b, &on| b << 1 | on as u8));
    let mut words: Vec<Vec<u8>> = bl.iter().map(|(n, _)| Vec::with_capacity(*n)).collect();
    let longest = bl.iter().map(|b| b.0).max()?;
    for i in 0..longest {
        for (word, (n, _)) in words.iter_mut().zip(&bl) {
            if i < *n {
                word.push(bytes.next()?);
            }
        }
    }
    let mut data = Vec::new();
    for (word, (_, p)) in words.iter().zip(&bl) {
        data.extend(rs::decode(word, *p)?);
    }
    let (len, used) = read_varint(&data)?;
    let body = data.get(used..used.checked_add(len)?)?;
    let crc = data.get(used + len..used + len + 4)?;
    (crc32(body).to_le_bytes() == crc).then(|| body.to_vec())
}

/// How bright a pixel is on white paper. `r`, `g`, `b` already multiplied by `a`, as egui keeps colours.
pub fn brightness(r: u8, g: u8, b: u8, a: u8) -> u8 {
    ((r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000 + 255 - a as u32).min(255) as u8
}

/// Finds a code in a picture (one byte of brightness per pixel, row by row) and reads its payload.
pub fn read(width: usize, height: usize, gray: &[u8]) -> Option<Vec<u8>> {
    if width < 40 || height < 24 || gray.len() < width * height {
        return None;
    }
    let gray = &gray[..width * height];
    // Light on dark: made only when it is looked for (a byte a pixel, megabytes for a screenshot).
    let turned = || gray.iter().map(|g| 255 - g).collect::<Vec<u8>>();
    // A dark picture most likely has a light code: look for that first.
    if gray.iter().map(|&g| g as u64).sum::<u64>() < 128 * gray.len() as u64 {
        find(width, height, &turned()).or_else(|| find(width, height, gray))
    } else {
        find(width, height, gray).or_else(|| find(width, height, &turned()))
    }
}

/// Finds a dark code on light and reads it.
fn find(width: usize, height: usize, gray: &[u8]) -> Option<Vec<u8>> {
    // Dark shapes that may be the frame: big, and mostly hollow. Biggest first.
    let mut seen = vec![false; width * height];
    let mut shapes = Vec::new();
    let mut stack = Vec::new();
    for start in 0..width * height {
        if seen[start] || gray[start] >= 128 {
            continue;
        }
        let (mut x0, mut y0, mut x1, mut y1, mut count) = (usize::MAX, usize::MAX, 0, 0, 0usize);
        seen[start] = true;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % width, i / width);
            (x0, y0, x1, y1, count) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y), count + 1);
            let near = [(x > 0).then(|| i - 1), (x + 1 < width).then(|| i + 1), (y > 0).then(|| i - width), (y + 1 < height).then(|| i + width)];
            for n in near.into_iter().flatten() {
                if !seen[n] && gray[n] < 128 {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
        if bw >= 40 && bh >= 24 && count * 2 < bw * bh {
            shapes.push((bw * bh, x0, y0, bw, bh));
        }
    }
    shapes.sort_by_key(|s| std::cmp::Reverse(s.0));
    shapes.iter().take(16).find_map(|&(_, x0, y0, bw, bh)| read_at(width, height, gray, (x0, y0, bw, bh)))
}

/// Reads the code whose frame is the box (left, top, width, height) in pixels.
fn read_at(width: usize, height: usize, gray: &[u8], (x0, y0, bw, bh): (usize, usize, usize, usize)) -> Option<Vec<u8>> {
    let sample = |x: f32, y: f32, r: usize| -> f32 {
        let (cx, cy) = (x as usize, y as usize);
        let (mut sum, mut n) = (0u32, 0u32);
        for yy in cy.saturating_sub(r)..=(cy + r).min(height - 1) {
            for xx in cx.saturating_sub(r)..=(cx + r).min(width - 1) {
                sum += gray[yy * width + xx] as u32;
                n += 1;
            }
        }
        sum as f32 / n as f32
    };
    // The centre of cell (cx, cy) of the grid, for a grid of w × h: the frame and ring are two cells.
    let at = |w: usize, h: usize, cx: f32, cy: f32| (x0 as f32 + (cx + 2.5) * bw as f32 / (w + 4) as f32, y0 as f32 + (cy + 2.5) * bh as f32 / (h + 4) as f32);
    // Black on the even cells of the top row and of the left column.
    let fits = |v: f32, i: usize| (v < 128.0) == i.is_multiple_of(2);
    // Of the sizes tried, the one that fits best — and fits at least 90%. A tie goes to the bigger one.
    let best = |scores: Vec<(usize, f32)>| scores.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))).filter(|(_, s)| *s >= 0.9).map(|(n, _)| n);
    // The width, by the top row. Cells are square, so the width also tells how far down that row is.
    let widths = (MIN_H..=MAX_W).step_by(2).filter(|&w| bw / (w + 4) >= 2);
    let w = best(
        widths
            .map(|w| {
                let cell = bw as f32 / (w + 4) as f32;
                let y = y0 as f32 + 2.5 * cell;
                (w, (0..w).filter(|&x| fits(sample(x0 as f32 + (x as f32 + 2.5) * cell, y, 0), x)).count() as f32 / w as f32)
            })
            .collect(),
    )?;
    // Then the height, by the left column.
    let x = x0 as f32 + 2.5 * bw as f32 / (w + 4) as f32;
    let heights = (MIN_H..=MAX_W).step_by(2).filter(|&h| bh / (h + 4) >= 2);
    let h = best(
        heights
            .map(|h| {
                let cell = bh as f32 / (h + 4) as f32;
                (h, (0..h).filter(|&y| fits(sample(x, y0 as f32 + (y as f32 + 2.5) * cell, 0), y)).count() as f32 / h as f32)
            })
            .collect(),
    )?;
    let r = ((bw as f32 / (w + 4) as f32).min(bh as f32 / (h + 4) as f32) * 0.2) as usize;
    // Black and white as they came out in this picture: from the frame and the ring.
    let (mut ink, mut paper) = (Vec::new(), Vec::new());
    for x in -2..(w as i32 + 2) {
        for (cy, frame) in [(-2, true), (-1, false), (h as i32 + 1, true), (h as i32, false)] {
            if !frame && (x < -1 || x > w as i32) {
                continue; // the ring is one cell narrower on each side
            }
            let (px, py) = at(w, h, x as f32, cy as f32);
            if frame { &mut ink } else { &mut paper }.push(sample(px, py, r));
        }
    }
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
    let (black, white) = (mean(&ink), mean(&paper));
    let line = (black + white) / 2.0;
    if white - black < 50.0 || ink.iter().filter(|&&v| v < line).count() * 10 < ink.len() * 9 || paper.iter().filter(|&&v| v >= line).count() * 10 < paper.len() * 9 {
        return None;
    }
    let mut dark = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let (px, py) = at(w, h, x as f32, y as f32);
            dark[y * w + x] = sample(px, py, r) < line;
        }
    }
    decode(w, h, &dark)
}

/// Reed–Solomon codes over GF(256), as in QR codes: `p` parity bytes fix up to `p / 2` wrong bytes.
/// After "Reed–Solomon codes for coders" (Wikiversity). Polynomials are highest power first.
mod rs {
    const fn tables() -> ([u8; 512], [u8; 256]) {
        let (mut exp, mut log) = ([0u8; 512], [0u8; 256]);
        let (mut x, mut i) = (1u16, 0);
        while i < 255 {
            exp[i] = x as u8;
            log[x as usize] = i as u8;
            x <<= 1;
            if x & 0x100 != 0 {
                x ^= 0x11D;
            }
            i += 1;
        }
        while i < 512 {
            exp[i] = exp[i - 255];
            i += 1;
        }
        (exp, log)
    }
    static GF: ([u8; 512], [u8; 256]) = tables();

    fn mul(a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 { 0 } else { GF.0[GF.1[a as usize] as usize + GF.1[b as usize] as usize] }
    }

    fn div(a: u8, b: u8) -> u8 {
        if a == 0 { 0 } else { GF.0[(GF.1[a as usize] as usize + 255 - GF.1[b as usize] as usize) % 255] }
    }

    fn alpha(power: usize) -> u8 {
        GF.0[power % 255]
    }

    fn eval(p: &[u8], x: u8) -> u8 {
        p.iter().fold(0, |y, &c| mul(y, x) ^ c)
    }

    fn scale(p: &[u8], x: u8) -> Vec<u8> {
        p.iter().map(|&c| mul(c, x)).collect()
    }

    fn add(p: &[u8], q: &[u8]) -> Vec<u8> {
        let n = p.len().max(q.len());
        let mut r = vec![0; n];
        for (i, &c) in p.iter().enumerate() {
            r[i + n - p.len()] = c;
        }
        for (i, &c) in q.iter().enumerate() {
            r[i + n - q.len()] ^= c;
        }
        r
    }

    fn times(p: &[u8], q: &[u8]) -> Vec<u8> {
        let mut r = vec![0; p.len() + q.len() - 1];
        for (i, &a) in p.iter().enumerate() {
            for (j, &b) in q.iter().enumerate() {
                r[i + j] ^= mul(a, b);
            }
        }
        r
    }

    /// `data` and `p` parity bytes after it.
    pub fn encode(data: &[u8], p: usize) -> Vec<u8> {
        let generator = (0..p).fold(vec![1], |g, i| times(&g, &[1, alpha(i)]));
        let mut out = data.to_vec();
        out.resize(data.len() + p, 0);
        for i in 0..data.len() {
            let c = out[i];
            if c != 0 {
                for (j, &g) in generator.iter().enumerate().skip(1) {
                    out[i + j] ^= mul(g, c);
                }
            }
        }
        out[..data.len()].copy_from_slice(data);
        out
    }

    fn syndromes(word: &[u8], p: usize) -> Vec<u8> {
        std::iter::once(0).chain((0..p).map(|i| eval(word, alpha(i)))).collect()
    }

    /// The data bytes of `word`, fixed, or None when it has more mistakes than `p` parity bytes can fix.
    pub fn decode(word: &[u8], p: usize) -> Option<Vec<u8>> {
        let n = word.len();
        if n <= p || n > 255 {
            return None;
        }
        let synd = syndromes(word, p);
        if synd.iter().all(|&s| s == 0) {
            return Some(word[..n - p].to_vec());
        }
        // Berlekamp–Massey: the polynomial whose roots tell where the mistakes are.
        let (mut loc, mut old) = (vec![1u8], vec![1u8]);
        for i in 0..p {
            let k = i + 1;
            let mut delta = synd[k];
            for j in 1..loc.len() {
                delta ^= mul(loc[loc.len() - 1 - j], synd[k - j]);
            }
            old.push(0);
            if delta != 0 {
                if old.len() > loc.len() {
                    let new = scale(&old, delta);
                    old = scale(&loc, div(1, delta));
                    loc = new;
                }
                loc = add(&loc, &scale(&old, delta));
            }
        }
        let lead = loc.iter().position(|&c| c != 0)?;
        let loc = &loc[lead..];
        let errs = loc.len() - 1;
        if errs * 2 > p {
            return None;
        }
        // Chien search: try every place.
        let rev: Vec<u8> = loc.iter().rev().copied().collect();
        let pos: Vec<usize> = (0..n).filter(|&i| eval(&rev, alpha(i)) == 0).map(|i| n - 1 - i).collect();
        if pos.len() != errs {
            return None;
        }
        // Forney: how wrong each of those bytes is.
        let coef: Vec<usize> = pos.iter().map(|&q| n - 1 - q).collect();
        let errata = coef.iter().fold(vec![1u8], |e, &c| times(&e, &add(&[1], &[alpha(c), 0])));
        let synd_rev: Vec<u8> = synd.iter().rev().copied().collect();
        let product = times(&synd_rev, &errata);
        let mut eval_poly = product[product.len() - errata.len()..].to_vec();
        eval_poly.reverse();
        let xs: Vec<u8> = coef.iter().map(|&c| alpha(c)).collect();
        let mut fixed = word.to_vec();
        for (i, &xi) in xs.iter().enumerate() {
            let xi_inv = div(1, xi);
            let prime = xs.iter().enumerate().filter(|(j, _)| *j != i).fold(1u8, |acc, (_, &xj)| mul(acc, 1 ^ mul(xi_inv, xj)));
            if prime == 0 {
                return None;
            }
            let rev_eval: Vec<u8> = eval_poly.iter().rev().copied().collect();
            let y = mul(xi, eval(&rev_eval, xi_inv));
            fixed[pos[i]] ^= div(y, prime);
        }
        syndromes(&fixed, p).iter().all(|&s| s == 0).then(|| fixed[..n - p].to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny random number maker, so the tests are the same every time.
    struct Dice(u64);
    impl Dice {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
    }

    fn payload(n: usize, dice: &mut Dice) -> Vec<u8> {
        (0..n).map(|_| dice.next() as u8).collect()
    }

    /// The picture as a program would draw it: `cell` pixels per cell, a white margin.
    fn render(g: &Grid, cell: usize) -> (usize, usize, Vec<u8>) {
        let (tw, th) = g.size();
        let (w, h) = ((tw + 2 * MARGIN) * cell, (th + 2 * MARGIN) * cell);
        let mut img = vec![255u8; w * h];
        for y in 0..th {
            for x in 0..tw {
                if g.at(x, y) {
                    for yy in 0..cell {
                        let row = ((y + MARGIN) * cell + yy) * w;
                        img[row + (x + MARGIN) * cell..row + (x + MARGIN + 1) * cell].fill(20);
                    }
                }
            }
        }
        (w, h, img)
    }

    #[test]
    fn reed_solomon_fixes_up_to_half_the_parity() {
        let mut dice = Dice(7);
        for round in 0..300 {
            let (k, p) = (1 + dice.below(200), 2 + dice.below(50));
            if k + p > 255 {
                continue;
            }
            let data = payload(k, &mut dice);
            let mut word = rs::encode(&data, p);
            let wrong = if round % 3 == 0 { p / 2 } else { dice.below(p / 2 + 1) };
            let mut spots = std::collections::HashSet::new();
            while spots.len() < wrong {
                spots.insert(dice.below(word.len()));
            }
            for &s in &spots {
                word[s] ^= 1 + dice.below(255) as u8;
            }
            assert_eq!(rs::decode(&word, p).as_deref(), Some(&data[..]), "k={k} p={p} wrong={wrong}");
        }
        // Too many mistakes: no answer, and no panic.
        let data = payload(40, &mut dice);
        let mut word = rs::encode(&data, 10);
        for b in word.iter_mut().take(20) {
            *b ^= 0x5A;
        }
        assert!(rs::decode(&word, 10).is_none_or(|d| d != data));
    }

    #[test]
    fn bytes_go_through_the_grid() {
        let mut dice = Dice(11);
        for n in [0, 1, 30, 200, 1000, 1700] {
            let data = payload(n, &mut dice);
            let g = encode(&data).unwrap();
            assert!(g.w % 2 == 1 && g.h % 2 == 1 && g.w <= MAX_W);
            assert_eq!(decode(g.w, g.h, &g.dark), Some(data), "{n} bytes");
        }
        assert!(encode(&payload(4000, &mut dice)).is_none(), "too much for one picture");
    }

    #[test]
    fn a_drawn_picture_reads_back() {
        let mut dice = Dice(3);
        let data = payload(1000, &mut dice);
        let g = encode(&data).unwrap();
        for cell in [3, 6, 9] {
            let (w, h, img) = render(&g, cell);
            assert_eq!(read(w, h, &img).as_deref(), Some(&data[..]), "cell {cell}");
            // Light on dark, as Modivi draws it.
            let turned: Vec<u8> = img.iter().map(|&v| (214 - v as u32 * 166 / 235) as u8).collect();
            assert_eq!(read(w, h, &turned).as_deref(), Some(&data[..]), "light on dark, cell {cell}");
        }
    }

    /// What a messenger does to it: a JPEG of poor quality, made smaller, put among other things.
    #[test]
    fn a_squeezed_picture_reads_back() {
        use image::{GrayImage, ImageEncoder, codecs::jpeg::JpegEncoder, imageops};
        let mut dice = Dice(5);
        let data = payload(1060, &mut dice);
        let g = encode(&data).unwrap();
        let (w, h, img) = render(&g, 6);
        let gray = GrayImage::from_raw(w as u32, h as u32, img).unwrap();
        for quality in [40, 70] {
            let mut jpeg = Vec::new();
            JpegEncoder::new_with_quality(&mut jpeg, quality).write_image(gray.as_raw(), w as u32, h as u32, image::ExtendedColorType::L8).unwrap();
            let back = image::load_from_memory(&jpeg).unwrap().to_luma8();
            assert_eq!(read(w, h, back.as_raw()).as_deref(), Some(&data[..]), "JPEG quality {quality}");
        }
        // Made smaller: 6-pixel cells become about 4.
        let small = imageops::resize(&gray, w as u32 * 7 / 10, h as u32 * 7 / 10, imageops::FilterType::Triangle);
        assert_eq!(read(small.width() as usize, small.height() as usize, small.as_raw()).as_deref(), Some(&data[..]), "smaller");
        // A screenshot of a dark chat: the picture in the middle, with bright and dark things around it.
        let (bw, bh) = (w + 400, h + 300);
        let mut big = vec![30u8; bw * bh];
        for y in 0..h {
            big[(y + 200) * bw + 150..(y + 200) * bw + 150 + w].copy_from_slice(&gray.as_raw()[y * w..(y + 1) * w]);
        }
        for _ in 0..400 {
            let (x, y) = (dice.below(bw - 20), dice.below(150));
            for yy in y..y + 12 {
                big[yy * bw + x..yy * bw + x + 8].fill(230);
            }
        }
        assert_eq!(read(bw, bh, &big).as_deref(), Some(&data[..]), "in a screenshot");
    }

    #[test]
    fn no_code_no_answer() {
        let mut dice = Dice(9);
        let (w, h) = (300, 200);
        let noise: Vec<u8> = (0..w * h).map(|_| if dice.below(2) == 0 { 0 } else { 255 }).collect();
        assert!(read(w, h, &noise).is_none());
        // A black frame with nothing sensible inside.
        let mut boxed = vec![255u8; w * h];
        for y in 20..180 {
            for x in 20..280 {
                if !(26..174).contains(&y) || !(26..274).contains(&x) {
                    boxed[y * w + x] = 0;
                }
            }
        }
        assert!(read(w, h, &boxed).is_none());
    }
}
