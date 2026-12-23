//! The mod loaders' own servers: their newest versions, their sites, the game's versions as Fabric lists them, and
//! Fabric API from Fabric's server while Modrinth does not answer.

use super::{enc, fetch_bytes, get_url, s};
use super::modrinth::{FABRIC_API, get};
use crate::game::model::{Profile, Remote, installer_id};
use serde_json::Value;

/// Fabric API on Fabric's own server. The one other place files come from, only while Modrinth does not
/// answer, and checked against the SHA-1 kept next to it (`fabric_api_maven`).
pub(crate) const FABRIC_API_MAVEN: &str = "https://maven.fabricmc.net/net/fabricmc/fabric-api/fabric-api/";

/// The game's versions as Fabric lists them (the same names as the game's own list), newest first.
pub(crate) const FABRIC_GAMES: &str = "https://meta.fabricmc.net/v2/versions/game";

const FABRIC: &str = "https://meta.fabricmc.net/v2/versions/loader";
const QUILT: &str = "https://meta.quiltmc.org/v3/versions/loader";
const NEOFORGE: &str = "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml";
const FORGE: &str = "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

/// Where a loader that Modivi can put in itself describes its versions. The Fabric and Quilt installers only
/// write a version file; those of NeoForge and Forge rebuild the game, so they are left to the player.
pub(crate) fn meta(loader: &str) -> Option<&'static str> {
    match loader {
        "fabric" => Some(FABRIC),
        "quilt" => Some(QUILT),
        _ => None,
    }
}

/// Can Modivi put a new version of this game's loader in itself (else it shows the loader's site). Never in another
/// launcher's game: that launcher does it. In a version made by hand, only where the loader is in its own file.
pub fn installs(p: &Profile) -> bool {
    p.official() && meta(&p.loader).is_some() && (!made_by_hand(p) || renews(p))
}

/// Does a new loader go into the version's own file: one made by hand that has the old one there. Else it comes as a
/// version of its own.
pub fn renews(p: &Profile) -> bool {
    made_by_hand(p) && p.loader_here
}

/// Can Modivi move this game to another game version: with the loader's usual version for it. Not one made by hand:
/// what was added to it was for the old game, and would be gone.
pub fn moves(p: &Profile) -> bool {
    installs(p) && !made_by_hand(p)
}

/// A version of the game with Fabric or Quilt under a name that is not its installer's ("With friends"). It may start
/// the game with arguments and libraries of its own, which the loader's usual version does not have.
pub fn made_by_hand(p: &Profile) -> bool {
    p.official() && meta(&p.loader).is_some() && p.id != installer_id(&p.loader, &p.loader_ver, &p.mc)
}

/// A failed request must not look like a successful check that found no installer.
pub fn installer_version(loader: &str, mc: &str) -> Result<Option<String>, String> {
    let Some(base) = meta(loader) else { return Ok(None) };
    let list = get_url(&format!("{base}/{}", enc(mc)))?;
    let rows = list.as_array().ok_or_else(|| t!("net-failed"))?;
    Ok(if loader == "fabric" {
        rows.iter().find(|x| x["loader"]["stable"] == true).and_then(|x| x["loader"]["version"].as_str()).map(String::from)
    } else {
        stable_newest(rows.iter().filter_map(|x| x["loader"]["version"].as_str()))
    })
}

/// The newest stable version of mod loader `loader` for game version `mc`.
pub fn loader_latest(loader: &str, mc: &str) -> Option<String> {
    match loader {
        "fabric" | "quilt" => installer_version(loader, mc).ok().flatten(),
        "neoforge" => {
            let (xml, prefix) = (fetch_bytes(NEOFORGE, 1 << 20).ok()?, neoforge_prefix(mc)?);
            let xml = String::from_utf8_lossy(&xml);
            stable_newest(xml.split("<version>").skip(1).filter_map(|v| v.split('<').next()).filter(|v| v.starts_with(&prefix)))
        }
        "forge" => {
            let j = get_url(FORGE).ok()?;
            let promos = &j["promos"];
            promos[format!("{mc}-recommended")].as_str().or(promos[format!("{mc}-latest")].as_str()).map(String::from)
        }
        _ => None,
    }
}

/// Whether `loader` is out for game version `mc`, in a test version too for NeoForge and Forge: they stay in those for
/// weeks, and mods come out for them all the same. A loader Modivi does not know is not asked about.
pub fn loader_out(loader: &str, mc: &str) -> Result<bool, String> {
    Ok(match loader {
        "neoforge" => {
            let xml = fetch_bytes(NEOFORGE, 1 << 20)?;
            neoforge_prefix(mc).is_some_and(|prefix| String::from_utf8_lossy(&xml).contains(&format!("<version>{prefix}")))
        }
        "forge" => get_url(FORGE)?["promos"][format!("{mc}-latest")].is_string(),
        "fabric" | "quilt" => installer_version(loader, mc)?.is_some(),
        _ => true,
    })
}

/// The newest of these versions that is not a test one ("0.30.0-beta.1", "21.1.0-beta").
fn stable_newest<'a>(versions: impl Iterator<Item = &'a str>) -> Option<String> {
    versions.filter(|v| !v.contains('-')).max_by(|a, b| crate::game::version::cmp_ver(a, b)).map(String::from)
}

/// NeoForge numbers its versions after the game's: 1.21.1 has 21.1.x, 1.21 has 21.0.x, 26.3 has 26.3.0.x.
fn neoforge_prefix(mc: &str) -> Option<String> {
    let (rest, len) = mc.strip_prefix("1.").map_or((mc, 3), |r| (r, 2));
    let mut parts: Vec<&str> = rest.split('.').collect();
    if parts.len() > len || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit())) {
        return None;
    }
    parts.resize(len, "0");
    Some(format!("{}.", parts.join(".")))
}

/// Where Fabric and Quilt keep their installers for the official launcher.
pub const INSTALLER_SITES: [&str; 2] = ["https://fabricmc.net/use/installer/", "https://quiltmc.org/en/install/client/"];

/// The site where a loader Modivi does not put in itself is downloaded (its installer is run by hand).
pub fn loader_site(loader: &str, mc: &str) -> Option<String> {
    match loader {
        "fabric" => Some(INSTALLER_SITES[0].into()),
        "quilt" => Some(INSTALLER_SITES[1].into()),
        "neoforge" => Some("https://neoforged.net/".into()),
        "forge" if !mc.is_empty() && mc.bytes().all(|c| c.is_ascii_digit() || c == b'.') => Some(format!("https://files.minecraftforge.net/net/minecraftforge/forge/index_{mc}.html")),
        "forge" => Some("https://files.minecraftforge.net/".into()),
        _ => None,
    }
}

/// The newest Fabric API for game version `mc` on Fabric's own server, with the SHA-1 kept next to it there.
/// Its versions end in the game's ("0.166.2+26.4"): only an exact match counts.
pub(crate) fn fabric_api_maven(mc: &str) -> Option<Remote> {
    let xml = fetch_bytes(&format!("{FABRIC_API_MAVEN}maven-metadata.xml"), 1 << 20).ok()?;
    let xml = String::from_utf8_lossy(&xml);
    let tail = format!("+{mc}");
    let plain = |v: &str| v.bytes().all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b));
    let api = |v: &str| v.split('+').next().unwrap_or_default().to_string();
    let v = xml
        .split("<version>")
        .skip(1)
        .filter_map(|v| v.split('<').next())
        .filter(|v| v.ends_with(&tail) && plain(v))
        .max_by(|a, b| crate::game::version::cmp_ver(&api(a), &api(b)))?;
    let (file, url) = (format!("fabric-api-{v}.jar"), format!("{FABRIC_API_MAVEN}{v}/fabric-api-{v}.jar"));
    let sum = fetch_bytes(&format!("{url}.sha1"), 256).ok()?;
    let sha1 = String::from_utf8_lossy(&sum).split_whitespace().next()?.to_ascii_lowercase();
    (sha1.len() == 40 && sha1.bytes().all(|b| b.is_ascii_hexdigit())).then(|| Remote {
        project: FABRIC_API.into(),
        version: v.into(),
        channel: "release".into(),
        url,
        file,
        sha1,
        ..Default::default()
    })
}

/// Game versions newer than `mc`, newest first: (version, is a full release). From Fabric's copy of the game's
/// list; its list starts at 1.14, so an older game, or no answer from Fabric, takes Modrinth's.
pub fn game_versions(mc: &str) -> Result<Vec<(String, bool)>, String> {
    let tags = |all: Value, release: fn(&Value) -> bool| -> Vec<(String, bool)> { all.as_array().into_iter().flatten().map(|v| (s(&v["version"]), release(v))).collect() };
    let list = match get_url(FABRIC_GAMES).map(|all| tags(all, |v| v["stable"] == true)) {
        Ok(list) if list.iter().any(|(v, _)| v == mc) => list,
        fabric => get("/tag/game_version").map(|all| tags(all, |v| v["version_type"] == "release")).or(fabric)?,
    };
    let newer = list.iter().position(|(v, _)| v == mc).unwrap_or(list.len().min(20));
    Ok(list[..newer].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::download;
    use std::fs;

    /// Fabric API from Fabric's own server: the newest one for the game, with a SHA-1, from that server only.
    #[test]
    #[ignore]
    fn fabric_api_from_fabric() {
        let r = fabric_api_maven("1.21.1").expect("Fabric API for 1.21.1");
        assert!(r.version.ends_with("+1.21.1") && r.file == format!("fabric-api-{}.jar", r.version), "{r:?}");
        assert!(r.url.starts_with(FABRIC_API_MAVEN) && r.sha1.len() == 40, "{r:?}");
        assert!(fabric_api_maven("0.0.1").is_none());
        let dir = crate::testkit::temp("net-fabric-api");
        let tmp = download(&r, &dir, &(), "").expect("downloaded and checked");
        assert!(fs::metadata(&tmp).unwrap().len() > 100_000);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Newer game versions come from Fabric's list; a game older than that list, from Modrinth's.
    #[test]
    #[ignore]
    fn newer_games() {
        let newer = game_versions("1.21.1").unwrap();
        assert!(newer.iter().any(|(v, release)| v == "1.21.4" && *release) && !newer.iter().any(|(v, _)| v == "1.21.1"), "{newer:?}");
        assert!(newer.iter().any(|(_, release)| !release), "snapshots are marked");
        let old = game_versions("1.12.2").unwrap();
        assert!(old.iter().any(|(v, _)| v == "1.16.5"), "{old:?}");
    }

    /// NeoForge's versions follow the game's; test versions of loaders are not offered.
    #[test]
    fn loader_versions() {
        assert_eq!(neoforge_prefix("1.21.1").as_deref(), Some("21.1."));
        assert_eq!(neoforge_prefix("1.21").as_deref(), Some("21.0."));
        assert_eq!(neoforge_prefix("26.3").as_deref(), Some("26.3.0."));
        assert_eq!(neoforge_prefix("26.1.2").as_deref(), Some("26.1.2."));
        assert_eq!(neoforge_prefix("26.1-snapshot-1"), None);
        assert_eq!(stable_newest(["0.20.0-beta.9", "0.29.2", "0.30.0-beta.1", "0.9.1"].into_iter()).as_deref(), Some("0.29.2"));
        let game = |loader: &str, launcher: &str| Profile { id: installer_id(loader, "1.0", "26.3"), mc: "26.3".into(), loader: loader.into(), loader_ver: "1.0".into(), launcher: launcher.into(), ..Default::default() };
        assert!(installs(&game("quilt", "")) && !installs(&game("neoforge", "")));
        assert!(!installs(&game("fabric", crate::launcher::others::PRISM)), "Prism puts in its loaders itself");
        let own = |loader: &str, launcher: &str| Profile { id: "With friends".into(), ..game(loader, launcher) };
        assert!(made_by_hand(&own("fabric", "")) && !installs(&own("fabric", "")) && !made_by_hand(&game("quilt", "")));
        let here = |loader: &str, launcher: &str| Profile { loader_here: true, ..own(loader, launcher) };
        assert!(installs(&here("fabric", "")) && !installs(&here("fabric", crate::launcher::others::PRISM)), "in its own file");
        assert!(moves(&game("fabric", "")) && !moves(&here("fabric", "")), "what was added was for the old game");
        assert!(renews(&here("quilt", "")) && !renews(&own("quilt", "")) && !renews(&Profile { loader_here: true, ..game("quilt", "") }));
        assert!(!made_by_hand(&own("neoforge", "")) && !made_by_hand(&own("fabric", crate::launcher::others::PRISM)));
        assert!(loader_site("fabric", "26.3").is_some_and(|s| s == INSTALLER_SITES[0]) && loader_site("quilt", "26.3").is_some_and(|s| s == INSTALLER_SITES[1]));
        assert_eq!(loader_site("forge", "1.20.1").as_deref(), Some("https://files.minecraftforge.net/net/minecraftforge/forge/index_1.20.1.html"));
        assert_eq!(loader_site("forge", "1.20.1/../x").as_deref(), Some("https://files.minecraftforge.net/"));
    }

    #[test]
    #[ignore]
    fn newer_game_versions() {
        let v = game_versions("26.2").unwrap();
        assert!(v.iter().any(|(v, release)| v == "26.3" && *release), "{v:?}");
    }
}
