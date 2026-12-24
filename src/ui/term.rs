//! Words in a sentence that want explaining, as Jira draws them: a dotted line under them, and on hovering (or when
//! Tab brings the focus there) a tip in plain words. A text marks them `[the words](term-…)`, `term-…` being the text
//! of `term.ftl` that explains them. The sentence stays whole in its .ftl, so each language puts the words where its
//! grammar wants them. `ui::hint`, `ui::banner` and the windows' notes read marks too.

use eframe::egui::{self, Color32, FontSelection, Rect, RichText, Sense, WidgetInfo, accesskit, pos2, text::LayoutJob};
use std::ops::Range;

/// A piece of a marked text: plain words, or words with the id of the message that explains them.
#[derive(Debug, PartialEq)]
pub struct Piece<'a> {
    pub text: &'a str,
    pub about: Option<&'a str>,
}

/// An id as the texts have them ("term-port"): only such a one makes `[…](…)` a mark, so a mod named "[EMF]" stays as
/// it is.
fn is_id(s: &str) -> bool {
    s.contains('-') && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Whether there is a text that explains words: a mod's description that happens to look like a mark is not one.
fn known(id: &str) -> bool {
    id.starts_with("term-") && crate::i18n::text(id, None) != id
}

/// The text in pieces, in order; `known` says which ids explain words.
pub fn pieces(s: &str, known: impl Fn(&str) -> bool) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let (mut from, mut at) = (0, 0);
    while let Some(open) = s[at..].find('[').map(|k| at + k) {
        let mark = s[open + 1..].find("](").map(|k| open + 1 + k).and_then(|mid| {
            let words = &s[open + 1..mid];
            let close = mid + 2 + s[mid + 2..].find(')')?;
            let id = &s[mid + 2..close];
            (!words.is_empty() && !words.contains(['[', ']']) && is_id(id) && known(id)).then_some((words, id, close))
        });
        match mark {
            Some((words, id, close)) => {
                if open > from {
                    out.push(Piece { text: &s[from..open], about: None });
                }
                out.push(Piece { text: words, about: Some(id) });
                (from, at) = (close + 1, close + 1);
            }
            None => at = open + 1,
        }
    }
    if from < s.len() {
        out.push(Piece { text: &s[from..], about: None });
    }
    out
}

/// The text without its marks, for a name or a description a screen reader says.
pub fn plain(s: &str) -> String {
    pieces(s, known).iter().map(|p| p.text).collect()
}

/// A line of words, wrapped, its marked words explained. `look` styles every piece alike (`|r| r.weak()`).
pub fn text(ui: &mut egui::Ui, s: &str, look: impl Fn(RichText) -> RichText) -> egui::Response {
    explained(ui, s, look, |id| known(id).then(|| crate::i18n::text(id, None)))
}

/// The same, the hints given here: `about` has one for each id marked in the text that explains something.
pub fn explained(ui: &mut egui::Ui, s: &str, look: impl Fn(RichText) -> RichText, about: impl Fn(&str) -> Option<String>) -> egui::Response {
    // Most texts have no marks: drawn as a plain label, nothing taken apart.
    let parts = if s.contains("](") { pieces(s, |id| about(id).is_some()) } else { Vec::new() };
    if parts.iter().all(|p| p.about.is_none()) {
        return ui.add(egui::Label::new(look(RichText::new(s))).wrap());
    }
    // Each piece its own section; the marked ones are kept as their letters' places in the text.
    let mut job = LayoutJob::default();
    let mut marked: Vec<(Range<usize>, usize, &str, &str)> = Vec::new(); // letters, section, words, id
    let mut letters = 0;
    for p in &parts {
        look(RichText::new(p.text)).append_to(&mut job, ui.style(), FontSelection::Default, ui.text_valign());
        let n = p.text.chars().count();
        if let Some(id) = p.about {
            marked.push((letters..letters + n, job.sections.len() - 1, p.text, id));
        }
        letters += n;
    }
    let (pos, galley, resp) = egui::Label::new(job).wrap().selectable(false).layout_in_ui(ui);
    resp.widget_info(|| WidgetInfo::labeled(accesskit::Role::Label, ui.is_enabled(), galley.text()));
    let under = ui.painter().add(egui::Shape::Noop); // the light behind a word in use, under the letters
    ui.painter().galley(pos, galley.clone(), ui.visuals().text_color());
    let mut lights = Vec::new();
    for (k, (range, section, words, id)) in marked.into_iter().enumerate() {
        let spans = spans(&galley, range);
        let Some(first) = spans.first() else { continue };
        let at = |r: &Rect| r.translate(pos.to_vec2());
        // Clicked or not, it only explains; the click sense gives it the ring Tab brings (`FocusRing`).
        let mut hit = ui.interact(at(&first.0), resp.id.with(("term", k)), Sense::click());
        for (j, s) in spans.iter().enumerate().skip(1) {
            hit |= ui.interact(at(&s.0), resp.id.with(("term", k, j)), Sense::hover());
        }
        hit.widget_info(|| WidgetInfo::labeled(accesskit::Role::Label, ui.is_enabled(), words));
        let lit = hit.hovered() || crate::ui::keyboard_focus(&hit);
        let color = match galley.job.sections[section].format.color {
            c if c == Color32::PLACEHOLDER => ui.visuals().text_color(),
            c => c,
        };
        for (r, base) in &spans {
            let r = at(r);
            let y = pos.y + base + 2.0;
            let line = [pos2(r.left(), y), pos2(r.right(), y)];
            if lit {
                ui.painter().line_segment(line, egui::Stroke::new(1.5, color));
                lights.push(egui::Shape::rect_filled(r.expand2(egui::vec2(2.0, 0.0)), 3.0, ui.visuals().widgets.hovered.weak_bg_fill));
            } else {
                ui.painter().extend(egui::Shape::dotted_line(&line, color, 3.0, 0.75));
            }
        }
        crate::ui::Tip::tip(hit.on_hover_cursor(egui::CursorIcon::Help), about(id).unwrap_or_default());
    }
    ui.painter().set(under, egui::Shape::Vec(lights));
    resp
}

/// The places of a marked word on its rows, relative to the text: a rectangle and the baseline's height on each
/// row it is on (a word wraps onto the next row with the space it is broken at).
fn spans(galley: &egui::Galley, range: Range<usize>) -> Vec<(Rect, f32)> {
    let mut out = Vec::new();
    let mut letter = 0;
    for row in &galley.rows {
        let mut x: Option<(f32, f32, f32)> = None; // left, right, baseline
        for g in &row.glyphs {
            if range.contains(&letter) && !g.chr.is_whitespace() {
                // Chinese, Japanese and Korean letters stand lower than the baseline their font tells of: by their ink.
                let base = if g.chr >= '\u{2E80}' { g.pos.y.max(g.pos.y + g.uv_rect.offset.y + g.uv_rect.size.y) } else { g.pos.y };
                let (l, r, b) = x.unwrap_or((g.pos.x, g.max_x(), base));
                x = Some((l.min(g.pos.x), r.max(g.max_x()), b.max(base)));
            }
            letter += 1;
        }
        letter += usize::from(row.ends_with_newline);
        if let Some((l, r, b)) = x {
            let rect = Rect::from_min_max(pos2(row.pos.x + l, row.pos.y), pos2(row.pos.x + r, row.pos.y + row.size.y));
            out.push((rect, row.pos.y + b));
        }
    }
    out
}

/// A point of a list: a coloured dot, then the line of words (`ui::point` with marked words).
pub fn point(ui: &mut egui::Ui, color: impl Into<Color32>, s: &str, look: impl Fn(RichText) -> RichText) {
    ui.horizontal_top(|ui| {
        crate::ui::bullet(ui, color);
        text(ui, s, look);
    });
}

/// The same explanations as the inline dotted terms, in the active language.
pub(crate) fn glossary() -> Vec<String> {
    vec![t!("term-client"),t!("term-client-pack"),t!("term-client-mod"),t!("term-server-mod"),
        t!("term-side"),t!("term-loader"),t!("term-eula"),t!("term-address"),t!("term-properties"),
        t!("term-java"),t!("term-ram"),t!("term-game-memory"),t!("term-jvm-args"),t!("term-port"),
        t!("term-chunk"),t!("term-datapack"),t!("term-no-spawn"),t!("term-portal-search"),t!("term-portal-one-way")]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_and_plain_words() {
        let s = "Это [клиентский мод](term-client): серверу он не нужен.";
        let p = pieces(s, |_| true);
        assert_eq!(p.len(), 3);
        assert_eq!((p[1].text, p[1].about), ("клиентский мод", Some("term-client")));
        assert_eq!(p.iter().map(|p| p.text).collect::<String>(), "Это клиентский мод: серверу он не нужен.");
        // Not marks: a mod's name in brackets, a link to the web, words in brackets with no id.
        for s in ["[EMF](1.2) Entity Model Features", "[docs](https://fabricmc.net)", "[a] (b)", "a [b](c", "[](own_server-x)"] {
            assert_eq!(pieces(s, |_| true), vec![Piece { text: s, about: None }], "{s}");
        }
        let two = pieces("[порт](term-port) и [EULA](term-eula)", |_| true);
        assert_eq!(two.iter().filter_map(|p| p.about).collect::<Vec<_>>(), ["term-port", "term-eula"]);
        assert_eq!(pieces("[EMF] [порт](term-port)", |_| true), [Piece { text: "[EMF] ", about: None }, Piece { text: "порт", about: Some("term-port") }]);
        // An id no text has: the words stay as they are, brackets and all.
        assert_eq!(pieces("[порт](term-port)", |_| false), [Piece { text: "[порт](term-port)", about: None }]);
        assert!(known("term-port") && !known("term-no-such") && !known("common-close"));
    }
}
