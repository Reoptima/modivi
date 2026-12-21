//! The question before a hint the game does not give (`hint.rs`): what it shows and that it may spoil the joy of finding.
//! Its main button waits a few seconds, as before deleting, unless that is switched off (`ui::Waiting::Hints`).

use super::Win;
use super::hint::Hint;
use crate::ui::icons::Icon;
use crate::ui::*;
use eframe::egui;

/// How long the main button waits (seconds).
const WAIT: f64 = 3.0;
/// No more of several blocks asked about are named than this: "и ещё 3" after them.
const NAMED: usize = 5;

/// The question asked (`Hints::asking`), from `now`: None while it is asked; then whether it was said yes to (and what
/// it was about is given). `waits`: whether hints wait («Больше не ждать» under the button changes it).
pub(super) fn ask(ctx: &egui::Context, w: &mut Win, now: f64, waits: &mut Waits) -> Option<bool> {
    let (asked, since) = w.hints.asking?;
    let since = since.unwrap_or(now);
    w.hints.asking = Some((asked, Some(since)));
    // Several blocks: each named on a line of its own under the title, a few of them.
    let mut names: Vec<String> = Vec::new();
    let (title, text, go) = match asked {
        Hint::Blocks => {
            let blocks = &w.hunt.asked;
            let title = match blocks.as_slice() {
                [one] => t!("hint_view-blocks", name = &one.name),
                _ => {
                    names = blocks.iter().take(NAMED).map(|b| b.name.clone()).collect();
                    if blocks.len() > NAMED {
                        names.push(t!("hint_view-blocks-more", n = blocks.len() - NAMED));
                    }
                    t!("hint_view-blocks-many")
                }
            };
            (title, t!("hint_view-blocks.text", n = blocks.len()), t!("hint_view-blocks-go"))
        }
        Hint::Loot => (t!("hint_view-loot"), t!("hint_view-loot.text"), t!("hint_view-loot-go")),
    };
    let (why, no) = (t!("hint_view-wait"), t!("hint_view-no"));
    let mut a = WaitAsk {
        id: "world-hint",
        icon: (Icon::Search, ACCENT),
        title: &title,
        go: (Icon::Search, &go, ACCENT),
        can: true,
        left: (WAIT - (now - since)).max(0.0),
        wait: WAIT,
        why: &why,
        back: (&no, None),
        skip: Some((Waiting::Hints, *waits)),
    };
    let answer = wait_ask(ctx, &mut a, |ui| {
        ui.scope(|ui| {
            // Lines as close as a text's: a row is otherwise as high as a button.
            (ui.spacing_mut().item_spacing.y, ui.spacing_mut().interact_size.y) = (2.0, 0.0);
            for name in &names {
                // A dot as on the map before each.
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 18.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, super::blocks_view::FOUND);
                    ui.add(egui::Label::new(name).wrap());
                });
            }
        });
        ui.add_space(4.0);
        ui.add(egui::Label::new(&text).wrap());
        ui.add_space(4.0);
        hint(ui, &t!("hint_view-once"));
    });
    if let Some((_, after)) = a.skip {
        *waits = after;
    }
    let yes = answer?;
    match w.hints.answer(yes) {
        Some(Hint::Blocks) => super::blocks_view::given(w),
        Some(Hint::Loot) => super::view3d::loot_given(w),
        None => w.hunt.asked.clear(),
    }
    Some(yes)
}
