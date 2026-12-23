//! What is inside a jar or a zipped pack: a mod's own description, a resource pack's, and the language files of
//! the game and of mods.

use crate::game::config::{Json, Val, strip_codes};
use crate::game::model::{Dep, Local};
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
    let mut v = Vec::new();
    zip.by_name(name).ok()?.take(ENTRY_LIMIT + 1).read_to_end(&mut v).ok()?;
    (v.len() as u64 <= ENTRY_LIMIT).then_some(v)
}

/// JSON as mod authors write it: sometimes with a BOM or raw newlines inside strings.
pub(crate) fn json(bytes: &[u8]) -> Option<Value> {
    let s = String::from_utf8_lossy(bytes);
    let s = s.trim_start_matches('\u{feff}');
    serde_json::from_str(s).ok().or_else(|| serde_json::from_str(&s.replace(['\n', '\r', '\t'], " ")).ok())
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

/// What a mod's jar says about itself. Parts packed inside it bigger than `skip` bytes are not opened
/// (reading from the internet: those are big libraries, not mods others depend on).
pub(crate) fn read_mod<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, l: &mut Local, depth: u8, skip: u64) {
    let top = depth == 0;
    let mut nested: Vec<String> = Vec::new();
    if let Some(j) = entry(zip, "fabric.mod.json").and_then(|b| json(&b)) {
        nested.extend(fabric(&j, l, top));
    }
    if let Some(q) = entry(zip, "quilt.mod.json").and_then(|b| json(&b)) {
        nested.extend(quilt(&q, l, top));
    }
    forge(zip, l, top);
    if top && l.loaders.is_empty() {
        mcmod_info(zip, l);
    }
    if let Some(j) = entry(zip, "META-INF/jarjar/metadata.json").and_then(|b| json(&b)) {
        nested.extend(j["jars"].as_array().into_iter().flatten().filter_map(|x| x["path"].as_str()).map(String::from));
    }

    l.packages.extend(packages(zip));
    let (content, things) = folders(zip);
    l.content.extend(content);
    l.things.extend(things);
    if depth < 3 {
        for n in nested {
            if zip.by_name(&n).map_or(true, |f| f.size() > skip) {
                continue;
            }
            if let Some(mut z) = entry(zip, &n).and_then(|b| zip::ZipArchive::new(Cursor::new(b)).ok()) {
                read_mod(&mut z, l, depth + 1, skip);
            }
        }
    }
    if top {
        l.packages.sort();
        l.packages.dedup();
        l.content.sort();
        l.content.dedup();
        l.things.sort();
        l.things.dedup();
    }
}

/// Rollbacks need each nested mod's own rules, unlike the ordinary scan that only needs
/// its provided ids. Plain Java libraries have no mod descriptor and contribute no rules.
pub(super) fn checked_mod(path: &Path, loader: &str) -> Option<(Local, Vec<Local>)> {
    let mut parts = Vec::new();
    let mut zip = open_jar(path)?;
    let local = checked_part(&mut zip, loader, 0, &mut parts)?;
    Some((local, parts))
}

fn checked_part<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, loader: &str, depth: usize, parts: &mut Vec<Local>) -> Option<Local> {
    let mut local = Local::default();
    let has = |name| zip.file_names().flatten().any(|n| n == name);
    let fabric_file = has("fabric.mod.json");
    let quilt_file = has("quilt.mod.json");
    let forge_file = has("META-INF/neoforge.mods.toml") || has("META-INF/mods.toml");
    let jarjar = has("META-INF/jarjar/metadata.json");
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
        nested = quilt(&q, &mut local, true);
        if q["minecraft"]["environment"] == "dedicated_server" { local.env = "server".into(); }
    } else if fabric_file && (matches!(loader, "fabric" | "quilt") || !forge_file) {
        let j = json(&entry(zip, "fabric.mod.json")?)?;
        for field in ["depends", "breaks", "conflicts"] {
            if let Some(rules) = j.get(field) && !rules.as_object()?.values().all(simple_range) { return None; }
        }
        if let Some(jars) = j.get("jars") && !jars.as_array()?.iter().all(|v| v["file"].is_string()) { return None; }
        nested = fabric(&j, &mut local, true);
    } else if forge_file {
        // The shared parser attributes rules to the first mod. Refuse a second rule set
        // that it cannot represent instead of treating a partial check as conclusive.
        let file = if has("META-INF/neoforge.mods.toml") { "META-INF/neoforge.mods.toml" } else { "META-INF/mods.toml" };
        let table = String::from_utf8(entry(zip, file)?).ok()?.parse::<toml::Table>().ok()?;
        forge(zip, &mut local, true);
        if let Some(deps) = table.get("dependencies") {
            for (id, rules) in deps.as_table()? {
                if id != &local.id { return None; }
                for rule in rules.as_array()? {
                    rule.get("modId")?.as_str()?;
                    if let Some(v) = rule.get("versionRange") { v.as_str()?; }
                    match rule.get("type").and_then(toml::Value::as_str) {
                        Some("required" | "optional" | "discouraged" | "incompatible") => {}
                        None if rule.get("mandatory").is_some_and(toml::Value::is_bool) => {}
                        _ => return None,
                    }
                }
            }
        }
        if jarjar {
            let j = json(&entry(zip, "META-INF/jarjar/metadata.json")?)?;
            for part in j["jars"].as_array()? {
                nested.push(part["path"].as_str()?.to_string());
            }
        }
    } else if depth > 0 {
        return Some(local);
    }
    if local.id.is_empty() || local.version.is_empty() { return None; }
    if !local.loaders.iter().any(|l| super::model::runs_on(l, loader)) || local.env == "server" {
        return Some(local);
    }
    local.packages = packages(zip);
    for file in nested {
        if depth >= 3 || parts.len() >= 1024 { return None; }
        let mut child = zip::ZipArchive::new(Cursor::new(entry(zip, &file)?)).ok()?;
        let part = checked_part(&mut child, loader, depth + 1, parts)?;
        if part.env != "server" && part.loaders.iter().any(|l| super::model::runs_on(l, loader)) {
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
fn fabric(j: &Value, l: &mut Local, top: bool) -> Vec<String> {
    let (id, ver) = (s(&j["id"]), s(&j["version"]));
    if top {
        l.loaders.push("fabric".into());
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
    // in the game, so it provides nothing there.
    if !top && j["environment"].as_str() == Some("server") {
        return Vec::new();
    }
    provide(l, &id, &ver);
    for p in strings(&j["provides"]) {
        provide(l, &p, &ver);
    }
    j["jars"].as_array().into_iter().flatten().filter_map(|x| x["file"].as_str()).map(String::from).collect()
}

/// `quilt.mod.json`: who the mod is, unless its Fabric description said so already, and what it provides. The jars
/// packed in it.
fn quilt(q: &Value, l: &mut Local, top: bool) -> Vec<String> {
    let ql = &q["quilt_loader"];
    let (id, ver) = (s(&ql["id"]), s(&ql["version"]));
    if top {
        l.loaders.push("quilt".into());
        if l.id.is_empty() {
            (l.id, l.name, l.version) = (id.clone(), s(&ql["metadata"]["name"]), ver.clone());
            l.depends = quilt_deps(&ql["depends"]);
            l.breaks = quilt_deps(&ql["breaks"]);
            l.mixins = strings(&q["mixin"]);
            let meta = &ql["metadata"];
            l.description = s(&meta["description"]);
            l.license = strings(&meta["license"]).join(", ");
            l.authors = meta["contributors"].as_object().into_iter().flatten().map(|(k, _)| k.clone()).collect();
            l.links = links(&meta["contact"]);
            l.parent = q["modmenu"]["parent"].as_str().or(q["modmenu"]["parent"]["id"].as_str()).unwrap_or("").to_string();
            l.library = strings(&q["modmenu"]["badges"]).iter().any(|b| b == "library");
        }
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

/// NeoForge's `neoforge.mods.toml`, else Forge's `mods.toml`: the mods in the jar and what they provide; for the jar
/// itself (`top`), who its first mod is and what that one needs, breaks and does not like.
fn forge<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, l: &mut Local, top: bool) {
    for (file, loader) in [("META-INF/neoforge.mods.toml", "neoforge"), ("META-INF/mods.toml", "forge")] {
        let Some(t) = entry(zip, file).and_then(|b| String::from_utf8_lossy(&b).parse::<toml::Table>().ok()) else {
            continue;
        };
        let get = |v: &toml::Value, k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let mods = t.get("mods").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        for m in &mods {
            let mut ver = get(m, "version");
            if ver.contains("${") {
                ver = manifest_version(zip);
            }
            let id = get(m, "modId");
            provide(l, &id, &ver);
            if top && l.id.is_empty() {
                (l.id, l.name, l.version, l.maven) = (id, get(m, "displayName"), ver, true);
                l.env = "*".into();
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
            l.loaders.push(loader.into());
            l.mixins.extend(t.get("mixins").and_then(|v| v.as_array()).into_iter().flatten().map(|m| get(m, "config")));
        }
        if top && l.maven {
            let deps = t.get("dependencies").and_then(|d| d.get(&l.id)).and_then(|v| v.as_array()).cloned();
            for d in deps.unwrap_or_default() {
                if get(&d, "side").eq_ignore_ascii_case("server") {
                    continue;
                }
                let dep = Dep { id: get(&d, "modId"), any: vec![get(&d, "versionRange")] };
                let required = d.get("mandatory").and_then(|v| v.as_bool()).unwrap_or(false);
                match get(&d, "type").to_lowercase().as_str() {
                    "required" => l.depends.push(dep),
                    "incompatible" => l.breaks.push(dep),
                    "discouraged" => l.conflicts.push(dep),
                    "" if required => l.depends.push(dep),
                    _ => {}
                }
            }
        }
        break; // neoforge.mods.toml wins when a jar has both
    }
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
    l.version = Some(filled(&s(&m["version"]))).filter(|v| !v.is_empty()).unwrap_or_else(|| filled(&manifest_version(zip)));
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

fn manifest_version<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> String {
    let m = entry(zip, "META-INF/MANIFEST.MF").unwrap_or_default();
    let m = String::from_utf8_lossy(&m);
    m.lines().find_map(|l| l.strip_prefix("Implementation-Version:")).unwrap_or("").trim().to_string()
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

fn fabric_deps(v: &Value) -> Vec<Dep> {
    v.as_object().into_iter().flatten().map(|(id, r)| Dep { id: id.clone(), any: strings(r) }).collect()
}

fn quilt_deps(v: &Value) -> Vec<Dep> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| match d {
            Value::String(x) => Some(Dep { id: x.clone(), any: vec![] }),
            Value::Object(_) if !d["optional"].as_bool().unwrap_or(false) => {
                let id = s(&d["id"]);
                let id = id.rsplit(':').next().unwrap_or("").to_string();
                Some(Dep { id, any: strings(&d["versions"]) })
            }
            _ => None,
        })
        .collect()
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
    let p = &j["pack"];
    // A format is a number or [major, minor]. An upper bound without minor means "any minor".
    let one = |v: &Value, hi: bool| -> Option<(u32, u32)> {
        let any_minor = if hi { u32::MAX } else { 0 };
        match v {
            Value::Number(n) => Some((n.as_f64()? as u32, any_minor)),
            Value::Array(a) => Some((a.first()?.as_u64()? as u32, a.get(1).and_then(|x| x.as_u64()).map_or(any_minor, |x| x as u32))),
            _ => None,
        }
    };
    let range = |v: &Value| -> Option<((u32, u32), (u32, u32))> {
        match v {
            Value::Array(a) if a.len() == 2 => Some((one(&a[0], false)?, one(&a[1], true)?)),
            Value::Object(_) => Some((one(&v["min_inclusive"], false)?, one(&v["max_inclusive"], true)?)),
            Value::Number(_) => Some((one(v, false)?, one(v, true)?)),
            _ => None,
        }
    };
    l.formats = match (one(&p["min_format"], false), one(&p["max_format"], true)) {
        (Some(a), Some(b)) => Some((a, b)),
        _ => range(&p["supported_formats"]).or_else(|| range(&p["pack_format"])),
    };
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
    read_mod(&mut open_jar(path)?, &mut l, 0, 0);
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

    /// Old Forge's description: a list or an object, with a raw line break inside a text; what the build did not fill in
    /// is not shown, and nothing in it is for the checks.
    #[test]
    fn old_forge_descriptions() {
        let root = crate::testkit::temp("jar-mcmod");
        let read = |files: &[(&str, &str)]| {
            let jar = root.join("mod.jar");
            crate::testkit::zip(&jar, files);
            let mut l = Local::default();
            read_mod(&mut open_jar(&jar).unwrap(), &mut l, 0, u64::MAX);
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
        read_mod(&mut open_jar(&jar).unwrap(), &mut l, 0, u64::MAX);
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
