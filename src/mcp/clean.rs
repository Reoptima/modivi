//! What of a text goes to someone else's AI: other people's words short, without links and unseen characters; lines of a
//! log without who the player is and where they play. Of a log only what is known to be needed is taken at all
//! (`tools::read_crash`); this is for what those lines may still hold.

use std::path::Path;

/// The player's names and the servers they play on, as the game folder knows them.
#[derive(Default)]
pub(super) struct Own {
    names: Vec<String>,
    hosts: Vec<String>,
}

impl Own {
    pub fn read(root: &Path) -> Own {
        let mut own = Own::default();
        for e in crate::game::scan::read_json::<Vec<serde_json::Value>>(&root.join("usercache.json")).unwrap_or_default() {
            own.names.extend(e["name"].as_str().map(String::from));
        }
        own.hosts.extend(crate::game::server::servers(root).into_iter().map(|s| s.address));
        // The last game's log names both at its beginning and as a server is joined.
        for l in crate::game::crash::lines(&root.join("logs/latest.log"), 16 << 20) {
            own.names.extend(l.split("]: Setting user: ").nth(1).map(|n| n.trim().to_string()));
            own.hosts.extend(l.split("]: Connecting to ").nth(1).and_then(|h| h.split(',').next()).map(|h| h.trim().to_string()));
        }
        own.tidy();
        own
    }

    /// The names a crash report gives besides: `ServerPlayer['Ada'/12, …]`.
    pub fn learn(&mut self, report: &str) {
        for rest in report.split("Player['").skip(1) {
            self.names.extend(rest.split('\'').next().map(String::from));
        }
        self.tidy();
    }

    fn tidy(&mut self) {
        for h in &mut self.hosts {
            // Without the port: it may be written with it or not.
            if h.matches(':').count() == 1 && let Some((host, _)) = h.split_once(':') {
                *h = host.to_string();
            }
        }
        for list in [&mut self.names, &mut self.hosts] {
            list.retain(|x| x.chars().count() >= 3 && x.len() <= 100);
            list.sort_by_key(|x| (std::cmp::Reverse(x.len()), x.clone()));
            list.dedup();
        }
    }

    /// A line of a log or of a report, or a setting's value, without folders, names, addresses, ids and keys.
    pub fn hide(&self, text: &str) -> String {
        let mut out = crate::own_crash::without_folders(text);
        for (list, with) in [(&self.hosts, "<server>"), (&self.names, "<player>")] {
            for x in list {
                out = whole_words(&out, x, with);
            }
        }
        let mut shown = String::with_capacity(out.len());
        let mut word = String::new();
        for c in out.chars().chain(std::iter::once('\n')) {
            // What an address, an id or a key is made of; anything else ends it.
            if c.is_alphanumeric() || "-_.:@+/=%$".contains(c) {
                word.push(c);
            } else {
                shown.push_str(&told(&word));
                word.clear();
                shown.push(c);
            }
        }
        shown.pop();
        shown
    }
}

/// `text` with each `x` that is a word of its own (in any case) turned into `with`.
fn whole_words(text: &str, x: &str, with: &str) -> String {
    let (low, want) = (text.to_ascii_lowercase(), x.to_ascii_lowercase());
    let part = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(i) = low[at..].find(&want).map(|i| i + at) {
        let end = i + want.len();
        out.push_str(&text[at..i]);
        let own = !low[..i].chars().next_back().is_some_and(part) && !low[end..].chars().next().is_some_and(part);
        out.push_str(if own { with } else { &text[i..end] });
        at = end;
    }
    out + &text[at..]
}

/// A word as it may be told.
fn told(word: &str) -> String {
    let core = word.trim_matches(|c: char| !c.is_alphanumeric());
    let hidden = |with: &str| word.replacen(core, with, 1);
    if core.len() < 7 {
        return word.into();
    }
    if core.contains('@') && core.split('@').nth(1).is_some_and(|h| h.contains('.') && h.starts_with(|c: char| c.is_alphabetic())) && !core.contains('/') {
        return hidden("<address>");
    }
    // Four numbers: an address, but not in a file's or a version's name ("create-1.20.1-0.5.1.1", "0.5.1.1+mc").
    let v4 = |s: &str| s.split('.').count() == 4 && s.split('.').all(|n| !n.is_empty() && n.len() <= 3 && n.parse::<u16>().is_ok_and(|n| n <= 255));
    if core.split(['/', ':', '@']).any(v4) {
        return hidden("<address>");
    }
    let hex = |s: &str| s.bytes().all(|b| b.is_ascii_hexdigit());
    // Six colons or two together, of hex numbers: an address of the newer kind.
    if core.matches(':').count() >= 4 && core.split([':', '%', '/']).all(|p| p.len() <= 4 && hex(p)) {
        return hidden("<address>");
    }
    let is_id = |s: &str| {
        let parts: Vec<&str> = s.split('-').collect();
        s.len() == 36 && parts.iter().map(|p| p.len()).eq([8, 4, 4, 4, 12]) && parts.iter().all(|p| hex(p)) || s.len() == 32 && hex(s)
    };
    if let Some(id) = word.split(['/', ':', '=', '.', '_', '+', '%', '$', '@']).find(|p| is_id(p)) {
        return word.replacen(id, "<id>", 1);
    }
    // A key: long, letters of both kinds and numbers mixed, and no name of a class or a method (those have few numbers).
    let count = |f: fn(&char) -> bool| core.chars().filter(f).count();
    if core.len() >= 24 && !core.contains('$') && count(char::is_ascii_digit) >= 4 && count(char::is_ascii_uppercase) >= 4 && count(char::is_ascii_lowercase) >= 4 && core.matches('.').count() <= 2 {
        return hidden("<key>");
    }
    word.into()
}

/// Whether a setting of this name may hold a secret: its value is not told. By the words of the name ("apiKey",
/// "bot-token"), so "monkey" and "keyboard" are none.
pub(super) fn secret(path: &[String]) -> bool {
    path.iter().any(|p| {
        let mut words: Vec<String> = vec![String::new()];
        let mut small = false;
        for c in p.chars() {
            if !c.is_alphanumeric() || c.is_uppercase() && small {
                words.push(String::new());
            }
            small = c.is_lowercase() || c.is_numeric();
            if c.is_alphanumeric() && let Some(w) = words.last_mut() {
                w.extend(c.to_lowercase());
            }
        }
        words.iter().any(|w| ["key", "keys", "auth", "pass", "pwd", "apikey", "credentials"].contains(&w.as_str()) || ["token", "password", "passwd", "secret", "webhook"].iter().any(|s| w.contains(s)))
            || words.concat().contains("webhook")
    })
}

/// Other people's words: at most `max` letters in one line, without links and without what is not seen (marks of
/// direction, joiners, tags), where an order to the AI could hide from the player.
pub(super) fn foreign(text: &str, max: usize) -> String {
    let unseen = |c: char| matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}');
    let seen: String = text.chars().filter(|c| !unseen(*c)).map(|c| if c.is_control() { ' ' } else { c }).collect();
    // Markdown's links and pictures: the words stay.
    let plain = seen.replace("](", " (");
    let words = plain.split_whitespace().map(|w| {
        let low = w.to_ascii_lowercase();
        if low.contains("://") || low.contains("www.") || low.contains("discord.gg/") { "(link)" } else { w }
    });
    let mut out = words.collect::<Vec<_>>().join(" ");
    if out.chars().count() > max {
        out = out.chars().take(max).collect::<String>().trim_end().to_string() + "…";
    }
    out
}
