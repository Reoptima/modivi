//! How the mods differ from those of the last game that went well, as its log lists them (`crash::last_good`).

use super::crash;
use super::model::{Item, Kind, Report, loader_title};
use std::path::{Path, PathBuf};

/// The last game that went well.
pub(crate) struct Then {
    pub when: String,
    mods: Vec<(String, String)>, // ids with versions; NeoForge and Forge: files alone
    files: bool,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Now {
    Other(PathBuf, String), // here in another version
    Off(PathBuf),           // switched off since
    Gone,
    New(PathBuf, String), // here, but not then
    Game(String),         // not a mod: Minecraft, the loader or Java, in this version now
}

#[derive(Debug, PartialEq)]
pub(crate) struct Differs {
    pub id: String,  // the mod's; where only the files are known, the file's name for one that is gone
    pub was: String, // the version then; empty: the log does not tell
    pub now: Now,
}

impl Differs {
    pub fn line(&self) -> String {
        let Differs { id, was, now } = self;
        let named = format!("{id} {was}");
        let named = named.trim_end();
        match now {
            Now::Other(_, v) | Now::Game(v) => format!("{id}: {was} then, {v} now"),
            Now::Off(_) => format!("{named}: on then, switched off now"),
            Now::Gone => format!("{named}: there then, gone now"),
            Now::New(_, v) => format!("{id} {v}: not there then, on now"),
        }
    }
}

impl Then {
    /// None: no such game is in the logs.
    pub fn read(root: &Path) -> Option<Then> {
        let (when, mods) = crash::last_good(root)?;
        Some(Then::of(when, mods))
    }

    fn of(when: String, mods: Vec<(String, String)>) -> Then {
        Then { when, files: mods.iter().all(|(id, _)| id.ends_with(".jar")), mods }
    }

    /// Whether what it tells is of the game as it is now: the same Minecraft. A log with the files alone does not say, so
    /// there it is by whether most of the mods are the same.
    pub fn same_game(&self, r: &Report) -> bool {
        if !self.files {
            return !self.differs(r).iter().any(|d| d.id == "minecraft");
        }
        let on = || mods(r).filter(|it| it.enabled);
        on().filter(|it| self.mods.iter().any(|(id, _)| self.is(it, id))).count() * 2 > on().count()
    }

    fn is(&self, it: &Item, id: &str) -> bool {
        if self.files { it.file.trim_end_matches(".disabled").eq_ignore_ascii_case(id) } else { it.local.id == id }
    }

    pub fn differs(&self, r: &Report) -> Vec<Differs> {
        let of = |on: bool, id: &str| mods(r).find(|it| it.enabled == on && self.is(it, id));
        let mut out = Vec::new();
        for (id, was) in &self.mods {
            let now = match id.as_str() {
                "minecraft" => other(&r.profile.mc, was).map(Now::Game),
                "fabricloader" | "quilt_loader" => other(&r.profile.loader_ver, was).map(Now::Game),
                "java" => r.java.and_then(|v| other(&v.to_string(), was)).map(Now::Game),
                _ => match (of(true, id), of(false, id)) {
                    (Some(it), _) if self.files || it.local.version == *was => None,
                    (Some(it), _) => Some(Now::Other(it.path.clone(), it.local.version.clone())),
                    (_, Some(it)) => Some(Now::Off(it.path.clone())),
                    // A part of another mod is not listed by itself here.
                    _ if !self.files && mods(r).any(|it| it.local.provides.iter().any(|(x, _)| x == id)) => None,
                    _ => Some(Now::Gone),
                },
            };
            let id = match id.as_str() {
                "fabricloader" | "quilt_loader" => loader_title(&r.profile.loader),
                _ => id.clone(),
            };
            out.extend(now.map(|now| Differs { id, was: was.clone(), now }));
        }
        let new = mods(r).filter(|it| it.enabled && !it.local.id.is_empty() && !self.mods.iter().any(|(id, _)| self.is(it, id)));
        out.extend(new.map(|it| Differs { id: it.id(), was: String::new(), now: Now::New(it.path.clone(), it.local.version.clone()) }));
        out
    }
}

fn mods(r: &Report) -> impl Iterator<Item = &Item> {
    r.items.iter().filter(|it| it.kind == Kind::Mod)
}

/// The version there is now, if it is another one than `was`. A snapshot has other names in a log.
fn other(now: &str, was: &str) -> Option<String> {
    let plain = |v: &str| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    (now != was && plain(now) && plain(was)).then(|| now.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{fabric_game, fabric_mod};

    #[test]
    fn what_differs_from_the_game_that_went_well() {
        let made = |id: &str, v: &str| fabric_mod(&format!("{id}.jar"), id, v, &[], &[]);
        let mut r = Report { profile: fabric_game(), java: Some(25), items: vec![made("same", "1"), made("moved", "2"), made("off", "1"), made("new", "3"), made("whole", "1")], ..Default::default() };
        r.items[2].enabled = false;
        r.items[4].local.provides.push(("part".into(), "9".into()));
        let list = |mc: &str, all: &[(&str, &str)]| -> Vec<(String, String)> { [("minecraft", mc), ("java", "25")].iter().chain(all).map(|(id, v)| (id.to_string(), v.to_string())).collect() };
        let mc = r.profile.mc.clone();
        let then = Then::of("10:00".into(), list(&mc, &[("same", "1"), ("moved", "1"), ("off", "1"), ("gone", "4"), ("whole", "1"), ("part", "9"), ("fabricloader", "0.1")]));
        let lines: Vec<String> = then.differs(&r).iter().map(Differs::line).collect();
        assert_eq!(lines, ["moved: 1 then, 2 now".into(), "off 1: on then, switched off now".into(), "gone 4: there then, gone now".into(), format!("Fabric Loader: 0.1 then, {} now", r.profile.loader_ver), "new 3: not there then, on now".into()]);
        assert!(then.same_game(&r));
        assert!(!Then::of(String::new(), list("1.2.3", &[("same", "1")])).same_game(&r), "another Minecraft");
        // Forge's log has the files alone.
        let files = |all: &[&str]| Then::of(String::new(), all.iter().map(|f| (f.to_string(), String::new())).collect());
        let then = files(&["same.jar", "moved.jar", "off.jar", "gone-4.jar", "whole.jar"]);
        assert_eq!(then.differs(&r).iter().map(Differs::line).collect::<Vec<_>>(), ["off.jar: on then, switched off now", "gone-4.jar: there then, gone now", "new 3: not there then, on now"]);
        assert!(then.same_game(&r) && !files(&["same.jar", "x.jar"]).same_game(&r), "of another game's mods");
    }
}
