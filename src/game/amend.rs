//! What a game changes in what its mods say of themselves: the rules a pack's author took back in the loader's own
//! settings, Fabric's mods that Sinytra Connector loads on Forge and NeoForge, and the rules of mods packed inside others.

use super::jar::{fabric_deps, quilt_deps};
use super::model::{Dep, Item, Kind, Local, Part, Profile, Report, Rules, runs_on};
use super::scan::read_json;
use super::version::{covers, maven_cmp};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Read once with the mods (`read`), and put on them again whenever a check tries other files (`apply`).
#[derive(Clone, Default, Debug)]
pub struct Amends {
    changes: Vec<Change>,
    aliases: Vec<(String, String)>, // Connector: names of one mod in Forge's build and in Fabric's
}

/// One change to a mod's rules of one kind.
#[derive(Clone, Debug)]
struct Change {
    of: String, // the mod's id
    list: fn(&mut Local) -> &mut Vec<Dep>,
    all: bool,        // its own rules go, whatever they are about
    off: Vec<String>, // its rules about these go
    on: Vec<Dep>,
}

const DEPENDS: fn(&mut Local) -> &mut Vec<Dep> = |l| &mut l.depends;
const BREAKS: fn(&mut Local) -> &mut Vec<Dep> = |l| &mut l.breaks;
const CONFLICTS: fn(&mut Local) -> &mut Vec<Dep> = |l| &mut l.conflicts;
const BOUNDS: fn(&mut Local) -> &mut Vec<Dep> = |l| &mut l.bounds;

pub fn read(root: &Path, p: &Profile) -> Amends {
    let config = root.join("config");
    let forge = matches!(p.loader.as_str(), "forge" | "neoforge");
    // Connector takes Fabric Loader's file as well, for the mods it loads.
    let mut changes = match p.loader.as_str() {
        "fabric" | "forge" | "neoforge" => fabric(&read_json(&config.join("fabric_loader_dependencies.json")).unwrap_or_default()),
        "quilt" => quilt(&read_json(&config.join("quilt-loader-overrides.json")).unwrap_or_default()),
        _ => Vec::new(),
    };
    if p.loader == "neoforge" {
        changes.extend(neoforge(&std::fs::read_to_string(config.join("fml.toml")).unwrap_or_default()));
    }
    let mut aliases = Vec::new();
    if forge {
        let told: Option<Value> = read_json(&config.join("connector.json"));
        // Its own list, which is also what it writes to that file at first.
        let own = serde_json::json!({ "cloth_config": "cloth-config2", "playeranimator": "player-animator" });
        let list = told.as_ref().map_or(&own, |t| &t["globalModAliases"]);
        for (a, b) in list.as_object().into_iter().flatten() {
            let several = b.as_array().map_or(std::slice::from_ref(b), |v| &v[..]);
            aliases.extend(several.iter().filter_map(|b| Some((a.clone(), b.as_str()?.to_string()))));
        }
    }
    Amends { changes, aliases }
}

/// Fabric Loader's `fabric_loader_dependencies.json`: for a mod's kind of rules, "depends" puts others in place of its
/// own, "+depends" adds some, "-depends" takes some away.
fn fabric(j: &Value) -> Vec<Change> {
    let mut out = Vec::new();
    for (of, kinds) in j["overrides"].as_object().into_iter().flatten() {
        for (kind, rules) in kinds.as_object().into_iter().flatten() {
            let list = match kind.trim_start_matches(['+', '-']) {
                "depends" => DEPENDS,
                "breaks" => BREAKS,
                "conflicts" => CONFLICTS,
                _ => continue, // only wishes: they stop nothing
            };
            let (less, more) = (kind.starts_with('-'), kind.starts_with('+'));
            let rules = fabric_deps(rules);
            let (off, on) = if less { (rules.into_iter().map(|d| d.id).collect(), Vec::new()) } else { (Vec::new(), rules) };
            out.push(Change { of: of.clone(), list, all: !less && !more, off, on });
        }
    }
    out
}

/// Quilt Loader's `quilt-loader-overrides.json`: a list of mods, with rules to "add", to "remove" or to "replace" "with"
/// others. One that names its mods by a path or a pattern is left out.
fn quilt(j: &Value) -> Vec<Change> {
    let mut out = Vec::new();
    for o in j["overrides"].as_array().into_iter().flatten() {
        let Some(of) = o["id"].as_str() else { continue };
        for (kind, list) in [("depends", DEPENDS), ("breaks", BREAKS)] {
            for c in o[kind].as_array().map_or(std::slice::from_ref(&o[kind]), |v| &v[..]) {
                let rules = |v: &Value| quilt_deps(&Value::Array(vec![v.clone()])).0;
                let off = ["remove", "replace"].iter().filter_map(|k| c.get(k)).flat_map(rules).map(|d| d.id).collect();
                let on = ["add", "with"].iter().filter_map(|k| c.get(k)).flat_map(rules).collect();
                out.push(Change { of: of.into(), list, all: false, off, on });
            }
        }
    }
    out
}

/// NeoForge's `fml.toml`: `dependencyOverrides.mod = ["-other"]` takes away what the mod says about the other one ("+other"
/// is only about the order they are loaded in).
fn neoforge(text: &str) -> Vec<Change> {
    let t = text.parse::<toml::Table>().unwrap_or_default();
    let mut out = Vec::new();
    for (of, rules) in t.get("dependencyOverrides").and_then(|v| v.as_table()).into_iter().flatten() {
        let rules = rules.as_array().map_or(std::slice::from_ref(rules), |v| &v[..]);
        let off: Vec<String> = rules.iter().filter_map(|r| r.as_str()?.strip_prefix('-')).map(String::from).collect();
        out.extend([DEPENDS, BREAKS, CONFLICTS, BOUNDS].map(|list| Change { of: of.clone(), list, all: false, off: off.clone(), on: Vec::new() }));
    }
    out
}

/// Puts the changes on the report's mods, as the game will see them. What was changed already comes out the same.
pub fn apply(r: &mut Report) {
    let (a, p) = (&r.amends, &r.profile);
    bridge(&mut r.items, p, &a.aliases);
    for it in r.items.iter_mut().filter(|it| it.kind == Kind::Mod && p.accepts(it)) {
        for c in &a.changes {
            if c.of != it.local.id {
                continue;
            }
            let list = (c.list)(&mut it.local);
            list.retain(|d| !c.all && !c.off.contains(&d.id));
            for d in &c.on {
                if !list.iter().any(|x| x.id == d.id && x.any == d.any) {
                    list.push(d.clone());
                }
            }
        }
    }
    packed(&mut r.items, p, &a.changes);
}

/// Forge and NeoForge check the rules of the mods packed inside others as those of any mod, and do not start when one is
/// not met; Fabric and Quilt leave such a mod out. A mod that is here as a file of its own is taken from there. Of one
/// packed in several files the newest is loaded, and of the same version any (`JarSelector` of both takes the first of a
/// `HashSet`), so the rules of all those count: they go to the files they are in, but for those that add nothing.
fn packed(items: &mut [Item], p: &Profile, changes: &[Change]) {
    for it in items.iter_mut() {
        it.packed = Rules::default();
    }
    if !matches!(p.loader.as_str(), "forge" | "neoforge") {
        return;
    }
    let loaded = |it: &Item| it.kind == Kind::Mod && it.enabled && !it.bridged && p.accepts(it) && !p.skips(&it.local);
    let files: Vec<(usize, &Item)> = items.iter().enumerate().filter(|(_, it)| loaded(it)).collect();
    let mut newest: HashMap<&str, Option<&str>> = files.iter().flat_map(|(_, it)| &it.local.parts).map(|part| (part.id.as_str(), Some(part.version.as_str()))).collect();
    for (it, (id, v)) in files.iter().flat_map(|(_, it)| it.local.provides.iter().map(move |x| (it, x))) {
        let Some(best) = newest.get_mut(id.as_str()) else { continue };
        if it.local.id == *id {
            *best = None;
        } else if best.is_some_and(|b| b != v && maven_cmp(v, b).is_gt()) {
            *best = Some(v);
        }
    }
    let taken = |part: &Part| newest[part.id.as_str()].is_some_and(|v| v == part.version || maven_cmp(v, &part.version).is_eq());
    let mut all: Vec<(usize, Rules)> = Vec::new();
    for &(i, it) in files.iter().filter(|(_, it)| !it.local.parts.is_empty()) {
        let mut rules = Rules::default();
        for part in it.local.parts.iter().filter(|part| taken(part)) {
            let taken_back = |d: &Dep| changes.iter().any(|c| c.of == part.id && c.off.contains(&d.id));
            let (own, more) = (&it.local, &part.rules);
            // Of what it needs the narrowest rules count, of what it does not work with the widest.
            let narrow = |a: &Dep, b: &Dep| covers(a, b);
            let wide = |a: &Dep, b: &Dep| covers(b, a);
            join(&mut rules.depends, &own.depends, more.depends.iter().filter(|d| !taken_back(d)), narrow);
            join(&mut rules.bounds, &own.bounds, more.bounds.iter().filter(|d| !taken_back(d)), narrow);
            join(&mut rules.breaks, &own.breaks, more.breaks.iter().filter(|d| !taken_back(d)), wide);
            join(&mut rules.conflicts, &own.conflicts, more.conflicts.iter().filter(|d| !taken_back(d)), wide);
        }
        all.push((i, rules));
    }
    for (i, rules) in all {
        items[i].packed = rules;
    }
}

/// Adds to `list` those of `more` that say something beyond it and the file's `own`. `idle(a, b)`: with `b` there, `a`
/// adds nothing.
fn join<'a>(list: &mut Vec<Dep>, own: &[Dep], more: impl Iterator<Item = &'a Dep>, idle: impl Fn(&Dep, &Dep) -> bool) {
    for d in more {
        if !own.iter().chain(&*list).any(|x| x.id == d.id && idle(d, x)) {
            list.retain(|x| x.id != d.id || !idle(x, d));
            list.push(d.clone());
        }
    }
}

/// Sinytra Connector loads Fabric's mods on Forge and NeoForge, but not one that is here in the game's own build too. It
/// writes «_» for «-» in their ids, as there is no «-» in Forge's, puts its own Fabric API in place of Fabric's, and has
/// no Fabric Loader to ask for.
fn bridge(items: &mut [Item], p: &Profile, aliases: &[(String, String)]) {
    let forge = matches!(p.loader.as_str(), "forge" | "neoforge");
    let own = |it: &Item| it.kind == Kind::Mod && it.enabled && it.local.loaders.iter().any(|l| runs_on(l, &p.loader));
    let mut here: HashSet<String> = items.iter().filter(|it| forge && own(it)).flat_map(|it| &it.local.provides).map(|(id, _)| id.clone()).collect();
    let connector = ["connector", "connectormod"].iter().any(|id| here.contains(*id));
    let plain = |id: &str| if id == "fabric" { "fabric_api".into() } else { id.replace('-', "_") };
    for it in items.iter_mut() {
        it.bridged = connector && it.kind == Kind::Mod && it.enabled && !own(it) && it.local.loaders.iter().any(|l| l == "fabric") && !here.contains(&plain(&it.local.id));
    }
    for it in items.iter_mut().filter(|it| it.bridged) {
        let more: Vec<_> = it.local.provides.iter().map(|(id, v)| (plain(id), v.clone())).filter(|x| !it.local.provides.contains(x)).collect();
        it.local.provides.extend(more);
        here.extend(it.local.provides.iter().map(|(id, _)| id.clone()));
    }
    // The name something here has for it, and whether that is another build, which numbers its versions its own way.
    let known = |id: &str| -> (String, bool) {
        let other = aliases.iter().find_map(|(a, b)| if a == id || *a == plain(id) { Some(b) } else if b == id { Some(a) } else { None });
        let name = [id.to_string(), plain(id)].into_iter().chain(other.cloned()).find(|n| here.contains(n));
        (name.unwrap_or_else(|| id.into()), other.is_some())
    };
    for it in items.iter_mut().filter(|it| it.bridged) {
        let l = &mut it.local;
        for (list, breaks) in [(&mut l.depends, false), (&mut l.conflicts, true), (&mut l.breaks, true)] {
            list.retain_mut(|d| {
                let (id, other) = known(&d.id);
                d.id = id;
                if other {
                    d.any.clear();
                }
                d.id != "fabricloader" && !(other && breaks)
            });
        }
        for id in &mut l.optional {
            *id = known(id).0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::checks::{after_update, check};
    use crate::game::model::{Cause, Issue};
    use crate::game::scan::{relations, scan_local};
    use crate::testkit::{temp, zip};
    use std::collections::HashMap;

    fn game(loader: &str, mc: &str) -> Profile {
        Profile { mc: mc.into(), loader: loader.into(), loader_ver: "21.1.200".into(), ..Default::default() }
    }

    fn look(root: &Path, p: &Profile) -> (Report, Vec<Issue>) {
        let mut r = scan_local(root, p);
        relations(&mut r);
        let issues = check(&r, &HashMap::new()).0;
        (r, issues.into_iter().filter(Issue::warns).collect())
    }

    fn mods(root: &Path, files: &[(&str, &[(&str, &str)])]) {
        for (name, inside) in files {
            zip(&root.join("mods").join(name), inside);
        }
    }

    fn setting(root: &Path, file: &str, text: &str) {
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(root.join("config").join(file), text).unwrap();
    }

    /// A pack's author may take a mod's rule back in Fabric Loader's own file: that mod is not asked for, nor told to
    /// clash. What the file adds is asked for.
    #[test]
    fn a_pack_may_take_back_fabric_rules() {
        let root = temp("amend-fabric");
        let a = r#"{"id":"a","version":"1","depends":{"gone":"*","lib":">=9","other":"*"},"breaks":{"b":"*"},"conflicts":{"b":"*"}}"#;
        mods(&root, &[("a.jar", &[("fabric.mod.json", a)]), ("b.jar", &[("fabric.mod.json", r#"{"id":"b","version":"1","provides":["lib"]}"#)])]);
        let p = game("fabric", "1.21.1");
        assert_eq!(look(&root, &p).1.len(), 5);
        let file = r#"{"version":1,"overrides":{"a":{"-depends":{"gone":"IGNORED","lib":""},"breaks":{},"-conflicts":{"b":"*"},"+depends":{"b":["1","2"]}},"b":{"+depends":{"new":">=2"},"recommends":{}}}}"#;
        setting(&root, "fabric_loader_dependencies.json", file);
        let (r, issues) = look(&root, &p);
        let left: Vec<_> = issues.iter().map(|i| i.cause.clone()).collect();
        assert_eq!(left.len(), 2, "{issues:?}");
        for id in ["other", "new"] {
            assert!(left.iter().any(|c| matches!(c, Some(Cause::Missing(_, x)) if x == id)), "{id}: {left:?}");
        }
        // A new version of the mod says the same again, and the pack still takes it back.
        let other = temp("amend-fabric-new");
        mods(&other, &[("a.jar", &[("fabric.mod.json", &a.replace(r#""version":"1""#, r#""version":"2""#))])]);
        let new = scan_local(&other, &p).items[0].local.clone();
        assert_eq!((new.version.as_str(), new.depends.len()), ("2", 3));
        let path = r.items.iter().find(|it| it.local.id == "a").unwrap().path.clone();
        assert!(after_update(&Report { issues, ..r }, &[(path, new)]).is_empty());
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(other);
    }

    /// The same in Quilt's file and in NeoForge's settings.
    #[test]
    fn a_pack_may_take_back_quilt_and_neoforge_rules() {
        let root = temp("amend-quilt");
        let a = r#"{"quilt_loader":{"id":"a","version":"1","depends":[{"id":"gone","versions":"*"},{"id":"b","versions":">=9"}]}}"#;
        mods(&root, &[("a.jar", &[("quilt.mod.json", a)]), ("b.jar", &[("quilt.mod.json", r#"{"quilt_loader":{"id":"b","version":"1.0"}}"#)])]);
        assert_eq!(look(&root, &game("quilt", "1.20.1")).1.len(), 2);
        let file = r#"{"schema_version":1,"overrides":[{"id":"a","depends":[{"remove":{"id":"gone"}},{"replace":{"id":"b","versions":">=9"},"with":{"id":"b","versions":">=1"}}]}]}"#;
        setting(&root, "quilt-loader-overrides.json", file);
        assert_eq!(look(&root, &game("quilt", "1.20.1")).1.len(), 0);

        let _ = std::fs::remove_dir_all(&root);
        let root = temp("amend-neoforge");
        let toml = "[[mods]]\nmodId=\"a\"\nversion=\"1\"\n[[dependencies.a]]\nmodId=\"gone\"\nversionRange=\"[1,)\"\n[[dependencies.a]]\nmodId=\"b\"\ntype=\"incompatible\"\nversionRange=\"\"\n[[dependencies.a]]\nmodId=\"left\"\n";
        mods(&root, &[("a.jar", &[("META-INF/neoforge.mods.toml", toml)]), ("b.jar", &[("META-INF/neoforge.mods.toml", "[[mods]]\nmodId=\"b\"\nversion=\"1\"\n")])]);
        let more = "[[mods]]\nmodId=\"c\"\nversion=\"1\"\n[[dependencies.c]]\nmodId=\"b\"\ntype=\"optional\"\nversionRange=\"[2,)\"\n";
        mods(&root, &[("c.jar", &[("META-INF/neoforge.mods.toml", more)])]);
        assert_eq!(look(&root, &game("neoforge", "1.21.1")).1.len(), 4);
        setting(&root, "fml.toml", "[dependencyOverrides]\na = [\"-gone\", \"-b\", \"+left\"]\nc = \"-b\"\n");
        let left = look(&root, &game("neoforge", "1.21.1")).1;
        assert!(matches!(&left[..], [Issue { cause: Some(Cause::Missing(_, id)), .. }] if id == "left"), "{left:?}");
        let _ = std::fs::remove_dir_all(root);
    }

    /// NeoForge's mod `id` with these rules (whom about, what kind, which versions), and with others packed inside.
    fn neo(id: &str, version: &str, rules: &[(&str, &str, &str)], parts: &[(&str, &[u8])]) -> Vec<u8> {
        let mut toml = format!("[[mods]]\nmodId=\"{id}\"\ndisplayName=\"{id}\"\nversion=\"{version}\"\n");
        for (of, kind, range) in rules {
            toml += &format!("[[dependencies.{id}]]\nmodId=\"{of}\"\ntype=\"{kind}\"\nversionRange=\"{range}\"\n");
        }
        let list = serde_json::json!({ "jars": parts.iter().map(|(path, _)| serde_json::json!({ "path": path })).collect::<Vec<_>>() }).to_string();
        let mut files: Vec<(&str, &[u8])> = vec![("META-INF/neoforge.mods.toml", toml.as_bytes()), ("META-INF/jarjar/metadata.json", list.as_bytes())];
        files.extend(parts);
        crate::testkit::jar(&files)
    }

    /// Forgified Fabric API 0.116.15+2.3.6 itself takes NeoForge from 21.1.169, the 44 modules inside from 21.1.262: on
    /// 21.1.176 the game does not start. That is one problem of the file, and an update to it brings it. Of a module
    /// that another file has newer, the old rules do not count; of the same version, both do.
    #[test]
    fn mods_packed_inside_have_rules_too() {
        let root = temp("amend-packed");
        let put = |file: &str, bytes: &[u8]| {
            std::fs::create_dir_all(root.join("mods")).unwrap();
            std::fs::write(root.join("mods").join(file), bytes).unwrap();
        };
        let mut p = game("neoforge", "1.21.1");
        p.loader_ver = "21.1.176".into();
        put("api.jar", &neo("api", "0.116.7+2.2.4", &[("neoforge", "required", "[21.1.115,)")], &[]));
        let (was, issues) = look(&root, &p);
        assert!(issues.is_empty(), "{issues:?}");

        let on = |range: &'static str| [("neoforge", "required", range), ("minecraft", "required", "[1.21,1.21.1)")];
        let base = neo("base", "0.4.42", &on("[21.1.219,)"), &[]);
        let parts: Vec<(String, Vec<u8>)> = (0..43).map(|n| (format!("part{n}.jar"), neo(&format!("part{n}"), "1.0", &on("[21.1.262,)"), &[]))).collect();
        let inside: Vec<(&str, &[u8])> = parts.iter().map(|(n, b)| (n.as_str(), &b[..])).chain([("base.jar", &base[..])]).collect();
        put("api.jar", &neo("api", "0.116.15+2.3.6", &on("[21.1.169,)"), &inside));
        let one = |p: &Profile| {
            let (r, issues) = look(&root, p);
            let [issue] = &issues[..] else { panic!("{issues:?}") };
            (r, issue.clone())
        };
        let (r, issue) = one(&p);
        assert_eq!(issue.cause, Some(Cause::Version(0, "neoforge".into())));
        assert!(["api", "[21.1.262,)", "21.1.176"].iter().all(|w| issue.text.contains(w)), "{}", issue.text);
        assert_eq!(after_update(&was, &[(r.items[0].path.clone(), r.items[0].local.clone())]).len(), 1);
        let newer = Profile { loader_ver: "21.1.262".into(), ..p.clone() };
        assert!(look(&root, &newer).1.is_empty());

        // Every module is in another file too, newer and content with less: its own file has no trouble then.
        let light: Vec<(String, Vec<u8>)> = (0..43).map(|n| (format!("part{n}.jar"), neo(&format!("part{n}"), "1.1", &on("[21.1.1,)"), &[]))).collect();
        let inside: Vec<(&str, &[u8])> = light.iter().map(|(n, b)| (n.as_str(), &b[..])).collect();
        put("other.jar", &neo("other", "1", &[], &inside));
        put("0.jar", &neo("zero", "1", &[], &[("base.jar", &neo("base", "0.4.42", &on("[21.1.57,)"), &[]))]));
        assert!(one(&p).1.text.contains("[21.1.219,)"), "any of the two may be the one loaded");
        put("base.jar", &neo("base", "0.4.41", &[], &[]));
        assert!(look(&root, &p).1.is_empty(), "a file of its own comes first");
        let _ = std::fs::remove_dir_all(root);
    }

    /// Rules about one mod of which neither takes all that the other does: each must be met. What a mod inside may do
    /// without and what it does not work with counts too, and a pack takes such a rule back by that mod's id.
    #[test]
    fn rules_inside_that_do_not_cover_each_other() {
        let root = temp("amend-packed-kinds");
        let put = |file: &str, bytes: &[u8]| {
            std::fs::create_dir_all(root.join("mods")).unwrap();
            std::fs::write(root.join("mods").join(file), bytes).unwrap();
        };
        let p = game("neoforge", "1.21.1");
        let in1 = neo("in1", "1", &[("lib", "required", "[1,3)"), ("bad", "incompatible", "[1,2)"), ("may", "optional", "[2,)")], &[]);
        let in2 = neo("in2", "1", &[("lib", "required", "[2,4)"), ("bad", "incompatible", ""), ("in1", "required", "[1,)"), ("top", "required", "[1,)")], &[]);
        put("top.jar", &neo("top", "1", &[("lib", "required", "")], &[("1.jar", &in1), ("2.jar", &in2)]));
        for (lib, problems) in [("1.5", 1), ("2.5", 0), ("3.5", 1), ("5", 1)] {
            let file = format!("lib-{lib}.jar"); // a name of its own: the cache knows a file by its size and time
            put(&file, &neo("lib", lib, &[], &[]));
            let issues = look(&root, &p).1;
            std::fs::remove_file(root.join("mods").join(file)).unwrap();
            assert_eq!(issues.len(), problems, "{lib}: {issues:?}");
        }
        put("may.jar", &neo("may", "1", &[], &[]));
        put("bad.jar", &neo("bad", "1.5", &[], &[]));
        let causes = || -> Vec<String> {
            let mut all: Vec<_> = look(&root, &p).1.iter().map(|i| match &i.cause {
                Some(Cause::Missing(_, id) | Cause::Version(_, id) | Cause::Pair(_, _, _, id)) => id.clone(),
                c => format!("{c:?}"),
            }).collect();
            all.sort();
            all
        };
        assert_eq!(causes(), ["bad", "lib", "may"]);
        setting(&root, "fml.toml", "[dependencyOverrides]\nin1 = [\"-may\", \"-bad\"]\nin2 = [\"-bad\"]\n");
        assert_eq!(causes(), ["lib"]);
        let _ = std::fs::remove_dir_all(root);
    }

    /// With Sinytra Connector a Fabric mod runs on NeoForge: no word that it is for another loader, and what it needs is
    /// looked for under the names Forge's builds have. Without Connector it does not run.
    #[test]
    fn connector_runs_fabric_mods() {
        let root = temp("amend-connector");
        let toml = |id: &str, ver: &str| format!("[[mods]]\nmodId=\"{id}\"\nversion=\"{ver}\"\n");
        let mine = r#"{"id":"my-mod","version":"1","depends":{"fabricloader":">=0.99","minecraft":"1.21.1","fabric-api":"*","cloth-config2":">=99","some-lib":">=2","lost":"*"},"breaks":{"cloth-config":"*"}}"#;
        mods(&root, &[
            ("my.jar", &[("fabric.mod.json", mine)]),
            ("api.jar", &[("META-INF/neoforge.mods.toml", &toml("fabric_api", "0.116"))]),
            ("cloth.jar", &[("META-INF/neoforge.mods.toml", &toml("cloth_config", "15"))]),
            ("lib.jar", &[("META-INF/neoforge.mods.toml", &toml("some_lib", "2.1"))]),
            ("needs.jar", &[("META-INF/neoforge.mods.toml", &(toml("needs", "1") + "[[dependencies.needs]]\nmodId=\"my_mod\"\nversionRange=\"[1,)\"\n"))]),
            // Here for NeoForge too: Connector leaves this one out.
            ("lib-fabric.jar", &[("fabric.mod.json", r#"{"id":"some-lib","version":"3"}"#)]),
        ]);
        let p = game("neoforge", "1.21.1");
        let files = |issues: &[Issue]| issues.iter().filter(|i| matches!(i.cause, Some(Cause::Unfit(..)))).count();
        let (_, issues) = look(&root, &p);
        assert_eq!((files(&issues), issues.len()), (2, 3), "without it: {issues:?}");
        zip(&root.join("mods/connector.jar"), &[("META-INF/neoforge.mods.toml", &toml("connector", "2.0"))]);
        let (r, issues) = look(&root, &p);
        assert_eq!(files(&issues), 1, "{issues:?}");
        assert!(matches!(&issues[..], [_, Issue { cause: Some(Cause::Missing(_, id)), .. }] | [Issue { cause: Some(Cause::Missing(_, id)), .. }, _] if id == "lost"), "{issues:?}");
        let at = |file: &str| r.items.iter().position(|it| it.file == file).unwrap();
        assert_eq!(r.requires[at("my.jar")].len(), 3, "{:?}", r.items[at("my.jar")].local.depends);
        assert_eq!(r.requires[at("needs.jar")], [at("my.jar")]);
        assert_eq!(r.items[at("my.jar")].local.loaders, ["fabric"], "the file is still what it is");
        let _ = std::fs::remove_dir_all(root);
    }
}
