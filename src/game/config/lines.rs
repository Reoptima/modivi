//! Formats read line by line: old Forge's `.cfg`, plain `key = value` lines (`.cfg`, `.txt`, `.ini`) and Java
//! properties.

use super::text::{decimal, line_of, lines_at, note_of, switch};
use super::{Broken, Entry, Part, Val, Why};
use std::ops::Range;

// ---------- old Forge `.cfg` (1.12 and before) ----------

/// Old Forge's settings (`net.minecraftforge.common.config.Configuration`): `category {` … `}`, and in them
/// `B:name=true`, `I:`, `D:`, `S:` (a letter for the kind), names in quotes when they have spaces, lists as
/// `S:name <` … `>`. A value is all the rest of its line. Not this kind (an error): a line of something else, or no
/// kind letters at all (then it is plain `key = value` lines).
pub(super) fn forge(text: &str) -> Result<Vec<Entry>, Broken> {
    let (mut out, mut cats, mut note) = (Vec::new(), Vec::<String>::new(), Vec::<String>::new());
    let (mut list, mut typed) = (false, false);
    for (n, start, body) in lines_at(text) {
        let fail = |what| Err(Broken { line: n + 1, what });
        let line = body.trim();
        if list {
            list = line != ">";
            continue;
        }
        if line.is_empty() {
            note.clear();
            continue;
        }
        if let Some(c) = note_of(line, &["#"]) {
            note.push(c.to_string());
            continue;
        }
        if line.starts_with("~CONFIG_VERSION") {
            continue;
        }
        if line == "}" {
            if cats.pop().is_none() {
                return fail(Why::Extra);
            }
            note.clear();
            continue;
        }
        let lead = body.len() - body.trim_start().len();
        let (kind, rest) = match line.as_bytes() {
            [k, b':', ..] if k.is_ascii_uppercase() => (Some(*k), &line[2..]),
            _ => (None, line),
        };
        // The name: in quotes, or up to the first `=`, `<` or `{`.
        let (name, after) = if let Some(q) = rest.strip_prefix('"') {
            let close = q.find('"').ok_or(Broken { line: n + 1, what: Why::Quote })?;
            (q[..close].to_string(), &q[close + 1..])
        } else {
            let end = rest.find(['=', '<', '{']).unwrap_or(rest.len());
            (rest[..end].trim().to_string(), &rest[end..])
        };
        let after_t = after.trim_start();
        if name.is_empty() {
            return fail(Why::Odd);
        }
        if after_t.starts_with('{') && kind.is_none() && after_t[1..].trim().is_empty() {
            cats.push(name);
            note.clear();
            continue;
        }
        if after_t.starts_with('<') && kind.is_some() && after_t[1..].trim().is_empty() {
            (list, typed) = (true, true);
            note.clear();
            continue;
        }
        let Some(value) = after.strip_prefix('=') else { return fail(Why::Colon) };
        typed |= kind.is_some();
        let v_at = start + lead + (line.len() - value.len());
        let v = value.trim();
        let (v_at, v_len) = (v_at + (value.len() - value.trim_start().len()), v.len());
        let val = match kind {
            Some(b'B') if v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("false") => Some(Val::Bool(v.eq_ignore_ascii_case("true"))),
            Some(b'I') if v.parse::<i64>().is_ok() => Some(Val::Num(v.to_string())),
            Some(b'D') if v.parse::<f64>().is_ok_and(f64::is_finite) && v.starts_with(|c: char| c.is_ascii_digit() || c == '-') => Some(Val::Num(v.to_string())),
            Some(b'B' | b'I' | b'D') => None, // not of its kind: left as it is
            _ => Some(Val::Text(v.to_string())),
        };
        if let Some(val) = val {
            let mut path = cats.clone();
            path.push(name);
            out.push(Entry { path, val, span: (v_at, v_at + v_len), note: note.join(" ") });
        }
        note.clear();
    }
    if !typed {
        return Err(Broken { line: 1, what: Why::Odd });
    }
    if list || !cats.is_empty() {
        return Err(Broken { line: line_of(text, text.len()), what: Why::Cut });
    }
    Ok(out)
}

/// A text written in old Forge's file: read by each mod its own way, to the end of the line, so one line only.
pub(super) fn forge_text(s: &str) -> Option<String> {
    (!s.contains(['\n', '\r'])).then(|| s.to_string())
}

/// An old Forge `.cfg`'s pieces, line by line: `# notes`, `category {` and `}`, `B:name=value` with the kind letter
/// and the marks dim, the items of a `S:name <` … `>` list as texts.
pub(super) fn forge_parts(text: &str) -> Vec<(Range<usize>, Part)> {
    let mut out = Vec::new();
    let mut list = false;
    for (_, at, body) in lines_at(text) {
        let mut push = |a: usize, b: usize, p: Part| out.push((at + a..at + b, p));
        let i = body.len() - body.trim_start().len();
        let rest = body[i..].trim_end();
        let end = i + rest.len();
        if rest.is_empty() {
        } else if list || rest == ">" {
            list = rest != ">";
            push(i, end, if list { Part::Text } else { Part::Mark });
        } else if rest.starts_with('#') {
            push(i, end, Part::Note);
        } else if rest == "}" || rest.starts_with('~') {
            push(i, end, Part::Mark);
        } else if let Some(name) = rest.strip_suffix('{').filter(|n| !n.contains('=')) {
            push(i, i + name.trim_end().len(), Part::Head);
            push(end - 1, end, Part::Mark);
        } else {
            let typed = rest.as_bytes().get(1) == Some(&b':') && rest.as_bytes()[0].is_ascii_uppercase();
            let k = if typed { i + 2 } else { i };
            push(i, k, Part::Mark);
            let sep = body[k..end].find(['=', '<']).map_or(end, |s| k + s);
            push(k, sep, Part::Key);
            push(sep, (sep + 1).min(end), Part::Mark);
            list = body[sep..end].starts_with('<');
            let kind = match rest.as_bytes()[0] {
                _ if !typed => Part::Text,
                b'B' => Part::Word,
                b'I' | b'D' => Part::Num,
                _ => Part::Text,
            };
            push((sep + 1).min(end), end, kind);
        }
    }
    out
}

// ---------- `key = value` lines (`.cfg`, `.txt`, `.ini`) ----------

/// Settings as `key = value` or `key: value` lines, maybe under `[part]` heads, with notes after `#`, `;`, `!` or `//`:
/// Xaero's `.cfg`, BadOptimizations' `.txt` (read as Java properties), `.ini`. A value is the rest of its line, each
/// mod reading it its own way, so only true/false, numbers and plain words are offered, and `[…]`/`{…}` are left out.
/// Not this kind (an error): any other line (`module;id=…`, `0`), a key written twice (a list of records, not
/// settings), or no key at all.
pub(super) fn lines(text: &str) -> Result<Vec<Entry>, Broken> {
    let (mut out, mut part, mut note) = (Vec::new(), Vec::<String>::new(), Vec::<String>::new());
    let mut seen = std::collections::HashSet::new();
    for (n, start, body) in lines_at(text) {
        let fail = |what| Err(Broken { line: n + 1, what });
        let line = body.trim_start();
        if line.trim().is_empty() {
            note.clear();
            continue;
        }
        if let Some(c) = note_of(line, &["#", ";", "!", "//"]) {
            note.push(c.to_string());
            continue;
        }
        if let Some(head) = line.trim_end().strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
            part = vec![head.trim().to_string()];
            note.clear();
            continue;
        }
        let key_len = line.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))).unwrap_or(line.len());
        let after = line[key_len..].trim_start();
        if key_len == 0 || !after.starts_with(['=', ':']) {
            return fail(Why::Colon);
        }
        let mut path = part.clone();
        path.push(line[..key_len].to_string());
        if !seen.insert(path.clone()) {
            return fail(Why::Odd);
        }
        let value = after[1..].trim_start();
        let v = value.trim_end();
        let v_at = start + (body.len() - value.len());
        let val = switch(v).or_else(|| match v {
            _ if v.starts_with(['[', '{']) => None,
            _ if decimal(v) => Some(Val::Num(v.to_string())),
            _ => Some(Val::Text(v.to_string())),
        });
        if let Some(val) = val {
            out.push(Entry { path, val, span: (v_at, v_at + v.len()), note: note.join(" ") });
        }
        note.clear();
    }
    if seen.is_empty() {
        return Err(Broken { line: 1, what: Why::Empty });
    }
    Ok(out)
}

/// A text written in such a line: one line, and nothing a reader might take otherwise.
pub(super) fn lines_text(s: &str) -> Option<String> {
    (!s.contains(['\n', '\r', '\\']) && s.trim_start() == s).then(|| s.to_string())
}

// ---------- Java properties ----------

pub(super) fn properties(text: &str) -> Vec<Entry> {
    let (mut out, mut note, mut at) = (Vec::new(), Vec::<String>::new(), 0);
    for raw in text.split_inclusive('\n') {
        let start = at;
        at += raw.len();
        let line = raw.trim_end_matches(['\n', '\r']);
        let body = line.trim_start();
        if body.is_empty() {
            note.clear();
            continue;
        }
        if body.starts_with('#') || body.starts_with('!') {
            note.push(body[1..].trim().to_string());
            continue;
        }
        let lead = line.len() - body.len();
        let Some(sep) = body.find(['=', ':']) else { continue };
        let key = body[..sep].trim().to_string();
        let value = body[sep + 1..].trim_start();
        let vstart = start + lead + sep + 1 + (body[sep + 1..].len() - value.len());
        if value.ends_with('\\') {
            note.clear();
            continue; // goes on to the next line: left as it is
        }
        let val = match value {
            "true" => Val::Bool(true),
            "false" => Val::Bool(false),
            v if !v.is_empty() && v.parse::<f64>().is_ok() => Val::Num(v.to_string()),
            v => Val::Text(v.replace("\\n", "\n").replace("\\\\", "\\")),
        };
        out.push(Entry { path: vec![key], val, span: (vstart, vstart + value.len()), note: note.join(" ") });
        note.clear();
    }
    out
}

/// A text written in a properties file, its `\` and line breaks escaped.
pub(super) fn properties_text(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n")
}

/// A .properties file's pieces: "name = value" lines, and lines of notes that begin with # or !. `lines`: plain
/// `key = value` lines of a mod's own reader, which may also have `[part]` heads and notes after `;` or `//`.
pub(super) fn parts(text: &str, lines: bool) -> Vec<(Range<usize>, Part)> {
    let mut out = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let blank = body.len() - body.trim_start().len();
        let rest = &body[blank..];
        let note = rest.starts_with(['#', '!']) || (lines && (rest.starts_with(';') || rest.starts_with("//")));
        if note {
            out.push((at..at + body.len(), Part::Note));
        } else if lines && rest.starts_with('[') && rest.trim_end().ends_with(']') {
            out.push((at + blank..at + body.len(), Part::Head));
        } else if !rest.is_empty() {
            let key = rest.find(['=', ':', ' ', '\t']).unwrap_or(rest.len());
            let after = &rest[key..];
            let sep = after.len() - after.trim_start_matches([' ', '\t', '=', ':']).len();
            let kind = match after[sep..].trim() {
                "true" | "false" => Part::Word,
                v if v.parse::<f64>().is_ok() => Part::Num,
                _ => Part::Text,
            };
            let s = at + blank;
            out.push((s..s + key, Part::Key));
            out.push((s + key..s + key + sep, Part::Mark));
            out.push((s + key + sep..at + body.len(), kind));
        }
        at += line.len();
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::game::config::tests::*;
    use crate::game::config::*;

    #[test]
    fn properties_keep_their_lines() {
        let t = "#This file stores options\n#Mon Nov 09\nenableShaders=true\nshaderPack=photon_v1.4.zip\nmaxShadowRenderDistance = 16\n";
        let e = parse(Format::Properties, t).unwrap();
        assert_eq!(keys(&e), ["enableShaders", "shaderPack", "maxShadowRenderDistance"]);
        let t2 = edit(Format::Properties, t, &e[0], &Val::Bool(false)).unwrap();
        assert!(t2.contains("enableShaders=false\nshaderPack=photon_v1.4.zip\n") && t2.starts_with("#This file"));
        let t3 = edit(Format::Properties, &t2, &parse(Format::Properties, &t2).unwrap()[2], &Val::Num("8".into())).unwrap();
        assert!(t3.ends_with("maxShadowRenderDistance = 8\n"));
    }

    /// Old Forge's `.cfg`: kinds by letter, parts, names in quotes, lists left out, a number not of its kind left
    /// as it is; hints from "[range: …, default: …]"; a change touches only its value and keeps the kind.
    #[test]
    fn old_forge_cfg() {
        let t = &lf(include_str!("../../../data/test/made-up-old-forge.cfg"));
        let e = parse(Format::Forge, t).unwrap();
        assert_eq!(keys(&e), ["general.rainyLanterns", "general.lanternsPerChunk", "general.brightness", "general.starting lantern", "general.spooky things.ghosts"]);
        assert_eq!((e[0].val.clone(), e[2].val.clone()), (Val::Bool(true), Val::Num("0.75".into())));
        let h = hints(&e[1].note);
        assert_eq!((h.range, h.default.as_deref(), h.about.as_str()), (Some((1.0, 64.0)), Some("16"), "How many lanterns one chunk may hold."));
        assert_eq!(hints(&e[0].note).default.as_deref(), Some("true"));
        assert_eq!(hints(&e[3].note).default.as_deref(), Some("minecraft:torch"));
        same_back(Format::Forge, t, &e);
        let t2 = edit(Format::Forge, t, &e[1], &Val::Num("32".into())).unwrap();
        assert_eq!(&t2.replacen("I:lanternsPerChunk=32\n", "I:lanternsPerChunk=16\n", 1), t);
        assert!(edit(Format::Forge, t, &e[1], &Val::Num("2.5".into())).is_none(), "a whole number is wanted");
        assert!(edit(Format::Forge, t, &e[0], &Val::Bool(false)).unwrap().contains("    B:rainyLanterns=false\n"));
        assert!(edit(Format::Forge, t, &e[3], &Val::Text("minecraft:lantern".into())).unwrap().contains("S:\"starting lantern\"=minecraft:lantern\n"));
        assert!(edit(Format::Forge, t, &e[3], &Val::Text("two\nlines".into())).is_none());
        // Cut short, it is not of this kind; with no kind letters, it is plain lines.
        assert!(parse(Format::Forge, "general {\n    B:a=true\n").is_err());
        assert!(parse(Format::Forge, "a=1\n").is_err());
    }

    /// `key = value` and `key: value` lines: values to the end of the line, `[…]` left out, `[part]` heads; a text
    /// is written only when every reader takes it the same.
    #[test]
    fn key_value_lines() {
        let t = &lf(include_str!("../../../data/test/made-up-map.cfg"));
        let e = parse(Format::Lines, t).unwrap();
        assert_eq!(keys(&e), ["profile_name", "show_map", "map_zoom", "frame_color", "teleport_format"]);
        assert_eq!(at(&e, "teleport_format").val, Val::Text("/tp @s {x} {y} {z}".into()));
        assert_eq!(at(&e, "frame_color").val, Val::Num("-2".into()));
        assert_eq!(at(&e, "profile_name").note, "", "the file's own note is over a blank line");
        same_back(Format::Lines, t, &e);
        assert!(edit(Format::Lines, t, at(&e, "show_map"), &Val::Bool(false)).unwrap().contains("\nshow_map = false\n"));
        assert!(edit(Format::Lines, t, at(&e, "profile_name"), &Val::Text("Caves".into())).unwrap().contains("\nprofile_name = Caves\n"));
        assert!(edit(Format::Lines, t, at(&e, "profile_name"), &Val::Text(" padded".into())).is_none());
        assert!(edit(Format::Lines, t, at(&e, "profile_name"), &Val::Text("a\\b".into())).is_none());

        let t = &lf(include_str!("../../../data/test/made-up-tweaks.txt"));
        let e = parse(Format::Lines, t).unwrap();
        assert_eq!(keys(&e), ["cache_clouds", "sky_refresh_ticks", "tweaks_version"]);
        assert_eq!(at(&e, "cache_clouds").note, "Whether clouds are drawn only when seen.");
        assert!(at(&e, "sky_refresh_ticks").note.contains("Values below 2 turn it off."));
        assert!(edit(Format::Lines, t, at(&e, "sky_refresh_ticks"), &Val::Num("80".into())).unwrap().contains("\nsky_refresh_ticks: 80\n"));

        let ini = parse(Format::Lines, "[video]\nwidth = 800\n[sound]\nwidth = 3\n").unwrap();
        assert_eq!(keys(&ini), ["video.width", "sound.width"]);
        // An `.ini` in the shape JEI wrote: indented, a list of values in brackets, or words.
        let ini = "[look]\n\t#Description: Where the bar is\n\t#Valid Values: [TOP, BOTTOM]\n\t#Default Value: TOP\n\tBarPlace = TOP\n\n\t#Valid Values: Any integer greater than or equal to 1\n\t#Default Value: 16\n\tRows = 16\n";
        let e = parse(Format::Lines, ini).unwrap();
        let h = hints(&at(&e, "look.BarPlace").note);
        assert_eq!((h.allowed, h.default.as_deref(), h.about.as_str()), (vec!["TOP".to_string(), "BOTTOM".into()], Some("TOP"), "Where the bar is"));
        let h = hints(&at(&e, "look.Rows").note);
        assert_eq!((h.allowed.len(), h.default.as_deref(), h.about.as_str()), (0, Some("16"), "Valid Values: Any integer greater than or equal to 1"));
    }
}
