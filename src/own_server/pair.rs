//! A server's mods held against the player's own game: which both have and how they differ, which only one side
//! needs, and the plans that make the server as the game is («Сделать как у меня») or bring the server's mods into
//! the game («Взять себе»). Nothing here touches a file: a plan is `Fix`es, run as every other change is.

use crate::apply::Fix;
use crate::game::model::{Choice, Item, Kind, Report, client_only, server_only};
use crate::game::version::cmp_ver;
use std::collections::HashMap;
use std::path::Path;

/// Does the other side need this mod? `of_game`: it is the player's, and the question is whether a server needs it;
/// else it is the server's, and the question is whether the game does. None: nobody can say — Modrinth does not
/// know it, and the mod does not say.
pub fn needed(it: &Item, of_game: bool) -> Option<bool> {
    let (wrong, own, side) = match of_game {
        true => (client_only(it), it.local.env == "server", it.project.as_ref().map(|p| p.server.as_str())),
        false => (server_only(it), it.local.env == "client", it.project.as_ref().map(|p| p.client.as_str())),
    };
    if wrong {
        return Some(false);
    }
    match side {
        Some("required") => Some(true),
        Some("optional" | "unsupported") => Some(false),
        _ if own => Some(true), // a mod for the other side only, kept on this one: it is meant for there
        _ => None,
    }
}

/// The comparison, by the items of each report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pair {
    pub same: Vec<(usize, usize)>,  // (the game's, the server's): the very same version
    pub other: Vec<(usize, usize)>, // in other versions
    pub not_on_server: Vec<usize>,  // the game's, a server needs it, and this one has it not
    pub not_mine: Vec<usize>,       // the server's, the game needs it, and has it not
    pub server_only: Vec<usize>,    // the server's, the game needs it not: as it should be
    pub game_only: Vec<usize>,      // the game's, a server needs it not
    pub extra: Vec<usize>,          // the server's, only for the game: it may keep the server from starting (not where `Profile::skips` it)
    pub unsure_mine: Vec<usize>,    // the game's only, and nobody says whether a server needs it
    pub unsure_theirs: Vec<usize>,  // the server's only, and nobody says whether the game needs it
}

impl Pair {
    /// Friends with the player's game would be let in: nothing is missing on either side.
    pub fn joins(&self) -> bool {
        self.not_on_server.is_empty() && self.not_mine.is_empty()
    }
}

/// The mods that count on one side: switched on, and not a spare copy (that one is for «Проблемы» to take out).
fn mods(r: &Report) -> impl Iterator<Item = (usize, &Item)> {
    r.items.iter().enumerate().filter(|(i, it)| it.kind == Kind::Mod && it.enabled && r.profile.accepts(it) && r.copy_of.get(*i).copied().flatten().is_none())
}

/// What tells one mod on both sides: its own id, else its Modrinth project, else its file's name.
fn key(it: &Item) -> String {
    if !it.local.id.is_empty() {
        it.local.id.to_lowercase()
    } else if let Some(c) = &it.current {
        format!("#{}", c.project)
    } else {
        it.file.to_lowercase()
    }
}

/// The player's game (`mine`) against the server's folder (`server`). With no loader on either side no mods meet: those
/// in the folders are loaded by none.
pub fn compare(mine: &Report, server: &Report) -> Pair {
    if mine.profile.plain() && server.profile.plain() {
        return Pair::default();
    }
    let theirs: HashMap<String, usize> = mods(server).map(|(i, it)| (key(it), i)).collect();
    let mut p = Pair::default();
    let mut paired = vec![false; server.items.len()];
    for (i, it) in mods(mine) {
        match theirs.get(&key(it)) {
            Some(&k) => {
                paired[k] = true;
                let t = &server.items[k];
                let same = (!it.local.sha1.is_empty() && it.local.sha1 == t.local.sha1) || (!it.local.version.is_empty() && it.local.version == t.local.version);
                if same { p.same.push((i, k)) } else { p.other.push((i, k)) }
            }
            None => match needed(it, true) {
                Some(true) => p.not_on_server.push(i),
                Some(false) => p.game_only.push(i),
                None => p.unsure_mine.push(i),
            },
        }
    }
    for (k, t) in mods(server).filter(|(k, _)| !paired[*k]) {
        if client_only(t) {
            p.extra.push(k);
            continue;
        }
        match needed(t, false) {
            Some(true) => p.not_mine.push(k),
            Some(false) => p.server_only.push(k),
            None => p.unsure_theirs.push(k),
        }
    }
    p
}

/// A mod's file copied into the other folder's mods, in place of `old` there. The same change as a file taken
/// from a friend: a copy beside it first, then into its place, the one it replaces into the backup.
fn copy(it: &Item, old: Option<&Item>) -> Fix {
    let dir = it.path.parent().unwrap_or(Path::new("")).to_path_buf();
    Fix::Extract { pack: dir, entry: it.file.clone(), kind: Kind::Mod, old: old.map(|o| o.path.clone()) }
}

fn choice(group: &'static str, text: String, fix: Fix, on: bool) -> Choice {
    Choice { look: None, group, text, more: String::new(), fix, on }
}

/// «Сделать как у меня»: what the server needs from the game goes in, other versions become the game's, mods only
/// for the game leave. Mods only the server has stay: those the game would need too go out only when ticked, and
/// those for the server alone are named as kept.
pub fn to_server(p: &Pair, mine: &Report, server: &Report) -> (Vec<Choice>, Vec<String>) {
    let (put, swap, out, unsure, extra) =
        (ts!("own_server-group-put"), ts!("own_server-group-swap"), ts!("own_server-group-out"), ts!("own_server-group-unsure"), ts!("own_server-group-extra"));
    let (g, s) = (&mine.items, &server.items);
    let mut list = Vec::new();
    for &i in &p.not_on_server {
        list.push(choice(put, t!("own_server-line-put", name = g[i].name(), version = &g[i].local.version), copy(&g[i], None), true));
    }
    for &(i, k) in &p.other {
        let newer = cmp_ver(&s[k].local.version, &g[i].local.version).is_gt();
        let text = t!("own_server-line-swap", name = g[i].name(), from = &s[k].local.version, to = &g[i].local.version, newer = if newer { "theirs" } else { "no" });
        list.push(choice(swap, text, copy(&g[i], Some(&s[k])), !newer));
    }
    for &k in &p.extra {
        list.push(choice(extra, t!("own_server-line-out", name = s[k].name()), Fix::Backup(s[k].path.clone()), true));
    }
    for &k in &p.not_mine {
        list.push(choice(out, t!("own_server-line-out", name = s[k].name()), Fix::Backup(s[k].path.clone()), false));
    }
    for &i in &p.unsure_mine {
        list.push(choice(unsure, t!("own_server-line-put", name = g[i].name(), version = &g[i].local.version), copy(&g[i], None), false));
    }
    let kept = p.server_only.iter().map(|&k| t!("own_server-kept", name = s[k].name())).collect();
    (list, kept)
}

/// «Взять себе»: what the game needs from the server comes in, and the server's newer versions.
pub fn to_game(p: &Pair, mine: &Report, server: &Report) -> Vec<Choice> {
    let (take, newer, unsure) = (ts!("own_server-group-take"), ts!("own_server-group-newer"), ts!("own_server-group-unsure-game"));
    let (g, s) = (&mine.items, &server.items);
    let mut list = Vec::new();
    for &k in &p.not_mine {
        list.push(choice(take, t!("own_server-line-take", name = s[k].name(), version = &s[k].local.version), copy(&s[k], None), true));
    }
    for &(i, k) in p.other.iter().filter(|(i, k)| cmp_ver(&s[*k].local.version, &g[*i].local.version).is_gt()) {
        let text = t!("own_server-line-newer", name = g[i].name(), from = &g[i].local.version, to = &s[k].local.version);
        list.push(choice(newer, text, copy(&s[k], Some(&g[i])), true));
    }
    for &k in &p.unsure_theirs {
        list.push(choice(unsure, t!("own_server-line-take", name = s[k].name(), version = &s[k].local.version), copy(&s[k], None), false));
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::{Local, Project, Remote};
    use crate::testkit::{fabric, item};

    fn with(mut it: Item, client: &str, server: &str) -> Item {
        it.project = Some(Project { client: client.into(), server: server.into(), ..Default::default() });
        it.current = Some(Remote { project: format!("p-{}", it.local.id), ..Default::default() });
        it
    }

    fn report(dir: &str, items: Vec<Item>) -> Report {
        let n = items.len();
        let items = items.into_iter().map(|mut it| {
            it.path = Path::new(dir).join("mods").join(&it.file);
            it
        });
        Report { items: items.collect(), copy_of: vec![None; n], ..Default::default() }
    }

    /// Each mod lands in its group by who needs it, and the plans change only what they should.
    #[test]
    fn groups_and_plans() {
        let sha = |mut l: Local, s: &str| {
            l.sha1 = s.into();
            l
        };
        let mine = report(
            "/game",
            vec![
                with(item("api.jar", sha(fabric("fabric-api", "0.110"), "a")), "required", "required"),
                with(item("create.jar", fabric("create", "6.0")), "required", "required"),
                with(item("sodium.jar", fabric("sodium", "0.6")), "required", "unsupported"),
                with(item("voice.jar", fabric("voice", "2.5")), "required", "required"),
                item("odd.jar", fabric("odd", "1")),
            ],
        );
        let mut hud = item("hud.jar", fabric("hud", "1"));
        hud.local.env = "client".into();
        let server = report(
            "/server",
            vec![
                with(item("api.jar", sha(fabric("fabric-api", "0.110"), "a")), "required", "required"),
                with(item("create-old.jar", fabric("create", "5.9")), "required", "required"),
                with(item("chunky.jar", fabric("chunky", "1.4")), "unsupported", "required"),
                with(item("waystones.jar", fabric("waystones", "21")), "required", "required"),
                hud,
            ],
        );
        let p = compare(&mine, &server);
        assert_eq!((p.same.clone(), p.other.clone()), (vec![(0, 0)], vec![(1, 1)]));
        assert_eq!((p.not_on_server.clone(), p.game_only.clone(), p.unsure_mine.clone()), (vec![3], vec![2], vec![4]));
        assert_eq!((p.server_only.clone(), p.not_mine.clone(), p.extra.clone()), (vec![2], vec![3], vec![4]));
        assert!(!p.joins());
        // The same folders of a game and a server without a loader: nothing of theirs keeps a friend out.
        let bare = |r: &Report| Report { profile: crate::game::model::Profile { mc: "26.3".into(), no_loader: true, ..Default::default() }, ..r.clone() };
        assert!(compare(&bare(&mine), &bare(&server)) == Pair::default() && Pair::default().joins());
        let (to, kept) = to_server(&p, &mine, &server);
        let on: Vec<&Fix> = to.iter().filter(|c| c.on).map(|c| &c.fix).collect();
        // Voice chat goes in, Create becomes the game's version, the HUD mod leaves; Waystones and odd.jar wait for a tick.
        assert!(matches!(on[..], [Fix::Extract { entry: a, old: None, .. }, Fix::Extract { entry: b, old: Some(o), .. }, Fix::Backup(h)]
            if a == "voice.jar" && b == "create.jar" && o.ends_with("create-old.jar") && h.ends_with("hud.jar")), "{on:?}");
        assert_eq!(to.len(), 5);
        assert_eq!(kept.len(), 1);
        let back = to_game(&p, &mine, &server);
        assert!(matches!(&back[..], [c] if c.on && matches!(&c.fix, Fix::Extract { pack, entry, .. } if entry == "waystones.jar" && pack.ends_with("mods"))));
    }

    /// «Сделать как у меня» done for real in a server's folder: the game's file comes in, the one only for the game
    /// leaves into the server's own backup with its journal, the game's folder stays as it was; and the undo brings
    /// the server back.
    #[test]
    fn a_plan_runs_in_the_server_folder() {
        let base = crate::testkit::temp("own-server-plan");
        let (game, server) = (base.join("game"), base.join("server"));
        let jar = |dir: &Path, file: &str, id: &str, v: &str, env: &str| {
            let text = format!(r#"{{"schemaVersion":1,"id":"{id}","version":"{v}","environment":"{env}"}}"#);
            crate::testkit::zip(&dir.join("mods").join(file), &[("fabric.mod.json", &text)]);
        };
        jar(&game, "voice.jar", "voice", "2.5", "server");
        jar(&server, "hud.jar", "hud", "1.0", "client");
        let p = crate::testkit::fabric_game();
        let (mine, theirs) = (crate::game::scan::scan_local(&game, &p), crate::game::scan::scan_local(&server, &p));
        let pair = compare(&mine, &theirs);
        let (plan, _) = to_server(&pair, &mine, &theirs);
        let fixes: Vec<Fix> = plan.into_iter().filter(|c| c.on).map(|c| c.fix).collect();
        assert_eq!(fixes.len(), 2, "{fixes:?}");
        let mut steps = Vec::new();
        for f in &fixes {
            steps.extend(crate::apply::apply(f, &server, &p, "s1", &Default::default()).unwrap().steps);
        }
        crate::game::changes::write_journal(&server, "s1", &steps);
        let batch = crate::game::changes::backup_dir(&server).join("s1");
        assert!(server.join("mods/voice.jar").is_file() && !server.join("mods/hud.jar").exists());
        assert!(batch.join("mods/hud.jar").is_file() && batch.join("journal.json").is_file(), "the backup is the server's own");
        assert!(game.join("mods/voice.jar").is_file() && !crate::game::prefs::home(&game).join("backup").exists(), "the game is as it was");
        crate::apply::apply(&Fix::Restore(batch), &server, &p, "s2", &Default::default()).unwrap();
        assert!(server.join("mods/hud.jar").is_file() && !server.join("mods/voice.jar").exists(), "undone");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Who needs a mod, by Modrinth, else by the mod itself.
    #[test]
    fn who_needs_it() {
        let mut minimap = with(item("m.jar", fabric("m", "1")), "required", "optional");
        assert_eq!((needed(&minimap, true), needed(&minimap, false)), (Some(false), Some(true)));
        minimap.project = None;
        assert_eq!(needed(&minimap, true), None);
        minimap.local.env = "server".into();
        assert_eq!((needed(&minimap, true), needed(&minimap, false)), (Some(true), Some(false)));
    }
}
