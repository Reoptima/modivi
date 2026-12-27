//! YAML, the plain kind mods write: `key: value` lines nested by indentation.

use super::text::{brackets, decimal, lines_at, plain_or_quoted, switch};
use super::{Broken, Entry, Part, Val, Why};
use std::ops::Range;

/// Every setting of a YAML file that is one plain value on its own `key: value` line, the keys nested by
/// indentation, with the comment lines over it and the one after it as its note. What is not read for sure is
/// left out, so it is never changed here (the file as text still shows it): lists, `[…]`/`{…}` values, `|`/`>`
/// texts, a text going on over the next lines, anchors, aliases and tags (`&a`, `*a`, `!t`) with all under them,
/// `yes`/`no`/`on`/`off`/`null` (YAML 1.1, which mods read with, tells them otherwise than 1.2), numbers that are
/// not plain decimals, a file with tabs in its indentation, and a file of more than one document. Broken only
/// where no reading of YAML makes sense of it: a line at the left edge that is no key, a quoted key not closed.
pub(super) fn entries(text: &str) -> Result<Vec<Entry>, Broken> {
    let mut out = Vec::new();
    let mut parents: Vec<(usize, String)> = Vec::new();
    let mut note: Vec<String> = Vec::new();
    let mut skip_deeper: Option<usize> = None; // the lines under something not read: deeper than this
    let mut last: Option<(usize, bool)> = None; // the last key line: its indent, whether it gave a setting
    let mut flow = 0i32; // brackets of a `[…]`/`{…}` value still open
    let mut docs = 0;
    for (n, start, body) in lines_at(text) {
        let line = body.trim_start_matches(' ');
        let indent = body.len() - line.len();
        if line.starts_with('\t') {
            return Ok(Vec::new()); // tabs in the indentation: not YAML one can be sure of
        }
        if flow > 0 {
            flow += brackets(line);
            continue;
        }
        if line.is_empty() {
            note.clear();
            continue;
        }
        if let Some(d) = skip_deeper {
            if indent > d {
                continue;
            }
            skip_deeper = None;
        }
        if let Some(c) = line.strip_prefix('#') {
            note.push(c.trim().to_string());
            continue;
        }
        // A deeper line after a value is that value going on: not read for sure.
        if let Some((k, set)) = last.filter(|&(k, _)| indent > k) {
            if set {
                out.pop();
            }
            skip_deeper = Some(k);
            last = None;
            note.clear();
            continue;
        }
        last = None;
        if indent == 0 && (line.starts_with("---") || line.starts_with("...") || line.starts_with('%')) {
            if line.starts_with("---") {
                docs += 1;
                if docs > 1 || !out.is_empty() || !parents.is_empty() {
                    return Ok(Vec::new()); // a second document
                }
            }
            note.clear();
            continue;
        }
        if line == "-" || line.starts_with("- ") || line.starts_with(['?', '&', '*', '!', '|', '>']) {
            skip_deeper = Some(indent); // a list item, a key of many lines, and what is under them
            note.clear();
            continue;
        }
        if line.starts_with(['[', '{']) {
            flow = brackets(line); // a whole part written as `[…]` or `{…}`
            note.clear();
            continue;
        }
        let Some((key, after)) = key(line).map_err(|what| Broken { line: n + 1, what })? else {
            if indent == 0 {
                return Err(Broken { line: n + 1, what: Why::Colon });
            }
            skip_deeper = Some(indent - 1);
            note.clear();
            continue;
        };
        while parents.last().is_some_and(|(i, _)| *i >= indent) {
            parents.pop();
        }
        let (value, comment) = split_comment(after);
        let lead = value.len() - value.trim_start().len();
        let v = value.trim();
        let value_at = start + indent + (line.len() - after.len()) + lead;
        note.extend(comment);
        if v.is_empty() {
            parents.push((indent, key)); // a part: its settings are under it
        } else if v.starts_with(['[', '{']) {
            flow = brackets(v);
            last = Some((indent, false));
        } else if v.starts_with(['|', '>', '&', '*', '!']) || key == "<<" {
            skip_deeper = Some(indent);
        } else {
            let val = scalar(v);
            if let Some(val) = val.clone() {
                let mut path: Vec<String> = parents.iter().map(|(_, k)| k.clone()).collect();
                path.push(key);
                out.push(Entry { path, val, span: (value_at, value_at + v.len()), note: note.join(" ") });
            }
            last = Some((indent, val.is_some()));
        }
        note.clear();
    }
    Ok(out)
}

/// The items of a list at the top of a file, `key: [a, b]` or `key:` with `- a` lines under it (a plugin's
/// `depend`, `softdepend`): its plain texts, quoted or not. A single text instead of a list counts as one item. Empty
/// when the key is not there or holds something else.
pub fn top_list(text: &str, want: &str) -> Vec<String> {
    let item = |v: &str| match scalar(v.trim()) {
        Some(Val::Text(t) | Val::Num(t)) => Some(t),
        _ => None,
    };
    let mut lines = text.lines().map(|l| split_comment(l).0.trim_end());
    while let Some(line) = lines.next() {
        let Ok(Some((key, after))) = key(line).map(|k| k.filter(|_| !line.starts_with(' '))) else { continue };
        if key != want {
            continue;
        }
        let v = after.trim();
        if let Some(inner) = v.strip_prefix('[') {
            return inner.trim_end_matches(']').split(',').filter_map(item).collect();
        }
        if !v.is_empty() {
            return item(v).into_iter().collect();
        }
        // `- a` lines under it, at any indentation, until the next key at the left edge.
        return lines
            .take_while(|l| l.is_empty() || l.starts_with([' ', '-']))
            .filter_map(|l| l.trim_start().strip_prefix('-'))
            .filter_map(item)
            .collect();
    }
    Vec::new()
}

/// A line's key and what follows its colon. None: the line has no key. Err: a quoted key not closed.
fn key(line: &str) -> Result<Option<(String, &str)>, Why> {
    if let Some(q @ ('"' | '\'')) = line.chars().next() {
        // A quote of the key itself: \" in the one kind, '' in the other.
        let (mut close, bytes) = (1, line.as_bytes());
        loop {
            close += line.get(close..).and_then(|l| l.find([q, '\\'])).ok_or(Why::Quote)?;
            let own = if q == '"' { bytes[close] == b'\\' } else { bytes[close] == b'\\' || bytes.get(close + 1) == Some(&b'\'') };
            if !own {
                break;
            }
            close += 1 + if q == '\'' && bytes[close] == b'\\' { 0 } else { line[close + 1..].chars().next().map_or(0, char::len_utf8) };
        }
        let rest = line[close + 1..].trim_start_matches(' ');
        let after = rest.strip_prefix(':').filter(|r| r.is_empty() || r.starts_with([' ', '\t']));
        return Ok(after.map(|r| (line[1..close].to_string(), &line[line.len() - r.len()..])));
    }
    // A plain key ends at the first ": " (or a colon at the end of the line), not inside a comment.
    let mut prev = ' ';
    for (i, c) in line.char_indices() {
        if c == '#' && prev == ' ' {
            return Ok(None);
        }
        if c == ':' && line[i + 1..].chars().next().is_none_or(|n| n == ' ' || n == '\t') {
            return Ok(Some((line[..i].trim_end().to_string(), &line[i + 1..])));
        }
        prev = c;
    }
    Ok(None)
}

/// A value and the comment after it (" # …" outside quotes).
fn split_comment(after: &str) -> (&str, Option<String>) {
    let (mut quote, mut prev, mut escaped) = (None, ' ', false);
    for (i, c) in after.char_indices() {
        if escaped {
            escaped = false;
            prev = c;
            continue;
        }
        match (c, quote) {
            ('"' | '\'', None) if after[..i].trim().is_empty() => quote = Some(c),
            ('\\', Some('"')) => escaped = true,
            (q, Some(open)) if q == open => quote = None,
            ('#', None) if prev == ' ' || prev == '\t' => return (&after[..i], Some(after[i + 1..].trim().to_string())),
            _ => {}
        }
        prev = c;
    }
    (after, None)
}

/// One plain value, when its kind is sure: `true`/`false`, a decimal number, a quoted or a plain text.
fn scalar(v: &str) -> Option<Val> {
    if let Some(b) = switch(v) {
        return Some(b);
    }
    if v.starts_with('"') {
        // JSON's escapes are YAML's too; YAML's own (\x41, \e) are left out.
        return (v.len() > 1 && v.ends_with('"')).then(|| serde_json::from_str::<String>(v).ok()).flatten().map(Val::Text);
    }
    if let Some(inner) = v.strip_prefix('\'') {
        let inner = inner.strip_suffix('\'')?;
        return (!inner.replace("''", "").contains('\'')).then(|| Val::Text(inner.replace("''", "'")));
    }
    // Words YAML 1.1 takes for switches or for nothing, in any case.
    if matches!(v.to_ascii_lowercase().as_str(), "true" | "false" | "yes" | "no" | "on" | "off" | "y" | "n" | "null" | "~") {
        return None;
    }
    if decimal(v) {
        return Some(Val::Num(v.to_string()));
    }
    let digits = v.trim_start_matches(['-', '+']);
    if digits.starts_with("0x") || digits.starts_with("0o") || v.starts_with(".") {
        return None; // other numbers: hex, octal, .inf
    }
    // A plain text, unless it starts like something else of YAML.
    (!v.starts_with(['-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '%', '@', '`'])).then(|| Val::Text(v.to_string()))
}

/// A text written as YAML keeps the quotes the old value had; a plain one stays plain while it reads back the same.
pub(super) fn written(old: &str, s: &str) -> Option<String> {
    if old.starts_with('\'') && !s.contains('\n') {
        return Some(format!("'{}'", s.replace('\'', "''")));
    }
    let plain = !s.is_empty() && !s.contains(" #") && !s.contains(": ") && !s.ends_with(':') && !s.contains('\n') && scalar(s) == Some(Val::Text(s.to_string()));
    plain_or_quoted(old, s, plain)
}

/// A YAML file's pieces, line by line: list dashes, a key and its colon, a value, a note after `#`.
pub(super) fn parts(text: &str) -> Vec<(Range<usize>, Part)> {
    let mut out = Vec::new();
    for (_, at, body) in lines_at(text) {
        let mut push = |a: usize, b: usize, p: Part| out.push((at + a..at + b, p));
        let mut i = body.len() - body.trim_start().len();
        let rest = &body[i..];
        if rest.starts_with('#') {
            push(i, body.len(), Part::Note);
        } else if rest.starts_with("---") || rest.starts_with("...") {
            push(i, body.len(), Part::Mark);
        } else {
            // The dashes of list items.
            while body[i..] == *"-" || body[i..].starts_with("- ") {
                push(i, i + 1, Part::Mark);
                i += 1 + body[i + 1..].len() - body[i + 1..].trim_start().len();
            }
            let after = match key(&body[i..]) {
                Ok(Some((_, after))) => {
                    let colon = body.len() - after.len() - 1;
                    push(i, body[..colon].trim_end().len(), Part::Key);
                    push(colon, colon + 1, Part::Mark);
                    colon + 1
                }
                _ => i,
            };
            let (value, _) = split_comment(&body[after..]);
            let (v, vs) = (value.trim(), after + value.len() - value.trim_start().len());
            let kind = match v.to_ascii_lowercase().as_str() {
                "true" | "false" | "yes" | "no" | "on" | "off" | "null" | "~" => Part::Word,
                _ if v.parse::<f64>().is_ok() => Part::Num,
                _ if v.starts_with(['[', ']', '{', '}', '&', '*', '!', '|', '>']) => Part::Mark,
                _ => Part::Text,
            };
            push(vs, vs + v.len(), kind);
            push(after + value.len(), body.len(), Part::Note);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::game::config::tests::*;
    use crate::game::config::*;
    use std::path::Path;

    fn val(e: &[Entry], key: &str) -> Option<Val> {
        e.iter().find(|e| e.path.join(".") == key).map(|e| e.val.clone())
    }

    /// What YAML allows and a player writes: a tab after the colon and before a note, a quote inside a quoted key. Such a
    /// file was called broken, and its last good copy or its removal offered.
    #[test]
    fn a_tab_and_a_quote_in_a_key() {
        let t = "name:\tShop\t# mine\n'don''t': 1\n\"a \\\"b\\\"\": 2\n'c:\\': 3\n";
        let e = parse(Format::Yaml, t).unwrap();
        assert_eq!((val(&e, "name"), e.len()), (Some(Val::Text("Shop".into())), 4), "{:?}", e.iter().map(|e| &e.path).collect::<Vec<_>>());
        assert_eq!(edit(Format::Yaml, t, &e[0], &Val::Text("Bank".into())).as_deref(), Some(t.replace("Shop", "Bank").as_str()));
        assert!(parse(Format::Yaml, "'don''t: 1\n").is_err() && parse(Format::Yaml, "\"a\\\": 1\n").is_err(), "a key not closed");
    }

    /// A made-up file in the shape a far-land mod writes its settings (nested parts, comments over a key and after
    /// it, `# Range`, a list, an empty `[]`): its values are read with their comments, the list and the `[]` are left
    /// out, and a change touches only the one value.
    #[test]
    fn yaml_of_a_mods_file() {
        let t = include_str!("../../../data/test/made-up-server.yaml");
        let e = parse(Format::Yaml, t).unwrap();
        assert_eq!(val(&e, "generation.enabled"), Some(Val::Bool(true)));
        assert_eq!(val(&e, "lod.distance.by_dimension.minecraft:overworld"), Some(Val::Num("512".into())));
        assert_eq!(val(&e, "lod.distance.by_dimension.minecraft:the_nether"), Some(Val::Num("64".into())));
        assert_eq!(val(&e, "storage.lod_store.max_size_mib"), Some(Val::Num("0".into())));
        assert_eq!(val(&e, "privacy.xray.mode"), Some(Val::Text("auto".into())));
        assert_eq!(val(&e, "far_players.mode"), Some(Val::Text("on".into())), "a quoted \"on\" is a text");
        assert!(val(&e, "privacy.xray.hidden_blocks").is_none() && val(&e, "far_players.excluded_players").is_none(), "lists are left out");
        assert!(!e.iter().any(|e| e.path.iter().any(|k| k.starts_with("minecraft:diamond"))), "list items are no settings");
        let cap = e.iter().find(|e| e.path.join(".") == "storage.lod_store.max_size_mib").unwrap();
        assert!(cap.note.contains("keeps less ready land") && cap.note.contains("0 = no cap"), "the comments over it and after it: {}", cap.note);
        let fallback = e.iter().find(|e| e.path.join(".") == "lod.distance.default_chunks").unwrap();
        assert_eq!(hints(&fallback.note).range, Some((1.0, 2048.0)), "{}", fallback.note);
        // Written back unchanged, every value gives the very same file.
        for x in &e {
            assert_eq!(edit(Format::Yaml, t, x, &x.val).as_deref(), Some(t), "{}", x.path.join("."));
        }
        // A change: only those few bytes.
        let t2 = edit(Format::Yaml, t, cap, &Val::Num("2048".into())).unwrap();
        assert_eq!(t2.len(), t.len() + 3);
        assert_eq!(t2.replacen("max_size_mib: 2048 #", "max_size_mib: 0 #", 1), t);
        let mode = e.iter().find(|e| e.path.join(".") == "privacy.xray.mode").unwrap();
        assert!(edit(Format::Yaml, t, mode, &Val::Text("off".into())).unwrap().contains("    mode: \"off\" # [restart]"), "its quotes stay");
    }

    /// Made-up files: what is read, what is left out, what is broken.
    #[test]
    fn yaml_what_is_left_out() {
        let t = "%YAML 1.2\n---\n# Top\na: 1 # one\n\"b c\": 'it''s'\nplain: some words\nnested:\n  deep:\n    x: -2.5e3\n  y: hello # a # in a comment\nhash: \"a # b\"\nlist:\n- one\n- two: 2\n  three: 3\nflow: [1, 2,\n  3]\nmap: {k: v}\nblock: |\n  text: not a key\n  more\nfolded: >-\n  x\nanchor: &base\n  inner: 1\nalias: *base\nold: yes\nnone: null\nhex: 0x1F\nlong: first line\n  goes on: here\nlast: true\n";
        let e = parse(Format::Yaml, t).unwrap();
        assert_eq!(keys(&e), ["a", "b c", "plain", "nested.deep.x", "nested.y", "hash", "last"]);
        assert_eq!(e[0].note, "Top one");
        assert_eq!((val(&e, "b c"), val(&e, "plain"), val(&e, "hash")), (Some(Val::Text("it's".into())), Some(Val::Text("some words".into())), Some(Val::Text("a # b".into()))));
        assert_eq!(val(&e, "nested.y"), Some(Val::Text("hello".into())));
        // Texts keep their kind of quotes; a plain one stays plain while it can.
        let q = edit(Format::Yaml, t, &e[1], &Val::Text("don't".into())).unwrap();
        assert!(q.contains("\"b c\": 'don''t'\n"));
        let p = edit(Format::Yaml, t, &e[2], &Val::Text("other words".into())).unwrap();
        assert!(p.contains("plain: other words\n"));
        let p = edit(Format::Yaml, t, &e[2], &Val::Text("yes".into())).unwrap();
        assert!(p.contains("plain: \"yes\"\n"), "a word YAML 1.1 reads as a switch gets quotes");
        let p = edit(Format::Yaml, t, &e[2], &Val::Text("a: b".into())).unwrap();
        assert!(p.contains("plain: \"a: b\"\n"));
        assert!(edit(Format::Yaml, t, &e[0], &Val::Num("lots".into())).is_none(), "not a number");
        // Tabs in the indentation, or a second document: nothing to change.
        assert!(parse(Format::Yaml, "a:\n\tb: 1\n").unwrap().is_empty());
        assert!(parse(Format::Yaml, "a: 1\n---\nb: 2\n").unwrap().is_empty());
        // Broken: a line at the left edge that is no key, a quoted key not closed.
        assert_eq!(parse(Format::Yaml, "a: 1\nnonsense\n").unwrap_err(), Broken { line: 2, what: Why::Colon });
        assert_eq!(parse(Format::Yaml, "\"a: 1\n").unwrap_err().what, Why::Quote);
        assert!(parse(Format::Yaml, "").unwrap().is_empty());
        assert!(parse(Format::Yaml, "{a: 1,\n b: 2}\n").unwrap().is_empty(), "a file all in braces is left out");
        let bom = "\u{feff}a: 1\n";
        let e = parse(Format::Yaml, bom).unwrap();
        assert_eq!((keys(&e), edit(Format::Yaml, bom, &e[0], &Val::Num("2".into())).as_deref()), (vec!["a".to_string()], Some("\u{feff}a: 2\n")));
        assert_eq!(format_of(Path::new("config/vss-server-config.yaml")), Some(Format::Yaml));
    }
}
