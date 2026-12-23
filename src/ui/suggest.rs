//! The mods offered under a search field once `@` is typed in it (`matching::at_word`): in the world's search and in
//! Ctrl+K. While the list is open it takes the arrows, Enter, Esc and, where it says so, Tab; the field keeps the keys and
//! the focus all the while, also while a line of the list is clicked. And the field's words with their filters lit.

use super::{GREEN, chosen_fill, grouped, letter, soft};
use crate::matching::{self, AtWord, Mark};
use super::Roomy;
use eframe::egui::{self, Key, Modifiers, Rect, RichText, Sense, WidgetInfo, accesskit, vec2};
use std::sync::Arc;

/// A mod offered.
pub struct Offer {
    pub name: String,
    pub word: String, // what goes after `@`
    pub n: usize,     // how many lines it would add
}

/// The list under a field, kept between frames by the field's owner.
#[derive(Default)]
pub struct Suggest {
    open: bool,           // shown the frame before: the field keeps Tab and Esc for it
    row: usize,           // the line chosen
    moved: bool,          // by the arrows: it is scrolled to
    at: Option<AtWord>,   // the `@` word the cursor is in
    words: Vec<String>,   // the lines' words, as shown
    shut: Option<AtWord>, // Esc closed it on this word: it opens again once the word or its place changes
}

/// A line's height; this many are in sight at once, the rest scroll.
const LINE: f32 = 28.0;
const SHOWN: usize = 8;

impl Suggest {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Esc: the list closes, the field keeps the keys; it opens again once something else is typed there.
    pub fn shut(&mut self) {
        self.shut = self.at.clone();
        self.open = false;
    }

    /// Before the field (`id`) is drawn, while it has the keys: the arrows choose a line; Enter, and Tab where `tab`, write
    /// it into `text`; Esc closes the list. True: the text changed.
    pub fn keys(&mut self, ui: &egui::Ui, id: egui::Id, text: &mut String, tab: bool) -> bool {
        if !self.open || !ui.memory(|m| m.has_focus(id)) {
            return false;
        }
        let (up, down, take, esc) = ui.input_mut(|i| {
            let mut key = |k| i.consume_key(Modifiers::NONE, k);
            (key(Key::ArrowUp), key(Key::ArrowDown), key(Key::Enter) | (tab && key(Key::Tab)), key(Key::Escape))
        });
        let n = self.words.len();
        if n > 0 && (up || down) {
            self.row = if down { (self.row + 1) % n } else { (self.row + n - 1) % n };
            self.moved = true;
        }
        if esc {
            self.shut();
        }
        take && self.write(ui.ctx(), id, text, self.row)
    }

    /// Writes line `k` in place of the `@` word, a space after it, the cursor after the space.
    fn write(&mut self, ctx: &egui::Context, id: egui::Id, text: &mut String, k: usize) -> bool {
        let (Some(at), Some(word)) = (&self.at, self.words.get(k)) else { return false };
        let (new, cursor) = matching::put_mod(text, at, word);
        *text = new;
        if let Some(mut state) = egui::TextEdit::load_state(ctx, id) {
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(cursor))));
            state.store(ctx, id);
        }
        self.open = false;
        ctx.request_repaint();
        true
    }

    /// The field (`edit`, whose id is `id`) as the list needs it: holding Esc, and Tab where `tab`, while the list is open,
    /// and keeping the focus while a line of the list is clicked.
    pub fn field(&self, ui: &mut egui::Ui, id: egui::Id, edit: egui::TextEdit, tab: bool) -> egui::text_edit::TextEditOutput {
        let keys = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, tab: tab && self.open, escape: self.open };
        let edit = edit.id(id).event_filter(keys);
        let ctx = ui.ctx().clone();
        let on_list = self.open && ctx.pointer_interact_pos().and_then(|p| ctx.layer_id_at(p)) == Some(layer(id));
        let was = ctx.options(|o| o.input_options.surrender_focus_on);
        if on_list {
            ctx.options_mut(|o| o.input_options.surrender_focus_on = egui::SurrenderFocusOn::Never);
        }
        let out = edit.show(ui);
        ctx.options_mut(|o| o.input_options.surrender_focus_on = was);
        out
    }

    /// After the field: the letters typed of the `@` word its cursor is in, while the list may open there. The list stays
    /// closed unless `list` is called this frame.
    pub fn typed(&mut self, out: &egui::text_edit::TextEditOutput, text: &str) -> Option<String> {
        self.open = false;
        let focused = out.response.response.has_focus();
        let cursor = out.cursor_range.filter(|r| focused && r.is_empty()).map(|r| r.primary.index.0);
        self.at = cursor.and_then(|c| matching::at_word(text, c));
        if self.shut.is_some() && self.shut != self.at {
            self.shut = None;
        }
        if self.shut.is_some() {
            return None;
        }
        self.at.as_ref().map(|a| a.typed.clone())
    }

    /// The list under the field (`out`, `id`), of `offers` in the order given; `paint` draws line `k`'s picture in its
    /// square. A click on a line writes it, as Enter does. True: the text changed. `tab`: Tab writes too (said under it).
    #[allow(clippy::too_many_arguments)] // the field's three, the list's three: all of one call
    pub fn list(&mut self, ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, id: egui::Id, text: &mut String, offers: &[Offer], tab: bool, paint: impl Fn(&egui::Painter, Rect, usize)) -> bool {
        if self.at.is_none() || offers.is_empty() {
            return false;
        }
        if self.words.iter().ne(offers.iter().map(|o| &o.word)) {
            self.row = 0;
            self.words = offers.iter().map(|o| o.word.clone()).collect();
        }
        self.row = self.row.min(offers.len() - 1);
        self.open = true;
        let field = out.response.response.rect;
        let width = field.width().clamp(360.0, 440.0);
        let (row, moved) = (self.row, std::mem::take(&mut self.moved));
        let mut clicked = None;
        let shown = egui::Area::new(layer(id).id).order(egui::Order::Foreground).fixed_pos(field.left_bottom() + vec2(0.0, 4.0)).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).inner_margin(6).show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(t!("suggest-title")).size(12.5).weak());
                egui::ScrollArea::vertical().max_height(SHOWN as f32 * LINE).roomy(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (k, o) in offers.iter().enumerate() {
                        if line(ui, o, k == row, moved, |p, r| paint(p, r, k)).clicked() {
                            clicked = Some(k);
                        }
                    }
                });
                // Said by a screen reader as the arrows choose: the focus stays in the field.
                if let Some(o) = offers.get(row)
                    && super::reader(ui)
                {
                    let (_, said) = ui.allocate_exact_size(vec2(0.0, 0.0), Sense::hover());
                    said.widget_info(|| WidgetInfo::labeled(accesskit::Role::Label, true, words(o)));
                    said.ctx.accesskit_node_builder(said.id, |n| n.set_live(accesskit::Live::Polite));
                }
                ui.add_space(2.0);
                let keys = t!("suggest-keys", tab = if tab { "yes" } else { "no" });
                ui.add(egui::Label::new(RichText::new(keys).size(12.5).weak()).wrap());
            });
        });
        over(ui, shown.response.layer_id);
        clicked.is_some_and(|k| self.write(ui.ctx(), id, text, k))
    }
}

/// A list over the window its field is in stays over it, also after that window is clicked (a window under the list's
/// order is under it anyway).
pub fn over(ui: &egui::Ui, list: egui::LayerId) {
    if ui.layer_id().order == list.order {
        ui.ctx().set_sublayer(ui.layer_id(), list);
    }
}

/// The list's own layer, by its field's id.
fn layer(id: egui::Id) -> egui::LayerId {
    egui::LayerId::new(egui::Order::Foreground, id.with("mods-offered"))
}

/// A line of the list: the mod's picture, its name, how many lines it would add.
fn line(ui: &mut egui::Ui, o: &Offer, chosen: bool, moved: bool, paint: impl Fn(&egui::Painter, Rect)) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), LINE), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| WidgetInfo::selected(accesskit::Role::ListBoxOption, true, chosen, words(o)));
    if chosen && moved {
        resp.scroll_to_me(None);
    }
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let v = ui.visuals().clone();
    if chosen {
        ui.painter().rect_filled(rect, 6.0, chosen_fill(&v));
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, v.widgets.hovered.weak_bg_fill);
    }
    paint(ui.painter(), Rect::from_center_size(rect.left_center() + vec2(18.0, 0.0), vec2(20.0, 20.0)));
    let font = egui::TextStyle::Body.resolve(ui.style());
    let n = ui.painter().layout_no_wrap(grouped(o.n), font.clone(), v.weak_text_color());
    let right = rect.right() - 8.0 - n.size().x;
    ui.painter().galley(egui::pos2(right, rect.center().y - n.size().y / 2.0), n, v.weak_text_color());
    let mut job = egui::text::LayoutJob::simple_singleline(o.name.clone(), font, if chosen { v.strong_text_color() } else { v.text_color() });
    job.wrap = egui::text::TextWrapping::truncate_at_width((right - rect.left() - 46.0).max(20.0));
    let name = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(rect.left() + 36.0, rect.center().y - name.size().y / 2.0), name, v.text_color());
    resp
}

/// What a reader says of a line: "Farmer's Delight, 37".
fn words(o: &Offer) -> String {
    format!("{}, {}", o.name, o.n)
}

/// A mod's picture in `rect`: its icon if the list of mods has it in the shared texture already (nothing loads it from
/// here), else its first letter.
pub fn mod_icon(p: &egui::Painter, rect: Rect, url: &str, name: &str) {
    match super::images::icon_shown(url) {
        Some((texture, uv)) => {
            p.add(egui::epaint::RectShape::filled(rect, rect.width() * 0.22, egui::Color32::WHITE).with_texture(texture, uv));
        }
        None => letter(p, rect, name),
    }
}

/// A search field's words with their filters lit (`matching::marks`): `@mod` green, `-@mod` paler green, `-word` grey.
/// For `TextEdit::layouter`: the field's own font and colour otherwise.
pub fn lit(ui: &egui::Ui, text: &str) -> Arc<egui::Galley> {
    let style = ui.style();
    let font = style.override_font_id.clone().unwrap_or_else(|| egui::TextStyle::Body.resolve(style));
    let plain = style.visuals.override_text_color.unwrap_or_else(|| style.visuals.widgets.inactive.text_color());
    let height = ui.fonts_mut(|f| f.row_height(&font)) + style.spacing.extra_text_line_spacing;
    let mut job = egui::text::LayoutJob { keep_trailing_whitespace: true, ..Default::default() };
    let mut add = |part: &str, color| {
        let format = egui::TextFormat { font_id: font.clone(), color, line_height: Some(height), ..Default::default() };
        job.append(part, 0.0, format);
    };
    let mut at = 0;
    for (r, mark) in matching::marks(text) {
        add(&text[at..r.start], plain);
        let color = match mark {
            Mark::Mod => *GREEN,
            Mark::NotMod => soft(*GREEN, 0.7),
            Mark::Not => style.visuals.weak_text_color(),
            Mark::Phrase => plain,
        };
        add(&text[r.clone()], color);
        at = r.end;
    }
    add(&text[at..], plain);
    ui.fonts_mut(|f| f.layout_job(job))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// After `@` the list opens; the arrows choose, Enter writes the mod and the field keeps the keys; Esc closes the list
    /// only; a click on a line writes it too.
    #[test]
    fn mods_offered_after_at() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let id = egui::Id::unique("suggest-test");
        let offers = [("Minecraft", "minecraft", 120), ("Farmer's Delight", "farmersdelight", 37), ("Friends&Foes", "friendsfoes", 14)];
        let mut s = Suggest::default();
        let mut text = String::from("пирог @f");
        let mut time = 0.0;
        let rects = std::cell::RefCell::new(Vec::new());
        let mut frame = |s: &mut Suggest, text: &mut String, events: Vec<egui::Event>| {
            time += 0.2;
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0));
            let input = egui::RawInput { events, time: Some(time), screen_rect: Some(screen), ..Default::default() };
            let mut changed = false;
            ctx.run_ui(input, |ui| {
                changed |= s.keys(ui, id, text, true);
                let out = s.field(ui, id, egui::TextEdit::singleline(text).desired_width(280.0), true);
                let typed = s.typed(&out, text);
                let shown: Vec<Offer> = offers
                    .iter()
                    .filter(|(_, w, _)| typed.as_ref().is_some_and(|t| w.starts_with(t.as_str())))
                    .map(|&(name, word, n)| Offer { name: name.into(), word: word.into(), n })
                    .collect();
                changed |= s.list(ui, &out, id, text, &shown, true, |_, r, _| rects.borrow_mut().push(r));
            })
            .textures_delta
            .clear();
            changed
        };
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
        let focused = |ctx: &egui::Context| ctx.memory(|m| m.has_focus(id));

        frame(&mut s, &mut text, vec![]);
        ctx.memory_mut(|m| m.request_focus(id));
        frame(&mut s, &mut text, vec![]);
        frame(&mut s, &mut text, vec![]);
        assert!(s.is_open(), "the cursor is at the end, in «@f»");
        assert_eq!(s.words, ["farmersdelight", "friendsfoes"]);
        frame(&mut s, &mut text, vec![key(Key::ArrowDown)]);
        assert!(frame(&mut s, &mut text, vec![key(Key::Enter)]));
        assert_eq!(text, "пирог @friendsfoes ");
        frame(&mut s, &mut text, vec![]);
        assert!(focused(&ctx) && !s.is_open(), "written: the list closes, the keys stay");

        text.push('@'); // as if typed: the cursor goes to the end
        frame(&mut s, &mut text, vec![key(Key::End)]);
        frame(&mut s, &mut text, vec![]);
        assert!(s.is_open() && s.words.len() == 3, "an @ alone: all of them");
        frame(&mut s, &mut text, vec![key(Key::Escape)]);
        frame(&mut s, &mut text, vec![]);
        assert!(focused(&ctx) && !s.is_open() && text.ends_with('@'), "Esc: only the list closes");

        text.push('m');
        frame(&mut s, &mut text, vec![key(Key::End)]);
        frame(&mut s, &mut text, vec![]);
        assert!(s.is_open(), "another letter: open again");
        rects.borrow_mut().clear();
        frame(&mut s, &mut text, vec![]);
        let at = rects.borrow()[0].center();
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        frame(&mut s, &mut text, vec![egui::Event::PointerMoved(at)]);
        frame(&mut s, &mut text, vec![button(true)]);
        assert!(frame(&mut s, &mut text, vec![button(false)]));
        assert_eq!(text, "пирог @friendsfoes @minecraft ");
        frame(&mut s, &mut text, vec![]);
        assert!(focused(&ctx), "clicked: the keys stay in the field");
    }
}
