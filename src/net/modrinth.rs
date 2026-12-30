//! Modrinth: recognise files by their hash, find updates and versions, search, read a new version's own
//! description without downloading it, and remember what it said for when it does not answer.

use super::peeks::Purse;
use super::{each, enc, get_url, q, s, web};
use crate::game::model::{Gone, Item, Kind, Local, Profile, Project, Remote};
use crate::game::together::{Found as Lacking, Lack};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const API: &str = "https://api.modrinth.com/v2";

/// Where Modrinth keeps its files: mods come only from here (`download`), and packs and friends name only these.
const CDN: &str = "https://cdn.modrinth.com/";

/// Fabric API's project on Modrinth.
pub(crate) const FABRIC_API: &str = "P7dR8mSH";

/// Is this one of Modrinth's files (not some other address in a pack or from a friend)?
pub(crate) fn on_cdn(url: &str) -> bool {
    url.starts_with(CDN)
}

pub(crate) fn get(path: &str) -> Result<Value, String> {
    let ask = || get_url(&format!("{API}{path}"));
    #[cfg(test)]
    return crate::game::popular::kept(path, ask);
    #[cfg(not(test))]
    ask()
}

/// id -> name for Modrinth users or organizations, one request for all of them.
fn names(url: &str, ids: &[&str], field: &str) -> HashMap<String, String> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let Ok(Value::Array(list)) = get_url(&format!("{url}?ids={}", q(json!(ids)))) else { return HashMap::new() };
    list.iter().filter_map(|x| Some((x["id"].as_str()?.to_string(), x[field].as_str()?.to_string()))).collect()
}

/// Everything a project page shows that the file list does not have.
#[derive(Clone, Debug, Default)]
pub struct PageInfo {
    pub id: String, // Modrinth's id (a page may be opened by its short name)
    pub kind: Option<Kind>,
    pub title: String,
    pub description: String,
    pub body: String,
    pub icon: String,
    pub gallery: Vec<(String, String)>, // (picture, its title)
    pub links: Vec<(Link, String)>,     // (kind, address)
    pub categories: Vec<String>,
    pub downloads: u64,
    pub client: String,
    pub server: String,
    pub license: String,
    pub game_versions: Vec<String>, // of all its versions together
    pub loaders: Vec<String>,       // "fabric", "neoforge"…; "minecraft" for resource packs, "iris" for shaders
}

/// Pages stay in memory across language changes. Translate only when drawing.
#[derive(Clone, Copy, Debug)]
pub enum Link {
    Sources,
    Report,
    Wiki,
    Discord,
    Donate,
}

impl Link {
    pub fn label(self) -> String {
        match self {
            Self::Sources => crate::game::jar::Link::Sources.label(),
            Self::Report => t!("net-link-report"),
            Self::Wiki => t!("net-link-wiki"),
            Self::Discord => "Discord".into(),
            Self::Donate => t!("net-link-donate"),
        }
    }
}

impl PageInfo {
    /// Whether it has files for the game `p`: its version, and for a mod a loader the game runs. Told by what the page
    /// lists of all its versions together, so no more is asked of Modrinth; the check before it goes in looks at the
    /// very version.
    pub fn fits(&self, p: &Profile, kind: Kind) -> bool {
        self.game_versions.contains(&p.mc) && (kind != Kind::Mod || self.loaders.iter().any(|l| p.runs(l)))
    }
}

pub fn project_page(id: &str) -> Result<PageInfo, String> {
    let p = get(&format!("/project/{}", enc(id)))?;
    Ok(page_info(&p))
}

#[test]
fn cached_page_links_follow_the_window() {
    let p = page_info(&serde_json::json!({"source_url":"https://example.org", "body":"Источники", "wiki_url":null}));
    crate::i18n::in_english(|| {
        assert_eq!(p.links.len(), 1);
        assert_eq!(p.links[0].0.label(), "Source code");
        assert_eq!(p.body, "Источники");
    });
}

fn page_info(p: &Value) -> PageInfo {
    let labels = [("source_url", Link::Sources), ("issues_url", Link::Report), ("wiki_url", Link::Wiki), ("discord_url", Link::Discord)];
    let mut links: Vec<(Link, String)> =
        labels.into_iter().filter_map(|(k, label)| p[k].as_str().filter(|u| u.starts_with("http")).map(|u| (label, u.to_string()))).collect();
    if let Some(u) = p["donation_urls"].as_array().and_then(|a| a.first()).and_then(|d| d["url"].as_str()) {
        links.push((Link::Donate, u.into()));
    }
    let mut gallery: Vec<&Value> = p["gallery"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    gallery.sort_by_key(|g| (!g["featured"].as_bool().unwrap_or(false), g["ordering"].as_i64().unwrap_or(0)));
    let kind = match p["project_type"].as_str() {
        Some("mod") => Some(Kind::Mod),
        Some("resourcepack") => Some(Kind::Pack),
        Some("shader") => Some(Kind::Shader),
        Some("datapack") => Some(Kind::Datapack),
        _ => None,
    };
    PageInfo {
        id: s(&p["id"]),
        kind,
        title: s(&p["title"]),
        description: s(&p["description"]),
        body: s(&p["body"]),
        icon: s(&p["icon_url"]),
        gallery: gallery.iter().map(|g| (s(&g["url"]), s(&g["title"]))).filter(|(u, _)| u.starts_with("https://")).collect(),
        links,
        categories: p["categories"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(String::from)).collect(),
        downloads: p["downloads"].as_u64().unwrap_or(0),
        client: s(&p["client_side"]),
        server: s(&p["server_side"]),
        license: s(&p["license"]["name"]),
        game_versions: strings(&p["game_versions"]),
        loaders: strings(&p["loaders"]),
    }
}

/// A list of words in Modrinth's answer.
fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|c| c.as_str().map(String::from)).collect()
}

pub(crate) fn post(path: &str, body: Value) -> Result<Value, String> {
    if super::parts() && body["hashes"].as_array().is_some_and(|h| h.len() > HASHES_AT_ONCE) {
        return post_in_parts(path, body);
    }
    let url = format!("{API}{path}");
    #[cfg(test)]
    if let Some(made) = crate::testkit::answer(&url, &body) {
        return made;
    }
    super::json(&|| super::for_api(web().post(&url)).send_json(&body))
}

/// «Загрузка по частям»: files asked about in one question to `/version_files`. Their answer stays a few kilobytes.
const HASHES_AT_ONCE: usize = 16;

/// `post` for many files, in questions of `HASHES_AT_ONCE`: Modrinth answers each as an object by hash, put together.
fn post_in_parts(path: &str, body: Value) -> Result<Value, String> {
    let mut all = serde_json::Map::new();
    for one in split_hashes(&body, HASHES_AT_ONCE) {
        if let Value::Object(m) = post(path, one)? {
            all.extend(m);
        }
    }
    Ok(Value::Object(all))
}

/// `body` as several, each with at most `n` of its `hashes` and everything else the same.
fn split_hashes(body: &Value, n: usize) -> Vec<Value> {
    let hashes = body["hashes"].as_array().cloned().unwrap_or_default();
    hashes
        .chunks(n)
        .map(|c| {
            let mut one = body.clone();
            one["hashes"] = Value::Array(c.to_vec());
            one
        })
        .collect()
}

/// A Modrinth version as a `Remote`; `sha1` picks the file we have, otherwise the primary file.
pub(crate) fn remote(v: &Value, sha1: Option<&str>) -> Option<Remote> {
    let files = v["files"].as_array()?;
    let f = sha1
        .and_then(|h| files.iter().find(|f| f["hashes"]["sha1"] == h))
        .or_else(|| files.iter().find(|f| f["primary"] == true))
        .or(files.first())?;
    let named = |how: &str| {
        let list = v["dependencies"].as_array().into_iter().flatten().filter(|d| d["dependency_type"] == how);
        list.filter_map(|d| d["project_id"].as_str().map(String::from)).collect()
    };
    Some(Remote {
        project: s(&v["project_id"]),
        version_id: s(&v["id"]),
        version: s(&v["version_number"]),
        name: s(&v["name"]),
        channel: s(&v["version_type"]),
        date: s(&v["date_published"]),
        url: s(&f["url"]),
        file: s(&f["filename"]),
        sha1: s(&f["hashes"]["sha1"]),
        sha512: s(&f["hashes"]["sha512"]),
        size: f["size"].as_u64().unwrap_or(0),
        changelog: s(&v["changelog"]),
        incompatible: named("incompatible"),
        required: named("required"),
        exact: v["dependencies"].as_array().into_iter().flatten().filter(|d| d["dependency_type"] == "required").filter_map(|d| Some((d["project_id"].as_str()?.into(), d["version_id"].as_str()?.into()))).collect(),
        optional: named("optional"),
        embedded: named("embedded"),
        games: strings(&v["game_versions"]),
        loaders: strings(&v["loaders"]),
    })
}

/// Modrinth's loaders whose mods run on this game, its own first: Quilt takes Fabric's too, and NeoForge for 1.20.1
/// takes Forge's (`Profile::runs`).
pub(crate) fn mod_loaders(p: &Profile) -> Vec<&str> {
    let own = Some(p.loader.as_str()).filter(|l| !l.is_empty());
    own.into_iter().chain(["fabric", "forge"].into_iter().filter(|l| *l != p.loader && p.runs(l))).collect()
}

/// Modrinth's "loaders" that fit each kind of file.
fn loaders(kind: Kind, p: &Profile) -> Vec<&str> {
    match kind {
        Kind::Mod => mod_loaders(p),
        Kind::Pack => vec!["minecraft"],
        Kind::Shader => vec!["iris", "optifine", "canvas"],
        Kind::Datapack => vec!["datapack"],
        Kind::Plugin => crate::own_server::plugins::loaders(&p.loader).to_vec(),
    }
}

/// The versions of a project that fit this game, newest first, as raw JSON (with dependencies). `changes`: with
/// what changed in each; without, the list is about a third as big. Versions for another game version are never
/// asked for: a mod made for another one almost never starts.
pub(crate) fn fitting(project: &str, kind: Kind, p: &Profile, changes: bool) -> Result<Vec<Value>, String> {
    let lean = if changes { "" } else { "&include_changelog=false" };
    let path = format!("/project/{}/version?loaders={}&game_versions={}{lean}", enc(project), q(json!(loaders(kind, p))), q(json!([p.mc])));
    Ok(own_loader(get(&path)?.as_array().cloned().unwrap_or_default(), kind, p))
}

/// Of the versions of one number made for different loaders that all fit (a shader for Iris and for OptiFine; a mod
/// for Quilt and for Fabric in a Quilt game), the one for this game's own: there is nothing to choose there. The number
/// may name the loader too («7.3.44+forge-1.20.1»).
fn own_loader(list: Vec<Value>, kind: Kind, p: &Profile) -> Vec<Value> {
    let own = match kind {
        Kind::Shader => "iris",
        Kind::Mod if mod_loaders(p).len() > 1 => p.loader.as_str(),
        _ => return list,
    };
    let for_own = |v: &Value| v["loaders"].as_array().is_some_and(|l| l.iter().any(|x| x == own));
    let mut owned: HashSet<String> = HashSet::new();
    for v in list.iter().filter(|v| for_own(v)) {
        owned.insert(number(v));
    }
    list.into_iter().filter(|v| for_own(v) || !owned.contains(&number(v))).collect()
}

/// A version's number without the loader it may name: the same for one version made for several.
fn number(v: &Value) -> String {
    let all = s(&v["version_number"]).to_lowercase();
    let words = all.split(['-', '+', '_', ' ']).filter(|w| !["neoforge", "forge", "fabric", "quilt"].contains(w));
    words.collect::<Vec<_>>().join("-")
}

/// The versions of a project that fit this game, newest first.
pub fn versions(project: &str, kind: Kind, p: &Profile) -> Result<Vec<Remote>, String> {
    Ok(fitting(project, kind, p, true)?.iter().filter_map(|v| remote(v, None)).collect())
}

/// `versions` without what changed in each: where the window shows no changelog.
pub fn versions_only(project: &str, kind: Kind, p: &Profile) -> Result<Vec<Remote>, String> {
    Ok(fitting(project, kind, p, false)?.iter().filter_map(|v| remote(v, None)).collect())
}

/// One search result.
#[derive(Clone, Debug, Default)]
pub struct Hit {
    pub id: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    pub icon: String,
    pub categories: Vec<String>, // the ones Modrinth shows on the card, without loaders
    pub updated: String,         // when the project last changed (RFC 3339)
}

/// Modrinth's loaders (`/tag/loader`): it keeps them among the categories of a project.
const LOADERS: [&str; 29] = [
    "babric", "bta-babric", "bukkit", "bungeecord", "canvas", "datapack", "fabric", "folia", "forge", "geyser", "iris", "java-agent", "legacy-fabric",
    "liteloader", "minecraft", "modloader", "neoforge", "nilloader", "optifine", "ornithe", "paper", "purpur", "quilt", "rift", "spigot", "sponge",
    "vanilla", "velocity", "waterfall",
];

/// One search hit as Modrinth sends it.
fn hit(h: &Value) -> Hit {
    // The card shows only what the project is about, not its loaders.
    let shown = if h["display_categories"].is_array() { &h["display_categories"] } else { &h["categories"] };
    Hit {
        id: s(&h["project_id"]),
        title: s(&h["title"]),
        description: s(&h["description"]),
        author: s(&h["author"]),
        downloads: h["downloads"].as_u64().unwrap_or(0),
        icon: s(&h["icon_url"]),
        categories: shown.as_array().into_iter().flatten().filter_map(|c| c.as_str()).filter(|c| !LOADERS.contains(c)).map(String::from).collect(),
        updated: s(&h["date_modified"]),
    }
}

/// What the catalog asks Modrinth for.
#[derive(Clone, Debug, Default)]
pub struct Ask {
    pub text: String,
    pub kind: Kind, // `Datapack`: data packs that also come as a mod for this game's loader (they go in as a mod)
    pub sort: &'static str, // "relevance", "downloads", "newest" or "updated"
    pub categories: Vec<String>, // every one of them
    pub side: Side,
    pub hide: Vec<String>, // projects left out: the installed ones
    pub offset: usize,
}

/// Where a mod runs, as the catalog filters it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Any,
    Client, // runs in the player's game and is not needed on a server: one can join any server with it
    Server, // runs on the server and is not needed in the players' games
}

/// Modrinth's projects left out of one search at most: each is a few dozen bytes of the address (300 were
/// tried: about 12 KB, still answered). Beyond that the rest is left out of the page shown.
const HIDE_MAX: usize = 300;

/// The search as Modrinth's facets (`[[a, b], [c]]`: a or b, and c). Only what fits this game: its version and,
/// for mods, its loader.
pub fn facets(a: &Ask, p: &Profile) -> Value {
    let kind = match a.kind {
        Kind::Mod => "project_type:mod",
        Kind::Pack => "project_type:resourcepack",
        Kind::Shader => "project_type:shader",
        // A data pack that comes as a mod is found by its mod version: that is the one put in.
        Kind::Datapack => "all_project_types:datapack",
        Kind::Plugin => "project_type:plugin",
    };
    let mut f = vec![vec![kind.to_string()], vec![format!("versions:{}", p.mc)]];
    if matches!(a.kind, Kind::Mod | Kind::Datapack) && !p.loader.is_empty() {
        f.push(mod_loaders(p).iter().map(|l| format!("categories:{l}")).collect());
    }
    f.extend(a.categories.iter().map(|c| vec![format!("categories:{c}")]));
    let pair = |k: &str, v: &[&str]| v.iter().map(|v| format!("{k}:{v}")).collect::<Vec<_>>();
    match if a.kind == Kind::Mod { a.side } else { Side::Any } {
        Side::Any => {}
        Side::Client => f.extend([pair("client_side", &["required", "optional"]), pair("server_side", &["optional", "unsupported"])]),
        Side::Server => f.extend([pair("server_side", &["required", "optional"]), pair("client_side", &["optional", "unsupported"])]),
    }
    f.extend(a.hide.iter().take(HIDE_MAX).map(|id| vec![format!("project_id!={id}")]));
    json!(f)
}

/// Searches Modrinth for things that fit this game. Returns one page of 20 and the total number found.
pub fn search(a: &Ask, p: &Profile) -> Result<(Vec<Hit>, usize), String> {
    let (mut hits, total) = search_by(&a.text, &facets(a, p), a.sort, 20, a.offset)?;
    hits.retain(|h| !a.hide.contains(&h.id));
    Ok((hits, total))
}

/// One page of a search on Modrinth: `facets` as Modrinth takes them (`[[a, b], [c]]`: a or b, and c), `index`
/// the order. The hits and the total number found.
pub(crate) fn search_by(query: &str, facets: &Value, index: &str, limit: usize, offset: usize) -> Result<(Vec<Hit>, usize), String> {
    let path = format!("/search?query={}&facets={}&index={index}&limit={limit}&offset={offset}", enc(query), q(facets.clone()));
    let found = get(&path)?;
    Ok(found_page(&found))
}

/// The hits of a search answer and the total number found.
fn found_page(found: &Value) -> (Vec<Hit>, usize) {
    (found["hits"].as_array().into_iter().flatten().map(hit).collect(), found["total_hits"].as_u64().unwrap_or(0) as usize)
}

/// One of Modrinth's categories: what it is called, which kind of project it is for, the group it is shown in
/// ("categories", "features", "resolutions", "performance impact") and its picture (a small SVG of lines).
#[derive(Clone, Debug)]
pub struct Tag {
    pub name: String,
    pub kind: Kind, // data packs use the mods' categories
    pub header: String,
    pub icon: String,
}

/// Modrinth's categories for mods, resource packs and shaders. One request; the catalog asks once a session.
pub fn tags() -> Result<Vec<Tag>, String> {
    Ok(parse_tags(&get("/tag/category")?))
}

fn parse_tags(list: &Value) -> Vec<Tag> {
    let kind = |t: &str| match t {
        "mod" => Some(Kind::Mod),
        "resourcepack" => Some(Kind::Pack),
        "shader" => Some(Kind::Shader),
        _ => None, // modpacks, servers, plugins: not in the catalog
    };
    let mut tags: Vec<Tag> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| Some(Tag { name: t["name"].as_str()?.to_string(), kind: kind(t["project_type"].as_str()?)?, header: s(&t["header"]), icon: s(&t["icon"]) }))
        .filter(|t| !t.name.is_empty())
        .collect();
    // Modrinth sends them by name; within a group they stay so. Resolutions go by size ("8x-", "16x" … "512x+").
    let size = |n: &str| n.trim_end_matches(['x', '-', '+']).parse::<u32>().unwrap_or(u32::MAX);
    tags.sort_by(|a, b| (a.kind as u8, &a.header).cmp(&(b.kind as u8, &b.header)).then_with(|| if a.header == "resolutions" { size(&a.name).cmp(&size(&b.name)) } else { a.name.cmp(&b.name) }));
    tags
}

/// A required project, and the very version of it asked for, if the one asking names one.
type Need = (String, Option<String>);

/// The kinds a required project may be, the likeliest first: a mod, or a resource pack (a pack of additions asks for
/// the pack it adds to: Fresh Animations: Extensions 1.9 for Fresh Animations).
const NEEDED: [Kind; 2] = [Kind::Mod, Kind::Pack];

/// The version of a project that `Fix::Install` puts in, its kind, and the projects it requires. `kind`: `None` for
/// a required project, which is put in as what it is (`NEEDED`). The version named (picked
/// in the versions window, or asked for by a mod: Iris 1.11.7 asks for Sodium 0.9.2, and the newest Sodium, a beta,
/// says it breaks that Iris), when it fits this game; else the newest that fits of the updates offered (`channel`,
/// «Какие обновления предлагать»), and the newest of all where that has none (only betas for a new game).
pub(crate) fn chosen(project: &str, kind: Option<Kind>, p: &Profile, pinned: Option<&str>, channel: &str) -> Result<(Kind, Remote, Vec<Need>), String> {
    let kinds = kind.as_ref().map_or(&NEEDED[..], std::slice::from_ref);
    let has = |v: &Value, field: &str, want: &[&str]| v[field].as_array().is_some_and(|a| a.iter().any(|x| x.as_str().is_some_and(|x| want.contains(&x))));
    let mut found = pinned
        .and_then(|id| get(&format!("/version/{}", enc(id))).ok())
        .filter(|v| v["project_id"] == project && has(v, "game_versions", &[p.mc.as_str()]))
        .and_then(|v| Some((kinds.iter().copied().find(|&k| has(&v, "loaders", &loaders(k, p)))?, v)));
    for &k in kinds {
        if found.is_none() {
            let list = fitting(project, k, p, false)?;
            found = list.iter().find(|v| offered(channel, v["version_type"].as_str().unwrap_or(""))).or(list.first()).map(|v| (k, v.clone()));
        }
    }
    let (kind, v) = found.ok_or_else(|| no_version(kind, p))?;
    let r = remote(&v, None).ok_or_else(|| t!("net-no-files"))?;
    let needs = v["dependencies"].as_array().into_iter().flatten().filter(|d| d["dependency_type"] == "required");
    Ok((kind, r, needs.filter_map(|d| Some((d["project_id"].as_str()?.to_string(), d["version_id"].as_str().map(String::from)))).collect()))
}

/// Why `chosen` found nothing for the game. The loader is named only where it was the loader asked for: a resource
/// pack and a shader are made for a game version alone, and a required project (`kind`: `None`) was looked for as a
/// resource pack too.
pub(crate) fn no_version(kind: Option<Kind>, p: &Profile) -> String {
    match (kind, p.loader.as_str()) {
        (Some(Kind::Mod | Kind::Plugin) | None, "") => t!("net-no-version-plain", mc = &p.mc),
        (Some(Kind::Mod | Kind::Plugin), l) => t!("net-no-version", loader = crate::game::model::loader_name(l), mc = &p.mc),
        _ => t!("net-no-version-any", mc = &p.mc),
    }
}

/// A required project that would not come.
#[derive(Debug)]
#[derive(Clone)]
pub struct Lost {
    pub project: String,
    pub by: Kind,   // what asks for it: without it a mod may stop the game, a resource pack or a shader does not
    pub none: bool, // it has no version for this game; else Modrinth did not tell
    pub why: String,
}

/// What `install_plan` tells: the files that would come, each with its kind, and the required projects not found.
pub type Plan = (Vec<(Kind, Remote)>, Vec<Lost>);

/// A project as a line shows it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Face {
    pub title: String,
    pub icon: String,
    pub about: String, // what it is, in its author's words
    pub is_mod: bool,
}

/// What projects are called and look like: one request for a hundred of them. Empty when Modrinth does not answer.
pub(crate) fn faces(ids: &[&str]) -> HashMap<String, Face> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(100) {
        let Ok(Value::Array(list)) = get(&format!("/projects?ids={}", q(json!(chunk)))) else { break };
        let face = |x: &Value| Face { title: s(&x["title"]), icon: s(&x["icon_url"]), about: s(&x["description"]), is_mod: x["project_type"] == "mod" };
        out.extend(list.iter().filter(|x| x["title"].is_string()).map(|x| (s(&x["id"]), face(x))));
    }
    out
}

/// What Prism Launcher's records take from these projects (`launcher::prism`): the names and where they run. Empty when
/// Modrinth does not answer.
pub(crate) fn projects(ids: &[&str]) -> HashMap<String, Project> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(100) {
        let Ok(Value::Array(list)) = get(&format!("/projects?ids={}", q(json!(chunk)))) else { break };
        out.extend(list.iter().map(|x| (s(&x["id"]), named(x))));
    }
    out
}

/// What is told of a project before any file of it is looked at.
#[derive(Clone, Debug, Default)]
pub(crate) struct About {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub kind: Option<Kind>, // None: a modpack, a plugin or anything else that does not go into the game as one file
    pub downloads: u64,
    pub out: String, // since when anyone can see it there, "2026-12-29"
}

/// The same of several projects, by their ids or addresses.
pub(crate) fn about(ids: &[&str]) -> Result<Vec<About>, String> {
    let mut out = Vec::new();
    for chunk in ids.chunks(100) {
        let list = get(&format!("/projects?ids={}", q(json!(chunk))))?;
        let kind = |x: &Value| match x["project_type"].as_str() {
            Some("mod") => Some(Kind::Mod),
            Some("resourcepack") => Some(Kind::Pack),
            Some("shader") => Some(Kind::Shader),
            _ => None,
        };
        // "published" is the day its page was begun: it may have been approved, and seen by the first player, much later.
        let day = |x: &Value| ["approved", "published"].iter().find_map(|k| x[*k].as_str()?.get(..10)).unwrap_or("").to_string();
        let one = |x: &Value| About { id: s(&x["id"]), slug: s(&x["slug"]), title: s(&x["title"]), kind: kind(x), downloads: x["downloads"].as_u64().unwrap_or(0), out: day(x) };
        out.extend(list.as_array().into_iter().flatten().map(one));
    }
    Ok(out)
}

/// A project's names and sides alone.
pub(crate) fn named(x: &Value) -> Project {
    Project { title: s(&x["title"]), slug: s(&x["slug"]), client: s(&x["client_side"]), server: s(&x["server_side"]), ..Default::default() }
}

/// What `Fix::Install` would put in, without downloading anything: the files in the order `install` takes them
/// (the project, in `version` if one is named, then what it requires, as deep), each with its kind, and the
/// required projects that could not be found.
pub fn install_plan(project: &str, kind: Kind, p: &Profile, have: &[String], channel: &str, version: Option<&str>) -> Result<Plan, String> {
    walk(project, kind, have, version, &no_version(None, p), |id, kind, pinned| chosen(id, kind, p, pinned, channel))
}

/// `install_plan`, with what each project gives told by `choose`; `none`: its words for one with no version here.
fn walk(
    project: &str,
    kind: Kind,
    have: &[String],
    version: Option<&str>,
    none: &str,
    choose: impl Fn(&str, Option<Kind>, Option<&str>) -> Result<(Kind, Remote, Vec<Need>), String>,
) -> Result<Plan, String> {
    let mut seen: HashSet<String> = have.iter().cloned().collect();
    let (mut files, mut failed) = (Vec::new(), Vec::new());
    // (project, the version it is asked in, kind, who asks, depth), as `install` walks them: depth first, in the
    // order the version lists them.
    let mut todo = vec![(project.to_string(), version.map(String::from), Some(kind), kind, 0u8)];
    while let Some((id, pinned, kind, by, depth)) = todo.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        match choose(&id, kind, pinned.as_deref()) {
            Ok((kind, r, needs)) => {
                files.push((kind, r));
                if depth < 3 {
                    todo.extend(needs.into_iter().rev().map(|(d, v)| (d, v, None, kind, depth + 1)));
                }
            }
            Err(e) if id == project => return Err(e),
            Err(why) => failed.push(Lost { project: id, by, none: why == none, why }),
        }
    }
    Ok((files, failed))
}

/// The newest version of every known file for game version `mc`: sha1 -> version.
/// One request per kind of file, all at the same time; for mods, one per loader whose mods the game runs.
fn newest(items: &[Item], p: &Profile, mc: &str) -> (serde_json::Map<String, Value>, Option<String>) {
    // Which mods run there is up to that game version, not to the one now.
    let p = &Profile { mc: mc.into(), ..p.clone() };
    let mods = mod_loaders(p).into_iter().map(|l| (Kind::Mod, vec![l]));
    let queries: Vec<_> = mods.chain([Kind::Pack, Kind::Shader, Kind::Datapack, Kind::Plugin].map(|k| (k, loaders(k, p)))).collect();
    let found = std::thread::scope(|sc| {
        let asks: Vec<_> = queries
            .into_iter()
            .filter_map(|(k, loaders)| {
                let hashes: Vec<&str> = items.iter().filter(|i| i.kind == k && !i.local.sha1.is_empty()).map(|i| i.local.sha1.as_str()).collect();
                (!loaders.is_empty() && !hashes.is_empty()).then(|| {
                    let body = json!({"hashes": hashes, "algorithm": "sha1", "loaders": loaders, "game_versions": [mc]});
                    sc.spawn(move || post("/version_files/update", body))
                })
            })
            .collect();
        asks.into_iter().map(|h| h.join()).collect::<Vec<_>>()
    });
    let mut out = serde_json::Map::new();
    let mut error = None;
    for f in found {
        match f {
            Ok(Ok(Value::Object(m))) => {
                for (sha1, v) in m {
                    match out.get(&sha1) {
                        Some(had) if !beats(&v, had) => {}
                        _ => drop(out.insert(sha1, v)),
                    }
                }
            }
            Ok(Err(e)) => error = Some(e),
            _ => error = Some(t!("net-failed")),
        }
    }
    (out, error)
}

/// Whether `other`, made for a loader whose mods the game runs too, goes before `own`, made for the game's own: a later
/// one, but not the same version, which its author put up a little later.
fn beats(other: &Value, own: &Value) -> bool {
    number(other) != number(own) && other["date_published"].as_str() > own["date_published"].as_str()
}

/// Whether `u` is the version `v` over again, for another of the loaders whose mods the game runs: no update.
fn same_again(v: &Value, u: &Value, p: &Profile) -> bool {
    let runs = strings(&v["loaders"]).iter().any(|l| p.runs(l));
    runs && v["version_number"] != u["version_number"] && number(v) == number(u)
}

/// Fills title, current version and available update for every file Modrinth knows.
/// `channel` says which updates to offer: "release", "beta" (also betas) or "alpha" (everything).
pub fn lookup(items: &mut [Item], p: &Profile, channel: &str) -> Result<(), String> {
    let hashes: Vec<&str> = items.iter().filter(|i| !i.local.sha1.is_empty()).map(|i| i.local.sha1.as_str()).collect();
    let (known, upd) = std::thread::scope(|sc| {
        let known = sc.spawn(|| post("/version_files", json!({"hashes": hashes, "algorithm": "sha1"})));
        let upd = newest(items, p, &p.mc).0;
        (known.join().unwrap_or_else(|_| Err(t!("net-failed"))), upd)
    });
    let known = known?;
    let unique = |field: &str| -> Vec<&str> {
        let mut v: Vec<&str> = known.as_object().into_iter().flatten().filter_map(|(_, v)| v[field].as_str()).collect();
        v.sort();
        v.dedup();
        v
    };
    let (ids, uploaders) = (unique("project_id"), unique("author_id"));
    // Projects and the people who uploaded the versions, at the same time.
    let (projects, users) = std::thread::scope(|sc| {
        let users = sc.spawn(|| names(&format!("{API}/users"), &uploaders, "username"));
        let projects = if ids.is_empty() { Ok(Value::Null) } else { get(&format!("/projects?ids={}", q(json!(ids)))) };
        (projects, users.join().unwrap_or_default())
    });
    let projects = projects?;
    let info: HashMap<&str, &Value> = projects.as_array().into_iter().flatten().filter_map(|x| Some((x["id"].as_str()?, x))).collect();
    let mut org_ids: Vec<&str> = info.values().filter_map(|x| x["organization"].as_str()).collect();
    org_ids.sort();
    org_ids.dedup();
    let orgs = names("https://api.modrinth.com/v3/organizations", &org_ids, "name");
    let (mc, game) = (p.mc.as_str(), p); // `p` is the project below

    for it in items.iter_mut() {
        let Some(v) = known.get(&it.local.sha1) else { continue };
        it.current = remote(v, Some(&it.local.sha1));
        if let Some(p) = v["project_id"].as_str().and_then(|id| info.get(id)) {
            // A team project is named after its organization (Sodium -> CaffeineMC), otherwise after the uploader.
            let author = p["organization"].as_str().and_then(|o| orgs.get(o)).or_else(|| v["author_id"].as_str().and_then(|u| users.get(u)));
            it.project = Some(Project {
                title: s(&p["title"]),
                slug: s(&p["slug"]),
                description: s(&p["description"]),
                categories: p["categories"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(String::from)).collect(),
                client: s(&p["client_side"]),
                server: s(&p["server_side"]),
                downloads: p["downloads"].as_u64().unwrap_or(0),
                author: author.cloned().unwrap_or_default(),
                icon: s(&p["icon_url"]),
                issues: s(&p["issues_url"]),
                updated: s(&p["updated"]),
                has_game: p["game_versions"].as_array().is_some_and(|v| v.iter().any(|g| g == mc)),
                archived: p["status"] == "archived",
            });
        }
        let new = upd.get(&it.local.sha1).filter(|u| it.kind != Kind::Mod || !same_again(v, u, game)).and_then(|u| remote(u, None));
        if let (Some(c), Some(u)) = (&it.current, new) && u.version_id != c.version_id && u.date > c.date {
            it.update = Some(u);
        }
    }
    // The update query cannot ask for releases only. Where it found a version from a channel the user does not
    // want, look through that project's versions for the newest one that fits, six at a time.
    let allowed = |c: &str| offered(channel, c);
    let redo: Vec<usize> = (0..items.len()).filter(|&i| items[i].update.as_ref().is_some_and(|u| !allowed(&u.channel))).collect();
    let better = each(&redo, 6, |&i| {
        let it = &items[i];
        let project = it.current.as_ref().map(|c| c.project.as_str()).unwrap_or_default();
        (i, versions(project, it.kind, p).ok().and_then(|vs| vs.into_iter().find(|v| allowed(&v.channel))))
    });
    for (i, best) in better {
        let current = items[i].current.clone();
        items[i].update = best.filter(|b| current.as_ref().is_some_and(|c| b.version_id != c.version_id && b.date > c.date));
    }
    keep_variants(items, p);
    Ok(())
}

/// A variant stays itself: the newest file of a number may be another of its variants (Modrinth's update for any
/// Sildur's 2.01 is the 2.02 Extreme; Day Counter's "from 1" becomes "from 0"). Where the update's name says another
/// variant than the file's, the project's versions are read (six at a time): the same variant of the newer number is
/// the update; none there, the update is held back for a pick by hand (`Item::other_variant`). A project whose names
/// say no variant costs no request.
fn keep_variants(items: &mut [Item], p: &Profile) {
    use crate::game::variants;
    let title = |it: &Item| it.project.as_ref().map(|p| p.title.clone()).unwrap_or_default();
    let differ: Vec<usize> = (0..items.len())
        .filter(|&i| match (&items[i].current, &items[i].update) {
            (Some(c), Some(u)) => variants::key(c, &title(&items[i])) != variants::key(u, &title(&items[i])),
            _ => false,
        })
        .collect();
    let read = each(&differ, 6, |&i| {
        let project = items[i].current.as_ref().map(|c| c.project.clone()).unwrap_or_default();
        (i, versions(&project, items[i].kind, p).ok())
    });
    for (i, list) in read {
        let (Some(list), Some(c), Some(u)) = (list, items[i].current.clone(), items[i].update.clone()) else { continue };
        let t = title(&items[i]);
        let Some(group) = variants::numbers(&list, &t).into_iter().find(|g| list[g[0]].version == u.version) else { continue };
        match variants::same(&list, &group, &c, &t) {
            Some(j) => items[i].update = Some(list[j].clone()),
            None if group.len() > 1 => items[i].other_variant = items[i].update.take(),
            None => {} // one file of that number: only its name changed
        }
    }
}

/// A file Modrinth knows: its version, and its project's name, short name, picture and what it does.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub remote: Remote,
    pub title: String,
    pub slug: String,
    pub icon: String,
    pub about: String,
}

/// What Modrinth knows about these files, by SHA-1.
pub fn identify(sha1s: &[&str]) -> Result<HashMap<String, Found>, String> {
    if sha1s.is_empty() {
        return Ok(HashMap::new());
    }
    let known = post("/version_files", json!({"hashes": sha1s, "algorithm": "sha1"}))?;
    let mut ids: Vec<&str> = known.as_object().into_iter().flatten().filter_map(|(_, v)| v["project_id"].as_str()).collect();
    ids.sort();
    ids.dedup();
    let projects = if ids.is_empty() { Value::Null } else { get(&format!("/projects?ids={}", q(json!(ids))))? };
    let info: HashMap<&str, &Value> = projects.as_array().into_iter().flatten().filter_map(|x| Some((x["id"].as_str()?, x))).collect();
    Ok(known
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(sha1, v)| {
            let r = remote(v, Some(sha1))?;
            let p = info.get(r.project.as_str());
            let (title, slug, icon, about) = p.map_or_else(Default::default, |p| (s(&p["title"]), s(&p["slug"]), s(&p["icon_url"]), s(&p["description"])));
            Some((sha1.clone(), Found { remote: r, title, slug, icon, about }))
        })
        .collect())
}

/// Modrinth versions by their ids, as raw JSON; a removed one is just not there. A hundred a request, so the
/// address stays short.
pub fn versions_by_id(ids: &[&str]) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for chunk in ids.chunks(100) {
        out.extend(get(&format!("/versions?ids={}", q(json!(chunk))))?.as_array().cloned().unwrap_or_default());
    }
    Ok(out)
}

/// Whether a version of `kind` (release, beta, alpha) is among the updates offered: `channel` is the setting
/// «Какие обновления предлагать» ("release": only releases, "beta": betas too, "alpha": everything).
pub fn offered(channel: &str, kind: &str) -> bool {
    match channel {
        "alpha" => true,
        "beta" => kind != "alpha",
        _ => kind == "release",
    }
}

/// Which files already have a version for game version `mc`: sha1 -> the newest such version.
pub fn readiness(items: &[Item], p: &Profile, mc: &str) -> Result<HashMap<String, Remote>, String> {
    let (list, error) = newest(items, p, mc);
    if let Some(error) = error {
        return Err(error);
    }
    list.into_iter().map(|(sha1, v)| remote(&v, None).map(|r| (sha1, r)).ok_or_else(|| t!("net-failed"))).collect()
}

/// Mods Modrinth recognised before and does not now, after a lookup that otherwise worked. What it recognised
/// is remembered by SHA-1 (project, version) in `known.json`. Only ids go back to Modrinth: a version it still
/// has means the lookup hiccuped, and nothing is said; a version removed from a project that is still there
/// comes with a version to put in instead. Nothing is said when Modrinth cannot be asked.
pub fn vanished(root: &Path, items: &[Item], p: &Profile) -> Vec<Gone> {
    let home = crate::game::prefs::home(root);
    let path = home.join("known.json");
    let old: HashMap<String, (String, String)> = crate::game::scan::read_json(&path).unwrap_or_default();
    let (mut now, mut lost) = (HashMap::new(), Vec::new());
    for it in items.iter().filter(|it| it.kind == Kind::Mod && !it.local.sha1.is_empty()) {
        match (&it.current, old.get(&it.local.sha1)) {
            (Some(c), _) => {
                now.insert(it.local.sha1.clone(), (c.project.clone(), c.version_id.clone()));
            }
            (None, Some(k)) => {
                now.insert(it.local.sha1.clone(), k.clone());
                lost.push((it, k));
            }
            (None, None) => {}
        }
    }
    if now != old && !items.iter().any(|it| it.local.busy) && !crate::game::prefs::looks(root) {
        let _ = fs::create_dir_all(&home);
        let _ = crate::game::prefs::write_whole(&path, &serde_json::to_vec(&now).unwrap_or_default());
    }
    if lost.is_empty() {
        return Vec::new();
    }
    let ids = |f: fn(&(String, String)) -> &String| -> String {
        let mut v: Vec<&String> = lost.iter().map(|(_, k)| f(k)).collect();
        v.sort();
        v.dedup();
        q(json!(v))
    };
    let (still, projects) = std::thread::scope(|sc| {
        let projects = sc.spawn(|| get(&format!("/projects?ids={}", ids(|k| &k.0))));
        (get(&format!("/versions?ids={}", ids(|k| &k.1))), projects.join().unwrap_or_else(|_| Err(t!("net-failed"))))
    });
    let (Ok(Value::Array(still)), Ok(Value::Array(projects))) = (still, projects) else { return Vec::new() };
    let has = |list: &[Value], id: &str| list.iter().any(|x| x["id"] == id);
    lost.into_iter()
        .filter(|(_, (_, v))| !has(&still, v))
        .map(|(it, (project, _))| {
            let project_gone = !has(&projects, project);
            let other = if project_gone { None } else { versions(project, Kind::Mod, p).ok().and_then(|vs| vs.into_iter().next()) };
            Gone { path: it.path.clone(), project_gone, other }
        })
        .collect()
}

/// What Modrinth said about the files at the last lookup that worked, kept in `modrinth.json` next to `known.json`:
/// when it does not answer, the list still shows the names, icons and authors it gave (`recall`).
#[derive(Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Said {
    at: u64,                                           // when Modrinth was asked
    files: HashMap<String, (Remote, Option<Project>)>, // by SHA-1; what changed in a version is left out
}

fn said_path(root: &Path) -> PathBuf {
    crate::game::prefs::home(root).join("modrinth.json")
}

/// After a lookup that worked: remembers what Modrinth said about the files there now. Written when that changed; else only
/// the file's own time moves, once an hour, so the date it shows stays close.
pub fn remember(root: &Path, items: &[Item]) {
    if items.iter().any(|it| it.local.busy) || crate::game::prefs::looks(root) {
        return; // keep the previous complete lookup for the next offline scan
    }
    let path = said_path(root);
    let old: Said = crate::game::scan::read_json(&path).unwrap_or_default();
    let files: HashMap<String, (Remote, Option<Project>)> = items
        .iter()
        .filter_map(|it| {
            let mut c = it.current.clone()?;
            c.changelog.clear();
            Some((it.local.sha1.clone(), (c, it.project.clone())))
        })
        .collect();
    let now = crate::time::now();
    if files == old.files {
        if now.saturating_sub(asked_at(&path, &old)) >= 3600 {
            let _ = fs::File::options().write(true).open(&path).and_then(|f| f.set_modified(std::time::SystemTime::now()));
        }
        return;
    }
    let _ = fs::create_dir_all(crate::game::prefs::home(root));
    let _ = crate::game::prefs::write_whole(&path, &serde_json::to_vec(&Said { at: now, files }).unwrap_or_default());
}

/// When Modrinth said this last: as the file has it, or later, by the file's time.
fn asked_at(path: &Path, said: &Said) -> u64 {
    crate::time::mtime(path).min(crate::time::now()).max(said.at)
}

/// When Modrinth did not answer: what it said about these files at the last lookup that worked. When that was, if
/// it knew any of them.
pub fn recall(root: &Path, items: &mut [Item]) -> Option<u64> {
    let path = said_path(root);
    let said: Said = crate::game::scan::read_json(&path)?;
    let mut any = false;
    for it in items.iter_mut().filter(|it| it.current.is_none()) {
        if let Some((current, project)) = said.files.get(&it.local.sha1) {
            (it.current, it.project) = (Some(current.clone()), project.clone());
            any = true;
        }
    }
    any.then(|| asked_at(&path, &said))
}

/// Finds Modrinth projects for missing mod ids (mod ids usually match project slugs).
pub fn resolve(ids: &[String]) -> HashMap<String, (String, String)> {
    try_resolve(ids).unwrap_or_default()
}

pub fn try_resolve(ids: &[String]) -> Result<HashMap<String, (String, String)>, String> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let mut ask: Vec<String> = ids.iter().flat_map(|i| [i.clone(), i.replace('_', "-")]).collect();
    ask.dedup();
    let Value::Array(list) = get(&format!("/projects?ids={}", q(json!(ask))))? else { return Err(t!("net-failed")) };
    Ok(list.iter()
        .filter(|x| x["project_type"] == "mod")
        .filter_map(|x| {
            let slug = x["slug"].as_str()?;
            let id = ids.iter().find(|i| i.eq_ignore_ascii_case(slug) || i.replace('_', "-").eq_ignore_ascii_case(slug))?;
            Some((id.clone(), (s(&x["id"]), s(&x["title"]))))
        })
        .collect())
}

/// The mods new versions lack here (`together::Lack`), with their versions for the game `p`. Looked for by the id, which
/// usually is the project's address, then among the projects their pages name: a page is no proof, so what is in the
/// file decides (`together::Read::fill`). `channel`: the setting «Какие обновления предлагать»; the rest come after.
pub(crate) fn lacking(list: Vec<Lack>, p: &Profile, channel: &str) -> Vec<Lacking> {
    lacking_told(list, p, channel).0
}

/// `lacking`, and whether Modrinth answered all that was asked: if not, a mod that is not in the list may be there.
pub(crate) fn lacking_told(list: Vec<Lack>, p: &Profile, channel: &str) -> (Vec<Lacking>, bool) {
    let mut ask: Vec<String> = list.iter().flat_map(|l| [l.id.clone(), l.id.replace('_', "-")].into_iter().chain(l.projects.iter().cloned())).collect();
    ask.sort_unstable();
    ask.dedup();
    let answers: Vec<Option<Vec<Value>>> = ask.chunks(100).map(|c| get(&format!("/projects?ids={}", q(json!(c)))).ok()?.as_array().cloned()).collect();
    let mut told = answers.iter().all(Option::is_some);
    let known: Vec<Value> = answers.into_iter().flatten().flatten().filter(|x| x["project_type"] == "mod").collect();
    let mut out: Vec<Lacking> = Vec::new();
    for l in &list {
        let own = |x: &Value| x["slug"].as_str().is_some_and(|slug| [l.id.clone(), l.id.replace('_', "-")].iter().any(|i| i.eq_ignore_ascii_case(slug)));
        let named: Vec<&Value> = l.projects.iter().take(HINTS).filter_map(|id| known.iter().find(|x| x["id"] == **id)).filter(|x| !own(x)).collect();
        let by_id = known.iter().find(|x| own(x));
        let only = by_id.is_none() && named.len() == 1;
        out.extend(by_id.into_iter().map(|x| (x, true)).chain(named.into_iter().map(|x| (x, only))).map(|(x, sure)| Lacking {
            id: l.id.clone(),
            project: s(&x["id"]),
            title: s(&x["title"]),
            icon: s(&x["icon_url"]),
            about: s(&x["description"]),
            sure,
            options: Vec::new(),
        }));
    }
    let found = each(&out, 6, |f| (f.clone(), versions_only(&f.project, Kind::Mod, p))).into_iter().filter_map(|(f, all)| {
        // Modrinth did not tell: nothing is claimed of it.
        let mut options = all.inspect_err(|_| told = false).ok()?;
        options.sort_by_key(|v| !offered(channel, &v.channel));
        Some(Lacking { options, ..f })
    }).collect();
    (found, told)
}

/// How many of the projects a page names are looked into for one lacking mod.
const HINTS: usize = 6;

// ---------- a new version's own description, without downloading it ----------

/// A file on Modrinth's CDN, read in pieces the way a zip is read: its table of contents at the end, then
/// the one or two entries wanted. A mod's `fabric.mod.json` costs tens of kilobytes this way instead of the
/// whole file (Better End is 95 MB). Nothing is saved to disk.
pub(crate) struct Pieces {
    url: String,
    len: u64,
    pos: u64,
    buf: Vec<u8>,
    at: u64,    // where `buf` starts in the file
    piece: u64, // how much to ask for next: it grows while reading straight on
    got: u64,   // downloaded so far
    most: u64,  // and no more than this
    purse: Option<Arc<Purse>>, // nor more than is in it
    broke: Option<String>, // a request failed, and how: what was read is not all there is
}

/// Per file, a safety net. A part packed inside is read whole (packed again in the jar, it cannot be read from its end),
/// unless it is bigger than `PIECES_SKIP`: then the file says so (`Local::unread`). Of the 840 new versions in 23 popular
/// packs 14 have parts over 2 MB, and all but two of them are under 8 MB; those two (Essential) are 52 MB each, the whole
/// file, which is better downloaded once, for good. Before it goes in, a downloaded file is read whole all the same.
const PIECES_LIMIT: u64 = 32 << 20;
const PIECES_SKIP: u64 = 16 << 20;

impl Pieces {
    fn fetch(&mut self, from: u64) -> std::io::Result<()> {
        if self.got >= self.most {
            return Err(std::io::Error::other(t!("net-read-enough")));
        }
        self.piece = if super::parts() {
            super::download::part_size()
        } else if from == self.at + self.buf.len() as u64 {
            (self.piece * 2).min(1 << 20)
        } else {
            32 << 10
        };
        self.get(from, (from + self.piece).min(self.len) - 1)
    }

    /// Bytes `from..=to` of the file, into `buf`.
    fn get(&mut self, from: u64, to: u64) -> std::io::Result<()> {
        if self.purse.as_ref().is_some_and(|p| !p.take(to - from + 1)) {
            self.broke = Some(t!("net-read-enough"));
            return Err(std::io::Error::other(t!("net-read-enough")));
        }
        let got = self.ask(from, to);
        if let Err(e) = &got {
            self.broke = Some(e.to_string());
            if let Some(p) = &self.purse {
                p.miss();
            }
        }
        got
    }

    fn ask(&mut self, from: u64, to: u64) -> std::io::Result<()> {
        let resp = web().get(&self.url).header("Range", &format!("bytes={from}-{to}")).call().map_err(std::io::Error::other)?;
        if resp.status().as_u16() != 206 {
            // The server would send the whole file instead: not what this is for.
            return Err(std::io::Error::other(t!("net-no-ranges")));
        }
        // ureq stops at a body exactly as long as its limit, so one byte more; and never keep more than asked for.
        let read = resp.into_body().with_config().limit(to - from + 2).read_to_vec();
        if let Err(e) = &read {
            if super::parts() {
                super::download::smaller(); // broke off partway: smaller pieces from now on
            } else if matches!(e, ureq::Error::Timeout(_)) {
                super::download::early_stall(); // stalled once it began
            }
        }
        self.buf = read.map_err(std::io::Error::other)?;
        self.buf.truncate((to - from + 1) as usize);
        self.at = from;
        self.got += self.buf.len() as u64;
        Ok(())
    }
}

impl Read for Pieces {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        if self.pos >= self.len || out.is_empty() {
            return Ok(0);
        }
        if self.pos < self.at || self.pos >= self.at + self.buf.len() as u64 {
            self.fetch(self.pos)?;
        }
        let from = (self.pos - self.at) as usize;
        let n = out.len().min(self.buf.len().saturating_sub(from));
        out[..n].copy_from_slice(&self.buf[from..from + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for Pieces {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let p = match to {
            SeekFrom::Start(p) => p as i64,
            SeekFrom::End(d) => self.len as i64 + d,
            SeekFrom::Current(d) => self.pos as i64 + d,
        };
        self.pos = u64::try_from(p).map_err(|_| std::io::Error::other(t!("net-before-start")))?;
        Ok(self.pos)
    }
}

#[cfg(test)]
pub(crate) fn in_pieces(url: &str, size: u64, most: u64) -> Result<zip::ZipArchive<Pieces>, String> {
    open(url, size, most, None)
}

/// The zip at `url`, `size` bytes long, to be read in pieces: no more than `most` bytes of it.
fn open(url: &str, size: u64, most: u64, purse: Option<&Arc<Purse>>) -> Result<zip::ZipArchive<Pieces>, String> {
    if size == 0 {
        return Err(t!("net-no-size"));
    }
    let mut pieces = Pieces { url: url.to_string(), len: size, pos: 0, buf: Vec::new(), at: 0, piece: 32 << 10, got: 0, most, purse: purse.cloned(), broke: None };
    // A tiny file: one request for all of it costs no more than its pieces would. (For bigger ones the pieces
    // win: 40-80 KB of a 400 KB mod.)
    if size <= 128 << 10 && !super::parts() {
        pieces.get(0, size - 1).map_err(|e| e.to_string())?;
    }
    zip::ZipArchive::new(pieces).map_err(|e| e.to_string())
}

/// What a version on Modrinth says about itself inside (which mods and versions it needs, what it breaks),
/// read without downloading the file; and how many bytes that took. `reader`: for which loader (`Profile::reader`).
/// Modivi itself asks `Peeks`, which keeps the answers.
#[cfg(test)]
pub fn peek(r: &Remote, reader: &str) -> Result<(Local, u64), String> {
    let p = peek_with(r, reader, true, None)?;
    if p.local.loaders.is_empty() { Err(t!("net-unreadable")) } else { Ok((p.local, p.bytes)) }
}

/// What was read of a version's file.
pub(super) struct Peek {
    pub local: Local, // no loaders in it: no mod
    pub whole: bool,  // no request failed: the next reading would say the same
    #[cfg_attr(not(test), expect(dead_code, reason = "tests measure by it"))]
    pub bytes: u64,
}

/// `classes`: with the list of its classes. `purse`: the bytes there are for it; none: as many as it takes.
pub(super) fn peek_with(r: &Remote, reader: &str, classes: bool, purse: Option<&Arc<Purse>>) -> Result<Peek, String> {
    #[cfg(test)]
    if let Some(p) = super::peeks::fake::peek(r, classes, purse) {
        return p;
    }
    if !on_cdn(&r.url) {
        return Err(t!("net-suspicious-link", url = &r.url));
    }
    peek_at(r, reader, classes, purse)
}

fn peek_at(r: &Remote, reader: &str, classes: bool, purse: Option<&Arc<Purse>>) -> Result<Peek, String> {
    let mut zip = open(&r.url, r.size, PIECES_LIMIT, purse)?;
    // Nearly all of it is mods packed inside, which are read whole: in pieces, with what each brings too much, that is
    // more than the file.
    let inside: u64 = (0..zip.len()).filter_map(|i| zip.by_index_data(i).ok()).filter(|e| e.size() <= PIECES_SKIP && e.name().is_ok_and(|n| n.ends_with(".jar"))).map(|e| e.compressed_size()).sum();
    if inside * 5 >= r.size * 4 && r.size <= PIECES_LIMIT && !super::parts() {
        let mut p = zip.into_inner();
        if p.buf.len() as u64 != r.size {
            p.get(0, r.size - 1).map_err(|e| e.to_string())?;
        }
        zip = zip::ZipArchive::new(p).map_err(|e| e.to_string())?;
    }
    let mut l = Local { classes: classes.then(String::new), ..Default::default() };
    crate::game::jar::read_mod(&mut zip, &mut l, 0, PIECES_SKIP, reader);
    let p = zip.into_inner();
    if purse.is_some_and(|x| p.broke.is_some() && x.out()) {
        return Err(t!("net-read-enough"));
    }
    // Without its description it is not known what mod it is: taken for read, it would seem not to be the one others need.
    if let Some(e) = p.broke.as_ref().filter(|_| l.id.is_empty()) {
        return Err(e.clone());
    }
    Ok(Peek { local: l, whole: p.broke.is_none(), bytes: p.got })
}

/// New versions as `Peeks::read` read them: (old file, what its new version says), and (old file, why it was not read).
pub type Peeked = (Vec<(PathBuf, Local)>, Vec<(PathBuf, String)>);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::loaders::loader_latest;

    /// A page fits the game by its version, and a mod also by its loader (Quilt runs Fabric's); a resource pack and a
    /// shader whatever they list as loaders.
    #[test]
    fn a_page_fits_the_game() {
        let page = |versions: &[&str], loaders: &[&str]| PageInfo {
            game_versions: versions.iter().map(|v| v.to_string()).collect(),
            loaders: loaders.iter().map(|v| v.to_string()).collect(),
            ..Default::default()
        };
        let game = |mc: &str, loader: &str| Profile { mc: mc.into(), loader: loader.into(), ..Default::default() };
        let sodium = page(&["26.2", "26.3"], &["fabric", "neoforge"]);
        assert!(sodium.fits(&game("26.3", "fabric"), Kind::Mod));
        assert!(sodium.fits(&game("26.3", "quilt"), Kind::Mod));
        assert!(!sodium.fits(&game("26.3", "forge"), Kind::Mod));
        assert!(!sodium.fits(&game("1.21.11", "fabric"), Kind::Mod));
        assert!(page(&["26.3"], &["minecraft"]).fits(&game("26.3", "fabric"), Kind::Pack));
        assert!(page(&["26.3"], &["iris", "optifine"]).fits(&game("26.3", ""), Kind::Shader));
    }

    /// The server gives a jar's list of files, and then not its description: it is not read, not a mod of no name.
    #[test]
    fn a_description_that_does_not_come() {
        use std::io::{Read, Write};
        let noise: Vec<u8> = (0..300_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        let jar = crate::testkit::jar(&[("fabric.mod.json", br#"{"id":"map","version":"2"}"#), ("big.bin", &noise)]);
        let server = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let r = Remote { url: format!("http://{}/map.jar", server.local_addr().unwrap()), size: jar.len() as u64, ..Default::default() };
        let refuses = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let no = refuses.clone();
        std::thread::spawn(move || {
            for mut s in server.incoming().flatten() {
                let mut asked = [0u8; 2048];
                let n = s.read(&mut asked).unwrap_or(0);
                let text = String::from_utf8_lossy(&asked[..n]).to_lowercase();
                let range = text.split("range: bytes=").nth(1).and_then(|x| x.lines().next()?.trim().split_once('-')).and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)));
                let Some((from, to)) = range else { continue };
                let (head, body) = if from < 1000 && no.load(std::sync::atomic::Ordering::Relaxed) { ("507 Insufficient Storage", &b""[..]) } else { ("206 Partial Content", &jar[from..=to]) };
                let _ = s.write_all(&[format!("HTTP/1.1 {head}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes(), body].concat());
            }
        });
        let got = peek_at(&r, "fabric", false, None).map(|p| p.local.id);
        assert!(got.as_ref().is_err_and(|e| e.contains("507")), "{got:?}");
        refuses.store(false, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(peek_at(&r, "fabric", false, None).map(|p| (p.local.id, p.whole)), Ok(("map".into(), true)));
    }

    /// Answers of the wrong shape, cut short or with a part missing: what can be read of them is, and nothing falls.
    #[test]
    fn odd_answers() {
        let sha1 = "odd-answers-1";
        let whole = json!({"id": "v2", "project_id": "OddAnswr", "version_number": "2", "version_type": "release", "date_published": "2026-02-01", "loaders": ["fabric"], "game_versions": ["26.3"], "files": [{"hashes": {"sha1": sha1}, "filename": "a.jar"}], "dependencies": [{"dependency_type": "required", "project_id": "OddAnswr"}]});
        let none = [json!(null), json!([]), json!({}), json!("busy"), json!(7), json!({ sha1: null }), json!({ sha1: [] }), json!({ sha1: { "files": [] } }), json!([null, 1, [], {}])];
        let mut parts: Vec<Value> = whole.as_object().unwrap().keys().map(|k| { let mut v = whole.clone(); v[k] = json!([{}]); json!({ sha1: v }) }).collect();
        parts.push(json!({ sha1: whole.clone() }));
        for odd in none.iter().chain(&parts) {
            let said = odd.clone();
            let _made = crate::testkit::answers(move |url, body| {
                let ours = body.to_string().contains("odd-answers-1") || url.contains("OddAnswr");
                ours.then(|| Ok(if url.contains("version_files") || said[sha1].is_null() { said.clone() } else if url.ends_with("OddAnswr") { said[sha1].clone() } else { json!([said[sha1]]) }))
            });
            let mut items = [crate::testkit::item("mods/a.jar", Local { sha1: sha1.into(), ..crate::testkit::fabric("a", "1") })];
            let game = crate::testkit::fabric_game();
            let _ = lookup(&mut items, &game, "release");
            assert_eq!(items[0].current.is_some(), odd[sha1]["files"][0].is_object(), "{odd}");
            let _ = (identify(&[sha1]), readiness(&items, &game, "26.4"), project_page("OddAnswr"), versions("OddAnswr", Kind::Mod, &game));
            let _ = install_plan("OddAnswr", Kind::Mod, &game, &[], "release", None);
        }
    }

    /// What Modrinth said comes back when it does not answer, without what changed in each version, and only for
    /// files it knew.
    #[test]
    fn remembers_what_modrinth_said() {
        let root = crate::testkit::temp("net-said");
        let known = |sha1: &str, title: &str| Item {
            local: Local { sha1: sha1.into(), ..Default::default() },
            current: Some(Remote { project: "p".into(), version: "1.0".into(), changelog: "long text".into(), ..Default::default() }),
            project: Some(Project { title: title.into(), icon: "https://cdn.modrinth.com/i.png".into(), ..Default::default() }),
            ..Default::default()
        };
        remember(&root, &[known("aa", "A"), known("bb", "B")]);
        let bare = |sha1: &str| Item { local: Local { sha1: sha1.into(), ..Default::default() }, ..Default::default() };
        let mut items = [bare("aa"), bare("cc")];
        let at = recall(&root, &mut items).expect("known files come back");
        assert!(crate::time::now().abs_diff(at) < 60);
        assert_eq!(items[0].project.as_ref().map(|p| p.title.as_str()), Some("A"));
        assert_eq!(items[0].current.as_ref().map(|c| (c.version.as_str(), c.changelog.as_str())), Some(("1.0", "")));
        assert!(items[1].current.is_none() && items[1].project.is_none());
        assert_eq!(recall(&root, &mut [bare("zz")]), None, "nothing known: no date");
        let _ = fs::remove_dir_all(&root);
    }

    /// A new version's own description, read from Modrinth in pieces: far less than the file.
    #[test]
    #[ignore]
    fn peeks_without_downloading() {
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), ..Default::default() };
        for project in ["betterend", "sodium-extra"] {
            let v = versions(project, Kind::Mod, &p).unwrap().into_iter().next().unwrap();
            let (l, got) = peek(&v, "fabric").unwrap();
            assert!(!l.id.is_empty() && !l.version.is_empty(), "{project}");
            assert!(got < 3 << 20 && got < v.size, "{project}: read {} KB of {} KB", got / 1024, v.size / 1024);
        }
    }

    /// Real Modrinth: Sildur's Vibrant Shaders for 26.3 is six files of 2.02. A Lite is updated to the Lite, not to the
    /// Extreme Modrinth calls newest; a variant 2.02 does not have is held back for a pick by hand. The shader's
    /// versions for Iris and OptiFine are one file each, not two to choose from.
    #[test]
    #[ignore]
    fn an_update_keeps_its_variant() {
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), ..Default::default() };
        let old = |name: &str| Remote { project: "sildurs-vibrant-shaders".into(), version: "2.01".into(), name: name.into(), date: "2026-01-01".into(), ..Default::default() };
        let all = versions("sildurs-vibrant-shaders", Kind::Shader, &p).unwrap();
        let extreme = all.iter().find(|v| v.name.ends_with("2.02 Extreme")).unwrap().clone();
        let item = |name: &str| Item {
            kind: Kind::Shader,
            current: Some(old(name)),
            update: Some(extreme.clone()),
            project: Some(Project { title: "Sildur's Vibrant Shaders".into(), ..Default::default() }),
            ..Default::default()
        };
        let mut items = [item("Sildur's Vibrant Shaders 2.01 Lite"), item("Sildur's Vibrant Shaders 2.01 Ultra")];
        keep_variants(&mut items, &p);
        assert_eq!(items[0].update.as_ref().map(|u| u.name.as_str()), Some("Sildur's Vibrant Shaders 2.02 Lite"));
        assert!(items[1].update.is_none() && items[1].other_variant.as_ref().is_some_and(|o| o.version == "2.02"), "no Ultra in 2.02: picked by hand");
        // Later releases add a new set of files to the same feed.
        for number in ["2.02", "2.03"] {
            let mut names: Vec<_> = all.iter().filter(|v| v.version == number).map(|v| v.name.clone()).collect();
            names.sort();
            let expected = ["Extreme", "Extreme Volumetric Lighting", "High", "High-Motionblur", "Lite", "Medium"]
                .map(|suffix| format!("Sildur's Vibrant Shaders {number} {suffix}"));
            assert_eq!(names, expected);
        }
    }

    /// What Modrinth recognised is remembered by SHA-1, only for mods still there; with nothing lost, nobody is asked.
    #[test]
    fn remembers_what_modrinth_knew() {
        let root = crate::testkit::temp("known");
        let p = Profile::default();
        let mut a = Item { kind: Kind::Mod, path: root.join("mods/a.jar"), ..Default::default() };
        a.local.sha1 = "aaa".into();
        a.current = Some(Remote { project: "P".into(), version_id: "V".into(), ..Default::default() });
        let mut b = Item { kind: Kind::Mod, path: root.join("mods/b.jar"), ..Default::default() };
        b.local.sha1 = "bbb".into(); // never known: nothing to remember
        assert!(vanished(&root, &[a, b], &p).is_empty());
        let read = || -> HashMap<String, (String, String)> { serde_json::from_slice(&fs::read(root.join("modivi/known.json")).unwrap()).unwrap() };
        assert_eq!(read(), HashMap::from([("aaa".to_string(), ("P".to_string(), "V".to_string()))]));
        assert!(vanished(&root, &[], &p).is_empty()); // the file left the folder: forgotten
        assert!(read().is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    /// Real Modrinth, ids only: a remembered file it no longer recognises. A version still there (the lookup
    /// hiccuped) says nothing; a version removed from a living project comes with another version; a project
    /// that is gone is said to be gone.
    #[test]
    #[ignore]
    fn tells_what_modrinth_removed() {
        let root = crate::testkit::temp("removed");
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), ..Default::default() };
        let real = versions("fabric-api", Kind::Mod, &p).unwrap().remove(0);
        let mk = |n: &str, project: &str, version: &str| {
            let mut it = Item { kind: Kind::Mod, path: root.join(format!("mods/{n}.jar")), ..Default::default() };
            it.local.sha1 = n.repeat(40);
            it.current = Some(Remote { project: project.into(), version_id: version.into(), ..Default::default() });
            it
        };
        let items = vec![mk("1", &real.project, &real.version_id), mk("2", &real.project, "zzzzzzzz"), mk("3", "zzzzzzzz", "zzzzzzzz")];
        assert!(vanished(&root, &items, &p).is_empty());
        let lost: Vec<Item> = items.into_iter().map(|it| Item { current: None, ..it }).collect();
        let gone = vanished(&root, &lost, &p);
        assert_eq!(gone.len(), 2, "{gone:#?}");
        let g = |n: &str| gone.iter().find(|g| g.path.ends_with(format!("{n}.jar"))).unwrap();
        assert!(!g("2").project_gone && g("2").other.as_ref().is_some_and(|o| o.project == real.project && o.url.starts_with("https://cdn.modrinth.com/")));
        assert!(g("3").project_gone && g("3").other.is_none());
        let _ = fs::remove_dir_all(&root);
    }

    /// NeoForge for 1.20.1 runs Forge's mods, so their builds are looked for beside its own; for no other version of it.
    /// Of one version made for both, its own goes first, whichever was put up later and whatever its number says of the
    /// loader; a later version for Forge alone goes before it.
    #[test]
    fn forge_builds_for_the_first_neoforge() {
        let game = |mc: &str, loader: &str| Profile { mc: mc.into(), loader: loader.into(), ..Default::default() };
        let first = game("1.20.1", "neoforge");
        assert_eq!(mod_loaders(&first), ["neoforge", "forge"]);
        assert_eq!(mod_loaders(&game("1.20.4", "neoforge")), ["neoforge"]);
        assert_eq!(mod_loaders(&game("1.21.1", "neoforge")), ["neoforge"]);
        assert_eq!(mod_loaders(&game("1.20.1", "forge")), ["forge"]);
        assert_eq!((mod_loaders(&game("1.20.1", "quilt")), mod_loaders(&game("1.20.1", "fabric")), mod_loaders(&game("1.20.1", ""))), (vec!["quilt", "fabric"], vec!["fabric"], vec![]));
        let ask = Ask::default();
        assert!(facets(&ask, &first).to_string().contains(r#"["categories:neoforge","categories:forge"]"#));
        let page = PageInfo { game_versions: vec!["1.20.1".into(), "1.21.1".into()], loaders: vec!["forge".into()], ..Default::default() };
        assert!(page.fits(&first, Kind::Mod) && !page.fits(&game("1.21.1", "neoforge"), Kind::Mod));

        let v = |number: &str, loaders: &[&str], day: u8| json!({"version_number": number, "loaders": loaders, "date_published": format!("2026-01-{day:02}T00:00:00Z")});
        let (f3, f2, n2, f1) = (v("3.0+forge-1.20.1", &["forge"], 9), v("2.0+forge-1.20.1", &["forge"], 5), v("2.0+neoforge-1.20.1", &["neoforge"], 4), v("1.0", &["forge"], 1));
        let list = vec![f3.clone(), f2.clone(), n2.clone(), f1.clone()];
        assert_eq!(own_loader(list.clone(), Kind::Mod, &first), [f3.clone(), n2.clone(), f1.clone()]);
        assert_eq!(own_loader(list.clone(), Kind::Mod, &game("1.20.1", "forge")), list);
        assert!(!beats(&f2, &n2) && beats(&f3, &n2) && !beats(&f1, &n2));
        assert!(same_again(&f2, &n2, &first) && !same_again(&n2, &f3, &first), "the same version is no update");
        assert!(!same_again(&f2, &n2, &game("1.21.1", "neoforge")), "a file for another loader gets the right one");
    }

    /// The same at Modrinth itself: JEI for 1.20.1 is out for Forge alone. Needs the network.
    #[test]
    #[ignore]
    fn modrinth_has_forge_builds_for_the_first_neoforge() {
        let game = |mc: &str| Profile { mc: mc.into(), loader: "neoforge".into(), ..Default::default() };
        let list = versions_only("jei", Kind::Mod, &game("1.20.1")).unwrap();
        assert!(list.iter().all(|v| v.loaders == ["forge"]) && !list.is_empty());
        let old = list.last().unwrap();
        let item = |loader: &str| Item { kind: Kind::Mod, local: Local { sha1: old.sha1.clone(), loaders: vec![loader.into()], ..Default::default() }, ..Default::default() };
        let mut items = [item("forge")];
        lookup(&mut items, &game("1.20.1"), "alpha").unwrap();
        assert_eq!(items[0].update.as_ref().map(|u| &u.version_id), Some(&list[0].version_id));
        // Told for the game it would move to, not for the one now.
        let there = readiness(&items, &game("1.20.1"), "1.21.1").unwrap();
        assert!(there.values().all(|v| v.loaders.contains(&"neoforge".to_string())), "{there:?}");
        assert!(search(&Ask { text: "just enough items".into(), sort: "relevance", ..Default::default() }, &game("1.20.1")).unwrap().0.iter().any(|h| h.id == list[0].project));
    }

    /// What has no version is told with the loader only for what a loader runs: not for a resource pack, and not for
    /// a required project, which may be one.
    #[test]
    fn the_loader_is_named_only_for_a_mod() {
        crate::i18n::set("ru");
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), ..Default::default() };
        assert_eq!(no_version(Some(Kind::Mod), &p), "на Modrinth нет версии под Fabric 26.3");
        assert_eq!(no_version(Some(Kind::Pack), &p), "на Modrinth нет версии для игры 26.3");
        assert_eq!(no_version(None, &p), "на Modrinth нет версии для игры 26.3");
        let plain = Profile { loader: String::new(), ..p };
        assert_eq!(no_version(Some(Kind::Mod), &plain), "на Modrinth нет версии для игры 26.3 без модов");
        assert_eq!(no_version(None, &plain), "на Modrinth нет версии для игры 26.3 без модов");
    }

    /// What comes with a resource pack or a shader, without the network: nothing with a pack that asks for nothing, the
    /// mods it asks for with another, no second Iris with a shader; a mod with no version here is told, with who asks.
    #[test]
    fn what_comes_with_a_pack() {
        let choose = |id: &str, kind: Option<Kind>, _: Option<&str>| {
            let needs: &[&str] = match id { "patrix" => &["etf", "emf"], "shader" => &["iris"], "etf" => &["lib"], _ => &[] };
            match id {
                "emf" => Err("none".to_string()),
                "lib" => Err("offline".to_string()),
                _ => Ok((kind.unwrap_or(Kind::Mod), Remote { project: id.into(), ..Default::default() }, needs.iter().map(|n| (n.to_string(), None)).collect())),
            }
        };
        let plan = |id: &str, kind, have: &[&str]| {
            let have: Vec<String> = have.iter().map(|h| h.to_string()).collect();
            let (files, lost) = walk(id, kind, &have, None, "none", choose).unwrap();
            let files: Vec<(Kind, String)> = files.into_iter().map(|(k, r)| (k, r.project)).collect();
            (files, lost.into_iter().map(|l| (l.project, l.by, l.none)).collect::<Vec<_>>())
        };
        assert_eq!(plan("plain", Kind::Pack, &[]), (vec![(Kind::Pack, "plain".into())], vec![]));
        assert_eq!(plan("shader", Kind::Shader, &["iris"]), (vec![(Kind::Shader, "shader".into())], vec![]));
        assert_eq!(plan("shader", Kind::Shader, &[]).0, [(Kind::Shader, "shader".into()), (Kind::Mod, "iris".into())]);
        let (files, lost) = plan("patrix", Kind::Pack, &[]);
        assert_eq!(files, [(Kind::Pack, "patrix".into()), (Kind::Mod, "etf".into())]);
        assert_eq!(lost, [("lib".into(), Kind::Mod, false), ("emf".into(), Kind::Pack, true)]);
    }

    /// Real network: a resource pack that asks for another one gets it as a resource pack; it was looked for as a
    /// mod and not found (Fresh Animations: Extensions 1.9.2 requires Fresh Animations). A mod's mod stays a mod.
    #[test]
    #[ignore]
    fn a_required_pack_comes_as_a_pack() {
        let p = Profile { mc: "26.3".into(), loader: "fabric".into(), ..Default::default() };
        let old = versions_only("YAVTU8mK", Kind::Pack, &p).unwrap().into_iter().find(|v| v.version == "1.9.2").unwrap();
        let (files, failed) = install_plan("YAVTU8mK", Kind::Pack, &p, &[], "release", Some(&old.version_id)).unwrap();
        let got: Vec<(Kind, &str)> = files.iter().map(|(k, r)| (*k, r.project.as_str())).collect();
        assert_eq!(got, [(Kind::Pack, "YAVTU8mK"), (Kind::Pack, "50dA9Sha")], "{failed:?}");
        let (files, _) = install_plan("iris", Kind::Mod, &p, &[], "release", None).unwrap();
        assert!(files.len() >= 2 && files.iter().all(|(k, _)| *k == Kind::Mod), "{files:?}");
    }

    /// Search finds Sodium for this game; its versions list is not empty; Fabric has a loader for 26.3.
    #[test]
    #[ignore]
    fn search_versions_loader() {
        let p = Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let ask = Ask { text: "sodium".into(), sort: "relevance", ..Default::default() };
        let (hits, total) = search(&ask, &p).unwrap();
        let sodium = hits.iter().find(|h| h.title == "Sodium").expect("Sodium found");
        assert!(total > 0 && sodium.categories.contains(&"optimization".to_string()) && !sodium.categories.contains(&"fabric".to_string()), "{sodium:?}");
        // Hidden as installed: not found, and the total says so.
        let (left, fewer) = search(&Ask { hide: vec![sodium.id.clone()], ..ask }, &p).unwrap();
        assert!(!left.iter().any(|h| h.title == "Sodium") && fewer < total, "{fewer} of {total}");
        // Categories: mods, packs and shaders, each with its picture where Modrinth has one.
        let tags = tags().unwrap();
        assert!(tags.iter().any(|t| t.kind == Kind::Shader && t.header == "performance impact" && t.name == "potato"));
        assert!(tags.iter().filter(|t| t.kind == Kind::Mod).all(|t| t.icon.starts_with("<svg")));
        let (full, lean) = (versions("sodium", Kind::Mod, &p).unwrap(), versions_only("sodium", Kind::Mod, &p).unwrap());
        assert!(!full.is_empty());
        let ids = |l: &[Remote]| l.iter().map(|v| v.version_id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&full), ids(&lean), "the same versions, only without what changed");
        assert!(lean.iter().all(|v| v.changelog.is_empty()) && full.iter().any(|v| !v.changelog.is_empty()));
        assert!(loader_latest("fabric", "26.3").is_some());
    }

    /// «Загрузка по частям»: many files are asked about in several questions, each with all but the hashes the same.
    #[test]
    fn hashes_in_several_questions() {
        let hashes: Vec<String> = (0..40).map(|i| format!("{i:040}")).collect();
        let body = json!({"hashes": hashes, "algorithm": "sha1", "game_versions": ["26.3"]});
        let parts = split_hashes(&body, 16);
        assert_eq!(parts.iter().map(|p| p["hashes"].as_array().unwrap().len()).collect::<Vec<_>>(), [16, 16, 8]);
        assert!(parts.iter().all(|p| p["algorithm"] == "sha1" && p["game_versions"] == json!(["26.3"])));
        assert_eq!(parts.iter().flat_map(|p| p["hashes"].as_array().unwrap().clone()).collect::<Vec<_>>(), body["hashes"].as_array().unwrap().clone());
    }
}
