//! What the game will put in a container it has not filled yet, as the windows tell it (`world/loot` counts it, `chest.rs`
//! lays it in the slots): the button that asks to be told, the lines over and under the slots, the dashed ring of a thing
//! not there yet, what the 3D view tells on pointing at it.

use super::Win;
use super::chest::{Coming, Told};
use crate::world::hint::Gate;
use super::chest_view::Look;
use crate::ui::Tip;
use crate::ui::icons::Icon;
use crate::world::census::Unopened;
use crate::world::loot::Untold;
use crate::world::loot::sealed::Kind;
use crate::world::naming::Names;
use crate::world::plain;
use crate::world::stack::Stack;
use eframe::egui::{self, Color32, Rect, RichText, Stroke, vec2};
use std::collections::HashMap;

/// So many things named of what may be in a container, at most.
const COULD: usize = 12;

/// Above the slots: that the game has not filled it yet, and the button that asks to be told what it will put there; once
/// told, that it is what is shown. Whether it was asked.
pub(super) fn over(ui: &mut egui::Ui, c: &Coming, gate: Gate) -> bool {
    let Some(told) = &c.told else {
        ui.label(if c.brushed { t!("chest_loot-unbrushed") } else { t!("world_map-3d-loot") });
        if c.tables.is_empty() {
            return false;
        }
        let go = egui::Button::new((crate::ui::icons::atom(Icon::Search, 15.0), t!("chest_loot-ask"))).min_size(vec2(0.0, 30.0));
        let asked = ui.add_enabled(gate != Gate::Off, go).tip(t!("chest_loot-ask.tip")).clicked();
        if gate == Gate::Off {
            ui.add(egui::Label::new(RichText::new(t!("chest_loot-fair")).weak()).wrap());
        }
        ui.add_space(2.0);
        return asked;
    };
    if told.untold.is_none() {
        ui.label(if c.brushed { t!("chest_loot-brushed") } else { t!("chest_loot-sealed") });
    }
    false
}

/// Under the slots, grey: why what the game will put there is not known, or what may make the game's differ.
pub(super) fn under(ui: &mut egui::Ui, c: &Coming, mods: &HashMap<String, String>, names: &Names) {
    let Some(told) = &c.told else { return };
    for l in notes(c, told, mods, names) {
        ui.add(egui::Label::new(RichText::new(l).weak()).wrap());
    }
}

/// The title's tip, once told: the tables it is filled from, and that who opens it changes nothing.
pub(super) fn title_tip(c: &Coming) -> Option<String> {
    let told = c.told.as_ref()?;
    let mut tip: Vec<String> = c.tables.iter().map(|id| t!("chest_loot-table", id = id.as_str())).collect();
    if told.untold.is_none() && !told.notes.luck && !told.notes.opener && !c.brushed {
        tip.push(t!("chest_loot-anyone"));
    }
    Some(tip.join("\n"))
}

/// What a screen reader says of a thing not there yet.
pub(super) fn will(what: &str) -> String {
    t!("chest_loot-will", what = what)
}

/// The line a thing not there yet has in its tip.
pub(super) fn will_tip(ui: &mut egui::Ui) {
    ui.label(RichText::new(t!("chest_loot-coming")).weak());
}

/// A thing the game will put there: its slot ringed by a dashed line.
pub(super) fn dashed(p: &egui::Painter, r: Rect) {
    let r = r.shrink(1.0);
    let edge = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    p.extend(egui::Shape::dashed_line(&edge, Stroke::new(2.0, Color32::from_black_alpha(170)), 4.0, 3.0));
    p.extend(egui::Shape::dashed_line(&edge, Stroke::new(1.0, Color32::from_rgb(0xF5, 0xC2, 0x4B)), 4.0, 3.0));
}

/// Pointed at in 3D: that the game has not filled it yet; once told, what it will put there by pictures, else why not.
pub(super) fn pointed(ui: &mut egui::Ui, w: &Win, look: &Look, later: &[&Stack]) {
    let Some(c) = &look.seen.coming else { return };
    let Some(told) = &c.told else {
        ui.label(RichText::new(if c.brushed { t!("chest_loot-unbrushed") } else { t!("world_map-3d-loot") }).weak());
        return;
    };
    if later.is_empty() {
        let why = notes(c, told, &w.mods, &look.names()).into_iter().next();
        ui.add(egui::Label::new(RichText::new(why.unwrap_or_else(|| t!("chest_loot-nothing"))).weak()).wrap());
        return;
    }
    ui.label(if c.brushed { t!("chest_loot-brushed") } else { t!("chest_loot-hover") });
    super::hud::pictures(ui, later, look);
}

// ---------- in finding (`world/find.rs`, `things_view.rs`) ----------

/// The line under the things found: so many containers nobody opened yet, a click asks to be told what they will hold;
/// while that is drawn, that it is. And its tip.
pub(in crate::world) fn find_line(n: usize, drawing: bool) -> (String, String) {
    if drawing {
        (t!("chest_loot-find-drawing", n = n), t!("chest_loot-ask.tip"))
    } else {
        (t!("chest_loot-find", n = n), t!("chest_loot-ask.tip"))
    }
}

/// A container nobody opened yet where finding lists it: what it is (`name`), and that.
pub(in crate::world) fn place(name: &str, brushed: bool) -> String {
    if brushed { t!("chest_loot-place-brushed") } else { t!("chest_loot-place", name = name) }
}

/// Why what the game will put in such a container may differ from what is shown, a line each (none: it does not).
pub(in crate::world) fn differ_lines(w: &Win, u: &Unopened, names: &Names) -> Vec<String> {
    let Some(n) = &u.notes else { return Vec::new() };
    let c = Coming { brushed: u.sealed.kind == Kind::Brushed, tables: vec![u.sealed.table.clone()], told: None };
    let told = Told { notes: (**n).clone(), ..Default::default() };
    notes(&c, &told, &w.mods, names)
}

/// Beside a place in such a container, grey: that the game's may differ, why on hovering (nothing: none of it).
pub(in crate::world) fn differ(ui: &mut egui::Ui, w: &Win, u: &Unopened, names: &Names) {
    let lines = differ_lines(w, u, names);
    if !lines.is_empty() {
        ui.label(RichText::new(t!("chest_loot-differ")).weak()).tip(lines.join("\n"));
    }
}

/// The tip of a line of the places found, with `why` (`differ_lines`): that it may differ, and why. In the tip, not the
/// line: there the place's words already fill the width.
pub(in crate::world) fn place_tip(why: &[String]) -> Option<String> {
    (!why.is_empty()).then(|| format!("{}\n{}", t!("chest_loot-differ"), why.join("\n")))
}

/// What is told under what the game will put there, what matters most first.
fn notes(c: &Coming, t: &Told, mods: &HashMap<String, String>, names: &Names) -> Vec<String> {
    let of_mods = |all: &mut dyn Iterator<Item = String>| {
        let mut list: Vec<String> = all.map(|ns| mods.get(&ns).cloned().unwrap_or_else(|| plain(&ns))).collect();
        list.dedup();
        (list.len(), list.join(", "))
    };
    let mut out = Vec::new();
    match &t.untold {
        Some(Untold::Version) => out.push(t!("chest_loot-version", version = t.version.as_str())),
        Some(Untold::Seed) => {
            out.push(if c.brushed { t!("chest_loot-seed-brushed") } else { t!("chest_loot-seed") });
            if !t.could.is_empty() {
                let some: Vec<String> = t.could.iter().take(COULD).map(|id| names.thing(&Stack { id: id.clone(), n: 1, ..Default::default() })).collect();
                let more = if t.could.len() > COULD { "…" } else { "" };
                out.push(t!("chest_loot-could", list = format!("{}{more}", some.join(", "))));
            }
        }
        None => {}
    }
    let n = &t.notes;
    out.extend(n.missing.iter().map(|id| t!("chest_loot-missing", id = id.as_str())));
    out.extend(n.broken.iter().map(|id| t!("chest_loot-broken", id = id.as_str())));
    if t.loose && t.untold.is_none() {
        out.push(t!("chest_loot-loose"));
    }
    if n.lost > 0 {
        out.push(t!("chest_loot-lost", n = n.lost));
    }
    if !n.code.is_empty() {
        let (k, list) = of_mods(&mut n.code.iter().cloned());
        out.push(t!("chest_loot-code", n = k, mods = list));
    }
    let any: Vec<String> = n.code_any.iter().filter(|m| !n.code.contains(*m)).cloned().collect();
    if !any.is_empty() {
        let (k, list) = of_mods(&mut any.into_iter());
        out.push(t!("chest_loot-code-any", n = k, mods = list));
    }
    if !n.mods.is_empty() {
        let (k, list) = of_mods(&mut n.mods.iter().cloned());
        out.push(t!("chest_loot-rule", n = k, mods = list));
    }
    if !n.old.is_empty() {
        // By the tables' names: a mod may keep its tables in another's namespace, the game's too.
        let list: Vec<&str> = n.old.iter().map(String::as_str).collect();
        out.push(t!("chest_loot-old", n = list.len(), tables = list.join(", ")));
    }
    let mut say = |on: bool, said: fn() -> String| {
        if on {
            out.push(said());
        }
    };
    say(n.items, || t!("chest_loot-items"));
    say(n.map, || t!("chest_loot-map"));
    say(n.biome, || t!("chest_loot-biome"));
    say(n.luck, || t!("chest_loot-luck"));
    say(n.opener, || t!("chest_loot-opener"));
    say(n.world, || t!("chest_loot-world"));
    say(n.odd, || t!("chest_loot-odd"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::loot::table::Notes;

    /// What is told: why not first, what may be in it then; mods by their names, one or many.
    #[test]
    fn notes_as_said() {
        let mods = HashMap::from([("fd".to_string(), "Farmer's Delight".to_string())]);
        let things = HashMap::from([("minecraft:stick".to_string(), "Stick".to_string())]);
        let words = HashMap::new();
        let names = Names { things: &things, own: &words, game: &words };
        let c = Coming { brushed: true, tables: vec!["minecraft:archaeology/x".into()], told: None };
        let told = Told { untold: Some(Untold::Seed), could: vec!["minecraft:stick".into()], ..Default::default() };
        assert_eq!(notes(&c, &told, &mods, &names), [t!("chest_loot-seed-brushed"), t!("chest_loot-could", list = "Stick")]);
        let mut n = Notes { luck: true, lost: 2, ..Default::default() };
        n.code.extend(["fd".to_string(), "other_mod".to_string()]);
        n.code_any.extend(["fd".to_string(), "spell_engine".to_string()]);
        n.old.insert("minecraft:chests/trash".to_string()); // a mod's, in the game's namespace: named by itself
        let told = Told { notes: n, ..Default::default() };
        let c = Coming { brushed: false, ..c };
        assert_eq!(
            notes(&c, &told, &mods, &names),
            [
                t!("chest_loot-lost", n = 2),
                t!("chest_loot-code", n = 2, mods = "Farmer's Delight, Other mod"),
                t!("chest_loot-code-any", n = 1, mods = "Spell engine"),
                t!("chest_loot-old", n = 1, tables = "minecraft:chests/trash"),
                t!("chest_loot-luck"),
            ]
        );
        let c = Coming { told: Some(told), ..c };
        assert!(title_tip(&c).is_some_and(|t| t.contains("minecraft:archaeology/x") && !t.contains(&t!("chest_loot-anyone"))), "luck changes it");
    }
}
