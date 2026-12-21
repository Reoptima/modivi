//! The app's icon: the "M" of the pixel name, light green on top like grass, on a dark rounded square.
//! Painted in code (no picture files): for the window, and through `build.rs` for the exe file itself, so this
//! file must not use anything but the standard library.

/// The "M" of the pixel name (`ui::LETTERS`): 5 × 7 cells.
const M: [&[u8; 5]; 7] = [b"#...#", b"##.##", b"#.#.#", b"#.#.#", b"#...#", b"#...#", b"#...#"];

/// The icon, `size` × `size` pixels, as RGBA bytes, rows from the top.
pub fn rgba(size: u32) -> Vec<u8> {
    let s = size as i32;
    // Whole pixels per cell, so the letter stays sharp at every size.
    let cell = ((size as f32 / 8.0).round() as i32).max(1);
    let (x0, y0) = ((s - 5 * cell) / 2, (s - 7 * cell) / 2);
    let letter = |x: i32, y: i32| {
        let (cx, cy) = (x - x0, y - y0);
        (0..5 * cell).contains(&cx) && (0..7 * cell).contains(&cy) && M[(cy / cell) as usize][(cx / cell) as usize] == b'#'
    };
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let alpha = (corner(x as f32 + 0.5, y as f32 + 0.5, size as f32) * 255.0).round() as u8;
            let [r, g, b] = if letter(x, y) {
                // Light green on top, the app's green at the bottom.
                let t = ((y - y0) / cell) as f32 / 6.0;
                let mix = |a: f32, b: f32| (a + (b - a) * t).round() as u8;
                [mix(140.0, 22.0), mix(230.0, 163.0), mix(120.0, 90.0)]
            } else if letter(x - (cell / 2).max(1), y - (cell / 2).max(1)) {
                [8, 9, 11] // the letter's shadow, as in the name
            } else {
                [26, 29, 34]
            };
            out.extend([r, g, b, alpha]);
        }
    }
    out
}

/// How much of the pixel at (x, y) is inside the rounded square: 1 inside, 0 outside, soft at the edge.
fn corner(x: f32, y: f32, size: f32) -> f32 {
    let r = size * 0.22;
    let half = size / 2.0;
    let (qx, qy) = ((x - half).abs() - (half - r), (y - half).abs() - (half - r));
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() - r;
    (0.5 - outside).clamp(0.0, 1.0)
}
