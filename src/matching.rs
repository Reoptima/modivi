//! How words typed into a search box find things: the search over everything (Ctrl+K), the lists' and the
//! settings' search boxes, the search of a world's window. Every word typed must be there, in any order — whole, as
//! the beginning of a word, inside a longer one, or with a slip (a letter wrong, missing, extra, or two swapped).
//! Words typed with the other keyboard layout on ("ыщвшгь" for "sodium") are understood too. The world's search and Ctrl+K
//! also take filters as JEI, REI and EMI do (`Ask`): `@mod`, `-word`, `"a phrase"`, `|`.

/// Words typed, made ready: each once, eight at most, and all of them in a row (for a name that begins so).
#[derive(Default)]
pub struct Query {
    toks: Vec<Tok>,
    phrase: String,
}

impl Query {
    pub fn new(q: &str) -> Query {
        let toks = tokens(q);
        let phrase = toks.iter().map(|t| t.s.as_str()).collect::<Vec<_>>().join(" ");
        Query { toks, phrase }
    }

    pub fn is_empty(&self) -> bool {
        self.toks.is_empty()
    }

    pub fn toks(&self) -> &[Tok] {
        &self.toks
    }

    /// The words, made plain: for lighting them up where they are found.
    pub fn words(&self) -> Vec<String> {
        self.toks.iter().map(|t| t.s.clone()).collect()
    }

    /// Whether every word is in `folded` (made ready with `fold`). Nothing typed fits everything.
    pub fn fits(&self, folded: &str) -> bool {
        self.toks.iter().all(|t| t.fits(folded))
    }

    /// How well something fits: how many of the words it has, how many of those are its own (not only in the last
    /// `context` fields, such as the mod a setting belongs to), and a score. `fields` are folded, `[0]` its name.
    pub fn rate(&self, fields: &[(f32, &str)], context: usize) -> (usize, usize, f32) {
        rate(&self.toks, &self.phrase, fields, context)
    }
}

/// The words typed; but when they find nothing (`finds`) and the same keys in the other keyboard layout do, those.
pub fn query(text: &str, finds: impl Fn(&Query) -> bool) -> Query {
    let q = Query::new(text);
    if q.is_empty() || finds(&q) {
        return q;
    }
    match other_layout(text, crate::i18n::current()).map(|o| Query::new(&o)) {
        Some(o) if !o.is_empty() && finds(&o) => o,
        _ => q,
    }
}

// ---------- filters: `@mod`, `-word`, `"a phrase"`, `|` ----------

/// What is typed into a search that takes filters, as JEI, REI and EMI take them (players of mod packs know them): parts
/// apart by `|`, any of which may find a thing; in each, words to have, phrases in quotes to have as typed, `-word` to be
/// without, `@mod` to be of one of these mods and `-@mod` of none of those. A minus before a digit is a number
/// ("120 -340"), `@` alone nothing yet (its suggestions are open).
pub struct Ask {
    parts: Vec<Part>,
}

/// One part of it (between `|`).
#[derive(Default)]
pub struct Part {
    words: Query,          // to have: the words, and the phrases' words
    phrases: Vec<String>,  // to have as typed (folded)
    without: Vec<String>,  // words and phrases to be without (folded)
    mods: Vec<ModWord>,    // of one of these
    not_mods: Vec<ModWord>, // of none of these
}

/// A mod as typed after `@`, made plain and without spaces ("farmersdelight"). `exact`: a mod of the world is called just
/// so, and only it is meant (`Ask::settle`).
pub struct ModWord {
    pub word: String,
    pub exact: bool,
}

/// Whom something comes from, as `@` takes it.
#[derive(Clone, Copy)]
pub enum Whose<'a> {
    Any,    // anyone: what is found apart from `@` (its suggestions count so)
    Nobody, // no mod's: a player, a mark, a place
    Of(&'a Owner),
}

/// A mod, the game or a datapack made ready for `@`: its name and one of its namespaces.
pub struct Owner {
    words: String, // the name, folded: "farmer s delight"
    whole: String, // and without spaces: "farmersdelight"
    ns: String,    // the namespace so: "farmersdelight", "novastructures"
}

impl Owner {
    pub fn new(name: &str, ns: &str) -> Owner {
        let words = fold(name);
        Owner { whole: words.replace(' ', ""), ns: squash(ns), words }
    }

    /// Whether `@word` means this one: its name or namespace is the word; or, unless some mod is called just so, begins
    /// with it, or a word of its name does.
    pub fn is(&self, m: &ModWord) -> bool {
        if m.exact {
            return self.called(&m.word);
        }
        self.whole.starts_with(&m.word) || self.ns.starts_with(&m.word) || self.words.split(' ').any(|w| w.starts_with(&m.word))
    }

    /// Whether it is called just so (`squash`ed), by its name or its namespace.
    pub fn called(&self, word: &str) -> bool {
        self.whole == word || self.ns == word
    }
}

/// A name made plain and without spaces, as `@` takes it: "Farmer's Delight" is "farmersdelight".
pub fn squash(s: &str) -> String {
    fold(s).replace(' ', "")
}

impl Ask {
    pub fn new(text: &str) -> Ask {
        let mut parts = Vec::new();
        let mut bits = Vec::new();
        for b in scan(text) {
            if b == Bit::Or {
                parts.push(Part::new(&std::mem::take(&mut bits)));
            } else {
                bits.push(b);
            }
        }
        parts.push(Part::new(&bits));
        // An empty part would find everything: "меч |" is "меч".
        if parts.iter().any(|p| !p.is_empty()) {
            parts.retain(|p| !p.is_empty());
        } else {
            parts.truncate(1);
        }
        Ask { parts }
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// Nothing typed that narrows what is found.
    pub fn is_empty(&self) -> bool {
        self.parts.iter().all(Part::is_empty)
    }

    /// Whether `@` or `-@` is in it: whom things come from matters.
    pub fn by_mods(&self) -> bool {
        self.parts.iter().any(|p| !p.mods.is_empty() || !p.not_mods.is_empty())
    }

    /// An `@` that is the whole name or namespace of a mod of the world (`known`) means only that one: "@create" is Create,
    /// not Create Deco too. The rest take every mod whose name begins with them.
    pub fn settle(&mut self, known: impl Fn(&str) -> bool) {
        for m in self.parts.iter_mut().flat_map(|p| p.mods.iter_mut().chain(p.not_mods.iter_mut())) {
            m.exact = known(&m.word);
        }
    }
}

impl Part {
    fn new(bits: &[Bit]) -> Part {
        let mut p = Part::default();
        let mut words = String::new();
        for b in bits {
            match *b {
                Bit::Word(s, false) => words.extend([s, " "]),
                Bit::Phrase(s, false) => {
                    let f = fold(s);
                    if !f.is_empty() {
                        words.extend([s, " "]);
                        p.phrases.push(f);
                    }
                }
                Bit::Word(s, true) | Bit::Phrase(s, true) => {
                    let f = fold(s);
                    if !f.is_empty() {
                        p.without.push(f);
                    }
                }
                Bit::Mod(m, not) => {
                    let word = squash(m);
                    if !word.is_empty() {
                        if not { &mut p.not_mods } else { &mut p.mods }.push(ModWord { word, exact: false });
                    }
                }
                Bit::Or => {}
            }
        }
        p.words = Query::new(&words);
        p
    }

    fn is_empty(&self) -> bool {
        self.words.is_empty() && self.phrases.is_empty() && self.without.is_empty() && self.mods.is_empty() && self.not_mods.is_empty()
    }

    /// The words to have.
    pub fn words(&self) -> &Query {
        &self.words
    }

    /// The mods to be of (`@`).
    pub fn mods(&self) -> &[ModWord] {
        &self.mods
    }

    /// Whether names (folded: a thing's, its enchantment's) have its phrases and none of what it is to be without.
    pub fn keeps(&self, names: &[&str]) -> bool {
        self.phrases.iter().all(|p| names.iter().any(|n| has(n, p))) && !self.without.iter().any(|p| names.iter().any(|n| has(n, p)))
    }

    /// Whether `@` and `-@` let in what comes from `whose`.
    pub fn lets(&self, whose: Whose) -> bool {
        match whose {
            Whose::Any => true,
            Whose::Nobody => self.mods.is_empty(),
            Whose::Of(o) => (self.mods.is_empty() || self.mods.iter().any(|m| o.is(m))) && !self.not_mods.iter().any(|m| o.is(m)),
        }
    }
}

/// Whether `part` (folded) is in `name` from the beginning of one of its words; anywhere in the scripts where a sign is a
/// word.
fn has(name: &str, part: &str) -> bool {
    if part.chars().any(dense) {
        return name.contains(part);
    }
    name.match_indices(part).any(|(i, _)| i == 0 || name.as_bytes()[i - 1] == b' ')
}

/// A piece of what is typed into a search with filters; `true`: to be without ("-кусок", `-@mod`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bit<'a> {
    Word(&'a str, bool),
    Phrase(&'a str, bool), // in quotes (the closing one may be missing)
    Mod(&'a str, bool),    // after `@`
    Or,                    // `|`
}

fn scan(text: &str) -> Vec<Bit<'_>> {
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        let Some(c) = rest.chars().next() else { break };
        if c == '|' {
            out.push(Bit::Or);
            rest = &rest[1..];
            continue;
        }
        // A minus before a digit is a number's ("120 -340"); alone it is nothing.
        let not = c == '-' && rest[1..].chars().next().is_some_and(|n| !n.is_ascii_digit() && !n.is_whitespace() && n != '|');
        if not {
            rest = &rest[1..];
        }
        if let Some(r) = rest.strip_prefix('"') {
            let end = r.find('"').unwrap_or(r.len());
            out.push(Bit::Phrase(&r[..end], not));
            rest = r.get(end + 1..).unwrap_or("");
            continue;
        }
        let end = rest.find(|c: char| c.is_whitespace() || c == '|' || c == '"').unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        out.push(match word.strip_prefix('@') {
            Some(m) => Bit::Mod(m, not),
            None => Bit::Word(word, not),
        });
        rest = after;
    }
    out
}

/// What a filter typed is, for showing it (`marks`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Mod,    // `@mod`
    NotMod, // `-@mod`
    Not,    // `-word`, `-"a phrase"`
    Phrase, // `"a phrase"`
}

/// Where the filters are in what is typed: byte ranges with their `-`, `@` and quotes. To light them up in the field, and
/// to take an `@` away.
pub fn marks(text: &str) -> Vec<(std::ops::Range<usize>, Mark)> {
    let at = |s: &str| s.as_ptr() as usize - text.as_ptr() as usize;
    scan(text)
        .into_iter()
        .filter_map(|b| {
            let (s, not, mark, before) = match b {
                Bit::Mod(s, not) => (s, not, if not { Mark::NotMod } else { Mark::Mod }, 1),
                Bit::Phrase(s, not) => (s, not, if not { Mark::Not } else { Mark::Phrase }, 1),
                Bit::Word(s, true) => (s, true, Mark::Not, 0),
                _ => return None,
            };
            let end = at(s) + s.len();
            let closed = matches!(b, Bit::Phrase(..)) && text[end..].starts_with('"');
            Some((at(s) - before - not as usize..end + closed as usize, mark))
        })
        .collect()
}

/// What is typed without its `@mod`s and `-@mod`s ("Показать все").
pub fn without_mods(text: &str) -> String {
    let mut out = text.to_string();
    for (r, _) in marks(text).into_iter().rev().filter(|m| matches!(m.1, Mark::Mod | Mark::NotMod)) {
        out.replace_range(r, "");
    }
    tidy(&out)
}

/// `text` with `range` (bytes) made `with`: a filter taken away or changed.
pub fn put(text: &str, range: std::ops::Range<usize>, with: &str) -> String {
    let mut out = text.to_string();
    out.replace_range(range, with);
    tidy(&out)
}

fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `@mod`s and `-@mod`s typed: where each is (bytes, with its `-`), whether it is a `-@`, and its word as `@` takes it.
pub fn mod_words(text: &str) -> Vec<(std::ops::Range<usize>, bool, String)> {
    marks(text)
        .into_iter()
        .filter_map(|(r, m)| {
            let not = match m {
                Mark::Mod => false,
                Mark::NotMod => true,
                _ => return None,
            };
            let word = squash(&text[r.start + 1 + not as usize..r.end]);
            (!word.is_empty()).then_some((r, not, word))
        })
        .collect()
}

/// The `@` word a cursor is in: where it is (bytes, from its `@` to its end), and its letters before the cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct AtWord {
    pub at: std::ops::Range<usize>,
    pub typed: String,
}

/// The `@` (or `-@`) word the cursor (a count of letters) is in or just after; none in a phrase.
pub fn at_word(text: &str, cursor: usize) -> Option<AtWord> {
    let c = text.char_indices().nth(cursor).map_or(text.len(), |(i, _)| i);
    marks(text).into_iter().find_map(|(r, m)| {
        let at = match m {
            Mark::Mod => r.start,
            Mark::NotMod => r.start + 1,
            _ => return None,
        };
        (at < c && c <= r.end).then(|| AtWord { at: at..r.end, typed: text[at + 1..c].to_string() })
    })
}

/// `text` with the `@` word `w` made `@word` and a space after it; and the cursor's place after the space (in letters).
pub fn put_mod(text: &str, w: &AtWord, word: &str) -> (String, usize) {
    let head = format!("{}@{word} ", &text[..w.at.start]);
    let cursor = head.chars().count();
    (head + text[w.at.end..].trim_start_matches(' '), cursor)
}

/// The same with filters; `known` tells a mod of the world by its name or namespace as `@` takes them (`Ask::settle`).
pub fn ask(text: &str, known: impl Fn(&str) -> bool, finds: impl Fn(&Ask) -> bool) -> Ask {
    let made = |text: &str| {
        let mut a = Ask::new(text);
        a.settle(&known);
        a
    };
    let a = made(text);
    if a.is_empty() || finds(&a) {
        return a;
    }
    match other_layout(text, crate::i18n::current()).map(|o| made(&o)) {
        Some(o) if !o.is_empty() && finds(&o) => o,
        _ => a,
    }
}

/// Text made ready for matching: small letters, no accents ("é" is "e", "ё" is "е"), and words apart — also words
/// run together in a key ("showFoodValues", "show_food_values": "show food values"), and numbers apart from letters.
pub fn fold(s: &str) -> String {
    let chars: Vec<char> = s.chars().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect();
    let mut out = String::with_capacity(s.len());
    let gap = |out: &mut String| {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    };
    for (k, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            gap(&mut out);
            continue;
        }
        if k > 0 && chars[k - 1].is_alphabetic() != c.is_alphabetic() {
            gap(&mut out); // "option12", "60fps": "option 12", "60 fps"
        }
        if c.is_uppercase() && k > 0 {
            let prev = chars[k - 1];
            let next_small = chars.get(k + 1).is_some_and(|n| n.is_lowercase());
            if prev.is_lowercase() || (prev.is_uppercase() && next_small) {
                gap(&mut out); // "showFood", "HUDScale"
            }
        }
        for l in c.to_lowercase() {
            match l {
                'ß' => out.push_str("ss"),
                '\u{300}'..='\u{36f}' => {}
                l => out.push(plain(l)),
            }
        }
    }
    while out.ends_with(' ') {
        out.pop();
    }
    out
}

/// A small letter without its accent.
pub fn plain(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'ı' => 'i',
        'ñ' | 'ń' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' => 'u',
        'ý' | 'ÿ' => 'y',
        'ś' | 'š' | 'ş' => 's',
        'ź' | 'ż' | 'ž' => 'z',
        'ł' => 'l',
        'ğ' => 'g',
        'ř' => 'r',
        'ď' => 'd',
        'ť' => 't',
        'ё' => 'е',
        c => c,
    }
}

/// Scripts where one sign is a word or most of one (Chinese, Japanese, Korean): a single sign is worth finding inside a
/// longer run, and slips are not guessed.
pub fn dense(c: char) -> bool {
    c >= '\u{2e80}'
}

/// A word typed.
pub struct Tok {
    s: String,
    chars: Vec<char>,
    dense: bool,
}

impl Tok {
    pub fn text(&self) -> &str {
        &self.s
    }

    /// Whether a word of `folded` fits this one.
    pub fn fits(&self, folded: &str) -> bool {
        folded.split(' ').any(|w| word_score(self, w) > 0.0)
    }
}

fn tokens(q: &str) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    for w in fold(q).split(' ').filter(|w| !w.is_empty()) {
        if out.len() < 8 && !out.iter().any(|t| t.s == w) {
            let chars: Vec<char> = w.chars().collect();
            out.push(Tok { dense: chars.iter().any(|&c| dense(c)), s: w.to_string(), chars });
        }
    }
    out
}

/// How well word `w` (folded) fits the word typed: 1 when it is the same, less for its beginning, a part inside, or the
/// same with a slip or two; 0 when it does not fit.
fn word_score(t: &Tok, w: &str) -> f32 {
    if w.is_empty() {
        return 0.0; // an empty field (a setting with no description)
    }
    if w == t.s {
        return 1.0;
    }
    if w.starts_with(&t.s) {
        return 0.75 + 0.2 * t.s.len() as f32 / w.len() as f32;
    }
    let n = t.chars.len();
    if (n >= 3 || t.dense) && w.contains(&t.s) {
        return 0.5;
    }
    if t.dense || n < 3 {
        return 0.0;
    }
    let mut buf = ['\0'; 32];
    let mut m = 0;
    for c in w.chars() {
        if m == buf.len() {
            return 0.0;
        }
        buf[m] = c;
        m += 1;
    }
    let w = &buf[..m];
    // Three letters: one slip in a short word ("fsp" for "fps"). Longer: the beginning of a word, with one slip,
    // or two from eight letters on.
    let (k, whole) = match n {
        3 => (1, true),
        4..=7 => (1, false),
        _ => (2, false),
    };
    if whole && !(2..=4).contains(&m) {
        return 0.0;
    }
    // A slip in the first letter is rare: without it most words are passed by at once.
    let first = t.chars[0] == w[0] || (n > 1 && m > 1 && t.chars[0] == w[1] && t.chars[1] == w[0]) || n >= 6;
    if !first {
        return 0.0;
    }
    match slips(&t.chars, w, k, whole) {
        Some(0 | 1) => 0.55,
        Some(_) => 0.4,
        None => 0.0,
    }
}

/// The fewest slips (a letter wrong, missing or extra, or two letters next to each other swapped) that make `t` the
/// beginning of `w`, or all of it (`whole`), when there are at most `k`.
fn slips(t: &[char], w: &[char], k: usize, whole: bool) -> Option<usize> {
    let (n, m) = (t.len(), w.len());
    if n == 0 || m == 0 || n > 31 || m > 31 {
        return None;
    }
    // Three rows of the table: two rows back (for a swap), the row before, this one.
    let (mut before, mut last, mut now) = ([0u8; 32], [0u8; 32], [0u8; 32]);
    for (j, v) in last.iter_mut().enumerate().take(m + 1) {
        *v = j as u8;
    }
    for i in 1..=n {
        now[0] = i as u8;
        let mut least = now[0];
        for j in 1..=m {
            let cost = (t[i - 1] != w[j - 1]) as u8;
            let mut v = (last[j] + 1).min(now[j - 1] + 1).min(last[j - 1] + cost);
            if i > 1 && j > 1 && t[i - 1] == w[j - 2] && t[i - 2] == w[j - 1] {
                v = v.min(before[j - 2] + 1);
            }
            now[j] = v;
            least = least.min(v);
        }
        if least as usize > k {
            return None; // the rows below only grow
        }
        before = last;
        last = now;
    }
    let d = if whole { last[m] } else { *last[..=m].iter().min()? } as usize;
    (d <= k).then_some(d)
}

/// How well something fits the words typed: how many of them it has, how many of those are its own (not only in the
/// last `context` fields, such as the mod a setting belongs to), and a score. `fields[0]` is its name.
fn rate(toks: &[Tok], phrase: &str, fields: &[(f32, &str)], context: usize) -> (usize, usize, f32) {
    let own = fields.len().saturating_sub(context);
    let (mut have, mut mine, mut sum) = (0, 0, 0.0);
    for t in toks {
        let mut best = (0.0, false);
        for (k, &(weight, f)) in fields.iter().enumerate() {
            let s = weight * f.split(' ').map(|w| word_score(t, w)).fold(0.0, f32::max);
            if s > best.0 {
                best = (s, k < own);
            }
        }
        if best.0 >= 0.3 {
            have += 1;
            mine += best.1 as usize;
            sum += best.0;
        }
    }
    if have == 0 {
        return (0, 0, 0.0);
    }
    let mut score = sum / toks.len() as f32;
    if let Some(&(_, name)) = fields.first() {
        if name == phrase {
            score += 0.5;
        } else if name.starts_with(phrase) {
            score += 0.25;
        } else if toks.len() > 1 && name.contains(phrase) {
            score += 0.1;
        }
        score -= name.len().min(80) as f32 * 0.001; // of two alike, the shorter name first
    }
    (have, mine, score)
}

// The last two: Shift+2 and Shift+\ give `"` and `/` there, `@` and `|` here.
const LATIN: &str = "`qwertyuiop[]asdfghjkl;'zxcvbnm,.@|";
const RUSSIAN: &str = "ёйцукенгшщзхъфывапролджэячсмитьбю\"/";
const UKRAINIAN: &str = "ґйцукенгшщзхїфівапролджєячсмитьбю\"/";

/// The words as they come out with the other keyboard layout on: "ыщвшгь" is "sodium" typed with the Russian layout,
/// "yfcnhjqrb" is "настройки" typed with the English one, `"фкьщкн` is `@armory`. Only where the window's language has its
/// own layout.
pub fn other_layout(q: &str, lang: &str) -> Option<String> {
    let own = match lang {
        "ru" => RUSSIAN,
        "uk" => UKRAINIAN,
        _ => return None,
    };
    let q = q.to_lowercase();
    let letters = q.chars().filter(|c| c.is_alphabetic()).count();
    let free = |c: char| c.is_ascii_digit() || c.is_whitespace() || c == '-';
    let through = |from: &str, to: &str| -> Option<String> {
        let (from, to): (Vec<char>, Vec<char>) = (from.chars().collect(), to.chars().collect());
        q.chars().map(|c| if free(c) { Some(c) } else { from.iter().position(|&f| f == c).map(|k| to[k]) }).collect()
    };
    if letters < 2 {
        return None;
    }
    through(LATIN, own).or_else(|| through(own, LATIN))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fits(q: &str, name: &str) -> bool {
        Query::new(q).fits(&fold(name))
    }

    #[test]
    fn words_made_plain() {
        assert_eq!(fold("showFoodValues"), "show food values");
        assert_eq!(fold("show_food-values.json"), "show food values json");
        assert_eq!(fold("HUDScale"), "hud scale");
        assert_eq!(fold("Ёлка Größe Ça été"), "елка grosse ca ete");
        assert_eq!(fold("  Sodium  Extra!! "), "sodium extra");
        assert_eq!(fold("模组设置"), "模组设置");
        assert_eq!(fold("option12 60fps 1.21"), "option 12 60 fps 1 21");
    }

    #[test]
    fn slips_counted() {
        let c = |s: &str| s.chars().collect::<Vec<_>>();
        assert_eq!(slips(&c("sodum"), &c("sodium"), 1, false), Some(1)); // a letter missed
        assert_eq!(slips(&c("sdoium"), &c("sodium"), 1, false), Some(1)); // two swapped
        assert_eq!(slips(&c("sodiun"), &c("sodium"), 1, false), Some(1)); // a wrong letter
        assert_eq!(slips(&c("fsp"), &c("fps"), 1, true), Some(1));
        assert_eq!(slips(&c("lithum"), &c("lithium"), 1, false), Some(1));
        assert_eq!(slips(&c("xyzzy"), &c("sodium"), 2, false), None);
    }

    #[test]
    fn found_in_any_order_and_with_slips() {
        assert!(fits("food show", "Show food values"));
        assert!(fits("sodum", "Sodium"));
        assert!(fits("sod", "Sodium")); // the beginning
        assert!(fits("dium", "Sodium")); // a part inside
        assert!(fits("тормоз", "Игра тормозит?"));
        assert!(fits("ещё", "Еще"));
        assert!(fits("настройки модов", "Настройки всех модов"));
        assert!(!fits("sodium fog", "Sodium")); // every word must be there
        assert!(!fits("xz", "Sodium"));
        assert!(!fits("od", "Sodium")); // two letters only from the beginning of a word
        assert!(!fits("sodum", "")); // nothing to find in an empty field
    }

    #[test]
    fn better_fits_first() {
        let score = |q: &str, name: &str| Query::new(q).rate(&[(1.0, &fold(name))], 0).2;
        assert!(score("sodium", "Sodium") > score("sodium", "Sodium Extra"));
        assert!(score("sodium", "Sodium Extra") > score("sodium", "Reese's Sodium Options"));
        assert!(score("sodium", "Sodium") > score("sodum", "Sodium"));
        assert!(score("lith", "Lithium") > score("lith", "Lithostitched Ore"));
    }

    #[test]
    fn other_keyboard_layout() {
        assert_eq!(other_layout("ыщвшгь", "ru").as_deref(), Some("sodium"));
        assert_eq!(other_layout("yfcnhjqrb", "ru").as_deref(), Some("настройки"));
        assert_eq!(other_layout("Ctrl", "en"), None);
        assert_eq!(other_layout("1.21", "ru"), None);
        assert_eq!(other_layout("sodium 2", "ru").as_deref(), Some("ыщвшгь 2"));
        assert_eq!(other_layout("ыщв$", "ru"), None);
        assert_eq!(other_layout("\"фкьщкн", "ru").as_deref(), Some("@armory"));
        assert_eq!(other_layout("ыцщкв / ищц", "ru").as_deref(), Some("sword | bow"));
    }

    #[test]
    fn punctuation_in_the_other_layout_cannot_match_everything() {
        crate::i18n::set("ru");
        assert_eq!(other_layout("ъъъ", "ru").as_deref(), Some("]]]"));
        assert!(!query("ъъъ", |q| q.fits("alex")).is_empty());
        assert!(!ask("ъъъ", |_| false, Ask::is_empty).is_empty());
    }

    fn part(text: &str) -> Part {
        let mut a = Ask::new(text);
        assert_eq!(a.parts.len(), 1, "{text}");
        a.parts.remove(0)
    }

    #[test]
    fn filters_as_jei_takes_them() {
        let (fd, game) = (Owner::new("Farmer's Delight", "farmersdelight"), Owner::new("Minecraft", "minecraft"));
        let p = part("@farm пирог -кусок");
        assert_eq!(p.words().words(), ["пирог"]);
        assert!(p.lets(Whose::Of(&fd)) && !p.lets(Whose::Of(&game)) && !p.lets(Whose::Nobody) && p.lets(Whose::Any));
        assert!(p.keeps(&["тыквенный пирог"]));
        assert!(!p.keeps(&["кусок яблочного пирога"]), "without the word");
        assert!(!part("-кус").keeps(&["кусок пирога"]) && part("-рог").keeps(&["кусок пирога"]), "from the beginning of a word");
        // A word of the name, its whole name, its namespace.
        assert!(part("@delight").lets(Whose::Of(&fd)) && part("@farmersdelight").lets(Whose::Of(&fd)) && part("@Farmer's").lets(Whose::Of(&fd)));
        assert!(!part("@light").lets(Whose::Of(&fd)), "only from the beginning of a word");
        let p = part("-@minecraft");
        assert!(p.lets(Whose::Of(&fd)) && !p.lets(Whose::Of(&game)) && p.lets(Whose::Nobody));
        // In quotes: as typed, from the beginning of a word.
        let p = part("\"яблочный пирог\"");
        assert_eq!(p.words().words(), ["яблочный", "пирог"]);
        assert!(p.keeps(&["яблочный пирог"]) && !p.keeps(&["кусок яблочного пирога"]));
        assert!(part("\"яблочный пир").keeps(&["яблочный пирог"]), "the closing quote may be missing");
        assert!(!part("-\"яблочный пирог\"").keeps(&["яблочный пирог"]));
        // A place: a minus before a digit is a number's.
        let p = part("120 -340");
        assert_eq!(p.words().words(), ["120", "340"]);
        assert!(p.without.is_empty());
        // Alone, `@` and `-` are nothing (yet).
        assert!(Ask::new("@").is_empty() && Ask::new(" - ").is_empty() && !Ask::new("@").by_mods());
    }

    #[test]
    fn one_or_another() {
        let a = Ask::new("меч @farm | лук -@minecraft |");
        assert_eq!(a.parts().len(), 2, "an empty part finds nothing more");
        assert_eq!(a.parts()[0].mods()[0].word, "farm");
        assert!(a.by_mods() && !Ask::new("меч | лук").by_mods());
        assert_eq!(Ask::new("\"a|b\" c").parts().len(), 1, "inside quotes it is no part's end");
    }

    #[test]
    fn filters_shown_and_taken_away() {
        let text = "пирог @farm -@minecraft -кусок \"яблочный пир";
        let got: Vec<(&str, Mark)> = marks(text).into_iter().map(|(r, m)| (&text[r], m)).collect();
        assert_eq!(got, [("@farm", Mark::Mod), ("-@minecraft", Mark::NotMod), ("-кусок", Mark::Not), ("\"яблочный пир", Mark::Phrase)]);
        assert_eq!(marks("\"a\" @")[0].0, 0..3, "with its closing quote");
        assert_eq!(without_mods(text), "пирог -кусок \"яблочный пир");
        assert_eq!(without_mods("@farm"), "");
        assert_eq!(mod_words(text).into_iter().map(|(r, not, w)| (&text[r], not, w)).collect::<Vec<_>>(), [("@farm", false, "farm".to_string()), ("-@minecraft", true, "minecraft".to_string())]);
        assert_eq!(put(text, 11..16, "@farmersdelight"), "пирог @farmersdelight -@minecraft -кусок \"яблочный пир");
    }

    #[test]
    fn the_at_word_under_the_cursor() {
        let text = "пирог @fa -@mi \"@no\" @";
        let at = |cursor: usize| at_word(text, cursor).map(|w| (&text[w.at.clone()], w.typed));
        assert_eq!(at(8), Some(("@fa", "f".to_string())), "the letters before the cursor");
        assert_eq!(at(9), Some(("@fa", "fa".to_string())));
        assert_eq!(at(6), None, "before its @");
        assert_eq!(at(13), Some(("@mi", "m".to_string())), "-@ too");
        assert_eq!(at(17), None, "in a phrase");
        assert_eq!(at(22), Some(("@", String::new())), "an @ alone");
        let w = at_word(text, 8).unwrap();
        assert_eq!(put_mod(text, &w, "farmersdelight"), ("пирог @farmersdelight -@mi \"@no\" @".to_string(), 22));
        let w = at_word("@", 1).unwrap();
        assert_eq!(put_mod("@", &w, "minecraft"), ("@minecraft ".to_string(), 11));
    }

    #[test]
    fn a_mod_called_just_so_is_itself() {
        let (create, deco) = (Owner::new("Create", "create"), Owner::new("Create Deco", "createdeco"));
        let mut a = Ask::new("@create");
        assert!(a.parts()[0].lets(Whose::Of(&deco)), "before it is settled: every name that begins so");
        a.settle(|w| [&create, &deco].iter().any(|o| o.called(w)));
        assert!(a.parts()[0].lets(Whose::Of(&create)) && !a.parts()[0].lets(Whose::Of(&deco)));
        let mut a = Ask::new("@cre");
        a.settle(|w| [&create, &deco].iter().any(|o| o.called(w)));
        assert!(a.parts()[0].lets(Whose::Of(&create)) && a.parts()[0].lets(Whose::Of(&deco)));
        assert_eq!(squash("Farmer's Delight"), "farmersdelight");
        assert_eq!(squash("Friends&Foes"), "friendsfoes");
    }
}
