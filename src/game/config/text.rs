//! What the readers of the formats share: lines with their places, notes, brackets, plain values, and the pieces of
//! a text for its colours.

use super::{Part, Val};
use std::ops::Range;

/// The line `at` is on, from 1.
pub(super) fn line_of(text: &str, at: usize) -> usize {
    text[..at.min(text.len())].bytes().filter(|&b| b == b'\n').count() + 1
}

/// The lines of a file, each with where its text starts (a BOM passed over) and its text without the line break.
pub(super) fn lines_at(text: &str) -> impl Iterator<Item = (usize, usize, &str)> {
    let mut at = 0;
    text.split_inclusive('\n').enumerate().map(move |(n, raw)| {
        let start = at;
        at += raw.len();
        let body = raw.trim_end_matches(['\n', '\r']);
        match body.strip_prefix('\u{feff}').filter(|_| n == 0) {
            Some(b) => (n, start + 3, b),
            None => (n, start, body),
        }
    })
}

/// A word some mods' files have in a list without quotes, and their readers take for a text: an id, a mod's name.
pub(super) fn bare(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_alphabetic())
        && !["true", "false", "inf", "nan"].contains(&word)
        && word.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':' | '/'))
}

/// A note line's words: after `#`, `//`, `;` or `!` (each kind of file says which it has). None: not a note.
pub(super) fn note_of<'a>(line: &'a str, marks: &[&str]) -> Option<&'a str> {
    marks.iter().find_map(|m| line.strip_prefix(m)).map(|c| c.trim_start_matches(['#', '/', ';', '!']).trim())
}

/// How many brackets a `[…]`/`{…}` piece opens and does not close (quotes and a comment passed over).
pub(super) fn brackets(s: &str) -> i32 {
    let (mut depth, mut quote, mut prev, mut escaped) = (0, None, ' ', false);
    for c in s.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match (c, quote) {
            ('\\', Some('"')) => escaped = true,
            ('"' | '\'', None) => quote = Some(c),
            (q, Some(open)) if q == open => quote = None,
            ('#', None) if prev == ' ' => break,
            ('[' | '{', None) => depth += 1,
            (']' | '}', None) => depth -= 1,
            _ => {}
        }
        prev = c;
    }
    depth
}

/// `true` or `false`.
pub(super) fn switch(v: &str) -> Option<Val> {
    match v {
        "true" => Some(Val::Bool(true)),
        "false" => Some(Val::Bool(false)),
        _ => None,
    }
}

/// A plain decimal number as YAML and the `key = value` readers take one: digits or a point after a sign, nothing
/// endless.
pub(super) fn decimal(v: &str) -> bool {
    v.trim_start_matches(['-', '+']).starts_with(|c: char| c.is_ascii_digit() || c == '.') && v.parse::<f64>().is_ok_and(f64::is_finite)
}

/// A text written plain when the old one was not in double quotes and `plain` (it reads back the same so), else in
/// double quotes: a JSON string is a YAML and a HOCON one too.
pub(super) fn plain_or_quoted(old: &str, s: &str, plain: bool) -> Option<String> {
    if !old.starts_with('"') && s.trim() == s && plain { Some(s.to_string()) } else { serde_json::to_string(s).ok() }
}

/// How a format read piece by piece (JSON, SNBT, TOML, HOCON) writes its notes, texts and names.
pub(super) struct Code {
    pub notes: &'static [&'static str], // what begins a note to the end of the line; "/*" one to its "*/"
    pub quotes: &'static [u8],          // what a text is in
    pub keys: &'static [u8],            // what follows a name: ':', '=', or the '{' of a part
    pub long: bool,                     // `"""` begins a text of many lines
    pub literal: bool,                  // a text in single quotes takes no `\` (TOML's literal strings)
    pub heads: bool,                    // `[part]` at the start of a line, outside brackets
}

/// The pieces of a text in such a format that are not plain, in order. Forgiving: a half-typed file is coloured as
/// far as it goes.
pub(super) fn code(text: &str, c: &Code) -> Vec<(Range<usize>, Part)> {
    let b = text.as_bytes();
    let line_end = |i: usize| text[i..].find('\n').map_or(b.len(), |k| i + k);
    let word_end = |mut i: usize| {
        while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'-' | b'+' | b'.' | b'$') || b[i] >= 0x80) {
            i += 1;
        }
        i
    };
    let is_key = |mut i: usize| {
        while i < b.len() && matches!(b[i], b' ' | b'\t') {
            i += 1;
        }
        b.get(i).is_some_and(|k| c.keys.contains(k))
    };
    let (mut out, mut i, mut depth, mut fresh) = (Vec::new(), 0, 0i32, true); // fresh: only blanks so far on the line
    while i < b.len() {
        let start = i;
        let note = c.notes.iter().find(|m| m.as_bytes()[0] == b[i] && text[i..].starts_with(**m));
        let part = match b[i] {
            b'\n' => {
                i += 1;
                fresh = true;
                continue;
            }
            b' ' | b'\t' | b'\r' => {
                i += 1;
                continue;
            }
            _ if note.is_some() => {
                i = if note == Some(&"/*") { text[i + 2..].find("*/").map_or(b.len(), |k| i + 2 + k + 2) } else { line_end(i) };
                Part::Note
            }
            q if c.quotes.contains(&q) => {
                i = string_end(text, i, q, c.long, !(c.literal && q == b'\''));
                if is_key(i) { Part::Key } else { Part::Text }
            }
            b'[' if c.heads && fresh && depth == 0 => {
                i = text[i..line_end(i)].rfind(']').map_or(line_end(i), |k| i + k + 1);
                Part::Head
            }
            m @ (b'{' | b'}' | b'[' | b']' | b',' | b':' | b'=') => {
                depth += match m {
                    b'{' | b'[' => 1,
                    b'}' | b']' => -1,
                    _ => 0,
                };
                i += 1;
                Part::Mark
            }
            d if d.is_ascii_digit() || matches!(d, b'-' | b'+' | b'.') => {
                i = word_end(i + 1);
                Part::Num
            }
            w if w.is_ascii_alphabetic() || matches!(w, b'_' | b'$') || w >= 0x80 => {
                i = word_end(i + 1);
                match &text[start..i] {
                    "true" | "false" | "null" | "Infinity" | "NaN" | "inf" | "nan" => Part::Word,
                    _ if is_key(i) => Part::Key,
                    _ => Part::Plain,
                }
            }
            _ => {
                i += text[i..].chars().next().map_or(1, char::len_utf8);
                Part::Plain
            }
        };
        fresh = false;
        if part != Part::Plain {
            out.push((start..i, part));
        }
    }
    out
}

/// Where a string that opens at `i` ends: after its closing quote, or at the end of the line if it has none.
/// `long`: `"""` begins a text of many lines; `escapes`: `\` takes the next letter.
fn string_end(text: &str, i: usize, q: u8, long: bool, escapes: bool) -> usize {
    let b = text.as_bytes();
    let triple = if q == b'"' { "\"\"\"" } else { "'''" };
    if long && text[i..].starts_with(triple) {
        return text[i + 3..].find(triple).map_or(b.len(), |k| i + 3 + k + 3);
    }
    let mut j = i + 1;
    while j < b.len() {
        match b[j] {
            b'\\' if escapes => j += 2,
            q2 if q2 == q => return j + 1,
            b'\n' => return j,
            _ => j += 1,
        }
    }
    b.len()
}
