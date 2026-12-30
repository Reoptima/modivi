//! The words in the window, in the player's language. Each source file keeps its texts in `i18n/<lang>/<file>.ftl`
//! (Fluent: plural forms, cases and the like are the translation's business, not the code's). Russian is the
//! source; a missing text falls back to English, then to Russian. Every language is inside the exe.
//!
//! In code: `t!("pages-title")`, `t!("pages-files", n = 5, name = it.name())`, `t!("pages-button.tip")` for an
//! attribute, `ts!("…")` where a `&'static str` is needed. Ids are literals, so the tests can check them.

use fluent_bundle::concurrent::FluentBundle;
pub use fluent_bundle::FluentArgs;
use fluent_bundle::{FluentResource, FluentValue};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

/// The text with this id ("id" or "id.attribute") in the chosen language.
macro_rules! t {
    ($id:literal) => {
        $crate::i18n::text($id, None)
    };
    ($id:literal, $($k:ident = $v:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::FluentArgs::new();
        $( args.set(stringify!($k), $crate::i18n::Arg::arg($v)); )+
        $crate::i18n::text($id, Some(&args))
    }};
}

/// The same as a `&'static str`, for the few places whose type wants one (kept once per language and id).
macro_rules! ts {
    ($id:literal) => {
        $crate::i18n::fixed($id)
    };
}

/// A word of the system's own windows ("Разрешить доступ" in Windows' window about the network), in the language
/// the system shows it in, which may not be the window's: a text quoting it gets it as a value (`system_word`).
macro_rules! sys {
    ($id:literal) => {
        $crate::i18n::system_word($id)
    };
}

/// A language the window can speak: its code and its name in itself.
pub struct Lang {
    pub code: &'static str,
    pub name: &'static str,
}

pub const LANGS: [Lang; 12] = [
    Lang { code: "ru", name: "Русский" },
    Lang { code: "en", name: "English" },
    Lang { code: "es", name: "Español" },
    Lang { code: "pt-BR", name: "Português (Brasil)" },
    Lang { code: "de", name: "Deutsch" },
    Lang { code: "fr", name: "Français" },
    Lang { code: "pl", name: "Polski" },
    Lang { code: "tr", name: "Türkçe" },
    Lang { code: "uk", name: "Українська" },
    Lang { code: "ja", name: "日本語" },
    Lang { code: "ko", name: "한국어" },
    Lang { code: "zh-CN", name: "简体中文" },
];

// Every file of `i18n/`, deflated by `build.rs`: (language, how many texts, its files as "name\0text\0…").
// Kept as they are, the texts would be ~1.4 MB of the exe; a bundle copies its text to the heap anyway.
include!(concat!(env!("OUT_DIR"), "/i18n.rs"));

/// A language's files of texts as `build.rs` packed them (empty for a language that is not there).
fn unpack(code: &str) -> String {
    let mut all = String::new();
    if let Some((_, _, packed)) = PACKED.iter().find(|(c, ..)| *c == code) {
        // Packed by build.rs from UTF-8 files, so this fails only in a broken exe: then no texts, only ids.
        let _ = flate2::read::DeflateDecoder::new(*packed).read_to_string(&mut all);
    }
    all
}

/// The (name, text) of each file in what `unpack` gives.
fn files(all: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut parts = all.split('\0');
    std::iter::from_fn(move || Some((parts.next()?, parts.next()?)))
}

type Bundle = FluentBundle<FluentResource>;

/// The chosen language, then English, then Russian: where a text is looked for, in order.
struct Chain {
    code: &'static str,
    bundles: Vec<Bundle>,
}

static NOW: RwLock<Option<Arc<Chain>>> = RwLock::new(None);

fn bundle(code: &'static str) -> Bundle {
    let mut b = Bundle::new_concurrent(vec![code.parse().unwrap_or_default()]);
    b.set_use_isolating(false); // the bidi marks around values would show as boxes: no right-to-left here
    for (_, text) in files(&unpack(code)) {
        // A broken line loses only that message (the tests catch it); the rest of the file still works.
        let res = FluentResource::try_new(text.to_string()).unwrap_or_else(|(res, _)| res);
        let _ = b.add_resource(res);
    }
    b
}

/// Shows the window in this language from now on (a code from `LANGS`; anything else means Russian).
pub fn set(code: &str) {
    let code = LANGS.iter().find(|l| l.code == code).map_or("ru", |l| l.code);
    let mut chain = vec![code];
    for c in ["en", "ru"] {
        if !chain.contains(&c) {
            chain.push(c);
        }
    }
    let now = Arc::new(Chain { code, bundles: chain.into_iter().map(bundle).collect() });
    if let Ok(mut w) = NOW.write() {
        *w = Some(now);
    }
}

fn now() -> Arc<Chain> {
    if let Some(c) = NOW.read().ok().and_then(|r| r.clone()) {
        return c;
    }
    set("ru"); // until a language is chosen (tests): the source language
    NOW.read().ok().and_then(|r| r.clone()).unwrap_or_else(|| Arc::new(Chain { code: "ru", bundles: vec![bundle("ru")] }))
}

/// Holds the language as a thread in the middle of changing it does, for a test of what must not wait for it.
#[cfg(test)]
pub fn hold_for_test() -> impl Drop {
    NOW.write().unwrap()
}

/// The language the window speaks now.
pub fn current() -> &'static str {
    now().code
}

thread_local! {
    /// On this thread `t!` speaks English, whatever the window speaks (see `in_english`).
    static ENGLISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with `t!` giving the English texts on this thread only: the search (Ctrl+K) understands English words
/// in any language. Not for `ts!`: it keeps its texts by the window's language.
pub fn in_english<R>(f: impl FnOnce() -> R) -> R {
    struct Back;
    impl Drop for Back {
        fn drop(&mut self) {
            ENGLISH.set(false);
        }
    }
    ENGLISH.set(true);
    let _back = Back;
    f()
}

/// The text with this id ("id" or "id.attribute"), with its values put in. Use `t!` instead: it checks less
/// at run time, but the tests can see its ids.
pub fn text(id: &str, args: Option<&FluentArgs>) -> String {
    let (msg, attr) = id.split_once('.').map_or((id, None), |(m, a)| (m, Some(a)));
    let now = now();
    // English is first in the chain when the window speaks it, else second (see `set`).
    let from = if ENGLISH.get() { (now.code != "en") as usize } else { 0 };
    for b in &now.bundles[from..] {
        let Some(m) = b.get_message(msg) else { continue };
        let pattern = match attr {
            Some(a) => m.get_attribute(a).map(|a| a.value()),
            None => m.value(),
        };
        if let Some(p) = pattern {
            let mut errors = Vec::new();
            return b.format_pattern(p, args, &mut errors).into_owned();
        }
    }
    id.to_string()
}

/// `text` as a `&'static str`: each language and id is kept once, so this does not grow.
pub fn fixed(id: &str) -> &'static str {
    static KEPT: Mutex<Option<HashMap<(&'static str, String), &'static str>>> = Mutex::new(None);
    let code = current();
    let Ok(mut kept) = KEPT.lock() else { return "" };
    let kept = kept.get_or_insert_with(HashMap::new);
    if let Some(s) = kept.get(&(code, id.to_string())) {
        return s;
    }
    let s: &'static str = Box::leak(text(id, None).into_boxed_str());
    kept.insert((code, id.to_string()), s);
    s
}

/// `sys!`: the text with this id (no values) in the system's language, when the window speaks it too; else in the
/// window's. Only the file the id names is read for it (an id starts with its file's name), once per id.
pub fn system_word(id: &str) -> &'static str {
    static KEPT: Mutex<Option<HashMap<(&'static str, String), &'static str>>> = Mutex::new(None);
    let code = current();
    let Ok(mut kept) = KEPT.lock() else { return "" };
    let kept = kept.get_or_insert_with(HashMap::new);
    if let Some(s) = kept.get(&(code, id.to_string())) {
        return s;
    }
    let word = from_system().and_then(|lang| in_file(lang, id)).unwrap_or_else(|| text(id, None));
    let s: &'static str = Box::leak(word.into_boxed_str());
    kept.insert((code, id.to_string()), s);
    s
}

/// A text with no values in language `code`, read from the one file its id names.
fn in_file(code: &str, id: &str) -> Option<String> {
    let all = unpack(code);
    let file = id.split('-').next()?;
    let (_, text) = files(&all).find(|(name, _)| *name == file)?;
    let mut b = Bundle::new_concurrent(vec![code.parse().ok()?]);
    b.set_use_isolating(false);
    let _ = b.add_resource(FluentResource::try_new(text.to_string()).unwrap_or_else(|(res, _)| res));
    let pattern = b.get_message(id)?.value()?;
    let mut errors = Vec::new();
    Some(b.format_pattern(pattern, None, &mut errors).into_owned())
}

/// A value for a text: words or a number. Numbers pick the plural form ("1 файл", "2 файла", "5 файлов").
/// A number with a fraction is better passed as words, already written the local way ("2,5").
pub trait Arg {
    fn arg(self) -> FluentValue<'static>;
}

impl Arg for String {
    fn arg(self) -> FluentValue<'static> {
        FluentValue::from(self)
    }
}

impl<T: AsRef<str> + ?Sized> Arg for &T {
    fn arg(self) -> FluentValue<'static> {
        FluentValue::from(self.as_ref().to_string())
    }
}

macro_rules! number_arg {
    ($($t:ty)*) => {
        $(impl Arg for $t {
            fn arg(self) -> FluentValue<'static> {
                FluentValue::from(self)
            }
        })*
    };
}
number_arg!(u8 u16 u32 u64 usize i32 i64 f32 f64);

// ---------- which language ----------

/// A language is offered once most of it is translated (as Modrinth does it: 80%); the rest comes in
/// English until then. The texts are counted at build time, so this inflates nothing.
pub fn ready(code: &str) -> bool {
    let count = |c: &str| PACKED.iter().find(|(p, ..)| *p == c).map_or(0, |(_, n, _)| *n);
    LANGS.iter().any(|l| l.code == code) && (code == "ru" || count(code) * 5 >= count("ru").max(1) * 4)
}

/// Where the language came from, to say it in the settings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Game,
    System,
    Default,
}

/// The language to speak when none is chosen in the settings: the game's own (in options.txt), unless it is
/// English, the game's default, and the system speaks one we have; else the system's; else English.
pub fn auto(root: &Path) -> (&'static str, Source) {
    let game = crate::game::options::read(root).and_then(|t| crate::game::options::get(&t, "lang").map(|v| v.trim().to_lowercase()));
    let game = game.as_deref().and_then(from_game).filter(|c| ready(c));
    let system = from_system().filter(|c| ready(c));
    match (game, system) {
        (Some(g), _) if g != "en" => (g, Source::Game),
        (_, Some(s)) => (s, Source::System),
        (Some(g), None) => (g, Source::Game),
        (None, None) => ("en", Source::Default),
    }
}

/// The game's code for the language the window speaks: mods and shader packs name their settings in it.
pub fn game_code() -> &'static str {
    game_code_of(current())
}

pub fn game_code_of(code: &str) -> &'static str {
    match code {
        "en" => "en_us",
        "es" => "es_es",
        "pt-BR" => "pt_br",
        "de" => "de_de",
        "fr" => "fr_fr",
        "pl" => "pl_pl",
        "tr" => "tr_tr",
        "uk" => "uk_ua",
        "ja" => "ja_jp",
        "ko" => "ko_kr",
        "zh-CN" => "zh_cn",
        _ => "ru_ru",
    }
}

/// The language for the game's code ("ru_ru", "pt_br", "es_mx"): the same language, whatever the country.
/// Traditional Chinese is not one of ours.
fn from_game(code: &str) -> Option<&'static str> {
    let (lang, country) = code.split_once('_').unwrap_or((code, ""));
    let ours = match lang {
        "pt" => "pt-BR",
        "zh" => (country == "cn" || country == "sg").then_some("zh-CN")?,
        "en" | "ru" | "es" | "de" | "fr" | "pl" | "tr" | "uk" | "ja" | "ko" => lang,
        _ => return None,
    };
    LANGS.iter().find(|l| l.code == ours).map(|l| l.code)
}

/// The language of a Linux or macOS locale ("ru_RU.UTF-8", "pt_BR", "zh_CN.GB2312"); "C" and "POSIX" say none. macOS
/// names Chinese by its letters: "zh-Hans-CN" and "zh-Hans" (simplified, ours), "zh-Hant-TW".
#[cfg_attr(windows, allow(dead_code))] // Windows says a language id instead; its tests still read locales
fn from_locale(locale: &str) -> Option<&'static str> {
    let code = locale.split(['.', '@']).next()?.to_lowercase().replace('-', "_");
    from_game(if code.starts_with("zh_hans") { "zh_cn" } else { &code })
}

/// The language the system shows its own windows in.
#[cfg(windows)]
fn from_system() -> Option<&'static str> {
    let id = crate::os::ui_language();
    let (primary, sub) = (id & 0x3ff, id >> 10);
    Some(match primary {
        0x19 => "ru",
        0x09 => "en",
        0x0a => "es",
        0x16 => "pt-BR",
        0x07 => "de",
        0x0c => "fr",
        0x15 => "pl",
        0x1f => "tr",
        0x22 => "uk",
        0x11 => "ja",
        0x12 => "ko",
        0x04 if sub == 0x02 || sub == 0x04 => "zh-CN", // China and Singapore write the simplified way
        _ => return None,
    })
}

/// Linux and macOS: the system's locale (`os::locale`).
#[cfg(not(windows))]
fn from_system() -> Option<&'static str> {
    from_locale(&crate::os::locale()?)
}

/// Picks the language at start: the one saved in the settings, if it is still offered, else `auto`.
pub fn init(root: &Path) -> &'static str {
    let code = of_player(root);
    set(code);
    code
}

/// The language the player's window speaks, whatever this program speaks now.
pub fn of_player(root: &Path) -> &'static str {
    let saved = crate::game::prefs::setting(root, crate::game::prefs::LANG);
    saved.as_str().filter(|c| ready(c)).and_then(|c| LANGS.iter().find(|l| l.code == c)).map_or_else(|| auto(root).0, |l| l.code)
}

/// A text with no values as the player's window has it, for the answers to an AI app: they are in English, but where a
/// thing is they have to tell in the player's words.
pub fn in_window(root: &Path, id: &str) -> String {
    in_file(of_player(root), id).unwrap_or_else(|| text(id, None))
}

// ---------- fonts ----------

/// Where each system keeps a font for Chinese, Japanese and Korean: (language, file, face in the file), the
/// lighter faces first, like the built-in font. Noto Sans CJK (Linux) is one file with all of them: face 0 is
/// Japanese, 1 Korean, 2 Simplified Chinese. The macOS places are as macOS 27 has them; the Linux ones are what those
/// systems usually have, not checked on a real one.
fn font_files() -> Vec<(&'static str, PathBuf, u32)> {
    let mut out = Vec::new();
    if cfg!(windows) {
        let dir = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from).join("Fonts");
        for (lang, files) in [
            ("ja", &["YuGothL.ttc", "YuGothR.ttc", "meiryo.ttc", "msgothic.ttc"][..]),
            ("zh-CN", &["msyhl.ttc", "msyh.ttc", "simsun.ttc"]),
            ("ko", &["malgunsl.ttf", "malgun.ttf", "gulim.ttc"]),
        ] {
            out.extend(files.iter().map(|f| (lang, dir.join(f), 0)));
        }
    } else if cfg!(target_os = "macos") {
        for (lang, file) in [
            ("ja", "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc"),
            ("zh-CN", "/System/Library/Fonts/Hiragino Sans GB.ttc"),
            ("ko", "/System/Library/Fonts/AppleSDGothicNeo.ttc"),
        ] {
            out.push((lang, PathBuf::from(file), 0));
        }
    } else {
        let noto = [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Light.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
        ];
        for (lang, face) in [("ja", 0), ("zh-CN", 2), ("ko", 1)] {
            out.extend(noto.iter().map(|f| (lang, PathBuf::from(f), face)));
        }
    }
    out
}

/// Chinese, Japanese and Korean letters come from the system's fonts: the built-in ones have none. The files are
/// mapped, not read: only the parts drawn are loaded, and they are not the app's own memory. On Windows and macOS
/// all three are there (the language list shows each name in its own letters); elsewhere, where the places are guesses,
/// only the window's own language gets one. That language goes first, for the characters these languages share but draw
/// differently. Emoji and other signs: `ui::emoji`.
pub fn fonts(ctx: &eframe::egui::Context, code: &str) {
    use eframe::egui::{FontData, FontDefinitions, FontFamily};
    static FONTS: Mutex<Vec<(&'static str, FontData)>> = Mutex::new(Vec::new());
    let Ok(mut found) = FONTS.lock() else { return };
    for (lang, path, face) in font_files() {
        let wanted = cfg!(any(windows, target_os = "macos")) || lang == code;
        if wanted && !found.iter().any(|(l, _)| *l == lang) && let Some(font) = load(&path) {
            let mut data = FontData::from_blob(font, face);
            data.tweak.y_offset_factor = lower(&path);
            found.push((lang, data));
        }
    }
    let mut defs = FontDefinitions::default();
    let mut order: Vec<&(&str, FontData)> = found.iter().collect();
    order.sort_by_key(|(lang, _)| *lang != code); // stable: the rest keep their order
    for (lang, data) in order {
        defs.font_data.insert(lang.to_string(), Arc::new(data.clone()));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            defs.families.entry(family).or_default().push(lang.to_string());
        }
    }
    ctx.set_fonts(defs);
}

/// How much lower a font's letters go, in parts of their size, to stand on one line with the others. Yu Gothic and
/// macOS's fonts have roomy lines, and egui puts a font's line in the middle of the row: the letters sat above the
/// others (seen on screenshots). The Chinese and Korean fonts of Windows sit right as they are.
fn lower(path: &Path) -> f32 {
    match path.file_name().map(|f| f.to_string_lossy()).as_deref() {
        Some(f) if f.starts_with("YuGoth") => 0.35,
        Some(f) if f.starts_with("ヒラギノ") || f.starts_with("Hiragino") => 0.23,
        Some("AppleSDGothicNeo.ttc") => 0.06,
        _ => 0.0,
    }
}

type Blob = Arc<dyn AsRef<[u8]> + Send + Sync>;

/// A font of the system, its file mapped into memory. Old fonts (MS Gothic, SimSun, Gulim) hold black-and-white pictures
/// of their letters too (the table `EBDT`), and egui's colour fonts take these for coloured ones: the letters came out
/// white whatever the text's colour. Such a file is read instead, without its pictures.
pub(crate) fn load(path: &Path) -> Option<Blob> {
    let font = crate::os::map_file(path)?;
    Some(match without_pictures(font) {
        Some(own) => Arc::new(own),
        None => Arc::new(font),
    })
}

/// The font file with its `EBDT` tables under another name in each face, so they are not found (the faces' tables stay
/// in their order); None when it has none.
fn without_pictures(font: &[u8]) -> Option<Vec<u8>> {
    let number = |at: usize, len: usize| Some(font.get(at..at + len)?.iter().fold(0usize, |n, b| n << 8 | *b as usize));
    let faces: Vec<usize> = if font.starts_with(b"ttcf") { (0..number(8, 4)?).map_while(|k| number(12 + 4 * k, 4)).collect() } else { vec![0] };
    let tables = faces.into_iter().flat_map(|face| (0..number(face + 4, 2).unwrap_or(0)).map(move |k| face + 12 + 16 * k));
    let pictures: Vec<usize> = tables.filter(|&at| font.get(at..at + 4) == Some(b"EBDT")).collect();
    let mut own = (!pictures.is_empty()).then(|| font.to_vec())?;
    for at in pictures {
        own[at..at + 4].copy_from_slice(b"EBDS");
    }
    Some(own)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    /// The fonts of macOS are where `font_files` says, and their letters stand on one line with the window's own: the
    /// middle of a character is by the middle of a capital letter.
    #[cfg(target_os = "macos")]
    #[test]
    fn letters_of_macos_on_one_line() {
        use eframe::egui::{Color32, Context, FontId, RawInput};
        assert_eq!(font_files().iter().filter(|(_, f, _)| !f.is_file()).count(), 0);
        for code in ["ja", "zh-CN", "ko", "ru"] {
            let ctx = Context::default();
            fonts(&ctx, code);
            ctx.run_ui(RawInput::default(), |_| {}).textures_delta.clear();
            let row = ctx.fonts_mut(|f| f.layout_no_wrap("H日国中文한글".into(), FontId::proportional(64.0), Color32::WHITE));
            let middle: Vec<f32> = row.rows[0].glyphs.iter().map(|g| (g.pos.y + g.uv_rect.offset.y + g.uv_rect.size.y / 2.0) / 64.0).collect();
            assert!(middle.iter().all(|m| (m - middle[0]).abs() < 0.07), "{code}: {middle:?}");
        }
    }

    /// The message ids of a file of texts: lines that start with a letter and have "=" in them (`build.rs`
    /// counts them by the same rule).
    fn ids(text: &str) -> impl Iterator<Item = &str> {
        text.lines().filter(|l| l.starts_with(|c: char| c.is_ascii_alphabetic())).filter_map(|l| l.split_once('=')).map(|(id, _)| id.trim())
    }

    /// The files of texts of each language in `LANGS`, inflated as the window does it: (name, text).
    fn texts() -> Vec<Vec<(String, String)>> {
        LANGS.iter().map(|l| files(&unpack(l.code)).map(|(n, t)| (n.to_string(), t.to_string())).collect()).collect()
    }

    /// All the Russian messages: the source the others follow.
    fn russian() -> BTreeMap<String, String> {
        files(&unpack("ru")).flat_map(|(_, t)| messages(t)).collect()
    }

    /// Each message of a file: its id and its whole text (value, variants and attributes).
    fn messages(text: &str) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let mut cur: Option<String> = None;
        for l in text.lines() {
            if l.starts_with(|c: char| c.is_ascii_alphabetic()) && l.contains('=') {
                let id = l.split_once('=').map(|(id, _)| id.trim().to_string()).unwrap_or_default();
                out.insert(id.clone(), l.to_string());
                cur = Some(id);
            } else if l.starts_with('#') || l.starts_with('-') {
                cur = None;
            } else if let Some(id) = &cur {
                out.entry(id.clone()).or_default().push_str(&format!("\n{l}"));
            }
        }
        out
    }

    /// The `$names` a message uses.
    fn vars(text: &str) -> BTreeSet<String> {
        text.split('$').skip(1).map(|s| s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect()).collect()
    }

    /// The `$names` a message shows as they are: `{ $name }`, not only `{ $name -> … }`.
    fn shown(text: &str) -> BTreeSet<String> {
        text.split('{')
            .skip(1)
            .filter_map(|s| {
                let s = s.trim_start().strip_prefix('$')?;
                let name: String = s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                s[name.len()..].trim_start().starts_with('}').then_some(name)
            })
            .collect()
    }

    /// The messages a message's marked words are explained by: `[words](id)` (`ui::term`).
    fn marks(text: &str) -> BTreeSet<String> {
        text.split("](").skip(1).filter_map(|s| s.split_once(')')).map(|(id, _)| id.to_string()).filter(|id| id.contains('-') && !id.contains([' ', '/', ':'])).collect()
    }

    /// The attribute names of a message.
    fn attrs(text: &str) -> BTreeSet<String> {
        text.lines().skip(1).filter_map(|l| l.trim_start().strip_prefix('.')).filter_map(|l| l.split_once('=')).map(|(a, _)| a.trim().to_string()).collect()
    }

    #[test]
    fn every_file_reads() {
        let all = texts();
        let names = |files: &[(String, String)]| files.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>();
        assert!(all[0].len() >= 20, "the Russian texts are packed: {:?}", names(&all[0]));
        for (lang, files) in LANGS.iter().zip(&all) {
            assert_eq!(names(files), names(&all[0]), "{}: other files than in Russian", lang.code);
            for (name, text) in files {
                if let Err((_, e)) = FluentResource::try_new(text.to_string()) {
                    panic!("{}/{name}.ftl: {e:?}", lang.code);
                }
                for id in ids(text) {
                    assert!(id.starts_with(&format!("{name}-")), "{}/{name}.ftl: «{id}» should start with «{name}-»", lang.code);
                }
            }
            let found: Vec<&str> = files.iter().flat_map(|(_, t)| ids(t)).collect();
            let once: BTreeSet<&str> = found.iter().copied().collect();
            assert_eq!(found.len(), once.len(), "{}: an id is there twice", lang.code);
            // `ready` trusts the count made at build time.
            let counted = PACKED.iter().find(|(c, ..)| *c == lang.code).map(|(_, n, _)| *n);
            assert_eq!(counted, Some(found.len()), "{}: build.rs counts the texts otherwise", lang.code);
        }
        assert!(ready("ru") && ready("en") && !ready("xx"));
    }

    /// The mark between thousands is one character in every language: `ui-thousands = ","` showed its quotes too
    /// («10","576»), Fluent wants `{","}`.
    #[test]
    fn thousands_mark_is_one_character() {
        for lang in LANGS {
            let b = bundle(lang.code);
            let pattern = b.get_message("ui-thousands").and_then(|m| m.value()).expect("ui-thousands");
            let mark = b.format_pattern(pattern, None, &mut Vec::new()).into_owned();
            assert_eq!(mark.chars().count(), 1, "{}: «{mark}»", lang.code);
        }
    }

    /// A size stays with its number at a line's end, in every language: «5 КБ» with a hard space (U+00A0) between them,
    /// not «5» and «КБ» under it. The window's letters draw that space as the plain one.
    #[test]
    fn sizes_stay_with_their_numbers() {
        for (lang, files) in LANGS.iter().zip(&texts()) {
            for (name, l) in files.iter().flat_map(|(n, t)| t.lines().filter(|l| !l.starts_with('#')).map(move |l| (n, l))) {
                for unit in ["ГБ", "МБ", "КБ", "GB", "MB", "KB", "Go", "Mo", "Ko"] {
                    for (at, found) in l.match_indices(&format!(" {unit}")) {
                        let number = l[..at].ends_with(|c: char| c == '}' || c.is_ascii_digit());
                        let longer = l[at + found.len()..].starts_with(|c: char| c.is_ascii_lowercase()); // "3 Mods"
                        assert!(!number || longer, "{}/{name}.ftl: put a hard space (U+00A0) before {unit}: {l}", lang.code);
                    }
                }
            }
            let ctx = eframe::egui::Context::default();
            fonts(&ctx, lang.code);
            ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
            let [plain, hard] = [' ', '\u{a0}'].map(|c| ctx.fonts_mut(|f| f.glyph_width(&Default::default(), c)));
            assert!(plain > 0.0 && plain == hard, "{}: {plain} and {hard}", lang.code);
        }
    }

    /// Every language has every Russian text (one missing would show in English), with the same values and attributes.
    #[test]
    fn translations_follow_russian() {
        let ru = russian();
        for (lang, files) in LANGS.iter().zip(&texts()).skip(1) {
            let own: BTreeMap<String, String> = files.iter().flat_map(|(_, t)| messages(t)).collect();
            let missing: Vec<&String> = ru.keys().filter(|id| !own.contains_key(*id)).collect();
            assert!(missing.is_empty(), "{}: not translated {missing:?}", lang.code);
            for (id, text) in own {
                let source = ru.get(&id).unwrap_or_else(|| panic!("{}: «{id}» is not in Russian any more", lang.code));
                // A value only used to pick a form (plural, case) may go where the language has no such forms;
                // a value the Russian text shows must be shown, and no value can come from nowhere.
                assert!(vars(&text).is_subset(&vars(source)), "{}: «{id}» uses a value Russian does not have", lang.code);
                assert!(shown(source).is_subset(&vars(&text)), "{}: «{id}» lost a value Russian shows", lang.code);
                assert_eq!(attrs(&text), attrs(source), "{}: «{id}» has other attributes than in Russian", lang.code);
                assert_eq!(marks(&text), marks(source), "{}: «{id}» explains other words than in Russian", lang.code);
            }
        }
    }

    /// Code files whose texts kept the name of the file they were in before the code was laid out in folders:
    /// (file under `src/`, its `.ftl`).
    const KEPT: &[(&str, &str)] = &[
        ("mcp/connect.rs", "mcp"),
        ("mcp/connect_view.rs", "mcp"),
        ("mcp/plan.rs", "mcp"),
        ("mcp/plan_view.rs", "mcp"),
        ("access/view.rs", "access"),
        ("screens/tour_help.rs", "tour"),
        ("apply.rs", "net"),
        ("game/checks.rs", "scan"),
        ("game/rollback.rs", "versions"),
        ("game/keys_view.rs", "keys"),
        ("game/model.rs", "scan"),
        ("game/space/clean.rs", "space"),
        ("launcher/official.rs", "net"),
        ("launcher/quiz_view.rs", "quiz"),
        ("launcher/starter_view.rs", "starter"),
        ("net/loaders.rs", "net"),
        ("net/modrinth.rs", "net"),
        ("net/update_view.rs", "update"),
        ("own_crash/view.rs", "own_crash"),
        ("place/view.rs", "place"),
        ("own_server/pair.rs", "own_server"),
        ("own_server/plugins.rs", "own_server"),
        ("own_server/view.rs", "own_server"),
        ("screens/crashes.rs", "pages"),
        ("screens/notes.rs", "pages"),
        ("screens/dialogs.rs", "windows"),
        ("screens/home.rs", "pages"),
        ("screens/lists.rs", "pages"),
        ("screens/mod_page.rs", "page"),
        ("screens/settings/all.rs", "settings"),
        ("screens/settings/check.rs", "settings"),
        ("screens/settings/navigation.rs", "settings"),
        ("screens/settings/conflict.rs", "settings"),
        ("screens/settings/regression.rs", "settings"),
        ("screens/settings/file.rs", "settings"),
        ("screens/settings/shader.rs", "settings"),
        ("share/pack.rs", "share"),
        ("share/view.rs", "sharing"),
        ("share/world_pack.rs", "world_share"),
        ("ui/wait.rs", "ui"),
        ("world/advancements/days_view.rs", "advancements"),
        ("world/advancements/one_view.rs", "advancements"),
        ("world/advancements/parts.rs", "advancements"),
        ("world/advancements/people_view.rs", "advancements"),
        ("world/advancements/view.rs", "advancements"),
        ("world/card.rs", "world_side"),
        ("world/find.rs", "world_find"),
        ("world/kinds.rs", "world_find"),
        ("world/layers.rs", "world_layers"),
        ("world/map.rs", "world_map"),
        ("world/mob/ride.rs", "world_things"),
        ("world/mods.rs", "worlds"),
        ("world/owners_view.rs", "world_find"),
        ("world/portal_view.rs", "world_portal"),
        ("world/put_view.rs", "world_portal"),
        ("world/route_view.rs", "world_portal"),
        ("world/recap/jobs.rs", "recap"),
        ("world/recap/numbers.rs", "recap"),
        ("world/recap/own.rs", "recap"),
        ("world/recap/tests.rs", "recap"),
        ("world/recap/window.rs", "recap"),
        ("world/ride_view.rs", "world_things"),
        ("world/side.rs", "world_side"),
        ("world/view3d/chest.rs", "world_map"),
        ("world/view3d/chest_view.rs", "world_map"),
        ("world/view3d/gate.rs", "world_map"),
        ("world/view3d/hud.rs", "world_map"),
        ("world/view3d/mod.rs", "world_map"),
        ("world/view3d/panel.rs", "world_map"),
        ("world/view3d/plan_view.rs", "world_portal"),
        ("world/view3d/plates.rs", "world_map"),
        ("world/view3d/signs.rs", "world_map"),
        ("world/trim/hand.rs", "world_trim"),
        ("world/trim/mod.rs", "world_trim"),
        ("world/trim/ways.rs", "world_trim"),
        ("world/naming.rs", "world_map"),
        ("world/things.rs", "world_things"),
        ("world/things_view.rs", "world_things"),
        ("world/trader_view.rs", "world_trader_view"),
    ];

    /// Every code file under `src/` (folders too) but this one: (its path from `src/` with "/", the name of its
    /// `.ftl`). A file's texts are named after it, a folder's `mod.rs` after the folder, else as in `KEPT`.
    fn code_files() -> Vec<(String, String, PathBuf)> {
        fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, String, PathBuf)>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let here = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
                if e.path().is_dir() {
                    walk(&e.path(), &here, out);
                } else if let Some(stem) = name.strip_suffix(".rs")
                    && here != "i18n.rs"
                {
                    let texts = match KEPT.iter().find(|(f, _)| *f == here) {
                        Some((_, t)) => t.to_string(),
                        None if stem == "mod" => rel.rsplit('/').next().unwrap_or(rel).to_string(),
                        None => stem.to_string(),
                    };
                    out.push((here, texts, e.path()));
                }
            }
        }
        let mut out = Vec::new();
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), "", &mut out);
        out
    }

    /// Every `t!("…")`, `ts!("…")` and `sys!("…")` in the code has its text in Russian, and every Russian text and attribute is
    /// used. A text only one file shows is named after that file (`dropped-…` in game/dropped.rs), so it is in its .ftl.
    #[test]
    fn code_and_texts_agree() {
        let ru = russian();
        let files = code_files();
        for (f, _) in KEPT {
            assert!(files.iter().any(|(rel, ..)| rel == f), "{f}, named in KEPT, is not there any more");
        }
        // "id" and "id.attribute": the files that show it, by the names of their .ftl.
        let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (_, file, path) in files {
            let code = std::fs::read_to_string(&path).unwrap();
            for (at, _) in code.match_indices("!(\"") {
                // Only `t!`, `ts!` and `sys!`, not `format!` and the like.
                let name = code[..at].rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("");
                if name != "t" && name != "ts" && name != "sys" {
                    continue;
                }
                let id = code[at + 3..].split('"').next().unwrap_or("");
                let (msg, attr) = id.split_once('.').map_or((id, None), |(m, a)| (m, Some(a)));
                let text = ru.get(msg).unwrap_or_else(|| panic!("{}: «{msg}» has no Russian text", path.display()));
                if let Some(a) = attr {
                    assert!(attrs(text).contains(a), "{}: «{msg}» has no «.{a}»", path.display());
                }
                for name in [msg, id] {
                    used.entry(name.to_string()).or_default().insert(file.clone());
                }
            }
        }
        // A message may also be used by another message: { other-id }, or explain its marked words: [words](other-id).
        let all: String = ru.values().cloned().collect::<Vec<_>>().join("\n");
        let explains: BTreeSet<String> = ru.values().flat_map(|t| marks(t)).collect();
        for id in &explains {
            assert!(ru.contains_key(id), "«{id}» explains marked words, but there is no such text");
        }
        let named = |id: &str| used.contains_key(id) || all.contains(&format!("{{ {id} }}")) || explains.contains(id);
        for (id, text) in &ru {
            assert!(named(id), "«{id}» is not used anywhere");
            for a in attrs(text) {
                assert!(named(&format!("{id}.{a}")), "«{id}.{a}» is not used anywhere");
            }
        }
        for (id, files) in used.iter().filter(|(id, files)| !id.contains('.') && files.len() == 1) {
            let file = files.first().unwrap();
            assert!(id.starts_with(&format!("{file}-")), "«{id}» is shown only by the code of {file}.ftl: its id should start with «{file}-»");
        }
    }

    /// The texts that choose their words by the system read whole in every language, for Windows, macOS and Linux:
    /// each system gets its own words, and Windows' own words (`sys!`) and the keys come in as values. Read from each
    /// language's own bundle, so the window's language is not switched under other tests.
    #[test]
    fn texts_by_system() {
        let ids = ["sharing-give-firewall", "sharing-give-trouble-text", "crash-gpu", "world_share-open", "ui-key-command"];
        for lang in LANGS {
            let b = bundle(lang.code);
            // Windows' own words, as `sys!` reads them from just their file.
            for id in ["sharing-allow-access", "sharing-cancel", "crash-browse", "crash-high-performance"] {
                let whole = b.get_message(id).and_then(|m| m.value()).map(|p| b.format_pattern(p, None, &mut Vec::new()).into_owned());
                assert!(whole.as_ref().is_some_and(|w| !w.is_empty()) && in_file(lang.code, id) == whole, "{}: «{id}»", lang.code);
            }
            for os in ["windows", "macos", "linux"] {
                let mut args = FluentArgs::new();
                for (k, v) in [("os", os), ("allow", "<allow>"), ("cancel", "<cancel>"), ("browse", "<browse>"), ("high", "<high>"), ("java", "found"), ("used", "U"), ("better", "B")] {
                    args.set(k, v);
                }
                for id in ids {
                    let pattern = b.get_message(id).and_then(|m| m.value()).unwrap_or_else(|| panic!("{}: no «{id}»", lang.code));
                    let mut errors = Vec::new();
                    let text = b.format_pattern(pattern, Some(&args), &mut errors).into_owned();
                    let at = format!("{}, {os}, «{id}»: {text}", lang.code);
                    assert!(errors.is_empty() && !text.contains(['{', '}']), "{at} {errors:?}");
                    let windows = text.contains("Windows") || text.contains('<');
                    match (id, os) {
                        ("ui-key-command", "macos") => assert_eq!(text, "Cmd", "{at}"),
                        ("ui-key-command", _) => assert_ne!(text, "Cmd", "{at}"),
                        ("world_share-open", _) => {}
                        (_, "windows") => assert!(windows && text.contains('<'), "{at}"),
                        (_, "macos") => assert!(!windows && text.contains("macOS"), "{at}"),
                        _ => assert!(!windows && !text.contains("macOS"), "{at}"),
                    }
                }
            }
        }
    }

    #[test]
    fn plural_forms_and_no_marks() {
        set("ru");
        let worlds = |n: usize| t!("worlds-place", count = n, names = "«Дом»", rest = n.saturating_sub(1));
        assert_eq!(worlds(1), "мире «Дом»");
        assert_eq!(worlds(2), "мирах «Дом» и ещё\u{a0}1");
        assert!(!worlds(1).contains('\u{2068}'));
        assert_eq!(text("common-no-such-id", None), "common-no-such-id");
        // The words after a number agree with it, the verb too: 1, 21 and 101 are "one", but only 1 is "it".
        let downloads = |n: u64| t!("page-downloads", count = crate::ui::count_ru(n), n = crate::ui::plural_of(n));
        assert_eq!([1, 22, 5, 101, 1500].map(downloads), ["1 скачивание", "22 скачивания", "5 скачиваний", "101 скачивание", "1\u{a0}тыс. скачиваний"]);
        assert!(t!("world_trim-radius", n = 2, blocks = 32).ends_with("2 чанка (32 блока)"));
        assert!(t!("pages-state-errors-text", n = 1, how = "all").starts_with("Нашлась 1 проблема. Справа от неё"));
        assert!(t!("pages-state-errors-text", n = 21, how = "all").starts_with("Нашлась 21 проблема. У каждой"));
        assert_eq!(t!("world_trim-done", n = 21, size = "1 МБ"), "Убран 21 чанк, земля мира стала меньше на 1 МБ");
        assert!(t!("upgrade-wait-text", out = 3, all = 5, likely = 0, wait = 1).ends_with("1 мод пока не запустится: можно подождать — или перейти без него, я его выключу."));
    }

    /// The system's fonts give the window Japanese, Chinese and Korean letters (needs them installed: Windows has).
    #[cfg(windows)]
    #[test]
    fn letters_from_system_fonts() {
        use eframe::egui::{Context, FontId, RawInput};
        let ctx = Context::default();
        fonts(&ctx, "ja");
        // The frame's new textures are not drawn here: say so, or egui's debug check complains.
        ctx.run_ui(RawInput::default(), |_| {}).textures_delta.clear();
        for c in ['日', '中', '한', 'Ж'] {
            assert!(ctx.fonts_mut(|f| f.has_glyph(&FontId::default(), c)), "no letter {c}");
        }
    }

    /// A font's black-and-white pictures are left out in every face of its file; other files stay as they are, broken
    /// ones too.
    #[test]
    fn fonts_without_old_pictures() {
        let face = |tags: &[&[u8; 4]]| {
            let mut f = vec![0, 1, 0, 0, 0, tags.len() as u8, 0, 0, 0, 0, 0, 0];
            tags.iter().for_each(|t| f.extend([t.as_slice(), &[0; 12]].concat()));
            f
        };
        assert_eq!(without_pictures(&face(&[b"COLR", b"EBLC", b"glyf"])), None);
        assert_eq!(without_pictures(&face(&[b"DSIG", b"EBDT", b"EBLC"])), Some(face(&[b"DSIG", b"EBDS", b"EBLC"])));
        let set = |a: Vec<u8>, b: Vec<u8>| [b"ttcf\0\x01\0\0\0\0\0\x02\0\0\0\x14\0\0\0".as_slice(), &[0x14 + a.len() as u8], &a, &b].concat();
        let (plain, old, new) = (face(&[b"glyf"]), face(&[b"EBDT"]), face(&[b"EBDS"]));
        assert_eq!(without_pictures(&set(plain.clone(), old.clone())), Some(set(plain, new)));
        for cut in 0..40 {
            without_pictures(&set(old.clone(), old.clone())[..cut]);
        }
    }

    /// Chinese and Japanese letters take the colour of the text in every font of the system there may be for them, the
    /// last of them too.
    #[cfg(windows)]
    #[test]
    fn letters_take_the_colour_of_the_text() {
        use eframe::egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, RawInput};
        for (lang, path, face) in font_files() {
            let Some(font) = load(&path) else { continue };
            let ctx = Context::default();
            let mut defs = FontDefinitions::default();
            defs.font_data.insert("x".into(), Arc::new(FontData::from_blob(font, face)));
            defs.families.entry(FontFamily::Proportional).or_default().push("x".into());
            ctx.set_fonts(defs);
            ctx.run_ui(RawInput::default(), |_| {}).textures_delta.clear();
            let letter = if lang == "ko" { "한" } else { "中" };
            let line = ctx.fonts_mut(|f| f.layout_no_wrap(letter.into(), FontId::proportional(16.0), Color32::BLACK));
            let glyph = line.rows[0].glyphs[0];
            assert!(!glyph.uv_rect.is_nothing() && !glyph.is_color, "{}", path.display());
        }
    }

    // The window language is global. Run separately from the tests that expect Russian.
    #[test]
    #[ignore]
    fn links_in_every_language() {
        use crate::game::jar::Link as Jar;
        use crate::net::modrinth::Link as Web;
        let local = [(Jar::Site, "jar-link-site"), (Jar::Sources, "jar-link-sources"), (Jar::Issues, "jar-link-issues")];
        let web = [(Web::Sources, "jar-link-sources"), (Web::Report, "net-link-report"), (Web::Wiki, "net-link-wiki"), (Web::Donate, "net-link-donate")];
        for lang in LANGS {
            set(lang.code);
            for (link, id) in local {
                assert_eq!(link.label(), in_file(lang.code, id).unwrap());
            }
            for (link, id) in web {
                assert_eq!(link.label(), in_file(lang.code, id).unwrap());
            }
            assert_eq!(Web::Discord.label(), "Discord");
        }
        set("ru");
    }

    #[test]
    fn key_conflicts_keep_the_actual_count() {
        assert!(t!("keys-home", n = 21).contains("21"));
        assert!(t!("keys-home", n = 31).contains("31"));
    }

    #[test]
    fn languages_from_the_game() {
        assert_eq!(from_game("ru_ru"), Some("ru"));
        assert_eq!(from_game("pt_pt"), Some("pt-BR"));
        assert_eq!(from_game("es_mx"), Some("es"));
        assert_eq!(from_game("zh_cn"), Some("zh-CN"));
        assert_eq!(from_game("zh_tw"), None);
        assert_eq!(from_game("lol_us"), None);
        assert_eq!(from_locale("ru_RU.UTF-8"), Some("ru"));
        assert_eq!(from_locale("pt_BR"), Some("pt-BR"));
        assert_eq!(from_locale("C"), None);
        for (mac, ours) in [("ru-RU", Some("ru")), ("en-RU", Some("en")), ("ja", Some("ja")), ("pt-BR", Some("pt-BR")), ("zh-Hans-CN", Some("zh-CN")), ("zh-Hans_CN", Some("zh-CN")), ("zh-Hans", Some("zh-CN")), ("zh-Hant-TW", None)] {
            assert_eq!(from_locale(mac), ours, "{mac}");
        }
        assert_eq!(crate::os::mac_language("(\n    \"zh-Hans-CN\",\n    \"en-US\"\n)").as_deref(), Some("zh-Hans-CN"));
        assert_eq!(crate::os::mac_language("(\n    ru\n)").as_deref(), Some("ru"));
        assert_eq!(crate::os::mac_language("(\n)"), None);
    }

    /// What macOS says when it asks about the network, Documents and Downloads is there in every language of the
    /// window, and the app for macOS names the same languages (`macos/`).
    #[test]
    fn macos_asks_in_every_language() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("macos");
        let plist = std::fs::read_to_string(dir.join("Info.plist")).unwrap();
        assert!(plist.contains(&format!("<string>{}</string>", crate::os::BUNDLE)));
        let list = plist.split_once("<key>CFBundleLocalizations</key>").unwrap().1.split_once("</array>").unwrap().0;
        assert_eq!(list.matches("<string>").count(), LANGS.len());
        for lang in &LANGS {
            let name = if lang.code == "zh-CN" { "zh-Hans" } else { lang.code };
            assert!(list.contains(&format!("<string>{name}</string>")), "{name}");
            let text = std::fs::read_to_string(dir.join(format!("{name}.lproj/InfoPlist.strings"))).unwrap();
            for key in ["NSLocalNetworkUsageDescription", "NSDocumentsFolderUsageDescription", "NSDownloadsFolderUsageDescription"] {
                let said = text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(" = \"")?.strip_suffix("\";")).unwrap_or_else(|| panic!("{name}: {key}"));
                assert!(said.chars().count() > 20 && !said.contains(['"', '\\']), "{name}: {said}");
                // The app's own texts, for a language Modivi has not: the English ones.
                assert_eq!(plist.contains(&format!("<key>{key}</key><string>{said}</string>")), name == "en", "{name}: {key}");
            }
        }
    }
}
