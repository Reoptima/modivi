//! Emoji and other signs in the names mods, worlds and servers have: the window's own fonts have none. They come from
//! the fonts of the system, found the first time such a sign is shown; until then nothing of them is loaded. The files
//! are mapped, not read: only the parts drawn are loaded, and they are not the program's own memory. egui draws emoji in
//! colour (the feature "color_fonts" of `epaint`): from COLR (Segoe UI Emoji) and from pictures in sbix (Apple Color
//! Emoji) or CBDT (Noto Color Emoji), whose fonts have no outlines.
//!
//! This is for the words of others. Modivi's own texts have no emoji: not every system has a font with them.

use eframe::egui::epaint::text::{FallbackRequest, FontData, FontInsert, FontProvider, GlyphBitmap, GlyphRasterizer, RasterizedGlyph};
use eframe::egui::{self, Color32, ColorImage, Vec2};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

/// What is asked for a sign, in this order: emoji, other signs, and letters of scripts the window's fonts have not
/// (Arabic, Georgian and others; Thai and those of India are in fonts of their own on Windows).
const KINDS: [&str; 5] = ["emoji", "signs", "letters", "thai", "india"];

/// Where each system keeps a font, the first one there is taken. The Linux and macOS places are what those systems
/// usually have; they are not checked on a real one.
fn files(kind: &str) -> Vec<PathBuf> {
    if cfg!(windows) {
        let dir = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from).join("Fonts");
        let names: &[&str] = match kind {
            "emoji" => &["seguiemj.ttf"],
            "signs" => &["seguisym.ttf"],
            "letters" => &["segoeui.ttf"],
            "thai" => &["LeelawUI.ttf"],
            _ => &["Nirmala.ttc", "Nirmala.ttf"],
        };
        return names.iter().map(|n| dir.join(n)).collect();
    }
    let mac = cfg!(target_os = "macos");
    let paths: &[&str] = match kind {
        "thai" | "india" => &[],
        "emoji" if mac => &["/System/Library/Fonts/Apple Color Emoji.ttc"],
        "signs" if mac => &["/System/Library/Fonts/Apple Symbols.ttf"],
        _ if mac => &["/System/Library/Fonts/Supplemental/Arial Unicode.ttf", "/Library/Fonts/Arial Unicode.ttf"],
        "emoji" => &[
            "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
            "/usr/share/fonts/noto/NotoColorEmoji.ttf",
            "/usr/share/fonts/google-noto-color-emoji-fonts/NotoColorEmoji.ttf",
            "/usr/share/fonts/google-noto-emoji/NotoColorEmoji.ttf",
        ],
        "signs" => &["/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf", "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf"],
        _ => &["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/TTF/DejaVuSans.ttf", "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf"],
    };
    paths.iter().map(PathBuf::from).collect()
}

/// A font of the system, for what the fonts before it do not have. egui asks once for each sign none of its fonts has,
/// and goes on to the next when this one has it not either.
struct System {
    kind: &'static str,
    font: OnceLock<Option<FontData>>,
}

impl FontProvider for System {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        // A font's private signs are its own icons, not what was meant in a name.
        if request.cluster.starts_with(|c| matches!(c, '\u{E000}'..='\u{F8FF}' | '\u{F0000}'..)) {
            return None;
        }
        let font = self.font.get_or_init(|| {
            let mut font = FontData::from_blob(files(self.kind).iter().find_map(|f| crate::i18n::load(f))?, 0);
            if cfg!(windows) && self.kind == "emoji" {
                font.tweak.y_offset_factor = 0.15; // Segoe UI Emoji sat a little above the letters (seen on a screenshot)
            }
            Some(font)
        });
        Some(FontInsert::new(self.kind, font.clone()?, Vec::new()))
    }
}

/// The fonts above, and nothing in place of a sign that no font has (egui draws an empty box).
pub fn setup(ctx: &egui::Context) {
    for kind in KINDS {
        ctx.add_font_provider(Arc::new(System { kind, font: OnceLock::new() }));
    }
    // One clear pixel: egui takes a picture with none for no answer.
    ctx.add_glyph_rasterizer(GlyphRasterizer::new("modivi::nothing", |_| {
        let clear = GlyphBitmap { image: ColorImage::filled([1, 1], Color32::TRANSPARENT), offset_px: Vec2::ZERO, is_color: true };
        Some(RasterizedGlyph { bitmap: clear, advance_px: 0.0 })
    }));
}

/// Whether `c` only joins or changes the emoji beside it: a family of several, a heart as an emoji and not as a sign, a
/// digit in a frame, the flag of a part of a country.
fn joins(c: char) -> bool {
    matches!(c, '\u{200D}' | '\u{FE0E}' | '\u{FE0F}' | '\u{20E3}' | '\u{E0020}'..='\u{E007F}')
}

/// Whether the fonts have the sign `c` (`has`), or, for what joins emoji, emoji at all: without them such marks would be
/// left in a text that is blank.
pub fn drawn(c: char, has: impl Fn(char) -> bool) -> bool {
    has(if joins(c) { '\u{1F600}' } else { c })
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, FontId, RawInput};

    fn window() -> Context {
        let ctx = Context::default();
        crate::i18n::fonts(&ctx, "ru");
        crate::ui::setup(&ctx);
        ctx.run_ui(RawInput::default(), |_| {}).textures_delta.clear();
        ctx
    }

    fn width(ctx: &Context, s: &str) -> f32 {
        ctx.fonts_mut(|f| f.layout_no_wrap(s.into(), FontId::proportional(16.0), Color32::WHITE)).size().x
    }

    /// A sign no font has takes no room and shows no box.
    #[test]
    fn nothing_for_a_sign_no_font_has() {
        let ctx = window();
        assert_eq!(width(&ctx, "\u{10FFFF}\u{E000}"), 0.0);
        assert_eq!(width(&ctx, "a\u{10FFFF}b"), width(&ctx, "a") + width(&ctx, "b"));
        assert!(!ctx.fonts_mut(|f| f.has_glyph(&FontId::default(), '\u{E000}')));
    }

    /// The system's fonts are found only once a sign the window's own have not is shown, one at a time; emoji put
    /// together of several are one wide.
    #[cfg(windows)]
    #[test]
    fn emoji_of_the_system_when_shown() {
        let ctx = window();
        let found = || ctx.fonts_mut(|f| f.discovered_fonts().iter().map(|f| f.name.clone()).collect::<Vec<_>>());
        width(&ctx, "Sodium 0.6.13 — «Всё равно играть» 日本語 中文 한국어…");
        assert!(found().is_empty(), "nothing of them for the window's own words: {:?}", found());
        if files("emoji").iter().all(|f| !f.is_file()) {
            return; // a Windows without its emoji
        }
        let one = width(&ctx, "😀");
        assert!(one > 10.0);
        assert_eq!(found(), ["emoji"]);
        let glyph = ctx.fonts_mut(|f| f.layout_no_wrap("😀".into(), FontId::proportional(16.0), Color32::WHITE)).rows[0].glyphs[0];
        assert!(glyph.is_color && !glyph.uv_rect.is_nothing(), "in its own colours (the feature color_fonts)");
        let family = "👨\u{200D}👩\u{200D}👧";
        for together in [family, "👍🏽", "🏳\u{FE0F}\u{200D}🌈", "☕\u{FE0F}", "❤\u{FE0F}"] {
            let w = width(&ctx, together);
            assert!((w - one).abs() < 4.0, "{together}: {w} wide, one emoji is {one}");
        }
        assert!(width(&ctx, "1\u{FE0F}\u{20E3}") <= width(&ctx, "1"), "the frame of a digit is left out, no box for it");
        let heights = [family, "😀", "Sodium"].map(|s| ctx.fonts_mut(|f| f.layout_no_wrap(s.into(), FontId::proportional(16.0), Color32::WHITE)).size().y);
        assert!(heights.iter().all(|h| *h == heights[0]), "a line with emoji is as tall as one without: {heights:?}");
    }

    /// The marks between emoji stay where emoji are shown, and go with them elsewhere.
    #[test]
    fn marks_go_with_the_emoji() {
        let some = |c: char| (c as u32) < 0x2000;
        assert!(drawn('a', some) && !drawn('✨', some) && !drawn('\u{200D}', some) && !drawn('\u{FE0F}', some));
        assert!(drawn('\u{200D}', |_| true) && drawn('\u{FE0F}', |c| c == '😀'));
    }
}
