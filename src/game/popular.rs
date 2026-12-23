//! Popular modpacks, read as the game folders they make: put together by people who know mods, and played by many. So
//! nearly every problem told of one is a false alarm, for which a player would switch off a mod that works.
//!
//! `cargo test popular_packs -- --ignored --nocapture` reads the packs below and prints what Modivi would tell of each.
//! No mod is downloaded whole: of each jar only its descriptions are read, in pieces, and put into a hollow jar of the
//! same names. They stay in `<temp>/modivi-popular`, so the next run needs no network; delete a pack's folder there to
//! read it anew.
//!
//! `cargo test popular_updates -- --ignored --nocapture` updates every mod of those packs, but for the changes: which go
//! in by themselves, which with others, which not and why (`together`), and that what is let in brings no problem.

use super::checks::check;
use super::model::{Kind, Level, Profile, Project, Remote, Report};
use super::scan::{configs, plain_name, read_json, relations, scan_local};
use crate::net::{each, enc, modrinth, q};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read, Seek, Write};
use std::path::{Path, PathBuf};

/// The newest release of a pack (its name on Modrinth) for a loader and, if named, a game version.
const PACKS: [(&str, &str, &str); 23] = [
    ("fabulously-optimized", "fabric", ""),
    ("fabulously-optimized", "fabric", "1.18.2"),
    ("vanilla-perfected", "fabric", ""),
    ("better-adventures-plus-plus", "fabric", ""),
    ("cobblemon-fabric", "fabric", ""),
    ("cobbleverse", "fabric", ""),
    ("better-mc-fabric-bmc2", "fabric", ""),
    ("prominence-2-fabric", "fabric", ""),
    ("homestead", "fabric", ""),
    ("cabricality", "quilt", ""),
    ("the-content-smp", "quilt", ""),
    ("optimized-fps", "neoforge", ""),
    ("technical-electrical", "neoforge", ""),
    ("fom", "neoforge", ""),
    ("better-mc-neoforge-bmc5", "neoforge", ""),
    ("the-pixelmon-modpack", "neoforge", ""),
    ("terrafirmacraftmodpack", "neoforge", ""),
    ("better-mc-forge-bmc4", "forge", ""),
    ("medieval-mc-forge-mmc4", "forge", ""),
    ("prehistoric-world-modpack", "forge", ""),
    ("zombie-invade-100-days", "forge", ""),
    ("create_plus", "forge", "1.19.2"),
    ("new-berks-dawn", "forge", ""),
];

/// A jar packed in a mod, or a mod packed in the pack itself, is read whole up to this size, unless it lies unpacked.
const WHOLE: u64 = 8 << 20;

/// What of a jar is kept: the files that say what it is. Of the rest only names, one for each folder.
fn telling(name: &str) -> bool {
    const FILES: [&str; 8] = ["fabric.mod.json", "quilt.mod.json", "META-INF/mods.toml", "META-INF/neoforge.mods.toml", "META-INF/jarjar/metadata.json", "META-INF/MANIFEST.MF", "mcmod.info", "pack.mcmeta"];
    FILES.contains(&name) || name.starts_with("META-INF/services/")
}

/// One type for a jar and for the jars inside it.
trait Source: Read + Seek {}
impl<T: Read + Seek> Source for T {}

/// The same jar with nothing in it but what tells of it, the jars packed inside too; those too big go to `unread`.
fn hollow(jar: &mut dyn Source, unread: &mut Vec<String>) -> zip::result::ZipResult<Vec<u8>> {
    let mut zip = zip::ZipArchive::new(jar)?;
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let plain = zip::write::SimpleFileOptions::default();
    let mut dirs = HashSet::new();
    let list: Vec<(String, u64, bool)> =
        (0..zip.len()).filter_map(|i| zip.by_index_data(i).ok().and_then(|e| Some((e.name().ok()?.into_owned(), e.size(), e.compression() == zip::CompressionMethod::Stored)))).collect();
    for (name, size, stored) in list {
        let bytes = if name.ends_with(".jar") {
            if stored {
                let inner = zip.by_name_seek(&name)?;
                hollow(&mut std::io::BufReader::new(inner), unread).unwrap_or_default()
            } else if size <= WHOLE {
                let mut b = Vec::new();
                zip.by_name(&name)?.read_to_end(&mut b)?;
                hollow(&mut Cursor::new(b), unread).unwrap_or_default()
            } else {
                unread.push(format!("{name} ({} MB)", size >> 20));
                continue;
            }
        } else if telling(&name) {
            let mut b = Vec::new();
            zip.by_name(&name)?.read_to_end(&mut b)?;
            b
        } else {
            let dir: Vec<&str> = name.split('/').collect();
            if name.ends_with('/') || !dirs.insert(dir[..dir.len() - 1].join("/")) {
                continue;
            }
            Vec::new()
        };
        if out.start_file(name, plain).is_ok() {
            out.write_all(&bytes)?;
        }
    }
    Ok(out.finish()?.into_inner())
}

/// The size of a file on the server: some packs tell another one.
fn real_size(url: &str) -> Option<u64> {
    let said = crate::net::web().get(url).header("Range", "bytes=0-0").call().ok()?;
    said.headers().get("Content-Range")?.to_str().ok()?.rsplit('/').next()?.parse().ok()
}

/// What Modrinth says of a file: its version there, its project, the update.
type Said = (Option<Remote>, Option<Project>, Option<Remote>);

/// What stays of a pack between runs, besides its folder.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Kept {
    name: String,
    game: Value,                   // the pack's own `dependencies`
    sums: HashMap<String, String>, // path -> the SHA-1 of the real file
    unread: Vec<String>,
    online: Option<HashMap<String, Said>>, // by SHA-1
    loader: Option<String>,
    found: HashMap<String, Option<(String, String)>>, // mod ids looked for on Modrinth
    #[serde(default)]
    updates: Option<HashMap<String, Remote>>, // the newest releases, by SHA-1 of what is there
    #[serde(default)]
    news: HashMap<String, Result<super::model::Local, String>>, // what they say of themselves, by version
}

fn get(root: &Path, slug: &str, loader: &str, mc: &str) -> Result<Kept, String> {
    let games = if mc.is_empty() { String::new() } else { format!("&game_versions={}", q(json!([mc]))) };
    let list = modrinth::get(&format!("/project/{}/version?loaders={}{games}&include_changelog=false", enc(slug), q(json!([loader]))))?;
    let v = list.as_array().into_iter().flatten().find(|v| v["version_type"] == "release").ok_or("no release")?;
    let r = modrinth::remote(v, None).ok_or("no file")?;
    let mut pack = modrinth::in_pieces(&r.url, r.size, 256 << 20)?;
    let index = super::jar::entry(&mut pack, crate::share::pack::INDEX).and_then(|b| super::jar::json(&b)).ok_or("no index")?;
    let mut kept = Kept { name: format!("{slug} {}", r.version), game: index["dependencies"].clone(), ..Default::default() };
    let put = |rel: &str, bytes: &[u8]| {
        let to = root.join(rel);
        fs::create_dir_all(to.parent().unwrap_or(root)).and_then(|()| fs::write(&to, bytes)).map_err(|e| format!("{rel}: {e}"))
    };
    let fine = |rel: &str| rel.split('/').all(plain_name) && !rel.starts_with("modivi/") && !rel.starts_with("saves/");

    let files: Vec<(String, String, String, u64)> = index["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["env"]["client"] != "unsupported")
        .filter_map(|f| Some((f["path"].as_str()?.to_string(), f["downloads"][0].as_str()?.to_string(), f["hashes"]["sha1"].as_str()?.to_string(), f["fileSize"].as_u64()?)))
        .filter(|(path, url, ..)| fine(path) && modrinth::on_cdn(url))
        .collect();
    let read = each(&files, 24, |(path, url, sha1, size)| {
        let mut unread = Vec::new();
        let mut bytes = Err(String::new());
        for size in std::iter::once(Some(*size)).chain((0..2).map(|_| real_size(url))).flatten() {
            unread.clear();
            bytes = modrinth::in_pieces(url, size, 64 << 20).and_then(|z| hollow(&mut z.into_inner(), &mut unread).map_err(|e| e.to_string()));
            if bytes.is_ok() {
                break;
            }
        }
        (path.clone(), sha1.clone(), bytes, unread)
    });
    for (path, sha1, bytes, unread) in read {
        kept.unread.extend(unread.into_iter().map(|u| format!("{path}: {u}")));
        match bytes {
            Ok(b) => put(&path, &b)?,
            Err(e) => kept.unread.push(format!("{path} ({e})")),
        }
        kept.sums.insert(path, sha1);
    }

    let inside: Vec<(String, u64)> = (0..pack.len()).filter_map(|i| pack.by_index_data(i).ok().and_then(|e| Some((e.name().ok()?.into_owned(), e.size())))).collect();
    for (name, size) in inside {
        let Some(rel) = name.strip_prefix("overrides/").or(name.strip_prefix("client-overrides/")).filter(|r| fine(r)) else { continue };
        let archive = Kind::from_dir(rel.split('/').next().unwrap_or_default()).is_some() && [".jar", ".zip", ".disabled"].iter().any(|e| rel.ends_with(e));
        let settings = rel.starts_with("config/") && [".json", ".json5", ".jsonc", ".toml", ".properties", ".yml", ".yaml", ".cfg", ".conf", ".txt"].iter().any(|e| rel.ends_with(e)) && size <= 256 << 10;
        if !(archive || settings || rel == "options.txt" || rel.starts_with("mods/")) {
            continue;
        }
        if size > WHOLE {
            kept.unread.push(format!("{rel} ({} MB)", size >> 20));
            continue;
        }
        let mut b = Vec::new();
        pack.by_name(&name).and_then(|mut f| Ok(f.read_to_end(&mut b)?)).map_err(|e| format!("{rel}: {e}"))?;
        if archive {
            use sha1::{Digest, Sha1};
            kept.sums.insert(rel.to_string(), format!("{:x}", Sha1::digest(&b)));
            let mut unread = Vec::new();
            b = hollow(&mut Cursor::new(b), &mut unread).unwrap_or_default();
            kept.unread.extend(unread.into_iter().map(|u| format!("{rel}: {u}")));
        }
        put(rel, &b)?;
    }
    Ok(kept)
}

/// The game's jar with the one file the scan reads of it: its Java and the formats of its packs, from Mojang's own.
fn game_jar(home: &Path, mc: &str) -> Result<PathBuf, String> {
    let at = home.join("games").join(format!("{mc}.jar"));
    if !at.is_file() {
        let list = crate::net::get_url("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")?;
        let one = list["versions"].as_array().into_iter().flatten().find(|v| v["id"] == mc).and_then(|v| v["url"].as_str()).ok_or("no such game")?;
        let jar = &crate::net::get_url(one)?["downloads"]["client"];
        let mut z = modrinth::in_pieces(jar["url"].as_str().unwrap_or_default(), jar["size"].as_u64().unwrap_or(0), 32 << 20)?;
        let info = super::jar::entry(&mut z, "version.json").ok_or("no version.json")?;
        crate::testkit::zip(&at, &[("version.json", &String::from_utf8_lossy(&info))]);
    }
    Ok(at)
}

/// The report of a pack's folder as `full_scan` makes it, with Modrinth's answers from the run before.
fn report(home: &Path, root: &Path, kept: &mut Kept) -> Result<Report, String> {
    let mut p: Profile = crate::share::pack::pack_game(&kept.game);
    p.jar = Some(game_jar(home, &p.mc)?);
    let mut r = scan_local(root, &p);
    for it in &mut r.items {
        let rel = it.path.strip_prefix(root).unwrap_or(&it.path).to_string_lossy().replace('\\', "/");
        it.local.sha1 = kept.sums.get(&rel).cloned().unwrap_or_default();
    }
    match &kept.online {
        Some(said) => {
            for it in &mut r.items {
                if let Some((c, p, u)) = said.get(&it.local.sha1) {
                    (it.current, it.project, it.update) = (c.clone(), p.clone(), u.clone());
                }
            }
        }
        None => {
            modrinth::lookup(&mut r.items, &p, "alpha")?;
            let lean = |r: &Option<Remote>| r.clone().map(|r| Remote { changelog: String::new(), ..r });
            kept.online = Some(r.items.iter().map(|it| (it.local.sha1.clone(), (lean(&it.current), it.project.clone(), lean(&it.update)))).collect());
            kept.loader = crate::net::loaders::loader_latest(&p.loader, &p.mc);
        }
    }
    (r.online, r.loader_latest) = (Some(String::new()), kept.loader.clone());
    relations(&mut r);
    r.configs = configs(root, &r.items);
    let missing = check(&r, &HashMap::new()).1;
    let ask: Vec<String> = missing.into_iter().filter(|id| !kept.found.contains_key(id)).collect();
    let mut found = modrinth::try_resolve(&ask)?;
    kept.found.extend(ask.into_iter().map(|id| (id.clone(), found.remove(&id))));
    let found = kept.found.iter().filter_map(|(id, f)| Some((id.clone(), f.clone()?))).collect();
    r.issues = check(&r, &found).0;
    Ok(r)
}

/// Each pack (`MODIVI_PACKS`: only these) read, or taken from the run before, and what `look` makes of it.
fn each_pack(mut look: impl FnMut(&mut Kept, Report)) {
    let home = std::env::temp_dir().join("modivi-popular");
    let only = std::env::var("MODIVI_PACKS").unwrap_or_default();
    for (slug, loader, mc) in PACKS.into_iter().filter(|(slug, ..)| only.is_empty() || only.split(',').any(|o| o == *slug)) {
        let root = home.join(format!("{slug}{mc}"));
        let saved = home.join(format!("{slug}{mc}.json"));
        let mut kept: Kept = match read_json(&saved) {
            Some(k) => k,
            None => match get(&root, slug, loader, mc) {
                Ok(k) => k,
                Err(e) => {
                    println!("{slug}: {e}");
                    continue;
                }
            },
        };
        let r = report(&home, &root, &mut kept);
        let save = |kept: &Kept| fs::write(&saved, serde_json::to_vec(kept).unwrap()).unwrap();
        save(&kept);
        look(&mut kept, r.unwrap_or_else(|e| panic!("{slug}: {e}")));
        save(&kept);
    }
}

#[test]
#[ignore]
fn popular_packs() {
    crate::i18n::set("en");
    let mut all = 0;
    each_pack(|kept, r| {
        let told: Vec<_> = r.issues.iter().filter(|i| i.level != Level::Info).collect();
        println!("\n== {}: {}, {} files, {} problems, {} notes", kept.name, r.profile.label(), r.items.len(), told.len(), r.issues.len() - told.len());
        for i in &r.issues {
            println!("{:?} | {:?} | {} | {:?}", i.level, i.cause, i.text, i.fix.as_ref().map(|f| &f.0));
        }
        all += told.len();
    });
    println!("\n{all} problems in all");
}

#[test]
#[ignore]
fn popular_updates() {
    use super::together::{Ask, Read, Why, study};
    crate::i18n::set("en");
    each_pack(|kept, mut r| {
        if kept.updates.is_none() {
            let mut items = r.items.clone();
            modrinth::lookup(&mut items, &r.profile, "release").unwrap();
            kept.updates = Some(items.into_iter().filter_map(|it| Some((it.local.sha1.clone(), Remote { changelog: String::new(), ..it.update? }))).collect());
        }
        for it in &mut r.items {
            it.update = kept.updates.as_ref().and_then(|u| u.get(&it.local.sha1)).cloned();
        }
        relations(&mut r); // a spare copy is not updated
        let ups: Vec<(PathBuf, Remote)> = r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| Some((it.path.clone(), it.update.clone()?))).collect();
        let lack: Vec<_> = ups.iter().filter(|(_, n)| !kept.news.contains_key(&n.version_id)).cloned().collect();
        let reader = r.profile.reader();
        for (id, l) in each(&lack, 24, |(_, n)| (n.version_id.clone(), modrinth::peek(n, reader).map(|x| x.0))) {
            kept.news.insert(id, l);
        }
        let of = |path: &PathBuf| ups.iter().find(|(p, _)| p == path).map(|(_, n)| &kept.news[&n.version_id]);
        let read = |list: Vec<(PathBuf, Remote)>| {
            let (mut found, mut failed) = (Vec::new(), Vec::new());
            for (p, _) in list {
                match of(&p).unwrap() {
                    Ok(l) => found.push((p, l.clone())),
                    Err(e) => failed.push((p, e.clone())),
                }
            }
            (found, failed)
        };
        let ask = Ask { asked: ups.clone(), more: Vec::new(), off: Vec::new() };
        let start = std::time::Instant::now();
        // Titles from the network once, before the clock starts.
        let (had, _) = study(&r, &ask, Read::default(), read, modrinth::lacking);
        let ms_all = start.elapsed().as_millis();
        let start = std::time::Instant::now();
        let (_, s) = study(&r, &ask, had, read, modrinth::lacking);
        let ms = start.elapsed().as_millis();
        let name = |p: &PathBuf| r.items.iter().find(|it| &it.path == p).unwrap().name();
        let free: Vec<_> = s.ups.iter().filter(|u| u.why.is_none()).collect();
        let alone = free.iter().filter(|u| u.with.is_empty()).count();
        let unread = s.ups.iter().filter(|u| u.unread.is_some()).count();
        println!("\n== {} | {} | {} mods | {} updates | {alone} alone | {} together | {} not | {} in the way | {} other reasons | {unread} unread | {ms} ms (first {ms_all})", kept.name, r.profile.label(), r.items.iter().filter(|it| it.kind == Kind::Mod).count(), ups.len(), free.len() - alone, s.ups.len() - free.len(), s.blockers.len(), s.others.len());
        for u in &s.ups {
            let with = u.with.iter().map(&name).collect::<Vec<_>>().join(", ");
            match &u.why {
                None if with.is_empty() => {}
                None => println!("  together: {} + {with}", name(&u.path)),
                Some(Why::Refuses(w)) => println!("  not: {} {} does not take {} {} (with {with})", name(&u.path), u.new.version, w.name, w.version),
                Some(Why::Refused(w)) => println!("  not: {} {} is not taken by {} {} (with {with})", name(&u.path), u.new.version, w.name, w.version),
                Some(Why::Needs(w)) => println!("  not: {} {} needs the new {} (with {with})", name(&u.path), u.new.version, w.name),
                Some(Why::Other(i)) => println!("  not: {} {}: {} | {:?}", name(&u.path), u.new.version, i.text, i.fix.as_ref().map(|f| &f.0)),
            }
            if let Some(e) = &u.unread {
                println!("  unread: {}: {e}", name(&u.path));
            }
        }
        for b in &s.blockers {
            println!("  in the way: {} {}, holds {}, needed {}, frees {}", b.who.name, b.who.version, b.holds, b.needed, b.frees.len());
        }
        // What is let in, all at once, brings no problem.
        let new: Vec<_> = free.iter().filter_map(|u| Some((u.path.clone(), of(&u.path)?.clone().ok()?))).collect();
        for i in super::checks::after_update(&r, &new) {
            println!("  {}: {:?} {}", if i.level == Level::Info { "advice" } else { "BROKEN" }, i.cause, i.text);
        }
    });
}
