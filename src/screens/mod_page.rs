//! A mod's page: its picture, buttons, screenshots and description as on Modrinth, what changed in its versions,
//! and its place in the pack (the mods it needs and that need it, each a link to its own page). Links to other
//! Modrinth projects open here too.

use crate::screens::lists::series;
use crate::apply::Fix;
use crate::game::model::{Kind, Report};
use crate::ui::*;
use crate::{App, Tab, ui::markdown, net, os::open, os::reveal, screens::settings, update_fix};
use crate::game::{model, prefs, scan};
use eframe::egui::{self, Align, Button, Color32, Layout, RichText, vec2};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The page shown and what it loads.
#[derive(Default)]
pub(crate) struct Pages {
    pub(crate) shown: Option<Page>,
    infos: HashMap<String, Result<Loaded, String>>,
    pub(crate) news: HashMap<String, Result<Vec<News>, String>>, // project -> its versions and what changed in each
    news_wait: HashSet<String>,
    news_era: u64, // which game the news are for: an answer asked for another one is dropped
    pub(crate) versions_of: Option<crate::screens::versions::Shown>, // the versions window
    /// A version picked in the versions window on its way in: its project, its file's SHA-1, and whether to pin it once it
    /// is in. Not the window's own: the window can be closed while it waits (for the game to close, for «Продолжить»).
    pub(crate) going: Option<(String, String, bool)>,
    // A project not in the game: its versions for this game (none yet: asked), for «Поставить» to know whether a
    // variant is to be chosen first.
    offers: HashMap<String, Option<Versions>>,
}

impl Pages {
    /// Another game or version of it: other versions of the mods, and what was asked for the one before is not waited for.
    pub(crate) fn forget_news(&mut self) {
        self.news.clear();
        self.news_wait.clear();
        self.news_era += 1;
    }

    /// The projects a version in the open versions window requires.
    pub(crate) fn required(&self, version: &str) -> Option<&[String]> {
        let list = self.versions_of.as_ref()?.list.as_ref()?.as_ref().ok()?;
        list.iter().find(|v| v.version_id == version).map(|v| &v.required[..])
    }
}

/// A mod's versions from Modrinth, or why they could not be had.
pub(crate) type Versions = Result<Vec<model::Remote>, String>;

/// What the background work brings back.
pub(crate) enum Msg {
    Info(String, Result<Box<net::modrinth::PageInfo>, String>), // boxed: a page is big, the other messages small
    News(u64, String, Versions), // a project's versions, with what changed in each
    ModVersions(u64, String, Versions), // a project's versions for the versions window, with what changed in each
    Offers(String, Versions),      // a project's versions for the page's «Поставить», without
}

/// What the user did on a mod's page.
enum Act {
    Back,
    // The installed file each acts on: the page knows it by its project too, when opened from the catalog or a link.
    Mark(PathBuf, Option<bool>), // show as a library (true), as a mod (false), or let the program decide (None)
    Versions(PathBuf),           // open the list of this file's versions
    Tune(PathBuf),               // open its own settings
    Care(crate::game::care::Ask), // pin it, or look for mods like it
    Install(String, Kind, String), // put it in (project, kind, name), after the check of what it would break
    VersionsOf(String, Kind, String), // the versions of a project not in the game (project, kind, name)
    Open(PathBuf),                 // another file of the pack named in the facts: its page, over this one
    FindLike(String, Kind),        // a file Modrinth does not know: its name looked for in «Найти новое»
    Again,                         // its description did not come: asked once more
    NewsAgain(String, Kind),       // what changed in the update did not come: asked once more (project, kind)
}

/// The grey buttons in an installed file's header, in their order: «Убрать» last.
#[derive(Clone, Copy)]
enum Head {
    Tune,
    Toggle(bool), // switch it on (true) or off
    Versions,
    Remove,
}

/// A fact in the column on the right: words, or files of the pack (items), each a link to its own page.
enum Fact {
    Text(String),
    Files(Vec<usize>),
}

/// How many files of a long list («Нужен для» of a library: a hundred) show before «Показать все».
const FEW: usize = 5;

/// A mod's page, shown instead of the list.
#[derive(Clone)]
pub(crate) struct Page {
    pub(crate) item: Option<PathBuf>, // the installed file, if any
    pub(crate) project: String,       // its Modrinth project, if known
    pub(crate) kind: Kind,
    pub(crate) author: String,          // known from the catalog before the page loads
    pub(crate) back: Tab,
    pub(crate) from: Option<Box<Page>>, // the page this one was opened from (a link in a description)
}

/// A project page from Modrinth, with its description made ready to show.
struct Loaded {
    info: net::modrinth::PageInfo,
    blocks: Vec<markdown::Block>,
    pictures: Vec<String>,
}

/// "https://modrinth.com/mod/sodium/…" -> ("sodium", Mod): a project the app can show on its own page.
fn modrinth_project(url: &str) -> Option<(String, Kind)> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let rest = rest.strip_prefix("www.").unwrap_or(rest).strip_prefix("modrinth.com/")?;
    let mut parts = rest.split(['/', '?', '#']);
    let kind = match parts.next()? {
        "mod" | "project" => Kind::Mod, // "project" does not say; the page corrects it once loaded
        "resourcepack" => Kind::Pack,
        "shader" => Kind::Shader,
        "datapack" => Kind::Datapack,
        _ => return None, // modpacks, plugins, users: the site
    };
    let slug = parts.next().filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))?;
    Some((slug.to_string(), kind))
}

/// What a page needs to open: the file (if installed), its project, and where "Назад" returns to.
pub(crate) fn page_for(r: &Report, i: usize, back: Tab) -> Page {
    let it = &r.items[i];
    Page {
        item: Some(it.path.clone()),
        project: it.current.as_ref().map(|c| c.project.clone()).unwrap_or_default(),
        kind: it.kind,
        author: String::new(),
        back,
        from: None,
    }
}

/// A picture from the internet painted into `rect`, cropped to fill it, but only once `rect` is on screen:
/// a page can hold dozens of big pictures. A grey box while it loads. Its size is remembered, see `picture_size`.
pub(crate) fn picture(ui: &egui::Ui, rect: egui::Rect, url: &str) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let id = egui::Id::unique(("picture", url));
    match ui.ctx().try_load_texture(url, egui::TextureOptions::LINEAR, Default::default()) {
        Ok(egui::load::TexturePoll::Ready { texture }) => {
            if picture_size(ui, url).is_none() {
                ui.ctx().data_mut(|d| d.insert_temp(id, texture.size));
                ui.ctx().request_repaint();
            }
            let (t, r) = (texture.size, rect.size());
            let s = (r.x / t.x).max(r.y / t.y);
            let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), vec2(r.x / (t.x * s), r.y / (t.y * s)));
            let corner = (r.min_elem() / 16.0).min(10.0);
            egui::Image::from_texture(texture).uv(uv).corner_radius(corner).paint_at(ui, rect);
        }
        Ok(egui::load::TexturePoll::Pending { .. }) => {
            ui.painter().rect_filled(rect, 6.0, ui.visuals().faint_bg_color);
        }
        Err(_) => {
            ui.ctx().data_mut(|d| d.insert_temp(id, egui::Vec2::ZERO));
        }
    }
}

/// A picture's size in pixels once it has loaded; `Vec2::ZERO` if it cannot be shown.
pub(crate) fn picture_size(ui: &egui::Ui, url: &str) -> Option<egui::Vec2> {
    ui.ctx().data(|d| d.get_temp(egui::Id::unique(("picture", url))))
}

// ---------- what changed ----------

/// One version and what its author says changed, made ready to show.
pub(crate) struct News {
    version: String,
    date: String, // as Modrinth writes it: "2026-11-01T12:00:00Z"
    channel: String,
    blocks: Vec<crate::ui::markdown::Block>,
    pictures: Vec<String>,
}

/// Author notes for the exact file selected. A release for another game can be
/// absent from this list, so the gap between dates is not a reliable changelog.
pub(super) fn selected_news(ui: &mut egui::Ui, list: Option<&Result<Vec<News>, String>>, v: &model::Remote) {
    if let Some(Ok(news)) = list
        && let Some(n) = news.iter().find(|n| n.version == v.version && n.date == v.date)
        && !n.blocks.is_empty()
    {
        crate::ui::markdown::show(ui, &n.blocks);
    } else if !v.changelog.trim().is_empty() {
        ui.add(egui::Label::new(v.changelog.trim()).wrap());
    } else {
        hint(ui, &t!("page-news-none"));
    }
}

/// The versions after `from` up to `to` (dates), newest first, each with what changed. `fallback`: the newest
/// version's notes as plain text, for when the list cannot be loaded. True when «Повторить» was pressed then
/// (`App::news_again`).
pub(crate) fn news_ui(ui: &mut egui::Ui, news: Option<&Result<Vec<News>, String>>, from: &str, to: &str, fallback: &str) -> bool {
    let mut again = false;
    match news {
        None => {
            waiting(ui, &t!("page-news-loading"));
        }
        Some(Err(e)) => {
            again = crate::ui::failure(ui, &t!("page-news-error", error = crate::net::say(e, "Modrinth")), e, true);
            if !fallback.trim().is_empty() {
                ui.add(egui::Label::new(fallback.chars().take(3000).collect::<String>().trim()).wrap());
            }
        }
        Some(Ok(list)) => {
            let shown: Vec<&News> = list.iter().filter(|n| n.date.as_str() > from && n.date.as_str() <= to).collect();
            if shown.is_empty() {
                hint(ui, &t!("page-news-none"));
            }
            for n in shown.iter().take(10) {
                ui.label(RichText::new(format!("{} · {}{}", n.version, day(&n.date), tag(&n.channel))).strong());
                ui.add_space(2.0);
                if n.blocks.is_empty() {
                    hint(ui, &t!("page-news-empty"));
                } else {
                    crate::ui::markdown::show(ui, &n.blocks);
                }
                ui.add_space(10.0);
            }
            if shown.len() > 10 {
                let k = shown.len() - 10;
                hint(ui, &t!("page-news-more", n = k));
            }
        }
    }
    again
}

/// How wide the header's buttons are in a row: whether they fit beside the name.
fn head_width(ui: &mut egui::Ui, head: &[(Head, String, String)]) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let (pad, gap) = (ui.spacing().button_padding.x * 2.0, ui.spacing().item_spacing.x);
    let icon = 15.0 + ui.spacing().icon_spacing;
    head.iter()
        .map(|(h, text, _)| ui.fonts_mut(|f| f.layout_no_wrap(text.clone(), font.clone(), Color32::WHITE).size().x) + pad + gap + if matches!(h, Head::Tune) { icon } else { 0.0 })
        .sum()
}

/// The header's buttons, in the order given. The one clicked.
fn head_buttons<'a>(ui: &mut egui::Ui, queued: bool, head: impl Iterator<Item = &'a (Head, String, String)>) -> Option<Head> {
    let mut out = None;
    for (h, text, tip) in head {
        let b = match h {
            Head::Tune => Button::new((crate::ui::icons::atom(Icon::Sliders, 15.0), text.as_str())),
            _ => Button::new(text.as_str()),
        };
        // The settings open while something runs; the rest changes files and waits.
        if ui.add_enabled(!queued || matches!(h, Head::Tune), b).tip(tip.as_str()).clicked() {
            out = Some(*h);
        }
    }
    out
}

/// Files of the pack as links to their pages: the first few, and «Показать все» for the rest. The one clicked.
fn files_ui(ui: &mut egui::Ui, r: &Report, list: &[usize], all_id: egui::Id) -> Option<PathBuf> {
    let all = ui.data(|d| d.get_temp::<bool>(all_id)).unwrap_or(false);
    let shown = if all { list.len() } else { list.len().min(FEW) };
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let sep = t!("common-list-sep");
        for (n, &j) in list[..shown].iter().enumerate() {
            if n > 0 {
                ui.label(sep.as_str());
            }
            if ui.link(r.items[j].name()).tip(t!("page-open-tip")).clicked() {
                out = Some(r.items[j].path.clone());
            }
        }
    });
    if list.len() > FEW {
        ui.add_space(4.0);
        let label = if all { t!("page-fewer") } else { t!("page-all", n = list.len()) };
        if crate::ui::small_button(ui, label).clicked() {
            ui.data_mut(|d| d.insert_temp(all_id, !all));
        }
    }
    out
}

impl App {
    /// A mod's page: picture, name, buttons, screenshots, the description as on Modrinth, and the facts.
    fn page_view(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) -> Option<Act> {
        let page = self.page.shown.clone()?;
        let r = self.report.as_ref()?;
        // Opened from the catalog or a link: if this project is installed, show its file (version, buttons).
        let item = page.item.as_ref().and_then(|p| {
            r.items.iter().position(|it| &it.path == p).or_else(|| {
                let file = crate::game::changes::name(p);
                let other = p.with_file_name(file.strip_suffix(".disabled").map_or_else(|| format!("{file}.disabled"), String::from));
                r.items.iter().position(|it| it.path == other)
            })
        });
        if page.item.is_some() && item.is_none() && page.project.is_empty() {
            return Some(Act::Back);
        }
        let loaded = self.page.infos.get(&page.project);
        let info = loaded.and_then(|l| l.as_ref().ok()).map(|l| &l.info);
        // A page opened by a link knows the short name ("sodium") until Modrinth tells its id.
        let project = info.map(|i| i.id.clone()).filter(|id| !id.is_empty()).unwrap_or_else(|| page.project.clone());
        let kind = info.and_then(|i| i.kind).unwrap_or(page.kind);
        let item = item.or_else(|| r.items.iter().position(|it| it.current.as_ref().is_some_and(|c| c.project == project)));
        let it = item.map(|i| &r.items[i]);
        let queued = it.is_some_and(|it| self.queue.row(&self.root, &crate::queue::Key::Path(it.path.clone())).is_some());
        let mut act = None;
        // Not in the game: its versions for it, once Modrinth has said what the project is (a link gives a short name).
        if it.is_none() && info.is_some() && !self.page.offers.contains_key(&project) {
            self.page.offers.insert(project.clone(), None);
            let (id, p) = (project.clone(), r.profile.clone());
            self.spawn(move || crate::Msg::Page(Msg::Offers(id.clone(), net::modrinth::versions_only(&id, kind, &p))));
        }

        if back_button(ui, &page.project) {
            act = Some(Act::Back);
        }
        ui.add_space(8.0);

        // Header: picture, name, who made it, how popular; the grey buttons on the right, or under it all when the
        // window is too narrow for both (the name was squeezed into a column a letter wide).
        let name = it.map(|it| it.name().to_string()).or_else(|| info.map(|i| i.title.clone())).unwrap_or_default();
        let icon_url = it.map(icon_of).filter(|u| !u.is_empty()).or(info.map(|i| i.icon.as_str())).unwrap_or("").to_string();
        let author = it
            .and_then(|it| it.project.as_ref().map(|p| p.author.clone()).filter(|a| !a.is_empty()).or_else(|| it.local.authors.first().cloned()))
            .unwrap_or_else(|| page.author.clone());
        let downloads = info.map(|i| i.downloads).or(it.and_then(|it| it.project.as_ref().map(|p| p.downloads))).unwrap_or(0);
        let categories: Vec<String> = info.map(|i| i.categories.clone()).or(it.and_then(|it| it.project.as_ref().map(|p| p.categories.clone()))).unwrap_or_default();
        let mut head: Vec<(Head, String, String)> = Vec::new();
        if let (Some(i), Some(it)) = (item, it) {
            if crate::screens::settings::has(r, i) {
                let tip = if it.kind == Kind::Shader { t!("pages-settings-shader-tip") } else { t!("pages-settings-mod-tip") };
                head.push((Head::Tune, t!("page-settings"), tip));
            }
            if it.kind != Kind::Datapack {
                let (label, tip) = if it.enabled { (t!("pages-switch-off"), t!("pages-switch-off.tip")) } else { (t!("pages-switch-on"), t!("pages-switch-on.tip")) };
                head.push((Head::Toggle(!it.enabled), label, tip));
            }
            if it.current.is_some() && !r.problems(i).any(|issue| super::replacement::subject(issue, &r.items) == Some(i)) {
                head.push((Head::Versions, t!("pages-other-versions"), t!("page-versions-tip")));
            }
            head.push((Head::Remove, t!("pages-remove"), t!("page-remove-tip")));
        }
        // What the mod is and what is done with it stays at the top while the page scrolls: one reads what changed and
        // presses «Обновить». In a low window (big text) it scrolls too, or nothing would be left for the rest.
        let low = ui.available_height() < 400.0;
        let top = |ui: &mut egui::Ui, act: &mut Option<Act>, fixes: &mut Vec<Fix>| {
            let title = |ui: &mut egui::Ui| {
                icon(ui, &icon_url, &name, 84.0);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(&name).size(28.0).strong()).wrap());
                    let mut line = Vec::new();
                    if !author.is_empty() {
                        line.push(t!("page-author", name = &author));
                    }
                    if downloads > 0 {
                        line.push(t!("page-downloads", count = count_ru(downloads), n = plural_of(downloads)));
                    }
                    ui.add(egui::Label::new(RichText::new(line.join(" · ")).weak()).wrap());
                    ui.horizontal_wrapped(|ui| {
                        let pale = ui.visuals().widgets.inactive.weak_bg_fill;
                        let text = ui.visuals().text_color();
                        for c in categories.iter().filter(|c| *c != "library") {
                            pill(ui, category_ru(c), pale, text);
                        }
                    });
                });
            };
            let mut clicked = None;
            if ui.available_width() - 92.0 - head_width(ui, &head) >= 300.0 {
                egui::Sides::new().shrink_left().show(ui, title, |ui| clicked = in_order(ui, |ui| head_buttons(ui, queued, head.iter())));
            } else {
                ui.horizontal_top(title);
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| clicked = head_buttons(ui, queued, head.iter()));
            }
            ui.add_space(4.0);
            match it {
                Some(it) => {
                    if let Some(h) = clicked {
                        match h {
                            Head::Tune => *act = Some(Act::Tune(it.path.clone())),
                            Head::Toggle(on) => fixes.push(Fix::Toggle { kind: it.kind, path: it.path.clone(), on }),
                            Head::Versions => *act = Some(Act::Versions(it.path.clone())),
                            Head::Remove => fixes.push(Fix::Backup(it.path.clone())),
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        let v = version_of(it);
                        let state = match (it.enabled, v.is_empty()) {
                            (true, false) => t!("page-on", version = v),
                            (false, false) => t!("page-off", version = v),
                            (true, true) => t!("page-on-bare"),
                            (false, true) => t!("page-off-bare"),
                        };
                        ui.label(RichText::new(state).weak());
                        // An update waits: said by the state, with its button, not lost among the grey ones above.
                        if let Some(u) = it.update.as_ref().filter(|_| r.held(it)) {
                            ui.add_space(6.0);
                            ui.label(RichText::new(t!("page-newer", version = format!("{}{}", u.version, tag(&u.channel)))).weak());
                            if ui.add_enabled(!queued, Button::new(t!("pages-held"))).tip(t!("pages-held.tip", version = &u.version)).clicked() {
                                fixes.extend(update_fix(it));
                            }
                        } else if let Some(u) = &it.update {
                            ui.add_space(6.0);
                            ui.label(RichText::new(t!("page-newer", version = format!("{}{}", u.version, tag(&u.channel)))).color(GREEN));
                            let text = t!("pages-update", tag = "");
                            // Green asks to press it: only for a normal version, not a test one.
                            let b = if u.channel == "release" { primary(ui, !queued, &text, ACCENT) } else { ui.add_enabled(!queued, Button::new(text)) };
                            if b.tip(t!("pages-new-version-tip", version = &u.version)).clicked() {
                                fixes.extend(update_fix(it));
                            }
                        } else if let (Some(o), Some(c)) = (&it.other_variant, &it.current) {
                            // A newer version without this variant: not switched by itself, picked by hand.
                            ui.add_space(6.0);
                            let title = it.project.as_ref().map_or(name.as_str(), |p| p.title.as_str());
                            let variant = crate::game::variants::label(c, title);
                            ui.label(RichText::new(t!("page-variant-gone", version = &o.version, variant = variant)).color(ORANGE));
                            if ui.add_enabled(!queued, Button::new(t!("page-variant-gone.pick"))).clicked() {
                                *act = Some(Act::Versions(it.path.clone()));
                            }
                        }
                    });
                }
                None if project.is_empty() => {}
                None => {
                    // Not installed: putting it in is the one thing to do here, bigger than a grey button, by the name;
                    // beside it, whether it is made for this game at all (a page opened by a link may well not be).
                    ui.horizontal_wrapped(|ui| {
                        ui.scope(|ui| {
                            ui.spacing_mut().button_padding = vec2(22.0, 9.0);
                            if self.catalog.install_button(ui, self.queue.row(&self.root, &crate::queue::Key::Project(project.clone())), &project) {
                                *act = Some(Act::Install(project.clone(), kind, name.clone()));
                            }
                        });
                        // The same button as an installed file has: a version picked before it goes in.
                        if ui.button(t!("pages-other-versions")).tip(t!("page-versions-new-tip")).clicked() {
                            *act = Some(Act::VersionsOf(project.clone(), kind, name.clone()));
                        }
                        if let Some(i) = info {
                            ui.add_space(6.0);
                            // A resource pack or a shader fits a game version, whatever the loader: it is not named.
                            let game = if kind == Kind::Mod { r.profile.label() } else { r.profile.mc.clone() };
                            match i.fits(&r.profile, kind) {
                                true => ui.label(RichText::new(t!("page-fits", game = game)).color(GREEN)),
                                false => ui.label(RichText::new(t!("page-fits-not", game = game)).color(ORANGE)),
                            };
                        }
                    });
                }
            }
        };
        if !low {
            top(ui, &mut act, fixes);
        }

        // The column on the right: first what tells the file's place in the pack, each mod a link to its page;
        // the details (file, id, licence, where it is shown) in a fold.
        let mut facts: Vec<(String, Fact)> = Vec::new();
        let (client, server) = info
            .map(|i| (i.client.clone(), i.server.clone()))
            .or(it.and_then(|it| it.project.as_ref().map(|p| (p.client.clone(), p.server.clone()))))
            .unwrap_or_default();
        facts.push((t!("page-fact-sides"), Fact::Text(sides_ru(&client, &server, it.map_or(kind, |it| it.kind) == Kind::Mod))));
        let mut details: Vec<(String, String)> = Vec::new();
        if let (Some(i), Some(it)) = (item, it) {
            let children: Vec<usize> = (0..r.items.len()).filter(|&j| r.parent.get(j).copied().flatten() == Some(i)).collect();
            if it.kind == Kind::Mod {
                let mut lines = Vec::new();
                if let Some(d) = it.local.depends.iter().find(|d| d.id == "minecraft") {
                    lines.push(format!("Minecraft {}", d.any.join(&t!("scan-rule-or"))));
                }
                if !it.local.loaders.is_empty() {
                    lines.push(it.local.loaders.iter().map(|l| model::loader_name(l)).collect::<Vec<_>>().join(" / "));
                }
                facts.push((t!("page-requirements", version = version_of(it)), Fact::Text(lines.join("\n"))));
            }
            facts.push((t!("page-fact-requires"), Fact::Files(r.requires.get(i).cloned().unwrap_or_default())));
            facts.push((t!("page-fact-needed-by"), Fact::Files(r.needed_by.get(i).cloned().unwrap_or_default())));
            facts.push((t!("page-fact-addons"), Fact::Files(children)));
            facts.push((t!("page-fact-addon-to"), Fact::Files(r.parent.get(i).copied().flatten().into_iter().collect())));
            facts.push((t!("page-fact-series"), Fact::Text(series(r, i).unwrap_or_default().to_string())));
            facts.push((t!("page-fact-world"), Fact::Text(it.world.clone())));
            details.push((t!("page-fact-file"), format!("{} ({})", it.file, size_text(it.local.size))));
            details.push((t!("page-fact-id"), it.local.id.clone()));
        }
        let license = info.map(|i| i.license.clone()).filter(|l| !l.is_empty()).or(it.map(|it| it.local.license.clone())).unwrap_or_default();
        details.push((t!("page-fact-license"), license));
        let mut links: Vec<(String, String)> = Vec::new();
        // Not when Modrinth said it has no such project: the link would lead to its «not found».
        if !page.project.is_empty() && !loaded.is_some_and(|l| l.as_ref().is_err_and(|e| net::gone(e))) {
            links.push((t!("page-modrinth"), format!("https://modrinth.com/project/{}", page.project)));
        }
        // Modrinth's own order: sources, problems, wiki, Discord, and supporting the author last.
        if let Some(i) = info {
            links.extend(i.links.iter().map(|(kind, url)| (kind.label(), url.clone())));
        } else if let Some(it) = it {
            links.extend(it.local.links.iter().map(|(kind, url)| (kind.label(), url.clone())));
        }
        let mark = it.filter(|it| it.kind == Kind::Mod).map(|it| r.marks.get(&model::mark_key(it)).copied());
        let file = it.map(|it| it.path.clone());

        let right = |ui: &mut egui::Ui, act: &mut Option<Act>| {
            card(ui, |ui| {
                for (k, v) in &facts {
                    match v {
                        Fact::Text(t) if !t.is_empty() => {
                            ui.label(RichText::new(k.as_str()).small().weak());
                            crate::ui::term::text(ui, t, |r| r);
                        }
                        Fact::Files(list) if !list.is_empty() => {
                            ui.label(RichText::new(k.as_str()).small().weak());
                            if let Some(p) = files_ui(ui, r, list, egui::Id::unique(("page-all", &project, k))) {
                                *act = Some(Act::Open(p));
                            }
                        }
                        _ => continue,
                    }
                    ui.add_space(4.0);
                }
                egui::CollapsingHeader::new(RichText::new(t!("page-details")).weak()).id_salt("page-details").show(ui, |ui| {
                    for (k, v) in details.iter().filter(|(_, v)| !v.is_empty()) {
                        ui.label(RichText::new(k.as_str()).small().weak());
                        ui.add(egui::Label::new(v.as_str()).wrap());
                        ui.add_space(4.0);
                    }
                    if let Some(mark) = mark {
                        ui.label(RichText::new(t!("page-mark-title")).small().weak());
                        ui.horizontal_wrapped(|ui| {
                            for (m, label) in [(None, t!("page-mark-auto")), (Some(false), t!("page-mark-mods")), (Some(true), t!("page-mark-libraries"))] {
                                if ui.selectable_label(mark == m, label).clicked() && mark != m
                                    && let Some(file) = it.map(|it| it.path.clone())
                                {
                                    *act = Some(Act::Mark(file, m));
                                }
                            }
                        });
                    }
                });
            });
            ui.add_space(4.0);
            let wide = vec2(ui.available_width(), 0.0);
            // On this computer: the folder with the file.
            if let Some(f) = &file {
                let b = Button::new((crate::ui::icons::atom(Icon::Folder, 15.0), t!("page-reveal"))).min_size(wide);
                if ui.add(b).tip(t!("page-reveal.tip")).clicked() {
                    reveal(f);
                }
                ui.add_space(6.0);
            }
            // On the internet: the sign at the right says the browser opens.
            for (label, url) in &links {
                let b = Button::new((label.as_str(), egui::Atom::grow(), crate::ui::icons::atom(Icon::Out, 13.0))).min_size(wide);
                if ui.add(b).tip(t!("pages-opens-in-browser")).clicked() {
                    open(url);
                }
            }
        };

        // Screenshots and the description.
        let short = it.map(about).or(info.map(|i| i.description.trim().to_string())).unwrap_or_default();
        // An update waits: what changed since this version, above everything else.
        let update = it.and_then(|it| Some((it, it.update.as_ref()?, it.current.as_ref()?)));
        let news = update.and_then(|(_, _, c)| self.page.news.get(&c.project));
        let mut show_shot = None;
        let again = std::cell::Cell::new(false);
        let news_again = std::cell::Cell::new(false);
        let left = |ui: &mut egui::Ui, show_shot: &mut Option<usize>| {
            if let Some((it, u, c)) = update {
                card(ui, |ui| {
                    // Leave room for the arrow so a long version cannot push the side column out.
                    let title = RichText::new(t!("page-news", version = &u.version, have = version_of(it))).strong().size(16.0);
                    let width = ui.available_width() - ui.spacing().indent - 2.0 * ui.spacing().button_padding.x;
                    let title = egui::WidgetText::from(title).into_galley(ui, Some(egui::TextWrapMode::Wrap), width, egui::TextStyle::Button);
                    egui::CollapsingHeader::new(title)
                        .id_salt("news")
                        .default_open(true)
                        .show(ui, |ui| news_again.set(news_ui(ui, news, &c.date, &u.date, &u.changelog)));
                });
                ui.add_space(8.0);
            }
            match loaded {
                None if !page.project.is_empty() => {
                    ui.horizontal(|ui| {
                        crate::ui::spinner(ui);
                        ui.label(t!("page-loading"));
                    });
                }
                Some(Err(e)) => {
                    ui.add(egui::Label::new(short.as_str()).wrap());
                    if crate::ui::failure(ui, &t!("page-error", error = crate::net::say(e, "Modrinth")), e, true) {
                        again.set(true);
                    }
                }
                Some(Ok(l)) => {
                    if !l.info.gallery.is_empty() {
                        ui.spacing_mut().scroll.floating_allocated_width = 0.0; // no words here to keep clear of its bar
                        egui::ScrollArea::horizontal().id_salt("gallery").roomy(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (n, (url, title)) in l.info.gallery.iter().enumerate() {
                                    let url = format!("{url}#thumb");
                                    if picture_size(ui, &url) == Some(egui::Vec2::ZERO) {
                                        continue; // could not be shown
                                    }
                                    let (rect, resp) = ui.allocate_exact_size(vec2(240.0, 135.0), egui::Sense::click());
                                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, t!("common-picture", n = n + 1, total = l.info.gallery.len())));
                                    if !title.is_empty() {
                                        resp.ctx.accesskit_node_builder(resp.id, |node| node.set_description(title.clone()));
                                    }
                                    picture(ui, rect, &url);
                                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                    let resp = if title.is_empty() { resp } else { resp.tip(title) };
                                    if resp.clicked() {
                                        *show_shot = Some(n);
                                    }
                                }
                            });
                        });
                        ui.add_space(10.0);
                    }
                    crate::ui::markdown::show(ui, &l.blocks);
                }
                None if it.is_some_and(|it| it.file == short) => {} // no words of its own: its name is in the facts
                None => {
                    ui.add(egui::Label::new(short.as_str()).wrap());
                }
            }
        };

        // Its place by the project, or by the file, switched off or on.
        let file = page.item.as_deref().and_then(std::path::Path::file_name).map(|f| f.to_string_lossy()).unwrap_or_default();
        let place = if page.project.is_empty() { file.trim_end_matches(".disabled") } else { page.project.as_str() };
        page_scroll(ui, ("mod", place), |ui| {
            if low {
                top(ui, &mut act, fixes);
            }
            if let Some(it) = it {
                let spare = r.items.iter().position(|x| x.path == it.path).and_then(|i| r.copy_of.get(i).copied().flatten());
                if let Some(n) = spare {
                    let newer = version_of(&r.items[n]);
                    banner(ui, ORANGE, &t!("page-spare"), &t!("page-spare-text", version = newer));
                }
                // A file Modrinth does not know (it answered, so it is not the connection): no pictures, no
                // description from there; maybe the same mod is there under its own name.
                if it.local.busy {
                    hint(ui, &t!("scan-unread", file = &it.file));
                } else if it.current.is_none() && r.asked(it) {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(t!("page-not-on-modrinth"));
                        let b = ui.button((crate::ui::icons::atom(Icon::Search, 15.0), t!("page-find-like"))).tip(t!("page-find-like.tip"));
                        if b.clicked() {
                            let words: String = it.name().chars().map(|c| if c == '-' || c == '_' { ' ' } else { c }).collect();
                            act = Some(Act::FindLike(words, it.kind));
                        }
                    });
                }
                if let Some(i) = item {
                    for issue in r.problems(i) {
                        ui.add_space(6.0);
                        let pending = queued || issue.fix.as_ref().is_some_and(|(_, f)| self.queue.has(&self.root, f));
                        // Of two mods that clash the card is about the one an earlier version of which mends it: on the
                        // page of the other one too, by its picture and name.
                        if let Some(n) = super::replacement::subject(issue, &r.items) {
                            let about = &r.items[n];
                            let pending = pending || n != i && self.queue.row(&self.root, &crate::queue::Key::Path(about.path.clone())).is_some();
                            tinted(ui, level_color(issue.level), |ui| match super::replacement::problem(ui, issue, about, r, n != i, pending, fixes) {
                                super::replacement::Action::Versions => act = Some(Act::Versions(about.path.clone())),
                                super::replacement::Action::Page => act = Some(Act::Open(about.path.clone())),
                                _ => {}
                            });
                        } else {
                            super::home::problem_card(ui, issue, None, pending, fixes);
                        }
                    }
                }
                // Pinned, abandoned, similar mods.
                // A click above wins; looking for similar mods is asked for again in the next frame.
                if let Some(a) = crate::game::care::page_part(ui, &self.care, r, it, fixes) {
                    act.get_or_insert(Act::Care(a));
                }
            }
            ui.add_space(10.0);
            if ui.available_width() > 860.0 {
                ui.horizontal_top(|ui| {
                    // The side column ends where the header's buttons do: clear of the scroll bar's room on the right.
                    let side = 300.0;
                    let bar = ui.spacing().scroll.bar_width + ui.spacing().scroll.bar_outer_margin;
                    let main = ui.available_width() - side - 24.0 - bar;
                    ui.allocate_ui_with_layout(vec2(main, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(main);
                        left(ui, &mut show_shot);
                    });
                    ui.add_space(24.0);
                    ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(side);
                        right(ui, &mut act);
                    });
                });
            } else {
                right(ui, &mut act);
                ui.add_space(10.0);
                left(ui, &mut show_shot);
            }
            show_focus(ui);
        });
        if let (Some(n), Some(Ok(l))) = (show_shot, loaded) {
            self.viewer = Some((l.info.gallery.clone(), n));
        }
        if again.get() {
            act = Some(Act::Again);
        }
        if let Some((it, _, c)) = update.filter(|_| news_again.get()) {
            act = Some(Act::NewsAgain(c.project.clone(), it.kind));
        }
        act
    }

    pub(crate) fn page_msg(&mut self, m: Msg) {
        match m {
            Msg::Info(project, info) => {
                let loaded = info.map(|info| {
                    let (blocks, pictures) = markdown::clean(&info.body, |c| self.ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::default(), c)));
                    Loaded { info: *info, blocks, pictures }
                });
                self.page.infos.insert(project, loaded);
            }
            Msg::News(era, ..) if era != self.page.news_era => {}
            Msg::News(_, project, list) => {
                self.page.news_wait.remove(&project);
                let news = list.map(|vs| self.news_of(vs));
                self.page.news.insert(project, news);
            }
            Msg::ModVersions(round, project, list) => self.versions_came(round, project, list),
            Msg::Offers(project, list) => {
                if let Some(o) = self.page.offers.get_mut(&project) {
                    *o = Some(list);
                }
            }
        }
    }

    /// What changed in each version, made ready to show (its pictures load only when seen).
    pub(crate) fn news_of(&self, list: Vec<model::Remote>) -> Vec<News> {
        let glyph = |c| self.ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::default(), c));
        // A number's variants and re-uploads tell the same news: once (Sildur's 2.02 is six files).
        let mut seen = HashSet::new();
        list.into_iter()
            .filter(|v| seen.insert(v.version.clone()))
            .map(|v| {
                let (blocks, pictures) = markdown::clean(&v.changelog, glyph);
                News { version: v.version, date: v.date, channel: v.channel, blocks, pictures }
            })
            .collect()
    }

    /// «Повторить» after what changed in a project's versions did not come: the failure goes, and it is asked again.
    pub(crate) fn news_again(&mut self, project: &str, kind: Kind) {
        self.forget_news(project);
        self.want_news(vec![(project.to_string(), kind)]);
    }

    /// Lets go of what changed in a project's versions, and of the pictures in it.
    pub(crate) fn forget_news(&mut self, project: &str) {
        if let Some(Ok(list)) = self.page.news.remove(project) {
            for url in list.iter().flat_map(|n| &n.pictures) {
                self.ctx.forget_image(url);
            }
        }
    }

    /// The page in place of the list, and what was clicked on it.
    pub(crate) fn page_ui(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        match self.page_view(ui, fixes) {
            Some(Act::Back) => self.close_page(),
            Some(Act::Again) => {
                if let Some(page) = self.page.shown.clone() {
                    self.page.infos.remove(&page.project);
                    self.open_page(page);
                }
            }
            Some(Act::NewsAgain(project, kind)) => self.news_again(&project, kind),
            Some(Act::Mark(file, m)) => {
                if let Some(i) = self.report.as_ref().and_then(|r| r.items.iter().position(|it| it.path == file)) {
                    self.mark(i, m);
                }
            }
            Some(Act::Versions(file)) => self.open_versions(file),
            Some(Act::Tune(file)) => {
                if let Some(t) = self.report.as_ref().and_then(|r| settings::target_of(r, &file)) {
                    self.open_tune(t);
                }
            }
            Some(Act::Care(a)) => self.care_ask(a),
            Some(Act::Install(project, kind, name)) => {
                // Several files of the version «Поставить» takes (Sildur's Lite … Extreme): the player picks one first.
                let list = self.page.offers.get(&project).cloned().flatten();
                if self.variant_to_pick(list.as_ref(), &name) {
                    self.open_versions_of(project, kind, name, list);
                } else {
                    self.install_checked(project, kind, name, None, fixes);
                }
            }
            Some(Act::VersionsOf(project, kind, name)) => {
                let list = self.page.offers.get(&project).cloned().flatten();
                self.open_versions_of(project, kind, name, list);
            }
            Some(Act::Open(path)) => {
                let next = self.report.as_ref().and_then(|r| Some(page_for(r, r.items.iter().position(|it| it.path == path)?, Tab::Mods)));
                if let Some(next) = next {
                    self.open_over(next);
                }
            }
            Some(Act::FindLike(words, kind)) => {
                self.finder_leave();
                self.catalog.kind = kind;
                self.catalog.query = words;
                self.catalog.started = false; // looked up at once
                self.tab = Tab::Catalog;
            }
            None => {}
        }
    }

    /// Opens `next` over the page shown: «Назад» comes back to this one.
    fn open_over(&mut self, mut next: Page) {
        if let Some(here) = self.page.shown.take() {
            self.forget_pictures(&here);
            next.back = here.back;
            next.from = Some(Box::new(here));
        }
        self.open_page(next);
    }

    /// Loads what changed in these projects' versions, once each, in the background.
    pub(crate) fn want_news(&mut self, list: Vec<(String, Kind)>) {
        let list: Vec<(String, Kind)> = list.into_iter().filter(|(p, _)| !self.page.news.contains_key(p) && self.page.news_wait.insert(p.clone())).collect();
        if list.is_empty() {
            return;
        }
        let p = self.report.as_ref().map(|r| r.profile.clone()).unwrap_or_default();
        let (era, send) = (self.page.news_era, self.sender());
        std::thread::spawn(move || {
            net::each(&list, 6, |(project, kind)| send(crate::Msg::Page(Msg::News(era, project.clone(), net::modrinth::versions(project, *kind, &p)))));
        });
    }

    pub(crate) fn open_page(&mut self, page: Page) {
        if !page.project.is_empty() && !self.page.infos.contains_key(&page.project) {
            let id = page.project.clone();
            self.spawn(move || crate::Msg::Page(Msg::Info(id.clone(), net::modrinth::project_page(&id).map(Box::new))));
        }
        // A file with an update: what changed since its version, for the page.
        let item = page.item.as_ref().and_then(|p| self.report.as_ref()?.items.iter().find(|it| &it.path == p));
        if let Some(x) = item.filter(|it| it.update.is_some()).and_then(|it| Some((it.current.as_ref()?.project.clone(), it.kind))) {
            self.want_news(vec![x]);
        }
        self.page.shown = Some(page);
    }

    /// Whether the version «Поставить» takes comes in several files (`list`: the project's versions for this game).
    fn variant_to_pick(&self, list: Option<&Versions>, title: &str) -> bool {
        let (Some(Ok(vs)), Some(r)) = (list, self.report.as_ref()) else { return false };
        let groups = crate::game::variants::numbers(vs, title);
        crate::game::variants::advised(vs, &groups, |c| net::modrinth::offered(&r.channel, c)).is_some_and(|g| groups[g].len() > 1)
    }

    /// Leaves a page and lets go of its screenshots: they are big, icons are not.
    /// "Назад" from a page opened by a link goes back to the page with that link.
    pub(crate) fn close_page(&mut self) {
        if let Some(page) = self.page.shown.take() {
            self.forget_pictures(&page);
            self.page.offers.clear();
            match page.from {
                Some(from) => self.open_page(*from),
                None => self.tab = page.back,
            }
        }
    }

    pub(crate) fn forget_pictures(&self, page: &Page) {
        let news = self.page.news.get(&page.project).and_then(|n| n.as_ref().ok()).into_iter().flatten().flat_map(|n| &n.pictures);
        if let Some(Ok(l)) = self.page.infos.get(&page.project) {
            for url in l.info.gallery.iter().map(|(u, _)| u).chain(&l.pictures).chain(news) {
                self.ctx.forget_image(url);
                self.ctx.forget_image(&format!("{url}#thumb"));
            }
        }
    }

    /// Saves the user's "mod / library" choice, shows it at once, then rescans so the problem list follows.
    pub(crate) fn mark(&mut self, i: usize, m: Option<bool>) {
        if let Some(r) = &mut self.report {
            let key = model::mark_key(&r.items[i]);
            prefs::save_mark(&self.root, &key, m);
            match m {
                Some(v) => r.marks.insert(key, v),
                None => r.marks.remove(&key),
            };
            scan::relations(r);
            self.scans += 1;
        }
        self.run(Vec::new());
    }

    /// Links clicked anywhere (descriptions, notes): egui alone would only ask the system to open them.
    pub(crate) fn follow_links(&mut self, ctx: &egui::Context) {
        let urls: Vec<String> = ctx.output_mut(|o| {
            let mut urls = Vec::new();
            o.commands.retain(|c| match c {
                egui::OutputCommand::OpenUrl(u) => {
                    urls.push(u.url.clone());
                    false
                }
                _ => true,
            });
            urls
        });
        for url in urls.into_iter().filter(|u| u.starts_with("https://") || u.starts_with("http://")) {
            self.follow(&url);
        }
    }

    /// A link in a description: another Modrinth project opens here, everything else in the browser.
    pub(crate) fn follow(&mut self, url: &str) {
        let Some((slug, kind)) = modrinth_project(url) else { return open(url) };
        // Installed projects are known by Modrinth's id, links use the short name.
        let installed = self.report.iter().flat_map(|r| &r.items).find(|it| it.project.as_ref().is_some_and(|p| p.slug.eq_ignore_ascii_case(&slug)));
        let project = installed.and_then(|it| it.current.as_ref()).map_or(slug, |c| c.project.clone());
        let Some(here) = self.page.shown.take() else { return open(url) };
        let shown = self.page.infos.get(&here.project).and_then(|l| l.as_ref().ok()).map(|l| l.info.id.as_str());
        if project == here.project || shown == Some(project.as_str()) {
            self.page.shown = Some(here);
            return open(url); // a link to this very page, such as its version list: the site has more
        }
        self.page.shown = Some(here);
        self.open_over(Page { item: None, project, kind, author: String::new(), back: Tab::Mods, from: None });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mod Modrinth says it has not: no «Страница на Modrinth» leading to its «not found». The side column ends where
    /// the header's buttons do, not past them.
    #[test]
    fn a_page_gone_from_modrinth_and_its_side() {
        use egui::accesskit::Role;
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("page-gone");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut it = crate::testkit::item("mods/a-1.jar", crate::testkit::fabric("a", "1"));
        it.current = Some(model::Remote { project: "pa".into(), version: "1".into(), ..Default::default() });
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![it], copy_of: vec![None], online: Some(String::new()), ..Default::default() });
        let page = page_for(app.report.as_ref().unwrap(), 0, Tab::Mods);
        app.page.infos.insert("pa".into(), Err("http status: 404".into()));
        app.page.shown = Some(page);
        app.tab = Tab::Mods;
        let mut w = crate::testkit::Window::new(&ctx, 1400.0, 900.0);
        let t = w.settle(&mut app);
        assert!(crate::testkit::node(&t, &t!("page-modrinth")).is_none(), "no link to a page that is not there");
        let at = |name: &str| t.nodes.iter().find(|(_, n)| n.label() == Some(name) && n.role() == Role::Button).and_then(|(_, n)| n.bounds()).unwrap_or_else(|| panic!("{name}"));
        let (head, side) = (at(&t!("pages-remove")), at(&t!("page-reveal")));
        assert!(side.x1 <= head.x1 + 1.0, "the side column ends with the header: {side:?} {head:?}");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn long_versions_keep_the_side_column_in_the_window() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("page-long-version"));
        let version = "fabric-1.21.11+snapshot.1234567890".repeat(3);
        let mut it = crate::testkit::item("mods/a.jar", crate::testkit::fabric("a", &version));
        it.current = Some(model::Remote { project: "pa".into(), version: version.clone(), ..Default::default() });
        it.update = Some(model::Remote { project: "pa".into(), version, ..Default::default() });
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![it], copy_of: vec![None], online: Some(String::new()), ..Default::default() });
        app.page.infos.insert("pa".into(), Err("http status: 404".into()));
        app.page.news.insert("pa".into(), Ok(Vec::new()));
        app.page.shown = Some(page_for(app.report.as_ref().unwrap(), 0, Tab::Mods));
        app.tab = Tab::Mods;
        for (width, height) in [(900.0, 560.0), (1280.0, 820.0)] {
            let mut win = crate::testkit::Window::new(&ctx, width, height);
            let tree = win.settle(&mut app);
            let side = crate::testkit::node(&tree, &t!("page-reveal")).unwrap().bounds().unwrap();
            assert!(side.x1 <= f64::from(width), "{side:?} at {width}");
        }
    }

    #[test]
    fn local_page_follows_toggle() {
        let ctx = egui::Context::default();
        let root = crate::testkit::game_folder("toggle-page");
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.queue.pause();
        let mut item = crate::testkit::fabric_mod("a.jar", "test", "1", &[], &[]);
        item.path = root.join("mods/a.jar");
        let mut report = Report { items: vec![item], profile: crate::testkit::fabric_game(), copy_of: vec![None], ..Default::default() };
        app.page.shown = Some(page_for(&report, 0, Tab::Mods));
        report.items[0].path = root.join("mods/a.jar.disabled");
        report.items[0].enabled = false;
        let file = report.items[0].path.clone();
        app.report = Some(report);
        app.run(vec![Fix::Backup(file)]);
        let mut win = crate::testkit::Window::new(&ctx, 1200.0, 800.0);
        let tree = win.settle(&mut app);
        assert!(crate::testkit::node(&tree, &t!("pages-remove")).is_some_and(|n| n.is_disabled()));
        assert!(crate::testkit::node(&tree, &t!("catalog-install")).is_none());
    }

    /// A page opened from «Найти новое» for a mod that is installed knows its file by its project: «Другие версии»
    /// opens the versions of that file, as on a page opened from the list.
    #[test]
    fn installed_mod_from_the_catalog() {
        use crate::game::model::{Remote, Report};
        use eframe::egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
        crate::i18n::set("ru");
        let _made = crate::testkit::answers(|url, _| {
            let version = |n: &str| serde_json::json!({"id": n, "project_id": "YL57xq9U", "version_number": n, "name": n, "version_type": "release", "date_published": n, "files": [{"filename": "iris.jar"}]});
            let rest = url.strip_prefix("https://api.modrinth.com/v2/project/YL57xq9U")?;
            Some(Ok(if rest.is_empty() { serde_json::json!({"id": "YL57xq9U", "title": "Iris Shaders", "project_type": "mod"}) } else { serde_json::json!([version("1.11.8"), version("1.11.7")]) }))
        });
        let root = crate::testkit::temp("page-from-catalog");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut iris = crate::testkit::item("mods/iris.jar", crate::testkit::fabric("iris", "1.11.7"));
        iris.current = Some(Remote { project: "YL57xq9U".into(), version_id: "x".into(), version: "1.11.7".into(), ..Default::default() });
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![iris], online: Some(String::new()), ..Default::default() });
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        app.tab = Tab::Catalog;
        app.open_page(Page { item: None, project: "YL57xq9U".into(), kind: Kind::Mod, author: String::new(), back: Tab::Catalog, from: None });
        for _ in 0..3 {
            draw(&mut app, Vec::new());
        }
        let page = draw(&mut app, Vec::new());
        let button = page.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some("Другие версии")).expect("the installed file's buttons").0;
        draw(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: button, data: None })]);
        assert_eq!(app.page.versions_of.as_ref().map(|w| w.path.clone()), Some(Some(PathBuf::from("mods/iris.jar"))), "the versions of the installed file");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An abandoned mod's page in the smallest window, and in it with text twice as big: everything can be scrolled to,
    /// and what Tab reaches is in sight. The similar mods stood above what scrolls, and past them nothing could be seen.
    #[test]
    fn the_whole_page_can_be_reached() {
        use egui::{Event, Key, Modifiers, MouseWheelUnit, TouchPhase};
        crate::i18n::set("ru");
        for (width, height, low) in [(900.0, 560.0, false), (450.0, 280.0, true)] {
            let root = crate::testkit::game_folder(&format!("page-reach-{low}"));
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            let mut it = crate::testkit::item("mods/bees.jar", crate::testkit::fabric("bees", "1"));
            it.current = Some(model::Remote { project: "pb".into(), version: "1".into(), ..Default::default() });
            it.project = Some(model::Project { title: "Bees".into(), archived: true, ..Default::default() });
            app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![it], copy_of: vec![None], online: Some(String::new()), ..Default::default() });
            app.care_sync();
            let body = "A line.\n\n".repeat(40) + "The end.";
            app.page_msg(Msg::Info("pb".into(), Ok(Box::new(net::modrinth::PageInfo { id: "pb".into(), title: "Bees".into(), body, ..Default::default() }))));
            let hits = (0..5).map(|k| net::modrinth::Hit { id: format!("h{k}"), title: format!("Hit {k}"), ..Default::default() }).collect();
            app.care_msg(crate::game::care::Msg::Similar(app.care.era, "pb".into(), Ok(hits)));
            let page = page_for(app.report.as_ref().unwrap(), 0, Tab::Mods);
            app.tab = Tab::Mods;
            app.open_page(page);
            let mut w = crate::testkit::Window::new(&ctx, width, height);
            let mut t = w.settle(&mut app);
            let seen = |t: &egui::accesskit::TreeUpdate, name: &str| {
                let b = crate::testkit::node(t, name).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("no «{name}»"));
                b.y0 >= 0.0 && b.y1 <= f64::from(height)
            };
            let (back, remove) = (t!("common-back"), t!("pages-remove"));
            // By Tab, to the last of the similar mods and back up.
            for (to, modifiers) in [("Hit 4", Modifiers::NONE), (remove.as_str(), Modifiers::SHIFT)] {
                let mut on = String::new();
                for _ in 0..60 {
                    w.draw_with(&mut app, vec![Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers }]);
                    t = w.settle(&mut app);
                    let Some((_, n)) = t.nodes.iter().find(|(id, _)| *id == t.focus) else { continue };
                    let Some(b) = n.bounds() else { continue };
                    on = n.label().unwrap_or_default().to_string();
                    if ["Hit", "Выкл", "Убрать", "Закреп"].iter().any(|s| on.starts_with(s)) {
                        assert!(b.y0 >= 0.0 && b.y1 <= f64::from(height), "«{on}» is out of sight in {width}×{height}: {b:?}");
                    }
                    if on == to {
                        break;
                    }
                }
                assert_eq!(on, to, "Tab comes to it");
            }
            // By the wheel, to the end of the description.
            for _ in 0..40 {
                let delta = vec2(0.0, -200.0);
                w.draw_with(&mut app, vec![
                    Event::PointerMoved(egui::pos2(width * 0.6, height * 0.8)),
                    Event::MouseWheel { unit: MouseWheelUnit::Point, delta, phase: TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Modifiers::NONE },
                ]);
                t = w.settle(&mut app);
            }
            assert!(seen(&t, "The end."), "the description's end in {width}×{height}");
            assert!(seen(&t, &back) && !seen(&t, "Hit 0"));
            assert_eq!(seen(&t, &remove), !low, "the mod's buttons stay, unless the window is too low for that");
            let _ = std::fs::remove_dir_all(root);
        }
    }

    /// What changed in an update did not come: «Повторить» under the failure, and pressed, the failure goes and it is
    /// asked again.
    #[test]
    fn news_can_be_tried_again() {
        use crate::game::model::{Remote, Report};
        use eframe::egui::accesskit::{Action, ActionRequest, Role, TreeId};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("news-again");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut sodium = crate::testkit::item("mods/sodium.jar", crate::testkit::fabric("sodium", "0.6"));
        sodium.current = Some(Remote { project: "AANobbMI".into(), version: "0.6".into(), date: "2026-10-01".into(), ..Default::default() });
        sodium.update = Some(Remote { project: "AANobbMI".into(), version: "0.7".into(), date: "2026-11-01".into(), ..Default::default() });
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![sodium], online: Some(String::new()), ..Default::default() });
        app.page.news.insert("AANobbMI".into(), Err("http status: 503".into()));
        // Asked already as far as the page knows, so the test sends nothing to Modrinth: only the failure going is seen.
        app.page.news_wait.insert("AANobbMI".into());
        app.tab = Tab::Mods;
        app.open_page(Page { item: Some("mods/sodium.jar".into()), project: String::new(), kind: Kind::Mod, author: String::new(), back: Tab::Mods, from: None });
        let mut win = crate::testkit::Window::new(&ctx, 1280.0, 820.0);
        let t = win.settle(&mut app);
        let retry = t.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(t!("ui-retry").as_str())).expect("«Повторить» under the failure").0;
        win.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: retry, data: None })]);
        assert!(!app.page.news.contains_key("AANobbMI"), "the failure went, to be asked again");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Another game is shown before Modrinth answers: that answer is about the versions for the game before, and is not
    /// told as what is new in this one.
    #[test]
    fn news_of_the_game_before_are_dropped() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("news-late"));
        app.page.news_wait.insert("AANobbMI".into());
        let late = Msg::News(app.page.news_era, "AANobbMI".into(), Ok(Vec::new()));
        app.page.forget_news();
        app.page_msg(late);
        assert!(app.page.news.is_empty() && app.page.news_wait.is_empty(), "to be asked for this game");
        app.page_msg(Msg::News(app.page.news_era, "AANobbMI".into(), Ok(Vec::new())));
        assert!(app.page.news.contains_key("AANobbMI"));
    }

    #[test]
    fn modrinth_links_open_here() {
        let k = |u: &str| modrinth_project(u).map(|(s, k)| (s, k == Kind::Pack));
        assert_eq!(k("https://modrinth.com/mod/archers"), Some(("archers".into(), false)));
        assert_eq!(k("https://www.modrinth.com/resourcepack/fresh-animations/versions?l=x"), Some(("fresh-animations".into(), true)));
        assert_eq!(k("https://modrinth.com/project/AANobbMI#top"), Some(("AANobbMI".into(), false)));
        for other in ["https://modrinth.com/user/someone", "https://modrinth.com/modpack/x", "https://modrinth.com/mod/", "https://github.com/mod/x", "https://modrinth.com.evil.org/mod/x"] {
            assert!(modrinth_project(other).is_none(), "{other}");
        }
    }
}
