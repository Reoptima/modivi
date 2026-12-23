//! TOML: checked by the `toml` library, the values and their places read line by line.

use super::text::{Code, bare, line_of, lines_at, switch};
use super::{Broken, Entry, Val, Why};

/// TOML's pieces for their colours: `#` notes, `[part]` heads, basic, literal and long strings, a name before `=`.
pub(super) const TOML: Code = Code { notes: &["#"], quotes: b"\"'", keys: b"=", long: true, literal: true, heads: true };

/// TOML: checked by the `toml` library (the program has it anyway); the values and their places by reading line
/// by line. Inside `[[lists of tables]]` nothing is offered for change.
pub(super) fn entries(text: &str) -> Result<Vec<Entry>, Broken> {
    if text.parse::<::toml::Table>().is_err() {
        let quoted = quoted(text);
        if let Err(e) = quoted.parse::<::toml::Table>() {
            let at = e.span().map_or(0, |s| s.start);
            return Err(Broken { line: line_of(&quoted, at), what: Why::Odd });
        }
    }
    let mut out = Vec::new();
    let (mut section, mut in_list, mut note) = (Vec::<String>::new(), false, Vec::<String>::new());
    let mut past = 0; // where the last value ends: one over several lines (a list, a long string) takes them
    for (_, start, body) in lines_at(text) {
        if start < past {
            continue;
        }
        let line = body.trim();
        if line.is_empty() {
            note.clear();
            continue;
        }
        if let Some(c) = line.strip_prefix('#') {
            note.push(c.trim().to_string());
            continue;
        }
        if line.starts_with("[[") {
            in_list = true;
            note.clear();
            continue;
        }
        if let Some(name) = line.strip_prefix('[') {
            in_list = false;
            section = key(name.split(']').next().unwrap_or(""));
            note.clear();
            continue;
        }
        let Some(eq) = eq(line) else { continue };
        let key = key(&line[..eq]);
        let lead = body.len() - body.trim_start().len();
        let vstart = start + lead + eq + 1 + (line[eq + 1..].len() - line[eq + 1..].trim_start().len());
        let (val, len) = value(&text[vstart..]);
        past = vstart + len;
        if let (Some(val), false) = (val, in_list) {
            let mut path = section.clone();
            path.extend(key);
            out.push(Entry { path, val, span: (vstart, vstart + len), note: note.join(" ") });
        }
        note.clear();
    }
    Ok(out)
}

/// The text with the words of its one-line lists in quotes: Balm writes and reads lists of ids without them
/// («[minecraft:dirt, minecraft:diamond]»).
fn quoted(text: &str) -> String {
    let line = |line: &str| {
        let at = eq(line).filter(|_| !line.trim_start().starts_with('#'))? + 1;
        let list = line[at..].trim().strip_prefix('[')?.strip_suffix(']')?;
        let words = list.split(',').map(|w| if bare(w.trim()) { format!("\"{}\"", w.trim()) } else { w.into() }).collect::<Vec<_>>().join(",");
        Some(format!("{} [{words}]\n", &line[..at]))
    };
    text.split_inclusive('\n').map(|l| line(l).unwrap_or_else(|| l.into())).collect()
}

/// Where the `=` of a `key = value` line is (not one inside a quoted key).
fn eq(line: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in line.char_indices() {
        match (c, quote) {
            ('"' | '\'', None) => quote = Some(c),
            (q, Some(open)) if q == open => quote = None,
            ('=', None) => return Some(i),
            _ => {}
        }
    }
    None
}

/// `a."b.c".d` -> ["a", "b.c", "d"].
fn key(key: &str) -> Vec<String> {
    let (mut out, mut cur, mut quote) = (Vec::new(), String::new(), None);
    for c in key.trim().chars() {
        match (c, quote) {
            ('"' | '\'', None) => quote = Some(c),
            (q, Some(open)) if q == open => quote = None,
            ('.', None) => out.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(c),
        }
    }
    out.push(cur.trim().to_string());
    out
}

/// The value at the start of `rest`, and how many bytes it takes. Lists, tables and long strings: None, with
/// their length all the same.
fn value(rest: &str) -> (Option<Val>, usize) {
    let b = rest.as_bytes();
    if rest.starts_with("\"\"\"") || rest.starts_with("'''") {
        let close = &rest[..3];
        let len = rest[3..].find(close).map_or(rest.len(), |p| p + 6);
        return (None, len);
    }
    match b.first() {
        Some(q @ (b'"' | b'\'')) => {
            let mut i = 1;
            while i < b.len() && b[i] != *q && b[i] != b'\n' {
                i += if *q == b'"' && b[i] == b'\\' { 2 } else { 1 };
            }
            let len = (i + 1).min(b.len());
            let val = if *q == b'"' { serde_json::from_str::<String>(&rest[..len]).ok() } else { Some(rest[1..len - 1].to_string()) };
            (val.map(Val::Text), len)
        }
        Some(b'[' | b'{') => {
            let (mut depth, mut i, mut quote) = (0i32, 0, None);
            while i < b.len() {
                match (b[i], quote) {
                    (b'"' | b'\'', None) => quote = Some(b[i]),
                    (b'\\', Some(b'"')) => i += 1,
                    (q, Some(open)) if q == open => quote = None,
                    (b'#', None) => {
                        while i < b.len() && b[i] != b'\n' {
                            i += 1;
                        }
                        continue;
                    }
                    (b'[' | b'{', None) => depth += 1,
                    (b']' | b'}', None) => {
                        depth -= 1;
                        if depth == 0 {
                            return (None, i + 1);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            (None, b.len())
        }
        _ => {
            let len = rest.find(['#', '\n', '\r']).unwrap_or(rest.len());
            let word = rest[..len].trim_end();
            let number = word.replace('_', "").parse::<f64>().is_ok() || matches!(word.trim_start_matches(['+', '-']), "inf" | "nan");
            // Else dates and the like.
            (switch(word).or_else(|| number.then(|| Val::Num(word.to_string()))), word.len())
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::config::tests::*;
    use crate::game::config::*;

    #[test]
    fn toml_with_sections_and_hints() {
        let t = "#Render inventory contents of an anvil.\n#Default Value: true\nrender_anvil_contents = true\n\n[client]\n\t#Range: 0 ~ 100\n\tsize = 16 # inline\n\tmode = \"FAST\"\n\tlist = [\n\t  \"a\", # one\n\t  \"b\",\n\t]\n\tafter = 'lit'\n\"a.b\".c = 1.5\n[[many]]\nx = 1\n";
        let e = parse(Format::Toml, t).unwrap();
        assert_eq!(keys(&e), ["render_anvil_contents", "client.size", "client.mode", "client.after", "client.a.b.c"]);
        let h = hints(&e[0].note);
        assert_eq!((h.default.as_deref(), h.about.as_str()), (Some("true"), "Render inventory contents of an anvil."));
        assert_eq!(hints(&e[1].note).range, Some((0.0, 100.0)));
        let t2 = edit(Format::Toml, t, &e[1], &Val::Num("32".into())).unwrap();
        assert!(t2.contains("\tsize = 32 # inline\n"));
        let t3 = edit(Format::Toml, &t2, &parse(Format::Toml, &t2).unwrap()[2], &Val::Text("SAFE".into())).unwrap();
        assert!(t3.contains("mode = \"SAFE\""));
        assert_eq!(parse(Format::Toml, "a = \nb = 2\n").unwrap_err().line, 1);
    }

    /// Balm's own reader takes lists of ids without quotes, and that is how it writes them: such a file is not broken, and
    /// its other settings can be changed. One that is broken elsewhere is still told, by its line.
    #[test]
    fn lists_without_quotes() {
        let t = "# Ids\nitems = [minecraft:dirt, minecraft:diamond]\nplain = [true, 1, \"a, b\"]\nsize = 3\n";
        assert_eq!(keys(&parse(Format::Toml, t).unwrap()), ["size"]);
        for (text, line) in [("items = [minecraft:dirt]\nsize = \n", 2), ("size = 3\nitems = [minecraft:dirt\n", 2), ("mode = fast\n", 1)] {
            assert_eq!(parse(Format::Toml, text).unwrap_err().line, line, "{text}");
        }
    }

    /// A file that begins with a BOM (the `toml` library takes it): its first note and name are read without it, and a
    /// change keeps it.
    #[test]
    fn toml_with_a_bom() {
        let t = "\u{feff}# Shows the fog\nfog = true\n";
        let e = parse(Format::Toml, t).unwrap();
        assert_eq!((keys(&e), e[0].note.as_str()), (vec!["fog".to_string()], "Shows the fog"));
        assert_eq!(edit(Format::Toml, t, &e[0], &Val::Bool(false)).as_deref(), Some("\u{feff}# Shows the fog\nfog = false\n"));
    }
}
