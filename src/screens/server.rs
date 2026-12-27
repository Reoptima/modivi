//! The servers window of «Игра с друзьями»: the game's list and an address typed in, each server asked in the
//! background and its answer held against this game (`game::server`), with a button for what is missing.

#[path = "serverflow.rs"]
mod serverflow;

use crate::game::model::{Choice, Profile};
use crate::game::crash::Refusal;
use crate::game::server::{Check, Loader, Missing, Server, Status, Trouble, Verdict, ask, compare, forge_loader, lacking, plan_missing, protocol, real_mods, refusal_for, same_game, servers, verdict};
use crate::ui::icons::Icon;
use crate::ui::*;
use crate::screens::dialogs::Confirm;
use crate::{App, Msg};
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

/// «Игра с друзьями»: the servers window, and the world given to a friend.
#[derive(Default)]
pub struct Friends {
    servers: Option<Servers>,
    asked: u64, // the last round of questions: answers from an older one are let go
    pub(crate) world: Option<crate::share::world_pack::WorldOut>,
}

/// The servers window: the game's list, and what each server answered.
struct Servers {
    selected: usize,
    scroll: bool,
    requests: Vec<u64>, // one token per immutable address slot; a retry invalidates its earlier answer
    game: (PathBuf, Profile),
    stopped: Arc<AtomicBool>,
    pending: Option<Confirm>,
    list: Vec<Server>,
    answers: Vec<Option<Result<Status, Trouble>>>, // None: still asking
    mine: Option<i64>,                              // this game's network version
    getting: Option<usize>,                         // the server whose missing mods are being looked up
    checks: Option<(u64, Vec<Option<Check>>)>,      // each answer held against this game's mods, for `App::scans`
    refused: Vec<Refusal>,                          // the servers that would not let the game in, by its log
    lacks: Option<(u64, Vec<Vec<Missing>>)>,         // of each server's refusal, the mods this game still lacks
}

impl Drop for Servers {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

/// What happens in the background, told to the window.
pub enum Event {
    Game(u64, Option<i64>, Vec<Refusal>), // this game's network version, read from its jar; who refused it, by its log
    Answer(u64, usize, Result<Status, Trouble>),
    Missing(u64, usize, Result<(Vec<Choice>, Vec<String>), String>), // what to put in for a server, and what Modrinth has not
    World(crate::share::world_pack::WorldEvent),
}

impl App {
    /// Opens the servers window and asks every server in the game's list, all at once, in the background.
    pub(crate) fn open_servers(&mut self) {
        let mut list = servers(&self.root);
        if let Some(old) = &self.friends.servers {
            let typed = old.list.iter().filter(|x| x.name.is_empty() && !list.iter().any(|y| y.address.eq_ignore_ascii_case(&x.address)));
            list.extend(typed.cloned().collect::<Vec<_>>());
        }
        let (root, p) = (self.root.clone(), self.profile().cloned().unwrap_or_default());
        let selected = self.friends.servers.as_ref().and_then(|s| s.list.get(s.selected))
            .and_then(|old| list.iter().position(|x| x.address.eq_ignore_ascii_case(&old.address))).unwrap_or(0);
        self.friends.asked = crate::round();
        let round = self.friends.asked;
        let stopped = Arc::new(AtomicBool::new(false));
        self.friends.servers = Some(Servers { selected, scroll:selected!=0, game:(root.clone(),p.clone()), requests:vec![round;list.len()], stopped: stopped.clone(), pending: None, answers: vec![None; list.len()], list: list.clone(), mine: None, getting: None, checks: None, refused: Vec::new(), lacks: None });
        let send = self.sender();
        std::thread::spawn(move || {
            // The game's jar is big: its version is read here, not on the window's thread.
            let mine = protocol(&root, &p);
            send(Msg::Friends(Event::Game(round, mine, crate::game::crash::refusals(&root))));
            // Eight at a time: a long list must not open a hundred connections at once.
            let all: Vec<usize> = (0..list.len()).collect();
            crate::net::each(&all, 8, |&k| {
                if !stopped.load(Ordering::Relaxed) {
                    send(Msg::Friends(Event::Answer(round, k, ask(&list[k].address, mine.unwrap_or(-1)))));
                }
            });
        });
    }

    /// What came from the background: a server's answer, the mods to put in for one, a world being saved.
    pub(crate) fn friends_event(&mut self, e: Event) {
        match e {
            Event::Game(round, mine, refused) => {
                if let Some(s) = self.friends.servers.as_mut().filter(|_| round == self.friends.asked) {
                    (s.mine, s.refused, s.lacks, s.checks) = (mine, refused, None, None);
                }
            }
            Event::Answer(round, k, mut answer) => {
                let Some(s) = self.friends.servers.as_mut().filter(|s| s.requests.get(k) == Some(&round)) else { return };
                // A server's words often have signs no font has (its own icons): left out, with their spaces.
                if let Ok(st) = &mut answer {
                    let drawn = |s: &str| drawable(&self.ctx, s);
                    (st.motd, st.version) = (drawn(&st.motd), drawn(&st.version));
                    st.players = st.players.iter().map(|p| drawn(p)).filter(|p| !p.is_empty()).collect();
                }
                if let Some(slot) = s.answers.get_mut(k) && slot.is_none() {
                    *slot = Some(answer);
                    s.checks = None;
                }
            }
            Event::Missing(round, k, result) => {
                let Some(s) = self.friends.servers.as_mut().filter(|s| round == self.friends.asked && s.getting == Some(k)) else { return };
                s.getting = None;
                let (choices, not_found) = match result {
                    Ok(found) => found,
                    Err(e) => return self.failed(crate::net::say(&e, "Modrinth"), e),
                };
                let name = s.list.get(k).map(|x| if x.name.is_empty() { x.address.clone() } else { x.name.clone() }).unwrap_or_default();
                let mut notes = vec![t!("server-get-note")];
                if !not_found.is_empty() {
                    let names: Vec<&str> = not_found.iter().map(String::as_str).collect();
                    notes.push(t!("server-get-not-found", n = not_found.len(), names = short_list(&names, 8)));
                }
                if choices.is_empty() {
                    self.log.push(t!("server-get-none"));
                    return;
                }
                s.pending = Some(Confirm { title: t!("server-get-title", server = name), ok: t!("server-get-title.ok"), notes, choices, ..Default::default() });
            }
            Event::World(e) => self.world_event(e),
        }
    }

    /// The windows of «Игра с друзьями».
    pub(crate) fn friends_windows(&mut self, ctx: &egui::Context) {
        self.server_window(ctx);
        self.world_window(ctx);
    }

    fn server_window(&mut self, ctx: &egui::Context) {
        if self.friends.servers.as_ref().is_some_and(|s| s.game.0 != self.root || self.profile().is_some_and(|p| p != &s.game.1)) {
            self.friends.servers = None;
            return;
        }
        if self.ask.open.is_none()
            && let Some(c) = self.friends.servers.as_mut().and_then(|s| s.pending.take())
        {
            self.ask.open = Some(c);
        }
        if self.ask.open.is_some() || self.page.versions_of.is_some() {
            return;
        }
        // The servers' mods held against the game's: once per answer and per scan, not in every frame.
        if let (Some(s), Some(r)) = (&mut self.friends.servers, &self.report)
            && s.checks.as_ref().is_none_or(|c| c.0 != self.scans)
        {
            let mods = |a: &Option<Result<Status, Trouble>>| {
                // Of old Forge's mods the ids are not known: nothing to hold against the server's.
                if r.profile.unconfirmed || r.profile.old_forge() || r.busy_mod().is_some() {
                    return None;
                }
                a.as_ref()?.as_ref().ok()?.mods.as_ref().map(|m| compare(m, r))
            };
            s.checks = Some((self.scans, s.answers.iter().map(mods).collect()));
        }
        // What each server's last refusal named that this game still lacks: once per scan, too.
        if let (Some(s), Some(r)) = (&mut self.friends.servers, &self.report)
            && s.lacks.as_ref().is_none_or(|l| l.0 != self.scans || l.1.len() != s.list.len())
        {
            let lacks = s.list.iter().map(|x| refusal_for(&s.refused, &x.address).map(|f| lacking(f, r)).unwrap_or_default()).collect();
            s.lacks = Some((self.scans, lacks));
        }
        let Some(s) = &self.friends.servers else { return };
        let Some(r) = &self.report else { return };
        let p = &r.profile;
        let (mut close, mut again, mut get, mut versions, mut typed_go, mut refused) = (false, false, None, None, false, None);
        // The address typed in: any server, not only those in the game's list.
        let typed_id = egui::Id::unique("server-typed");
        let mut selected = s.selected;
        let mut retry = false;
        let mut typed = ctx.data(|d| d.get_temp::<String>(typed_id)).unwrap_or_default();
        let shut = dismissible(ctx, "servers", (ctx.content_rect().width() - 72.).clamp(210., 840.), &t!("server-title"), |ui| {
            ui.label(RichText::new(p.label()).weak()).tip(t!("server-about"));
            self.learning.inline(ui, super::tour::Advice::Server);
            ui.add_space(6.0);
            let (ready, enter) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
            crate::ui::level_row(
                ui,
                32.0,
                |_| (),
                |ui| {
                    let field = egui::TextEdit::singleline(&mut typed)
                        .id(typed_id.with("field"))
                        .hint_text(t!("server-address.hint"))
                        .desired_width(f32::INFINITY)
                        .min_size(egui::vec2(0.0, 32.0));
                    let r = ui.add(field).tip(t!("server-address"));
                    name_for_reader(&r, || t!("server-address"));
                    enter.set(r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    ready.set(!typed.trim().is_empty() && s.getting.is_none());
                },
                |ui| {
                    let b = egui::Button::new((icons::atom(Icon::Wifi, 15.), t!("server-address.check"))).min_size(egui::vec2(0.0, 32.0));
                    let b = ui.add_enabled(ready.get(), b);
                    typed_go = ready.get() && (b.clicked() || enter.get());
                },
            );
            ui.add_space(6.0);
            if s.list.is_empty() {
                card(ui, |ui| {
                    ui.label(RichText::new(t!("server-empty")).strong());
                    ui.add(egui::Label::new(t!("server-empty-how")).wrap());
                });
            }
            if !s.list.is_empty() {
                let focused = ctx.memory(|m| m.has_focus(typed_id.with("field")));
                let (k, acts) = serverflow::panel(ui, s, p, self.friends.asked, focused);
                selected = k;
                get = acts.get.then_some(k);
                versions = acts.versions;
                refused = acts.refused.then_some(k);
            }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if !s.list.is_empty() {
                    retry = ui
                        .add_enabled(s.getting.is_none() && s.answers[selected].is_some(), green_button(Icon::Refresh, 15., serverflow::retry()))
                        .clicked();
                }
                again = ui
                    .add_enabled(
                        s.getting.is_none() && s.answers.iter().all(Option::is_some),
                        egui::Button::new((icons::atom(Icon::Refresh, 14.0), if s.list.is_empty() { t!("server-again") } else { serverflow::all() })),
                    )
                    .tip(t!("server-again.tip"))
                    .clicked();
                close = ui.button(t!("common-close")).clicked();
            });
        });
        ctx.data_mut(|d| d.insert_temp(typed_id, typed.clone()));
        if close || shut {
            self.friends.servers = None;
            return;
        }
        if let Some(s) = self.friends.servers.as_mut() {
            s.selected = selected;
            s.scroll = false;
        }
        if retry {
            self.retry_server(selected);
        } else if typed_go {
            self.ask_typed(typed.trim().to_string());
            ctx.data_mut(|d| d.insert_temp(typed_id, String::new()));
        }
        if let Some(k) = get {
            self.get_missing(k);
        }
        if let Some(k) = refused {
            self.get_refused(k);
        }
        if let Some(path) = versions {
            self.open_versions(path);
        }
        if again {
            self.open_servers();
        }
    }

    /// Asks a server by the address typed in (asked again if it is in the list already). It joins the list of the
    /// window, not the game's.
    fn ask_typed(&mut self, address: String) {
        let Some(s) = self.friends.servers.as_mut() else { return };
        let k = match s.list.iter().position(|x| x.address.eq_ignore_ascii_case(&address)) {
            Some(k) => k,
            None => {
                s.list.push(Server { name: String::new(), address });
                s.answers.push(None);
                s.requests.push(0);
                s.list.len() - 1
            }
        };
        s.selected = k;
        s.scroll = true;
        if s.answers[k].is_some() || s.requests[k] == 0 {
            self.retry_server(k);
        }
    }

    fn retry_server(&mut self, k: usize) {
        let Some(s) = self.friends.servers.as_mut() else { return };
        let Some(server) = s.list.get(k) else { return };
        let address = server.address.clone();
        let token = crate::round();
        s.requests[k] = token;
        s.answers[k] = None;
        s.checks = None;
        let mine = s.mine.unwrap_or(-1);
        let stopped = s.stopped.clone();
        let send = self.sender();
        std::thread::spawn(move || {
            if !stopped.load(Ordering::Relaxed) {
                send(Msg::Friends(Event::Answer(token, k, ask(&address, mine))));
            }
        });
    }

    /// Looks up on Modrinth what to put in for the mods server `k` refused this game for, the last time it was joined.
    fn get_refused(&mut self, k: usize) {
        let (Some(s), Some(r)) = (self.friends.servers.as_mut(), &self.report) else { return };
        let Some(missing) = s.lacks.as_ref().and_then(|l| l.1.get(k)).filter(|m| !m.is_empty()).cloned() else { return };
        if s.getting.is_some() || s.pending.is_some() || self.ask.open.is_some() { return; }
        s.getting = Some(k);
        let (round, p) = (self.friends.asked, r.profile.clone());
        self.spawn(move || {
            Msg::Friends(Event::Missing(round, k, plan_missing(&missing, &p)))
        });
    }

    /// Looks up on Modrinth what to put in for the mods server `k` has and this game lacks.
    fn get_missing(&mut self, k: usize) {
        let (Some(s), Some(r)) = (self.friends.servers.as_mut(), &self.report) else { return };
        let Some(Some(Ok(st))) = s.answers.get(k) else { return };
        let Some(mods) = &st.mods else { return };
        let missing = compare(mods, r).missing;
        if s.getting.is_some() || s.pending.is_some() || self.ask.open.is_some() { return; }
        s.getting = Some(k);
        let (round, p) = (self.friends.asked, r.profile.clone());
        self.spawn(move || {
            Msg::Friends(Event::Missing(round, k, plan_missing(&missing, &p)))
        });
    }
}

fn latency(st: &Status) -> String {
    t!("server-ms", ms = st.ms)
}

fn badge(s: &Servers, k: usize, p: &Profile) -> (String, Color32) {
    let check = s.checks.as_ref().and_then(|c| c.1.get(k)?.as_ref());
    let result = match &s.answers[k] {
        None => return (t!("server-asking"), *BLUE),
        Some(Err(_)) => Verdict::Gone,
        Some(Ok(st)) => {
            if !serverflow::version_known(st, s.mine, &p.mc) {
                return (serverflow::unknown(), *ORANGE);
            }
            if !same_game(st, s.mine, &p.mc) {
                return (serverflow::mismatch(), *RED);
            }
            if st.full() {
                return (serverflow::full(), *ORANGE);
            }
            let v = verdict(st, check, s.mine, &p.mc, &p.loader);
            if v == Verdict::In && (st.cut || check.is_none()) { Verdict::Maybe } else { v }
        }
    };
    match result {
        Verdict::In => (t!("server-verdict-in"), *GREEN),
        Verdict::Version => (t!("server-verdict-version"), *GREEN),
        Verdict::Maybe => (t!("server-verdict-maybe"), *ORANGE),
        Verdict::Out => (t!("server-verdict-out"), *RED),
        Verdict::Gone => (t!("server-verdict-gone"), *ORANGE),
    }
}

/// One server's card: its name and address, its verdict, and its answer line by line (or why there is none).
fn server_card(ui: &mut egui::Ui, s: &Servers, k: usize, p: &Profile) -> Acts {
    let answer = s.answers.get(k).and_then(|a| a.as_ref());
    let check = s.checks.as_ref().and_then(|c| c.1.get(k)?.as_ref());
    let lacks = s.lacks.as_ref().and_then(|l| l.1.get(k)).map_or(&[][..], |m| &m[..]);
    let mut acts = match answer {
        None => {
            waiting(ui, &t!("server-asking"));
            Acts::default()
        }
        Some(Err(t)) => {
            let why = match t {
                Trouble::NoName => t!("server-no-name"),
                Trouble::Closed => t!("server-closed"),
                Trouble::Silent => t!("server-silent"),
            };
            line(ui, *RED, &why);
            Acts::default()
        }
        Some(Ok(st)) => answer_ui(ui, st, check, s.mine, p, s.getting == Some(k), s.getting.is_none()),
    };
    // The last time the game joined it, the server did not let it in for mods it lacks: one quiet line and its button.
    if !lacks.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t!("server-refused", n = lacks.len())).weak());
            if s.getting == Some(k) {
                waiting(ui, &t!("server-get-looking"));
            } else {
                acts.refused = ui.add_enabled(s.getting.is_none(), crate::ui::small(egui::Button::new(t!("server-refused-get")))).tip(t!("server-refused-get.tip")).clicked();
            }
        });
    }
    acts
}

/// What the player asked for under a server's answer.
#[derive(Default)]
struct Acts {
    get: bool,                 // put in the missing mods
    versions: Option<PathBuf>, // the other versions of a mod
    refused: bool,             // put in what the server refused the game for last time
}

/// A server's answer, line by line: the game version, who plays, the mods.
fn answer_ui(ui: &mut egui::Ui, st: &Status, check: Option<&Check>, mine: Option<i64>, p: &Profile, getting: bool, available: bool) -> Acts {
    let mut acts = Acts::default();
    // A server behind a proxy may give its version no name the game shows (only colour codes, cleaned away): the
    // same one is then this game's, told by the protocol's number.
    if !serverflow::version_known(st,mine,&p.mc) {
        line(ui,*ORANGE,&serverflow::unknown());
    } else if same_game(st, mine, &p.mc) {
        if !st.names(&p.mc) { line(ui, *GREEN, &same_line(st, &p.mc)); }
    } else if st.version.is_empty() {
        line(ui, *RED, &t!("server-other-game.unnamed", mine = &p.mc));
    } else {
        line(ui, *RED, &t!("server-other-game", theirs = &st.version, mine = &p.mc));
    }
    let full = st.full();
    if !st.players.is_empty() || st.max==0 {
        line(ui, if full { *ORANGE } else { ui.visuals().weak_text_color() }, &players_line(st));
    }
    if full {
        line(ui, *ORANGE, &t!("server-full"));
    }
    let forge_here = forge_loader(&p.loader);
    let theirs = if st.loader == Loader::NeoForge { "NeoForge" } else { "Forge" };
    match (&st.mods, check) {
        (Some(m), _) if !st.cut && real_mods(m) == 0 => line(ui, *GREEN, &t!("server-mods-none")),
        (Some(_), _) if !forge_here => line(ui, *RED, &t!("server-other-loader", theirs = theirs, mine = crate::game::model::loader_name(&p.loader))),
        (Some(_), Some(c)) => {
            if !st.cut && c.missing.is_empty() && c.other.is_empty() {
                line(ui, *GREEN, &t!("server-mods-same", n = c.same));
            }
            if !c.missing.is_empty() {
                let names: Vec<&str> = c.missing.iter().map(|m| m.name.as_str()).collect();
                line(ui, *RED, &t!("server-mods-missing", n = c.missing.len(), names = short_list(&names, 6)));
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    if getting {
                        waiting(ui, &t!("server-get-looking"));
                    } else {
                        acts.get = primary(ui, available, &t!("server-get", n = c.missing.len()), ACCENT).tip(t!("server-get.tip")).clicked();
                    }
                });
            }
            for o in &c.other {
                ui.horizontal(|ui| {
                    bullet(ui, ORANGE);
                    ui.add(egui::Label::new(t!("server-mod-other", name = &o.name, theirs = &o.theirs, ours = &o.ours)).wrap());
                    if crate::ui::small_button(ui, t!("server-mod-versions")).tip(t!("server-mod-versions.tip")).clicked() {
                        acts.versions = Some(o.path.clone());
                    }
                });
            }

        }
        (Some(_),None) => line(ui,*ORANGE,&serverflow::unavailable()),
        _ if st.loader == Loader::NeoForge => tinted(ui,BLUE,|ui|hint(ui, &t!("server-neoforge"))),
        _ => tinted(ui,BLUE,|ui|{
            ui.add(egui::Label::new(serverflow::advice()).wrap()).tip(t!("server-no-mods"));
        }),
    }
    if st.cut { hint(ui, &t!("server-mods-cut")); }
    if !st.motd.is_empty() {
        ui.label(RichText::new(&st.motd).small().italics().weak());
    }
    ui.label(RichText::new(latency(st)).small().weak());
    acts
}

/// The game version, the same as this one (by the network's number): as the server names it when its name holds it,
/// else this game's with the server's own name after it (a proxy names itself: "26.3 (Velocity 3.4.0)").
pub(super) fn example(ui: &mut egui::Ui, p: &Profile) {
    let status = Status { version: p.mc.clone(), online: 4, max: 12, ms: 42, ..Default::default() };
    ui.strong(format!("Evergreen   ·   Minecraft {}   ·   4 / 12", p.mc));
    answer_ui(ui, &status, None, None, p, false, false);
}

fn same_line(st: &Status, mc: &str) -> String {
    match st.version.as_str() {
        "" => t!("server-same-game", version = mc),
        _ if st.names(mc) => t!("server-same-game", version = &st.version),
        server => t!("server-same-game.named", version = mc, server = server),
    }
}

/// Who plays, as the server says it. No places named (0): a server that keeps how many play to itself; an empty one
/// names its places ("0 of 20").
fn players_line(st: &Status) -> String {
    let names = st.players.join(&t!("common-list-sep"));
    match (st.max, st.online, st.players.is_empty()) {
        (0, 0, _) => t!("server-players.hidden"),
        (0, online, true) => t!("server-players.only", online = online),
        (0, online, false) => t!("server-players-names.only", online = online, names = names),
        (max, online, true) => t!("server-players", online = online, max = max),
        (max, online, false) => t!("server-players-names", online = online, max = max, names = names),
    }
}

/// `s` without the letters and signs the window's fonts do not have (as a mod's page does with its text), its spaces
/// tidied again.
fn drawable(ctx: &egui::Context, s: &str) -> String {
    let font = egui::FontId::default();
    let kept: String = s.chars().filter(|&c| c.is_whitespace() || crate::ui::emoji::drawn(c, |c| ctx.fonts_mut(|f| f.has_glyph(&font, c)))).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A coloured dot and a line of words.
fn line(ui: &mut egui::Ui, color: Color32, text: &str) {
    crate::ui::term::point(ui, color, text, |r| r.color(color));
}

#[cfg(test)]
mod tests {
    /// The address typed in takes the room up to its button, and the button ends where the window's content does.
    #[test]
    fn the_address_goes_to_the_edge() {
        use super::*;
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("server-edge");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.friends.servers = Some(Servers { selected:0, scroll:false, requests:vec![], game:(app.root.clone(),Profile::default()), stopped: Default::default(), pending: None, list: vec![], answers: vec![], mine: None,
            getting: None, checks: None, refused: vec![], lacks: None });
        app.report = Some(Default::default());
        let t = crate::testkit::Window::new(&ctx, 900.0, 560.0).settle(&mut app);
        let at = |name: String| crate::testkit::place(&t, &name).unwrap_or_else(|| panic!("no «{name}»"));
        let (field, go) = (at(t!("server-address")), at(t!("server-address.check")));
        assert!((900.0 - go.x1 - field.x0).abs() < 1.0 && (go.x0 - field.x1 - 8.0).abs() < 3.0, "{field:?} {go:?}");
        let _ = std::fs::remove_dir_all(root);
    }

    /// A server's words lose only the signs no font has: the system's emoji stay (not asked for here), as letters do.
    #[test]
    fn stale_server_lookups_do_not_replace_questions() {
        use super::*;
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("server-missing"));
        let stopped = Arc::new(AtomicBool::new(false));
        app.friends.servers = Some(Servers { selected:0, scroll:false, requests:vec![], game:(app.root.clone(),Profile::default()), stopped: stopped.clone(), pending: None, list: vec![], answers: vec![], mine: None,
            getting: Some(1), checks: None, refused: vec![], lacks: None });
        app.ask.open = Some(Default::default());
        app.friends_event(Event::Missing(0, 0, Err("stale".into())));
        assert_eq!(app.friends.servers.as_ref().unwrap().getting, Some(1));
        app.friends_event(Event::Missing(0, 1, Err("offline".into())));
        assert!(app.ask.open.is_some() && app.friends.servers.as_ref().unwrap().getting.is_none());
        app.friends.servers = None;
        assert!(stopped.load(Ordering::Relaxed));
    }

    #[test]
    fn only_what_can_be_drawn() {
        let ctx = egui::Context::default();
        crate::i18n::fonts(&ctx, "ru");
        // The frame's new textures are not drawn here: say so, or egui's debug check complains.
        ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
        assert_eq!(super::drawable(&ctx, "Мини-игры 🎉🎉  каждый день"), "Мини-игры каждый день");
        assert_eq!(super::drawable(&ctx, "Play now!"), "Play now!");
        crate::ui::setup(&ctx);
        ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
        assert_eq!(super::drawable(&ctx, "Мини-игры \u{E000}  каждый день"), "Мини-игры каждый день");
    }

    /// A server with nobody on it says how many it lets in: "0 of 20". "0 of 0" is a server that keeps the number to
    /// itself, and is said so; one that names players but no places, without "of 0".
    #[test]
    fn players_as_the_server_says() {
        crate::i18n::set("ru");
        let st = |online, max, players: &[&str]| crate::game::server::Status { online, max, players: players.iter().map(|p| p.to_string()).collect(), ..Default::default() };
        assert_eq!(super::players_line(&st(0, 20, &[])), "Играют: 0 из 20.");
        assert_eq!(super::players_line(&st(2, 20, &["Steve", "Alex"])), "Играют: 2 из 20 — Steve, Alex.");
        assert_eq!(super::players_line(&st(0, 0, &["Сайт: example.org"])), t!("server-players.hidden"));
        assert_eq!(super::players_line(&st(5, 0, &[])), "Играют: 5.");
        assert_eq!(super::players_line(&st(5, 0, &["Steve"])), "Играют: 5 — Steve.");
    }

    /// The same game version, said in its numbers: as the server names it when its name holds them, else this game's
    /// with the server's name after it.
    #[test]
    fn the_same_version_in_numbers() {
        crate::i18n::set("ru");
        let st = |version: &str| crate::game::server::Status { version: version.into(), protocol: 777, ..Default::default() };
        assert_eq!(super::same_line(&st("Paper 26.3"), "26.3"), "Версия игры та же: Paper 26.3.");
        assert_eq!(super::same_line(&st("26.3"), "26.3"), "Версия игры та же: 26.3.");
        assert_eq!(super::same_line(&st("Velocity 3.4.0"), "26.3"), "Версия игры та же: 26.3 (Velocity 3.4.0).");
        assert_eq!(super::same_line(&st(""), "26.3"), "Версия игры та же: 26.3.");
    }

    use eframe::egui;
}
