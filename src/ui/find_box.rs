//! The search box over a list, and the words it finds lit up in what is shown. The box has a magnifier inside, an edge
//! one can see, and a cross that clears it (Esc does too, while the box has the keys).

use crate::matching::{dense, plain};
use crate::ui::{ACCENT, Icon, Tip, Tone, anim, icons};
use eframe::egui::{self, Color32, FontId, Key, Margin, Modifiers, Rect, Sense, Stroke, vec2};

/// The box's edge: 3 : 1 to the page, a card and a window in both themes (WCAG 1.4.11), where the field's own fill is
/// barely a shade apart (1.06 : 1); 7 : 1 in the contrast mode.
const EDGE: Tone = Tone(Color32::from_gray(110), Color32::from_gray(130), Color32::from_gray(180), Color32::from_gray(66));

/// Room inside the box: the magnifier on the left, the cross on the right.
const LEFT: i8 = 32;
const RIGHT: i8 = 30;

/// The box, at least `width` wide and as wide as `hint` needs. Changed when something is typed or cleared.
pub fn show(ui: &mut egui::Ui, text: &mut String, id: egui::Id, hint: &str, width: f32) -> egui::Response {
    // Esc clears what is typed and leaves the keys here; Esc in an empty box lets it go. egui itself lets a box go at
    // the first Esc, before the frame is drawn, unless the box keeps Esc for itself (`escape` in its filter).
    let esc = ui.memory(|m| m.has_focus(id)) && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let mut cleared = esc && !text.is_empty();
    if cleared {
        text.clear();
    } else if esc {
        ui.memory_mut(|m| m.surrender_focus(id));
    }
    let font = egui::TextStyle::Body.resolve(ui.style());
    let need = ui.fonts_mut(|f| f.layout_no_wrap(hint.to_string(), font, Color32::WHITE).size().x) + f32::from(LEFT + RIGHT) + 4.0;
    let margin = Margin { left: LEFT, right: RIGHT, top: 7, bottom: 7 };
    let keys = egui::EventFilter { escape: true, horizontal_arrows: true, vertical_arrows: true, tab: false };
    let mut resp = ui
        .scope(|ui| {
            let v = ui.visuals_mut();
            v.widgets.inactive.bg_stroke = Stroke::new(1.0, *EDGE);
            v.text_cursor.blink = false; // a blinking cursor would wake the program twice a second
            let edit = egui::TextEdit::singleline(text).id(id).hint_text(hint).event_filter(keys);
            ui.add(edit.desired_width(width.max(need)).margin(margin).min_size(vec2(0.0, 34.0)).align(egui::Align2::LEFT_CENTER))
        })
        .inner;
    // Its name for a reader is what it looks in; egui gives a box only the grey words, which go once one types.
    crate::ui::name_for_reader(&resp, || hint.to_string());
    let rect = resp.rect;
    let weak = ui.visuals().weak_text_color();
    icons::paint(ui.painter(), Rect::from_center_size(rect.left_center() + vec2(17.0, 0.0), vec2(16.0, 16.0)), Icon::Search, weak);

    // The cross shows up quickly when there is something to clear (the system's animation setting is kept).
    let seen = ui.ctx().animate_bool_with_time(id.with("cross"), !text.is_empty(), anim(0.12));
    if seen > 0.0 {
        let at = Rect::from_center_size(rect.right_center() - vec2(17.0, 0.0), vec2(24.0, 24.0));
        let v = ui.visuals();
        let mut color = v.text_color().gamma_multiply(seen);
        if !text.is_empty() {
            let cross = ui.interact(at, id.with("clear"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).tip(t!("find_box-clear"));
            if cross.hovered() {
                ui.painter().rect_filled(at, 6.0, ui.visuals().widgets.hovered.weak_bg_fill);
                color = ui.visuals().strong_text_color();
            }
            if cross.clicked() {
                text.clear();
                ui.memory_mut(|m| m.request_focus(id));
                cleared = true;
            }
        }
        icons::paint(ui.painter(), at.shrink(6.0), Icon::Close, color);
    }
    if cleared {
        resp.mark_changed();
    }
    resp
}

/// The light behind the letters found.
pub fn mark() -> Color32 {
    ACCENT.gamma_multiply(0.3)
}

/// `text` on one line of `width` (cut with "…"), with the words typed (`toks`, made plain as `matching::fold` makes
/// them) lit where they are found in it: from the beginning of a word, or inside it from three letters on.
pub fn lit(text: &str, toks: &[String], font: FontId, color: Color32, mark: Color32, width: f32) -> egui::text::LayoutJob {
    let chars: Vec<char> = text.chars().collect();
    let mut on = vec![false; chars.len()];
    let mut k = 0;
    while k < chars.len() {
        if !chars[k].is_alphanumeric() {
            k += 1;
            continue;
        }
        let start = k;
        // Numbers are words apart from letters, as in `fold`.
        while k < chars.len() && chars[k].is_alphanumeric() && (k == start || chars[k].is_alphabetic() == chars[k - 1].is_alphabetic()) {
            k += 1;
        }
        // The word in small letters without accents, a letter for a letter, so places in it are places in the text.
        let word: Vec<char> = chars[start..k].iter().map(|&c| plain(c.to_lowercase().next().unwrap_or(c))).collect();
        for t in toks {
            let t: Vec<char> = t.chars().collect();
            if t.is_empty() || t.len() > word.len() {
                continue;
            }
            let at = (0..=word.len() - t.len()).find(|&i| word[i..i + t.len()] == t[..]);
            if let Some(at) = at.filter(|&at| at == 0 || t.len() >= 3 || t.iter().any(|&c| dense(c))) {
                on[start + at..start + at + t.len()].iter_mut().for_each(|x| *x = true);
            }
        }
    }
    let wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let mut job = egui::text::LayoutJob { wrap, ..Default::default() };
    let mut k = 0;
    while k < chars.len() {
        let lit = on[k];
        let start = k;
        while k < chars.len() && on[k] == lit {
            k += 1;
        }
        let part: String = chars[start..k].iter().collect();
        let mut format = egui::TextFormat::simple(font.clone(), color);
        if lit {
            format.background = mark;
        }
        job.append(&part, 0.0, format);
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::contrast;

    fn parts(job: &egui::text::LayoutJob) -> Vec<(&str, bool)> {
        job.sections.iter().map(|s| (&job.text[s.byte_range.start.0..s.byte_range.end.0], s.format.background == Color32::RED)).collect()
    }

    #[test]
    fn lit_where_found() {
        let font = || FontId::proportional(12.0);
        let job = lit("Show Food values", &["food".into(), "val".into()], font(), Color32::WHITE, Color32::RED, 300.0);
        assert_eq!(parts(&job), [("Show ", false), ("Food", true), (" ", false), ("val", true), ("ues", false)]);
        let job = lit("Option12", &["12".into()], font(), Color32::WHITE, Color32::RED, 300.0);
        assert_eq!(parts(&job), [("Option", false), ("12", true)]);
        // Inside a word only from three letters on, as `matching` finds; accents and big letters do not matter.
        assert_eq!(parts(&lit("Sodium", &["di".into()], font(), Color32::WHITE, Color32::RED, 300.0)), [("Sodium", false)]);
        assert_eq!(parts(&lit("Sodium Extra", &["dium".into()], font(), Color32::WHITE, Color32::RED, 300.0)), [("So", false), ("dium", true), (" Extra", false)]);
        assert_eq!(parts(&lit("Élytra Ёлка", &["ely".into(), "елк".into()], font(), Color32::WHITE, Color32::RED, 300.0)), [("Ély", true), ("tra ", false), ("Ёлк", true), ("а", false)]);
        // Nothing typed: one plain part.
        assert_eq!(parts(&lit("Sodium", &[], font(), Color32::WHITE, Color32::RED, 300.0)), [("Sodium", false)]);
    }

    /// Esc clears what is typed and keeps the keys in the box; Esc in the empty box lets it go; the cross clears too.
    #[test]
    fn cleared_by_esc_and_by_the_cross() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let id = egui::Id::unique("find-box-test");
        let mut text = String::from("sodium");
        let mut time = 0.0;
        let mut frame = |text: &mut String, events: Vec<egui::Event>| {
            time += 0.2; // past the cross's showing up, and short enough between press and release for a click
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0));
            let input = egui::RawInput { events, time: Some(time), screen_rect: Some(screen), ..Default::default() };
            let mut resp = None;
            ctx.run_ui(input, |ui| resp = Some(show(ui, text, id, "Найти", 230.0))).textures_delta.clear();
            resp.expect("drawn")
        };
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
        let focused = |ctx: &egui::Context| ctx.memory(|m| m.has_focus(id));

        frame(&mut text, vec![]);
        ctx.memory_mut(|m| m.request_focus(id));
        frame(&mut text, vec![]);
        let resp = frame(&mut text, vec![key(Key::Escape)]);
        assert_eq!(text, "");
        assert!(resp.changed() && focused(&ctx), "cleared, and the keys stay in the box");
        let resp = frame(&mut text, vec![key(Key::Escape)]);
        assert!(!resp.changed() && !focused(&ctx), "the empty box lets go");

        text = "iris".into();
        let rect = frame(&mut text, vec![]).rect;
        let cross = rect.right_center() - vec2(17.0, 0.0);
        let button = |pressed| egui::Event::PointerButton { pos: cross, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        frame(&mut text, vec![egui::Event::PointerMoved(cross)]);
        frame(&mut text, vec![button(true)]);
        let resp = frame(&mut text, vec![button(false)]);
        assert_eq!(text, "");
        assert!(resp.changed() && focused(&ctx), "cleared by the cross, ready for new words");
    }

    /// The edge reads 3 : 1 against the page, a card and a window, in both themes; 7 : 1 in the contrast mode.
    #[test]
    fn the_edge_is_seen() {
        let modes = [(egui::Theme::Dark, false, EDGE.0, 3.0), (egui::Theme::Light, false, EDGE.1, 3.0), (egui::Theme::Dark, true, EDGE.2, 7.0), (egui::Theme::Light, true, EDGE.3, 7.0)];
        for (theme, hc, edge, least) in modes {
            let v = crate::ui::visuals(theme, hc);
            for (what, under) in [("page", v.panel_fill), ("card", v.faint_bg_color), ("window", v.window_fill), ("field", v.text_edit_bg_color())] {
                let c = contrast(edge, under);
                assert!(c >= least, "{theme:?} (contrast mode: {hc}): the edge on the {what} is {c:.2} : 1");
            }
        }
    }
}
