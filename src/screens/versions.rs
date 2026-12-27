//! The window with the versions of a project that fit the game. For an installed file: newer than the one installed,
//! the one installed, older; for a project not in the game yet (opened on its page by «Другие версии», or by
//! «Поставить» when a variant is to be chosen), all of them, «советую» by the one «Поставить» takes. One number a
//! line: the files of one number are its variants (`game::variants`), picked on the right. Beside the list, what the
//! version picked brings, or what going back to it takes away (each version's notes, as Modrinth sends them with the
//! list), and under that the one button that does it.

use crate::App;
use crate::apply::Fix;
use crate::game::model::{Kind, Remote};
use crate::game::variants;
use crate::screens::mod_page::{News, Versions, news_ui};
use crate::ui::*;
use eframe::egui::{self, Button, RichText, Sense, vec2};
use std::path::PathBuf;

/// The window open: the file (or the project), its versions once they come, the one picked, the tick under its
/// button («Закрепить» under «Вернуть», «Не обновлять автоматически» under «Поставить»), and a version on its way in.
pub(crate) struct Shown {
    round: u64,
    profile: crate::game::model::Profile,
    original: Option<String>,
    pub(crate) path: Option<PathBuf>, // the file installed; none: the project is not in the game yet
    project: String,
    kind: Kind,
    title: String, // the project's name: a variant is what its version's name has besides
    pub(crate) list: Option<Versions>,
    number: Option<String>,  // the version number picked; none: the first one (`first`, or the one «Поставить» takes)
    variant: Option<String>, // the version picked among that number's variants; none: the same as installed, if any
    pin: bool,
    news: bool, // what changed in the versions was read for this window, and goes with it
}

/// Where the versions stand against the one installed: each part newest first, as Modrinth sends them.
#[derive(Debug, PartialEq)]
pub(crate) struct Split {
    newer: Vec<usize>,
    now: Option<usize>,
    older: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Newer,
    Now,
    Older,
}

impl Split {
    fn place(&self, i: usize) -> Place {
        if self.now == Some(i) {
            Place::Now
        } else if self.newer.contains(&i) {
            Place::Newer
        } else {
            Place::Older
        }
    }
}

/// The versions split by the one installed: it is found by its id; when it is not among them (made for another game),
/// by its date.
fn split(list: &[Remote], have: &Remote) -> Split {
    let mut s = Split { newer: Vec::new(), now: None, older: Vec::new() };
    for (i, v) in list.iter().enumerate() {
        if !have.version_id.is_empty() && v.version_id == have.version_id {
            s.now = Some(i);
        } else if v.date > have.date {
            s.newer.push(i);
        } else {
            s.older.push(i);
        }
    }
    s
}

/// The version picked when the window opens: the update Modivi offers (`offered`, its id), else the newest normal
/// version above the one installed, else the newest of all.
fn first(list: &[Remote], s: &Split, offered: Option<&str>) -> Option<usize> {
    offered
        .and_then(|id| list.iter().position(|v| v.version_id == id))
        .or_else(|| s.newer.iter().copied().find(|&i| list[i].channel == "release"))
        .or(if list.is_empty() { None } else { Some(0) })
}

/// The dates whose versions the right side shows, after the first and up to the second: for a newer version, all it
/// brings since the one installed; for an older one, all that would go (the versions after it, the installed one too);
/// for the installed one, its own notes.
fn between(list: &[Remote], have: &Remote, s: &Split, i: usize) -> (String, String) {
    let v = &list[i];
    match s.place(i) {
        Place::Newer => (have.date.clone(), v.date.clone()),
        Place::Older => (v.date.clone(), have.date.clone()),
        Place::Now => (list.iter().map(|o| &o.date).filter(|d| **d < v.date).max().cloned().unwrap_or_default(), v.date.clone()),
    }
}

/// A test version's word and what it means, for «бета» and «альфа»; none for a normal one.
fn trial(channel: &str) -> Option<(String, String)> {
    match channel {
        "beta" => Some((t!("versions-beta"), t!("versions-beta.tip"))),
        "alpha" => Some((t!("versions-alpha"), t!("versions-alpha.tip"))),
        _ => None,
    }
}

/// One version number in the list: its name, and under it the day, «бета» or «альфа», and `more` («6 вариантов»,
/// «советую»). The one picked is tinted and edged in green, like a picked chip. A screen reader hears its name, kind
/// and day, `more`, and whether it is picked.
fn row(ui: &mut egui::Ui, v: &Remote, picked: bool, more: &str) -> egui::Response {
    let back = ui.painter().add(egui::Shape::Noop);
    let word = trial(&v.channel);
    let inner = ui.scope_builder(egui::UiBuilder::new().sense(Sense::click()), |ui| {
        ui.style_mut().interaction.selectable_labels = false; // a click on the words picks the row
        egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 7)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let room = (ui.available_width() - 22.0).max(20.0);
            ui.allocate_ui(vec2(room,0.0), |ui| { ui.add(egui::Label::new(RichText::new(&v.version).strong()).truncate()); });
            ui.horizontal(|ui| {
                ui.label(RichText::new(day(&v.date)).weak());
                if let Some((w, _)) = &word {
                    pill(ui, w, ORANGE.gamma_multiply(0.2), *ORANGE);
                }
                if !more.is_empty() {
                    ui.label(RichText::new(more).weak());
                }
            });
        });
    });
    let mut resp = inner.response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if let Some((_, tip)) = &word {
        resp = resp.tip(tip.as_str());
    }
    if resp.clicked() {
        kick(ui.ctx(), resp.id);
    }
    // Playful: one just picked has its frame snap on from a little bigger.
    let grow = snap(ui.ctx(), resp.id, picked).unwrap_or(0.0);
    let vis = ui.visuals();
    let (fill, edge) = if picked {
        (chosen_fill(vis), egui::Stroke::new(1.0, *GREEN))
    } else if resp.hovered() {
        (vis.widgets.hovered.weak_bg_fill, egui::Stroke::NONE)
    } else {
        (vis.faint_bg_color, egui::Stroke::NONE)
    };
    ui.painter().set(back, egui::epaint::RectShape::new(resp.rect.expand(grow), 10.0, fill, edge, egui::StrokeKind::Inside));
    let name = t!("versions-row", version = &v.version, tag = tag(&v.channel), date = day(&v.date));
    let name = if more.is_empty() { name } else { format!("{name}, {more}") };
    if picked {
        let mark = egui::Rect::from_center_size(resp.rect.right_center() - vec2(20.0, 0.0), vec2(16.0,16.0));
        crate::ui::icons::paint(ui.painter(), mark, Icon::Check, *GREEN);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, picked, &name));
    resp
}

/// The list in its three parts (one, for a project not installed), a number a line (`more`: what each says besides).
/// The one clicked. `show`: the one picked is scrolled into sight (when the window opens).
fn list_ui(ui: &mut egui::Ui, vs: &[Remote], more: &[String], s: &Split, at: usize, show: bool, installed: bool) -> Option<usize> {
    let mut out = None;
    let mut part = |ui: &mut egui::Ui, title: String, idx: &[usize]| {
        if idx.is_empty() {
            return;
        }
        ui.label(RichText::new(title).weak());
        for &i in idx {
            let r = row(ui, &vs[i], i == at, &more[i]);
            if show && i == at {
                r.scroll_to_me(Some(egui::Align::Center));
            }
            if r.clicked() {
                out = Some(i);
            }
        }
        ui.add_space(8.0);
    };
    if installed {
        part(ui, t!("versions-newer", n = s.newer.len()), &s.newer);
        part(ui, t!("versions-now"), s.now.as_slice());
        part(ui, t!("versions-older"), &s.older);
    } else {
        part(ui, t!("versions-all"), &(0..vs.len()).collect::<Vec<_>>());
    }
    out
}

/// What the right side shows: the number picked, its variants, the one picked of them, against what is installed.
struct Side<'a> {
    vs: &'a [Remote],
    group: &'a [usize],       // the number's versions: its variants (one, mostly)
    pick: Option<usize>,      // the one picked of them; none: a variant is still to be chosen
    have: Option<&'a Remote>, // the one installed; none: the project is not in the game yet
    place: Place,             // the number against the one installed
    advised: bool,            // not installed: the number «Поставить» takes
    title: &'a str,
    rollback: bool,
    span: (String, String), // the dates whose notes are shown (`between`)
}

/// What was pressed on the right side.
enum Press {
    Variant(String), // a variant picked: its version's id
    Go,              // the button: update, go back, put in
}

/// What the version picked brings or takes away, its variants to pick from, then its button: «Обновить до …» (green
/// only for a normal version), «Вернуть старую …» with the tick to pin it, «Поставить эту версию» with the tick not to
/// update it by itself (for another than the one «Поставить» takes), or a word that it is the one installed.
fn side_ui(ui: &mut egui::Ui, side: &Side, news: Option<&Result<Vec<News>, String>>, pin: &mut bool, can: bool, height: f32) -> Option<Press> {
    let v = &side.vs[side.pick.unwrap_or(side.group[0])];
    let head = match (side.have, side.place) {
        (Some(_), Place::Newer) => t!("versions-brings", version = &v.version),
        (Some(_), Place::Older) if side.rollback => t!("versions-changes", version = &v.version),
        (Some(_), Place::Older) => t!("versions-takes", version = &v.version),
        _ => t!("versions-own", version = &v.version),
    };
    ui.add(egui::Label::new(RichText::new(head).strong().size(16.0)).wrap());
    ui.add_space(4.0);
    let several = side.group.len() > 1;
    let room = height - if side.rollback { 40.0 } else { 96.0 } - if several { 34.0 + 26.0 * side.group.len() as f32 } else { 0.0 };
    egui::ScrollArea::vertical().id_salt(("versions-news", &v.version)).max_height(room.max(80.0)).auto_shrink([false, true]).roomy(ui, |ui| {
        // Never a failure here: the window's own list is the news (`versions_came`), so there is nothing to ask again.
        if side.rollback {
            hint(ui, &t!("versions-author"));
            super::mod_page::selected_news(ui, news, v);
            ui.add_space(10.0);
            tinted(ui, BLUE, |ui| point(ui, BLUE, t!("versions-pending")));
        } else {
            news_ui(ui, news, &side.span.0, &side.span.1, &v.changelog);
        }
    });
    ui.add_space(8.0);
    let mut out = None;
    if several {
        // The files of this number: which one is the player's to say (Lite for a weak computer, a day counted from 1).
        ui.label(RichText::new(t!("versions-variant")).strong());
        for &j in side.group {
            if ui.radio(side.pick == Some(j), variants::label(&side.vs[j], side.title)).clicked() {
                out = Some(Press::Variant(side.vs[j].version_id.clone()));
            }
        }
        if side.pick.is_none() {
            ui.label(RichText::new(t!("versions-variant.pick")).color(ORANGE));
        }
        ui.add_space(6.0);
    }
    let can = can && side.pick.is_some();
    let word = trial(&v.channel);
    let now = side.have.is_some_and(|h| h.version_id == v.version_id);
    let mut pressed = false;
    match (side.have, side.place) {
        (None, _) => {
            let text = t!("versions-install");
            let b = if word.is_some() { Button::new((crate::ui::icons::atom(Icon::Down, 15.0), text)) } else { green_button(Icon::Down, 15.0, text) };
            pressed = ui.add_enabled(can, b).clicked();
            if !side.advised {
                tick(ui, pin, t!("versions-hold")).tip(t!("versions-hold.tip"));
            }
        }
        (Some(_), Place::Now) if now => {
            ui.horizontal(|ui| {
                crate::ui::icons::show(ui, Icon::Check, 16.0, GREEN);
                ui.label(RichText::new(t!("versions-is-now")).color(GREEN));
            });
        }
        (Some(_), Place::Now) => {
            let text = t!("versions-variant.switch", variant = variants::label(v, side.title));
            pressed = ui.add_enabled(can, Button::new((crate::ui::icons::atom(Icon::Up, 15.0), text))).clicked();
        }
        (Some(_), Place::Newer) => {
            let text = t!("versions-update", version = &v.version);
            // Green asks to press it: only for a normal version. A test one is there for those who want it.
            let b = if word.is_some() { Button::new((crate::ui::icons::atom(Icon::Up, 15.0), text)) } else { green_button(Icon::Up, 15.0, text) };
            pressed = ui.add_enabled(can, b).clicked();
        }
        (Some(_), Place::Older) if side.rollback => {}
        (Some(_), Place::Older) => {
            let b = Button::new((crate::ui::icons::atom(Icon::Undo, 15.0), t!("versions-back", version = &v.version)));
            pressed = ui.add_enabled(can, b).tip(t!("versions-back.tip")).clicked();
            tick(ui, pin, t!("versions-pin"));
        }
    }
    // A test version says what it is under its button, not only in a hint on its row.
    if let Some((_, what)) = word.filter(|_| !now) {
        ui.add(egui::Label::new(RichText::new(what).color(ORANGE)).wrap());
    }
    if pressed { Some(Press::Go) } else { out }
}

impl App {
    /// Opens the window with the versions of an installed file, and asks Modrinth for them.
    pub(crate) fn open_versions(&mut self, path: PathBuf) {
        let found = self.report.as_ref().and_then(|r| {
            let it = r.items.iter().find(|it| it.path == path)?;
            let title = it.project.as_ref().map_or_else(|| it.name().to_string(), |p| p.title.clone());
            Some((it.kind, it.current.as_ref()?.project.clone(), title))
        });
        if let Some((kind, project, title)) = found {
            self.show_versions(Some(path), project, kind, title, None);
        }
    }

    /// Opens the window for a project not in the game yet: «Другие версии» on its page, or «Поставить» with a variant
    /// to choose (`list`: the versions the page has read already, shown at once).
    pub(crate) fn open_versions_of(&mut self, project: String, kind: Kind, title: String, list: Option<Versions>) {
        self.show_versions(None, project, kind, title, list);
    }

    fn show_versions(&mut self, path: Option<PathBuf>, project: String, kind: Kind, title: String, list: Option<Versions>) {
        let Some(p) = self.report.as_ref().map(|r| r.profile.clone()) else { return };
        // A list the page read has no notes of what changed: they come with the list asked for here.
        let list = list.filter(|l| l.is_ok());
        let round = crate::round();
        let original = path.as_ref().and_then(|path| self.report.as_ref()?.items.iter().find(|it| &it.path == path).map(|it| it.local.sha1.clone()));
        let shown = Shown { round, profile: p.clone(), original, path, project: project.clone(), kind, title, list, number: None, variant: None, pin: true, news: false };
        self.page.versions_of = Some(shown);
        self.spawn(move || crate::Msg::Page(crate::screens::mod_page::Msg::ModVersions(round, project.clone(), crate::net::modrinth::versions(&project, kind, &p))));
    }

    /// The versions came, each with what changed in it: the notes are made ready to show once, as for an update.
    pub(crate) fn versions_came(&mut self, round: u64, project: String, list: Versions) {
        if !self.page.versions_of.as_ref().is_some_and(|w| w.round == round && w.project == project) {
            return;
        }
        let mut read = false;
        // In place of what is there, unless it is the same news read already: a failure from before goes.
        if let Ok(vs) = &list
            && !matches!(self.page.news.get(&project), Some(Ok(_)))
        {
            let news = self.news_of(vs.clone());
            self.page.news.insert(project, Ok(news));
            read = true;
        }
        if let Some(w) = &mut self.page.versions_of {
            w.list = Some(list);
            w.news |= read;
        }
    }

    /// Closes the window. The notes read for it go too, unless an update shown on the page needs them.
    pub(super) fn close_versions(&mut self) {
        let Some(w) = self.page.versions_of.take() else { return };
        let needed = |p: &str| self.report.iter().flat_map(|r| &r.items).any(|it| it.update.is_some() && it.current.as_ref().is_some_and(|c| c.project == p));
        if w.news && !needed(&w.project) {
            self.forget_news(&w.project);
        }
    }

    /// «Не обновлять автоматически» for a version picked by hand, once its file is in: pinned as a step of the batch that put it in
    /// (the newest, when it is the one that brought this file), so «Вернуть» of that change takes the pin away too; it
    /// stayed, and the mod back at its other version was held for ever.
    fn pin_come(&mut self, new: &std::path::Path) {
        let Some(it) = self.report.as_ref().and_then(|r| r.items.iter().find(|it| it.path == new)).cloned() else { return };
        if let Some(step) = crate::game::care::pin_step(&self.root, &it) {
            let file = crate::game::changes::name(new);
            let brought = |b: &crate::game::changes::Batch| b.steps.iter().any(|s| s.dir == it.kind.dir() && s.base.is_none() && s.new.as_deref() == Some(file.as_str()));
            if let Some(b) = crate::game::changes::newest(&self.root).filter(brought) {
                crate::game::changes::add_step(&b.path, step);
            }
        }
        if let Some(r) = self.report.as_mut() {
            crate::game::care::hold(&self.root, r); // its update goes from the list at once
        }
    }

    /// The versions window: the list on the left (above, in a narrow window), the version picked on the right.
    pub(crate) fn versions_window(&mut self, ctx: &egui::Context, fixes: &mut Vec<Fix>) {
        // A version on its way in: once it is in, it is pinned if asked and its window (if still open) closes; if the
        // question before it was cancelled (or it failed), the window stays as it was. Known by its file's SHA-1, which
        // the check of the game reads itself: Modrinth may not answer after it, and the pin must not wait for that.
        if let Some((of, sha1, pin)) = self.page.going.clone() {
            let came = self.report.as_ref().and_then(|r| r.items.iter().find(|it| it.local.sha1 == sha1).map(|it| it.path.clone()));
            if let Some(new) = came {
                self.page.going = None;
                if pin {
                    self.pin_come(&new);
                }
                if self.page.versions_of.as_ref().is_some_and(|w| w.project == of) {
                    self.close_versions();
                }
                return;
            }
            if !(self.queue.busy_with(&self.root) || self.ask.open.is_some() || self.checking()) {
                self.page.going = None;
            }
        }
        let on_its_way = self.page.going.is_some();
        let Some((path, project, kind, title)) = self.page.versions_of.as_ref().map(|w| (w.path.clone(), w.project.clone(), w.kind, w.title.clone())) else { return };
        let Some(r) = self.report.as_ref() else { return };
        if self.page.versions_of.as_ref().is_some_and(|w| w.profile != r.profile || w.path.as_ref().is_some_and(|path| {
            !on_its_way && !r.items.iter().any(|it| it.path == *path && w.original.as_ref() == Some(&it.local.sha1)
                && it.current.as_ref().is_some_and(|v| v.project == w.project))
        })) {
            self.close_versions();
            return;
        }
        let channel = r.channel.clone();
        let (have, offered) = match &path {
            Some(path) => {
                let Some(it) = r.items.iter().find(|it| &it.path == path) else {
                    // The old file goes before the new one is known (the first scans after a change do not ask Modrinth yet).
                    if !on_its_way {
                        self.close_versions();
                    }
                    return;
                };
                let held = r.pins.held.get(path);
                (Some(it.current.clone().unwrap_or_default()), it.update.as_ref().or(held).or(it.other_variant.as_ref()).map(|u| u.version_id.clone()))
            }
            None => (None, None),
        };
        let screen = ctx.content_rect();
        let width = (screen.width() - 80.0).min(960.0);
        let two = width >= 760.0;
        let room = (screen.height() - 230.0).clamp(130.0, 380.0);
        let source = path.as_ref().and_then(|path| r.items.iter().position(|it| &it.path == path));
        let why = source.and_then(|i| r.problems(i).find(|issue| super::replacement::subject(issue, &r.items) == Some(i))
            .map(|issue| super::replacement::reason(issue, &r.items[i], r)));
        let can = !self.checking();
        let crate::screens::mod_page::Pages { versions_of, news, going, .. } = &mut self.page;
        let Some(w) = versions_of else { return };
        let (mut go, mut close, mut again) = (None, false, false);
        let closed = dismissible(ctx, "versions", width, &t!("versions-title", name = &title), |ui| {
            if let Some(v) = &have {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{} · {}", t!("versions-now"), v.version));
                    hint(ui, why.as_deref().unwrap_or_else(|| ts!("versions-hint")));
                });
            } else {
                hint(ui, &t!("versions-hint.new"));
            }
            let mut choose = false;
            ui.add_space(8.0);
            match &w.list {
                None => waiting(ui, &t!("versions-loading")),
                Some(Err(e)) => {
                    again = crate::ui::failure(ui, &t!("versions-failed", error = crate::net::say(e, "Modrinth")), e, true);
                }
                Some(Ok(vs)) if vs.is_empty() => hint(ui, &t!("versions-none")),
                Some(Ok(vs)) => {
                    // A number a line: the installed variant stands for its number, the first for the others.
                    let groups = variants::numbers(vs, &title);
                    let mine = |g: &Vec<usize>| *g.iter().find(|&&j| have.as_ref().is_some_and(|h| vs[j].version_id == h.version_id)).unwrap_or(&g[0]);
                    let reps: Vec<Remote> = groups.iter().map(|g| vs[mine(g)].clone()).collect();
                    let s = match &have {
                        Some(h) => split(&reps, h),
                        None => Split { newer: Vec::new(), now: None, older: (0..reps.len()).collect() },
                    };
                    let advised = variants::advised(vs, &groups, |c| crate::net::modrinth::offered(&channel, c));
                    let group_of = |id: &str| groups.iter().position(|g| g.iter().any(|&j| vs[j].version_id == id));
                    let at = w
                        .number
                        .as_ref()
                        .and_then(|n| groups.iter().position(|g| &vs[g[0]].version == n))
                        .or_else(|| match &have {
                            Some(_) => first(&reps, &s, offered.as_deref().and_then(group_of).map(|g| reps[g].version_id.as_str())),
                            None => advised,
                        })
                        .unwrap_or(0);
                    // The first picked is kept: the list is scrolled to it once, and it stays picked when the update offered changes.
                    let scroll = egui::Id::unique(("version-scroll", w.round));
                    let show = w.number.is_none() || ctx.data_mut(|d| d.remove_temp::<bool>(scroll)).unwrap_or(false);
                    if show {
                        w.number = Some(vs[groups[at][0]].version.clone());
                    }
                    let group = &groups[at];
                    // Of several variants: the one picked, else the same as installed; for a project not in the
                    // game, nothing until one is picked.
                    let pick = match group.as_slice() {
                        [one] => Some(*one),
                        _ => w
                            .variant
                            .as_ref()
                            .and_then(|id| group.iter().copied().find(|&j| &vs[j].version_id == id))
                            .or_else(|| have.as_ref().and_then(|h| variants::same(vs, group, h, &title))),
                    };
                    let more: Vec<String> = groups
                        .iter()
                        .enumerate()
                        .map(|(g, m)| {
                            let n = (m.len() > 1).then(|| t!("versions-variants", n = m.len()));
                            let advise = (have.is_none() && Some(g) == advised).then(|| t!("versions-advised"));
                            n.into_iter().chain(advise).collect::<Vec<_>>().join(" · ")
                        })
                        .collect();
                    let span = match &have {
                        Some(h) => between(&reps, h, &s, at),
                        None => between(&reps, &reps[at], &Split { newer: Vec::new(), now: Some(at), older: Vec::new() }, at),
                    };
                    let place = if have.is_some() { s.place(at) } else { Place::Newer };
                    let rollback = kind == Kind::Mod && have.is_some() && place == Place::Older;
                    let side = Side { rollback, vs, group, pick, have: have.as_ref(), place, advised: Some(at) == advised, title: &title, span };
                    let notes = news.get(&project);
                    let can = can && going.is_none();
                    let installed = have.is_some();
                    let mut clicked = None;
                    let mut pressed = None;
                    // Long titles and variant lists must leave room for the actions below.
                    let used = ui.cursor().top() - ui.min_rect().top();
                    let available = (screen.height() - used - 124.0).max(80.0);
                    egui::ScrollArea::vertical().id_salt(("versions-body", w.round, at)).max_height(available).auto_shrink([false, true]).roomy(ui, |ui| {
                        if two {
                            ui.horizontal_top(|ui| {
                                let side_w = (ui.available_width()*0.33).min(320.0);
                                ui.allocate_ui_with_layout(vec2(side_w, room), egui::Layout::top_down(egui::Align::Min), |ui| {
                                    ui.set_width(side_w);
                                    if installed { hint(ui, &r.profile.label()); }
                                    egui::ScrollArea::vertical().id_salt("versions-list").max_height(room).roomy(ui, |ui| clicked = list_ui(ui, &reps, &more, &s, at, show, installed));
                                });
                                let start = ui.cursor().min + vec2(5.0, 0.0);
                                ui.painter().line_segment([start, start + vec2(0.0, ui.min_rect().height().min(room))], ui.visuals().widgets.noninteractive.bg_stroke);
                                ui.add_space(14.0);
                                ui.vertical(|ui| pressed = side_ui(ui, &side, notes, &mut w.pin, can, room));
                            });
                        } else {
                            // Narrow: the list above, what the version picked brings under it.
                            let list = (room * 0.4).max(120.0);
                            egui::ScrollArea::vertical().id_salt("versions-list").max_height(list).roomy(ui, |ui| clicked = list_ui(ui, &reps, &more, &s, at, show, installed));
                            ui.separator();
                            pressed = side_ui(ui, &side, notes, &mut w.pin, can, room - list);
                        }
                    });
                    if rollback {
                        choose = true;
                        ui.separator();
                        ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), egui::Layout::right_to_left(egui::Align::Center), |ui| crate::ui::in_order(ui, |ui| {
                            close = ui.button(t!("common-cancel")).clicked();
                            let label = t!("versions-choose", version = &side.vs[side.pick.unwrap_or(side.group[0])].version);
                            if ui.add_enabled(can && pick.is_some(), green_button(Icon::Right,15.0,label)).clicked() {
                                pressed = Some(Press::Go);
                            }
                        }));
                    }
                    if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)) {
                        clicked = Some((at+1).min(groups.len()-1));
                    } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)) {
                        clicked = Some(at.saturating_sub(1));
                    }
                    if let Some(i) = clicked {
                        ctx.data_mut(|d| d.insert_temp(scroll, true));
                        (w.number, w.variant) = (Some(vs[groups[i][0]].version.clone()), None);
                    }
                    match pressed {
                        Some(Press::Variant(id)) => w.variant = Some(id),
                        Some(Press::Go) => {
                            // Pinned once in: an older version gone back to (if ticked), or one put in that «Поставить»
                            // would not take (if ticked: «Не обновлять автоматически»).
                            let pin = w.pin && if installed { place == Place::Older } else { Some(at) != advised };
                            go = pick.map(|j| (vs[j].clone(), pin, place));
                        }
                        None => {}
                    }
                }
            }
            ui.add_space(10.0);
            if !choose { close = ui.button(t!("common-close")).clicked(); }
        });
        let mut install = None;
        if let Some((v, pin, place)) = go {
            // Asked about first, as every update and every «Поставить»; the window waits under the question.
            let back = kind == Kind::Mod && have.as_ref().is_some_and(|h| place == Place::Older || (v.version != h.version && v.date <= h.date));
            *going = Some((project.clone(), v.sha1.clone(), pin && !back));
            match path {
                Some(old) if back => {
                    if let Some(f) = r.items.iter().find(|it| it.path == old)
                        .and_then(|it| crate::game::rollback::Request::make(it, &r.profile, v, true))
                    {
                        fixes.push(f);
                    } else {
                        *going = None;
                        self.log.push(t!("versions-unchecked"));
                    }
                }
                Some(old) => fixes.push(Fix::Update { kind, old, new: v }),
                None => install = Some(v.version_id),
            }
        }
        // Closed while its version waits (for the game to close, for «Продолжить»): it goes on waiting without the
        // window, which would hold the whole window under it till then.
        let leave = closed || close;
        if again && !leave {
            let path = w.path.clone();
            self.show_versions(path, project, kind, title, None);
            return;
        }
        if let Some(version) = install {
            self.install_checked(project, kind, title, Some(version), fixes);
        }
        if leave {
            self.close_versions();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(id: &str, channel: &str, date: &str) -> Remote {
        Remote { version_id: id.into(), version: id.into(), channel: channel.into(), date: date.into(), ..Default::default() }
    }

    #[test]
    fn manual_rollback_always_asks_and_ignores_old_replies() {
        check_manual_rollback(1280.0, 820.0, "Lib".into(), &[]);
        check_manual_rollback(800.0, 500.0, "Long Fabric Library for Minecraft and Friends ".repeat(3), &["Lite", "Ultra", "Extreme"]);
    }

    fn check_manual_rollback(width: f32, height: f32, title: String, variants: &[&str]) {
        use crate::game::model::Report;
        use crate::testkit;
        use egui::accesskit::{Action, ActionRequest, Role, TreeId};
        let root = testkit::game_folder("rollback-manual");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let p = testkit::fabric_game();
        app.profiles = vec![p.clone()];
        let mut it = testkit::fabric_mod("mods/a.jar", "Lib", "2.0", &[], &[]);
        it.path = root.join(&it.path);
        it.local.sha1 = "a".repeat(40);
        let old = Remote { project: "project".into(), version: "2.0".into(), version_id: "new".into(), date: "2026-02-01".into(), sha1: it.local.sha1.clone(), ..Default::default() };
        let earlier = Remote { version: "1.0".into(), version_id: "old".into(), date: "2026-01-01".into(), sha1: "b".repeat(40), ..old.clone() };
        let mut list = vec![earlier.clone()];
        list.extend(variants.iter().map(|&name| Remote { name: name.into(), version_id: name.into(), ..earlier.clone() }));
        it.current = Some(old);
        app.ask.precheck = false;
        app.page.versions_of = Some(Shown { round: 20, profile: p.clone(), original: Some(it.local.sha1.clone()), path: Some(it.path.clone()),
            project: "project".into(), kind: Kind::Mod, title, list: Some(Ok(list)), number: None, variant: None, pin: true, news: false });
        app.versions_came(19, "project".into(), Ok(vec![]));
        app.report = Some(Report { profile: p, items: vec![it], online: Some(String::new()), channel: "release".into(), ..Default::default() });
        let mut window = testkit::Window::new(&ctx, width, height);
        let tree = window.settle(&mut app);
        let label = t!("versions-choose", version = "1.0");
        let visible = |tree: &egui::accesskit::TreeUpdate, name: &str| {
            let b = testkit::node(tree, name).unwrap().bounds().unwrap();
            assert!(b.x0 >= 0.0 && b.y0 >= 0.0 && b.x1 <= width as f64 && b.y1 <= height as f64, "{name} {b:?}");
        };
        visible(&tree, &label);
        visible(&tree, &t!("common-cancel"));
        testkit::read_in_order(&mut window, &mut app, &label);
        let id = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(&label)).unwrap().0;
        window.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })]);
        let ask = app.ask.open.as_ref().unwrap();
        assert!(matches!(&ask.choices[0].fix, Fix::Rollback(_)));
        assert_eq!(ask.warn, [t!("versions-risk")]);
        let tree = window.settle(&mut app);
        assert!(testkit::node(&tree, &t!("versions-choose", version = "1.0")).is_none());
        visible(&tree, &t!("replacement-apply"));
        let pin = testkit::node(&tree, &t!("replacement-pin", version = "1.0")).unwrap();
        assert_eq!(pin.toggled(), Some(egui::accesskit::Toggled::True));
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        window.draw_with(&mut app, vec![key(egui::Key::Tab)]);
        let focus = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).unwrap();
        assert_eq!(Some(focus.layer_id), ctx.memory(|m| m.top_modal_layer()));
        window.draw_with(&mut app, vec![key(egui::Key::Escape)]);
        assert!(app.ask.open.is_none() && app.page.versions_of.is_some());
        let tree = window.settle(&mut app);
        assert!(testkit::node(&tree, &label).is_some());
        window.draw_with(&mut app, vec![key(egui::Key::Escape)]);
        assert!(app.page.versions_of.is_none());
        assert!(app.queue.tasks.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn versions_split_around_the_installed_one() {
        // Newest first, as Modrinth sends them.
        let list = [v("b2", "beta", "2026-11-12"), v("r3", "release", "2026-11-01"), v("r2", "release", "2026-10-26"), v("r1", "release", "2026-10-10")];
        let s = split(&list, &list[2]);
        assert_eq!(s, Split { newer: vec![0, 1], now: Some(2), older: vec![3] });
        // The installed one made for another game: placed by its date.
        assert_eq!(split(&list, &v("other", "release", "2026-11-05")), Split { newer: vec![0], now: None, older: vec![1, 2, 3] });

        // Picked first: the update offered, else the newest normal version above, else the newest.
        assert_eq!(first(&list, &s, Some("b2")), Some(0));
        assert_eq!(first(&list, &s, None), Some(1));
        let top = split(&list, &list[1]);
        assert_eq!(first(&list, &top, None), Some(0), "only a beta is newer: the newest of all");
        assert_eq!(first(&[], &split(&[], &list[0]), None), None);

        // A newer version brings all since the installed one; an older takes away all after it, the installed one too.
        let d = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(between(&list, &list[2], &s, 0), d("2026-10-26", "2026-11-12"));
        assert_eq!(between(&list, &list[2], &s, 3), d("2026-10-10", "2026-10-26"));
        assert_eq!(between(&list, &list[2], &s, 2), d("2026-10-10", "2026-10-26"), "the installed one: its own notes");
        let oldest = split(&list, &list[3]);
        assert_eq!(between(&list, &list[3], &oldest, 3), d("", "2026-10-10"));
    }

    /// A project not in the game whose newest version comes in three files: one line for them, «советую»; no variant
    /// picked and the button off until one is; then that very file goes in, not pinned (it is what «Поставить» takes).
    /// An older version picked goes in pinned, «Не обновлять автоматически» being ticked.
    #[test]
    fn a_variant_is_picked_before_it_goes_in() {
        use crate::game::model::Report;
        use eframe::egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
        crate::i18n::set("ru");
        let root = crate::testkit::temp("versions-variants");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), channel: "release".into(), online: Some(String::new()), ..Default::default() });
        let sildur = |id: &str, number: &str, variant: &str, date: &str| Remote {
            project: "sildur".into(),
            version_id: id.into(),
            version: number.into(),
            name: format!("Sildur's Vibrant Shaders {number} {variant}"),
            sha1: format!("sha-{id}"),
            channel: "release".into(),
            date: date.into(),
            ..Default::default()
        };
        let list = vec![sildur("e", "2.02", "Extreme", "2026-09-15"), sildur("m", "2.02", "Medium", "2026-09-15"), sildur("l", "2.02", "Lite", "2026-09-15"), sildur("o", "2.01", "Lite", "2026-01-01")];
        let shown = Shown { round: 0, profile: crate::testkit::fabric_game(), original: None, path: None, project: "sildur".into(), kind: Kind::Shader, title: "Sildur's Vibrant Shaders".into(), list: Some(Ok(list)), number: None, variant: None, pin: true, news: false };
        app.page.versions_of = Some(shown);
        ctx.enable_accesskit();
        let mut fixes = Vec::new();
        let draw = |app: &mut App, fixes: &mut Vec<Fix>, events: Vec<egui::Event>| -> TreeUpdate {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| app.versions_window(ui.ctx(), fixes));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let node = |t: &TreeUpdate, role: Role, label: &str| t.nodes.iter().find(|(_, n)| n.role() == role && n.label().is_some_and(|l| l.starts_with(label))).map(|(id, n)| (*id, n.clone()));
        let click = |id| vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })];
        draw(&mut app, &mut fixes, Vec::new());
        let t = draw(&mut app, &mut fixes, Vec::new());
        let (_, newest) = node(&t, Role::Button, "2.02").expect("2.02 is one line");
        assert!(newest.label().is_some_and(|l| l.ends_with("3 варианта · советую")), "{:?}", newest.label());
        assert!(node(&t, Role::RadioButton, "Lite").is_some_and(|(_, n)| n.toggled() != Some(egui::accesskit::Toggled::True)), "no variant picked for the player");
        assert!(node(&t, Role::Button, "Поставить эту версию").is_some_and(|(_, n)| n.is_disabled()), "the button waits for a pick");
        let (lite, _) = node(&t, Role::RadioButton, "Lite").unwrap();
        draw(&mut app, &mut fixes, click(lite));
        let t = draw(&mut app, &mut fixes, Vec::new());
        let (go, n) = node(&t, Role::Button, "Поставить эту версию").unwrap();
        assert!(!n.is_disabled());
        draw(&mut app, &mut fixes, click(go));
        assert!(matches!(fixes.as_slice(), [Fix::Install { project, version: Some(v), .. }] if project == "sildur" && v == "l"), "{fixes:?}");
        assert_eq!(app.page.going.clone(), Some(("sildur".into(), "sha-l".into(), false)), "what «Поставить» takes is not pinned");

        // One that asks for a mod goes straight in as well when that mod is here.
        let Some(Ok(list)) = &mut app.page.versions_of.as_mut().unwrap().list else { unreachable!() };
        list[2].required = vec!["iris".into()];
        assert_eq!(app.page.required("l"), Some(&["iris".to_string()][..]));
        let iris = crate::game::model::Item { current: Some(Remote { project: "iris".into(), ..Default::default() }), ..crate::testkit::item("mods/iris.jar", crate::testkit::fabric("iris", "1")) };
        app.report.as_mut().unwrap().items.push(iris);
        let mut straight = Vec::new();
        app.install_checked("sildur".into(), Kind::Shader, "Sildur".into(), Some("l".into()), &mut straight);
        assert!(straight.len() == 1 && !app.checking());
        app.report.as_mut().unwrap().items.clear();

        // The older one: one file, «Не обновлять автоматически» ticked.
        fixes.clear();
        draw(&mut app, &mut fixes, Vec::new()); // nothing went in: the window is free again
        let t = draw(&mut app, &mut fixes, Vec::new());
        let (older, _) = node(&t, Role::Button, "2.01").unwrap();
        draw(&mut app, &mut fixes, click(older));
        let t = draw(&mut app, &mut fixes, Vec::new());
        assert!(node(&t, Role::CheckBox, "Не обновлять автоматически").is_some_and(|(_, n)| n.toggled() == Some(egui::accesskit::Toggled::True)));
        let (go, _) = node(&t, Role::Button, "Поставить эту версию").unwrap();
        draw(&mut app, &mut fixes, click(go));
        assert!(matches!(fixes.as_slice(), [Fix::Install { version: Some(v), .. }] if v == "o"), "{fixes:?}");
        assert_eq!(app.page.going.clone(), Some(("sildur".into(), "sha-o".into(), true)));

        // It waits in the queue (the game is open): Esc closes the window all the same, which held the whole window under
        // it till the game was closed (and for ever with the queue paused). Once the file is in, it is pinned.
        let game = crate::queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: String::new() };
        app.queue.push("Sildur".into(), game, fixes.clone(), Default::default());
        let esc = egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        draw(&mut app, &mut fixes, vec![esc]);
        assert!(app.page.versions_of.is_none(), "Esc closed it");
        assert!(app.page.going.is_some(), "the version still waits");
        let mut came = crate::game::model::Item { kind: Kind::Shader, path: "shaderpacks/Sildur's Vibrant Shaders v2.01 Lite.zip".into(), file: "Sildur's Vibrant Shaders v2.01 Lite.zip".into(), enabled: true, ..Default::default() };
        came.local.sha1 = "sha-o".into();
        app.report.as_mut().unwrap().items.push(came);
        // The batch that put it in, as the queue leaves it.
        let file = "Sildur's Vibrant Shaders v2.01 Lite.zip";
        let put = crate::game::changes::Undo { dir: "shaderpacks".into(), new: Some(file.into()), ..Default::default() };
        crate::game::changes::write_journal(&root, "put", &[put]);
        draw(&mut app, &mut fixes, Vec::new());
        assert!(app.page.going.is_none());
        let pins = || std::fs::read_to_string(root.join("modivi/pins.json")).unwrap_or_default();
        assert!(pins().contains("v2.01 Lite"), "pinned once in: {}", pins());
        // «Вернуть» of that change takes the pin away too: it stayed, and held the mod back at the other version.
        let batch = crate::game::changes::backup_dir(&root).join("put");
        assert!(crate::game::changes::batch(&batch).is_some_and(|b| b.steps.len() == 1), "the history still counts one file");
        crate::game::changes::restore(&root, &batch, "undo").unwrap();
        assert!(!pins().contains("v2.01 Lite"), "not pinned after «Вернуть»: {}", pins());
        let _ = std::fs::remove_dir_all(&root);
    }

}
