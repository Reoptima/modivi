//! What the comments and the mod tell about a setting.

use super::json::unsuffixed;
use crate::game::jar::{jar_lang, open_jar};
use std::collections::HashMap;
use std::path::Path;

/// What a comment says of a setting's values: a range ("Range: 0 ~ 100"), the allowed ones ("Allowed Values: A,
/// B"), the default ("Default Value: true"). Forge-style configs write all three; old Forge writes
/// "[range: 1 ~ 64, default: 16]", FTB's SNBT "Default: 0.5d | Range: 0.0d ~ 1.0d" and "Valid values: \"a\", \"b\"".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hints {
    pub range: Option<(f64, f64)>,
    pub allowed: Vec<String>,
    pub default: Option<String>,
    pub about: String, // the rest of the comment
}

pub fn hints(note: &str) -> Hints {
    let mut h = Hints::default();
    let mut about = Vec::new();
    // The note is one line made of several: split it back where a known word starts.
    let mut rest = note.replace("[range:", "Range:").replace(", default:", " Default:").replace("[default:", "Default:");
    for word in ["Range:", "Allowed Values:", "Valid values:", "Valid Values:", "Default Value:", "Default:"] {
        rest = rest.replace(word, &format!("\n{word}"));
    }
    // "Valid Values: [A, B]" (JEI) or "Valid values: \"a\", \"b\"" (FTB) is a list; "Valid Values: Any integer" is words.
    let listed = |a: &str| {
        let a = a.trim();
        let inner = a.strip_prefix('[').and_then(|a| a.strip_suffix(']'));
        inner.or_else(|| a.starts_with('"').then_some(a)).map(|i| i.split(',').map(|v| v.trim().trim_matches('"').to_string()).filter(|v| !v.is_empty()).collect::<Vec<_>>())
    };
    for part in rest.split('\n').map(|p| p.trim().trim_end_matches('|').trim_end()).filter(|p| !p.is_empty()) {
        if let Some(r) = part.strip_prefix("Range:") {
            // Each bound's first word: a comment after the value may follow ("Range: 1 ~ 2048 Used for…").
            let nums: Vec<f64> = r.split(['~', ',']).filter_map(|x| unsuffixed(&x.split_whitespace().next()?.replace(['(', ')', '[', ']'], "")).parse().ok()).collect();
            if nums.len() == 2 {
                h.range = Some((nums[0], nums[1]));
            }
        } else if let Some(a) = part.strip_prefix("Allowed Values:") {
            h.allowed = a.split(',').map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect();
        } else if let Some(list) = part.strip_prefix("Valid values:").or_else(|| part.strip_prefix("Valid Values:")).and_then(listed) {
            h.allowed = list;
        } else if let Some(d) = part.strip_prefix("Default Value:").or_else(|| part.strip_prefix("Default:")) {
            let d = d.trim();
            let d = if d.contains('[') { d } else { d.trim_end_matches(']').trim_end() }.trim_matches('"'); // old Forge's closing bracket
            h.default = Some(unsuffixed(d).to_string());
        } else {
            about.push(part.strip_prefix("Description:").map_or(part, str::trim).to_string()); // JEI's word before it
        }
    }
    h.about = about.join(" ");
    h
}

/// A mod's own words: its language file (`assets/*/lang/<code>.json`), the player's language over English.
#[derive(Default)]
pub struct Words {
    map: HashMap<String, String>,
    by_end: HashMap<String, Vec<String>>, // the last part of a key, made plain -> keys ending so
}

/// "showFoodValues", "show_food_values", "show-food-values" -> "showfoodvalues".
fn plain(key: &str) -> String {
    key.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

impl Words {
    /// Reads them out of a mod's jar. `code`: the game's language code, "ru_ru".
    pub fn of_jar(jar: &Path, code: &str) -> Words {
        let mut map = HashMap::new();
        if let Some(mut zip) = open_jar(jar) {
            for lang in ["en_us", code] {
                map.extend(jar_lang(&mut zip, lang));
            }
        }
        Words::from_map(map)
    }

    pub fn from_map(map: HashMap<String, String>) -> Words {
        let mut by_end: HashMap<String, Vec<String>> = HashMap::new();
        for k in map.keys() {
            let parts: Vec<&str> = k.split('.').collect();
            // "….option.showFood", "….show_food.name", "….show_food.tooltip": the setting's name may be last, or
            // before a last word that says what this is.
            for skip in 0..parts.len().min(2) {
                if let Some(p) = parts.iter().rev().nth(skip) {
                    by_end.entry(plain(p)).or_default().push(k.clone());
                }
            }
        }
        Words { map, by_end }
    }

    /// The setting's name and what it does, as the mod's own settings screen says them.
    pub fn of(&self, path: &[String]) -> (Option<String>, Option<String>) {
        let Some(last) = path.last() else { return (None, None) };
        let Some(keys) = self.by_end.get(&plain(last)) else { return (None, None) };
        let looks = |k: &&String| {
            let l = k.to_lowercase();
            l.contains("config") || l.contains("option") || l.contains("setting") || l.contains("gui")
        };
        let ends = |k: &&String, words: &[&str]| words.iter().any(|w| k.to_lowercase().ends_with(w));
        let tips = [".tooltip", ".@tooltip", ".desc", ".description", ".comment", ".tooltip.0", ".info"];
        // Of several matches, the one sharing most of the setting's path ("client.fog" over "server.fog").
        let near = |k: &String| path.iter().filter(|p| k.to_lowercase().contains(&p.to_lowercase())).count();
        let best = |found: Vec<&String>| found.into_iter().max_by_key(|k| (near(k), usize::MAX - k.len())).and_then(|k| self.map.get(k)).cloned();
        let names: Vec<&String> = keys.iter().filter(looks).filter(|k| !ends(k, &tips) && !k.to_lowercase().starts_with("description.")).collect();
        let about: Vec<&String> = keys.iter().filter(looks).filter(|k| ends(k, &tips) || k.to_lowercase().starts_with("description.")).collect();
        (best(names).map(|s| strip_codes(&s)), best(about).map(|s| strip_codes(&s)))
    }
}


/// Minecraft's colour codes ("§e") are not for this window.
pub fn strip_codes(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// "showFoodValuesInTooltip", "chunk_builder_threads" -> "Show food values in tooltip", "Chunk builder threads".
pub fn readable(key: &str) -> String {
    let mut words = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = key.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' || c == '-' || c == ' ' || c == '.' {
            words.push(std::mem::take(&mut cur));
            continue;
        }
        let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
        let prev_lower = i > 0 && chars[i - 1].is_lowercase();
        if c.is_uppercase() && !cur.is_empty() && (prev_lower || next_lower) {
            words.push(std::mem::take(&mut cur));
        }
        cur.push(c);
    }
    words.push(cur);
    let words: Vec<String> = words.into_iter().filter(|w| !w.is_empty()).collect();
    let mut out = words.iter().map(|w| if w.chars().all(|c| c.is_uppercase() || c.is_ascii_digit()) && w.len() > 1 { w.clone() } else { w.to_lowercase() }).collect::<Vec<_>>().join(" ");
    if let Some(first) = out.get(..1) {
        out = first.to_uppercase() + &out[1..];
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::game::config::*;
    use std::collections::HashMap;

    /// A mod's words survive a raw line break in a text.
    #[test]
    fn a_mods_language_file() {
        let root = crate::testkit::temp("config-lang");
        let m = root.join("mod.jar");
        crate::testkit::zip(&m, &[("assets/m/lang/en_us.json", "{\"m.option.fog\": \"Fog\", \"m.tip\": \"Two\nlines\"}")]);
        assert_eq!(Words::of_jar(&m, "ru_ru").of(&["fog".into()]).0.as_deref(), Some("Fog"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_mods_own_words() {
        let map: HashMap<String, String> = [
            ("text.autoconfig.appleskin.option.showFoodValuesInTooltip", "Show food values in tooltip"),
            ("text.autoconfig.appleskin.option.showFoodValuesInTooltip.@Tooltip", "§eShows hunger§r when SHIFT"),
            ("sodium.options.use_entity_culling.name", "Use Entity Culling"),
            ("sodium.options.use_entity_culling.tooltip", "Skips entities that are not seen"),
            ("item.appleskin.food", "Food"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let w = Words::from_map(map);
        let p = |s: &str| s.split('.').map(String::from).collect::<Vec<_>>();
        assert_eq!(w.of(&p("showFoodValuesInTooltip")), (Some("Show food values in tooltip".into()), Some("Shows hunger when SHIFT".into())));
        assert_eq!(w.of(&p("performance.use_entity_culling")), (Some("Use Entity Culling".into()), Some("Skips entities that are not seen".into())));
        assert_eq!(w.of(&p("food")), (None, None), "only words for settings");
        assert_eq!(readable("showFoodValuesInTooltip"), "Show food values in tooltip");
        assert_eq!(readable("chunk_builder_threads"), "Chunk builder threads");
        assert_eq!(readable("useHUDOverlay"), "Use HUD overlay");
    }
}
