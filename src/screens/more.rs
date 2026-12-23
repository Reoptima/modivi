//! «Ещё»: what is not needed every day, in four groups under headings — cards while each card has room for its whole
//! line, else a list (a narrow window, big text) — and the way back from the pages behind it.

use crate::ui::*;
use crate::{App, Tab, os::open};
use eframe::egui::{self, FontId, Galley, Rect, RichText, Sense, WidgetInfo, accesskit, pos2, vec2};
use std::sync::Arc;

/// Where «Назад» of each page behind «Ещё» goes: the page it was opened from (the first page, a crash, Ctrl+K…).
#[derive(Default)]
pub(crate) struct More {
    back: Vec<(Tab, Tab)>,
}

/// The narrowest a card may be; narrower, the page is a list. In points, so big text and a narrow window both bring
/// the list: a 1707×996 window has 3 columns, 1280×820 or text at 150 % 2, text at 200 % or 900×560 the list.
const CARD_MIN: f32 = 380.0;
const GAP: f32 = 8.0; // between cards
const PAD: f32 = 14.0; // inside a card
const SQUARE: f32 = 38.0; // a card's icon
const ROW_SQUARE: f32 = 32.0; // a row's icon
const MARK: f32 = 18.0; // the arrow at a row's end, the "opens outside" mark of a card

/// A place on «Ещё»: what it opens, its icon, name and line.
struct Place {
    what: &'static str,
    icon: Icon,
    name: String,
    text: String,
}

impl Place {
    /// It opens outside Modivi (the game's folder in Explorer): marked so, not with an arrow into a page.
    fn outside(&self) -> bool {
        self.what == "folder"
    }

    /// A section still in the works («Свой сервер», until it is reviewed): a «Бета» pill by its name.
    fn beta(&self) -> bool {
        self.what == "own_server"
    }
}

/// The «Бета» pill: its words and how wide it is drawn (`pill_at` pads the words by 14 points).
fn beta_pill(ui: &egui::Ui) -> (String, f32) {
    let words = t!("common-beta");
    let w = ui.painter().layout_no_wrap(words.clone(), FontId::proportional(12.5), egui::Color32::WHITE).size().x + 14.0;
    (words, w)
}

/// Draws the «Бета» pill with its right edge at `right`.
fn draw_beta(ui: &egui::Ui, right: egui::Pos2) {
    pill_at(ui, right, &t!("common-beta"), BLUE.gamma_multiply(0.22), ui.visuals().strong_text_color());
}

/// The groups, each with its places, what a player looks for first coming first. Another launcher's game moves to a
/// new game version in that launcher: no place for it then.
fn groups(official: bool) -> Vec<(String, Vec<Place>)> {
    let place = |what, icon, (name, text): (String, String)| Place { what, icon, name, text };
    let folder = if official { t!("more-folder.text") } else { t!("more-folder.other") };
    let mut game = vec![
        place("quiz", Icon::Choose, (t!("more-quiz"), t!("more-quiz.text"))),
        place("speed", Icon::Gauge, crate::game::speed::tile()),
        place("keys", Icon::Keyboard, crate::game::keys::tile()),
        place("tune", Icon::Sliders, (t!("more-tune"), t!("more-tune.text"))),
        place("upgrade", Icon::Up, (t!("more-upgrade"), t!("more-upgrade.text"))),
    ];
    game.retain(|p| official || p.what != "upgrade");
    vec![
        (t!("more-group-game"), game),
        (
            t!("more-group-network"),
            vec![
                place("share", Icon::Share, (t!("more-share"), t!("more-share.text"))),
                place("server", Icon::Friends, (t!("more-server"), t!("more-server.text"))),
                place("own_server", Icon::Server, (t!("more-own-server"), t!("more-own-server.text"))),
            ],
        ),
        (
            t!("more-group-files"),
            vec![place("space", Icon::Disk, crate::game::space::tile()), place("folder", Icon::Folder, (t!("more-folder"), folder))],
        ),
        (
            t!("more-group-modivi"),
            vec![
                place("history", Icon::Clock, (t!("more-history"), t!("more-history.text"))),
                place("settings", Icon::Gear, (t!("more-settings"), t!("more-settings.text"))),
                place("access", Icon::Access, (t!("more-access"), t!("more-access.text"))),
            ],
        ),
    ]
}

/// Width of the label, icon, padding and spacing of each button in a More row.
pub(crate) fn buttons_width<'a>(ui: &egui::Ui, labels: impl Iterator<Item = &'a str>) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let padding = 2.0 * (ui.spacing().item_spacing.x + ui.spacing().button_padding.x) + 15.0;
    labels.map(|s| ui.painter().layout_no_wrap(s.to_owned(), font.clone(), egui::Color32::WHITE).size().x + padding).sum()
}

/// The two rows below the More grid. Keep the action order when the
/// translated buttons wrap below the heading in a narrow window.
pub(super) fn footer_row<R>(
    ui: &mut egui::Ui, icon: Icon, title: &str, subtitle: &str, labels: &[&str],
    buttons: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let v = ui.visuals();
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(16, 12)).corner_radius(14.0);
    let frame = if icon == Icon::Heart {
        let border = if contrast() { v.widgets.inactive.bg_stroke } else { v.widgets.noninteractive.bg_stroke };
        frame.stroke(border)
    } else {
        frame.fill(v.faint_bg_color)
    };
    frame.show(ui, |ui| {
        let width = ui.available_width();
        ui.set_width(width);
        let measure = |s: &str, font: FontId| ui.painter().layout_no_wrap(s.to_owned(), font, egui::Color32::WHITE).size();
        let name = measure(title, FontId::proportional(16.5));
        let detail = measure(subtitle, egui::TextStyle::Body.resolve(ui.style()));
        let gap = ui.spacing().item_spacing.x;
        let head = 21.0 + gap + name.x.max(detail.x);
        let controls = buttons_width(ui, labels.iter().copied());
        let heading = |ui: &mut egui::Ui| {
            icons::show(ui, icon, 21.0, *GREEN);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let h = ui.add(egui::Label::new(RichText::new(title).size(16.5).strong()).wrap());
                as_heading(&h, 2);
                ui.add(egui::Label::new(RichText::new(subtitle).weak()).wrap());
            });
        };
        if width >= head + controls + 16.0 {
            egui::Sides::new().height(name.y + detail.y + 2.0).shrink_left().show(ui, heading, |ui| in_order(ui, buttons)).1
        } else {
            ui.horizontal(heading);
            ui.add_space(4.0);
            ui.horizontal_wrapped(buttons).inner
        }
    })
}

impl App {
    /// «Ещё»: the groups as cards or as a list, then the tour's row and the card about supporting Modivi.
    pub(crate) fn more(&mut self, ui: &mut egui::Ui) {
        let page_top = ui.cursor().top();
        page_title(ui, &t!("main-nav-more"), &t!("more-about"));
        let n = columns(ui.available_width(), GAP, CARD_MIN, 3);
        let mut hit = None;
        for (k, (head, places)) in groups(self.game.is_none()).iter().enumerate() {
            if k > 0 {
                ui.add_space(14.0);
            }
            let words = ui.label(RichText::new(head).size(17.0).strong());
            as_heading(&words, 2);
            let mut group = words.rect; // the heading and its places: what the tour's tips light up
            ui.add_space(2.0);
            let shown: Vec<(&Place, egui::Response)> = if n > 1 {
                places.chunks(n).flat_map(|row| cards(ui, row, n)).collect()
            } else {
                // The rows of a group close together: the group is one block under its heading.
                let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 3.0);
                let rows = places.iter().map(|p| (p, row(ui, p))).collect();
                ui.spacing_mut().item_spacing.y = gap;
                rows
            };
            for (p, resp) in shown {
                group = group.union(resp.rect);
                if resp.clicked() {
                    hit = Some(p.what);
                }
            }
            // The tour's tips light up each group; the page scrolls only when the group or the card's room is out of
            // sight. The first group shows the page as it opens, its title too, when that fits with the card's room.
            if let Some(&spot) = crate::screens::tour::GROUPS.get(k) {
                self.spots.insert(spot, group);
                if let Some(mut view) = self.tour_view(ui.ctx(), spot, group) {
                    if k == 0 && view.bottom() - page_top <= ui.clip_rect().height() {
                        view.min.y = view.min.y.min(page_top);
                    }
                    ui.scroll_to_rect(view, None);
                }
            }
        }
        ui.add_space(14.0);
        let tour = crate::screens::tour::more_row(ui); // the tour: the main things, more tips, what Modivi can do
        ui.add_space(14.0);
        self.support_card(ui); // supporting Modivi: its own quiet card
        ui.add_space(8.0);
        if crate::net::update_view::more_version(ui) {
            self.open_updates();
        }
        if self.tour.is_some() {
            // Room under the page while the tour's tips are on: in a low window the card about the last group may
            // need it to go under that group.
            ui.add_space(ui.ctx().content_rect().height() * 0.6);
        }
        match hit {
            Some("upgrade") => self.sub_page(Tab::Upgrade),
            Some("quiz") => self.open_quiz(false),
            Some("speed") => self.open_options(crate::game::options::Screen::Speed),
            Some("keys") => self.open_options(crate::game::options::Screen::Keys),
            Some("share") => self.sub_page(Tab::Share),
            Some("server") => self.open_servers(),
            Some("own_server") => self.open_own_server(),
            Some("history") => self.open_history(),
            Some("space") => self.open_space(),
            Some("access") => self.open_access(),
            Some("settings") => self.open_settings(),
            Some("folder") => open(&self.root),
            Some("tune") => self.open_tune(crate::screens::settings::Target::All),
            _ => {}
        }
        match tour {
            Some(crate::screens::tour::Row::Part(part)) => self.start_part(part),
            Some(crate::screens::tour::Row::Help) => self.open_help(),
            Some(crate::screens::tour::Row::News) => self.open_news(),
            None => {}
        }
    }

    /// Shows `tab`, a page behind «Ещё»: its «Назад» comes back to the page shown now.
    pub(crate) fn sub_page(&mut self, tab: Tab) {
        self.close_page();
        self.tune_leave();
        self.opts.open = None;
        if self.tab != tab {
            let from = self.tab;
            self.more.back.retain(|(t, _)| *t != tab);
            self.more.back.push((tab, from));
        }
        self.tab = tab;
    }

    /// «Назад» of the page behind «Ещё» shown: to where it was opened from (by default «Ещё»).
    pub(crate) fn sub_back(&mut self) {
        let here = self.tab;
        self.tab = self.more.back.iter().find(|(t, _)| *t == here).map_or(Tab::More, |b| b.1);
    }
}

/// A place's name over its line, laid out `w` wide: never cut, however long the line in a language is.
fn words(ui: &egui::Ui, p: &Place, w: f32) -> (Arc<Galley>, Arc<Galley>) {
    let v = ui.visuals();
    let name = ui.painter().layout(p.name.clone(), FontId::proportional(16.5), v.strong_text_color(), w);
    let line = ui.painter().layout(p.text.clone(), egui::TextStyle::Body.resolve(ui.style()), v.weak_text_color(), w);
    (name, line)
}

/// What a card and a row share: all of it is clicked (and Enter on it), a hand for the pointer, its glow under the
/// pointer (0..1), how high its icon is lifted then (playful: `lifted`), and its name and line for a screen reader.
fn press(ui: &mut egui::Ui, rect: Rect, p: &Place) -> (egui::Response, f32, f32) {
    let resp = ui.interact(rect, egui::Id::unique(("more-place", p.what)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| WidgetInfo::labeled(accesskit::Role::Button, true, &p.name));
    let about = if p.beta() { format!("{} {}", p.text, t!("common-beta.text")) } else { p.text.clone() };
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(about));
    let glow = ui.ctx().animate_bool_with_time(resp.id.with("glow"), resp.hovered(), anim(0.15));
    let lift = lifted(ui.ctx(), resp.id, resp.hovered());
    (resp, glow, lift)
}

/// The edge of a card or a row, green under the pointer. In the contrast mode always there, 7 : 1 as the fields.
fn edge(ui: &egui::Ui, glow: f32, quiet: egui::Color32) -> egui::Stroke {
    let v = ui.visuals();
    let line = if contrast() { v.widgets.inactive.bg_stroke.color } else { quiet };
    egui::Stroke::new(1.0, mix(line, ACCENT.gamma_multiply(0.7), glow))
}

/// A row of `n` cards across the page, as tall as the tallest one's words.
fn cards<'a>(ui: &mut egui::Ui, row: &'a [Place], n: usize) -> Vec<(&'a Place, egui::Response)> {
    let width = ui.available_width();
    let col = (width - (n - 1) as f32 * GAP) / n as f32;
    let beta = beta_pill(ui).1 + 6.0;
    let mark = |p: &Place| if p.outside() { MARK + 4.0 } else if p.beta() { beta } else { 0.0 };
    let laid: Vec<_> = row.iter().map(|p| words(ui, p, col - 2.0 * PAD - SQUARE - 12.0 - mark(p))).collect();
    let tall = laid.iter().map(|(a, b)| a.size().y + 2.0 + b.size().y).fold(SQUARE, f32::max) + 2.0 * PAD;
    let (strip, _) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
    let out = row
        .iter()
        .zip(laid)
        .enumerate()
        .map(|(k, (p, (name, line)))| {
            let rect = Rect::from_min_size(strip.min + vec2(k as f32 * (col + GAP), 0.0), vec2(col, tall));
            let (resp, glow, lift) = press(ui, rect, p);
            let v = ui.visuals();
            let fill = mix(v.faint_bg_color, v.widgets.hovered.weak_bg_fill, glow);
            let painter = ui.painter();
            painter.rect(rect, 14.0, fill, edge(ui, glow, v.widgets.inactive.weak_bg_fill), egui::StrokeKind::Inside);
            tinted_icon(painter, Rect::from_min_size(rect.min + vec2(PAD, PAD - lift), vec2(SQUARE, SQUARE)), p.icon, glow);
            let x = rect.left() + PAD + SQUARE + 12.0;
            let under = rect.top() + PAD + name.size().y + 2.0;
            let name_mid = rect.top() + PAD + name.rows.first().map_or(name.size().y, |r| r.rect().height()) / 2.0;
            painter.galley(pos2(x, rect.top() + PAD), name, v.text_color());
            painter.galley(pos2(x, under), line, v.text_color());
            if p.outside() {
                let at = Rect::from_min_size(pos2(rect.right() - PAD - MARK, rect.top() + PAD), vec2(MARK, MARK));
                icons::paint(painter, at.shrink(2.0), Icon::Out, v.weak_text_color());
            }
            if p.beta() {
                draw_beta(ui, pos2(rect.right() - PAD, name_mid));
            }
            (p, resp)
        })
        .collect();
    ui.add_space(GAP);
    out
}

/// A row of the list, as in Windows' Settings: the icon, the name with its whole line under it, and an arrow into
/// the page (or the "opens outside" mark).
fn row(ui: &mut egui::Ui, p: &Place) -> egui::Response {
    let width = ui.available_width();
    let beta = if p.beta() { beta_pill(ui).1 + 8.0 } else { 0.0 };
    let (name, line) = words(ui, p, width - 24.0 - ROW_SQUARE - 12.0 - MARK - 8.0 - beta);
    let tall = (name.size().y + 1.0 + line.size().y).max(ROW_SQUARE) + 20.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
    let (resp, glow, lift) = press(ui, rect, p);
    let v = ui.visuals();
    let fill = mix(v.faint_bg_color, v.widgets.hovered.weak_bg_fill, glow);
    let painter = ui.painter();
    painter.rect(rect, 8.0, fill, edge(ui, glow, egui::Color32::TRANSPARENT), egui::StrokeKind::Inside);
    tinted_icon(painter, Rect::from_min_size(rect.min + vec2(12.0, 10.0 - lift), vec2(ROW_SQUARE, ROW_SQUARE)), p.icon, glow);
    let x = rect.left() + 12.0 + ROW_SQUARE + 12.0;
    let under = rect.top() + 10.0 + name.size().y + 1.0;
    painter.galley(pos2(x, rect.top() + 10.0), name, v.text_color());
    painter.galley(pos2(x, under), line, v.text_color());
    let mark = if p.outside() { Icon::Out } else { Icon::Next };
    let at = Rect::from_center_size(pos2(rect.right() - 12.0 - MARK / 2.0, rect.center().y), vec2(14.0, 14.0));
    icons::paint(painter, at, mark, v.weak_text_color());
    if p.beta() {
        draw_beta(ui, pos2(rect.right() - 12.0 - MARK - 8.0, rect.center().y));
    }
    resp
}
