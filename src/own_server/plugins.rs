//! The plugins of a Paper, Spigot or Purpur server (`plugins/*.jar`): what each says of itself in `plugin.yml` or
//! `paper-plugin.yml` (PaperMC's documentation: «plugin.yml», «Paper plugins»), what is wrong with them, and their
//! versions on Modrinth for the server's own platform. Paper and Spigot load only `*.jar` right in `plugins/`, so a
//! plugin is switched off as a mod is, by ".disabled" after its name.

use crate::game::config::{self, Format, Val, top_list};
use crate::game::model::{Config, Dep, Issue, Item, Kind, Level, Local, Profile, Report};
use crate::game::version::{allows, cmp_ver};
use crate::apply::Fix;
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Seek};
use std::path::Path;

/// Modrinth's loaders whose plugins run on a platform: its own and those it is made on. Never a proxy's: Modrinth
/// answers with a version for any loader asked, and a Velocity build is another file.
pub fn loaders(platform: &str) -> &'static [&'static str] {
    match platform {
        "purpur" => &["purpur", "paper", "spigot", "bukkit"],
        "paper" => &["paper", "spigot", "bukkit"],
        "spigot" => &["spigot", "bukkit"],
        _ => &[],
    }
}

/// Whether a platform runs plugins (`Profile::loader` of such a server).
pub fn platform(loader: &str) -> bool {
    !loaders(loader).is_empty()
}

/// Is this archive a plugin: it has a plugin's own file.
pub(crate) fn is_plugin<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> bool {
    zip.index_for_name("plugin.yml").is_some() || zip.index_for_name("paper-plugin.yml").is_some()
}

/// What a plugin's jar says of itself. `paper-plugin.yml` wins over `plugin.yml`, as Paper reads them. The platform it
/// is for goes in `loaders` ("paper" for a Paper plugin, else "bukkit"), the `api-version` as a need of the game
/// ("minecraft" at that version or newer).
pub(crate) fn meta<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, l: &mut Local) -> Result<(), String> {
    let (bytes, paper) = match crate::game::jar::entry(zip, "paper-plugin.yml") {
        Some(b) => (b, true),
        None => match crate::game::jar::entry(zip, "plugin.yml") {
            Some(b) => (b, false),
            None => {
                let mut probe = Local::default();
                crate::game::jar::read_mod(zip, &mut probe, 0, u64::MAX, "");
                return Err(if probe.loaders.is_empty() { t!("own_server-not-plugin") } else { t!("own_server-plugin-is-mod") });
            }
        },
    };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let settings = config::parse(Format::Yaml, &text).map_err(|_| t!("own_server-plugin-broken"))?;
    let get = |k: &[&str]| match config::value(&settings, k) {
        Some(Val::Text(s) | Val::Num(s)) => Some(s.clone()),
        Some(Val::Bool(b)) => Some(b.to_string()),
        None => None,
    };
    let name = get(&["name"]).filter(|n| !n.trim().is_empty()).ok_or_else(|| t!("own_server-plugin-broken"))?;
    l.version = get(&["version"]).unwrap_or_default();
    l.description = get(&["description"]).unwrap_or_default();
    l.authors = top_list(&text, "authors");
    l.authors.extend(get(&["author"]));
    l.loaders = vec![if paper { "paper" } else { "bukkit" }.into()];
    if let Some(api) = get(&["api-version"]) {
        l.depends.push(Dep { id: "minecraft".into(), any: vec![format!(">={api}")] });
    }
    let dep = |id: &str| Dep { id: id.to_string(), any: Vec::new() };
    if paper {
        // dependencies: server: <Name>: { load, required, join-classpath }; required unless it says false.
        let mut names: Vec<(String, bool)> = Vec::new();
        for e in settings.iter().filter(|e| e.path.len() >= 3 && e.path[0] == "dependencies" && e.path[1] == "server") {
            let soft = e.path.get(3).is_some_and(|k| k == "required") && e.val == Val::Bool(false);
            match names.iter_mut().find(|(n, _)| *n == e.path[2]) {
                Some(n) => n.1 |= soft,
                None => names.push((e.path[2].clone(), soft)),
            }
        }
        for (n, soft) in names {
            if soft { l.optional.push(n) } else { l.depends.push(dep(&n)) }
        }
    } else {
        l.depends.extend(top_list(&text, "depend").iter().map(|n| dep(n)));
        l.optional.extend(top_list(&text, "softdepend"));
    }
    l.provides = std::iter::once(name.clone()).chain(top_list(&text, "provides")).map(|p| (p, l.version.clone())).collect();
    (l.id, l.name) = (name.clone(), name);
    Ok(())
}

/// The plugins in `plugins/`, switched on (`*.jar`) and off (`*.jar.disabled`), each read.
pub fn read(root: &Path) -> Vec<Item> {
    let mut items: Vec<Item> = fs::read_dir(root.join("plugins"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let (path, file) = (e.path(), e.file_name().to_string_lossy().into_owned());
            let enabled = file.ends_with(".jar");
            (path.is_file() && (enabled || file.ends_with(".jar.disabled"))).then_some(Item { kind: Kind::Plugin, path, file, enabled, ..Default::default() })
        })
        .collect();
    crate::game::scan::read_all(&mut items, &HashMap::new(), "");
    items.sort_by_cached_key(|it| it.name().to_lowercase());
    items
}

/// Reads a plugin server's folder, and again after asking Modrinth: each report goes to `send` (`done` the second).
pub fn full_scan(root: &Path, p: &Profile, mut send: impl FnMut(Report, bool)) {
    let mut r = Report { profile: p.clone(), items: read(root), channel: crate::game::prefs::load_channel(root), ..Default::default() };
    r.configs = configs(root, &r.items);
    r.issues = check(&r);
    send(r.clone(), false);
    r.online = Some(crate::net::modrinth::lookup(&mut r.items, p, &r.channel).err().unwrap_or_default());
    if r.online.as_deref() == Some("") {
        crate::net::modrinth::remember(root, &r.items);
    } else {
        r.remembered = crate::net::modrinth::recall(root, &mut r.items);
    }
    r.issues = check(&r);
    send(r, true);
}

/// What is wrong with a server's plugins, each with its button: a file that is no plugin (or a mod), two copies of
/// one plugin, a plugin another needs and that is not there, a plugin for a newer game than the server's, a Paper
/// plugin on Spigot.
pub fn check(r: &Report) -> Vec<Issue> {
    let mut out = Vec::new();
    let mut add = |level, text, fix: Option<(String, Fix)>| out.push(Issue { cause: None, level, text, fix, link: None, site: None, off: false });
    let remove = |it: &Item| Some((t!("scan-fix-remove"), Fix::Backup(it.path.clone())));
    let on: Vec<&Item> = r.items.iter().filter(|it| it.kind == Kind::Plugin && it.enabled).collect();
    let incomplete = on.iter().any(|it| it.local.busy);
    for it in on.iter().filter(|it| it.local.busy) {
        add(Level::Warn, t!("scan-unread", file = &it.file), None);
    }
    for it in on.iter().filter(|it| !it.local.problem.is_empty()) {
        add(Level::Warn, t!("own_server-plugin-bad", file = &it.file, why = &it.local.problem), remove(it));
    }
    let good: Vec<&Item> = on.iter().copied().filter(|it| !it.local.busy && it.local.problem.is_empty()).collect();
    // Two copies: the server loads one of them; the older goes.
    let mut by_name: HashMap<String, Vec<&Item>> = HashMap::new();
    for it in &good {
        by_name.entry(it.local.id.to_lowercase()).or_default().push(it);
    }
    for list in by_name.values_mut().filter(|l| l.len() > 1) {
        list.sort_by(|a, b| cmp_ver(&b.local.version, &a.local.version));
        for old in &list[1..] {
            add(Level::Error, t!("own_server-plugin-twice", name = old.name()), remove(old));
        }
    }
    let provided: Vec<String> = good.iter().flat_map(|it| it.local.provides.iter().map(|(p, _)| p.to_lowercase())).collect();
    let (mc, platform) = (&r.profile.mc, r.profile.loader.as_str());
    for it in &good {
        for d in &it.local.depends {
            if d.id == "minecraft" {
                // Its api-version: the server refuses a plugin made for a newer game than its own.
                if !mc.is_empty() && allows(d, mc, false) == Some(false) {
                    let api = d.any.first().map_or("", |a| a.trim_start_matches(">="));
                    let fix = it.update.as_ref().map(|u| (t!("scan-fix-update", name = it.name()), Fix::Update { kind: Kind::Plugin, old: it.path.clone(), new: u.clone() }));
                    add(Level::Error, t!("own_server-plugin-newer", name = it.name(), api = api, mc = mc), fix.or_else(|| remove(it)));
                }
            } else if !incomplete && !provided.contains(&d.id.to_lowercase()) {
                add(Level::Error, t!("own_server-plugin-needs", name = it.name(), dep = &d.id), None);
            }
        }
        if platform == "spigot" && it.local.loaders.iter().any(|l| l == "paper") {
            add(Level::Error, t!("own_server-plugin-paper-only", name = it.name()), remove(it));
        }
    }
    out.sort_by(|a, b| (a.level, &a.text).cmp(&(b.level, &b.text)));
    out
}

/// The plugins' own settings: the files a settings view reads right in each one's folder (`plugins/<name>/`, the
/// folder Bukkit gives a plugin by its name), each owned by its plugin.
fn configs(root: &Path, items: &[Item]) -> Vec<Config> {
    let mut out = Vec::new();
    // A folder is one plugin's: of two copies, the one switched on.
    let mut order: Vec<usize> = (0..items.len()).filter(|&i| !items[i].local.id.is_empty()).collect();
    order.sort_by_key(|&i| !items[i].enabled);
    let mut seen = std::collections::HashSet::new();
    for i in order.into_iter().filter(|&i| seen.insert(items[i].local.id.to_lowercase())) {
        let dir = root.join("plugins").join(&items[i].local.id);
        let mut files: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && config::format_of(p).is_some()).collect();
        files.sort();
        for path in files {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            out.push(Config { path, rel, owner: Some(i), broken: None, good: None, before: None });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{temp, zip};

    fn report(root: &Path, platform: &str) -> Report {
        let p = Profile { mc: "1.21.1".into(), loader: platform.into(), launcher: crate::game::model::SERVER.into(), ..Default::default() };
        let items = read(root);
        Report { profile: p, items, ..Default::default() }
    }

    /// plugin.yml and paper-plugin.yml as PaperMC documents them, their lists in both YAML ways, an api-version
    /// written as a number, switched-off plugins, and a mod put among the plugins.
    #[test]
    fn reads_plugins_and_tells_what_is_wrong() {
        let root = temp("own-server-plugins");
        let dir = root.join("plugins");
        zip(&dir.join("Essentials.jar"), &[("plugin.yml", "name: Essentials\nversion: 2.21.0\nmain: com.earth2me.essentials.Essentials\napi-version: 1.13\nsoftdepend: [Vault, LuckPerms]\nauthors: [kashike, md678685]\n")]);
        zip(&dir.join("Shop.jar"), &[("plugin.yml", "name: 'Shop'\nversion: 1.0\nmain: a.b.Shop\napi-version: 1.21\ndepend:\n  - Vault\n  - Essentials\n")]);
        zip(&dir.join("Future.jar"), &[("plugin.yml", "name: Future\nversion: 3\nmain: a.F\napi-version: '1.22'\n")]);
        let paper = "name: Maps\nversion: '5.0'\nmain: a.M\napi-version: '1.21'\ndependencies:\n  server:\n    Vault:\n      load: BEFORE\n      required: false\n    Essentials:\n      load: AFTER\n";
        zip(&dir.join("Maps.jar"), &[("paper-plugin.yml", paper), ("plugin.yml", "name: MapsOld\nversion: 1\nmain: a.M\n")]);
        zip(&dir.join("Essentials-old.jar.disabled"), &[("plugin.yml", "name: Essentials\nversion: 2.0\nmain: x\n")]);
        zip(&dir.join("sodium.jar"), &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"sodium","version":"0.6"}"#)]);
        fs::write(dir.join("notes.txt"), "not a plugin").unwrap();
        fs::create_dir_all(dir.join("Essentials")).unwrap();
        fs::write(dir.join("Essentials/config.yml"), "ops-name-color: '4'\n").unwrap();
        fs::write(dir.join("Essentials/kits.jsonc"), "{ /* one a day */ \"daily\": true, }").unwrap();
        fs::write(dir.join("Essentials/motd.txt"), "Hello").unwrap();
        let r = report(&root, "paper");
        let cf = configs(&root, &r.items);
        assert_eq!(cf.iter().map(|c| c.rel.as_str()).collect::<Vec<_>>(), ["plugins/Essentials/config.yml", "plugins/Essentials/kits.jsonc"], "only what a settings view reads");
        assert!(cf.iter().all(|c| r.items[c.owner.unwrap()].file == "Essentials.jar"));
        let names: Vec<(&str, &str, bool)> = r.items.iter().map(|it| (it.name(), it.local.version.as_str(), it.enabled)).collect();
        assert_eq!(names.len(), 6, "{names:?}");
        let shop = r.items.iter().find(|it| it.local.id == "Shop").unwrap();
        assert_eq!(shop.local.depends.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["minecraft", "Vault", "Essentials"]);
        let maps = r.items.iter().find(|it| it.file == "Maps.jar").unwrap();
        assert_eq!((maps.local.id.as_str(), maps.local.loaders[0].as_str()), ("Maps", "paper"), "paper-plugin.yml wins");
        assert_eq!((maps.local.optional.clone(), maps.local.depends.len()), (vec!["Vault".to_string()], 2));
        let ess = r.items.iter().find(|it| it.file == "Essentials.jar").unwrap();
        assert_eq!((ess.local.optional.len(), ess.local.authors.len()), (2, 2));
        let issues: Vec<String> = check(&r).into_iter().map(|i| i.text).collect();
        let has = |what: &str| issues.iter().any(|t| t.contains(what));
        assert!(has("Vault") && has("Shop"), "Shop needs Vault: {issues:?}");
        assert!(has("Future") && has("1.22"), "a plugin for a newer game: {issues:?}");
        assert!(has("sodium.jar"), "a mod among the plugins: {issues:?}");
        assert!(!issues.iter().any(|t| t.contains("Essentials") && t.contains("два")), "a switched-off copy is no copy: {issues:?}");
        // On Spigot a Paper plugin does not load.
        let spigot = report(&root, "spigot");
        assert!(check(&spigot).iter().any(|i| i.text.contains("Maps") && i.text.contains("Paper")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn only_the_platforms_own_loaders() {
        assert_eq!(loaders("paper"), ["paper", "spigot", "bukkit"]);
        assert!(!loaders("purpur").contains(&"velocity") && !loaders("purpur").contains(&"folia"));
        assert!(loaders("fabric").is_empty() && !platform("") && platform("spigot"));
    }
}
