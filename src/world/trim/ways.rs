//! The trim's ways (gentle, usual, strong, stronger, and the player's own) and «Настроить» under them: what each way
//! sets, its row in the trim's side, the settings' sliders. Any change of the settings is the player's own way.

use super::Trim;
use super::hand::{Change, What};
use crate::game::space::Maker;
use crate::ui::icons::Icon;
use crate::ui::*;
use crate::world::cut::Rules;
use eframe::egui::{self, Color32, RichText, vec2};

/// The time choices of the trim, in minutes.
const MINUTES: [u32; 13] = [0, 1, 2, 3, 5, 10, 15, 20, 30, 45, 60, 90, 120];

/// The choices of "and where nobody was for", in days.
pub(in crate::world) const DAYS: [u32; 6] = [0, 7, 30, 90, 180, 365];

/// The margin's choices, in chunks; the world's own (`Trim::far`) is offered among them too. Voxy Server Side goes up to
/// 2048, the game to 32 (more with mods).
const MARGINS: [i32; 16] = [0, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 512, 1024, 2048];

/// What a way to trim sets; the marks by hand and the dimensions are apart from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Set {
    pub(super) edges: bool,
    pub(super) minutes: u32,
    pub(super) age: u32,
    pub(super) radius: i32,
    pub(super) opened: bool,
    pub(super) margin: i32,
}

/// The ways to trim, from the gentlest; each takes at least what the one before takes. NN/g: the default decides, as
/// most never change it; the settings are a level down («Настроить»). Settings that are none of these are the
/// player's own way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    Gentle,   // only the unfinished edges
    Usual,    // the default: under a minute, and farther than the land made around a player from where players stayed
    Strong,   // under two minutes, wherever (the usual way until 21.11)
    Stronger, // under ten minutes, whenever it was
    Own,
}

impl Way {
    pub(super) const ALL: [Way; 4] = [Way::Gentle, Way::Usual, Way::Strong, Way::Stronger];

    /// What the way sets; `far`: how far finished land is made around a player in this game (`Trim::far`), the usual
    /// way's margin.
    pub(super) fn set(self, far: i32) -> Option<Set> {
        match self {
            Way::Gentle => Some(Set { edges: true, ..STRONG }), // the time still tells what to warn of by hand
            Way::Usual => Some(usual(far)),
            Way::Strong => Some(STRONG),
            // No age: with it a young world lost nothing to the stronger way, less than to the strong one.
            Way::Stronger => Some(Set { minutes: 10, ..STRONG }),
            Way::Own => None,
        }
    }
}

/// The strong way: under two minutes, three chunks kept around what is worth keeping, no margin.
const STRONG: Set = Set { edges: false, minutes: 2, age: 0, radius: 3, opened: true, margin: 0 };

/// The usual way, the one a trim starts with: under a minute, the land made around a player kept around where players
/// stayed a minute or more.
pub(super) fn usual(far: i32) -> Set {
    Set { minutes: 1, margin: far, ..STRONG }
}

pub(super) fn set_of(r: &Rules) -> Set {
    Set { edges: r.edges, minutes: r.minutes, age: r.age, radius: r.radius, opened: r.opened, margin: r.margin }
}

pub(super) fn put(r: &mut Rules, s: Set) {
    (r.edges, r.minutes, r.age, r.radius, r.opened, r.margin) = (s.edges, s.minutes, s.age, s.radius, s.opened, s.margin);
}

/// The way the rules are: one of the four, or the player's own. `far` as for `Way::set`.
pub(super) fn way_of(r: &Rules, far: i32) -> Way {
    let s = set_of(r);
    Way::ALL.into_iter().find(|w| w.set(far) == Some(s)).unwrap_or(Way::Own)
}

/// The ways to trim, one chosen, each with a line of what it takes. The player's own way is there once there is one.
pub(super) fn ways(ui: &mut egui::Ui, t: &mut Trim) {
    caption(ui, &t!("world_trim-ways"));
    let far = t.far.0;
    let way = way_of(&t.rules, far);
    let (usual, stronger) = (usual(far), Way::Stronger.set(far).unwrap_or(STRONG));
    let mut rows = vec![
        (Way::Gentle, t!("world_trim-way-gentle.text")),
        (Way::Usual, t!("world_trim-way-usual.text", minutes = usual.minutes, margin = usual.margin, radius = usual.radius)),
        (Way::Strong, t!("world_trim-way-strong.text", minutes = STRONG.minutes, radius = STRONG.radius)),
        (Way::Stronger, t!("world_trim-way-stronger.text", minutes = stronger.minutes, radius = stronger.radius)),
    ];
    if t.own.is_some() {
        rows.push((Way::Own, t!("world_trim-way-own.text")));
    }
    ui.spacing_mut().item_spacing.y = 4.0;
    for (k, text) in rows {
        if way_row(ui, k == way, &way_name(k), &text).clicked()
            && k != way
            && let Some(s) = k.set(far).or(t.own)
        {
            let before = t.choice();
            put(&mut t.rules, s);
            t.changed += 1;
            t.history.push(What::Way(k), Change::Rules(before, t.choice()), false);
        }
    }
}

/// A way's name, as its row says it.
pub(super) fn way_name(k: Way) -> String {
    match k {
        Way::Gentle => t!("world_trim-way-gentle"),
        Way::Usual => t!("world_trim-way-usual"),
        Way::Strong => t!("world_trim-way-strong"),
        Way::Stronger => t!("world_trim-way-stronger"),
        Way::Own => t!("world_trim-way-own"),
    }
}

/// A way to choose: a round mark (filled when chosen), its name, and a line about it under the name.
fn way_row(ui: &mut egui::Ui, chosen: bool, title: &str, text: &str) -> egui::Response {
    let resp = ui.scope_builder(egui::UiBuilder::new().id_salt(("trim-way", title)).sense(egui::Sense::click()).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
        // Brought to by Tab, it shows so as under the pointer.
        let hovered = ui.response().hovered() || ui.response().has_focus();
        let v = ui.visuals().clone();
        let fill = if chosen {
            chosen_fill(&v)
        } else if hovered {
            v.widgets.hovered.weak_bg_fill.gamma_multiply(0.5)
        } else {
            Color32::TRANSPARENT
        };
        let line = if chosen { ACCENT.gamma_multiply(0.7) } else { v.widgets.inactive.weak_bg_fill };
        egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, line)).corner_radius(12.0).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), egui::Sense::hover());
                let mark = if chosen { *GREEN } else { v.text_color() };
                ui.painter().circle_stroke(r.center(), 7.0, egui::Stroke::new(1.5, mark));
                if chosen {
                    ui.painter().circle_filled(r.center(), 3.5, mark);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let name = RichText::new(title).strong();
                    ui.add(egui::Label::new(if chosen { name.color(v.strong_text_color()) } else { name }).selectable(false));
                    ui.add(egui::Label::new(RichText::new(text).weak()).wrap().selectable(false));
                });
            });
        });
    });
    // One of the ways, as a screen reader says a choice of several: its name, whether it is the one, the line about it.
    resp.response.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::RadioButton, true, chosen, title));
    resp.response.ctx.accesskit_node_builder(resp.response.id, |n| n.set_description(text.to_string()));
    resp.response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// «Настроить», folded: the time, how long nobody was there, what is kept around, the opened chests, every dimension.
/// A change of the first four is the player's own way.
pub(super) fn tune(ui: &mut egui::Ui, t: &mut Trim, dims: bool) {
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id("world-trim-tune"), false);
    let header = ui.horizontal(|ui| {
        let arrow = state.show_toggle_button(ui, egui::collapsing_header::paint_default_icon);
        // The arrow is a stop of Tab: a screen reader says what it opens, and whether it is open.
        arrow.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::Button, true, state.is_open(), t!("world_trim-tune")));
        crate::ui::icons::show(ui, Icon::Sliders, 18.0, GREEN);
        if ui.add(egui::Label::new(RichText::new(t!("world_trim-tune")).strong()).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            state.toggle(ui);
        }
    });
    state.show_body_indented(&header.response, ui, |ui| {
        let was = t.choice();
        let before = was.set;
        if t.rules.edges {
            // Only the unfinished edges go: the time and the age do not count, so they are not offered.
            hint(ui, &t!("world_trim-tune-edges"));
        } else {
            let mut k = MINUTES.iter().position(|&m| m >= t.rules.minutes).unwrap_or(0);
            let words = t!("world_trim-time", n = MINUTES[k]);
            ui.label(&words);
            if said(slider(ui, "minutes", egui::Slider::new(&mut k, 0..=MINUTES.len() - 1).show_value(false)), words).changed() {
                t.rules.minutes = MINUTES[k];
            }
            // And when someone was there last.
            let mut d = DAYS.iter().position(|&a| a >= t.rules.age).unwrap_or(0);
            let words = t!("world_trim-age", n = DAYS[d]);
            ui.label(&words);
            if said(slider(ui, "age", egui::Slider::new(&mut d, 0..=DAYS.len() - 1).show_value(false)), words).tip(t!("world_trim-age.tip")).changed() {
                t.rules.age = DAYS[d];
            }
            margin(ui, t);
        }
        ui.add_space(4.0);
        let words = t!("world_trim-radius", n = t.rules.radius, blocks = t.rules.radius * 16);
        ui.label(&words);
        said(slider(ui, "radius", egui::Slider::new(&mut t.rules.radius, 0..=8).show_value(false)), words);
        hint(ui, &t!("world_trim-radius.tip"));
        ui.add_space(4.0);
        tick(ui, &mut t.rules.opened, t!("world_trim-opened")).tip(t!("world_trim-opened.tip"));
        // Every dimension at once, by the same rules: where it trims, not what, so the way stays as it is.
        if dims {
            tick(ui, &mut t.all_dims, t!("world_trim-all")).tip(t!("world_trim-all.tip"));
        }
        if set_of(&t.rules) != before {
            t.changed += 1;
            if way_of(&t.rules, t.far.0) == Way::Own {
                t.own = Some(set_of(&t.rules));
            }
        }
        // A slider dragged is one step, from where it was taken to where it is let go.
        let now = t.choice();
        if now != was {
            t.history.push(What::Tune, Change::Rules(was, now), ui.input(|i| i.pointer.any_down()));
        }
    });
}

/// A slider of steps a screen reader says in the words over it, not by the step's number ("4" for 5 minutes).
fn said(r: egui::Response, words: String) -> egui::Response {
    r.ctx.accesskit_node_builder(r.id, |n| {
        n.set_label(words.clone());
        n.set_value(words);
    });
    r
}

/// The margin around where players stayed: how far, a slider among `MARGINS` and the world's own value, and where that
/// value comes from (the game's render distance or a mod that makes land around the player).
fn margin(ui: &mut egui::Ui, t: &mut Trim) {
    let (far, who) = (t.far.0, &t.far.1);
    let mut values: Vec<i32> = MARGINS.iter().copied().chain([far, t.rules.margin]).collect();
    values.sort_unstable();
    values.dedup();
    let mut k = values.iter().position(|&m| m == t.rules.margin).unwrap_or(0);
    ui.add_space(4.0);
    let words = t!("world_trim-margin", n = t.rules.margin);
    ui.label(&words);
    if said(slider(ui, "margin", egui::Slider::new(&mut k, 0..=values.len() - 1).show_value(false)), words).tip(t!("world_trim-margin.tip")).changed() {
        t.rules.margin = values[k];
    }
    let from = match who {
        Maker::Game => t!("world_trim-margin-from", who = "game", name = "", far = far),
        Maker::Mod(name) => t!("world_trim-margin-from", who = "mod", name = name.as_str(), far = far),
        Maker::Lan(name) => t!("world_trim-margin-from", who = "lan", name = name.as_str(), far = far),
    };
    hint(ui, &from);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window starts with the usual way; each way sets what it says, and any other settings are the player's own.
    /// The marks by hand belong to no way.
    #[test]
    fn ways_and_their_settings() {
        let mut t = Trim::default();
        let far = 218;
        t.set_far((far as u64, Maker::Lan("Voxy Server Side".into())));
        assert_eq!(way_of(&t.rules, far), Way::Usual, "the world's margin came after the window opened: still the usual way");
        let r = &t.rules;
        assert_eq!((r.edges, r.minutes, r.age, r.radius, r.opened, r.margin), (false, 1, 0, 3, true, far), "usual: under a minute, the land made around a player kept");
        let mut r = t.rules.clone();
        for way in Way::ALL {
            put(&mut r, way.set(far).unwrap());
            assert_eq!(way_of(&r, far), way);
        }
        assert!(r.minutes == 10 && r.age == 0 && r.radius == 3 && r.margin == 0 && !r.edges, "stronger: under ten minutes, whenever, kept around as usual");
        put(&mut r, Way::Strong.set(far).unwrap());
        assert_eq!((r.minutes, r.age, r.radius, r.margin), (2, 0, 3, 0), "strong: what the usual way was until 21.11");
        put(&mut r, Way::Gentle.set(far).unwrap());
        assert!(r.edges && r.radius == 3 && r.opened && r.minutes == 2, "gentle: only the edges, as before, still sparing what is worth keeping");
        r.keep.insert((1, 1));
        r.cut.insert((2, 2));
        assert_eq!(way_of(&r, far), Way::Gentle, "marks by hand are not a way");
        r.radius = 5;
        assert_eq!(way_of(&r, far), Way::Own);
        r.radius = 3;
        assert_eq!(way_of(&r, far), Way::Gentle, "back to the way's own settings: that way again");
        // The usual way is its margin as this game makes land: another margin is the player's own way, not another way.
        put(&mut r, usual(far));
        assert_eq!((way_of(&r, far), way_of(&r, 12)), (Way::Usual, Way::Own));
        r.margin = 0;
        assert_eq!(way_of(&r, far), Way::Own, "under a minute without a margin is none of the ways");
        // The settings the usual way had until 21.11 are a way of their own now, the strong one, not a stranger one.
        put(&mut r, Set { edges: false, minutes: 2, age: 0, radius: 3, opened: true, margin: 0 });
        assert_eq!(way_of(&r, far), Way::Strong);
        // Every time, age and margin of «Настроить» is one of its steps; the ways' are too.
        for way in Way::ALL {
            let s = way.set(far).unwrap();
            assert!(MINUTES.contains(&s.minutes) && DAYS.contains(&s.age) && (0..=8).contains(&s.radius), "{way:?}");
            assert!(MARGINS.contains(&s.margin) || s.margin == far, "{way:?}");
        }
        // A world whose margin changes while a way is chosen: the way follows it; the player's own settings stay.
        t.set_far((12, Maker::Game));
        assert_eq!((t.rules.margin, way_of(&t.rules, 12)), (12, Way::Usual));
        t.rules.minutes = 3;
        t.set_far((40, Maker::Game));
        assert_eq!((t.rules.margin, t.rules.minutes), (12, 3), "own settings are not changed");
    }

    /// What a screen reader is told of the ways and «Настроить»: each way a choice with its name and whether it is the
    /// one; the arrow that folds «Настроить» named, open or not; each slider by the words over it, its value in words
    /// too (not the step's number). No stop of Tab without a name.
    #[test]
    fn the_ways_are_told() {
        use eframe::egui::accesskit::{Action, Role, Toggled};
        crate::i18n::set("ru");
        let mut t = Trim::default();
        // Folded, then (another window) open from the start, as after a click on it.
        let draw = |t: &mut Trim, open: bool| {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut tree = None;
            for _ in 0..2 {
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 1400.0));
                let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
                    egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id("world-trim-tune"), open).store(ui.ctx());
                    ways(ui, t);
                    tune(ui, t, true);
                });
                out.textures_delta.clear();
                tree = out.platform_output.accesskit_update.take();
            }
            tree.expect("AccessKit is on")
        };
        let tune_named = |tree: &egui::accesskit::TreeUpdate| tree.nodes.iter().find(|(_, n)| n.label() == Some(t!("world_trim-tune").as_str()) && n.role() == Role::Button).map(|(_, n)| n.toggled());
        assert_eq!(tune_named(&draw(&mut t, false)), Some(Some(Toggled::False)), "the arrow, folded");
        let tree = draw(&mut t, true);
        assert_eq!(tune_named(&tree), Some(Some(Toggled::True)), "the arrow, open");
        let ways: Vec<_> = tree.nodes.iter().filter(|(_, n)| n.role() == Role::RadioButton).map(|(_, n)| (n.label().unwrap_or_default().to_string(), n.toggled())).collect();
        assert!(ways.len() >= 3, "{ways:?}");
        assert_eq!(ways.iter().filter(|(_, on)| *on == Some(Toggled::True)).count(), 1, "one way is the one: {ways:?}");
        assert!(ways.iter().any(|(name, on)| *name == way_name(Way::Usual) && *on == Some(Toggled::True)), "{ways:?}");
        let time = t!("world_trim-time", n = MINUTES.iter().copied().find(|&m| m >= t.rules.minutes).unwrap_or(0));
        let slider = tree.nodes.iter().find(|(_, n)| n.role() == Role::Slider && n.label() == Some(time.as_str()));
        assert_eq!(slider.and_then(|(_, n)| n.value()), Some(time.as_str()), "the time's slider in words");
        assert_eq!(tree.nodes.iter().filter(|(_, n)| n.role() == Role::Slider && n.label().is_some()).count(), 4);
        let unnamed: Vec<_> = tree.nodes.iter().filter(|(_, n)| n.supports_action(Action::Focus) && n.label().is_none_or(|l| l.trim().is_empty()) && n.value().is_none()).map(|(_, n)| format!("{:?}", n.role())).collect();
        assert!(unnamed.is_empty(), "stops of Tab without a name: {unnamed:?}");
    }

    /// The margin's handle taken and dragged to the end in one go, as the side draws the ways and «Настроить». Its
    /// first step makes the settings the player's own, and «Свой» comes in among the ways above the sliders; the drag
    /// goes on all the same, to the largest margin.
    #[test]
    fn a_slider_dragged_while_own_comes_in() {
        use eframe::egui::accesskit::Role;
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut t = Trim::default();
        let start = t.rules.margin;
        let mut time = 0.0;
        let mut frame = |t: &mut Trim, events: Vec<egui::Event>| {
            time += 0.05;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 1400.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                // «Настроить» open, as after a click on it.
                egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id("world-trim-tune"), true).store(ui.ctx());
                ways(ui, t);
                tune(ui, t, false);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        frame(&mut t, Vec::new());
        let tree = frame(&mut t, Vec::new());
        // The sliders from the top: the time, the age, the margin, what is kept around.
        let mut sliders: Vec<_> = tree.nodes.iter().filter(|(_, n)| n.role() == Role::Slider).filter_map(|(_, n)| n.bounds()).collect();
        sliders.sort_by(|a, b| a.y0.total_cmp(&b.y0));
        assert_eq!(sliders.len(), 4, "«Настроить» is open");
        let rail = sliders[2];
        // Where the handle stands: the rail's ends are half a handle in (egui: a handle's radius is its height / 2.5).
        let values = MARGINS.iter().filter(|&&m| m != start).count() + 1;
        let k = MARGINS.iter().filter(|&&m| m < start).count();
        let r = (rail.y1 - rail.y0) / 2.5;
        let x = |k: f64| (rail.x0 + r + (rail.x1 - rail.x0 - 2.0 * r) * k / (values - 1) as f64) as f32;
        let y = ((rail.y0 + rail.y1) / 2.0) as f32;
        let pointer = |x: f32, pressed: Option<bool>| match pressed {
            Some(pressed) => egui::Event::PointerButton { pos: egui::pos2(x, y), button: egui::PointerButton::Primary, pressed, modifiers: Default::default() },
            None => egui::Event::PointerMoved(egui::pos2(x, y)),
        };
        frame(&mut t, vec![pointer(x(k as f64), None)]);
        frame(&mut t, vec![pointer(x(k as f64), Some(true))]);
        assert_eq!(t.rules.margin, start, "taken where it stands: nothing changed yet");
        // Dragged a step a frame, past the end.
        for step in 1..=values + 2 {
            frame(&mut t, vec![pointer(x((k + step) as f64), None)]);
        }
        frame(&mut t, vec![pointer(x(values as f64 + 2.0), Some(false))]);
        frame(&mut t, Vec::new());
        assert!(t.own.is_some(), "the settings became the player's own: «Свой» came in above");
        assert_eq!(t.rules.margin, *MARGINS.last().unwrap(), "the drag went on to the end");
    }
}
