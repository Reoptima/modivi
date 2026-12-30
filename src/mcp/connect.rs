//! Connects an AI app to this Modivi: the app is shown an extension that says how to start `modivi --mcp`, and the player
//! agrees to it there. Modivi writes the extension into its own folder and never touches the app's settings. All it
//! holds is this program's path, so once Modivi has moved, the player connects it anew.
//!
//! Checked on 2026-12-29 with Claude 20.3155 and the engine of ChatGPT 26.1218 (`codex app-server`).

use crate::game::prefs;
use crate::net;
use serde_json::{Value, json};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
pub enum App {
    Claude,
    ChatGpt, // Codex is a part of it
}

const NAME: &str = "Modivi";
const MAKER: &str = "Reoptima"; // as on GitHub

/// Has the app show the extension. False: the app is not on this computer. May take a moment: not for the window's thread.
pub fn connect(app: App, root: &Path, exe: &Path) -> std::io::Result<bool> {
    let dir = prefs::home(root).join("connect");
    Ok(match app {
        App::Claude => crate::os::apps::claude(&for_claude(&dir, exe)?),
        App::ChatGpt => crate::os::apps::link(&for_chatgpt(&dir, exe)?),
    })
}

/// For any other app: the block that most of them take in their settings.
pub fn settings(exe: &Path) -> String {
    format!("{:#}", servers(exe))
}

fn servers(exe: &Path) -> Value {
    json!({"mcpServers": {"modivi": start(exe)}})
}

fn start(exe: &Path) -> Value {
    json!({"command": exe.to_string_lossy(), "args": ["--mcp"]})
}

/// A desktop extension of Claude's: <https://github.com/modelcontextprotocol/mcpb/blob/main/MANIFEST.md>.
fn for_claude(dir: &Path, exe: &Path) -> std::io::Result<PathBuf> {
    let manifest = json!({
        "manifest_version": "0.3",
        "name": "modivi",
        "display_name": NAME,
        "version": env!("CARGO_PKG_VERSION"),
        "description": t!("mcp-page"),
        "author": {"name": MAKER},
        "homepage": env!("CARGO_PKG_REPOSITORY"),
        "icon": "icon.png",
        // `entry_point` has to be there; for a program of its own, Claude goes by the command alone.
        "server": {"type": "binary", "entry_point": "modivi", "mcp_config": start(exe)},
    });
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in [("manifest.json", manifest.to_string().into_bytes()), ("icon.png", icon())] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())?;
        zip.write_all(&bytes)?;
    }
    put(dir, "modivi.mcpb", &zip.finish()?.into_inner())
}

/// A plugin in a list of its own, and the link that shows it: <https://developers.openai.com/plugins/build/plugins>. The
/// folders' names are part of the form. Of the two forms a plugin has, the newer one (`plugin.json` and `mcp.json` at its
/// top) takes no program by its full path: such a plugin goes in, but without Modivi.
fn for_chatgpt(dir: &Path, exe: &Path) -> std::io::Result<String> {
    let list = json!({
        "name": "modivi",
        "interface": {"displayName": NAME},
        "plugins": [{
            "name": "modivi",
            "source": {"source": "local", "path": "./plugins/modivi"},
            "policy": {"installation": "AVAILABLE", "authentication": "ON_INSTALL"},
            "category": "Productivity",
        }],
    });
    let plugin = json!({
        "name": "modivi",
        "version": env!("CARGO_PKG_VERSION"),
        "description": t!("mcp-page"),
        "mcpServers": "./.mcp.json",
        "interface": {
            "displayName": NAME,
            "shortDescription": t!("mcp-page-short"),
            "longDescription": t!("mcp-page"),
            "developerName": MAKER,
            "category": "Productivity",
            "websiteURL": env!("CARGO_PKG_REPOSITORY"),
            "logo": "./assets/icon.png",
            "composerIcon": "./assets/icon.png",
        },
    });
    put(dir, "plugins/modivi/.codex-plugin/plugin.json", plugin.to_string().as_bytes())?;
    put(dir, "plugins/modivi/.mcp.json", servers(exe).to_string().as_bytes())?;
    put(dir, "plugins/modivi/assets/icon.png", &icon())?;
    let list = put(dir, ".agents/plugins/marketplace.json", list.to_string().as_bytes())?;
    Ok(format!("codex://plugins/modivi?marketplacePath={}", net::enc(&list.to_string_lossy())))
}

fn put(dir: &Path, name: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let path: PathBuf = dir.join(name).components().collect(); // one kind of slash
    std::fs::create_dir_all(path.parent().unwrap_or(dir))?;
    prefs::write_whole(&path, bytes)?;
    Ok(path)
}

fn icon() -> Vec<u8> {
    const SIZE: u32 = 256;
    let mut png = Cursor::new(Vec::new());
    let _ = image::write_buffer_with_format(&mut png, &crate::ui::app_icon::rgba(SIZE), SIZE, SIZE, image::ColorType::Rgba8, image::ImageFormat::Png);
    png.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::scan::read_json;
    use crate::testkit::temp;

    #[test]
    fn each_app_is_told_how_to_start_this_modivi() {
        let dir = temp("connect").join("Аня's games");
        let exe = Path::new(if cfg!(windows) { r"C:\Программы и игры\Modivi.exe" } else { "/opt/Программы и игры/modivi" });
        let program = json!({"command": exe.to_str(), "args": ["--mcp"]});

        let file = for_claude(&dir, exe).unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&file).unwrap()).unwrap();
        let manifest: Value = serde_json::from_reader(zip.by_name("manifest.json").unwrap()).unwrap();
        assert_eq!(manifest["server"]["mcp_config"], program);
        assert!(zip.by_name(manifest["icon"].as_str().unwrap()).unwrap().size() > 100);

        let link = for_chatgpt(&dir, exe).unwrap();
        let list = dir.join(".agents").join("plugins").join("marketplace.json");
        let (page, path) = link.split_once("?marketplacePath=").unwrap();
        assert_eq!((page, path), ("codex://plugins/modivi", net::enc(list.to_str().unwrap()).as_str()));
        let of = |v: &Value| dir.join(v.as_str().unwrap());
        let plugin = of(&read_json::<Value>(&list).unwrap()["plugins"][0]["source"]["path"]);
        assert_eq!(read_json::<Value>(&plugin.join(".mcp.json")).unwrap()["mcpServers"]["modivi"], program);
        let about: Value = read_json(&plugin.join(".codex-plugin/plugin.json")).unwrap();
        assert!(plugin.join(about["interface"]["logo"].as_str().unwrap()).is_file());
        assert!(!plugin.join("mcp.json").exists() && !plugin.join("plugin.json").exists(), "that form takes no full path");

        assert_eq!(serde_json::from_str::<Value>(&settings(exe)).unwrap()["mcpServers"]["modivi"], program);
    }
}
