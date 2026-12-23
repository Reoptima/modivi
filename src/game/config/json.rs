//! JSON and JSON5 (comments, trailing commas, bare keys, single quotes), and FTB's SNBT, which is read the same way.

use super::text::{Code, bare, line_of};
use super::{Broken, Entry, Val, Why};

/// JSON5's pieces for their colours: `//` and `/* */` notes, texts in either quotes, a name before `:`.
pub(super) const JSON: Code = Code { notes: &["//", "/*"], quotes: b"\"'", keys: b":", long: false, literal: false, heads: false };
/// SNBT's: `#` notes.
pub(super) const SNBT: Code = Code { notes: &["#"], quotes: b"\"'", keys: b":", long: false, literal: false, heads: false };

pub(crate) struct Json<'a> {
    s: &'a [u8],
    text: &'a str,
    pub(super) at: usize,
    note: String, // the last comment read, for the next key
    pub(super) out: Vec<Entry>,
    snbt: bool, // FTB's kind: `#` notes, `0.5d`, `[I; 1, 2]`, a line break in place of a comma
    broke: Option<usize>, // where the first line break inside a text in quotes is
}

impl<'a> Json<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Json { s: text.as_bytes(), text, at: 0, note: String::new(), out: Vec::new(), snbt: false, broke: None }
    }

    pub(super) fn snbt(text: &'a str) -> Self {
        Json { snbt: true, ..Json::new(text) }
    }

    /// Whether what ends at `end` is parted from what comes now: a comma, or in SNBT a line break.
    fn parted(&self, end: usize) -> bool {
        self.snbt && self.text[end..self.at].contains('\n')
    }

    fn fail<T>(&self, what: Why) -> Result<T, Broken> {
        Err(Broken { line: line_of(self.text, self.at), what })
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.at).copied()
    }

    /// Skips blanks and comments; the comments are kept as the note for what comes next.
    fn blank(&mut self) -> Result<(), Broken> {
        let mut note = Vec::new();
        loop {
            match (self.peek(), self.s.get(self.at + 1)) {
                (Some(b' ' | b'\t' | b'\r' | b'\n'), _) => self.at += 1,
                (Some(b'\xEF'), _) if self.s[self.at..].starts_with(b"\xEF\xBB\xBF") => self.at += 3,
                (Some(b'/'), Some(b'/')) => {
                    let end = self.s[self.at..].iter().position(|&b| b == b'\n').map_or(self.s.len(), |p| self.at + p);
                    note.push(self.text[self.at + 2..end].trim().to_string());
                    self.at = end;
                }
                (Some(b'#'), _) if self.snbt => {
                    let end = self.s[self.at..].iter().position(|&b| b == b'\n').map_or(self.s.len(), |p| self.at + p);
                    note.push(self.text[self.at + 1..end].trim().to_string());
                    self.at = end;
                }
                (Some(b'/'), Some(b'*')) => {
                    let Some(p) = self.text[self.at + 2..].find("*/") else { return self.fail(Why::Comment) };
                    note.push(self.text[self.at + 2..self.at + 2 + p].lines().map(|l| l.trim().trim_start_matches('*').trim()).collect::<Vec<_>>().join(" ").trim().to_string());
                    self.at += p + 4;
                }
                _ => break,
            }
        }
        if !note.is_empty() {
            self.note = note.join(" ");
        }
        Ok(())
    }

    pub(crate) fn document(mut self) -> Result<Vec<Entry>, Broken> {
        // A line break in a text is read, as the mods' reader (Gson) does. When the rest then makes no sense, it was a
        // text not closed.
        self.whole().map_err(|b| self.broke.map_or(b, |at| Broken { line: line_of(self.text, at), what: Why::Quote }))?;
        Ok(self.out)
    }

    fn whole(&mut self) -> Result<(), Broken> {
        self.blank()?;
        if self.peek().is_none() {
            return self.fail(Why::Empty);
        }
        self.value(&mut Vec::new())?;
        self.blank()?;
        if self.peek().is_some() {
            return self.fail(Why::Extra);
        }
        Ok(())
    }

    pub(super) fn value(&mut self, path: &mut Vec<String>) -> Result<(), Broken> {
        let start = self.at;
        let note = std::mem::take(&mut self.note);
        let mut end = None; // a number's own end, before an SNBT kind letter (which stays as it is)
        let val = match self.peek() {
            Some(b'{') => return self.object(path),
            Some(b'[') => return self.array(path),
            Some(q @ (b'"' | b'\'')) => {
                let text = self.string(q)?;
                (!self.text[start..self.at].contains('\n')).then_some(Val::Text(text))
            }
            Some(b't') if self.s[self.at..].starts_with(b"true") => {
                self.at += 4;
                Some(Val::Bool(true))
            }
            Some(b'f') if self.s[self.at..].starts_with(b"false") => {
                self.at += 5;
                Some(Val::Bool(false))
            }
            Some(b'n') if self.s[self.at..].starts_with(b"null") => {
                self.at += 4;
                None
            }
            Some(b'-' | b'+' | b'.' | b'0'..=b'9' | b'I' | b'N') => {
                let (n, e) = self.number()?;
                end = Some(e);
                Some(Val::Num(n))
            }
            None => return self.fail(Why::Cut),
            _ => return self.fail(Why::Odd),
        };
        if let (Some(val), false) = (val, path.is_empty()) {
            self.out.push(Entry { path: path.clone(), val, span: (start, end.unwrap_or(self.at)), note });
        }
        Ok(())
    }

    fn object(&mut self, path: &mut Vec<String>) -> Result<(), Broken> {
        self.at += 1;
        loop {
            self.blank()?;
            match self.peek() {
                Some(b'}') => {
                    self.at += 1;
                    return Ok(());
                }
                None => return self.fail(Why::Cut),
                _ => {}
            }
            let key = match self.peek() {
                Some(q @ (b'"' | b'\'')) => self.string(q)?,
                Some(c) if c.is_ascii_alphanumeric() || c == b'_' || c == b'$' => {
                    let start = self.at;
                    let snbt = self.snbt;
                    while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c == b'-' || (snbt && matches!(c, b'.' | b'+'))) {
                        self.at += 1;
                    }
                    self.text[start..self.at].to_string()
                }
                _ => return self.fail(Why::Odd),
            };
            let note = std::mem::take(&mut self.note);
            self.blank()?;
            if self.peek() != Some(b':') {
                return self.fail(Why::Colon);
            }
            self.at += 1;
            self.blank()?;
            if self.note.is_empty() {
                self.note = note;
            }
            path.push(key);
            self.value(path)?;
            path.pop();
            // A missing comma is told at the end of the line that wants it, not at the next one.
            let end = self.at;
            self.blank()?;
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {}
                None => return self.fail(Why::Cut),
                _ if self.parted(end) => {}
                _ => return Err(Broken { line: line_of(self.text, end), what: Why::Comma }),
            }
        }
    }

    /// Lists are read through but not offered for change.
    fn array(&mut self, path: &[String]) -> Result<(), Broken> {
        self.at += 1;
        // SNBT's lists of one kind of number: `[I; 1, 2]`.
        if self.snbt && matches!(self.s.get(self.at..self.at + 2), Some([b'B' | b'I' | b'L', b';'])) {
            self.at += 2;
        }
        let mut items = Json { s: self.s, text: self.text, at: self.at, note: String::new(), out: Vec::new(), snbt: self.snbt, broke: self.broke };
        loop {
            items.blank()?;
            match items.peek() {
                Some(b']') => {
                    self.at = items.at + 1;
                    return Ok(());
                }
                None => return items.fail(Why::Cut),
                _ => {}
            }
            if !items.word() {
                let read = items.value(&mut path.to_vec());
                self.broke = items.broke;
                read?;
            }
            let end = items.at;
            items.blank()?;
            match items.peek() {
                Some(b',') => items.at += 1,
                Some(b']') => {}
                None => return items.fail(Why::Cut),
                _ if items.parted(end) => {}
                _ => return Err(Broken { line: line_of(self.text, end), what: Why::Comma }),
            }
        }
    }

    /// Steps over a word of a list without quotes («[essential]»): Gson takes it for a text.
    fn word(&mut self) -> bool {
        let rest = &self.text[self.at..];
        let word = rest[..rest.find([',', ']', '\n']).unwrap_or(rest.len())].trim_end();
        let plain = !self.snbt && bare(word);
        if plain {
            self.at += word.len();
        }
        plain
    }

    fn string(&mut self, q: u8) -> Result<String, Broken> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let Some(c) = self.peek() else { return self.fail(Why::Quote) };
            match c {
                b'\n' => {
                    if self.snbt {
                        return self.fail(Why::Quote);
                    }
                    self.broke.get_or_insert(self.at);
                    out.push('\n');
                    self.at += 1;
                }
                b'\\' => {
                    let e = self.s.get(self.at + 1).copied();
                    self.at += 2;
                    match e {
                        Some(b'n') => out.push('\n'),
                        Some(b't') => out.push('\t'),
                        Some(b'r') => out.push('\r'),
                        Some(b'b') => out.push('\u{8}'),
                        Some(b'f') => out.push('\u{c}'),
                        Some(b'u') => {
                            let hex = self.text.get(self.at..self.at + 4).unwrap_or("");
                            let Ok(n) = u32::from_str_radix(hex, 16) else { return self.fail(Why::Odd) };
                            out.push(char::from_u32(n).unwrap_or('\u{fffd}'));
                            self.at += 4;
                        }
                        Some(b'\n') => {}
                        // Any other letter stands for itself (JSON5), and may take more than one byte.
                        Some(_) => {
                            let ch = self.text[self.at - 1..].chars().next().unwrap_or(' ');
                            out.push(ch);
                            self.at += ch.len_utf8() - 1;
                        }
                        None => return self.fail(Why::Quote),
                    }
                }
                _ if c == q => {
                    self.at += 1;
                    return Ok(out);
                }
                _ => {
                    let ch = self.text[self.at..].chars().next().unwrap_or(' ');
                    out.push(ch);
                    self.at += ch.len_utf8();
                }
            }
        }
    }

    /// A number as written, and where it ends: before its kind letter (`0.5d`, SNBT's `5L`), which a change keeps.
    fn number(&mut self) -> Result<(String, usize), Broken> {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.')) {
            self.at += 1;
        }
        let mut n = &self.text[start..self.at];
        if self.snbt || n.ends_with(['d', 'D', 'f', 'F']) && !n.contains(['x', 'X']) {
            n = unsuffixed(n); // Java reads `0.5d` too
        }
        let plain = n.trim_start_matches(['+', '-']);
        let ok = plain.parse::<f64>().is_ok() || plain == "Infinity" || plain == "NaN" || (plain.starts_with("0x") && u64::from_str_radix(&plain[2..], 16).is_ok());
        if !ok {
            self.at = start;
            return self.fail(Why::Odd);
        }
        Ok((n.to_string(), start + n.len()))
    }
}

/// A text written in SNBT. FTB's reader is its own: only a text that needs no escapes, in the old one's quotes.
pub(super) fn snbt_text(old: &str, s: &str) -> Option<String> {
    let q = if old.starts_with('\'') { '\'' } else { '"' };
    (!s.contains([q, '\\']) && !s.chars().any(char::is_control)).then(|| format!("{q}{s}{q}"))
}

/// An SNBT number without its kind letter: "0.5d" -> "0.5", "5L" -> "5"; anything else as it is.
pub(super) fn unsuffixed(n: &str) -> &str {
    match n.strip_suffix(['b', 'B', 's', 'S', 'l', 'L', 'f', 'F', 'd', 'D']) {
        Some(m) if m.parse::<f64>().is_ok() && m.ends_with(|c: char| c.is_ascii_digit() || c == '.') => m,
        _ => n,
    }
}

#[cfg(test)]
mod tests {
    use crate::game::config::tests::*;
    use crate::game::config::*;

    /// A backslash before a letter of more than one byte (JSON5 lets any letter stand for itself) used to leave the
    /// reader in the middle of that letter, and Modivi closed at once: a mod's settings file or language file with
    /// `"\ж"` in it shut it at every start, while the folder was checked. 100 000 random texts of every format went
    /// through after the fix.
    #[test]
    fn a_backslash_before_any_letter() {
        for (f, t) in [(Format::Json, "{\"a\": \"\\ж\\é\\😀x\"}"), (Format::Snbt, "{a: \"\\ж\"}")] {
            let e = parse(f, t).unwrap();
            assert!(matches!(&e[0].val, Val::Text(v) if v.starts_with('ж')), "{f:?}: {:?}", e[0].val);
        }
        assert_eq!(crate::game::jar::lang_map("{\"k\": \"\\«x\\»\", // a note\n}".as_bytes())["k"], "«x»");
    }

    #[test]
    fn json5_with_comments() {
        let t = "{\n\t// If true, shows the hunger\n\t\"showFood\": true,\n\t/* alpha */ maxAlpha: 0.65,\n\tname: 'Steve',\n\t\"list\": [1, 2, {\"x\": 1}],\n\tnested: { deep: { on: false, }, },\n}\n";
        let e = parse(Format::Json, t).unwrap();
        assert_eq!(keys(&e), ["showFood", "maxAlpha", "name", "nested.deep.on"]);
        assert_eq!(e[0].val, Val::Bool(true));
        assert_eq!(e[0].note, "If true, shows the hunger");
        assert_eq!(e[1].note, "alpha");
        assert_eq!(e[2].val, Val::Text("Steve".into()));
        // A change touches only the value: the comments stay.
        let t2 = edit(Format::Json, t, &e[0], &Val::Bool(false)).unwrap();
        assert!(t2.contains("// If true, shows the hunger\n\t\"showFood\": false,"));
        let t3 = edit(Format::Json, &t2, &parse(Format::Json, &t2).unwrap()[1], &Val::Num("0.9".into())).unwrap();
        assert!(t3.contains("maxAlpha: 0.9,"));
        let t4 = edit(Format::Json, &t3, &parse(Format::Json, &t3).unwrap()[2], &Val::Text("Al \"x\"".into())).unwrap();
        assert!(t4.contains("name: \"Al \\\"x\\\"\","));
        assert!(edit(Format::Json, t, &e[1], &Val::Num("lots".into())).is_none(), "not a number");
    }

    #[test]
    fn broken_json_says_where() {
        assert_eq!(parse(Format::Json, "{\n  \"a\": true,\n  \"b\": \n}").unwrap_err().line, 4);
        assert_eq!(parse(Format::Json, "{\n  \"a\": tru\n}").unwrap_err().line, 2);
        let comma = parse(Format::Json, "{\n  \"a\": 1\n  \"b\": 2\n}").unwrap_err();
        assert_eq!((comma.line, comma.what), (2, Why::Comma), "the line that wants the comma");
        assert!(parse(Format::Json, "").is_err(), "empty");
        assert!(parse(Format::Json, "{\"a\": 1").is_err(), "cut short");
        assert!(parse(Format::Json, "\u{feff}{\"a\": [1,2,],}").is_ok(), "a BOM and trailing commas are fine");
    }

    /// What Gson, the reader most mods have, takes though JSON does not: words of a list without quotes (Mod Menu), a line
    /// break inside a text, `0.02d`. When the rest does not fit, the line where the quote was left open is told.
    #[test]
    fn as_gson_reads() {
        let t = "{\n  \"hidden\": [essential, \"a\"],\n  \"text\": \"one\ntwo\",\n  \"chance\": 0.02d,\n  \"on\": true\n}";
        let e = parse(Format::Json, t).unwrap();
        assert_eq!(keys(&e), ["chance", "on"], "a text of several lines is left as it is");
        assert_eq!(edit(Format::Json, t, &e[0], &Val::Num("0.5".into())).unwrap(), t.replace("0.02d", "0.5d"));
        for (text, line, what) in [
            ("{\n \"a\": \"one,\n \"b\": \"two\"\n}", 2, Why::Quote),
            ("{\n \"a\": [\"one],\n \"b\": 2\n}", 2, Why::Quote),
            ("{\n \"a\": 1.2.3\n}", 2, Why::Odd),
            ("{\n \"a\": [b c]\n}", 2, Why::Odd),
        ] {
            let b = parse(Format::Json, text).unwrap_err();
            assert_eq!((b.line, b.what), (line, what), "{text}");
        }
    }

    /// FTB's SNBT: notes, kinds in last letters kept by a change, no commas between lines, lists of one kind of number;
    /// hints from "Default: … | Range: …" and "Valid values:".
    #[test]
    fn ftb_snbt() {
        let t = &lf(include_str!("../../../data/test/made-up-ftb.snbt"));
        let e = parse(Format::Snbt, t).unwrap();
        assert_eq!(keys(&e), ["show_names", "frame_style", "gates.reach", "gates.cooldown_ticks", "gates.max_per_team", "gates.odd name"]);
        assert_eq!((at(&e, "gates.reach").val.clone(), at(&e, "gates.max_per_team").val.clone()), (Val::Num("1.25".into()), Val::Num("3".into())));
        let h = hints(&at(&e, "gates.reach").note);
        assert_eq!((h.range, h.default.as_deref(), h.about.as_str()), (Some((0.0, 4.0)), Some("0.5"), "How far a gate reaches"));
        let h = hints(&at(&e, "gates.cooldown_ticks").note);
        assert_eq!((h.range, h.default.as_deref()), (Some((1.0, 600.0)), Some("20")));
        assert_eq!(hints(&at(&e, "gates.max_per_team").note).range, None, "no end: no slider");
        let h = hints(&at(&e, "frame_style").note);
        assert_eq!((h.allowed, h.default.as_deref()), (vec!["plain".to_string(), "fancy".into(), "none".into()], Some("plain")));
        same_back(Format::Snbt, t, &e);
        assert!(edit(Format::Snbt, t, at(&e, "gates.reach"), &Val::Num("2.5".into())).unwrap().contains("\t\treach: 2.5d\n"));
        assert!(edit(Format::Snbt, t, at(&e, "gates.max_per_team"), &Val::Num("5".into())).unwrap().contains("max_per_team: 5L\n"));
        assert!(edit(Format::Snbt, t, at(&e, "frame_style"), &Val::Text("fancy".into())).unwrap().contains("frame_style: \"fancy\"\n"));
        assert!(edit(Format::Snbt, t, at(&e, "gates.odd name"), &Val::Text("x".into())).unwrap().contains("'odd name': 'x'\n"));
        assert!(edit(Format::Snbt, t, at(&e, "frame_style"), &Val::Text("say \"hi\"".into())).is_none(), "no escapes");
        assert!(parse(Format::Snbt, "{\n\ta: 1 b: 2\n}").is_err(), "two on one line want a comma");
    }
}
