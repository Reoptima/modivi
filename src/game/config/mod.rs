//! The settings files of mods (`config/`): read them, tell a broken one, and change one value without touching
//! the rest of the file. Mods write JSON, JSON5, TOML, Java properties, YAML, FTB's SNBT, HOCON, old Forge `.cfg` and
//! plain `key = value` lines; each value is found together with where it sits in the text, so a change replaces only
//! those few characters and every comment stays as it was.
//! No library parses these keeping the comments, so this does it itself: the formats are small.
//!
//! Each format is one file here: how it is read, how a text is written in it, and the pieces of its text for the
//! colours (the window picks the colours). A new format is a file and its line in `parse`, `edit` and `parts`.
//! What the formats share is in `text.rs`; the files of a game and their good copies in `files.rs`.

mod files;
mod hints;
mod hocon;
mod json;
mod lines;
mod text;
mod toml;
mod yaml;

pub use files::{check, good_text, owner};
pub use hints::{Hints, Words, hints, readable, strip_codes};
pub(crate) use json::Json;
pub use yaml::top_list;

use std::ops::Range;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Hash)]
pub enum Format {
    Json, // JSON, JSON5 and JSONC alike: comments, trailing commas, bare keys, single quotes
    Toml,
    Properties,
    Yaml,  // the plain kind: "key: value" lines nested by indentation (`yaml::entries` says what is left out)
    Snbt,  // FTB's mods: JSON-like, `#` notes, a number's kind in a last letter (`0.5d`), no commas needed between lines
    Hocon, // `.conf` (Configurate, Typesafe Config): `key = value` or `key: value`, parts in `{ }`; the plain kind
    Forge, // old Forge `.cfg` (Minecraft 1.12 and before): `B:name=true` lines in `category { }`
    Lines, // `key = value` or `key: value` lines, maybe under `[parts]`: `.cfg`, `.txt` and `.ini` of mods' own readers
}

impl Format {
    /// Whether a file of this kind that does not read is broken. The kinds told by their text are read only as far as
    /// Modivi is sure of them: one that does not read is shown as text, never called broken.
    pub fn sure(self) -> bool {
        matches!(self, Format::Json | Format::Toml | Format::Properties | Format::Yaml)
    }
}

fn ext(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default()
}

/// The kind of a settings file when its name alone says it. `.cfg`, `.txt`, `.conf`, `.ini` and `.snbt` are told by
/// their text (`read`).
pub fn format_of(path: &Path) -> Option<Format> {
    match ext(path).as_str() {
        "json" | "json5" | "jsonc" => Some(Format::Json),
        "toml" => Some(Format::Toml),
        "properties" => Some(Format::Properties),
        "yaml" | "yml" => Some(Format::Yaml),
        _ => None,
    }
}

/// Names that may hold settings, to be told by the text.
fn told_by_text(path: &Path) -> bool {
    matches!(ext(path).as_str(), "cfg" | "txt" | "conf" | "hocon" | "ini" | "snbt")
}

/// A settings file's kind, and what it reads as: a file is read only once. The kind is by its name when that says
/// it, else by its text. None: nothing Modivi can tell as settings — an empty file, a list of numbers, a mod's own
/// data line (`module;id=…;x=0`), a key written twice, something binary, FTB's quests (`.snbt` without a
/// `# Default:` over its values).
pub fn read(path: &Path, text: &str) -> Option<(Format, Result<Vec<Entry>, Broken>)> {
    let (format, read) = match format_of(path) {
        Some(f) => (f, None),
        None => told(path, text)?,
    };
    Some((format, read.map_or_else(|| parse(format, text), Ok)))
}

/// The kind of a file whose name does not say it, by its text; and its settings, when telling the kind took reading
/// them.
fn told(path: &Path, text: &str) -> Option<(Format, Option<Vec<Entry>>)> {
    if !told_by_text(path) || text.trim().is_empty() || text.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')) {
        return None;
    }
    let ok = |f: Format| parse(f, text).ok().map(|e| (f, Some(e)));
    match ext(path).as_str() {
        // FTB Library writes a default over each setting; its quests and other data have none.
        "snbt" => text.lines().any(|l| l.trim_start().starts_with('#') && l.contains("Default:")).then_some((Format::Snbt, None)),
        "conf" | "hocon" => ok(Format::Hocon),
        "cfg" => ok(Format::Forge).or_else(|| ok(Format::Lines)),
        _ => ok(Format::Lines),
    }
}

/// One value of a setting.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Bool(bool),
    Num(String), // as written: "16", "0.65", "1e3"
    Text(String),
}

/// A setting found in a file: where it is (the keys down to it), its value, the text it takes in the file, and
/// the comment written over it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: Vec<String>,
    pub val: Val,
    pub span: (usize, usize),
    pub note: String,
}

/// Why a file cannot be read, and on which line.
#[derive(Clone, Debug, PartialEq)]
pub struct Broken {
    pub line: usize,
    pub what: Why,
}

/// What is wrong in a broken file; the window says it in its own words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Empty,   // nothing in it
    Cut,     // it ends before a { or [ is closed
    Quote,   // a text in quotes is not closed
    Comment, // a /* comment */ is not closed
    Colon,   // no : after a name
    Comma,   // no , between two settings
    Extra,   // something after the end
    Odd,     // anything else
}

/// Every plain setting of a file (switches, numbers, words); lists and the like are left out.
pub fn parse(format: Format, text: &str) -> Result<Vec<Entry>, Broken> {
    match format {
        Format::Json => Json::new(text).document(),
        Format::Toml => toml::entries(text),
        Format::Properties => Ok(lines::properties(text)),
        Format::Yaml => yaml::entries(text),
        Format::Snbt => Json::snbt(text).document(),
        Format::Hocon => hocon::entries(text),
        Format::Forge => lines::forge(text),
        Format::Lines => lines::lines(text),
    }
}

/// The file with one setting changed to `to`. None when `to` cannot be written there (a number that is not one).
pub fn edit(format: Format, text: &str, entry: &Entry, to: &Val) -> Option<String> {
    let old = &text[entry.span.0..entry.span.1];
    let new = match to {
        Val::Bool(b) => b.to_string(),
        Val::Num(n) => {
            let n = n.trim();
            n.parse::<f64>().ok().filter(|v| v.is_finite())?;
            n.to_string()
        }
        Val::Text(s) => match format {
            Format::Json | Format::Toml => serde_json::to_string(s).ok()?, // a JSON string is a valid TOML basic string too
            Format::Properties => lines::properties_text(s),
            Format::Yaml => yaml::written(old, s)?,
            Format::Snbt => json::snbt_text(old, s)?,
            Format::Hocon => hocon::written(old, s)?,
            Format::Forge => lines::forge_text(s)?,
            Format::Lines => lines::lines_text(s)?,
        },
    };
    let out = format!("{}{new}{}", &text[..entry.span.0], &text[entry.span.1..]);
    // Never write what would not read back, nor, where a file tells kinds apart, a value that reads back as another
    // kind (a fraction where old Forge wants a whole number).
    let back = parse(format, &out).ok()?;
    if matches!(format, Format::Properties | Format::Lines) && !back.iter().any(|e| e.path == entry.path) {
        return None; // a plain text value cannot silently become a list or a continuation line
    }
    let kind = std::mem::discriminant(to);
    if !matches!(format, Format::Properties | Format::Lines) && !back.iter().any(|e| e.path == entry.path && std::mem::discriminant(&e.val) == kind) {
        return None;
    }
    Some(out)
}

/// The value at the keys down to it (`["lod", "distance"]`) among a file's settings.
pub fn value<'a>(settings: &'a [Entry], path: &[&str]) -> Option<&'a Val> {
    settings.iter().find(|e| e.path == path).map(|e| &e.val)
}

/// The file with each value written at the keys down to it, as the settings view writes it, the rest as it is. None
/// when one is not there or cannot be written so.
pub fn set(format: Format, text: &str, values: &[(&[&str], Val)]) -> Option<String> {
    let mut out = text.to_string();
    for (path, val) in values {
        let es = parse(format, &out).ok()?;
        out = edit(format, &out, es.iter().find(|e| e.path == *path)?, val)?;
    }
    Some(out)
}

// ---------- a settings file as text, in pieces for its colours ----------

/// What a piece of a settings file is, for its colour.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Plain,
    Key,  // a setting's name
    Text, // a value in quotes
    Num,
    Word, // true, false, null
    Note, // a comment
    Mark, // { } [ ] , : =
    Head, // a TOML part: [client]
}

/// The pieces of a settings file, one after another, covering all of it. Forgiving: a half-typed file is
/// coloured as far as it goes.
pub fn parts(text: &str, format: Format) -> Vec<(Range<usize>, Part)> {
    let found = match format {
        Format::Json => text::code(text, &json::JSON),
        Format::Snbt => text::code(text, &json::SNBT),
        Format::Toml => text::code(text, &toml::TOML),
        Format::Hocon => text::code(text, &hocon::HOCON),
        Format::Yaml => yaml::parts(text),
        Format::Forge => lines::forge_parts(text),
        Format::Properties => lines::parts(text, false),
        Format::Lines => lines::parts(text, true),
    };
    // Each format gives the pieces it colours, in order; the rest between them is plain.
    let mut out = Vec::with_capacity(found.len() * 2 + 1);
    let mut at = 0;
    for (r, p) in found.into_iter().filter(|(r, p)| !r.is_empty() && *p != Part::Plain) {
        if r.start > at {
            out.push((at..r.start, Part::Plain));
        }
        at = r.end;
        out.push((r, p));
    }
    if at < text.len() {
        out.push((at..text.len(), Part::Plain));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn keys(e: &[Entry]) -> Vec<String> {
        e.iter().map(|e| e.path.join(".")).collect()
    }

    /// Written back unchanged, every value gives the very same file.
    pub(super) fn same_back(format: Format, t: &str, e: &[Entry]) {
        for x in e {
            assert_eq!(edit(format, t, x, &x.val).as_deref(), Some(t), "{}", x.path.join("."));
        }
    }

    pub(super) fn at<'a>(e: &'a [Entry], key: &str) -> &'a Entry {
        e.iter().find(|e| e.path.join(".") == key).unwrap_or_else(|| panic!("{key}: {:?}", keys(e)))
    }

    /// The made-up files come out of git with the line ends of the computer: the tests read them with "\n".
    pub(super) fn lf(s: &str) -> String {
        s.replace("\r\n", "\n")
    }

    /// With Windows line ends, the same settings are read, and a change keeps every "\r\n".
    #[test]
    fn crlf_files() {
        for (name, kind, key, to) in [
            ("made-up-old-forge.cfg", Format::Forge, "general.lanternsPerChunk", Val::Num("8".into())),
            ("made-up-ftb.snbt", Format::Snbt, "gates.reach", Val::Num("2.0".into())),
            ("made-up-server.conf", Format::Hocon, "greeting", Val::Text("Hi".into())),
            ("made-up-map.cfg", Format::Lines, "show_map", Val::Bool(false)),
            ("made-up-tweaks.txt", Format::Lines, "tweaks_version", Val::Num("4".into())),
        ] {
            let t = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("data/test").join(name)).unwrap();
            let (unix, win) = (lf(&t), lf(&t).replace('\n', "\r\n"));
            let (a, b) = (parse(kind, &unix).unwrap(), parse(kind, &win).unwrap());
            assert_eq!(keys(&a), keys(&b), "{name}");
            assert_eq!(a.iter().map(|e| &e.val).collect::<Vec<_>>(), b.iter().map(|e| &e.val).collect::<Vec<_>>(), "{name}");
            same_back(kind, &win, &b);
            let changed = edit(kind, &win, at(&b, key), &to).unwrap();
            assert_eq!(changed.matches("\r\n").count(), win.matches("\r\n").count(), "{name}");
            assert_eq!(read(Path::new(name), &win).map(|r| r.0), Some(kind));
        }
    }

    /// Files whose name does not say their kind: which are settings, and of which kind. Made-up texts.
    #[test]
    fn kinds_told_by_their_text() {
        let f = |name: &str, text: &str| read(Path::new(name), text).map(|r| r.0);
        assert_eq!(f("config/a.cfg", include_str!("../../../data/test/made-up-old-forge.cfg")), Some(Format::Forge));
        assert_eq!(f("config/a.cfg", include_str!("../../../data/test/made-up-map.cfg")), Some(Format::Lines));
        assert_eq!(f("config/a.txt", include_str!("../../../data/test/made-up-tweaks.txt")), Some(Format::Lines));
        assert_eq!(f("config/a.conf", include_str!("../../../data/test/made-up-server.conf")), Some(Format::Hocon));
        assert_eq!(f("config/a.snbt", include_str!("../../../data/test/made-up-ftb.snbt")), Some(Format::Snbt));
        assert_eq!(f("config/a.ini", "; a note\n[video]\nwidth = 800\n[sound]\nwidth = 3\n"), Some(Format::Lines));
        assert_eq!(f("config/a.json", ""), Some(Format::Json), "a name that says it");
        assert_eq!(f("config/a.jsonc", "{\n  // Whether blocks break.\n  \"destroyBlocks\": true,\n}"), Some(Format::Json));
        // No settings: a mod's own data line, a list of numbers, a key written twice, a text, nothing, something
        // binary, FTB's quests, an old copy.
        for (name, text) in [
            ("hud.txt", "module;id=somemod:map;x=0;y=0;\n"),
            ("slots.txt", "0\n4\n"),
            ("order.cfg.txt", "show:coords:true\nshow:biome:false\n"),
            ("readme.txt", "Thanks for playing!\nSee the wiki.\n"),
            ("empty.txt", ""),
            ("blank.cfg", "\n\n"),
            ("blob.cfg", "a = 1\n\0\0"),
            ("chapter.snbt", "{\n\tid: \"1A2B\"\n\ttitle: \"Start\"\n}\n"),
            ("odd.conf", "this is not settings\n"),
            ("options.toml.bak", "a = 1\n"),
        ] {
            assert_eq!(f(&format!("config/{name}"), text), None, "{name}");
        }
        assert!(Format::Json.sure() && !Format::Lines.sure() && !Format::Snbt.sure());
    }

    /// The colours of a file as text: every byte in one piece, and names, values and notes told apart.
    #[test]
    fn colours_of_each_format() {
        fn kinds(text: &str, format: Format) -> Vec<(&str, Part)> {
            let ps = parts(text, format);
            let mut at = 0;
            for (r, _) in &ps {
                assert_eq!(r.start, at, "{text:?}");
                at = r.end;
            }
            assert_eq!(at, text.len(), "{text:?}");
            ps.into_iter().filter(|(_, p)| *p != Part::Plain).map(|(r, p)| (&text[r], p)).collect()
        }
        let json = "{\n  // туман\n  \"fog\": true, size: -0.5,\n  \"name\": \"a \\\" b\"\n}";
        assert_eq!(
            kinds(json, Format::Json),
            [
                ("{", Part::Mark),
                ("// туман", Part::Note),
                ("\"fog\"", Part::Key),
                (":", Part::Mark),
                ("true", Part::Word),
                (",", Part::Mark),
                ("size", Part::Key),
                (":", Part::Mark),
                ("-0.5", Part::Num),
                (",", Part::Mark),
                ("\"name\"", Part::Key),
                (":", Part::Mark),
                ("\"a \\\" b\"", Part::Text),
                ("}", Part::Mark),
            ]
        );
        let toml = "[client]\nfog.water = false # мой\nlist = [\n  [1, 2],\n]\ntext = '''\nx = 1\n'''\n";
        let ks = kinds(toml, Format::Toml);
        assert_eq!(ks[0], ("[client]", Part::Head));
        assert!(ks.contains(&("fog.water", Part::Key)) && ks.contains(&("# мой", Part::Note)));
        assert!(!ks.iter().any(|(t, p)| *p == Part::Head && t.contains('1')), "an array inside an array is not a part");
        assert!(ks.contains(&("'''\nx = 1\n'''", Part::Text)));
        let props = "# note\nrender.distance=12\nname: Стив\n\n";
        assert_eq!(
            kinds(props, Format::Properties),
            [("# note", Part::Note), ("render.distance", Part::Key), ("=", Part::Mark), ("12", Part::Num), ("name", Part::Key), (": ", Part::Mark), ("Стив", Part::Text)]
        );
        let yaml = "# мир\nlod:\n  enabled: true # да\n  \"minecraft:overworld\": 512\n  mode: \"auto\"\n  list:\n    - stone\n    - a: 1\n";
        assert_eq!(
            kinds(yaml, Format::Yaml),
            [
                ("# мир", Part::Note),
                ("lod", Part::Key),
                (":", Part::Mark),
                ("enabled", Part::Key),
                (":", Part::Mark),
                ("true", Part::Word),
                ("# да", Part::Note),
                ("\"minecraft:overworld\"", Part::Key),
                (":", Part::Mark),
                ("512", Part::Num),
                ("mode", Part::Key),
                (":", Part::Mark),
                ("\"auto\"", Part::Text),
                ("list", Part::Key),
                (":", Part::Mark),
                ("-", Part::Mark),
                ("stone", Part::Text),
                ("-", Part::Mark),
                ("a", Part::Key),
                (":", Part::Mark),
                ("1", Part::Num),
            ]
        );
        let snbt = "# Default: 0.5d\n{\n\treach: 1.25d\n\tname: \"x\"\n}\n";
        let ks = kinds(snbt, Format::Snbt);
        assert!(ks.contains(&("# Default: 0.5d", Part::Note)) && ks.contains(&("reach", Part::Key)) && ks.contains(&("1.25d", Part::Num)) && ks.contains(&("\"x\"", Part::Text)));
        let hocon = "a {\n  b = 1 # one\n  c: 'x'\n  d = \"\"\"long\n\"\"\"\n}\n// two\n";
        let ks = kinds(hocon, Format::Hocon);
        assert!(ks.contains(&("a", Part::Key)) && ks.contains(&("b", Part::Key)) && ks.contains(&("c", Part::Key)) && ks.contains(&("# one", Part::Note)) && ks.contains(&("// two", Part::Note)));
        assert!(ks.contains(&("\"\"\"long\n\"\"\"", Part::Text)) && !ks.iter().any(|(t, p)| *p == Part::Text && t.starts_with('\'')), "no 'quotes' in HOCON");
        let forge = "# note\ngeneral {\n    B:on=true\n    I:\"a b\"=4\n    S:list <\n        one\n     >\n}\n";
        assert_eq!(
            kinds(forge, Format::Forge),
            [
                ("# note", Part::Note),
                ("general", Part::Head),
                ("{", Part::Mark),
                ("B:", Part::Mark),
                ("on", Part::Key),
                ("=", Part::Mark),
                ("true", Part::Word),
                ("I:", Part::Mark),
                ("\"a b\"", Part::Key),
                ("=", Part::Mark),
                ("4", Part::Num),
                ("S:", Part::Mark),
                ("list ", Part::Key),
                ("<", Part::Mark),
                ("one", Part::Text),
                (">", Part::Mark),
                ("}", Part::Mark),
            ]
        );
        let lines = "; note\n[video]\nwidth = 800\n";
        assert_eq!(kinds(lines, Format::Lines), [("; note", Part::Note), ("[video]", Part::Head), ("width", Part::Key), (" = ", Part::Mark), ("800", Part::Num)]);
        // Cut short anywhere, it still covers the text.
        for end in (0..yaml.len()).filter(|&e| yaml.is_char_boundary(e)) {
            kinds(&yaml[..end], Format::Yaml);
        }
        for (text, format) in [(snbt, Format::Snbt), (hocon, Format::Hocon), (forge, Format::Forge), (lines, Format::Lines)] {
            for end in (0..text.len()).filter(|&e| text.is_char_boundary(e)) {
                kinds(&text[..end], format);
            }
        }
        for end in (0..json.len()).filter(|&e| json.is_char_boundary(e)) {
            kinds(&json[..end], Format::Json);
        }
        for end in (0..toml.len()).filter(|&e| toml.is_char_boundary(e)) {
            kinds(&toml[..end], Format::Toml);
        }
    }
}
