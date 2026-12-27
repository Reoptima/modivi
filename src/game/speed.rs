//! "The game is slow": what helps, on one screen.
//! - Mods that make the game faster and are not here yet. Only well-known ones, and only those Modrinth has for
//!   this very game version and loader, asked when the screen opens (not from memory: a mod may be late for a new
//!   version, or out only as an alpha). Each goes in with `Fix::Install`, with what it needs.
//! - What gets in the way: OptiFine next to Sodium or Iris, two mods for the same job, shaders switched on.
//! - How far the game draws and runs the world (`renderDistance`, `simulationDistance` in `options.txt`), by the
//!   computer's memory, lowered with one button and put back in the history.
//!
//! The network is used only while the screen is open, once per game version, loader and channel.

use crate::ui::icons::{self, Icon};
use crate::game::options::{self, Msg as OptionsMsg};
use crate::apply::Fix;
use crate::game::model::{Issue, Item, Kind, Level, Profile, Remote, Report};
use crate::ui::*;
use crate::screens::mod_page::Page;
use crate::{App, Msg};
use eframe::egui::{self, Button, RichText, vec2};
use std::collections::HashSet;
use std::path::PathBuf;

/// A mod for speed Modivi knows by name.
struct Known {
    project: &'static str, // Modrinth's id
    title: &'static str,   // its own name: the same in every language
    ids: &'static [&'static str], // its mod ids, to know it among the files when Modrinth does not
    loaders: &'static [&'static str], // where Modrinth has it at all (asked anyway, per game version)
    slot: &'static str,    // mods with the same slot do the same job and get in each other's way; "" for none
    offer: bool,           // offered; else only known, to tell what gets in the way
}

/// Offered in this order. Of mods for one job the first that fits is offered: Sodium, else Embeddium.
const KNOWN: [Known; 21] = [
    Known { project: "AANobbMI", title: "Sodium", ids: &["sodium"], loaders: &["fabric", "neoforge"], slot: "render", offer: true },
    Known { project: "sk9rgfiA", title: "Embeddium", ids: &["embeddium"], loaders: &["forge", "neoforge"], slot: "render", offer: true },
    Known { project: "gvQqBUqZ", title: "Lithium", ids: &["lithium"], loaders: &["fabric", "neoforge"], slot: "logic", offer: true },
    Known { project: "qa2H4BS9", title: "Canary", ids: &["canary"], loaders: &["forge"], slot: "logic", offer: true },
    Known { project: "uXXizFIs", title: "FerriteCore", ids: &["ferritecore"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    Known { project: "nmDcB62a", title: "ModernFix", ids: &["modernfix"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    Known { project: "5ZwdcRci", title: "ImmediatelyFast", ids: &["immediatelyfast"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    Known { project: "NNAgCjsB", title: "Entity Culling", ids: &["entityculling"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    Known { project: "51shyZVL", title: "More Culling", ids: &["moreculling"], loaders: &["fabric", "neoforge"], slot: "", offer: true },
    Known { project: "LQ3K71Q1", title: "Dynamic FPS", ids: &["dynamic_fps", "dynamicfps"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    Known { project: "g96Z4WVZ", title: "BadOptimizations", ids: &["badoptimizations"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    Known { project: "VSNURh3q", title: "C2ME", ids: &["c2me"], loaders: &["fabric"], slot: "", offer: true },
    Known { project: "Ps1zyz6x", title: "ScalableLux", ids: &["scalablelux"], loaders: &["fabric", "neoforge"], slot: "light", offer: true },
    // Only on a Mac (`for_system`).
    Known { project: SLIPSTREAM, title: "Slipstream", ids: &["slipstream"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    Known { project: GLA, title: "GLA", ids: &["gla"], loaders: &["fabric", "forge", "neoforge"], slot: "", offer: true },
    // Known only to tell what gets in the way.
    Known { project: "4ZqxOvjD", title: "Rubidium", ids: &["rubidium"], loaders: &[], slot: "render", offer: false },
    Known { project: "JYQhtZtO", title: "VulkanMod", ids: &["vulkanmod"], loaders: &[], slot: "render", offer: false },
    Known { project: "2gvRmQXx", title: "Radium", ids: &["radium"], loaders: &[], slot: "logic", offer: false },
    Known { project: "H8CaAYZC", title: "Starlight", ids: &["starlight"], loaders: &[], slot: "light", offer: false },
    Known { project: "YL57xq9U", title: "Iris", ids: &["iris"], loaders: &[], slot: "", offer: false },
    Known { project: "GchcoXML", title: "Oculus", ids: &["oculus"], loaders: &[], slot: "", offer: false },
];

/// Two mods for macOS only, by one author, who advises them together: Slipstream gets the frames onto the screen by
/// the Mac's own way; GLA gives the game OpenGL 4.6 in place of Apple's 4.1 (Apple silicon and macOS 15.4 or newer;
/// the library inside it is closed code).
pub(crate) const SLIPSTREAM: &str = "XDGYMuZ6";
pub(crate) const GLA: &str = "I8Eiesvj";

/// The mods that draw the game through Metal themselves (Metallum, MetalRender, Pure Metal), by their projects and the
/// ids their own files say: with one of them here, neither Slipstream nor GLA is offered.
const METAL: [(&str, &str); 3] = [("w79ASAJD", "metallum"), ("V2fEL3PE", "metalrender"), ("5d8UrL6D", "puremetal")];

/// Whether a mod is for this computer. `mac`: macOS's version on a Mac (`os::mac`), None elsewhere. Slipstream is for
/// any macOS, GLA from 15.4 on (not where the version is not known); the rest are for every system.
pub(crate) fn for_system(project: &str, mac: Option<(u32, u32)>) -> bool {
    let oldest = match project {
        SLIPSTREAM => (0, 0),
        GLA => (15, 4),
        _ => return true,
    };
    mac.is_some_and(|v| v >= oldest)
}

/// A mod here that draws the game through Metal: its name.
pub(crate) fn metal_here(r: &Report) -> Option<String> {
    let metal = |it: &&Item| METAL.iter().any(|(project, id)| it.current.as_ref().is_some_and(|c| c.project == *project) || it.local.id == *id);
    r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).find(metal).map(|it| it.name().to_string())
}

/// Whether «Поставить все» takes it: GLA, part of which is closed code, is put in only by its own button.
fn with_all(project: &str) -> bool {
    project != GLA
}

/// A known mod's name and what it does, by its Modrinth id (the starting sets of `starter.rs` show them too).
pub(crate) fn known(project: &str) -> Option<(&'static str, String)> {
    KNOWN.iter().find(|k| k.project == project).map(|k| (k.title, job(project)))
}

/// What the mod does, in the window's words.
fn job(project: &str) -> String {
    match project {
        "AANobbMI" => t!("speed-mod-sodium"),
        "sk9rgfiA" => t!("speed-mod-embeddium"),
        "gvQqBUqZ" => t!("speed-mod-lithium"),
        "qa2H4BS9" => t!("speed-mod-canary"),
        "uXXizFIs" => t!("speed-mod-ferritecore"),
        "nmDcB62a" => t!("speed-mod-modernfix"),
        "5ZwdcRci" => t!("speed-mod-immediatelyfast"),
        "NNAgCjsB" => t!("speed-mod-entityculling"),
        "51shyZVL" => t!("speed-mod-moreculling"),
        "LQ3K71Q1" => t!("speed-mod-dynamicfps"),
        "g96Z4WVZ" => t!("speed-mod-badoptimizations"),
        "VSNURh3q" => t!("speed-mod-c2me"),
        "Ps1zyz6x" => t!("speed-mod-scalablelux"),
        SLIPSTREAM => t!("speed-mod-slipstream"),
        GLA => t!("speed-mod-gla"),
        _ => String::new(),
    }
}

/// What Modrinth has for one game: the newest version of each known mod that fits it.
pub struct Offers {
    key: String,
    list: Result<Vec<(usize, Remote)>, String>,
}

/// Which game, loader and channel the offers are for.
fn key_of(p: &Profile, channel: &str) -> String {
    format!("{}|{}|{channel}", p.mc, p.loader)
}

/// The known mods to offer for the game `p` on this computer (`mac`, as `for_system` takes it).
fn wanted(p: &Profile, mac: Option<(u32, u32)>) -> Vec<usize> {
    KNOWN.iter().enumerate().filter(|(_, k)| k.offer && k.loaders.iter().any(|l| p.runs(l)) && for_system(k.project, mac)).map(|(i, _)| i).collect()
}

/// Asks Modrinth, six at a time. `Fix::Install` puts in the newest version, so that one is what is looked at:
/// a mod whose newest build is an alpha is offered only to those who asked for alphas in the settings (a beta,
/// like Sodium's builds for a new game version usually are, is offered and marked as one).
fn ask(p: &Profile, channel: &str, mac: Option<(u32, u32)>) -> Offers {
    let wanted = wanted(p, mac);
    let got = crate::net::each(&wanted, 6, |&i| (i, crate::net::modrinth::versions_only(KNOWN[i].project, Kind::Mod, p)));
    let error = got.iter().find_map(|(_, r)| r.as_ref().err().cloned());
    let list: Vec<(usize, Remote)> = got
        .into_iter()
        .filter_map(|(i, r)| Some((i, r.ok()?.into_iter().next()?)))
        .filter(|(_, v)| v.channel != "alpha" || channel == "alpha")
        .collect();
    let list = match error {
        Some(e) if list.is_empty() => Err(e),
        _ => Ok(list),
    };
    Offers { key: key_of(p, channel), list }
}

/// The screen's own state.
#[derive(Default)]
pub struct Speed {
    offers: Option<Offers>,
    asking: Option<String>, // the key being asked about now
    memory: u32,            // the computer's, in MB; 0: not known
}

/// Which known mods are here: switched on, and switched off (with their files).
struct Here {
    on: Vec<usize>,
    off: Vec<(usize, PathBuf)>,
    optifine: Option<PathBuf>,
}

fn is(k: &Known, it: &Item) -> bool {
    it.current.as_ref().is_some_and(|c| c.project == k.project) || (!it.local.id.is_empty() && k.ids.contains(&it.local.id.as_str()))
}

fn here(r: &Report) -> Here {
    let mods: Vec<&Item> = r.items.iter().filter(|it| it.kind == Kind::Mod).collect();
    let mut h = Here { on: Vec::new(), off: Vec::new(), optifine: None };
    for (i, k) in KNOWN.iter().enumerate() {
        if mods.iter().any(|it| it.enabled && is(k, it)) {
            h.on.push(i);
        } else if let Some(it) = mods.iter().find(|it| is(k, it)) {
            h.off.push((i, it.path.clone()));
        }
    }
    h.optifine = mods.iter().find(|it| it.enabled && crate::game::care::is_optifine(it)).map(|it| it.path.clone());
    h
}

/// The jobs only one mod should do (`slot`) that a mod switched on here has taken, with its name: «Подобрать моды»
/// offers nothing more for them (`launcher::quiz`). OptiFine draws the game itself.
pub(crate) fn slots_here(r: &Report) -> Vec<(&'static str, String)> {
    let h = here(r);
    let mut out: Vec<(&str, String)> = h.on.iter().filter(|&&i| !KNOWN[i].slot.is_empty()).map(|&i| (KNOWN[i].slot, KNOWN[i].title.to_string())).collect();
    if h.optifine.is_some() {
        out.push(("render", "OptiFine".into()));
    }
    out
}

/// What gets in the way, with the fix.
fn troubles(r: &Report, h: &Here) -> Vec<Issue> {
    let mut out = Vec::new();
    let path_of = |i: usize| r.items.iter().find(|it| it.kind == Kind::Mod && it.enabled && is(&KNOWN[i], it)).map(|it| it.path.clone());
    if let Some(of) = &h.optifine {
        // OptiFine changes how the game draws; so do these, and the two do not go together.
        if let Some(&i) = h.on.iter().find(|&&i| KNOWN[i].slot == "render" || matches!(KNOWN[i].title, "Iris" | "Oculus")) {
            out.push(Issue { cause: None, level: Level::Error, text: t!("speed-optifine", with = KNOWN[i].title), fix: Some((t!("speed-optifine.button"), Fix::Toggle { kind: Kind::Mod, path: of.clone(), on: false })), link: None, site: None, off: false });
        }
    }
    // Two for one job: the later in the list goes off (Sodium stays, Embeddium goes).
    let mut seen: Vec<(&str, usize)> = Vec::new();
    for &i in &h.on {
        let slot = KNOWN[i].slot;
        if slot.is_empty() {
            continue;
        }
        match seen.iter().find(|(s, _)| *s == slot) {
            Some(&(_, first)) => {
                if let Some(path) = path_of(i) {
                    let (a, b) = (KNOWN[first].title, KNOWN[i].title);
                    out.push(Issue { cause: None, level: Level::Error, text: t!("speed-twice", first = a, second = b), fix: Some((t!("speed-twice.button", second = b), Fix::Toggle { kind: Kind::Mod, path, on: false })), link: None, site: None, off: false });
                }
            }
            None => seen.push((slot, i)),
        }
    }
    // Without a loader there is no Iris either: the shader it was told to use is not drawn.
    for it in r.items.iter().filter(|it| it.kind == Kind::Shader && it.enabled && !r.profile.plain()) {
        out.push(Issue { cause: None, level: Level::Warn, text: t!("speed-shaders", name = it.name()), fix: Some((t!("speed-shaders.button"), Fix::Toggle { kind: Kind::Shader, path: it.path.clone(), on: false })), link: None, site: None, off: false });
    }
    out
}

/// What to offer of what Modrinth has: not here yet, nothing for the same job here or offered before it, nothing
/// here that does not go with it. A mod that is here but switched off is offered to be switched on.
fn offers<'a>(r: &Report, h: &Here, list: &'a [(usize, Remote)]) -> Vec<(usize, &'a Remote, Option<PathBuf>)> {
    let installed: HashSet<&str> = r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| it.current.as_ref()).map(|c| c.project.as_str()).collect();
    let refused: HashSet<&str> = r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| it.current.as_ref()).flat_map(|c| c.incompatible.iter().map(String::as_str)).collect();
    let mut taken: HashSet<&str> = h.on.iter().map(|&i| KNOWN[i].slot).filter(|s| !s.is_empty()).collect();
    let metal = metal_here(r).is_some();
    let mut out = Vec::new();
    for (i, v) in list {
        let k = &KNOWN[*i];
        if h.on.contains(i) || (!k.slot.is_empty() && taken.contains(k.slot)) || (metal && matches!(k.project, SLIPSTREAM | GLA)) {
            continue;
        }
        if (h.optifine.is_some() && k.slot == "render") || refused.contains(k.project) || v.incompatible.iter().any(|p| installed.contains(p.as_str())) {
            continue;
        }
        if !k.slot.is_empty() {
            taken.insert(k.slot);
        }
        let off = h.off.iter().find(|(j, _)| j == i).map(|(_, p)| p.clone());
        out.push((*i, v, off));
    }
    out
}

/// How far to draw and run the world, by the computer's memory (MB): (render, simulation), in chunks. Only a rough
/// guide: memory says how big the computer is, not how fast its video card is.
#[allow(clippy::match_overlapping_arm)] // steps "up to so much", read from the top: the first that fits wins
pub fn advice(mb: u32) -> Option<(i64, i64)> {
    Some(match mb {
        0 => return None,
        ..=4096 => (6, 5),
        ..=8192 => (8, 6),
        ..=16384 => (12, 8),
        _ => (16, 10),
    })
}

/// The game's own defaults when the file does not have them.
const DEFAULT_DISTANCE: (i64, i64) = (12, 12);

/// The row on the first page. True when its button is pressed.
pub fn home_row(ui: &mut egui::Ui) -> bool {
    let mut go = false;
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        level_row(
            ui,
            30.0,
            |ui| _ = icons::show(ui, Icon::Gauge, 18.0, ui.visuals().weak_text_color()),
            |ui| _ = ui.add(egui::Label::new(t!("speed-home")).wrap()),
            |ui| go = ui.button(t!("speed-home.button")).clicked(),
        );
    });
    go
}

/// Whether the row on the first page can help: the game has a mod loader, and the mod that draws faster (Sodium,
/// Embeddium) is not on, or two mods get in each other's way. With all that in place the row would only take room
/// on the page: the screen stays in «Ещё».
pub fn worth_it(r: &Report) -> bool {
    if r.profile.loader.is_empty() {
        return false;
    }
    let h = here(r);
    let drawn_fast = h.optifine.is_some() || h.on.iter().any(|&i| KNOWN[i].slot == "render");
    !drawn_fast || troubles(r, &h).iter().any(|t| !matches!(t.fix, Some((_, Fix::Toggle { kind: Kind::Shader, .. }))))
}

/// The card in «Ещё»: (name, line).
pub fn tile() -> (String, String) {
    (t!("speed-tile"), t!("speed-tile.text"))
}

impl App {
    /// The screen opened: the computer's memory, and what Modrinth has, unless that is known already.
    pub(crate) fn speed_open(&mut self) {
        if self.opts.speed.memory == 0 {
            self.opts.speed.memory = crate::os::pc_memory();
        }
        self.speed_ask(false);
    }

    fn speed_ask(&mut self, again: bool) {
        let Some(r) = &self.report else { return };
        if r.profile.loader.is_empty() {
            return;
        }
        let (p, channel, mac) = (r.profile.clone(), r.channel.clone(), crate::os::mac());
        let key = key_of(&p, &channel);
        let s = &mut self.opts.speed;
        let known = s.offers.as_ref().is_some_and(|o| o.key == key && (o.list.is_ok() || !again));
        if known || s.asking.as_ref() == Some(&key) {
            return;
        }
        s.asking = Some(key);
        self.spawn(move || Msg::Options(OptionsMsg::Offers(ask(&p, &channel, mac))));
    }

    pub(crate) fn speed_offers(&mut self, o: Offers) {
        let s = &mut self.opts.speed;
        if s.asking.as_ref() == Some(&o.key) {
            s.asking = None;
        }
        s.offers = Some(o);
    }

    pub(crate) fn speed_view(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        let back = sub_page_head(ui, Icon::Gauge, &t!("speed-title"), &t!("speed-about"));
        if self.no_game_card(ui) {
            if back {
                self.close_options();
            }
            return;
        }
        // The game version may have been switched meanwhile: ask about the one shown.
        self.speed_ask(false);
        let memory = self.memory_of();
        let Some(r) = self.report.as_ref() else {
            crate::ui::spinner(ui);
            if back {
                self.close_options();
            }
            return;
        };
        let queued = self.queue.queued(&self.root);
        let running = self.play.running;
        let checking = self.checking(); // a mod checked before it goes in: one at a time
        let mut put: Vec<Fix> = Vec::new();
        let h = here(r);
        let trouble = troubles(r, &h);
        let (mut retry, mut page, mut quiz) = (false, None, false);
        let game = r.profile.label();
        page_scroll(ui, "speed", |ui| {
            page_width(ui, PAGE_MAX);
            if !trouble.is_empty() {
                caption(ui, &t!("speed-trouble"));
                ui.add_space(2.0);
                for t in &trouble {
                    crate::screens::home::problem_card(ui, t, Some(Icon::Power), t.fix.as_ref().is_some_and(|(_, f)| queued.contains(f)), fixes);
                }
                ui.add_space(16.0);
            }

            // How far the game draws first: one card, seen without scrolling.
            caption(ui, &t!("speed-distance"));
            ui.add_space(2.0);
            let text = self.opts.seen.as_ref().and_then(|s| s.text.as_deref());
            match text {
                Some(text) => {
                    if let Some(fix) = distance_card(ui, text, self.opts.speed.memory, !running, &queued) {
                        fixes.push(fix);
                    }
                }
                None if self.opts.seen.is_some() => hint(ui, &t!("speed-no-file")),
                None => {
                    crate::ui::spinner(ui);
                }
            }
            ui.add_space(16.0);

            caption(ui, &t!("setup-memory-title"));
            ui.add_space(2.0);
            card(ui, |ui| {
                hint(ui, &t!("speed-memory-about"));
                ui.add_space(6.0);
                fixes.extend(self.setup.memory.choice(ui, &memory));
            });
            ui.add_space(12.0);

            let s = &self.opts.speed;
            let shown = s.offers.as_ref().filter(|o| o.key == key_of(&r.profile, &r.channel));
            let offered = match shown {
                Some(Offers { list: Ok(list), .. }) => offers(r, &h, list),
                _ => Vec::new(),
            };
            // What «Поставить» does: made only when pressed, the list of what is here is long.
            let fix_of = |(i, _, off): &(usize, &Remote, Option<PathBuf>)| match off {
                Some(path) => Fix::Toggle { kind: Kind::Mod, path: path.clone(), on: true },
                None => {
                    let have = r.items.iter().filter_map(|it| it.current.as_ref()).map(|c| c.project.clone()).collect();
                    Fix::Install { project: KNOWN[*i].project.to_string(), kind: Kind::Mod, have, version: None }
                }
            };
            // The caption, and "install all" next to it: seen before the list, however long it is.
            let all: Vec<_> = offered.iter().filter(|o| with_all(KNOWN[o.0].project)).collect();
            egui::Sides::new().height(32.0).shrink_left().show(
                ui,
                |ui| caption(ui, &t!("speed-mods")),
                |ui| {
                    if checking {
                        ui.label(RichText::new(t!("catalog-checking")).weak());
                        crate::ui::spinner(ui);
                    } else if all.len() > 1 {
                        let b = green_button(Icon::Down, 15.0, t!("speed-install-all", n = all.len())).min_size(vec2(0.0, 32.0));
                        if ui.add_enabled(all.iter().any(|o| !queued.contains(&fix_of(o))), b).tip(t!("speed-install-all.tip")).clicked() {
                            put.extend(all.iter().map(|o| fix_of(o)).filter(|f| !queued.contains(f)));
                        }
                    }
                },
            );
            ui.add_space(2.0);
            if r.profile.loader.is_empty() {
                hint(ui, &t!("speed-no-loader"));
                ui.add_space(4.0);
                quiz = ui.add(green_button(Icon::Choose, 15.0, t!("quiz-title")).min_size(vec2(0.0, 32.0))).clicked();
            } else if let Some(Offers { list: Ok(_), .. }) = shown {
                if offered.is_empty() {
                    ui.label(RichText::new(t!("speed-all-set")).color(GREEN));
                } else {
                    // Not «millions of players»: the Mac's own mods have far fewer.
                    let mac = if offered.iter().any(|o| matches!(KNOWN[o.0].project, SLIPSTREAM | GLA)) { "yes" } else { "no" };
                    hint(ui, &t!("speed-mods-about", game = game.as_str(), mac = mac));
                    ui.add_space(4.0);
                    // One green button on the screen: «Поставить все» when there are several, else this one.
                    let lead = all.len() == 1;
                    for o in &offered {
                        if offer_row(ui, &KNOWN[o.0], o.1, o.2.is_some(), checking || queued.contains(&fix_of(o)), lead && with_all(KNOWN[o.0].project), &mut page) {
                            put.push(fix_of(o));
                        }
                    }
                }
                let already: Vec<&str> = h.on.iter().filter(|&&i| KNOWN[i].offer).map(|&i| KNOWN[i].title).collect();
                if !already.is_empty() {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(t!("speed-already", names = already.join(&t!("common-list-sep")))).small().weak()).wrap());
                }
            } else if let (Some(Offers { list: Err(e), .. }), None) = (shown, &s.asking) {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(t!("speed-offline")).color(ORANGE)).tip(e);
                    retry = ui.button(t!("speed-offline.button")).clicked();
                });
            } else {
                waiting(ui, &t!("speed-asking", game = game.as_str()));
            }
            ui.add_space(14.0);
            hint(ui, &t!("speed-next-start"));
        });
        // Checked first, as a mod from the catalog is: what is popular may still not go with the mods here, or need a
        // newer loader. It is asked about only then; else it goes straight in.
        let new: Vec<(&String, &Vec<String>)> = put.iter().filter_map(|f| match f { Fix::Install { project, have, .. } => Some((project, have)), _ => None }).collect();
        match new.first() {
            Some((project, have)) if self.ask.precheck => {
                let name = known(project).map(|(name, _)| name.to_string()).unwrap_or_default();
                let order = crate::game::install::Order { kind: Kind::Mod, projects: new.iter().map(|(p, _)| (p.to_string(), None)).collect(), have: have.to_vec() };
                self.check_first(crate::screens::installing::For::Set, name, order, put);
            }
            _ => fixes.extend(put),
        }
        if retry {
            self.speed_ask(true);
        }
        if let Some(project) = page {
            self.open_page(Page { item: None, project, kind: Kind::Mod, author: String::new(), back: self.tab, from: None });
        }
        if quiz {
            self.open_quiz(false); // puts in a loader too
        }
        if back {
            self.close_options();
        }
    }
}

/// A mod to put in: its name and version, what it does, «Подробнее» (its page) and «Поставить». True on «Поставить».
/// `queued`: its change is in the queue already, or one is being checked.
fn offer_row(ui: &mut egui::Ui, k: &Known, v: &Remote, off: bool, queued: bool, lead: bool, page: &mut Option<String>) -> bool {
    let mut go = false;
    card(ui, |ui| {
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                let face = Face { letter: String::new(), icon: String::new(), title: k.title.into(), version: format!("{}{}", v.version, tag(&v.channel)), job: job(k.project) };
                mod_face(ui, &face, 34.0, |_| {});
            },
            |ui| {
                crate::ui::in_order(ui, |ui| {
                    let more = ui.button(t!("common-more"));
                    choice_name(&more, k.title, &t!("common-more"));
                    if more.clicked() {
                        *page = Some(k.project.to_string());
                    }
                    let (label, tip) = if off { (t!("speed-turn-on"), t!("speed-turn-on.tip")) } else { (t!("speed-install"), t!("speed-install.tip")) };
                    let b = if lead { primary(ui, !queued, &label, ACCENT) } else { soft_button(ui, !queued, Some(Icon::Down), &label, ACCENT) };
                    choice_name(&b, k.title, &label);
                    go = b.tip(tip).clicked();
                });
            },
        );
    });
    go
}

/// The render and simulation distance now, what fits this computer, and the button that sets it.
fn distance_card(ui: &mut egui::Ui, text: &str, memory: u32, can: bool, queued: &[Fix]) -> Option<Fix> {
    let render = options::number(text, "renderDistance").unwrap_or(DEFAULT_DISTANCE.0);
    let sim = options::number(text, "simulationDistance").unwrap_or(DEFAULT_DISTANCE.1);
    let mut fix = None;
    card(ui, |ui| {
        ui.label(RichText::new(t!("speed-distance-now", render = render, sim = sim)).strong());
        ui.add(egui::Label::new(RichText::new(t!("speed-distance-about")).small().weak()).wrap());
        ui.add_space(6.0);
        let Some((r_best, s_best)) = advice(memory) else {
            hint(ui, &t!("common-memory-unknown"));
            return;
        };
        let gb = (memory + 512) / 1024;
        let (r_new, s_new) = (render.min(r_best), sim.min(s_best));
        if (r_new, s_new) == (render, sim) {
            ui.label(RichText::new(t!("speed-distance-ok", gb = gb)).color(GREEN));
            return;
        }
        ui.add(egui::Label::new(t!("speed-distance-pc", gb = gb, render = r_best, sim = s_best)).wrap());
        if (r_new, s_new) != (r_best, s_best) {
            // Only one of the two can be lower here: with both, there is nothing to set.
            let what = if r_new < r_best { "render" } else { "sim" };
            hint(ui, &t!("speed-distance-lower", what = what));
        }
        ui.add_space(4.0);
        let tip = if can { t!("speed-distance-set.tip") } else { t!("common-close-game-first") };
        // A plain button: the screen's green one is for the mods.
        let b = Button::new((icons::atom(Icon::Gauge, 15.0), t!("speed-distance-set", render = r_new, sim = s_new))).min_size(vec2(0.0, 34.0));
        let (r, s) = (r_new.to_string(), s_new.to_string());
        let change = options::change(&[("renderDistance", &r), ("simulationDistance", &s)]);
        let pending = queued.contains(&change);
        let why = if pending { t!("queue-in-queue") } else { tip.clone() };
        if ui.add_enabled(can && !pending, b).tip(&tip).on_disabled_hover_text(why).clicked() {
            fix = Some(change);
        }
    });
    fix
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(file: &str, id: &str, project: &str, enabled: bool) -> Item {
        let mut it = Item { enabled, ..crate::testkit::item(file, crate::game::model::Local { id: id.into(), ..Default::default() }) };
        if !project.is_empty() {
            it.current = Some(Remote { project: project.into(), ..Default::default() });
        }
        it
    }

    /// OptiFine: no mod id, known by its classes.
    fn optifine(file: &str) -> Item {
        let mut it = item(file, "", "", true);
        it.local.packages = vec!["net.optifine".into(), "net.optifine.shaders".into()];
        it
    }

    fn remote(project: &str, incompatible: &[&str]) -> Remote {
        Remote { project: project.into(), version: "1.0".into(), channel: "release".into(), incompatible: incompatible.iter().map(|s| s.to_string()).collect(), ..Default::default() }
    }

    fn game(loader: &str) -> Profile {
        Profile { mc: "1.21.1".into(), loader: loader.into(), ..Default::default() }
    }

    fn at(project: &str) -> usize {
        KNOWN.iter().position(|k| k.project == project).unwrap()
    }

    /// «Поставить все» is checked first, as in the catalog: here is a mod Sodium does not go with, so there is a question
    /// and nothing goes in yet. Asks Modrinth.
    #[test]
    #[ignore]
    fn offers_are_checked_before_they_go_in() {
        use egui::accesskit::{Action, ActionRequest, TreeId, TreeUpdate};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("speed-checked");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.play.probed = f64::MAX;
        app.queue.pause();
        let p = crate::testkit::fabric_game();
        let r = Report { profile: p.clone(), items: vec![crate::testkit::fabric_mod("rival.jar", "rival", "1", &[], &[("sodium", "*")])], ..Default::default() };
        let list = ["AANobbMI", "gvQqBUqZ"].map(|id| (at(id), remote(id, &[]))).to_vec();
        app.opts.speed.offers = Some(Offers { key: key_of(&p, &r.channel), list: Ok(list) });
        (app.profiles, app.sel, app.report) = (vec![p], 0, Some(r));
        app.open_options(crate::game::options::Screen::Speed);
        let mut w = crate::testkit::Window::new(&ctx, 1000.0, 1200.0);
        let button = |t: &TreeUpdate, label: &str| t.nodes.iter().find(|(_, n)| n.supports_action(Action::Click) && n.label() == Some(label)).map(|(id, _)| *id);
        let t = w.settle(&mut app);
        let all = button(&t, &t!("speed-install-all", n = 2)).expect("«Поставить все»");
        crate::testkit::read_in_order(&mut w, &mut app, &t!("speed-install-all", n = 2));
        let t = w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: all, data: None })]);
        assert!(app.checking() && app.queue.tasks.is_empty());
        drop(t);
        let t = w.draw(&mut app);
        assert!(crate::testkit::node(&t, &t!("catalog-checking")).is_some() && button(&t, &t!("speed-install-all", n = 2)).is_none());
        w.until(&mut app, 60.0, |t| crate::testkit::node(t, &t!("updating-new-mods")).is_some());
        assert!(app.ask.open.is_some() && !app.checking() && app.queue.tasks.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    /// The game's memory is the choice of «Настройки»: what is set now is picked at first, the button asks the same
    /// question, and where nothing can be set here the card says why.
    #[test]
    fn memory_as_in_the_settings() {
        use crate::testkit::{Window, node};
        use egui::accesskit::{Action, ActionRequest, TreeId, TreeUpdate};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("speed-memory");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.play.probed = f64::MAX;
        app.queue.pause();
        let mut w = Window::new(&ctx, 1000.0, 1200.0);
        let show = |app: &mut App, w: &mut Window, launcher: &str, now: Option<u32>, pc: u32| {
            let p = Profile { launcher: launcher.into(), ..crate::testkit::fabric_game() };
            (app.profiles, app.sel) = (vec![p.clone()], 0);
            app.report = Some(Report { profile: p, ..Default::default() });
            app.open_options(crate::game::options::Screen::Speed);
            app.memory_came(now, pc);
            w.settle(app)
        };
        let said = |t: &TreeUpdate, words: &str| t.nodes.iter().any(|(_, n)| n.label().or(n.value()).is_some_and(|l| l.contains(words)));

        let t = show(&mut app, &mut w, "", None, 16384);
        assert!(node(&t, &t!("setup-memory-none")).is_some(), "no installation in the launcher");
        let t = show(&mut app, &mut w, "prism", None, 16384);
        assert!(said(&t, &t!("setup-memory-other", launcher = "Prism Launcher")), "that launcher's own settings");
        let t = show(&mut app, &mut w, "", Some(4096), 0);
        assert!(node(&t, &t!("common-memory-unknown")).is_some(), "the computer's is not known");
        let t = show(&mut app, &mut w, "", Some(12288), 16384);
        assert!(node(&t, &t!("setup-memory-too-much")).is_some());

        // What is set now is picked: there is nothing to set yet.
        let t = show(&mut app, &mut w, "", Some(4096), 16384);
        assert!(node(&t, &t!("setup-memory-is", gb = 4)).is_some_and(|n| n.is_disabled()));
        // An answer about another game, asked before this one was opened, changes nothing.
        app.memory_read((0, Some(2048), 4096));
        assert!(node(&w.settle(&mut app), &t!("setup-memory-is", gb = 4)).is_some());

        let click = |t: &TreeUpdate, label: &str| {
            let (id, _) = t.nodes.iter().find(|(_, n)| n.supports_action(Action::Click) && n.label().is_some_and(|l| l == label)).unwrap_or_else(|| panic!("no «{label}»"));
            vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]
        };
        let set = |app: &mut App, w: &mut Window| {
            let six = w.settle(app).nodes.iter().filter_map(|(_, n)| n.label()).find(|l| l.contains(&t!("setup-memory-gb", gb = 6))).map(String::from).expect("6 GB to pick");
            let t = w.settle(app);
            w.draw_with(app, click(&t, &six));
            let t = w.settle(app);
            w.draw_with(app, click(&t, &t!("setup-memory-set", gb = 6)));
            app.ask.open.take().map(|c| (c.title, c.notes, c.fixes)).expect("asked first")
        };
        let here = set(&mut app, &mut w);
        assert!(matches!(here.2.as_slice(), [Fix::Memory { version, gb: 6 }] if *version == app.profiles[0].id));
        app.close_options();
        app.open_setup_game();
        app.memory_came(Some(4096), 16384);
        assert!(set(&mut app, &mut w) == here, "one question on both pages");

        // In the queue already: not asked for twice.
        let game = crate::queue::Game { root: root.clone(), p: app.profiles[0].clone(), at: None, name: String::new() };
        app.queue.push("Память".to_string().into(), game, here.2, Default::default());
        show(&mut app, &mut w, "", Some(4096), 16384);
        app.setup.memory.pick_gb(6);
        assert!(node(&w.settle(&mut app), &t!("setup-memory-set", gb = 6)).is_some_and(|n| n.is_disabled()));
        let _ = std::fs::remove_dir_all(root);
    }

    /// What is here is not offered, nor what does the same job, nor what does not go with what is here; a mod
    /// switched off is offered to be switched on.
    #[test]
    fn what_to_offer() {
        crate::i18n::set("ru");
        let r = Report {
            items: vec![
                item("lithium.jar", "lithium", "gvQqBUqZ", true),
                item("ferritecore.jar.disabled", "ferritecore", "", false),
                optifine("OptiFine_26.3_HD_U_J1.jar"),
                item("hates-immfast.jar", "hates", "XXXX", true),
            ],
            ..Default::default()
        };
        let h = here(&r);
        let list: Vec<(usize, Remote)> = ["AANobbMI", "sk9rgfiA", "qa2H4BS9", "uXXizFIs", "5ZwdcRci", "NNAgCjsB", "LQ3K71Q1"]
            .iter()
            .map(|p| (at(p), remote(p, if *p == "LQ3K71Q1" { &["XXXX"] } else { &[] })))
            .collect();
        let mut r2 = r.clone();
        r2.items[3].current.as_mut().unwrap().incompatible = vec!["5ZwdcRci".into()];
        let got: Vec<(&str, bool)> = offers(&r2, &h, &list).iter().map(|(i, _, off)| (KNOWN[*i].title, off.is_some())).collect();
        assert_eq!(got, [("FerriteCore", true), ("Entity Culling", false)], "no renderer next to OptiFine, no Canary next to Lithium, nothing that refuses what is here");
        assert!(h.optifine.is_some());
    }

    /// Slipstream and GLA only on a Mac, GLA from macOS 15.4; neither next to a mod that draws through Metal itself.
    #[test]
    fn mods_for_a_mac() {
        let titles = |mac| wanted(&game("fabric"), mac).into_iter().map(|i| KNOWN[i].title).filter(|t| matches!(*t, "Slipstream" | "GLA")).collect::<Vec<_>>();
        assert_eq!(titles(Some((26, 0))), ["Slipstream", "GLA"]);
        assert_eq!(titles(Some((15, 4))), ["Slipstream", "GLA"]);
        assert_eq!(titles(Some((15, 3))), ["Slipstream"], "GLA wants macOS 15.4");
        assert_eq!(titles(Some((0, 0))), ["Slipstream"], "the version not known");
        assert!(titles(None).is_empty(), "Windows and Linux");
        assert_eq!(wanted(&game("forge"), Some((26, 0))).len(), wanted(&game("forge"), None).len() + 2);
        // NeoForge for 1.20.1 takes Forge's: Canary has no build but for Forge.
        let canary = |mc: &str| wanted(&Profile { mc: mc.into(), ..game("neoforge") }, None).contains(&at("qa2H4BS9"));
        assert!(canary("1.20.1") && !canary("1.20.4") && !canary("1.21.1"));
        let list: Vec<(usize, Remote)> = [SLIPSTREAM, GLA, "uXXizFIs"].iter().map(|p| (at(p), remote(p, &[]))).collect();
        let offered = |r: &Report| offers(r, &here(r), &list).iter().map(|(i, _, _)| KNOWN[*i].title).collect::<Vec<_>>();
        assert_eq!(offered(&Report::default()), ["Slipstream", "GLA", "FerriteCore"]);
        for (file, id, project) in [("metallum.jar", "metallum", ""), ("metalrender.jar", "", "V2fEL3PE"), ("pure-metal.jar", "puremetal", "")] {
            let r = Report { items: vec![item(file, id, project, true)], ..Default::default() };
            assert_eq!(offered(&r), ["FerriteCore"], "{file}");
            let off = Report { items: vec![item(file, id, project, false)], ..Default::default() };
            assert_eq!(offered(&off).len(), 3, "{file} switched off");
        }
        // GLA is not in «Поставить все»; nor are «millions of players» said of these two.
        assert!(with_all(SLIPSTREAM) && !with_all(GLA) && with_all("AANobbMI"));
        crate::i18n::set("ru");
        assert!(t!("speed-mods-about", game = "26.3", mac = "no").contains("миллион") && !t!("speed-mods-about", game = "26.3", mac = "yes").contains("миллион"));
    }

    #[test]
    fn what_gets_in_the_way() {
        crate::i18n::set("ru");
        let mut shader = item("shaderpacks/photon.zip", "", "", true);
        shader.kind = Kind::Shader;
        let r = Report {
            items: vec![item("sodium.jar", "sodium", "AANobbMI", true), item("embeddium.jar", "embeddium", "", true), optifine("optifine.jar"), shader],
            ..Default::default()
        };
        let t = troubles(&r, &here(&r));
        assert_eq!(t.len(), 3);
        assert!(t[0].text.contains("OptiFine") && t[0].text.contains("Sodium"));
        assert!(matches!(&t[1].fix, Some((_, Fix::Toggle { path, on: false, .. })) if path == &PathBuf::from("embeddium.jar")), "the second of two for one job goes off");
        assert!(matches!(&t[2].fix, Some((_, Fix::Toggle { kind: Kind::Shader, on: false, .. }))));
    }

    /// One of the two set lower than fits: the card says why the button leaves it so, only then, and changes nothing else.
    #[test]
    fn a_lower_distance_is_explained() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let said = |render: i64, sim: i64| {
            let text = format!("renderDistance:{render}\nsimulationDistance:{sim}\n");
            ctx.enable_accesskit();
            let mut out = ctx.run_ui(Default::default(), |ui| {
                distance_card(ui, &text, 32_600, true, &[]);
            });
            out.textures_delta.clear();
            let tree = out.platform_output.accesskit_update.take().unwrap();
            let has = |words: String| crate::testkit::node(&tree, &words).is_some();
            (has(t!("speed-distance-lower", what = "render")), has(t!("speed-distance-lower", what = "sim")))
        };
        assert_eq!(said(12, 12), (true, false), "16 and 10 fit, the button sets 12 and 10");
        assert_eq!(said(20, 5), (false, true));
        assert_eq!(said(20, 14), (false, false), "both come down to what fits");
        assert_eq!(said(12, 8), (false, false), "nothing to set");
    }

    #[test]
    fn distance_by_memory() {
        assert_eq!(advice(0), None);
        assert_eq!(advice(3990), Some((6, 5)));
        assert_eq!(advice(8030), Some((8, 6)));
        assert_eq!(advice(16_045), Some((12, 8)));
        assert_eq!(advice(32_600), Some((16, 10)));
    }

    /// Each known mod is still on Modrinth under this id and this name, and each offered one has builds for every
    /// loader written here (for 1.21.1, or 1.20.1 for Forge). Needs the network.
    #[test]
    #[ignore]
    fn known_mods_are_on_modrinth() {
        let plain = |s: &str| s.to_lowercase().replace([' ', '-'], "");
        for k in KNOWN.iter() {
            let page = crate::net::modrinth::project_page(k.project).unwrap_or_else(|e| panic!("{}: {e}", k.title));
            // C2ME is shown by its short name.
            let full = if k.title == "C2ME" { "Concurrent Chunk Management Engine" } else { k.title };
            assert!(plain(&page.title).contains(&plain(full)), "{} is called {} now", k.title, page.title);
            for l in k.loaders {
                let p = Profile { mc: if *l == "forge" { "1.20.1" } else { "1.21.1" }.into(), loader: l.to_string(), ..Default::default() };
                let found = crate::net::modrinth::versions(k.project, Kind::Mod, &p).unwrap();
                assert!(!found.is_empty(), "{} has nothing for {l} {}", k.title, p.mc);
            }
        }
        // What NeoForge 1.21.1 gets: Sodium and Lithium; not ScalableLux, out for it only as an alpha.
        let p = Profile { mc: "1.21.1".into(), loader: "neoforge".into(), ..Default::default() };
        let o = ask(&p, "release", None);
        let got: Vec<&str> = o.list.as_ref().unwrap().iter().map(|(i, _)| KNOWN[*i].title).collect();
        assert!(got.contains(&"Sodium") && got.contains(&"Lithium") && !got.contains(&"ScalableLux") && !got.contains(&"Canary"), "{got:?}");
    }
}
