//! «Свой сервер»: a small server in a folder of this computer (or of another one at home), where its owner gets it
//! ready before it goes elsewhere. Here: what a folder is — a server, not a game — what runs the server and for
//! which game version, whether its EULA is agreed to, where it answers; and the folders the player added, kept in
//! the settings; and where its world is, which opens in the same window as the player's own (`App::open_server_world`).
//! The server's mods held against the player's own are `pair.rs`, the page `view.rs`. Modivi never puts in the server's
//! loader or its jar: the loader's own installer for servers does.

use crate::game::config::{self, Format, Val};
use crate::game::model::{Profile, SERVER};
use crate::game::prefs;
use crate::game::version::cmp_ver;
use std::fs;
use std::path::{Path, PathBuf};

pub mod pair;
pub mod plugins;
pub mod view;

/// What runs a server.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Engine {
    #[default]
    Vanilla, // the game's own server, without mods
    Fabric,
    Quilt,
    Forge,
    NeoForge,
    Paper,
    Spigot,
    Purpur,
}

impl Engine {
    /// The mod loader, as `Profile::loader` names it; "" for a server without mods.
    pub fn loader(self) -> &'static str {
        match self {
            Engine::Fabric => "fabric",
            Engine::Quilt => "quilt",
            Engine::Forge => "forge",
            Engine::NeoForge => "neoforge",
            _ => "",
        }
    }

    /// A server for plugins (`plugins/`), not for mods.
    pub fn plugins(self) -> bool {
        matches!(self, Engine::Paper | Engine::Spigot | Engine::Purpur)
    }

    /// What `Profile::loader` holds for it: the mod loader, or the platform of its plugins as Modrinth names it.
    pub fn platform(self) -> &'static str {
        match self {
            Engine::Paper => "paper",
            Engine::Spigot => "spigot",
            Engine::Purpur => "purpur",
            e => e.loader(),
        }
    }

    /// Its own name, the same in every language; "" for the game's own server.
    pub fn title(self) -> &'static str {
        match self {
            Engine::Vanilla => "",
            Engine::Fabric => "Fabric",
            Engine::Quilt => "Quilt",
            Engine::Forge => "Forge",
            Engine::NeoForge => "NeoForge",
            Engine::Paper => "Paper",
            Engine::Spigot => "Spigot",
            Engine::Purpur => "Purpur",
        }
    }
}

/// A server's folder, as read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Server {
    pub root: PathBuf,
    pub engine: Engine,
    pub profile: Profile,     // its game version and loader, for the checks; `launcher` is `model::SERVER`
    pub jar: Option<PathBuf>, // the jar it starts from: held open while it runs
    pub started: bool,        // server.properties is there: it ran at least once
    pub eula: Option<bool>,   // what eula.txt says; None: there is none yet
    pub port: u16,
    pub ip: String,              // server-ip: "" for every address of this computer
    pub settings: Vec<PathBuf>, // its own settings files there: server.properties, and the plugin platforms' own
    pub world: Option<PathBuf>, // its world's folder; None: it has not made one yet
}

impl Server {
    /// Where it answers on this computer.
    pub fn address(&self) -> String {
        let ip = self.ip.trim();
        match ip {
            "" | "0.0.0.0" => format!("127.0.0.1:{}", self.port),
            "::" => format!("[::1]:{}", self.port),
            // An IPv6 address goes in brackets, or its last part would be taken for the port.
            v6 if v6.contains(':') => format!("[{v6}]:{}", self.port),
            host => format!("{host}:{}", self.port),
        }
    }

    /// Is it running? It holds its jar and its mods open (Windows), Java works in its folder or names it (Linux);
    /// elsewhere its answer on the port tells (`view`).
    pub fn running(&self) -> bool {
        crate::os::game_running(&self.root, self.jar.as_deref().unwrap_or(Path::new("")))
    }

    /// The jar with the game's own data, for its world: what there is to achieve, what chests hold. The game's server since
    /// 1.18 is a bundle, which unpacks the jar that has them when it first runs; Forge, NeoForge and the plugin servers put
    /// theirs in folders of the same kind.
    pub fn data(&self) -> Option<PathBuf> {
        let mc = self.profile.mc.as_str();
        let of = |name: &str| name.strip_prefix(mc).is_some_and(|rest| !rest.starts_with(|c: char| c == '.' || c.is_ascii_digit()));
        let folders = ["versions", "libraries/net/minecraft/server"].iter().flat_map(|d| {
            let all = self.root.join(d);
            subdirs(&all).into_iter().filter(|v| of(v)).map(move |v| all.join(v)).collect::<Vec<_>>()
        });
        let unpacked = folders.chain([self.root.join(".fabric/server")]).flat_map(|d| jars(&d)).map(|j| j.1);
        let has = |p: &PathBuf| crate::game::jar::open_jar(p).is_some_and(|z| z.file_names().flatten().any(|n| n.starts_with("data/minecraft/") || n.starts_with("assets/minecraft/advancements/")));
        self.profile.jar.iter().cloned().chain(unpacked).filter(|_| !mc.is_empty()).find(has)
    }

    /// Its name on the page: its folder's.
    pub fn name(&self) -> String {
        self.root.file_name().map_or_else(|| self.root.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned())
    }
}

/// What a folder turned out to be.
#[derive(Debug, PartialEq)]
pub enum Look {
    Server(Box<Server>),
    Both(Box<Server>), // a server inside a game's folder: the player says which it is
    Game,
    Neither,
}

/// What `dir` is: a server's folder, a game's, both or neither.
pub fn look(dir: &Path) -> Look {
    let game = ["options.txt", "launcher_profiles.json"].iter().any(|f| dir.join(f).is_file()) || client_versions(dir);
    match read(dir) {
        Some(s) if game => Look::Both(Box::new(s)),
        Some(s) => Look::Server(Box::new(s)),
        None if game => Look::Game,
        None => Look::Neither,
    }
}

/// A game's folder keeps its versions as `versions/<id>/<id>.json`; a server's keeps only jars there.
fn client_versions(dir: &Path) -> bool {
    subdirs(&dir.join("versions")).iter().any(|id| dir.join("versions").join(id).join(format!("{id}.json")).is_file())
}

/// The names of the folders in `dir`.
fn subdirs(dir: &Path) -> Vec<String> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()
}

/// The newest version among the folders of `dir` (`libraries/<group>/<name>/<version>/`).
fn newest(dir: &Path) -> Option<String> {
    subdirs(dir).into_iter().max_by(|a, b| cmp_ver(a, b))
}

/// The jars right in the server's folder, by name in lower case.
fn jars(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut list: Vec<(String, PathBuf)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            (name.ends_with(".jar") && e.path().is_file()).then(|| (name, e.path()))
        })
        .collect();
    list.sort();
    list
}

/// A `.properties` file's settings (server.properties, eula.txt); empty when it is not there. Its bytes may be Latin-1 (a
/// "§" typed into the motd in an old editor): the server reads it so too, and the port is still there.
fn properties(path: &Path) -> Vec<config::Entry> {
    fs::read(path).ok().and_then(|b| config::parse(Format::Properties, &String::from_utf8_lossy(&b)).ok()).unwrap_or_default()
}

fn text_of(settings: &[config::Entry], key: &str) -> Option<String> {
    match config::value(settings, &[key])? {
        Val::Text(s) | Val::Num(s) => Some(s.trim().to_string()),
        Val::Bool(b) => Some(b.to_string()),
    }
}

/// The world of the server in `dir`: the folder `level-name` tells in server.properties, once the server has made it.
fn world(dir: &Path) -> Option<PathBuf> {
    // In UTF-8, or, as older servers read it, a byte a letter.
    let text = String::from_utf8(fs::read(dir.join("server.properties")).ok()?).unwrap_or_else(|e| e.as_bytes().iter().map(|&b| b as char).collect());
    let all = config::parse(Format::Properties, &text).unwrap_or_default();
    // As it is written: Java writes a letter that is not Latin, or a sign of the file's own, with a `\` before it.
    let raw = all.iter().find(|e| e.path == ["level-name"]).and_then(|e| text.get(e.span.0..e.span.1)).unwrap_or_default();
    let name = java_text(raw);
    let at = dir.join(if name.is_empty() { "world" } else { &name });
    at.join("level.dat").is_file().then_some(at)
}

/// A value of a `.properties` file as Java reads it: `\u0421`, `\:`, `\\`.
fn java_text(raw: &str) -> String {
    let (mut units, mut rest) = (Vec::<u16>::new(), raw);
    let put = |units: &mut Vec<u16>, c: char| units.extend(c.encode_utf16(&mut [0; 2]).iter());
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        let code = rest.strip_prefix('u').and_then(|r| r.get(..4)).and_then(|h| u16::from_str_radix(h, 16).ok());
        match (c, code, rest.chars().next()) {
            ('\\', Some(u), _) => {
                units.push(u);
                rest = &rest[5..];
            }
            ('\\', None, Some(next)) => {
                put(&mut units, next);
                rest = &rest[next.len_utf8()..];
            }
            _ => put(&mut units, c),
        }
    }
    String::from_utf16_lossy(&units)
}

/// The server in `dir`, if it is one: server.properties (written at the first start), or what a server's installer
/// leaves before that.
fn read(dir: &Path) -> Option<Server> {
    let jars = jars(dir);
    let lib = dir.join("libraries");
    let has = |p: &str| dir.join(p).exists();
    let jar_like = |pre: &str| {
        let plain = format!("{}.jar", pre.trim_end_matches('-'));
        jars.iter().find(|(n, _)| n == &plain || n.starts_with(pre)).map(|(_, p)| p.clone())
    };
    let engine = if jar_like("fabric-server-").is_some() || lib.join("net/fabricmc/fabric-loader").is_dir() {
        Engine::Fabric
    } else if jar_like("quilt-server-").is_some() || lib.join("org/quiltmc/quilt-loader").is_dir() {
        Engine::Quilt
    } else if lib.join("net/neoforged/neoforge").is_dir() || lib.join("net/neoforged/forge").is_dir() {
        Engine::NeoForge
    } else if lib.join("net/minecraftforge/forge").is_dir() || jar_like("forge-").is_some() {
        Engine::Forge
    } else if has("purpur.yml") || jar_like("purpur-").is_some() {
        Engine::Purpur
    } else if has("config/paper-global.yml") || has("paper.yml") || jar_like("paper-").is_some() {
        Engine::Paper
    } else if has("spigot.yml") || has("bukkit.yml") || jar_like("spigot-").is_some() {
        Engine::Spigot
    } else {
        Engine::Vanilla
    };
    let vanilla = jars.iter().find(|(n, _)| n == "server.jar" || n.starts_with("minecraft_server")).map(|(_, p)| p.clone());
    let settings = properties(&dir.join("server.properties"));
    let started = dir.join("server.properties").is_file();
    // Without server.properties only an installer's leavings tell a server: a plain jar alone could be anything.
    if !started && engine == Engine::Vanilla && vanilla.is_none() {
        return None;
    }
    let launch = match engine {
        Engine::Fabric => jar_like("fabric-server-"),
        Engine::Quilt => jar_like("quilt-server-"),
        Engine::Forge => jar_like("forge-"),
        Engine::Paper => jar_like("paper-"),
        Engine::Purpur => jar_like("purpur-"),
        Engine::Spigot => jar_like("spigot-"),
        Engine::NeoForge | Engine::Vanilla => None,
    }
    .or_else(|| vanilla.clone())
    .or_else(|| (started && jars.len() == 1).then(|| jars[0].1.clone()));
    let (mc, loader_ver) = versions(dir, engine, &jars);
    // The game's own server jar knows the Java it needs and the formats of packs (`scan::game_info`): in the folder,
    // where Fabric's one-file launcher keeps it, or where the game's server and NeoForge's installer unpack it.
    let game_jar = vanilla.filter(|j| crate::game::jar::open_jar(j).is_some()).or_else(|| {
        let places = [
            dir.join(".fabric/server").join(format!("{mc}-server.jar")),
            dir.join("versions").join(&mc).join(format!("server-{mc}.jar")),
            lib.join("net/minecraft/server").join(&mc).join(format!("server-{mc}.jar")),
        ];
        places.into_iter().find(|p| p.is_file())
    });
    // Nothing of a loader or a plugin server was found, and all there is to start is Mojang's own: it runs no mods. Any
    // other jar may be what puts them in (Forge for 1.6.4 lies beside the game's).
    let no_loader = engine == Engine::Vanilla && !jars.is_empty() && jars.iter().all(|(_, p)| mojangs(p));
    let profile = Profile { id: SERVER.into(), mc, loader: engine.platform().into(), loader_ver, launcher: SERVER.into(), jar: game_jar, no_loader, ..Default::default() };
    let eula = dir.join("eula.txt").is_file().then(|| text_of(&properties(&dir.join("eula.txt")), "eula").is_some_and(|v| v.eq_ignore_ascii_case("true")));
    let port = text_of(&settings, "server-port").and_then(|p| p.parse().ok()).unwrap_or(25565);
    let ip = text_of(&settings, "server-ip").unwrap_or_default();
    // The settings files of the game's server, then those Bukkit, Spigot, Paper and Purpur add (PaperMC's
    // documentation lists them); only those that are there.
    let own = ["server.properties", "bukkit.yml", "spigot.yml", "config/paper-global.yml", "config/paper-world-defaults.yml", "purpur.yml"];
    let settings = own.iter().map(|f| dir.join(f)).filter(|p| p.is_file()).collect();
    Some(Server { root: dir.to_path_buf(), engine, profile, jar: launch, started, eula, port, ip, settings, world: world(dir) })
}

/// Is it the game's own server, by the class it starts: "net.minecraft.bundler.Main" since 1.18, "net.minecraft.server.…"
/// before. Those made from it (Paper, Spigot, the ones that run mods and plugins) start a class of theirs first.
fn mojangs(jar: &Path) -> bool {
    let manifest = crate::game::jar::open_jar(jar).and_then(|mut z| crate::game::jar::entry(&mut z, "META-INF/MANIFEST.MF"));
    let text = manifest.map(|m| String::from_utf8_lossy(&m).into_owned()).unwrap_or_default();
    text.lines().find_map(|l| l.strip_prefix("Main-Class:")).is_some_and(|c| c.trim().starts_with("net.minecraft."))
}

/// The game version and the loader's version of a server, from what its installer put in `libraries/`, else from
/// its jars.
fn versions(dir: &Path, engine: Engine, jars: &[(String, PathBuf)]) -> (String, String) {
    let lib = dir.join("libraries");
    let fabric_mc = || newest(&lib.join("net/fabricmc/intermediary"));
    // Fabric's one-file launcher says both in its name before its first start: "fabric-server-mc.1.21.1-loader.0.16.10-launcher.1.1.2.jar".
    let named = || {
        let name = jars.iter().find_map(|(n, _)| n.strip_prefix("fabric-server-mc."))?;
        let (mc, rest) = name.split_once("-loader.")?;
        Some((mc.to_string(), rest.split("-launcher.").next()?.to_string()))
    };
    let (mc, loader) = match engine {
        Engine::Fabric => (fabric_mc().or_else(|| named().map(|n| n.0)), newest(&lib.join("net/fabricmc/fabric-loader")).or_else(|| named().map(|n| n.1))),
        Engine::Quilt => (fabric_mc().or_else(|| newest(&lib.join("org/quiltmc/hashed"))), newest(&lib.join("org/quiltmc/quilt-loader"))),
        // "1.20.1-47.3.0": the game's version, then Forge's.
        Engine::Forge => match newest(&lib.join("net/minecraftforge/forge")) {
            Some(v) => v.split_once('-').map_or((None, Some(v.clone())), |(mc, f)| (Some(mc.to_string()), Some(f.to_string()))),
            None => (None, None),
        },
        Engine::NeoForge => match newest(&lib.join("net/neoforged/neoforge")) {
            Some(v) => (neoforge_game(&v), Some(v)),
            // NeoForge for 1.20.1 is still named as Forge was: "1.20.1-47.1.106".
            None => match newest(&lib.join("net/neoforged/forge")) {
                Some(v) => v.split_once('-').map_or((None, Some(v.clone())), |(mc, f)| (Some(mc.to_string()), Some(f.to_string()))),
                None => (None, None),
            },
        },
        _ => (None, None),
    };
    let mc = mc.or_else(|| jar_game(dir, jars)).unwrap_or_default();
    (mc, loader.unwrap_or_default())
}

/// The game version a NeoForge version is for (NeoForged's documentation, «Versioning»): three numbers are the game's
/// after "1." and the build ("21.1.77" -> "1.21.1", "21.0.5" -> "1.21"); four are the game's own, its patch 0 when it
/// has none, and the build ("26.1.0.5-beta" -> "26.1", "26.1.1.2" -> "26.1.1").
pub fn neoforge_game(v: &str) -> Option<String> {
    let plain = v.split(['-', '+']).next()?;
    let n: Vec<u32> = plain.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match n[..] {
        [a, b, 0, _] => Some(format!("{a}.{b}")),
        [a, b, c, _] => Some(format!("{a}.{b}.{c}")),
        [a, 0, _] => Some(format!("1.{a}")),
        [a, b, _] => Some(format!("1.{a}.{b}")),
        _ => None,
    }
}

/// The game version a server's jars tell: the game's own `version.json` inside, else a name such as
/// `paper-1.21.4-232.jar`, else the folder the game's server jar unpacked itself into (`versions/1.21.4/`).
fn jar_game(dir: &Path, jars: &[(String, PathBuf)]) -> Option<String> {
    let inside = |path: &Path| {
        let mut z = crate::game::jar::open_jar(path)?;
        let j = crate::game::jar::json(&crate::game::jar::entry(&mut z, "version.json")?)?;
        j["id"].as_str().map(String::from)
    };
    jars.iter().find_map(|(_, p)| inside(p))
        .or_else(|| {
            jars.iter().find_map(|(n, _)| {
                let rest = ["paper-", "purpur-", "spigot-", "minecraft_server."].iter().find_map(|pre| n.strip_prefix(pre))?;
                let v = rest.trim_end_matches(".jar").split('-').next()?;
                (v.starts_with(|c: char| c.is_ascii_digit()) && v.contains('.')).then(|| v.to_string())
            })
        })
        .or_else(|| newest(&dir.join("versions")))
}

/// Reads what is in a server's folder, then again after asking Modrinth: its plugins on a plugin server, else its
/// mods (`scan::full_scan`, which checks them from the server's side).
pub fn scan(root: &Path, p: &Profile, send: impl FnMut(crate::game::model::Report, bool)) {
    if plugins::platform(&p.loader) {
        plugins::full_scan(root, p, send);
    } else {
        crate::game::scan::full_scan(root, p, send);
    }
}

// ---------- the folders the player added ----------

/// The servers' folders the player added, in the order added (in the settings Modivi keeps for every game; `root`:
/// the game shown).
pub fn saved(root: &Path) -> Vec<PathBuf> {
    let list = prefs::setting(root, prefs::OWN_SERVERS);
    list.as_array().into_iter().flatten().filter_map(|v| v.as_str()).map(PathBuf::from).collect()
}

pub fn save(root: &Path, list: &[PathBuf]) {
    let json: Vec<serde_json::Value> = list.iter().map(|p| p.to_string_lossy().into_owned().into()).collect();
    prefs::save_setting(root, prefs::OWN_SERVERS, json.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    /// A Fabric server as its installer leaves it, before and after the first start; a game's folder; both.
    #[test]
    fn tells_a_server_from_a_game() {
        let root = crate::testkit::temp("own-server-look");
        let server = root.join("fabric");
        write(&server, "fabric-server-launch.jar", "x");
        fs::create_dir_all(server.join("libraries/net/fabricmc/fabric-loader/0.16.9")).unwrap();
        fs::create_dir_all(server.join("libraries/net/fabricmc/fabric-loader/0.16.10")).unwrap();
        fs::create_dir_all(server.join("libraries/net/fabricmc/intermediary/1.21.1")).unwrap();
        let Look::Server(s) = look(&server) else { panic!("{:?}", look(&server)) };
        assert_eq!((s.engine, s.profile.mc.as_str(), s.profile.loader_ver.as_str(), s.started, s.eula), (Engine::Fabric, "1.21.1", "0.16.10", false, None));
        assert!(s.profile.server() && s.jar.as_ref().is_some_and(|j| j.ends_with("fabric-server-launch.jar")));
        write(&server, "server.properties", "#Minecraft server properties\nserver-port=25570\nserver-ip=\nmotd=A Minecraft Server\n");
        write(&server, "eula.txt", "#By changing the setting below to TRUE ...\neula=false\n");
        let Look::Server(s) = look(&server) else { panic!() };
        assert_eq!((s.started, s.eula, s.port, s.address()), (true, Some(false), 25570, "127.0.0.1:25570".to_string()));
        // An IPv6 address in brackets, as the game and the check read one; "::" (every address) as this computer's.
        for (ip, address) in [("::", "[::1]:25570"), ("fd00::5", "[fd00::5]:25570"), ("192.168.1.5", "192.168.1.5:25570")] {
            assert_eq!(Server { ip: ip.into(), ..(*s).clone() }.address(), address);
        }
        assert!(matches!(&s.settings[..], [p] if p.ends_with("server.properties")));
        write(&server, "eula.txt", "eula=TRUE\n");
        let Look::Server(s) = look(&server) else { panic!() };
        assert_eq!(s.eula, Some(true));
        // A game's folder, an empty one, and a server kept inside a game's folder.
        let game = root.join(".minecraft");
        write(&game, "options.txt", "fov:0.5\n");
        write(&game, "versions/1.21.1/1.21.1.json", "{}");
        assert_eq!(look(&game), Look::Game);
        assert_eq!(look(&root.join("nothing")), Look::Neither);
        write(&game, "server.properties", "server-port=25565\n");
        assert!(matches!(look(&game), Look::Both(_)));
        let _ = fs::remove_dir_all(&root);
    }

    /// The server's world is the folder `level-name` tells, "world" when it does not, once the server has made it; the game's
    /// data is in the jar the server's bundle unpacked, of this version of the game and not of the one before.
    #[test]
    fn finds_its_world() {
        let root = crate::testkit::temp("own-server-world");
        let world = |level: &str| {
            write(&root, "server.properties", &format!("server-port=25565\n{level}\nmotd=Hi\n"));
            let Look::Server(s) = look(&root) else { panic!() };
            s.world.map(|w| w.strip_prefix(&root).unwrap().to_string_lossy().into_owned())
        };
        assert_eq!(world("level-name=world"), None, "not made yet");
        for name in ["world", "Летний мир", "a=b", "unusual"] {
            write(&root, &format!("{name}/level.dat"), "x");
        }
        for (line, name) in [("level-name=world", "world"), ("", "world"), ("level-name=", "world"), ("level-name=Летний мир", "Летний мир"), (r"level-name=\u041b\u0435\u0442\u043d\u0438\u0439 \u043c\u0438\u0440", "Летний мир"), (r"level-name=a\=b", "a=b"), ("level-name=unusual", "unusual")] {
            assert_eq!(world(line).as_deref(), Some(name), "{line}");
        }
        fs::write(root.join("server.properties"), b"motd=\xa7aHi\nlevel-name=unusual\n").unwrap();
        assert_eq!(super::world(&root), Some(root.join("unusual")), "not in UTF-8");
        assert_eq!(java_text(r"C\:\\worlds\\\u0041"), r"C:\worlds\A");
        let zip = |path: &str, files: &[(&str, &str)]| crate::testkit::zip(&root.join(path), files);
        zip("server.jar", &[("version.json", r#"{"id":"1.21.1"}"#), ("META-INF/versions/1.21.1/server-1.21.1.jar", "")]);
        zip("versions/1.21/server-1.21.jar", &[("data/minecraft/advancement/a.json", "{}")]);
        zip("versions/1.21.11/server-1.21.11.jar", &[("data/minecraft/advancement/a.json", "{}")]);
        let data = || match look(&root) {
            Look::Server(s) => (s.profile.mc.clone(), s.data()),
            _ => panic!(),
        };
        assert_eq!(data(), ("1.21.1".to_string(), None));
        zip("versions/1.21.1/server-1.21.1.jar", &[("data/minecraft/advancement/a.json", "{}")]);
        assert_eq!(data().1, Some(root.join("versions/1.21.1/server-1.21.1.jar")));
        let _ = fs::remove_dir_all(&root);
    }

    /// One letter that is not UTF-8 took every setting away: the server was asked on the usual port, where nobody answers.
    #[test]
    fn settings_in_latin_1() {
        let root = crate::testkit::temp("own-server-latin");
        fs::write(root.join("server.properties"), b"motd=\xA7aHello\nserver-port=25599\nserver-ip=10.0.0.5\n").unwrap();
        let s = read(&root).unwrap();
        assert_eq!((s.port, s.ip.as_str()), (25599, "10.0.0.5"));
    }

    /// Forge, NeoForge and Paper: the game version from the installer's library folder, or from the jar's name.
    #[test]
    fn reads_the_versions() {
        let root = crate::testkit::temp("own-server-versions");
        let forge = root.join("forge");
        fs::create_dir_all(forge.join("libraries/net/minecraftforge/forge/1.20.1-47.3.0")).unwrap();
        write(&forge, "run.bat", "java @libraries/net/minecraftforge/forge/1.20.1-47.3.0/win_args.txt %*");
        let Look::Server(s) = look(&forge) else { panic!() };
        assert_eq!((s.engine, s.profile.mc.as_str(), s.profile.loader_ver.as_str()), (Engine::Forge, "1.20.1", "47.3.0"));
        let neo = root.join("neo");
        fs::create_dir_all(neo.join("libraries/net/neoforged/neoforge/21.1.77")).unwrap();
        let Look::Server(s) = look(&neo) else { panic!() };
        assert_eq!((s.engine, s.profile.mc.as_str(), s.profile.loader.as_str()), (Engine::NeoForge, "1.21.1", "neoforge"));
        let paper = root.join("paper");
        write(&paper, "paper-1.21.4-232.jar", "not a zip");
        let Look::Server(s) = look(&paper) else { panic!() };
        assert_eq!((s.engine, s.profile.mc.as_str(), s.profile.loader.as_str()), (Engine::Paper, "1.21.4", "paper"));
        assert!(s.engine.plugins());
        let renamed = root.join("renamed");
        write(&renamed, "paper.jar", "not a zip");
        write(&renamed, "server.properties", "server-port=25565");
        let Look::Server(s) = look(&renamed) else { panic!() };
        assert_eq!(s.engine, Engine::Paper);
        assert_eq!(s.jar, Some(renamed.join("paper.jar")));
        for (v, mc) in [("21.1.77", "1.21.1"), ("21.0.5", "1.21"), ("20.4.237", "1.20.4"), ("26.1.0.5-beta", "26.1"), ("26.1.1.2", "26.1.1"), ("26.1.0.0-alpha.15+pre-3", "26.1")] {
            assert_eq!(neoforge_game(v).as_deref(), Some(mc), "{v}");
        }
        assert_eq!(neoforge_game("0.25w14craftmine.3-beta"), None, "a joke version is no game version");
        // Fabric's one-file launcher, before its first start: the versions are in its name.
        let one = root.join("one");
        write(&one, "fabric-server-mc.1.21.1-loader.0.16.10-launcher.1.1.2.jar", "x");
        let Look::Server(s) = look(&one) else { panic!() };
        assert_eq!((s.engine, s.profile.mc.as_str(), s.profile.loader_ver.as_str()), (Engine::Fabric, "1.21.1", "0.16.10"));
        // NeoForge for 1.20.1, still named as Forge.
        let old = root.join("neo-1.20.1");
        fs::create_dir_all(old.join("libraries/net/neoforged/forge/1.20.1-47.1.106")).unwrap();
        let Look::Server(s) = look(&old) else { panic!() };
        assert_eq!((s.engine, s.profile.mc.as_str(), s.profile.loader_ver.as_str()), (Engine::NeoForge, "1.20.1", "47.1.106"));
        let _ = fs::remove_dir_all(&root);
    }
}
