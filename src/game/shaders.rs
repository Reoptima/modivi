//! A shader pack's own settings, as Iris and OptiFine show them: read out of the pack (its options in the shader
//! sources, its screens and profiles in `shaders.properties`, its words in `lang/`), and the chosen values in the
//! file next to the pack (`<pack>.txt`). Nothing here runs the game: it is all data in the pack.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

/// One setting of a pack: on/off (no `values`), or one of a list.
#[derive(Clone, Debug, PartialEq)]
pub struct Opt {
    pub name: String,
    pub default: String, // "true"/"false" for an on/off one
    pub values: Vec<String>,
}

impl Opt {
    pub fn switch(&self) -> bool {
        self.values.is_empty()
    }
}

/// What a screen of the settings shows, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Opt(String),
    Screen(String),
    Empty,
    Profile,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pack {
    pub options: Vec<Opt>,
    pub screens: HashMap<String, (Vec<Item>, usize)>, // "" is the first screen; (what it shows, columns)
    pub profiles: Vec<(String, Vec<(String, String)>)>,
    pub sliders: HashSet<String>,
    words: HashMap<String, String>,
}

/// The file Iris keeps a pack's chosen values in: next to it, its name and ".txt".
pub fn settings_file(pack: &Path) -> PathBuf {
    let mut name = pack.file_name().unwrap_or_default().to_os_string();
    name.push(".txt");
    pack.with_file_name(name)
}

/// The text files of a pack, in a zip or a folder: (path inside, text). Only what is needed is read.
fn texts(pack: &Path, want: impl Fn(&str) -> bool) -> std::io::Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    if pack.is_dir() {
        fn walk(base: &Path, dir: &Path, want: &dyn Fn(&str) -> bool, out: &mut Vec<(String, String)>) -> std::io::Result<()> {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let p = entry.path();
                let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                if entry.file_type()?.is_dir() {
                    walk(base, &p, want, out)?;
                } else if want(&rel) {
                    out.push((rel, String::from_utf8_lossy(&std::fs::read(&p)?).into_owned()));
                }
            }
            Ok(())
        }
        walk(pack, pack, &want, &mut out)?;
    } else {
        let mut zip = zip::ZipArchive::new(std::io::BufReader::new(std::fs::File::open(pack)?)).map_err(std::io::Error::other)?;
        let names: Vec<String> = zip.file_names().flatten().map(|n| n.into_owned()).filter(|n| want(n)).collect();
        for n in names {
            let mut e = zip.by_name(&n).map_err(std::io::Error::other)?;
            if e.size() < 4 << 20 {
                let mut bytes = Vec::new();
                e.read_to_end(&mut bytes)?;
                out.push((n, String::from_utf8_lossy(&bytes).into_owned()));
            }
        }
    }
    Ok(out)
}

/// `key=value` lines, a `\` at the end going on to the next line.
fn props(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let mut line = line.trim().to_string();
        while line.ends_with('\\') {
            line.pop();
            match lines.next() {
                Some(more) => line.push_str(&format!(" {}", more.trim())),
                None => break,
            }
        }
        if line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            out.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out
}

/// Reads a pack: its settings, screens and profiles, and its words in the language `code` ("ru_ru") over English.
pub fn read(pack: &Path, code: &str) -> std::io::Result<Pack> {
    let source = |n: &str| {
        let n = n.to_lowercase();
        n.contains("shaders/") && [".glsl", ".fsh", ".vsh", ".gsh", ".csh", ".tcs", ".tes", ".inc"].iter().any(|e| n.ends_with(e))
    };
    let code = code.to_lowercase();
    let wanted = |n: &str| {
        let l = n.to_lowercase();
        source(n) || l.ends_with("shaders/shaders.properties") || (l.contains("shaders/lang/") && (l.ends_with("/en_us.lang") || l.ends_with(&format!("/{code}.lang"))))
    };
    let files = texts(pack, wanted)?;
    let mut p = Pack::default();

    // The options, from the sources: the first definition of a name gives its default.
    let (mut seen, mut switches, mut used) = (HashSet::new(), Vec::new(), HashSet::new());
    for (name, text) in files.iter().filter(|(n, _)| source(n)) {
        let _ = name;
        for line in text.lines() {
            let l = line.trim();
            for word in ["#ifdef", "#ifndef", "#elif", "#if"] {
                if let Some(rest) = l.strip_prefix(word) {
                    used.extend(rest.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).map(String::from));
                }
            }
            let (off, body) = match l.strip_prefix("//") {
                Some(r) => (true, r.trim_start()),
                None => (false, l),
            };
            let (code_part, comment) = body.split_once("//").map_or((body, ""), |(c, m)| (c.trim(), m.trim()));
            let list = comment.strip_prefix('[').and_then(|c| c.split_once(']')).map(|(v, _)| v.split_whitespace().map(String::from).collect::<Vec<_>>());
            if let Some(def) = code_part.strip_prefix("#define") {
                let mut words = def.split_whitespace();
                let Some(name) = words.next().filter(|n| n.chars().all(|c| c.is_alphanumeric() || c == '_')) else { continue };
                let value: Vec<&str> = words.collect();
                if !seen.insert(name.to_string()) {
                    continue;
                }
                match (value.is_empty(), list) {
                    (true, _) => switches.push(Opt { name: name.into(), default: (!off).to_string(), values: Vec::new() }),
                    (false, Some(values)) if !off => p.options.push(Opt { name: name.into(), default: value.join(" "), values }),
                    _ => {}
                }
            } else if let (false, Some(values), Some(rest)) = (off, list, code_part.strip_prefix("const ")) {
                // const int shadowMapResolution = 2048; // [1024 2048 4096]
                let Some((left, right)) = rest.split_once('=') else { continue };
                let Some(name) = left.split_whitespace().last() else { continue };
                if seen.insert(name.to_string()) {
                    p.options.push(Opt { name: name.into(), default: right.trim().trim_end_matches(';').trim().to_string(), values });
                }
            }
        }
    }
    // An on/off define is a setting only when the pack asks whether it is on.
    p.options.extend(switches.into_iter().filter(|o| used.contains(&o.name)));

    // Words: English first, the player's language over it.
    let mut langs: Vec<&(String, String)> = files.iter().filter(|(n, _)| n.to_lowercase().contains("shaders/lang/")).collect();
    langs.sort_by_key(|(n, _)| !n.to_lowercase().ends_with("/en_us.lang"));
    for (_, text) in langs {
        p.words.extend(props(text).into_iter().map(|(k, v)| (k, crate::game::config::strip_codes(&v))));
    }

    // Screens, sliders and profiles.
    if let Some((_, text)) = files.iter().find(|(n, _)| n.to_lowercase().ends_with("shaders/shaders.properties")) {
        let all = props(text);
        let columns: HashMap<String, usize> = all.iter().filter_map(|(k, v)| Some((k.strip_suffix(".columns")?.to_string(), v.parse().ok()?))).collect();
        for (k, v) in &all {
            if k == "sliders" {
                p.sliders.extend(v.split_whitespace().map(String::from));
            } else if let Some(name) = k.strip_prefix("profile.") {
                let set = v.split_whitespace().filter_map(|w| match w.split_once('=') {
                    Some((o, val)) => Some((o.to_string(), val.to_string())),
                    None if w.starts_with("profile:") => None,
                    None => Some(w.strip_prefix('!').map_or((w.to_string(), "true".to_string()), |o| (o.to_string(), "false".to_string()))),
                });
                p.profiles.push((name.to_string(), set.collect()));
            } else if k == "screen" || (k.starts_with("screen.") && !k.ends_with(".columns")) {
                let name = k.strip_prefix("screen.").unwrap_or("").to_string();
                let items = v
                    .split_whitespace()
                    .map(|w| match w {
                        "<empty>" => Item::Empty,
                        "<profile>" => Item::Profile,
                        w if w.starts_with('[') && w.ends_with(']') => Item::Screen(w[1..w.len() - 1].to_string()),
                        w => Item::Opt(w.to_string()),
                    })
                    .collect();
                let cols = columns.get(k).copied().unwrap_or(2).clamp(1, 4);
                p.screens.insert(name, (items, cols));
            }
        }
    }
    // A pack without screens: all its settings on one.
    if !p.screens.contains_key("") {
        p.screens.insert(String::new(), (p.options.iter().map(|o| Item::Opt(o.name.clone())).collect(), 2));
    }
    Ok(p)
}

impl Pack {
    pub fn opt(&self, name: &str) -> Option<&Opt> {
        self.options.iter().find(|o| o.name == name)
    }

    /// What a screen shows: `*` stands for every setting no screen names.
    pub fn items(&self, screen: &str) -> Vec<Item> {
        let Some((items, _)) = self.screens.get(screen) else { return Vec::new() };
        let named: HashSet<&str> = self.screens.values().flat_map(|(i, _)| i).filter_map(|i| if let Item::Opt(n) = i { Some(n.as_str()) } else { None }).collect();
        items
            .iter()
            .flat_map(|i| match i {
                Item::Opt(n) if n == "*" => self.options.iter().filter(|o| !named.contains(o.name.as_str())).map(|o| Item::Opt(o.name.clone())).collect(),
                Item::Opt(n) if self.opt(n).is_none() => Vec::new(), // a name the pack does not define here
                i => vec![i.clone()],
            })
            .collect()
    }

    /// The settings some screen shows (Iris shows no others): for the search.
    pub fn on_screens(&self) -> Vec<&Opt> {
        let named: HashSet<&str> = self.screens.values().flat_map(|(i, _)| i).filter_map(|i| if let Item::Opt(n) = i { Some(n.as_str()) } else { None }).collect();
        let rest = named.contains("*");
        self.options.iter().filter(|o| rest || named.contains(o.name.as_str())).collect()
    }

    pub fn columns(&self, screen: &str) -> usize {
        self.screens.get(screen).map_or(2, |s| s.1)
    }

    fn word(&self, key: &str) -> Option<String> {
        self.words.get(key).filter(|w| !w.trim().is_empty()).cloned()
    }

    pub fn name_of(&self, opt: &str) -> String {
        self.word(&format!("option.{opt}")).unwrap_or_else(|| crate::game::config::readable(opt))
    }

    pub fn about(&self, opt: &str) -> Option<String> {
        self.word(&format!("option.{opt}.comment"))
    }

    pub fn value_name(&self, opt: &str, value: &str) -> String {
        match value {
            "true" | "false" => value.to_string(),
            v => self.word(&format!("value.{opt}.{v}")).unwrap_or_else(|| v.to_string()),
        }
    }

    pub fn screen_name(&self, screen: &str) -> String {
        self.word(&format!("screen.{screen}")).unwrap_or_else(|| crate::game::config::readable(screen))
    }

    /// What a part of the settings is about, if the pack says.
    pub fn screen_about(&self, screen: &str) -> Option<String> {
        self.word(&format!("screen.{screen}.comment"))
    }

    pub fn profile_name(&self, profile: &str) -> String {
        self.word(&format!("profile.{profile}")).unwrap_or_else(|| crate::game::config::readable(profile))
    }

    /// The value of every setting: the chosen one, or the pack's default.
    pub fn values(&self, chosen: &HashMap<String, String>) -> HashMap<String, String> {
        self.options.iter().map(|o| (o.name.clone(), chosen.get(&o.name).cloned().unwrap_or_else(|| o.default.clone()))).collect()
    }

    /// The profile all of whose settings have these values.
    pub fn profile_of(&self, values: &HashMap<String, String>) -> Option<&str> {
        self.profiles.iter().find(|(_, set)| set.iter().all(|(o, v)| self.opt(o).is_none() || values.get(o) == Some(v))).map(|(n, _)| n.as_str())
    }

    pub fn profile(&self, name: &str) -> Vec<(String, String)> {
        self.profiles.iter().find(|(n, _)| n == name).map(|(_, s)| s.iter().filter(|(o, _)| self.opt(o).is_some()).cloned().collect()).unwrap_or_default()
    }
}

/// The values chosen for a pack (its `.txt`).
pub fn chosen(text: &str) -> HashMap<String, String> {
    props(text).into_iter().collect()
}

/// The `.txt` with these values: only those that differ from the pack's defaults, as Iris writes it. Lines the
/// pack does not know (another version of it may) are kept.
pub fn settings_text(pack: &Pack, values: &HashMap<String, String>, old: &str) -> String {
    // Keep unrecognised properties verbatim, including duplicates, comments and continuation lines.
    let mut kept = String::new();
    let mut lines = old.split_inclusive('\n');
    while let Some(line) = lines.next() {
        let property = line.trim_start();
        let known = !property.starts_with(['!', '#']) && property.split_once('=').is_some_and(|(k, _)| pack.opt(k.trim()).is_some());
        let mut part = line;
        loop {
            if !known { kept.push_str(part); }
            if !part.trim_end().ends_with('\\') || property.starts_with(['!', '#']) { break; }
            let Some(next) = lines.next() else { break };
            part = next;
        }
    }
    let end = if old.contains("\r\n") { "\r\n" } else { "\n" };
    if !kept.is_empty() && !kept.ends_with('\n') { kept.push_str(end); }
    let mut edited = Vec::new();
    for o in &pack.options {
        if let Some(v) = values.get(&o.name).filter(|v| **v != o.default) {
            edited.push(format!("{}={v}", o.name));
        }
    }
    edited.sort();
    for line in edited { kept.push_str(&line); kept.push_str(end); }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(dir: &Path) -> PathBuf {
        let path = dir.join("tiny.zip");
        crate::testkit::zip(&path, &[
            (
                "shaders/lib/settings.glsl",
                "#define SHADOWS // Shadows on\n//#define BLOOM\n#define QUALITY 2 // [1 2 3]\n#define INTERNAL 4\n#define STRENGTH 0.5 // [0.25 0.5 0.75 1.0] how strong\nconst int shadowMapResolution = 2048; // [1024 2048 4096]\n#ifdef SHADOWS\n#endif\n#if defined BLOOM\n#endif\n",
            ),
            ("shaders/final.fsh", "#define QUALITY 3 // [3 4] a second definition: the first wins\n"),
            (
                "shaders/shaders.properties",
                "sliders = STRENGTH QUALITY\nscreen = <profile> <empty> [light] QUALITY\nscreen.light = SHADOWS BLOOM \\\n   STRENGTH shadowMapResolution NOT_HERE\nscreen.light.columns = 1\nprofile.low = QUALITY=1 !SHADOWS\nprofile.high = QUALITY=3 SHADOWS BLOOM\n",
            ),
            ("shaders/lang/en_US.lang", "option.SHADOWS=Shadows\noption.SHADOWS.comment=Sun shadows\nscreen.light=§eLight\nvalue.QUALITY.1=Low\nprofile.low=Low\n"),
            ("shaders/lang/ru_RU.lang", "option.SHADOWS=Тени\nscreen.light=Свет\n"),
        ]);
        path
    }

    #[test]
    fn reads_a_pack_as_iris_shows_it() {
        let dir = crate::testkit::temp("shaders");
        let p = read(&pack(&dir), "ru_ru").unwrap();
        let names: Vec<&str> = p.options.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["QUALITY", "STRENGTH", "shadowMapResolution", "SHADOWS", "BLOOM"], "INTERNAL is not asked about");
        assert_eq!(p.opt("QUALITY").unwrap().default, "2");
        assert_eq!(p.opt("BLOOM").unwrap().default, "false");
        assert!(p.opt("SHADOWS").unwrap().switch());
        assert_eq!(p.items(""), [Item::Profile, Item::Empty, Item::Screen("light".into()), Item::Opt("QUALITY".into())]);
        assert_eq!(p.items("light").len(), 4, "NOT_HERE is left out");
        assert_eq!(p.columns("light"), 1);
        assert_eq!(p.on_screens().len(), 5, "every one is on a screen here");
        assert!(p.sliders.contains("STRENGTH"));
        assert_eq!(p.name_of("SHADOWS"), "Тени", "the player's language");
        assert_eq!(p.about("SHADOWS").as_deref(), Some("Sun shadows"), "English when there is no translation");
        assert_eq!(p.screen_name("light"), "Свет");
        assert_eq!(p.value_name("QUALITY", "1"), "Low");
        assert_eq!(p.name_of("shadowMapResolution"), "Shadow map resolution");

        let mut values = p.values(&chosen("#Mon Nov 09\nQUALITY=3\nOLD_THING=1\n"));
        assert_eq!(values["QUALITY"], "3");
        assert_eq!(p.profile_of(&values), None);
        values.extend(p.profile("low"));
        assert_eq!(p.profile_of(&values), Some("low"));
        let text = settings_text(&p, &values, "#Mon Nov 09\nQUALITY=3\nOLD_THING=1\n");
        assert_eq!(text, "#Mon Nov 09\nOLD_THING=1\nQUALITY=1\nSHADOWS=false\n");
        assert_eq!(settings_file(Path::new("/g/shaderpacks/photon.zip")), Path::new("/g/shaderpacks/photon.zip.txt"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
