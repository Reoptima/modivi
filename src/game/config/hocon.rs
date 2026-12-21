//! HOCON, the plain kind (`.conf`: Configurate, Typesafe Config).

use super::json::Json;
use super::text::{Code, brackets, line_of, lines_at, note_of, plain_or_quoted, switch};
use super::{Broken, Entry, Val, Why};
use std::collections::HashMap;

/// HOCON's pieces for their colours: `#` and `//` notes, texts in double quotes and `"""`, a name before `=`, `:` or
/// the `{` of a part.
pub(super) const HOCON: Code = Code { notes: &["#", "//"], quotes: b"\"", keys: b"=:{", long: true, literal: false, heads: false };

/// Characters HOCON does not let a plain (unquoted) key or text hold.
const ODD: &[char] = &['$', '"', '{', '}', '[', ']', ':', '=', ',', '+', '#', '`', '^', '?', '!', '@', '*', '&', '\\', '\''];

/// Every setting of a HOCON file (`.conf`: BlueMap, LuckPerms, mods on Configurate) that is one plain value on its own
/// line: `key = value`, `key: value`, keys nested in `name { … }` parts or written as `a.b.c`. Left out: lists, a value of
/// many lines, `"""` texts, `${…}`, `+=`, `yes`/`no`/`on`/`off`/`null`, a key set twice (HOCON merges or overrides), and a
/// whole file that brings in another (`include`). An inline `{…}` on one line is read when it is plain JSON.
pub(super) fn entries(text: &str) -> Result<Vec<Entry>, Broken> {
    let mut out: Vec<Entry> = Vec::new();
    let mut parts: Vec<Vec<String>> = Vec::new(); // the open `{ }` parts, each with its keys (the file's own braces: none)
    let mut note: Vec<String> = Vec::new();
    let (mut flow, mut long, mut keys) = (0i32, false, 0); // a many-line value still open; a `"""` text open; key lines seen
    for (n, start, body) in lines_at(text) {
        let fail = |what| Err(Broken { line: n + 1, what });
        if long {
            long = !body.contains("\"\"\"");
            continue;
        }
        if flow > 0 {
            flow += brackets(body);
            continue;
        }
        let line = body.trim_start();
        let indent = body.len() - line.len();
        if line.trim().is_empty() {
            note.clear();
            continue;
        }
        if let Some(c) = note_of(line, &["#", "//"]) {
            note.push(c.to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix('}') {
            if parts.pop().is_none() || !blank(rest.trim_start().trim_start_matches(',')) {
                return fail(Why::Extra);
            }
            note.clear();
            continue;
        }
        if let Some(rest) = line.strip_prefix('{') {
            if keys > 0 || !parts.is_empty() || !blank(rest) {
                return fail(Why::Odd);
            }
            parts.push(Vec::new()); // the file's own braces
            continue;
        }
        if line.starts_with("include ") || line.starts_with("include\"") {
            return Ok(Vec::new()); // the other file's settings may win over these
        }
        let Some((key, after)) = key(line) else { return fail(Why::Colon) };
        keys += 1;
        let mut path: Vec<String> = parts.iter().flatten().cloned().collect();
        path.extend(key.iter().cloned());
        let after = after.trim_start();
        let v = match after.chars().next() {
            Some('{') => after, // `name {`: HOCON needs no `=` before a part
            Some('=' | ':') => after[1..].trim_start(),
            Some('+') if after.starts_with("+=") => {
                note.clear();
                continue; // adds to a list
            }
            _ => return fail(Why::Colon),
        };
        let v_at = start + indent + (line.len() - v.len());
        let (value, comment) = split_comment(v);
        note.extend(comment);
        let value = value.trim_end();
        let value = value.strip_suffix(',').map_or(value, str::trim_end);
        if let Some(inner) = value.strip_prefix('{') {
            let depth = brackets(value);
            if depth > 0 && blank(inner) {
                parts.push(key); // a part: its settings are on the lines under it
            } else if depth > 0 {
                flow = depth;
            } else if !value.contains(['\'', '$']) {
                // `name = {"a": 1, "b": true}` on one line: JSON, so read as JSON is.
                let mut j = Json::new(text);
                j.at = v_at;
                if j.value(&mut path.clone()).is_ok() && j.at == v_at + value.len() {
                    out.extend(j.out);
                }
            }
        } else if value.starts_with('[') {
            flow = brackets(value).max(0);
        } else if let Some(rest) = value.strip_prefix("\"\"\"") {
            long = !rest.contains("\"\"\"");
        } else if let Some(val) = scalar(value) {
            out.push(Entry { path, val, span: (v_at, v_at + value.len()), note: note.join(" ") });
        }
        note.clear();
    }
    if !parts.is_empty() || flow > 0 || long {
        return Err(Broken { line: line_of(text, text.len()), what: Why::Cut });
    }
    let mut seen: HashMap<Vec<String>, usize> = HashMap::new();
    for e in &out {
        *seen.entry(e.path.clone()).or_default() += 1;
    }
    out.retain(|e| seen[&e.path] == 1);
    Ok(out)
}

/// Nothing but blanks and a note.
fn blank(rest: &str) -> bool {
    let r = rest.trim();
    r.is_empty() || r.starts_with('#') || r.starts_with("//")
}

/// A line's key path (`a.b."c.d"` -> a, b, c.d) and what follows it. None: no key there.
fn key(line: &str) -> Option<(Vec<String>, &str)> {
    let (mut keys, mut rest) = (Vec::new(), line);
    loop {
        if rest.starts_with('"') {
            let close = rest[1..].find('"')? + 1;
            let key: String = serde_json::from_str(&rest[..=close]).ok()?;
            keys.push(key);
            rest = &rest[close + 1..];
        } else {
            let len = rest.find(|c: char| c.is_whitespace() || c == '.' || ODD.contains(&c)).unwrap_or(rest.len());
            if len == 0 {
                return None;
            }
            keys.push(rest[..len].to_string());
            rest = &rest[len..];
        }
        match rest.strip_prefix('.') {
            Some(r) => rest = r,
            None => return Some((keys, rest)),
        }
    }
}

/// A value and the note after it (`#` or `//` outside quotes).
fn split_comment(v: &str) -> (&str, Option<String>) {
    let (mut quote, mut escaped) = (false, false);
    for (i, c) in v.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if quote => escaped = true,
            '"' => quote = !quote,
            '#' if !quote => return (&v[..i], Some(v[i + 1..].trim().to_string())),
            '/' if !quote && v[i + 1..].starts_with('/') => return (&v[..i], Some(v[i + 2..].trim().to_string())),
            _ => {}
        }
    }
    (v, None)
}

/// One plain HOCON value, when its kind is sure: `true`/`false`, a JSON number, a quoted text, a plain text.
fn scalar(v: &str) -> Option<Val> {
    if let Some(b) = switch(v) {
        return Some(b);
    }
    if matches!(v, "" | "null" | "yes" | "no" | "on" | "off") {
        return None;
    }
    if v.starts_with('"') {
        // One quoted text, nothing joined to it.
        return serde_json::from_str::<String>(v).ok().map(Val::Text);
    }
    let digits = v.strip_prefix('-').unwrap_or(v);
    if digits.starts_with(|c: char| c.is_ascii_digit()) && v.parse::<f64>().is_ok_and(f64::is_finite) {
        return Some(Val::Num(v.to_string()));
    }
    (!v.contains(ODD) && !v.contains("//") && !v.starts_with(['-', '.']) && !v.starts_with(|c: char| c.is_ascii_digit())).then(|| Val::Text(v.to_string()))
}

/// A text written as HOCON: plain while the old one was plain and the new one reads back the same, else quoted.
pub(super) fn written(old: &str, s: &str) -> Option<String> {
    plain_or_quoted(old, s, scalar(s) == Some(Val::Text(s.to_string())))
}

#[cfg(test)]
mod tests {
    use crate::game::config::tests::*;
    use crate::game::config::*;

    /// HOCON: `=`, `:` and `{` parts, notes after values, `a.b` keys, inline JSON; lists, many-line texts, `${…}`,
    /// `yes` and a key set twice left out; texts keep plain or quoted.
    #[test]
    fn hocon_conf() {
        let t = &lf(include_str!("../../../data/test/made-up-server.conf"));
        let e = parse(Format::Hocon, t).unwrap();
        assert_eq!(
            keys(&e),
            ["server-name", "keep-chat", "worker-threads", "greeting", "storage.kind", "storage.limits.max-size", "storage.limits.keep-days", "stoneWand.durability", "stoneWand.range", "stoneWand.upgradeable", "colors.sky", "minecraft:overworld.distance"]
        );
        assert_eq!((at(&e, "greeting").val.clone(), at(&e, "colors.sky").val.clone()), (Val::Text("Hello there".into()), Val::Text("#7dabff".into())));
        assert_eq!(at(&e, "worker-threads").note, "0 = as many as the computer has");
        assert_eq!(at(&e, "storage.limits.max-size").note, "MiB a world may take. about two gigabytes");
        same_back(Format::Hocon, t, &e);
        assert!(edit(Format::Hocon, t, at(&e, "storage.limits.max-size"), &Val::Num("4096".into())).unwrap().contains("    max-size = 4096 # about two gigabytes\n"));
        assert!(edit(Format::Hocon, t, at(&e, "greeting"), &Val::Text("Hi".into())).unwrap().contains("\ngreeting = Hi\n"));
        assert!(edit(Format::Hocon, t, at(&e, "greeting"), &Val::Text("Hi: you".into())).unwrap().contains("\ngreeting = \"Hi: you\"\n"));
        assert!(edit(Format::Hocon, t, at(&e, "server-name"), &Val::Text("away".into())).unwrap().contains("server-name = \"away\"\n"));
        assert!(edit(Format::Hocon, t, at(&e, "stoneWand.range"), &Val::Num("12".into())).unwrap().contains("\"range\":12,"));
        assert!(edit(Format::Hocon, t, at(&e, "keep-chat"), &Val::Bool(false)).unwrap().contains("keep-chat: false\n"));
        assert!(parse(Format::Hocon, "include \"other.conf\"\na = 1\n").unwrap().is_empty(), "another file may win");
        assert!(parse(Format::Hocon, "a {\n  b = 1\n").is_err(), "a part not closed");
        assert_eq!(keys(&parse(Format::Hocon, "{\n  a = 1\n}\n").unwrap()), ["a"], "the file's own braces");
    }
}
