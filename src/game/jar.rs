//! What is inside a jar or a zipped pack: a mod's own description, a resource pack's, and the language files of
//! the game and of mods.

use crate::game::classes;
use crate::game::config::{Json, Val, strip_codes};
use crate::game::model::{Dep, Local, Part, Rules};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek};
use std::path::{Path, PathBuf};

/// No file inside a jar or a pack that Modivi reads (a mod's description, a pack's list, a language file) is near
/// this big: a bigger one is a trap in someone else's pack (a small file that unpacks into gigabytes), not read.
pub(crate) const ENTRY_LIMIT: u64 = 16 << 20;

/// A file inside a zip; None when it is not there or is bigger than any such file honestly is.
pub(crate) fn entry<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<Vec<u8>> {
    up_to(zip, name, ENTRY_LIMIT)
}

fn up_to<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str, limit: u64) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    zip.by_name(name).ok()?.take(limit + 1).read_to_end(&mut v).ok()?;
    (v.len() as u64 <= limit).then_some(v)
}

/// A mod packed inside a jar. Whole mods come so, pictures and all: Create Aeronautics is 24 MB there.
const PACKED_LIMIT: u64 = 64 << 20;

pub(super) fn inside<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<zip::ZipArchive<Cursor<Vec<u8>>>> {
    zip::ZipArchive::new(Cursor::new(up_to(zip, name, PACKED_LIMIT)?)).ok()
}

/// How deep jars packed in jars are read.
pub(super) const DEEP: u8 = 3;

/// JSON as mod authors write it: sometimes with a BOM or raw newlines inside strings. Only the first value counts, as
/// for the game and for Fabric Loader: neither looks at what comes after it (a brace too many).
pub(crate) fn json(bytes: &[u8]) -> Option<Value> {
    let s = String::from_utf8_lossy(bytes);
    let s = s.trim_start_matches('\u{feff}');
    let first = |s: &str| serde_json::Deserializer::from_str(s).into_iter().next()?.ok();
    first(s).or_else(|| first(&s.replace(['\n', '\r', '\t'], " ")))
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn strings(v: &Value) -> Vec<String> {
    match v {
        Value::String(x) => vec![x.clone()],
        Value::Array(a) => a.iter().filter_map(|x| x.as_str()).map(String::from).collect(),
        _ => vec![],
    }
}

// ---------- mod metadata ----------

const FABRIC: &str = "fabric.mod.json";
const QUILT: &str = "quilt.mod.json";
const NEOFORGE: &str = "META-INF/neoforge.mods.toml";
const FORGE: &str = "META-INF/mods.toml";
const JARJAR: &str = "META-INF/jarjar/metadata.json";

/// `Profile::reader` in two: the loader, and the side that is not this one ("client" in a server's folder).
fn side(reader: &str) -> (&str, &'static str) {
    reader.strip_suffix(" server").map_or((reader, "server"), |loader| (loader, "client"))
}

/// The descriptions a jar may have, in the order the game's loader (`Profile::reader`) looks for its own; it reads only
/// the first of them that is its own. One jar for several loaders has several, and each names what it needs there.
fn descriptions(reader: &str) -> [&'static str; 4] {
    match side(reader).0 {
        "quilt" => [QUILT, FABRIC, NEOFORGE, FORGE],
        "neoforge" => [NEOFORGE, FORGE, FABRIC, QUILT],
        "forge" | "neoforge 1.20.1" | "neoforge 1.20.4" => [FORGE, NEOFORGE, FABRIC, QUILT],
        _ => [FABRIC, QUILT, NEOFORGE, FORGE],
    }
}

/// What a mod's jar says about itself to the loader `reader` (`Profile::reader`; "": no matter which). Parts packed
/// inside it bigger than `skip` bytes are not opened (reading from the internet). What could not be read is told
/// (`Local::unread`): nobody may take it that nothing was there.
pub(crate) fn read_mod<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, l: &mut Local, depth: u8, skip: u64, reader: &str) {
    let top = depth == 0;
    let known = descriptions(reader);
    let here: Vec<&str> = known.into_iter().filter(|d| zip.index_for_name(d).is_some()).collect();
    // The rules of a mod packed inside count only where the loader takes it for its own.
    if here.len() > 1 || !top && [NEOFORGE, FORGE].iter().any(|d| here.contains(d)) {
        l.read_for = reader.into();
    }
    let parts = l.parts.len();
    // One that cannot be read says nothing: the next one is better than none.
    let told = here.iter().find_map(|d| description(zip, d, l, top, side(reader).1));
    let nested = told.unwrap_or_else(|| packed_by_forge(zip));
    if here.first() != known.first() {
        l.parts.truncate(parts);
    }
    if top {
        l.loaders = loaders(zip, &here, reader);
        // One file for all of them may have a description for Fabric alone: Forge takes it by its services.
        if !here.is_empty() && ![NEOFORGE, FORGE].iter().any(|d| here.contains(d)) {
            l.loaders.extend(services(zip, Vec::new()));
            if l.loaders.iter().any(|x| reader.starts_with(x.as_str()) && x.contains("forge")) {
                (l.depends, l.breaks) = Default::default(); // rules for the other loader
            }
        }
    }
    let bare = top && here.is_empty();
    let mut brought = Vec::new(); // the loaders of the mods in a jar that has no description itself

    l.packages.extend(packages(zip));
    let (content, things) = folders(zip);
    l.content.extend(content);
    l.things.extend(things);
    if let Some(list) = &mut l.classes {
        classes::note(list, zip, &nested);
    }
    for n in nested {
        if zip.index_for_name(&n).is_none() {
            continue; // listed, but not there: the loader does not find it either
        }
        let small = depth < DEEP && zip.by_name(&n).is_ok_and(|f| f.size() <= skip);
        let Some(bytes) = small.then(|| up_to(zip, &n, PACKED_LIMIT)).flatten() else {
            l.unread.push(n);
            continue;
        };
        if let Ok(mut z) = zip::ZipArchive::new(Cursor::new(bytes)) {
            read_mod(&mut z, l, depth + 1, skip, reader);
            if bare {
                let here: Vec<&str> = descriptions(reader).into_iter().filter(|d| z.index_for_name(d).is_some()).collect();
                brought.extend(loaders(&mut z, &here, reader));
            }
        } else if let Some(list) = &mut l.classes {
            classes::part(list);
        }
    }
    if bare {
        l.loaders = services(zip, brought);
        l.maven = !l.parts.is_empty();
    }
    if top && l.loaders.is_empty() {
        mcmod_info(zip, l);
    }
    if top {
        l.packages.sort();
        l.packages.dedup();
        l.content.sort();
        l.content.dedup();
        l.things.sort();
        l.things.dedup();
        l.classes = l.classes.take().map(|list| classes::tidy(&list));
    }
}

/// Reads one of a jar's descriptions, but for what is said of the `other` side alone ("server", "client"); the jars it
/// says are packed inside. None: it cannot be read.
fn description<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, file: &str, l: &mut Local, top: bool, other: &str) -> Option<Vec<String>> {
    match file {
        FABRIC => Some(fabric(&json(&entry(zip, FABRIC)?)?, l, top, other)),
        QUILT => Some(quilt(&json(&entry(zip, QUILT)?)?, l, top, other)),
        _ => forge(zip, file, l, top, other).then(|| packed_by_forge(zip)),
    }
}

/// The jars Forge and NeoForge load from inside this one.
fn packed_by_forge<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> Vec<String> {
    let listed = entry(zip, JARJAR).and_then(|b| json(&b)).unwrap_or_default();
    let mut jars: Vec<String> = listed["jars"].as_array().into_iter().flatten().filter_map(|x| x["path"].as_str()).map(String::from).collect();
    if jars.is_empty() {
        // Sinytra Connector for 1.20.1 has its mod there without a list, and finds it itself.
        jars = zip.file_names().flatten().filter(|n| n.starts_with("META-INF/jarjar/") && n.ends_with("-mod.jar")).map(|n| n.into_owned()).collect();
    }
    jars
}

/// The loaders a jar has a description for. NeoForge read Forge's file too up to 1.20.4: a mod in it is for NeoForge
/// when it asks for it. NeoForge for 1.20.1 runs Forge's mods as they are.
fn loaders<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, here: &[&str], reader: &str) -> Vec<String> {
    let (reader, _) = side(reader);
    let mut out = Vec::new();
    for d in here {
        match *d {
            FABRIC => out.push("fabric"),
            QUILT => out.push("quilt"),
            NEOFORGE => out.push("neoforge"),
            _ => {
                let text = entry(zip, FORGE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
                let asks = |id: &str| toml_deps(&text).any(|d| d == id);
                match (asks("forge"), asks("neoforge")) {
                    (false, true) => out.push("neoforge"),
                    (false, false) if reader.starts_with("neoforge ") => out.extend(["forge", "neoforge"]),
                    _ if reader == "neoforge 1.20.1" => out.extend(["forge", "neoforge"]),
                    _ => out.push("forge"),
                }
            }
        }
    }
    let mut seen = HashSet::new();
    // As they were always listed, whichever was read.
    let mut out: Vec<String> = out.into_iter().filter(|l| seen.insert(*l)).map(String::from).collect();
    out.sort_by_key(|l| ["fabric", "quilt", "neoforge", "forge"].iter().position(|k| k == l));
    out
}

/// The ids a `mods.toml` has rules about.
fn toml_deps(text: &str) -> impl Iterator<Item = String> {
    let deps = text.parse::<toml::Table>().ok().and_then(|mut t| t.remove("dependencies"));
    let lists = match deps {
        Some(toml::Value::Table(t)) => t.into_iter().filter_map(|(_, v)| v.as_array().cloned()).flatten().collect(),
        _ => Vec::new(),
    };
    lists.into_iter().filter_map(|d: toml::Value| Some(d.get("modId")?.as_str()?.to_string()))
}

/// The loaders of a jar that has no description and is loaded all the same: Forge and NeoForge take one whose manifest
/// says what it is to them (`FMLModType`: libraries, languages mods are written in), and one that is a part of the loader
/// itself (`META-INF/services`). `inside`: the loaders of the mods packed in it, which tell best whose it is.
fn services<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, inside: Vec<String>) -> Vec<String> {
    let parts = |of: &str| zip.file_names().flatten().any(|n| n.strip_prefix("META-INF/services/").is_some_and(|n| n.starts_with(of)));
    let (forge, neoforge) = (parts("net.minecraftforge."), parts("net.neoforged."));
    let launcher = parts("cpw.mods.modlauncher.");
    if !forge && !neoforge && !launcher && manifest(zip, "FMLModType").is_empty() {
        return Vec::new();
    }
    let mut own: Vec<String> = [(forge, "forge"), (neoforge, "neoforge")].into_iter().filter(|(p, _)| *p).map(|(_, l)| l.into()).collect();
    if own.is_empty() {
        own = inside.into_iter().filter(|l| l == "forge" || l == "neoforge").collect();
        own.sort();
        own.dedup();
    }
    if own.is_empty() { vec!["forge".into(), "neoforge".into()] } else { own }
}

/// Rollbacks need each nested mod's own rules, unlike the ordinary scan that only needs
/// its provided ids. Plain Java libraries have no mod descriptor and contribute no rules.
pub(super) fn checked_mod(path: &Path, reader: &str) -> Option<(Local, Vec<Local>)> {
    let mut parts = Vec::new();
    let mut zip = open_jar(path)?;
    let local = checked_part(&mut zip, reader, 0, &mut parts)?;
    Some((local, parts))
}

fn checked_part<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, reader: &str, depth: usize, parts: &mut Vec<Local>) -> Option<Local> {
    let mut local = Local::default();
    let loader = reader.split(' ').next().unwrap_or_default();
    let other = side(reader).1;
    let has = |name: &str| zip.file_names().flatten().any(|n| n == name);
    let here: Vec<&str> = descriptions(reader).into_iter().filter(|d| has(d)).collect();
    let (fabric_file, quilt_file) = (here.contains(&FABRIC), here.contains(&QUILT));
    let toml_file = here.iter().copied().find(|d| [NEOFORGE, FORGE].contains(d));
    let forge_file = toml_file.is_some();
    let jarjar = has(JARJAR);
    let mut nested = Vec::new();
    if quilt_file && (loader == "quilt" || (!fabric_file && !forge_file)) {
        let q = json(&entry(zip, "quilt.mod.json")?)?;
        let meta = &q["quilt_loader"];
        for field in ["depends", "breaks"] {
            if let Some(rules) = meta.get(field) {
                for rule in rules.as_array()? {
                    if !rule.is_string() && (rule["id"].as_str().is_none() || rule.get("unless").is_some()
                        || rule.get("versions").is_some_and(|v| !simple_range(v))) { return None; }
                }
            }
        }
        if let Some(jars) = meta.get("jars") && !jars.as_array()?.iter().all(Value::is_string) { return None; }
        nested = quilt(&q, &mut local, true, other);
    } else if fabric_file && (matches!(loader, "fabric" | "quilt") || !forge_file) {
        let j = json(&entry(zip, "fabric.mod.json")?)?;
        for field in ["depends", "breaks", "conflicts"] {
            if let Some(rules) = j.get(field) && !rules.as_object()?.values().all(simple_range) { return None; }
        }
        if let Some(jars) = j.get("jars") && !jars.as_array()?.iter().all(|v| v["file"].is_string()) { return None; }
        nested = fabric(&j, &mut local, true, other);
    } else if let Some(file) = toml_file {
        // The shared parser attributes rules to the first mod. Refuse a second rule set
        // that it cannot represent instead of treating a partial check as conclusive.
        let table = String::from_utf8(entry(zip, file)?).ok()?.parse::<toml::Table>().ok()?;
        forge(zip, file, &mut local, true, other);
        if let Some(deps) = table.get("dependencies") {
            for (id, rules) in deps.as_table()? {
                if id != &local.id { return None; }
                for rule in rules.as_array()? {
                    rule.get("modId")?.as_str()?;
                    if let Some(v) = rule.get("versionRange") { v.as_str()?; }
                    match rule.get("type").and_then(toml::Value::as_str) {
                        Some("required" | "optional" | "discouraged" | "incompatible") => {}
                        None if file == NEOFORGE || rule.get("mandatory").is_some_and(toml::Value::is_bool) => {}
                        _ => return None,
                    }
                }
            }
        }
        if jarjar {
            let j = json(&entry(zip, JARJAR)?)?;
            for part in j["jars"].as_array()? {
                nested.push(part["path"].as_str()?.to_string());
            }
        }
    } else if depth > 0 {
        return Some(local);
    }
    local.loaders = loaders(zip, &here, reader);
    if local.id.is_empty() || local.version.is_empty() { return None; }
    if !local.loaders.iter().any(|l| super::model::runs_on(l, loader)) || local.env == other {
        return Some(local);
    }
    local.packages = packages(zip);
    for file in nested {
        if depth >= 3 || parts.len() >= 1024 { return None; }
        let mut child = inside(zip, &file)?;
        let part = checked_part(&mut child, reader, depth + 1, parts)?;
        if part.env != other && part.loaders.iter().any(|l| super::model::runs_on(l, loader)) {
            parts.push(part);
        }
    }
    Some(local)
}

fn simple_range(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.trim().is_empty())
        || v.as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|s| s.as_str().is_some_and(|s| !s.trim().is_empty())))
}

/// `fabric.mod.json`: who the mod is (for the jar itself, `top`) and what it provides. The jars packed in it.
fn fabric(j: &Value, l: &mut Local, top: bool, other: &str) -> Vec<String> {
    let (id, ver) = (s(&j["id"]), s(&j["version"]));
    if top {
        (l.id, l.name, l.version) = (id.clone(), s(&j["name"]), ver.clone());
        l.env = j["environment"].as_str().unwrap_or("*").into();
        l.depends = fabric_deps(&j["depends"]);
        l.breaks = fabric_deps(&j["breaks"]);
        l.conflicts = fabric_deps(&j["conflicts"]);
        l.mixins = j["mixins"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m.as_str().or(m["config"].as_str()))
            .map(String::from)
            .collect();
        l.description = s(&j["description"]);
        l.license = strings(&j["license"]).join(", ");
        l.authors = people(&j["authors"]);
        l.links = links(&j["contact"]);
        let mm = &j["custom"]["modmenu"];
        l.parent = mm["parent"].as_str().or(mm["parent"]["id"].as_str()).unwrap_or("").to_string();
        l.library = strings(&mm["badges"]).iter().any(|b| b == "library");
        l.optional = [&j["recommends"], &j["suggests"]].iter().flat_map(|v| v.as_object().into_iter().flatten()).map(|(k, _)| k.clone()).collect();
    }
    // A part packed inside for servers only (Voxy carries a stand-in that calls itself Sodium) is not loaded
    // in the game, so it provides nothing there; nor on a server one for the game only.
    if !top && j["environment"].as_str() == Some(other) {
        return Vec::new();
    }
    provide(l, &id, &ver);
    for p in strings(&j["provides"]) {
        provide(l, &p, &ver);
    }
    j["jars"].as_array().into_iter().flatten().filter_map(|x| x["file"].as_str()).map(String::from).collect()
}

/// `quilt.mod.json`: who the mod is (for the jar itself, `top`) and what it provides. The jars packed in it.
fn quilt(q: &Value, l: &mut Local, top: bool, other: &str) -> Vec<String> {
    let ql = &q["quilt_loader"];
    let (id, ver) = (s(&ql["id"]), s(&ql["version"]));
    let env = match q["minecraft"]["environment"].as_str() {
        Some("dedicated_server") => "server",
        e => e.unwrap_or("*"),
    };
    if !top && env == other {
        return Vec::new(); // as in `fabric`
    }
    if top {
        (l.id, l.name, l.version) = (id.clone(), s(&ql["metadata"]["name"]), ver.clone());
        l.env = env.into();
        (l.depends, l.optional) = quilt_deps(&ql["depends"]);
        l.breaks = quilt_deps(&ql["breaks"]).0;
        l.mixins = strings(&q["mixin"]);
        let meta = &ql["metadata"];
        l.description = s(&meta["description"]);
        l.license = strings(&meta["license"]).join(", ");
        l.authors = meta["contributors"].as_object().into_iter().flatten().map(|(k, _)| k.clone()).collect();
        l.links = links(&meta["contact"]);
        l.parent = q["modmenu"]["parent"].as_str().or(q["modmenu"]["parent"]["id"].as_str()).unwrap_or("").to_string();
        l.library = strings(&q["modmenu"]["badges"]).iter().any(|b| b == "library");
    }
    provide(l, &id, &ver);
    for p in ql["provides"].as_array().into_iter().flatten() {
        match p {
            Value::String(x) => provide(l, x, &ver),
            _ => provide(l, &s(&p["id"]), p["version"].as_str().unwrap_or(&ver)),
        }
    }
    strings(&ql["jars"])
}

/// NeoForge's `neoforge.mods.toml` or Forge's `mods.toml` (`file`): the mods in the jar and what they provide; for the
/// jar itself (`top`), who its first mod is and what that one needs, breaks and does not like; for one packed inside, the
/// same of all its mods (`Local::parts`). False: it cannot be read.
fn forge<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, file: &str, l: &mut Local, top: bool, other: &str) -> bool {
    let Some(t) = entry(zip, file).and_then(|b| String::from_utf8_lossy(&b).parse::<toml::Table>().ok()) else { return false };
    let get = |v: &toml::Value, k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let mods = t.get("mods").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let client = t.get("clientSideOnly").and_then(|v| v.as_bool()) == Some(true);
    for m in &mods {
        let mut ver = get(m, "version");
        if ver.contains("${") {
            ver = manifest(zip, "Implementation-Version");
        }
        let id = get(m, "modId");
        provide(l, &id, &ver);
        // A server's Forge leaves out a mod for the game alone.
        if !top && !(other == "client" && client) {
            let rules = forge_rules(&t, &id, file, other).0;
            if [&rules.depends, &rules.bounds, &rules.breaks, &rules.conflicts].iter().any(|r| !r.is_empty()) {
                l.parts.push(Part { id: id.clone(), version: ver.clone(), rules });
            }
        }
        if top && l.id.is_empty() {
            (l.id, l.name, l.version, l.maven) = (id, get(m, "displayName"), ver, true);
            // Forge's word; NeoForge has none for the whole file.
            l.env = if client { "client" } else { "*" }.into();
            l.description = get(m, "description").trim().to_string();
            l.authors = get(m, "authors").split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
            l.license = t.get("license").and_then(|v| v.as_str()).unwrap_or("").to_string();
            for (k, label) in [("displayURL", Link::Site), ("issueTrackerURL", Link::Issues)] {
                if let Some(u) = m.get(k).or(t.get(k)).and_then(|v| v.as_str()).filter(|u| u.starts_with("http")) {
                    l.links.push((label, u.into()));
                }
            }
        }
    }
    if top {
        l.mixins.extend(t.get("mixins").and_then(|v| v.as_array()).into_iter().flatten().map(|m| get(m, "config")));
        // The language a mod is written in comes from another mod (Kotlin for Forge), named only here.
        l.optional.extend(t.get("modLoader").and_then(|v| v.as_str()).filter(|m| !["javafml", "lowcodefml"].contains(m)).map(String::from));
    }
    if top && l.maven {
        let (rules, optional) = forge_rules(&t, &l.id, file, other);
        l.depends.extend(rules.depends);
        l.bounds.extend(rules.bounds);
        l.breaks.extend(rules.breaks);
        l.conflicts.extend(rules.conflicts);
        l.optional.extend(optional);
    }
    true
}

/// What the mod `id` of a `mods.toml` (`t`, read from `file`) asks of others, but for the `other` side alone; and the ids
/// of those it may use.
fn forge_rules(t: &toml::Table, id: &str, file: &str, other: &str) -> (Rules, Vec<String>) {
    let get = |v: &toml::Value, k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let (mut rules, mut optional) = (Rules::default(), Vec::new());
    for d in t.get("dependencies").and_then(|d| d.get(id)).and_then(|v| v.as_array()).into_iter().flatten() {
        if get(d, "side").eq_ignore_ascii_case(other) {
            continue;
        }
        let dep = Dep { id: get(d, "modId"), any: vec![get(d, "versionRange")] };
        // In NeoForge's own file a rule without a type is a need, whatever Forge's old `mandatory` next to it says.
        let required = file == NEOFORGE || d.get("mandatory").and_then(|v| v.as_bool()).unwrap_or(false);
        match get(d, "type").to_lowercase().as_str() {
            "required" => rules.depends.push(dep),
            "incompatible" => rules.breaks.push(dep),
            "discouraged" => rules.conflicts.push(dep),
            "" if required => rules.depends.push(dep),
            _ => {
                optional.push(dep.id.clone());
                // Any other text of a range lets every version in.
                if dep.any[0].trim_start().starts_with(['[', '(']) {
                    rules.bounds.push(dep);
                }
            }
        }
    }
    (rules, optional)
}

/// The `mcmod.info` of mods for Forge up to 1.12, which that Forge only shows: the names in it, and nothing to check by.
/// So neither the id nor the loader is taken, and the checks go on as for a jar that says nothing of itself.
/// It is a list, or an object with the list in `modList`. What the author's build left unfilled is not shown.
fn mcmod_info<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, l: &mut Local) {
    let Some(j) = entry(zip, "mcmod.info").and_then(|b| json(&b)) else { return };
    let list = j.as_array().or(j["modList"].as_array()).map_or(&[][..], |v| v);
    // Parts of one mod name the main one as their `parent`.
    let Some(m) = list.iter().find(|m| s(&m["parent"]).is_empty()).or(list.first()) else { return };
    let filled = |text: &str| {
        let text = strip_codes(text).trim().to_string();
        let blank = text.contains("${") || (text.len() > 2 && ['@', '%'].iter().any(|&c| text.starts_with(c) && text.ends_with(c)));
        if blank { String::new() } else { text }
    };
    l.name = filled(&s(&m["name"]));
    l.version = Some(filled(&s(&m["version"]))).filter(|v| !v.is_empty()).unwrap_or_else(|| filled(&manifest(zip, "Implementation-Version")));
    l.description = filled(&s(&m["description"]));
    let authors = ["authorList", "authors"].into_iter().map(|k| strings(&m[k])).find(|a| !a.is_empty()).unwrap_or_default();
    l.authors = authors.iter().flat_map(|a| a.split(',')).map(filled).filter(|a| !a.is_empty()).collect();
    let site = s(&m["url"]);
    if site.starts_with("http") {
        l.links.push((Link::Site, site));
    }
}

fn provide(l: &mut Local, id: &str, ver: &str) {
    if id.is_empty() {
        return;
    }
    l.provides.push((id.into(), ver.into()));
    if id == "fabric-api" {
        l.provides.push(("fabric".into(), ver.into())); // old name of Fabric API
    }
}

/// What the jar's manifest says under `name`; empty when it does not.
fn manifest<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> String {
    let m = entry(zip, "META-INF/MANIFEST.MF").unwrap_or_default();
    let m = String::from_utf8_lossy(&m);
    m.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(':')).unwrap_or("").trim().to_string()
}

/// Fabric authors: plain names or {"name": ...}.
fn people(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|a| a.as_str().or(a["name"].as_str())).map(String::from).collect()
}

/// Keep the kind in the scan cache. The window may change language before the next scan finishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Link {
    Site,
    Sources,
    Issues,
}

impl Link {
    pub fn label(self) -> String {
        match self {
            Self::Site => t!("jar-link-site"),
            Self::Sources => t!("jar-link-sources"),
            Self::Issues => t!("jar-link-issues"),
        }
    }
}

#[test]
fn cached_contacts_follow_the_window() {
    let contact = serde_json::json!({"sources":"https://example.org/src","issues":"https://example.org/issues"});
    let saved = serde_json::to_vec(&Local { links: links(&contact), ..Default::default() }).unwrap();
    let local: Local = serde_json::from_slice(&saved).unwrap();
    crate::i18n::in_english(|| {
        assert_eq!(local.links[0].0.label(), "Source code");
        assert_eq!(super::model::mod_page(&local).as_deref(), Some("https://example.org/src"));
    });
}

/// The "contact" block shared by Fabric and Quilt.
fn links(contact: &Value) -> Vec<(Link, String)> {
    [("homepage", Link::Site), ("sources", Link::Sources), ("issues", Link::Issues)]
        .into_iter()
        .filter_map(|(k, label)| contact[k].as_str().filter(|u| u.starts_with("http")).map(|u| (label, u.to_string())))
        .collect()
}

pub(super) fn fabric_deps(v: &Value) -> Vec<Dep> {
    v.as_object().into_iter().flatten().map(|(id, r)| Dep { id: id.clone(), any: strings(r) }).collect()
}

/// What a Quilt description needs, and what it only may use. A need another mod may stand in for (`unless`, a list of
/// several) is among the latter: which one is there cannot be told from this file alone.
pub(super) fn quilt_deps(v: &Value) -> (Vec<Dep>, Vec<String>) {
    let (mut needs, mut may) = (Vec::new(), Vec::new());
    let id = |d: &Value| s(d.get("id").unwrap_or(d)).rsplit(':').next().unwrap_or("").to_string();
    for d in v.as_array().into_iter().flatten() {
        // Any version, when what is there cannot be said as a plain list of ranges.
        let any = match &d["versions"] {
            Value::Object(o) => o.get("any").filter(|v| v.as_array().is_some_and(|a| a.iter().all(Value::is_string))).map(strings).unwrap_or_default(),
            v => strings(v),
        };
        match d {
            Value::Array(several) => may.extend(several.iter().map(id)),
            _ if d["optional"] == true || !d["unless"].is_null() => may.push(id(d)),
            _ => needs.push(Dep { id: id(d), any: any.iter().map(|v| quilt_range(v)).collect() }),
        }
    }
    (needs, may)
}

/// A version alone means «this one or a newer one of the same first number» to Quilt, and only itself to Fabric.
fn quilt_range(v: &str) -> String {
    let numbers = v.split(['-', '+']).next().unwrap_or("").split('.').all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    if numbers { format!("^{v}") } else { v.into() }
}

/// Package prefixes (up to 4 levels, like `net.caffeinemc.mods.sodium`) of the classes in a jar.
fn packages<R: Read + Seek>(zip: &zip::ZipArchive<R>) -> Vec<String> {
    let mut set = HashSet::new();
    for n in zip.file_names().flatten() {
        if !n.ends_with(".class") || n.starts_with("META-INF") {
            continue;
        }
        let dirs: Vec<&str> = n.split('/').collect();
        let dirs = &dirs[..dirs.len() - 1];
        if dirs.len() >= 2 {
            set.insert(dirs[..dirs.len().min(4)].join("."));
        }
    }
    set.into_iter().collect()
}

/// "assets/trinkets/…", "data/trinkets/…" -> "trinkets": where a mod's things may live, when not under its id.
/// The namespaces under assets/ and data/, and those of them with blocks, items or creatures of their own: their
/// shapes and pictures (blockstates, item models, creature textures) are there.
fn folders<R: Read + Seek>(zip: &zip::ZipArchive<R>) -> (Vec<String>, Vec<String>) {
    const THINGS: [&str; 4] = ["blockstates/", "models/item/", "items/", "textures/entity/"];
    let (mut all, mut things) = (HashSet::new(), HashSet::new());
    for n in zip.file_names().flatten() {
        let (assets, rest) = match n.strip_prefix("assets/") {
            Some(rest) => (true, rest),
            None => match n.strip_prefix("data/") {
                Some(rest) => (false, rest),
                None => continue,
            },
        };
        let Some((ns, inner)) = rest.split_once('/').filter(|(ns, _)| !ns.is_empty() && *ns != "minecraft") else { continue };
        if assets && THINGS.iter().any(|t| inner.starts_with(t)) {
            things.insert(ns.to_string());
        }
        all.insert(ns.to_string());
    }
    (all.into_iter().collect(), things.into_iter().collect())
}

// ---------- resource packs ----------

pub(crate) fn pack_meta(b: &[u8], l: &mut Local) {
    let Some(j) = json(b) else {
        l.problem = t!("jar-file-bad-mcmeta");
        return;
    };
    l.formats = formats(&j["pack"]);
}

/// The formats a pack, or a part of one (`overlays`), says it is for. A format is a number or [major, minor]; an upper bound
/// without minor means "any minor".
pub(crate) fn formats(p: &Value) -> Formats {
    let one = |v: &Value, hi: bool| -> Option<Format> {
        let any_minor = if hi { u32::MAX } else { 0 };
        match v {
            Value::Number(n) => Some((n.as_f64()? as u32, any_minor)),
            Value::Array(a) => Some((a.first()?.as_u64()? as u32, a.get(1).and_then(|x| x.as_u64()).map_or(any_minor, |x| x as u32))),
            _ => None,
        }
    };
    let range = |v: &Value| -> Option<(Format, Format)> {
        match v {
            Value::Array(a) if a.len() == 2 => Some((one(&a[0], false)?, one(&a[1], true)?)),
            Value::Object(_) => Some((one(&v["min_inclusive"], false)?, one(&v["max_inclusive"], true)?)),
            Value::Number(_) => Some((one(v, false)?, one(v, true)?)),
            _ => None,
        }
    };
    let many = range(&p["supported_formats"]).or_else(|| range(&p["formats"]));
    Formats { one: range(&p["pack_format"]), many, least: one(&p["min_format"], false), most: one(&p["max_format"], true) }
}

/// A format of packs: its number, and the smaller one after the dot.
pub type Format = (u32, u32);

/// Which formats a pack says it is for: `pack_format`, `supported_formats`, `min_format` and `max_format`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Formats {
    pub one: Option<(Format, Format)>,
    pub many: Option<(Format, Format)>,
    pub least: Option<Format>,
    pub most: Option<Format>,
}

/// The first resource format of a game that reads `supported_formats` (1.20.2), and of one that reads `min_format` and
/// `max_format` (1.21.9). Below 15 a pack for several versions is an error to the newer game.
const SEVERAL: u32 = 16;
const BOUNDS: u32 = 65;
const FIRST: u32 = 15;

impl Formats {
    /// The formats it is for, as its author wrote them.
    pub fn range(&self) -> Option<(Format, Format)> {
        self.least.zip(self.most).or(self.many).or(self.one)
    }

    /// The same, as far as the game with packs of format `game` reads it.
    pub fn read_by(&self, game: Format) -> Option<(Format, Format)> {
        if game.0 >= BOUNDS { self.range() } else if game.0 >= SEVERAL { self.many.or(self.one) } else { self.one }
    }

    /// Does the game with resource packs of format `game` take this resource pack for its own? As the game itself
    /// decides it (`PackMetadataSection`, `PackCompatibility`; read in 1.20.1, 1.21.1 and 26.3): a pack it does not
    /// take is switched off at the start, unless the player agreed to it. A pack that says it wrongly is not taken.
    pub fn fit(&self, game: Format) -> bool {
        let major = |r: Option<(Format, Format)>| r.map(|(lo, hi)| (lo.0, hi.0));
        let (one, many) = (self.one.map(|(lo, _)| lo.0), major(self.many));
        let within = |n: u32, (lo, hi): (u32, u32)| lo <= n && n <= hi;
        if game.0 < BOUNDS {
            // `supported_formats` that leave `pack_format` out are passed over.
            let many = many.filter(|&m| game.0 >= SEVERAL && one.is_some_and(|o| within(o, m)));
            return many.map_or(one == Some(game.0), |m| within(game.0, m));
        }
        let (Some(least), Some(most)) = (self.least, self.most) else { return false };
        let main = one.map(|o| o >= FIRST && within(o, (least.0, most.0)));
        let said = if least.0 >= BOUNDS {
            many.is_none() && main != Some(false)
        } else {
            // For the games before too: these need their own two fields, and the same formats in them.
            main == Some(true) && many.is_some_and(|m| m.0 == least.0 && (m.1 == most.0 || m.1 == BOUNDS - 1))
        };
        said && least <= game && game <= most
    }
}

/// Files under `assets/` in a zipped pack (unpacked folders are skipped — rare, and slow to walk).
pub(crate) fn asset_names(path: &Path) -> HashSet<String> {
    open_jar(path)
        .map(|z| {
            z.file_names()
                .flatten()
                .filter(|n| n.starts_with("assets/") && !n.ends_with('/'))
                .map(|n| n.into_owned())
                .collect()
        })
        .unwrap_or_default()
}

// ---------- language files: the game's and the mods' ----------

pub type Jar = zip::ZipArchive<BufReader<File>>;

/// A jar or any zip, opened to read what is inside. None: no such file, or not a zip.
pub fn open_jar(path: &Path) -> Option<Jar> {
    zip::ZipArchive::new(BufReader::new(File::open(path).ok()?)).ok()
}

/// What the mod in this file calls itself.
pub(crate) fn mod_name(path: &Path) -> Option<String> {
    let mut l = Local::default();
    read_mod(&mut open_jar(path)?, &mut l, 0, 0, "");
    Some(l.name).filter(|n| !n.is_empty())
}

/// Where a file's bytes lie in a zip: read later without the zip's whole listing, which for the game's jar holds tens of
/// thousands of names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stored {
    pub start: u64,
    pub packed: u32,
    pub size: u32,
    pub deflated: bool,
}

/// The files of a zip that `wanted` names, each with where it lies: stored or deflated (no other packing is read), and no
/// bigger than `most`, packed or not (`read_stored` takes the packed size on the zip's word).
pub(crate) fn stored(path: &Path, most: u64, mut wanted: impl FnMut(&str) -> bool) -> Vec<(String, Stored)> {
    let mut out = Vec::new();
    let Some(mut z) = open_jar(path) else { return out };
    for i in 0..z.len() {
        let Ok(e) = z.by_index_raw(i) else { continue };
        let deflated = match e.compression() {
            zip::CompressionMethod::Stored => false,
            zip::CompressionMethod::Deflated => true,
            _ => continue,
        };
        let (Ok(packed), Ok(size), Ok(name), Some(start)) = (u32::try_from(e.compressed_size()), u32::try_from(e.size()), e.name(), e.data_start()) else { continue };
        if size as u64 <= most && packed as u64 <= most && wanted(&name) {
            out.push((name.to_string(), Stored { start, packed, size, deflated }));
        }
    }
    out
}

/// A file of a zip, where `stored` found it; None when the zip changed since.
pub(crate) fn read_stored(path: &Path, s: &Stored) -> Option<Vec<u8>> {
    let mut f = File::open(path).ok()?;
    std::io::Seek::seek(&mut f, std::io::SeekFrom::Start(s.start)).ok()?;
    let mut raw = vec![0u8; s.packed as usize];
    f.read_exact(&mut raw).ok()?;
    if !s.deflated {
        return (raw.len() == s.size as usize).then_some(raw);
    }
    let mut out = Vec::with_capacity(s.size as usize);
    flate2::read::DeflateDecoder::new(&raw[..]).take(s.size as u64 + 1).read_to_end(&mut out).ok()?;
    (out.len() == s.size as usize).then_some(out)
}

/// The jars packed in this one (and in those) that have some file `wanted`, read into memory: a mod's libraries, whose models
/// and pictures the mod builds on.
pub(crate) fn packed<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, wanted: &dyn Fn(&str) -> bool, depth: u8) -> Vec<zip::ZipArchive<Cursor<Vec<u8>>>> {
    let names: Vec<String> = zip.file_names().flatten().filter(|n| n.starts_with("META-INF/") && n.ends_with(".jar")).map(|n| n.into_owned()).collect();
    let mut out = Vec::new();
    for n in names {
        let Some(mut z) = entry(zip, &n).and_then(|b| zip::ZipArchive::new(Cursor::new(b)).ok()) else { continue };
        if depth < 3 {
            out.extend(packed(&mut z, wanted, depth + 1));
        }
        if z.file_names().flatten().any(|f| wanted(&f)) {
            out.push(z);
        }
    }
    out
}

/// A language file: key -> text. Read as the game reads them: a raw line break inside a text is fine (as
/// `json` takes it), and so are comments (JSON5). Mods have both.
pub fn lang_map(bytes: &[u8]) -> HashMap<String, String> {
    if let Some(serde_json::Value::Object(m)) = json(bytes) {
        return m.into_iter().filter_map(|(k, v)| Some((k, v.as_str()?.to_string()))).collect();
    }
    let entries = Json::new(&String::from_utf8_lossy(bytes)).document().unwrap_or_default();
    entries
        .into_iter()
        .filter_map(|e| match (e.val, &e.path[..]) {
            (Val::Text(v), [k]) => Some((k.clone(), v)),
            _ => None,
        })
        .collect()
}

/// A mod's words in one language ("en_us"): its `assets/*/lang/<lang>.json`, all namespaces together.
pub fn jar_lang(zip: &mut Jar, lang: &str) -> HashMap<String, String> {
    let end = format!("/lang/{lang}.json");
    let files: Vec<String> = zip.file_names().flatten().filter(|n| n.starts_with("assets/") && n.ends_with(&end)).map(|n| n.into_owned()).collect();
    let mut out = HashMap::new();
    for f in files {
        if let Some(bytes) = entry(zip, &f) {
            out.extend(lang_map(&bytes));
        }
    }
    out
}

/// The game's own language file for `code`: English is in the game's jar (wherever the launcher keeps it), the
/// others are in the launcher's asset store. The asset index is big (hundreds of KB): its one entry is found as
/// text.
pub fn game_lang(root: &Path, p: &crate::game::model::Profile, code: &str) -> Option<Vec<u8>> {
    if code == "en_us" {
        let jar = p.game_jar(root);
        return entry(&mut open_jar(&jar)?, "assets/minecraft/lang/en_us.json");
    }
    let text = |p: PathBuf| std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
    let root = &p.launcher_home(root); // the launcher keeps the versions and the assets, not the game folder of its own
    let version = text(root.join("versions").join(&p.mc).join(format!("{}.json", p.mc)))?;
    // Old games name their index with dots ("1.18"); a separator or a disk ("C:x", which `join` puts in place of the
    // whole path on Windows) would lead out of the folder.
    let index = json_str(&version[version.find("\"assetIndex\"")?..], "id").filter(|i| crate::game::scan::plain_name(i))?;
    let objects = text(root.join("assets").join("indexes").join(format!("{index}.json")))?;
    let hash = json_str(&objects[objects.find(&format!("\"minecraft/lang/{code}.json\""))?..], "hash")?;
    if hash.len() < 3 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    std::fs::read(root.join("assets").join("objects").join(&hash[..2]).join(&hash)).ok()
}

/// The string in `"key": "…"` of JSON text, found without building the whole tree: language files and the
/// asset index are big, and only one entry is wanted.
pub fn json_str(text: &str, key: &str) -> Option<String> {
    let at = text.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    let b = rest.as_bytes();
    if b.first() != Some(&b'"') {
        return None;
    }
    let mut i = 1;
    while i < b.len() && b[i] != b'"' {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    serde_json::from_str(rest.get(..=i)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::jar as made;

    fn told(files: &[(&str, &[u8])], reader: &str) -> Local {
        let mut l = Local::default();
        read_mod(&mut zip::ZipArchive::new(Cursor::new(made(files))).unwrap(), &mut l, 0, u64::MAX, reader);
        l
    }

    fn needs(l: &Local) -> Vec<&str> {
        l.depends.iter().map(|d| d.id.as_str()).collect()
    }

    /// One jar for several loaders names other needs to each: only what the game's own loader reads counts.
    #[test]
    fn a_loader_reads_its_own_description() {
        let toml = |need: &str| format!("[[mods]]\nmodId = \"a\"\nversion = \"1\"\n[[dependencies.a]]\nmodId = \"{need}\"\nmandatory = true\nversionRange = \"[1,)\"");
        let (forge, neoforge) = (toml("forge"), toml("neoforge"));
        let files: [(&str, &[u8]); 4] = [
            (FABRIC, br#"{"id":"a","version":"1","depends":{"fabric-api":"*"}}"#),
            (QUILT, br#"{"quilt_loader":{"id":"a","version":"1","depends":["qsl"]}}"#),
            (NEOFORGE, neoforge.as_bytes()),
            (FORGE, forge.as_bytes()),
        ];
        for (reader, need) in [("fabric", "fabric-api"), ("quilt", "qsl"), ("neoforge", "neoforge"), ("neoforge 1.20.4", "forge"), ("neoforge 1.20.1", "forge"), ("forge", "forge")] {
            let l = told(&files, reader);
            assert_eq!((needs(&l), l.read_for.as_str(), l.maven), (vec![need], reader, need.ends_with("forge")), "{reader}");
            assert_eq!(l.loaders, ["fabric", "quilt", "neoforge", "forge"], "{reader}");
            // A rollback is checked by the same one.
            let (l, _) = checked_part(&mut zip::ZipArchive::new(Cursor::new(made(&files))).unwrap(), reader, 0, &mut Vec::new()).map(|l| (l, ())).unwrap();
            assert_eq!(needs(&l), [need], "{reader}");
        }
        // The one description there is holds for whoever asks; one that cannot be read gives way to the next.
        let l = told(&files[..1], "forge");
        assert!(needs(&l) == ["fabric-api"] && l.read_for.is_empty() && l.loaders == ["fabric"], "{l:?}");
        assert_eq!(needs(&told(&[(QUILT, b"{"), files[0]], "quilt")), ["fabric-api"]);

        // `mods.toml` was NeoForge's too up to 1.20.4: whose a mod is, its needs say; for 1.20.1 there is no difference.
        for (need, reader, whose) in [
            ("neoforge", "neoforge 1.20.4", &["neoforge"][..]),
            ("neoforge", "forge", &["neoforge"]),
            ("other", "neoforge 1.20.4", &["neoforge", "forge"]),
            ("other", "neoforge", &["forge"]),
            ("forge", "neoforge 1.20.1", &["neoforge", "forge"]),
            ("forge", "neoforge 1.20.4", &["forge"]),
        ] {
            assert_eq!(told(&[(FORGE, toml(need).as_bytes())], reader).loaders, whose, "{need} for {reader}");
        }
    }

    /// Which packs a game takes for its own, by what they say: 1.20.1 (format 15) reads `pack_format` alone, 1.21.1 (34)
    /// `supported_formats` too, and the games since 1.21.9 (69 and on) `min_format` and `max_format`, with the rest right.
    #[test]
    fn a_pack_fits_as_the_game_reads_it() {
        for (says, fits) in [
            (r#""pack_format":15"#, [true, false, false]),
            (r#""pack_format":34"#, [false, true, false]),
            (r#""pack_format":90"#, [false, false, false]),
            (r#""pack_format":15,"supported_formats":[15,46]"#, [true, true, false]),
            (r#""pack_format":34,"supported_formats":{"min_inclusive":15,"max_inclusive":46}"#, [false, true, false]),
            (r#""pack_format":15,"supported_formats":[16,46]"#, [true, false, false]), // not of each other: the first counts
            (r#""pack_format":34,"supported_formats":[15,20]"#, [false, true, false]),
            (r#""min_format":69,"max_format":99"#, [false, false, true]),
            (r#""pack_format":90,"min_format":69,"max_format":99"#, [false, false, true]),
            (r#""pack_format":34,"min_format":69,"max_format":99"#, [false, true, false]),
            (r#""min_format":69,"max_format":99,"supported_formats":[69,99]"#, [false, false, false]), // an error to it
            (r#""min_format":[90,1],"max_format":99"#, [false, false, false]),
            (r#""min_format":[69,0],"max_format":[90,0]"#, [false, false, true]),
            (r#""min_format":15,"max_format":99"#, [false, false, false]), // for old games too, and not in their words
            (r#""pack_format":15,"supported_formats":[15,99],"min_format":15,"max_format":99"#, [true, true, true]),
            (r#""pack_format":34,"supported_formats":[15,64],"min_format":15,"max_format":99"#, [false, true, true]),
            (r#""pack_format":15,"supported_formats":[15,46],"min_format":15,"max_format":99"#, [true, true, false]),
            (r#""pack_format":9,"supported_formats":[9,99],"min_format":9,"max_format":99"#, [false, true, false]),
            (r#""description":"a""#, [false, false, false]),
        ] {
            let mut l = Local::default();
            pack_meta(format!(r#"{{"pack":{{{says}}}}}"#).as_bytes(), &mut l);
            assert_eq!([15, 34, 90].map(|g| l.formats.fit((g, 0))), fits, "{says}");
        }
    }

    /// The game and Fabric Loader read one object and go no further: a brace too many does not spoil a pack or a mod. A
    /// file cut short does.
    #[test]
    fn a_brace_too_many() {
        let mut l = Local::default();
        pack_meta(b"{\"pack\":{\"min_format\":65,\"max_format\":99,\"description\":\"a\"\n}\n}\n}", &mut l);
        assert!(l.problem.is_empty() && l.formats.range().is_some(), "{}", l.problem);
        assert_eq!(told(&[(FABRIC, br#"{"id":"a","version":"1"}}"#)], "fabric").id, "a");
        pack_meta(b"{\"pack\":{\"pack_format\":15", &mut l);
        assert!(!l.problem.is_empty());
    }

    /// NeoForge's own file: a rule with no `type` is a need, and Forge's `mandatory` next to it is not read. In
    /// Forge's file it is the one that counts.
    #[test]
    fn a_rule_without_a_type() {
        let toml = b"[[mods]]\nmodId = \"a\"\n[[dependencies.a]]\nmodId = \"plain\"\n[[dependencies.a]]\nmodId = \"old\"\nmandatory = false\n[[dependencies.a]]\nmodId = \"may\"\ntype = \"optional\"";
        let l = told(&[(NEOFORGE, toml)], "neoforge");
        assert_eq!((needs(&l), l.optional[0].as_str()), (vec!["plain", "old"], "may"));
        let l = told(&[(FORGE, toml)], "forge");
        assert_eq!((needs(&l), l.optional.len()), (vec![], 3));
    }

    /// The versions of a mod it only may use: kept where the range keeps some out, and not for a server's side alone.
    #[test]
    fn versions_of_what_is_optional() {
        let rule = |id: &str, more: &str| format!("[[dependencies.a]]\nmodId = \"{id}\"\n{more}\n");
        let toml = ["[[mods]]\nmodId = \"a\"\n".to_string(), rule("jei", "type = \"optional\"\nversionRange = \"[19.8,)\""), rule("any", "type = \"optional\""),
            rule("advice", "type = \"optional\"\nversionRange = \"2.0\""), rule("there", "type = \"optional\"\nversionRange = \"[1,)\"\nside = \"SERVER\"")].concat();
        let l = told(&[(NEOFORGE, toml.as_bytes())], "neoforge");
        assert_eq!(l.optional, ["jei", "any", "advice"]);
        assert!(matches!(&l.bounds[..], [Dep { id, any }] if id == "jei" && any[0] == "[19.8,)"), "{:?}", l.bounds);
        let old = ["[[mods]]\nmodId = \"a\"\n".to_string(), rule("jei", "mandatory = false\nversionRange = \"[15,16)\"")].concat();
        assert_eq!(told(&[(FORGE, old.as_bytes())], "forge").bounds.len(), 1);
    }

    /// The rules of mods packed inside are kept by mod where the game's loader reads them as its own (NeoForge 1.21 does
    /// not read Forge's file); a jar that only holds others has nothing but those.
    #[test]
    fn rules_of_packed_mods() {
        let toml = |id: &str| format!("[[mods]]\nmodId = \"{id}\"\nversion = \"${{file.jarVersion}}\"\n[[dependencies.{id}]]\nmodId = \"neoforge\"\nmandatory = true\nversionRange = \"[21.1.262,)\"\n");
        let manifest: (&str, &[u8]) = ("META-INF/MANIFEST.MF", b"Implementation-Version: 3.5.0+abc\n");
        for (file, reader, rules) in [(NEOFORGE, "neoforge", 1), (FORGE, "neoforge", 0), (FORGE, "forge", 1), (NEOFORGE, "forge", 0)] {
            let part = made(&[(file, toml("part").as_bytes()), manifest]);
            let l = told(&[(JARJAR, br#"{"jars":[{"path":"part.jar"}]}"#), ("part.jar", &part)], reader);
            assert_eq!((l.parts.len(), l.maven, l.depends.len(), l.read_for.as_str()), (rules, rules == 1, 0, reader), "{file} for {reader}");
            assert_eq!(l.provides, [("part".to_string(), "3.5.0+abc".to_string())]);
            assert!(l.parts.iter().all(|p| p.version == "3.5.0+abc" && p.rules.depends[0].any == ["[21.1.262,)"]), "{:?}", l.parts);
        }
    }

    /// A server's loader passes by what is for the game alone, the game's what is for servers alone: rules of any kind
    /// (Forge, NeoForge), and parts packed inside (Fabric, Quilt).
    #[test]
    fn read_for_a_server_or_for_the_game() {
        let sides = ["CLIENT", "SERVER", "BOTH", ""];
        let rules = |kind: &str| -> String {
            sides.iter().map(|s| {
                let side = if s.is_empty() { String::new() } else { format!("side = \"{s}\"\n") };
                let need = if kind == "required" { "true" } else { "false" };
                format!("[[dependencies.a]]\nmodId = \"{kind}{}\"\ntype = \"{kind}\"\nmandatory = {need}\nversionRange = \"[1,2)\"\n{side}", s.to_lowercase())
            }).collect()
        };
        let toml = format!("[[mods]]\nmodId = \"a\"\n{}{}{}{}", rules("required"), rules("optional"), rules("incompatible"), rules("discouraged"));
        let ids = |l: &[Dep]| -> Vec<String> { l.iter().map(|d| d.id.clone()).collect() };
        let kept = |kind: &str, other: &str| -> Vec<String> { sides.iter().filter(|s| **s != other).map(|s| format!("{kind}{}", s.to_lowercase())).collect() };
        for (file, loader) in [(FORGE, "forge"), (FORGE, "neoforge 1.20.1"), (FORGE, "neoforge 1.20.4"), (NEOFORGE, "neoforge")] {
            for (reader, other) in [(loader.to_string(), "SERVER"), (format!("{loader} server"), "CLIENT")] {
                let l = told(&[(file, toml.as_bytes())], &reader);
                assert_eq!(ids(&l.depends), kept("required", other), "{reader}");
                assert_eq!((ids(&l.bounds), l.optional.clone()), (kept("optional", other), kept("optional", other)), "{reader}");
                if file == NEOFORGE {
                    assert_eq!((ids(&l.breaks), ids(&l.conflicts)), (kept("incompatible", other), kept("discouraged", other)), "{reader}");
                }
            }
        }

        let part = |id: &str, env: &str| made(&[(FABRIC, format!(r#"{{"schemaVersion":1,"id":"{id}","version":"1","environment":"{env}"}}"#).as_bytes())]);
        let quilt_part = |id: &str, env: &str| made(&[(QUILT, format!(r#"{{"schema_version":1,"quilt_loader":{{"id":"{id}","version":"1"}},"minecraft":{{"environment":"{env}"}}}}"#).as_bytes())]);
        let given = |l: &Local| -> Vec<String> { l.provides.iter().map(|(id, _)| id.clone()).filter(|id| id != "a").collect() };
        let top = br#"{"schemaVersion":1,"id":"a","version":"1","jars":[{"file":"c.jar"},{"file":"s.jar"},{"file":"b.jar"}]}"#;
        let (c, s, b) = (part("c", "client"), part("s", "server"), part("b", "*"));
        let files: Vec<(&str, &[u8])> = vec![(FABRIC, top), ("c.jar", &c), ("s.jar", &s), ("b.jar", &b)];
        for (reader, want) in [("fabric", ["c", "b"]), ("fabric server", ["s", "b"]), ("quilt", ["c", "b"]), ("quilt server", ["s", "b"])] {
            assert_eq!(given(&told(&files, reader)), want, "{reader}");
        }
        let top = br#"{"schema_version":1,"quilt_loader":{"id":"a","version":"1","jars":["c.jar","s.jar","b.jar"]}}"#;
        let (c, s, b) = (quilt_part("c", "client"), quilt_part("s", "dedicated_server"), quilt_part("b", "*"));
        let files: Vec<(&str, &[u8])> = vec![(QUILT, top), ("c.jar", &c), ("s.jar", &s), ("b.jar", &b)];
        for (reader, want) in [("quilt", ["c", "b"]), ("quilt server", ["s", "b"])] {
            assert_eq!(given(&told(&files, reader)), want, "{reader}");
        }

        // Forge's word for the whole file.
        let word = b"clientSideOnly = true\n[[mods]]\nmodId = \"a\"";
        assert_eq!((told(&[(FORGE, word)], "forge").env, told(&[(FORGE, b"[[mods]]\nmodId = \"a\"")], "forge").env), ("client".into(), "*".into()));
    }

    /// Forge and NeoForge take jars with no description too: a library or a language by the word in its manifest, a
    /// part of the loader by its services. What is packed in them is there for the others.
    #[test]
    fn jars_the_loader_takes_without_a_description() {
        let manifest: (&str, &[u8]) = ("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\r\nFMLModType: LIBRARY\r\n");
        assert_eq!(told(&[manifest], "forge").loaders, ["forge", "neoforge"]);
        for (service, whose) in [
            ("META-INF/services/net.minecraftforge.forgespi.language.IModLanguageProvider", &["forge"][..]),
            ("META-INF/services/net.neoforged.neoforgespi.language.IModLanguageLoader", &["neoforge"]),
            ("META-INF/services/cpw.mods.modlauncher.api.ITransformationService", &["forge", "neoforge"]),
            ("META-INF/services/java.sql.Driver", &[]),
        ] {
            assert_eq!(told(&[(service, b"x")], "forge").loaders, whose, "{service}");
        }
        assert!(told(&[("a/B.class", b"")], "forge").loaders.is_empty(), "not a mod");
        let both = [(FABRIC, &br#"{"schemaVersion":1,"id":"a","version":"1","depends":{"fabricloader":"*"}}"#[..]), ("META-INF/services/net.minecraftforge.forgespi.locating.IModLocator", b"x")];
        for (reader, rules) in [("forge", 0), ("fabric", 1)] {
            let l = told(&both, reader);
            assert_eq!((l.loaders, l.depends.len(), l.id.as_str()), (vec!["fabric".to_string(), "forge".to_string()], rules, "a"), "{reader}");
        }

        // The mod packed in it says whose it is, and is found by its name when there is no list.
        let inner = made(&[(NEOFORGE, b"[[mods]]\nmodId = \"kotlinforforge\"\nversion = \"5\"")]);
        for path in ["META-INF/jarjar/kff-mod.jar", "META-INF/jarjar/kff.jar"] {
            let list = format!(r#"{{"jars":[{{"path":"{path}"}}]}}"#);
            let mut files = vec![manifest, (path, &inner[..])];
            if !path.ends_with("-mod.jar") {
                files.push((JARJAR, list.as_bytes()));
            }
            let l = told(&files, "neoforge");
            assert_eq!((l.loaders, l.provides), (vec!["neoforge".to_string()], vec![("kotlinforforge".to_string(), "5".to_string())]), "{path}");
        }
    }

    /// Quilt's own rules: a version with no sign means it or a later one of the same major, a need with a stand-in is
    /// not a need of this one mod, and `any` lists the ranges that will do.
    #[test]
    fn quilt_needs() {
        let q = br#"{"quilt_loader":{"id":"a","version":"1","depends":["plain",
            {"id":"org:bare","versions":"1.18.2"},{"id":"signed","versions":[">=2","~1.5"]},
            {"id":"any","versions":{"any":["1.0","=3.0"]}},{"id":"all","versions":{"all":[">=1","<2"]}},
            {"id":"swap","unless":"other"},{"id":"may","optional":true},[{"id":"one"},{"id":"two"}]]},
            "minecraft":{"environment":"dedicated_server"}}"#;
        let l = told(&[(QUILT, q)], "quilt");
        let rules: Vec<(&str, Vec<&str>)> = l.depends.iter().map(|d| (d.id.as_str(), d.any.iter().map(String::as_str).collect())).collect();
        assert_eq!(rules, [("plain", vec![]), ("bare", vec!["^1.18.2"]), ("signed", vec![">=2", "~1.5"]), ("any", vec!["^1.0", "=3.0"]), ("all", vec![])]);
        assert_eq!(l.optional, ["swap", "may", "one", "two"]);
        assert_eq!(l.env, "server");
    }

    /// A file inside a zip that unpacks bigger than any honest one is not read whole into memory.
    #[test]
    fn no_endless_entries() {
        let root = crate::testkit::temp("jar-entry");
        let jar = root.join("trap.jar");
        let big = "0".repeat(ENTRY_LIMIT as usize + 1);
        crate::testkit::zip(&jar, &[("fabric.mod.json", "{}"), ("big.json", &big)]);
        let mut z = open_jar(&jar).unwrap();
        assert_eq!(entry(&mut z, "fabric.mod.json").as_deref(), Some(&b"{}"[..]));
        assert_eq!(entry(&mut z, "big.json"), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A whole mod packed in another jar is read, however big its pictures and sounds make it: others need it by its id.
    #[test]
    fn a_big_mod_packed_in_a_jar() {
        let toml = b"[[mods]]\nmodId = \"big\"\nversion = \"1.3.3\"";
        let sounds = "0".repeat(ENTRY_LIMIT as usize + 1).into_bytes();
        // As it lies there: not packed any smaller.
        let mut inner = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (name, bytes) in [(NEOFORGE, &toml[..]), ("sounds.ogg", &sounds[..])] {
            inner.start_file(name, stored).unwrap();
            std::io::Write::write_all(&mut inner, bytes).unwrap();
        }
        let inner = inner.finish().unwrap().into_inner();
        assert!(inner.len() as u64 > ENTRY_LIMIT);
        let l = told(&[(NEOFORGE, b"[[mods]]\nmodId = \"bundled\"\nversion = \"1.3.3\""), (JARJAR, br#"{"jars":[{"path":"META-INF/jarjar/big.jar"}]}"#), ("META-INF/jarjar/big.jar", &inner)], "neoforge");
        assert!(l.provides.iter().any(|(id, v)| id == "big" && v == "1.3.3"), "{:?}", l.provides);
    }

    /// Old Forge's description: a list or an object, with a raw line break inside a text; what the build did not fill in
    /// is not shown, and nothing in it is for the checks.
    #[test]
    fn old_forge_descriptions() {
        let root = crate::testkit::temp("jar-mcmod");
        let read = |files: &[(&str, &str)]| {
            let jar = root.join("mod.jar");
            crate::testkit::zip(&jar, files);
            let mut l = Local::default();
            read_mod(&mut open_jar(&jar).unwrap(), &mut l, 0, u64::MAX, "forge");
            assert!(l.id.is_empty() && l.loaders.is_empty() && l.provides.is_empty() && l.depends.is_empty(), "{l:?}");
            l
        };
        let l = read(&[(
            "mcmod.info",
            "\u{feff}[{\"modid\":\"part\",\"name\":\"Part\",\"parent\":\"jei\"},{\"modid\":\"jei\",\"name\":\"§aJust Enough Items\",\"version\":\"4.16.1\",\"description\":\"Shows\nrecipes\",\"authorList\":[\"mezz\",\"Ann, Bob\"],\"url\":\"https://example.org\",\"requiredMods\":[\"forge\"]}]",
        )]);
        assert_eq!((l.name.as_str(), l.version.as_str(), l.description.as_str()), ("Just Enough Items", "4.16.1", "Shows recipes"));
        assert_eq!(l.authors, ["mezz", "Ann", "Bob"]);
        assert_eq!(l.links, [(Link::Site, "https://example.org".to_string())]);

        let l = read(&[
            ("mcmod.info", r#"{"modListVersion":2,"modList":[{"modid":"a","name":"100% Pure","version":"${version}","description":"@DESCRIPTION@","authors":"Ann","url":"${url}"}]}"#),
            ("META-INF/MANIFEST.MF", "Manifest-Version: 1.0\r\nImplementation-Version: 2.5\r\n"),
        ]);
        assert_eq!((l.name.as_str(), l.version.as_str(), l.description.as_str()), ("100% Pure", "2.5", ""));
        assert!(l.authors == ["Ann"] && l.links.is_empty(), "{l:?}");

        for broken in ["", "[]", "{}", "[1]", r#"[{"name":"Cut"#, r#"[{"name":"%NAME%","version":7,"authorList":null}]"#] {
            let l = read(&[("mcmod.info", broken)]);
            assert!(l.name.is_empty() && l.version.is_empty() && l.authors.is_empty(), "{broken}: {l:?}");
        }
        // A newer mod that kept the old file too is told by its own.
        let jar = root.join("both.jar");
        crate::testkit::zip(&jar, &[("mcmod.info", r#"[{"name":"Old"}]"#), ("META-INF/mods.toml", "[[mods]]\nmodId = \"new\"\ndisplayName = \"New\"")]);
        let mut l = Local::default();
        read_mod(&mut open_jar(&jar).unwrap(), &mut l, 0, u64::MAX, "forge");
        assert_eq!(l.name, "New");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A zip whose listing says a small file packs into gigabytes is not believed: `read_stored` would make room for all
    /// of it at once.
    #[test]
    fn no_giant_packed_sizes() {
        let root = crate::testkit::temp("jar-packed");
        let jar = root.join("broken.jar");
        crate::testkit::zip(&jar, &[("a.json", "{}"), ("b.json", "{}")]);
        let mut bytes = std::fs::read(&jar).unwrap();
        // b.json in the listing at the end: its packed size 20 bytes past the mark, its name 46.
        let at = (0..bytes.len() - 52).find(|&i| bytes[i..].starts_with(b"PK\x01\x02") && bytes[i + 46..].starts_with(b"b.json")).unwrap();
        bytes[at + 20..at + 24].copy_from_slice(&0x7000_0000u32.to_le_bytes());
        std::fs::write(&jar, bytes).unwrap();
        let found: Vec<String> = stored(&jar, 1 << 20, |_| true).into_iter().map(|(name, _)| name).collect();
        assert_eq!(found, ["a.json"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The game's words: English from its jar wherever the launcher keeps it, the others from the asset store,
    /// whose index old games name with dots ("1.18").
    #[test]
    fn language_files() {
        let root = crate::testkit::temp("jar-lang");
        let jar = root.join("elsewhere/client.jar");
        crate::testkit::zip(&jar, &[("assets/minecraft/lang/en_us.json", r#"{"block.minecraft.stone": "Stone"}"#)]);
        std::fs::create_dir_all(root.join("versions/1.18.2")).unwrap();
        std::fs::write(root.join("versions/1.18.2/1.18.2.json"), r#"{"id": "1.18.2", "assetIndex": {"id": "1.18", "sha1": "x"}}"#).unwrap();
        std::fs::create_dir_all(root.join("assets/indexes")).unwrap();
        std::fs::write(root.join("assets/indexes/1.18.json"), r#"{"objects": {"minecraft/lang/ru_ru.json": {"hash": "ab12cd34ef", "size": 1}}}"#).unwrap();
        std::fs::create_dir_all(root.join("assets/objects/ab")).unwrap();
        std::fs::write(root.join("assets/objects/ab/ab12cd34ef"), r#"{"block.minecraft.stone": "Камень"}"#).unwrap();
        let p = crate::game::model::Profile { mc: "1.18.2".into(), jar: Some(jar), ..Default::default() };
        assert_eq!(lang_map(&game_lang(&root, &p, "en_us").unwrap())["block.minecraft.stone"], "Stone");
        assert_eq!(lang_map(&game_lang(&root, &p, "ru_ru").unwrap())["block.minecraft.stone"], "Камень");
        let _ = std::fs::remove_dir_all(&root);
    }
}
