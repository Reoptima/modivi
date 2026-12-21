//! The mods' settings that fill the disk, and how far each thing reaches around the player. The files are read and
//! written as the settings editor does (`config::value`, `config::set`): one value changes, its comments stay.

use super::what::vss_name;
use super::{Counted, Part, What};
use crate::game::config::{self, Entry, Format, Val};
use crate::game::options;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// A setting of a mod that fills the disk, as the mod's own settings file or its texts explain it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Knob {
    /// Voxy Server Side makes new land of the world around the player, as far as it sends far land.
    VssLand,
    /// Voxy Server Side's store of ready far land, and its limit (MiB, 0 = none).
    VssStore,
    /// Voxygen builds Voxy's far picture around the player this far.
    GenRadius,
    /// Voxygen's detailed ring past its radius, a part of its far terrain.
    GenDetail,
}

/// A setting worth a word, with what is needed to write another value: the file as read (each choice is written
/// into it), the value now and what it fills now.
#[derive(Clone, Debug)]
pub struct Hint {
    pub knob: Knob,
    pub name: String, // the mod's name
    pub id: String,   // the mod's id: its jar opens the settings editor
    pub file: PathBuf,
    pub text: String,
    pub now: Option<u64>, // chunks or MiB; None: switched off
    pub size: u64,        // the land, the store or the far picture it fills
}

/// How far each thing reaches around the player, in chunks, as the settings files say: the scheme of far land.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Far {
    pub view: Option<u64>,                // the game's own render distance (options.txt)
    pub voxy: Option<u64>,                // Voxy draws its far picture this far (voxy-config.json)
    pub dh: Option<u64>,                  // Distant Horizons draws its far picture this far (DistantHorizons.toml)
    pub vss: Option<(String, u64, bool)>, // Voxy Server Side: its name, how far it sends far land, whether it makes new land
    pub voxygen: Option<(u64, bool)>,     // Voxygen builds the far picture this far; true: through the world's own chunks
    pub gen2: Option<u64>,                // Voxy World Gen V2 makes the world's land this far (voxyworldgenv2.json)
    pub dh_saves: bool,                   // Distant Horizons makes far land through the game and saves its chunks
}

/// Who makes finished land around the player as far as `Far::land` says.
#[derive(Clone, Debug, PartialEq)]
pub enum Maker {
    Game,        // the game itself, as far as it shows
    Mod(String), // a mod, by its name
    Lan(String), // a mod that does it only on a server or in a world open to the network
}

/// The game's render distance when options.txt does not say: its own default (`Options`, 26.3).
const VIEW: u64 = 12;

impl Far {
    pub(crate) fn any(&self) -> bool {
        self.voxy.is_some() || self.vss.is_some() || self.voxygen.is_some()
    }

    /// How far around the player finished land is made, in chunks, and who makes it the farthest. Only what writes
    /// finished chunks into the world's region files counts (each checked in the mod's code, 21.11):
    /// - the game: as far as it shows (the integrated server's view distance is the render distance, at least 2);
    /// - Voxy Server Side with its generation on: its far-land radius, through a ticket to a full chunk. Only on a
    ///   server or in a world open to the network ("LOD request processing deferred until LAN");
    /// - Voxy World Gen V2: `generationRadius`, full chunks through a ticket;
    /// - Distant Horizons in its `INTERNAL_SERVER` mode, which "DOES save generated chunks to Minecraft's region files"
    ///   (its own comment): its far picture's radius.
    ///
    /// Voxygen (V3) builds its far picture without saving chunks (its pipeline never touches the game's chunks, its
    /// ticket engine skips saving what it made), Voxy draws what the game loaded: neither counts.
    pub fn land(&self) -> (u64, Maker) {
        let mut best = (self.view.unwrap_or(VIEW), Maker::Game);
        let mods = [
            self.vss.as_ref().filter(|v| v.2).map(|v| (v.1, Maker::Lan(v.0.clone()))),
            self.gen2.map(|n| (n, Maker::Mod("Voxy World Gen V2".into()))),
            self.dh.filter(|_| self.dh_saves).map(|n| (n, Maker::Mod("Distant Horizons".into()))),
        ];
        for (n, who) in mods.into_iter().flatten() {
            if n > best.0 {
                best = (n, who);
            }
        }
        best
    }
}

/// A mod's settings file as read: where it is, its text and its values.
struct Settings {
    path: PathBuf,
    text: String,
    values: Vec<Entry>,
}

impl Settings {
    fn read(path: PathBuf, format: Format) -> Option<Settings> {
        let text = fs::read_to_string(&path).ok()?;
        let values = config::parse(format, &text).unwrap_or_default();
        Some(Settings { path, text, values })
    }

    fn get(&self, key: &[&str]) -> Option<&Val> {
        config::value(&self.values, key)
    }

    fn is(&self, key: &[&str], on: bool) -> bool {
        self.get(key) == Some(&Val::Bool(on))
    }
}

/// A whole number of chunks or MiB as YAML writes it, in quotes or not.
fn whole(v: Option<&Val>) -> Option<u64> {
    match v? {
        Val::Num(n) | Val::Text(n) => n.parse().ok(),
        Val::Bool(_) => None,
    }
}

/// A number of a JSON file that is no less than 0, to the nearest whole one.
fn rounded(v: Option<&Val>) -> Option<u64> {
    match v? {
        Val::Num(n) => n.parse::<f64>().ok().filter(|v| *v >= 0.0).map(|v| v.round() as u64),
        _ => None,
    }
}

/// Voxy Server Side's two files, `vss-` or `lss-` as the mod adopts either (its README: Configuration).
fn vss_file(root: &Path, side: &str) -> Option<Settings> {
    ["vss", "lss"].iter().find_map(|b| Settings::read(root.join("config").join(format!("{b}-{side}-config.yaml")), Format::Yaml))
}

/// Voxy Server Side's far-land radius for the Overworld: its own line, else the fallback.
const VSS_DISTANCE: [&[&str]; 2] = [&["lod", "distance", "by_dimension", "minecraft:overworld"], &["lod", "distance", "default_chunks"]];

/// The radius lines `Knob::VssLand` writes: the fallback and the game's own dimensions.
const VSS_DISTANCES: [&[&str]; 4] = [
    &["lod", "distance", "default_chunks"],
    &["lod", "distance", "by_dimension", "minecraft:overworld"],
    &["lod", "distance", "by_dimension", "minecraft:the_nether"],
    &["lod", "distance", "by_dimension", "minecraft:the_end"],
];

const STORE_ON: &[&str] = &["storage", "lod_store", "enabled"];
const STORE_CAP: &[&str] = &["storage", "lod_store", "max_size_mib"];
const MAKES_LAND: &[&str] = &["generation", "enabled"];

/// Voxygen's settings file, `config/voxyworldgenv3.json` (its Modrinth page: Configuration).
fn gen_file(root: &Path) -> Option<Settings> {
    Settings::read(root.join("config").join("voxyworldgenv3.json"), Format::Json)
}

/// How far each thing reaches around the player, from the settings files of the game folder.
/// - The game: `renderDistance` in options.txt.
/// - Voxy: its slider shows `section_render_distance` × 32 as chunks (VoxyConfigMenu: the value × 16, shown × 2).
/// - Distant Horizons: `lodChunkRenderDistanceRadius`, "the radius of the mod's render distance (measured in chunks)"
///   (its own comment in the file).
/// - Voxy Server Side: the Overworld's radius ("Overworld radius in chunks"), lowered by the player's own
///   `lod.distance_chunks` ("capped by the server's radius"); it makes new land with `generation.enabled`.
/// - Voxygen: `radius` ("How far around each player chunks are generated"); its "Ticket" engine "goes through the
///   normal chunk system", "Pipeline" "never touches the world chunk system" (its own texts, en_us.json).
pub fn far(root: &Path, has: &dyn Fn(&str) -> bool) -> Far {
    let view = options::read(root).and_then(|t| options::number(&t, "renderDistance")).and_then(|n| u64::try_from(n).ok());
    // Switched off («enabled», «enable_rendering»: its own settings), Voxy draws nothing far.
    let voxy = has("voxy").then(|| Settings::read(root.join("config").join("voxy-config.json"), Format::Json)).flatten().filter(|f| !f.is(&["enabled"], false) && !f.is(&["enable_rendering"], false)).and_then(|f| match f.get(&["section_render_distance"])? {
        Val::Num(n) => n.parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| (v * 32.0).round() as u64),
        _ => None,
    });
    let dh_file = has("distanthorizons").then(|| Settings::read(root.join("config").join("DistantHorizons.toml"), Format::Toml)).flatten();
    let dh = dh_file.as_ref().and_then(|f| whole(f.get(&["client", "advanced", "graphics", "quality", "lodChunkRenderDistanceRadius"])).filter(|&n| n > 0));
    // "Ask the local server to generate/load each chunk ... this option DOES save generated chunks" (its own comment).
    let dh_saves = dh_file.is_some_and(|f| matches!(f.get(&["common", "worldGenerator", "chunkGeneratorMode"]), Some(Val::Text(m)) if m == "INTERNAL_SERVER"));
    let vss = has("lss").then(|| vss_file(root, "server")).flatten().and_then(|f| {
        if f.is(&["service", "enabled"], false) {
            return None;
        }
        let mut chunks = VSS_DISTANCE.iter().find_map(|p| whole(f.get(p))).filter(|&n| n > 0)?;
        if let Some(mine) = vss_file(root, "client") {
            if mine.is(&["lod", "receive"], false) {
                return None;
            }
            if let Some(n) = whole(mine.get(&["lod", "distance_chunks"])).filter(|&n| n > 0) {
                chunks = chunks.min(n);
            }
        }
        let name = vss_name(&f.path.file_name().unwrap_or_default().to_string_lossy());
        Some((name, chunks, f.is(MAKES_LAND, true)))
    });
    let voxygen = has("voxyworldgenv3").then(|| gen_file(root)).flatten().and_then(|f| {
        if f.is(&["enabled"], false) {
            return None;
        }
        let ticket = matches!(f.get(&["engine"]), Some(Val::Text(e)) if e.eq_ignore_ascii_case("ticket"));
        Some((rounded(f.get(&["radius"])).filter(|&n| n > 0)?, ticket))
    });
    // Its file, `config/voxyworldgenv2.json`; before the mod writes it, its defaults: on, 128 chunks (`ConfigData`).
    let gen2 = has("voxyworldgenv2").then(|| Settings::read(root.join("config").join("voxyworldgenv2.json"), Format::Json)).and_then(|f| match f {
        Some(f) if f.is(&["enabled"], false) => None,
        Some(f) => match f.get(&["generationRadius"]) {
            None => Some(128),
            v => rounded(v).filter(|&n| n > 0),
        },
        None => Some(128),
    });
    Far { view, voxy, dh, vss, voxygen, gen2, dh_saves }
}

/// Settings that fill the disk, each from the mod's own words:
/// - Voxy Server Side, the comments of its `vss-server-config.yaml`: generation "grows the normal world files";
///   its store "can be comparable in size to the region files", `max_size_mib: 0` is "unlimited".
/// - Voxygen, its texts: the radius it builds in; its detailed ring takes "a few GB per 100 chunks of width".
///
/// `big`: how big what a setting fills is worth a word.
pub(super) fn hints(root: &Path, c: &Counted, has: &dyn Fn(&str) -> bool, big: u64) -> Vec<Hint> {
    let mut out = Vec::new();
    let sum = |what: What| -> u64 { c.parts.iter().filter(|p| p.what == what).map(|p| p.size.bytes).sum() };
    let stores: Vec<&Part> = c.parts.iter().filter(|p| p.what == What::Vss).collect();
    // Only once it ran in a world of one's own: there it makes the land.
    if has("lss")
        && !stores.is_empty()
        && let Some(f) = vss_file(root, "server")
    {
        let name = stores[0].name.clone();
        let hint = |knob, now, size| Hint { knob, name: name.clone(), id: "lss".into(), file: f.path.clone(), text: f.text.clone(), now, size };
        if f.is(MAKES_LAND, true)
            && let Some(chunks) = VSS_DISTANCE.iter().find_map(|p| whole(f.get(p))).filter(|&n| n > 0)
        {
            let worlds: HashSet<&str> = stores.iter().map(|p| p.world.as_str()).collect();
            let land: u64 = c.worlds.iter().filter(|w| worlds.contains(w.name.as_str())).flat_map(|w| &w.parts).filter(|p| p.what == What::Terrain).map(|p| p.size.bytes).sum();
            out.push(hint(Knob::VssLand, Some(chunks), land));
        }
        let bytes = sum(What::Vss);
        if bytes >= big
            && f.is(STORE_ON, true)
            && let Some(cap) = whole(f.get(STORE_CAP))
        {
            out.push(hint(Knob::VssStore, Some(cap), bytes));
        }
    }
    let voxy = sum(What::Voxy);
    if has("voxyworldgenv3")
        && voxy >= big
        && let Some(f) = gen_file(root)
        && !f.is(&["enabled"], false)
    {
        let hint = |knob, now| Hint { knob, name: "Voxygen".into(), id: "voxyworldgenv3".into(), file: f.path.clone(), text: f.text.clone(), now, size: voxy };
        if let Some(r) = rounded(f.get(&["radius"])).filter(|&n| n > 0) {
            out.push(hint(Knob::GenRadius, Some(r)));
        }
        // The ring is a part of the far terrain ("A detailed ring comes first, then a coarse horizon").
        if f.is(&["horizonEnabled"], true)
            && let Some(w) = rounded(f.get(&["detailDistance"])).filter(|&n| n > 0)
        {
            out.push(hint(Knob::GenDetail, Some(w)));
        }
    }
    out
}

impl Hint {
    /// The values offered, the one now among them. The ranges are the mods' own: Voxy Server Side's radius
    /// "1–2048", its store "64–1,048,576 MiB"; Voxygen writes none down, so only values about its own.
    pub(crate) fn values(&self, far: &Far) -> Vec<Option<u64>> {
        let mut v: Vec<Option<u64>> = match self.knob {
            Knob::VssLand => [None, Some(64), Some(128), Some(256), Some(512), Some(1024)].into(),
            Knob::VssStore => [Some(1024), Some(2048), Some(5120), Some(10240), Some(0), None].into(),
            Knob::GenRadius => [None, Some(32), Some(64), Some(128), Some(256)].into(),
            Knob::GenDetail => [Some(0), Some(32), Some(64), Some(128), Some(256)].into(),
        };
        // As far as Voxy draws: what is farther is not seen.
        if matches!(self.knob, Knob::VssLand | Knob::GenRadius)
            && let Some(d) = far.voxy.filter(|&d| (16..=2048).contains(&d))
        {
            v.push(Some(d));
        }
        v.push(self.now);
        let order = |x: &Option<u64>| match (self.knob, x) {
            (Knob::VssStore, None) => u64::MAX,
            (Knob::VssStore, Some(0)) => u64::MAX - 1,
            (_, None) => 0,
            (_, Some(n)) => *n + 1,
        };
        v.sort_by_key(order);
        v.dedup();
        v
    }

    /// The file with `v` written in, its comments kept.
    pub(crate) fn written(&self, v: Option<u64>) -> Option<String> {
        let t = &self.text;
        let num = |n: u64| Val::Num(n.to_string());
        match (self.knob, v) {
            (Knob::VssLand, None) => config::set(Format::Yaml, t, &[(MAKES_LAND, Val::Bool(false))]),
            (Knob::VssLand, Some(n)) => {
                // Each radius as far as the one now, or farther than the new one, becomes the new one; a dimension
                // switched off (0) stays off.
                let was = self.now.unwrap_or(0);
                let values = config::parse(Format::Yaml, t).ok()?;
                let to: Vec<(&[&str], Val)> = VSS_DISTANCES.iter().filter(|p| whole(config::value(&values, p)).is_some_and(|x| x > 0 && (x == was || x > n))).map(|p| (*p, num(n))).collect();
                config::set(Format::Yaml, t, &to)
            }
            (Knob::VssStore, None) => config::set(Format::Yaml, t, &[(STORE_ON, Val::Bool(false))]),
            (Knob::VssStore, Some(m)) => config::set(Format::Yaml, t, &[(STORE_ON, Val::Bool(true)), (STORE_CAP, num(m))]),
            (Knob::GenRadius, None) => config::set(Format::Json, t, &[(&["enabled"], Val::Bool(false))]),
            (Knob::GenRadius, Some(n)) => config::set(Format::Json, t, &[(&["enabled"], Val::Bool(true)), (&["radius"], num(n))]),
            (Knob::GenDetail, v) => config::set(Format::Json, t, &[(&["detailDistance"], num(v.unwrap_or(0)))]),
        }
    }

    /// What finds the setting in the settings editor's search.
    pub(crate) fn find(&self) -> &'static str {
        match self.knob {
            Knob::VssLand => "by_dimension",
            Knob::VssStore => "max_size_mib",
            Knob::GenRadius => "radius",
            Knob::GenDetail => "detaildistance",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::space::tests::*;
    use crate::game::space::count;

    fn yaml(text: &str, key: &[&str]) -> Option<Val> {
        config::value(&config::parse(Format::Yaml, text).unwrap(), key).cloned()
    }

    fn json(text: &str, key: &[&str]) -> Option<Val> {
        config::value(&config::parse(Format::Json, text).unwrap(), key).cloned()
    }

    /// One value of Voxy Server Side's settings, found by its path and changed with its comment kept.
    #[test]
    fn a_value_of_the_settings_file() {
        let text = "# LOD Server Support\nlod:\n  distance:\n    default_chunks: 512 # Fallback\n    by_dimension: # x\n      \"minecraft:overworld\": 256 # Overworld\ngeneration:\n  enabled: true # Generate missing terrain; disabling stops new jobs\n  concurrency:\n    global: 40\nstorage:\n  lod_store:\n    enabled: true # [restart] Fresh installs\n    max_size_mib: 0 # 0 = unlimited\n  enabled: maybe\n";
        assert_eq!(yaml(text, MAKES_LAND), Some(Val::Bool(true)));
        assert_eq!(yaml(text, VSS_DISTANCE[0]), Some(Val::Num("256".into())));
        assert_eq!(yaml(text, STORE_CAP), Some(Val::Num("0".into())));
        assert_eq!(yaml(text, &["storage", "enabled"]), Some(Val::Text("maybe".into())));
        assert_eq!(yaml(text, &["enabled"]), None);
        let off = config::set(Format::Yaml, text, &[(STORE_ON, Val::Bool(false))]).unwrap();
        assert!(off.contains("    enabled: false # [restart] Fresh installs\n"));
        assert_eq!(off.len(), text.len() + 1);
        assert_eq!(yaml(&off, MAKES_LAND), Some(Val::Bool(true)), "the other `enabled` stays");
    }

    /// How far finished land is made around the player: the game's render distance (its default when options.txt does not
    /// say), or farther a mod that saves the chunks it makes. Voxygen's far picture and Distant Horizons' own picture
    /// make none; a mod switched off makes none.
    #[test]
    fn land_made_around_the_player() {
        let root = crate::testkit::temp("space-land");
        let cfg = root.join("config");
        fs::create_dir_all(&cfg).unwrap();
        let land = |ids: &[&str]| far(&root, &|id: &str| ids.contains(&id)).land();
        assert_eq!(land(&[]), (12, Maker::Game), "no options.txt: the game's own default");
        fs::write(root.join("options.txt"), "version:4000\nrenderDistance:10\n").unwrap();
        assert_eq!(land(&[]), (10, Maker::Game));
        // Voxygen draws far, but saves no chunks.
        fs::write(cfg.join("voxyworldgenv3.json"), "{\n  \"enabled\": true,\n  \"engine\": \"TICKET\",\n  \"radius\": 128\n}").unwrap();
        assert_eq!(land(&["voxyworldgenv3"]), (10, Maker::Game));
        // Voxy World Gen V2: its radius; before it writes its file, its default; switched off, nothing.
        assert_eq!(land(&["voxyworldgenv2"]), (128, Maker::Mod("Voxy World Gen V2".into())));
        fs::write(cfg.join("voxyworldgenv2.json"), "{\n  \"enabled\": true,\n  \"generationRadius\": 64\n}").unwrap();
        assert_eq!(land(&["voxyworldgenv2"]), (64, Maker::Mod("Voxy World Gen V2".into())));
        fs::write(cfg.join("voxyworldgenv2.json"), "{\n  \"enabled\": false,\n  \"generationRadius\": 64\n}").unwrap();
        assert_eq!(land(&["voxyworldgenv2"]), (10, Maker::Game));
        // Distant Horizons: only when it has the game make the chunks.
        let dh = |mode: &str| format!("[common.worldGenerator]\n\tchunkGeneratorMode = \"{mode}\"\n[client.advanced.graphics.quality]\n\tlodChunkRenderDistanceRadius = 256\n");
        fs::write(cfg.join("DistantHorizons.toml"), dh("FEATURES")).unwrap();
        assert_eq!(land(&["distanthorizons"]), (10, Maker::Game));
        fs::write(cfg.join("DistantHorizons.toml"), dh("INTERNAL_SERVER")).unwrap();
        assert_eq!(land(&["distanthorizons"]), (256, Maker::Mod("Distant Horizons".into())));
        // Voxy Server Side with its generation on: the farthest, on a server or a world open to the network.
        let vss = |on: bool| format!("generation:\n  enabled: {on}\nlod:\n  distance:\n    default_chunks: 300\n    by_dimension:\n      \"minecraft:overworld\": 218\n");
        fs::write(cfg.join("vss-server-config.yaml"), vss(true)).unwrap();
        assert_eq!(land(&["lss", "distanthorizons", "voxyworldgenv2"]), (256, Maker::Mod("Distant Horizons".into())));
        fs::write(cfg.join("DistantHorizons.toml"), dh("FEATURES")).unwrap();
        assert_eq!(land(&["lss", "distanthorizons"]), (218, Maker::Lan("Voxy Server Side".into())));
        fs::write(cfg.join("vss-server-config.yaml"), vss(false)).unwrap();
        assert_eq!(land(&["lss"]), (10, Maker::Game), "it only sends the land there is");
        let _ = fs::remove_dir_all(&root);
    }

    /// Voxy Server Side that ran in a world of one's own, with land made around and an unlimited store, and Voxygen:
    /// each setting is pointed at, each value written with the comments kept; without the mods, nothing.
    #[test]
    fn hints_from_its_settings() {
        let root = game("space-hints");
        let yaml_file = "generation:\n  enabled: true # grows the normal world files\nlod:\n  distance:\n    default_chunks: 512\n    by_dimension:\n      \"minecraft:overworld\": 512 # Overworld\n      \"minecraft:the_nether\": 64\nstorage:\n  lod_store:\n    enabled: true\n    max_size_mib: 0\n";
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/vss-server-config.yaml"), yaml_file).unwrap();
        fs::write(root.join("config/voxyworldgenv3.json"), "{\n  \"enabled\": true,\n  \"engine\": \"PIPELINE\",\n  \"radius\": 128\n}").unwrap();
        fs::write(root.join("config/voxy-config.json"), "{\n  \"section_render_distance\": 6.8125\n}").unwrap();
        fs::write(root.join("options.txt"), "version:4000\nrenderDistance:10\n").unwrap();
        let c = count(&job(&root, &["lss", "voxy", "voxyworldgenv3"], true));
        assert_eq!(c.far, Far { view: Some(10), voxy: Some(218), dh: None, vss: Some(("Voxy Server Side".into(), 512, true)), voxygen: Some((128, false)), gen2: None, dh_saves: false });
        // Distant Horizons: its radius in its own table of settings.
        fs::write(root.join("config/DistantHorizons.toml"), "[client.advanced.graphics.quality]
	# The radius of the mod's render distance. (measured in chunks)
	lodChunkRenderDistanceRadius = 256
").unwrap();
        assert_eq!(far(&root, &|id: &str| id == "distanthorizons").dh, Some(256));
        fs::write(root.join("config/voxy-config.json"), "{
  \"enable_rendering\": false,
  \"section_render_distance\": 6.8125
}").unwrap();
        assert_eq!(far(&root, &|id: &str| id == "voxy").voxy, None, "Voxy switched off draws nothing far");
        assert!(matches!(&c.hints[..], [Hint { knob: Knob::VssLand, now: Some(512), size: 5000, .. }]), "the store and Voxy are small: {:?}", c.hints);
        let has = |id: &str| ["lss", "voxyworldgenv3"].contains(&id);
        let h = hints(&root, &c, &has, 1000);
        assert_eq!(h.iter().map(|h| h.knob).collect::<Vec<_>>(), [Knob::VssLand, Knob::VssStore, Knob::GenRadius]);
        // Land: switched off; or each radius as far as it was, and the farther ones, become the new one (the Nether's 64 stays).
        assert!(h[0].written(None).unwrap().starts_with("generation:\n  enabled: false # grows"));
        let to = h[0].written(Some(256)).unwrap();
        let num = |n: &str| Some(Val::Num(n.into()));
        assert_eq!((yaml(&to, VSS_DISTANCES[0]), yaml(&to, VSS_DISTANCES[1]), yaml(&to, VSS_DISTANCES[2])), (num("256"), num("256"), num("64")));
        assert!(to.contains("\"minecraft:overworld\": 256 # Overworld\n"));
        assert_eq!(h[0].values(&c.far), [None, Some(64), Some(128), Some(218), Some(256), Some(512), Some(1024)]);
        // The store: a limit, or off.
        let cap = h[1].written(Some(2048)).unwrap();
        assert_eq!((yaml(&cap, STORE_CAP), yaml(&cap, STORE_ON)), (num("2048"), Some(Val::Bool(true))));
        assert_eq!(yaml(&h[1].written(None).unwrap(), STORE_ON), Some(Val::Bool(false)));
        assert_eq!(h[1].values(&c.far).last(), Some(&None), "off comes last");
        // Voxygen's radius, in its JSON.
        let r = h[2].written(Some(64)).unwrap();
        assert_eq!((json(&r, &["radius"]), json(&r, &["enabled"])), (num("64"), Some(Val::Bool(true))));
        assert_eq!(json(&h[2].written(None).unwrap(), &["enabled"]), Some(Val::Bool(false)));
        assert!(hints(&root, &c, &|_| false, 1000).is_empty(), "the mods are gone: nothing to set");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_file(root.with_extension("tsv"));
    }
}
