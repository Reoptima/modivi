//! The winter look: snow on the letters of the logo in the side menu, from 15 December to 14 January by the computer's
//! own date. It lies still and is a hundred squares, so it asks for no frames and no texture. Its switch is under the
//! playful animations' in the settings; the contrast mode has none of it, and a screen reader hears nothing of it.

use super::*;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);

const SNOW: Color32 = Color32::from_rgb(250, 252, 255);
/// Where the snow ends on a letter: a little blue, deeper on the light page, else white snow is lost there.
const EDGE_DARK: Color32 = Color32::from_rgb(196, 216, 236);
const EDGE_LIGHT: Color32 = Color32::from_rgb(176, 204, 232);

/// Whether a day is of the winter look.
fn season(month: i64, day: i64) -> bool {
    matches!((month, day), (12, 15..) | (1, ..=14))
}

/// Puts the switch in. The day is asked once: a window left open into 15 January keeps its snow until it is closed.
pub fn set(wanted: bool) {
    static SEASON: OnceLock<bool> = OnceLock::new();
    let now = || {
        let now = crate::time::now();
        let [_, month, day, ..] = crate::time::civil(now as i64 + crate::os::local_offset(now));
        season(month, day)
    };
    ON.store(wanted && *SEASON.get_or_init(now), Relaxed);
}

pub fn on() -> bool {
    ON.load(Relaxed) && !contrast()
}

/// The snow on the logo's `cells`, in halves of a cell: column, row, and whether it is the snow's lower edge. It lies on
/// what is open to the sky in the upper half of the letters, not down inside the "v".
fn snow(cells: &[(i32, i32)]) -> Vec<(i32, i32, bool)> {
    let top = |x: i32| cells.iter().filter(|c| c.0 == x).map(|c| c.1).min();
    let width = cells.iter().map(|c| c.0 + 1).max().unwrap_or(0);
    let mut out = Vec::new();
    for x in 0..width {
        let Some(y) = top(x).filter(|y| *y <= 3) else { continue };
        // The heap above the letter: its ends are rounded, unless the letter goes on or stands higher there.
        let holds = |n: i32| top(n).is_some_and(|t| t <= y);
        let alone = top(x - 1) != Some(y) && top(x + 1) != Some(y);
        // On the letter itself: half a cell of snow, here and there a drip under it, as on a snowy block of grass.
        for (half, side) in [(0, x - 1), (1, x + 1)] {
            let column = x * 2 + half;
            if holds(side) || alone {
                out.push((column, y * 2 - 1, false));
            }
            let drip = (column + y) * 5 % 7 < 3;
            out.push((column, y * 2, !drip));
            if drip {
                out.push((column, y * 2 + 1, true));
            }
        }
    }
    out
}

/// Lays the snow on a logo drawn at `at` with cells of `px` points; `hop`: how high the letter in a column is now.
pub fn paint(p: &egui::Painter, at: egui::Pos2, px: f32, cells: &[(i32, i32)], hop: impl Fn(i32) -> f32) {
    let half = px / 2.0;
    let edge = if LIGHT.load(Relaxed) { EDGE_LIGHT } else { EDGE_DARK };
    for (x, y, lower) in snow(cells) {
        let r = Rect::from_min_size(at + vec2(x as f32 * half, y as f32 * half - hop(x / 2)), vec2(half, half));
        p.rect_filled(r, 0.0, if lower { edge } else { SNOW });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_around_the_new_year() {
        for (month, day, winter) in [(12, 14, false), (12, 15, true), (12, 31, true), (1, 1, true), (1, 14, true), (1, 15, false), (6, 20, false)] {
            assert_eq!(season(month, day), winter, "{day}.{month}");
        }
    }

    /// Every letter has snow; none of it hangs in the air, lies twice in one place or sticks out of the word's sides.
    #[test]
    fn snow_lies_on_the_letters() {
        let (cells, (w, _)) = logo_cells();
        let snow = snow(&cells);
        for letter in 0..LETTERS.len() {
            assert!(snow.iter().any(|s| letter_of(s.0 / 2) == letter), "letter {letter}");
        }
        for (k, &(x, y, lower)) in snow.iter().enumerate() {
            assert!((0..w * 2).contains(&x) && y >= -1, "{x} {y}");
            let on = cells.contains(&(x / 2, y.div_euclid(2)));
            assert!(on || (!lower && cells.contains(&(x / 2, (y + 1).div_euclid(2)))), "{x} {y}");
            assert!(!snow[..k].iter().any(|s| (s.0, s.1) == (x, y)), "{x} {y} twice");
        }
    }
}
