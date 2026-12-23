//! The app's icon: the "M" of the pixel name, light green on top like grass, on a dark rounded square.
//! Painted in code (no picture files): for the window, and through `build.rs` for the exe file itself, so this
//! file must not use anything but the standard library.

/// The "M" of the pixel name (`ui::LETTERS`): 5 × 7 cells.
const M: [&[u8; 5]; 7] = [b"#...#", b"##.##", b"#.#.#", b"#.#.#", b"#...#", b"#...#", b"#...#"];

/// The icon, `size` × `size` pixels, as RGBA bytes, rows from the top.
pub fn rgba(size: u32) -> Vec<u8> {
    paint(size, size as f32 / 8.0, |x, y| corner(x as f32 + 0.5, y as f32 + 0.5, size as f32))
}

/// The letter in the middle, `cell` pixels a cell, on the dark square; `inside`: how much of a pixel the square covers.
fn paint(size: u32, cell: f32, inside: impl Fn(i32, i32) -> f32) -> Vec<u8> {
    let s = size as i32;
    // Whole pixels per cell, so the letter stays sharp at every size.
    let cell = (cell.round() as i32).max(1);
    let (x0, y0) = ((s - 5 * cell) / 2, (s - 7 * cell) / 2);
    let letter = |x: i32, y: i32| {
        let (cx, cy) = (x - x0, y - y0);
        (0..5 * cell).contains(&cx) && (0..7 * cell).contains(&cy) && M[(cy / cell) as usize][(cx / cell) as usize] == b'#'
    };
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let alpha = (inside(x, y) * 255.0).round() as u8;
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

/// The icon for macOS, which `macos/build.sh` packs into the app as `AppIcon.icns`.
///
/// macOS wants the shape drawn: an 824 px square in the middle of 1024, its corners those of Apple's own rounded
/// rectangle (not arcs: they begin to bend earlier). macOS 26 and later fit an icon of that shape to their own; one
/// that sticks out of it they make smaller and put on a grey plate. Sources: Apple's WWDC25 "Say hello to the new
/// look of app icons", <https://developer.apple.com/forums/thread/670578> (the sizes).
#[cfg(test)]
mod mac {
    /// Apple's corner for a radius of 1, from the top edge to the side one: a line of cubic curves, each a point (how
    /// far from the corner along the top, how far down) after its two handles.
    const START: (f32, f32) = (1.528665, 0.0);
    const CURVES: [[(f32, f32); 3]; 3] = [
        [(1.088493, 0.0), (0.868407, 0.0), (0.631494, 0.074911)],
        [(0.372824, 0.169060), (0.169060, 0.372824), (0.074911, 0.631494)],
        [(0.0, 0.868407), (0.0, 1.088493), (0.0, 1.528665)],
    ];

    /// The icon, `size` × `size` pixels, as RGBA bytes, rows from the top.
    pub fn rgba(size: u32) -> Vec<u8> {
        let edge = (size as f32 * 100.0 / 1024.0).round().max(1.0);
        let side = size as f32 - 2.0 * edge;
        let r = side * 185.4 / 824.0;
        let mut line = vec![START];
        for [a, b, end] in CURVES {
            let from = *line.last().unwrap();
            line.extend((1..=32).map(|k| {
                let t = k as f32 / 32.0;
                let at = |p: f32, a: f32, b: f32, q: f32| p * (1.0 - t).powi(3) + 3.0 * a * t * (1.0 - t).powi(2) + 3.0 * b * t * t * (1.0 - t) + q * t.powi(3);
                (at(from.0, a.0, b.0, end.0), at(from.1, a.1, b.1, end.1))
            }));
        }
        // How far in from the side the shape begins, `down` pixels below its top (or above its bottom).
        let inset = |down: f32| {
            let d = down / r;
            line.windows(2).find(|w| d <= w[1].1).map_or(0.0, |w| w[0].0 + (w[1].0 - w[0].0) * ((d - w[0].1) / (w[1].1 - w[0].1).max(1e-6))) * r
        };
        // Eight thin rows a pixel; along each, exactly how much of the pixel is inside.
        const THIN: usize = 8;
        let rows: Vec<Option<f32>> = (0..size as usize * THIN)
            .map(|k| (k as f32 + 0.5) / THIN as f32 - edge)
            .map(|y| (0.0..=side).contains(&y).then(|| inset(y.min(side - y))))
            .collect();
        super::paint(size, side / 9.0, |x, y| {
            let from = x as f32 - edge;
            let thin = &rows[y as usize * THIN..][..THIN];
            thin.iter().flatten().map(|i| ((from + 1.0).min(side - i) - from.max(*i)).clamp(0.0, 1.0)).sum::<f32>() / THIN as f32
        })
    }

    #[test]
    fn the_shape_macos_wants() {
        let icon = rgba(1024);
        let alpha = |x: usize, y: usize| icon[(y * 1024 + x) * 4 + 3];
        // 100 clear pixels on each side of an 824 px square.
        for k in [0, 99, 924, 1023] {
            assert_eq!((alpha(k, 512), alpha(512, k)), (0, 0), "{k}");
        }
        for k in [100, 923] {
            assert_eq!((alpha(k, 512), alpha(512, k)), (255, 255), "{k}");
        }
        // The corners bend from 1.53 radii on (283 px), and are cut where Apple's are: 0.29 radius off along the diagonal.
        assert_eq!((alpha(100 + 290, 100), alpha(100 + 200, 100)), (255, 0));
        assert_eq!((alpha(100 + 48, 100 + 48), alpha(100 + 60, 100 + 60)), (0, 255));
        for (x, y) in (100..512).flat_map(|x| [(x, 101), (x, 150), (x, 300)]) {
            assert_eq!(alpha(x, y), alpha(1023 - x, y), "left as right at {x}, {y}");
            assert_eq!(alpha(x, y), alpha(x, 1023 - y), "top as bottom at {x}, {y}");
        }
        // The letter does not touch the edges, at the smallest size too.
        for size in [16usize, 32, 64, 128, 256, 512, 1024] {
            let icon = rgba(size as u32);
            let green = |x: usize, y: usize| icon[(y * size + x) * 4 + 1] > 100 && icon[(y * size + x) * 4 + 3] > 0;
            let rows: Vec<usize> = (0..size).filter(|&y| (0..size).any(|x| green(x, y))).collect();
            let (top, bottom) = (rows[0], size - 1 - rows[rows.len() - 1]);
            assert!(top.min(bottom) * 1024 / size > 150, "{size}: {top} above, {bottom} below");
        }
    }

    /// Not a check: writes the pictures `iconutil` makes `AppIcon.icns` of into the folder `MODIVI_ICONSET`.
    #[test]
    #[ignore = "makes the app's icon for macOS, in the build"]
    fn mac_iconset() {
        let dir = std::path::PathBuf::from(std::env::var_os("MODIVI_ICONSET").expect("MODIVI_ICONSET names the folder"));
        std::fs::create_dir_all(&dir).unwrap();
        for points in [16, 32, 128, 256, 512] {
            for (scale, end) in [(1, ""), (2, "@2x")] {
                let size = points * scale;
                image::RgbaImage::from_raw(size, size, rgba(size)).unwrap().save(dir.join(format!("icon_{points}x{points}{end}.png"))).unwrap();
            }
        }
    }
}

/// The pictures of the installer for Windows (`installer/modivi.iss`).
#[cfg(test)]
mod installer {
    use super::{paint, rgba};
    use std::path::PathBuf;

    /// An `.ico` file: the head, a line for each size, then the pictures, as PNG (Windows reads them since Vista).
    fn ico(pictures: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let mut out: Vec<u8> = [0u16, 1, pictures.len() as u16].iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut at = out.len() + 16 * pictures.len();
        for (size, png) in pictures {
            let side = if *size >= 256 { 0 } else { *size as u8 }; // 0 means 256
            out.extend([side, side, 0, 0, 1, 0, 32, 0]); // no palette; one plane, 32 bits a pixel
            out.extend((png.len() as u32).to_le_bytes());
            out.extend((at as u32).to_le_bytes());
            at += png.len();
        }
        pictures.iter().for_each(|(_, png)| out.extend(png));
        out
    }

    /// Not a check: writes the pictures into the folder `MODIVI_INSTALLER`.
    #[test]
    #[ignore = "makes the installer's pictures, in the build"]
    fn installer_pictures() {
        let dir = PathBuf::from(std::env::var_os("MODIVI_INSTALLER").expect("MODIVI_INSTALLER names the folder"));
        std::fs::create_dir_all(&dir).unwrap();
        let picture = |w: u32, h: u32, dots: Vec<u8>| image::RgbaImage::from_raw(w, h, dots).unwrap();
        let png = |size: u32| {
            let mut out = std::io::Cursor::new(Vec::new());
            picture(size, size, rgba(size)).write_to(&mut out, image::ImageFormat::Png).unwrap();
            (size, out.into_inner())
        };
        std::fs::write(dir.join("Modivi.ico"), ico(&[16, 24, 32, 48, 64, 128, 256].map(png))).unwrap();
        // In the corner of each page, with room around it.
        let mut small = image::RgbaImage::new(256, 256);
        image::imageops::replace(&mut small, &picture(200, 200, rgba(200)), 28, 28);
        small.save(dir.join("small.png")).unwrap();
        // The left side of the last page, 164 : 314: the letter in the middle of the icon's own dark.
        let (w, h) = (492, 942);
        let square = paint(w, 40.0, |_, _| 1.0);
        let dark = square[..4].repeat((w * (h - w) / 2) as usize);
        picture(w, h, [dark.clone(), square, dark].concat()).save(dir.join("tall.png")).unwrap();
    }
}
