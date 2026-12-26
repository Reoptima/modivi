//! What a launcher's version starts, as its own file (`versions/<id>/<id>.json`) says it: which game, which mod loader,
//! or that there surely is none. The loaders' installers name their versions plainly, but old Forge named them in its
//! own ways, and a player or another launcher can name a version anything.

use super::model::{Profile, installer_id};
use super::scan::read_json;
use serde_json::Value;
use std::path::Path;

/// The launcher's version `id` (in `root`'s "versions"): its game version and loader, by the libraries it is started
/// with, else by its name as the loaders' installers name it.
pub fn version_profile(root: &Path, id: &str) -> Profile {
    // Itself, then what it inherits from; one whose file is missing or unreadable has nothing in it.
    let mut chain: Vec<(String, Value)> = Vec::new();
    let mut next = Some(id.to_string());
    while let Some(id) = next.filter(|id| chain.len() < 8 && !chain.iter().any(|(i, _)| i == id)) {
        let j: Value = read_json(&root.join("versions").join(&id).join(format!("{id}.json"))).unwrap_or_default();
        next = j["inheritsFrom"].as_str().map(String::from);
        chain.push((id, j));
    }
    let mut p = Profile { id: id.into(), no_loader: plain(&chain), ..Default::default() };
    let named = |id: &str, j: &Value| by_libraries(j).or_else(|| by_name(id));
    // The last one is the game itself, or a version written whole: a loader with the game in one file. Its name is its
    // own then: the loader's libraries say which game it is, or the game's jar, which lies under that name too.
    let (last, j) = chain.last().expect("the version itself");
    p.mc = last.clone();
    if let Some(found) = named(last, j) {
        let at = j["jar"].as_str().unwrap_or(last);
        let jar = root.join("versions").join(at).join(format!("{at}.jar"));
        // Forge for the games before 1.7 says it only in its name: "1.6.4-Forge9.11.1.1345".
        let forge = || last.to_lowercase().split_once("-forge").filter(|_| found.loader == "forge").map(|(mc, _)| mc.to_string());
        if let Some(mc) = found.mc.or_else(forge).or_else(|| game_of(&jar)) {
            p.jar = (mc != at && jar.is_file()).then_some(jar);
            p.mc = mc;
        }
    }
    if let Some(found) = chain.iter().find_map(|(id, j)| named(id, j)) {
        p.loader = found.loader.into();
        p.loader_ver = found.ver.strip_suffix(&format!("-{}", p.mc)).unwrap_or(&found.ver).into();
        let own = &chain[0].1;
        let under = || own["inheritsFrom"] == installer_id(&p.loader, &p.loader_ver, &p.mc).as_str();
        p.loader_here = matches!(found.loader, "fabric" | "quilt") && (by_libraries(own).is_some() || under());
    }
    p
}

/// A loader as a version names it, and the game it is for, where that is said.
struct Named {
    loader: &'static str,
    ver: String,
    mc: Option<String>,
}

/// The loader by the version's name: "neoforge-21.1.200", "1.20.1-forge-47.3.0", and Fabric's and Quilt's, which have the
/// game after theirs: "fabric-loader-0.16.5-1.21.1".
fn by_name(id: &str) -> Option<Named> {
    let low = id.to_lowercase();
    let known = [("fabric-loader-", "fabric"), ("quilt-loader-", "quilt"), ("neoforge-", "neoforge")];
    let (loader, ver) = known.iter().find_map(|(pre, l)| Some((*l, low.strip_prefix(pre)?))).or_else(|| Some(("forge", low.split_once("-forge-")?.1)))?;
    // "0.16.5-1.21.1", "0.20.0-beta.9-1.21.1": a part of the loader's version may start with a letter, the game's does not.
    let after = |v: &str| v.match_indices('-').map(|(k, _)| v[k + 1..].to_string()).find(|g| g.starts_with(|c: char| c.is_ascii_digit()));
    let mc = matches!(loader, "fabric" | "quilt").then(|| after(ver)).flatten();
    Some(Named { loader, ver: ver.into(), mc })
}

/// The loader by the libraries. Quilt has Fabric's too, and NeoForge some of Forge's, so they are looked for first.
fn by_libraries(j: &Value) -> Option<Named> {
    // A library's version, without what may follow it: "1.21.1-52.0.40:universal", "1.0@jar".
    let lib = |name: &str| libraries(j).find_map(|l| l.strip_prefix(name)?.strip_prefix(':')?.split([':', '@']).next()).map(String::from);
    let args = arguments(j);
    let arg = |name: &str| args.windows(2).find(|w| w[0] == name).map(|w| w[1].to_string());
    for (loader, name) in [("quilt", "org.quiltmc:quilt-loader"), ("fabric", "net.fabricmc:fabric-loader")] {
        if let Some(ver) = lib(name) {
            // The names of the game's code, made for each version of it; the games since 26.1 need none.
            let mc = ["net.fabricmc:intermediary", "net.legacyfabric:intermediary", "org.quiltmc:hashed"].iter().find_map(|l| lib(l));
            return Some(Named { loader, ver, mc });
        }
    }
    // NeoForge's own version is only in the arguments: the library, its loader of mods, is numbered apart. The one for
    // 1.20.1 calls itself Forge there and in its name ("1.20.1-forge-47.1.106", and Forge had the same numbers): only its
    // libraries tell. Forge's own versions have `net.minecraftforge:fmlloader` there.
    if lib("net.neoforged.fancymodloader:loader").is_some() {
        let ver = arg("--fml.neoForgeVersion").or_else(|| arg("--fml.forgeVersion")).unwrap_or_default();
        return Some(Named { loader: "neoforge", ver, mc: arg("--fml.mcVersion") });
    }
    // "1.7.10-10.13.4.1614-1.7.10": the game, Forge's own version, and its branch, if any. From 1.17 to 1.20 only its
    // loader of mods is there, numbered the same.
    if let Some(v) = lib("net.minecraftforge:forge").or_else(|| lib("net.minecraftforge:fmlloader")) {
        let mut parts = v.split('-').map(String::from);
        let mc = parts.next();
        return Some(Named { loader: "forge", ver: parts.next().unwrap_or_default(), mc });
    }
    lib("net.minecraftforge:minecraftforge").map(|ver| Named { loader: "forge", ver, mc: None }) // before 1.7: "9.11.1.1345"
}

/// The game in its own jar: since 1.14 it says its version there.
fn game_of(jar: &Path) -> Option<String> {
    let j = crate::game::jar::json(&crate::game::jar::entry(&mut crate::game::jar::open_jar(jar)?, "version.json")?)?;
    j["id"].as_str().map(String::from)
}

/// Surely without a mod loader: a version of Mojang's own, as Mojang writes it, with nothing over it but OptiFine. A
/// loader not known here (LiteLoader, Rift) is not taken for none: the class it starts, or its libraries, are its own.
fn plain(chain: &[(String, Value)]) -> bool {
    let Some(((_, game), over)) = chain.split_last() else { return false };
    let own = |j: &Value| by_libraries(j).is_none() && starts_the_game(j);
    game["downloads"]["client"].is_object()
        && own(game)
        && over.iter().all(|(_, j)| own(j) && libraries(j).all(|l| l.starts_with("optifine:") || l.starts_with("net.minecraft:")))
}

/// Does it start the game itself, not a loader before it? Mojang's old versions go through its own `launchwrapper`,
/// where loaders (and OptiFine) put a class of theirs by `--tweakClass`.
pub fn starts_the_game(j: &Value) -> bool {
    let known = |class: &str| ["net.minecraft.", "com.mojang.", "optifine."].iter().any(|p| class.starts_with(p));
    j["mainClass"].as_str().is_none_or(known) && arguments(j).windows(2).all(|w| w[0] != "--tweakClass" || known(w[1]))
}

/// The names of a version's libraries: "net.fabricmc:fabric-loader:0.16.5".
fn libraries(j: &Value) -> impl Iterator<Item = &str> {
    j["libraries"].as_array().into_iter().flatten().filter_map(|l| l["name"].as_str())
}

/// The arguments the game is started with: a list now, one line before 1.13.
fn arguments(j: &Value) -> Vec<&str> {
    let line = j["minecraftArguments"].as_str().unwrap_or_default().split_whitespace();
    line.chain(j["arguments"]["game"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{MOJANG, temp, version};

    /// (game, loader, its version, whether there is surely none) of version `id`.
    fn told(root: &Path, id: &str) -> (String, String, String, bool) {
        let p = version_profile(root, id);
        assert_eq!(p.id, id);
        (p.mc.clone(), p.loader.clone(), p.loader_ver.clone(), p.plain())
    }

    fn is(mc: &str, loader: &str, ver: &str, plain: bool) -> (String, String, String, bool) {
        (mc.into(), loader.into(), ver.into(), plain)
    }

    /// A version's file with these libraries over the game `mc` ("": written whole), as an installer leaves it.
    fn over(mc: &str, class: &str, libraries: &[&str], args: &[&str]) -> String {
        let libraries: Vec<Value> = libraries.iter().map(|l| serde_json::json!({ "name": l })).collect();
        let mut j = serde_json::json!({ "mainClass": class, "libraries": libraries, "arguments": { "game": args } });
        if !mc.is_empty() {
            j["inheritsFrom"] = mc.into();
        }
        j.to_string()
    }

    const LAUNCH: &str = "net.minecraft.launchwrapper.Launch";
    const KNOT: &str = "net.fabricmc.loader.impl.launch.knot.KnotClient";

    /// Fabric's and Quilt's versions say their game in the name: known before the file is there.
    #[test]
    fn a_version_not_there_yet() {
        let root = crate::testkit::temp("version-to-come");
        for (id, mc, loader, ver) in [
            ("fabric-loader-0.20.1-26.3", "26.3", "fabric", "0.20.1"),
            ("quilt-loader-0.20.0-beta.9-1.21.1", "1.21.1", "quilt", "0.20.0-beta.9"),
            ("fabric-loader-0.20.1-26.4-snapshot-8", "26.4-snapshot-8", "fabric", "0.20.1"),
            ("26.3", "26.3", "", ""),
        ] {
            let p = version_profile(&root, id);
            assert_eq!((p.mc.as_str(), p.loader.as_str(), p.loader_ver.as_str()), (mc, loader, ver), "{id}");
        }
    }

    /// The loaders under the names their installers give: old Forge in all its ways, and the ones known by name when
    /// nothing is in their files. Names, libraries and arguments are those of the installers' own files.
    #[test]
    fn loaders_as_their_installers_leave_them() {
        let root = temp("version-installers");
        for mc in ["1.7.10", "1.8.9", "1.12.2", "1.16.5", "1.20.1", "1.21.1", "26.3"] {
            version(&root, mc, MOJANG);
        }
        let fml = "net.minecraftforge.fml.common.launcher.FMLTweaker";
        let old = |id: &str, mc: &str, lib: &str| {
            let j = serde_json::json!({ "inheritsFrom": mc, "jar": mc, "mainClass": LAUNCH, "minecraftArguments": format!("--username ${{auth_player_name}} --tweakClass {fml}"), "libraries": [{ "name": lib }, { "name": "net.minecraft:launchwrapper:1.12" }] });
            version(&root, id, &j.to_string());
        };
        old("1.7.10-Forge10.13.4.1614-1.7.10", "1.7.10", "net.minecraftforge:forge:1.7.10-10.13.4.1614-1.7.10");
        old("1.8.9-forge1.8.9-11.15.1.2318-1.8.9", "1.8.9", "net.minecraftforge:forge:1.8.9-11.15.1.2318-1.8.9");
        old("1.12.2-forge1.12.2-14.23.5.2847", "1.12.2", "net.minecraftforge:forge:1.12.2-14.23.5.2847");
        old("1.12.2-forge-14.23.5.2859", "1.12.2", "net.minecraftforge:forge:1.12.2-14.23.5.2859");
        assert_eq!(told(&root, "1.7.10-Forge10.13.4.1614-1.7.10"), is("1.7.10", "forge", "10.13.4.1614", false));
        assert_eq!(told(&root, "1.8.9-forge1.8.9-11.15.1.2318-1.8.9"), is("1.8.9", "forge", "11.15.1.2318", false));
        assert_eq!(told(&root, "1.12.2-forge1.12.2-14.23.5.2847"), is("1.12.2", "forge", "14.23.5.2847", false));
        assert_eq!(told(&root, "1.12.2-forge-14.23.5.2859"), is("1.12.2", "forge", "14.23.5.2859", false));
        // Forge for 1.6.4 and older: the game in the same file, and only in the name which game it is.
        let whole = serde_json::json!({ "mainClass": LAUNCH, "minecraftArguments": "--tweakClass cpw.mods.fml.common.launcher.FMLTweaker", "libraries": [{ "name": "net.minecraftforge:minecraftforge:9.11.1.1345" }] });
        version(&root, "1.6.4-Forge9.11.1.1345", &whole.to_string());
        assert_eq!(told(&root, "1.6.4-Forge9.11.1.1345"), is("1.6.4", "forge", "9.11.1.1345", false));
        // The newer ones, whose names say it as well: with their libraries, and with nothing in their files.
        let boot = "cpw.mods.bootstraplauncher.BootstrapLauncher";
        let forge = over("1.20.1", boot, &["net.minecraftforge:fmlloader:1.20.1-47.3.0"], &["--fml.forgeVersion", "47.3.0", "--fml.mcVersion", "1.20.1"]);
        let last = over("1.21.1", "net.minecraftforge.bootstrap.ForgeBootstrap", &["net.minecraftforge:forge:1.21.1-52.0.40:universal", "net.minecraftforge:forge:1.21.1-52.0.40:client"], &[]);
        let neo = over("1.21.1", boot, &["net.neoforged.fancymodloader:loader:4.0.42", "net.minecraftforge:srgutils:0.4.15"], &["--fml.neoForgeVersion", "21.1.200", "--fml.mcVersion", "1.21.1"]);
        let neo_first = over("1.20.1", boot, &["net.neoforged.fancymodloader:loader:47.1.106"], &["--fml.forgeVersion", "47.1.106", "--fml.mcVersion", "1.20.1"]);
        let fabric = over("1.21.1", KNOT, &["net.fabricmc:intermediary:1.21.1", "net.fabricmc:fabric-loader:0.16.5"], &[]);
        let quilt = over("1.21.1", "org.quiltmc.loader.impl.launch.knot.KnotClient", &["org.quiltmc:hashed:1.21.1", "net.fabricmc:intermediary:1.21.1", "org.quiltmc:quilt-loader:0.26.0"], &[]);
        for (id, json, mc, loader, ver) in [
            ("1.20.1-forge-47.3.0", &forge, "1.20.1", "forge", "47.3.0"),
            ("1.21.1-forge-52.0.40", &last, "1.21.1", "forge", "52.0.40"),
            ("neoforge-21.1.200", &neo, "1.21.1", "neoforge", "21.1.200"),
            ("fabric-loader-0.16.5-1.21.1", &fabric, "1.21.1", "fabric", "0.16.5"),
            ("quilt-loader-0.26.0-1.21.1", &quilt, "1.21.1", "quilt", "0.26.0"),
        ] {
            for json in [json.clone(), format!(r#"{{"inheritsFrom":"{mc}"}}"#)] {
                version(&root, id, &json);
                assert_eq!(told(&root, id), is(mc, loader, ver, false), "{json}");
            }
        }
        // The first NeoForge and the Forge it came from have the same name: the libraries tell, and with none it is Forge.
        let forge = over("1.20.1", boot, &["net.minecraftforge:fmlloader:1.20.1-47.1.106"], &["--fml.forgeVersion", "47.1.106", "--fml.mcVersion", "1.20.1"]);
        for (json, loader) in [(neo_first, "neoforge"), (forge, "forge"), (r#"{"inheritsFrom":"1.20.1"}"#.into(), "forge")] {
            version(&root, "1.20.1-forge-47.1.106", &json);
            assert_eq!(told(&root, "1.20.1-forge-47.1.106"), is("1.20.1", loader, "47.1.106", false), "{json}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Versions named by the player or by another launcher: a loader's file under another name, one that inherits from a
    /// loader's version, and ones written whole, with the game in them.
    #[test]
    fn loaders_under_any_name() {
        let root = temp("version-names");
        version(&root, "1.21.1", MOJANG);
        let libraries = ["net.fabricmc:intermediary:1.21.1", "net.fabricmc:fabric-loader:0.16.5"];
        version(&root, "Fabric 1.21.1", &over("1.21.1", KNOT, &libraries, &[]));
        version(&root, "With friends", &over("Fabric 1.21.1", KNOT, &[], &[]));
        for id in ["Fabric 1.21.1", "With friends"] {
            assert_eq!(told(&root, id), is("1.21.1", "fabric", "0.16.5", false), "{id}");
        }
        // A new loader can go into the file the old one is in, or be put under it as the installer does; not where it is
        // in another file made by hand.
        version(&root, "fabric-loader-0.16.5-1.21.1", &over("1.21.1", KNOT, &libraries, &[]));
        version(&root, "My arguments", &over("fabric-loader-0.16.5-1.21.1", KNOT, &[], &[]));
        for (id, here) in [("Fabric 1.21.1", true), ("My arguments", true), ("fabric-loader-0.16.5-1.21.1", true), ("With friends", false), ("1.21.1", false)] {
            assert_eq!(version_profile(&root, id).loader_here, here, "{id}");
        }
        // Written whole, with Mojang's own part: the jar lies under the version's own name.
        let mut whole: Value = serde_json::from_str(MOJANG).unwrap();
        (whole["mainClass"], whole["libraries"]) = (KNOT.into(), serde_json::json!(libraries.map(|l| serde_json::json!({ "name": l }))));
        version(&root, "Whole", &whole.to_string());
        assert_eq!(told(&root, "Whole"), is("1.21.1", "fabric", "0.16.5", false));
        assert_eq!(version_profile(&root, "Whole").jar, None, "no jar of its own yet");
        let jar = root.join("versions/Whole/Whole.jar");
        crate::testkit::zip(&jar, &[("version.json", r#"{"id":"26.3"}"#)]);
        assert_eq!(version_profile(&root, "Whole").jar, Some(jar.clone()));
        let forge = over("", "cpw.mods.modlauncher.Launcher", &["net.minecraftforge:forge:1.16.5-36.2.39", "optifine:OptiFine:1.16.5_HD_U_G8"], &["--fml.forgeVersion", "36.2.39"]);
        version(&root, "ForgeOptiFine 1.16.5", &forge);
        assert_eq!(told(&root, "ForgeOptiFine 1.16.5"), is("1.16.5", "forge", "36.2.39", false));
        // Fabric for the games since 26.1 does not name the game in its libraries: its jar does.
        whole["libraries"] = serde_json::json!([{ "name": "net.fabricmc:fabric-loader:0.20.1" }]);
        version(&root, "Whole", &whole.to_string());
        assert_eq!(told(&root, "Whole"), is("26.3", "fabric", "0.20.1", false));
        assert_eq!(version_profile(&root, "Whole").game_jar(&root), jar);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Only a version of Mojang's own is known to have no loader, and one with nothing but OptiFine over it.
    #[test]
    fn no_loader_is_known_and_not_guessed() {
        let root = temp("version-plain");
        version(&root, "26.3", MOJANG);
        // The games up to 1.5 start through Mojang's own launchwrapper.
        version(&root, "1.5.2", r#"{"mainClass":"net.minecraft.launchwrapper.Launch","minecraftArguments":"${auth_player_name} ${auth_session}","downloads":{"client":{}}}"#);
        version(&root, "a1.0.4", r#"{"mainClass":"net.minecraft.launchwrapper.Launch","minecraftArguments":"--tweakClass net.minecraft.launchwrapper.AlphaVanillaTweaker","downloads":{"client":{}}}"#);
        version(&root, "rd-132211", r#"{"mainClass":"com.mojang.rubydung.RubyDung","downloads":{"client":{}}}"#);
        for id in ["26.3", "1.5.2", "a1.0.4", "rd-132211"] {
            assert_eq!(told(&root, id), is(id, "", "", true));
        }
        let optifine = over("26.3", LAUNCH, &["optifine:OptiFine:26.3_HD_U_J9", "optifine:launchwrapper-of:2.3"], &["--tweakClass", "optifine.OptiFineTweaker"]);
        version(&root, "26.3-OptiFine_HD_U_J9", &optifine);
        assert_eq!(told(&root, "26.3-OptiFine_HD_U_J9"), is("26.3", "", "", true));
        // Loaders Modivi does not know, over the game or written whole with it; files that say nothing; no file at all.
        let lite = ["com.mumfrey:liteloader:1.12.2-SNAPSHOT", "net.minecraft:launchwrapper:1.12"];
        let mut whole: Value = serde_json::from_str(MOJANG).unwrap();
        whole["mainClass"] = LAUNCH.into();
        whole["minecraftArguments"] = "--tweakClass com.mumfrey.liteloader.launch.LiteLoaderTweaker".into();
        for (id, json) in [
            ("1.12.2-LiteLoader1.12.2", over("26.3", LAUNCH, &lite, &["--tweakClass", "com.mumfrey.liteloader.launch.LiteLoaderTweaker"])),
            ("1.13-rift-1.0.4", over("26.3", LAUNCH, &["org.dimdev:rift:1.0.4"], &["--tweakClass", "org.dimdev.riftloader.launch.RiftLoaderClientTweaker"])),
            ("library", over("26.3", "net.minecraft.client.main.Main", &["org.example:loader:1"], &[])),
            ("class", over("26.3", "org.example.Main", &[], &[])),
            ("whole", whole.to_string()),
            ("nothing", "{}".into()),
            ("broken", "{".into()),
            ("gone", over("1.21.1", "net.minecraft.client.main.Main", &[], &[])),
            ("itself", over("itself", "net.minecraft.client.main.Main", &[], &[])),
        ] {
            version(&root, id, &json);
            let p = version_profile(&root, id);
            assert!(p.loader.is_empty() && !p.plain(), "{id}: {p:?}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
