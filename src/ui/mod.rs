//! The look of the app: colours, theme, and the small pieces every page uses (buttons, pills, icons, cards),
//! plus the words that turn data into plain Russian.

pub mod app_icon;
pub mod edges;
pub mod emoji;
pub mod festive;
pub mod find_box;
pub mod fit;
pub mod icons;
pub mod images;
pub mod markdown;
pub mod motion;
pub mod outline;
pub mod raster;
pub mod suggest;
pub mod term;
pub mod wait;

pub use edges::{Roomy, room};
pub use fit::giving_way;
pub use icons::Icon;
pub use wait::{WaitAsk, Waiting, Waits, wait_ask};
pub use motion::{CHEER, NUDGE, POP, RISE, SPRING, TAP, along, changed, kick, kicked, lifted, play, playful, roll, slide, snap, spring, turning};
use crate::game::model::Item;
use eframe::egui::{self, Align2, Button, Color32, CornerRadius, FontId, Rect, RichText, Sense, Theme, WidgetInfo, accesskit, vec2};

pub const ACCENT: Color32 = Color32::from_rgb(22, 163, 90); // green, like Modrinth: "install", "update", "selected"

/// A colour of words and marks, with a deeper shade for the light theme: the bright one is too pale to read on
/// white. Then the same two for the contrast mode, 7 : 1 to all they lie on. Used like a `Color32` (it derefs to
/// one, and goes where `impl Into<Color32>` does); `*GREEN` where a plain `Color32` is asked for.
#[derive(Clone, Copy, Debug)]
pub struct Tone(Color32, Color32, Color32, Color32);

/// The theme of the frame being drawn: set at its start (`look_frame`), read by `Tone`.
static LIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The contrast mode and "less motion", as `access` works them out: set by `follow`.
static CONTRAST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static CALM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl std::ops::Deref for Tone {
    type Target = Color32;

    fn deref(&self) -> &Color32 {
        match (contrast(), LIGHT.load(std::sync::atomic::Ordering::Relaxed)) {
            (false, false) => &self.0,
            (false, true) => &self.1,
            (true, false) => &self.2,
            (true, true) => &self.3,
        }
    }
}

impl From<Tone> for Color32 {
    fn from(t: Tone) -> Color32 {
        *t
    }
}

/// `color` a little paler (`k` of it): an icon or a line beside words, so the words come first. Solid in the contrast
/// mode, where nothing is pale.
pub fn soft(color: Color32, k: f32) -> Color32 {
    if contrast() { color } else { color.gamma_multiply(k) }
}

// Each reads at least 4.5 : 1 on the page, windows and cards, a card tinted with the colour itself too (`tinted`); in the
// contrast mode 7 : 1. On a deeper tint (a pill, a count) its words are `ink_on` it.
pub const RED: Tone = Tone(Color32::from_rgb(233, 106, 98), Color32::from_rgb(190, 42, 37), Color32::from_rgb(255, 150, 140), Color32::from_rgb(148, 0, 0));
pub const ORANGE: Tone = Tone(Color32::from_rgb(232, 160, 48), Color32::from_rgb(153, 83, 0), Color32::from_rgb(255, 196, 100), Color32::from_rgb(118, 52, 0));
pub const BLUE: Tone = Tone(Color32::from_rgb(87, 147, 234), Color32::from_rgb(29, 98, 196), Color32::from_rgb(150, 195, 255), Color32::from_rgb(0, 62, 150));
/// A problem's colour by how bad it is, the same everywhere it is shown: an error red, «стоит исправить» orange, a note
/// blue.
pub fn level_color(level: crate::game::model::Level) -> Tone {
    match level {
        crate::game::model::Level::Error => RED,
        crate::game::model::Level::Warn => ORANGE,
        crate::game::model::Level::Info => BLUE,
    }
}

pub const GREEN: Tone = Tone(Color32::from_rgb(76, 180, 100), Color32::from_rgb(18, 116, 55), Color32::from_rgb(120, 225, 150), Color32::from_rgb(0, 85, 33));
/// More colours for the parts of a whole («Место на диске»: what takes the room), the same in both themes; in the
/// contrast mode as the others.
pub const PURPLE: Tone = Tone(Color32::from_rgb(150, 110, 220), Color32::from_rgb(150, 110, 220), Color32::from_rgb(195, 170, 255), Color32::from_rgb(80, 30, 160));
pub const TEAL: Tone = Tone(Color32::from_rgb(60, 170, 190), Color32::from_rgb(60, 170, 190), Color32::from_rgb(120, 215, 230), Color32::from_rgb(0, 80, 95));
pub const PINK: Tone = Tone(Color32::from_rgb(200, 90, 120), Color32::from_rgb(200, 90, 120), Color32::from_rgb(255, 160, 185), Color32::from_rgb(130, 0, 50));
pub const OLIVE: Tone = Tone(Color32::from_rgb(120, 160, 70), Color32::from_rgb(120, 160, 70), Color32::from_rgb(175, 215, 115), Color32::from_rgb(50, 80, 0));
/// `ACCENT` as the colour of words and marks.
pub const ACCENT_TEXT: Tone = Tone(Color32::from_rgb(24, 169, 94), Color32::from_rgb(18, 116, 55), GREEN.2, GREEN.3);
/// Grey words: hints, `.weak()`. Solid, not the text colour made see-through as egui has it (2.6 : 1 on the dark
/// window), so they read at least 4.5 : 1 on every background they lie on: the page, windows, cards, a row under
/// the pointer, a tinted card.
pub const GRAY: Tone = Tone(Color32::from_gray(166), Color32::from_gray(92), Color32::from_gray(205), Color32::from_gray(55));
/// Plain words: clearly brighter (darker in the light theme) than the grey ones, so a hint still reads as one.
const TEXT: Tone = Tone(Color32::from_gray(210), Color32::from_gray(56), Color32::WHITE, Color32::BLACK);
/// The edge of a checkbox, a choice's circle, a text field and a button: 3 : 1 to the page, windows and cards, so
/// an empty checkbox or field is seen (egui draws them with no edge, 1.1–1.5 : 1).
const EDGE: Tone = Tone(Color32::from_gray(120), Color32::from_gray(130), Color32::from_gray(180), Color32::from_gray(66));

/// Whether the contrast mode is on (`access` decides, `follow` puts it in).
pub fn contrast() -> bool {
    CONTRAST.load(std::sync::atomic::Ordering::Relaxed)
}

/// `color` made just deep enough for white words on it to read 4.5 : 1 (7 : 1 in the contrast mode), its hue kept:
/// the fill of a button or a count with white words. `ACCENT` itself stays as bright as it is for icons and strips.
pub fn for_white(color: Color32) -> Color32 {
    deepen(color, if contrast() { 7.2 } else { 4.6 })
}

/// How light a colour is (WCAG 2): 0 black, 1 white.
fn light_of(color: Color32) -> f32 {
    let lin = [color.r(), color.g(), color.b()].map(egui::ecolor::linear_f32_from_gamma_u8);
    0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
}

/// `ink` for small words on `back`: as it is where it reads 4.5 : 1 there (7 : 1 in the contrast mode), else as much paler
/// (deeper on a light one) as it takes.
pub fn ink_on(ink: Color32, back: Color32) -> Color32 {
    ink_at(ink, back, if contrast() { 7.1 } else { 4.6 })
}

fn ink_at(ink: Color32, back: Color32, ratio: f32) -> Color32 {
    let under = light_of(back);
    let reads = |c: Color32| {
        let l = light_of(c);
        (l.max(under) + 0.05) / (l.min(under) + 0.05) >= ratio
    };
    if ink.a() < 255 || reads(ink) {
        return ink; // see-through: words on their way out
    }
    let to = if under < 0.18 { Color32::WHITE } else { Color32::BLACK };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..7 {
        let k = (low + high) / 2.0;
        if reads(mix(ink, to, k)) { high = k } else { low = k }
    }
    mix(ink, to, high)
}

/// `ink_on` a see-through tint, wherever that lies: on the page, a window or a card.
pub fn ink_over(v: &egui::Visuals, ink: Color32, tint: Color32) -> Color32 {
    ink_on(ink, tint_on(v, tint))
}

/// What `fill` (a see-through tint) looks like where `ink` reads worst on it: on the page, a window or a card.
fn tint_on(v: &egui::Visuals, fill: Color32) -> Color32 {
    let backs = [v.panel_fill, v.window_fill, v.faint_bg_color].map(|b| b.blend(fill));
    let by = |a: &Color32, b: &Color32| light_of(*a).total_cmp(&light_of(*b));
    if v.dark_mode { backs.into_iter().max_by(by) } else { backs.into_iter().min_by(by) }.unwrap_or(fill)
}

/// `color` as deep as white words on it need to read `ratio` : 1.
fn deepen(color: Color32, ratio: f32) -> Color32 {
    let lin = [color.r(), color.g(), color.b()].map(egui::ecolor::linear_f32_from_gamma_u8);
    let light = light_of(color);
    // White is 1.0: (1.0 + 0.05) / (light + 0.05) >= ratio, asked a little over the mark so rounding to bytes cannot
    // undo it.
    let k = ((1.05 / ratio - 0.05) / light).min(1.0);
    let [r, g, b] = lin.map(|x| egui::ecolor::gamma_u8_from_linear_f32(x * k));
    Color32::from_rgb(r, g, b)
}

/// Rings what Tab has reached, at the end of each frame, whatever drew it: egui shows a focused button only as a
/// pressed one, and the widgets drawn by hand (switches, segments, tiles, rows) not at all. 2 points, a little
/// outside, as Windows has it, in the colour egui outlines a pressed button with.
/// Only while the keyboard is used, as `:focus-visible` in a browser: Tab or an arrow brings the ring, a press of
/// the mouse takes it away, and the focus off a button too, so no pressed look stays after a click. Those who
/// never touch Tab never see it. Text fields keep their focus and caret and get no ring: their edge says it. What is
/// dragged as well (the world's map, its height) keeps the focus a click gave it, so its keys go on working.
/// It brings what Tab has reached into sight too, whatever scrolls it (a page, the menu, a list in a window): egui does
/// not, and past the edge the focus went on unseen. In the middle and at once, as a browser does.
#[derive(Default)]
struct FocusRing {
    mouse: bool, // the mouse was pressed in this frame
    /// What Tab has reached out of sight, where it is, and for how many frames it has stood there. A list may scroll to
    /// it in its own way, and begins a frame or two later: only what stands still is asked for.
    lost: Option<(egui::Id, egui::Pos2, u8)>,
    ask: Option<egui::Id>, // to be scrolled to in the next frame
}

impl FocusRing {
    fn follow(&mut self, r: &egui::Response) {
        // What is higher than half the window (a file's text) is seen in part anyway, and scrolls by itself.
        let hidden = !r.interact_rect.expand(1.0).contains_rect(r.rect) && r.rect.height() < r.ctx.content_rect().height() / 2.0;
        let lost = self.lost.take().filter(|(id, ..)| *id == r.id);
        if !hidden || !keyboard_used(&r.ctx) {
            return;
        }
        let at = r.rect.min;
        let still = match lost {
            _ if r.gained_focus() => 0,
            Some((_, was, still)) => if was == at { still + 1 } else { 0 },
            None => return,
        };
        if still < 3 {
            self.lost = Some((r.id, at, still));
        } else {
            self.ask = Some(r.id);
        }
        r.ctx.request_repaint();
    }
}

/// Whether the keyboard is in use: Tab or an arrow pressed since the mouse last was. Known from the start of each
/// frame (`FocusRing`), so a widget drawn in it can show its tip for the keyboard (`Tip`). Kept by the window's own
/// context, not for the whole program: tests draw windows of their own at the same time.
pub fn keyboard_used(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(keyboard_key())).unwrap_or(false)
}

fn keyboard_key() -> egui::Id {
    egui::Id::unique("keyboard-in-use")
}

impl egui::Plugin for FocusRing {
    fn debug_name(&self) -> &'static str {
        "focus-ring"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        if let Some(id) = self.ask.take() {
            use egui::accesskit::{Action, ActionRequest, TreeId};
            let request = ActionRequest { action: Action::ScrollIntoView, target_tree: TreeId::ROOT, target_node: id.accesskit_id(), data: None };
            ui.ctx().input_mut(|i| i.events.push(egui::Event::AccessKitActionRequest(request)));
        }
        let (said, mouse) = ui.ctx().input(|i| {
            let (mut said, mut mouse) = (None, false);
            for e in &i.events {
                match e {
                    egui::Event::Key { key: egui::Key::Tab | egui::Key::ArrowUp | egui::Key::ArrowDown | egui::Key::ArrowLeft | egui::Key::ArrowRight, pressed: true, .. } => said = Some(true),
                    egui::Event::PointerButton { pressed: true, .. } => (said, mouse) = (Some(false), true),
                    _ => {}
                }
            }
            (said, mouse)
        });
        self.mouse |= mouse;
        if let Some(on) = said {
            ui.ctx().data_mut(|d| d.insert_temp(keyboard_key(), on));
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let mouse = std::mem::take(&mut self.mouse);
        let Some(r) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { return };
        self.follow(&r);
        if !r.sense.senses_click() || egui::text_edit::TextEditState::load(ctx, r.id).is_some() {
            return;
        }
        if mouse && !r.sense.senses_drag() {
            ctx.memory_mut(|m| m.surrender_focus(r.id));
        }
        if !keyboard_used(ctx) || !r.interact_rect.is_positive() {
            return;
        }
        let color = ctx.global_style().visuals.widgets.active.bg_stroke.color;
        // As round as the widget about (a pill for a switch or a chip), cut where a scrolled list cuts the widget.
        let radius = (r.rect.height() / 2.0).min(12.0) + 3.0;
        let painter = ctx.layer_painter(r.layer_id).with_clip_rect(r.interact_rect.expand(5.0));
        painter.rect_stroke(r.rect.expand(3.0), radius, egui::Stroke::new(2.0, color), egui::StrokeKind::Outside);
    }
}

/// Keys as the texts name them, the way keyboards of the window's language do: "Ctrl+F" ("Strg+F" in German), and
/// on a Mac "Cmd+F", where egui's COMMAND is the Command key.
pub fn shortcut(mods: egui::Modifiers, key: egui::Key) -> String {
    let mut keys = Vec::new();
    if mods.command || mods.ctrl || mods.mac_cmd {
        keys.push(command());
    }
    if mods.shift {
        keys.push(t!("ui-key-shift"));
    }
    keys.push(key.name().to_string());
    keys.join("+")
}

/// The key held with the others in the window's shortcuts: Ctrl, or Cmd on a Mac.
pub fn command() -> String {
    t!("ui-key-command", os = crate::os::NAME)
}

/// Whether Tab (or an arrow) has brought the focus to this widget: the keyboard is used, not the mouse.
pub fn keyboard_focus(resp: &egui::Response) -> bool {
    resp.has_focus() && keyboard_used(&resp.ctx)
}

/// Tips the keyboard reaches as well as the mouse.
pub trait Tip {
    /// The words shown on hovering, and also while Tab has brought the focus here: one without a mouse reads them too
    /// (egui shows a tip only under the pointer). A screen reader says them after the widget's name (egui makes them
    /// its description).
    fn tip(self, text: impl Into<egui::WidgetText>) -> Self;

    /// The same with a tip of its own drawing. A screen reader does not get it: say it in the widget's description.
    fn tip_ui(self, add: impl Fn(&mut egui::Ui)) -> Self;
}

impl Tip for egui::Response {
    fn tip(self, text: impl Into<egui::WidgetText>) -> Self {
        let text = text.into();
        if !self.hovered() && keyboard_focus(&self) {
            egui::Tooltip::for_widget(&self).show(|ui| {
                ui.set_max_width(ui.spacing().tooltip_width);
                ui.add(egui::Label::new(text.clone()));
            });
        }
        if self.enabled() { self.on_hover_text(text) } else { self.on_disabled_hover_text(text) }
    }

    fn tip_ui(self, add: impl Fn(&mut egui::Ui)) -> Self {
        if !self.hovered() && keyboard_focus(&self) {
            egui::Tooltip::for_widget(&self).show(&add);
        }
        self.on_hover_ui(add)
    }
}

/// How the window looks: the theme, the size of the text, the playful touches and the winter look. Kept in the settings
/// ("theme", "text", "playful", "festive").
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum ThemePick {
    #[default]
    System, // as Windows (macOS, GNOME) says, asked through the window system
    Light,
    Dark,
}

/// The text sizes to pick from: the whole window grows with them (egui's zoom), so nothing gets cut. A few fixed
/// steps, not any number: each size draws its letters into the font texture once more. Up to 200 %, as WCAG 1.4.4
/// and XAG 101 ask.
pub const TEXT_STEPS: [f32; 5] = [1.0, 1.15, 1.3, 1.5, 2.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub theme: ThemePick,
    pub text: Option<usize>, // in TEXT_STEPS; None: as big as the system's text (`access::System::text_step`)
    pub playful: bool,       // the playful touches (`motion`), on unless switched off
    pub festive: bool,       // the winter look in its weeks (`festive`), on unless switched off
}

impl Default for Look {
    fn default() -> Self {
        Look { theme: ThemePick::System, text: None, playful: true, festive: true }
    }
}

impl Look {
    pub fn load(root: &std::path::Path) -> Look {
        let theme = match crate::game::prefs::setting(root, crate::game::prefs::THEME).as_str() {
            Some("light") => ThemePick::Light,
            Some("dark") => ThemePick::Dark,
            _ => ThemePick::System,
        };
        let text = crate::game::prefs::setting(root, crate::game::prefs::TEXT).as_u64().map(|n| (n as usize).min(TEXT_STEPS.len() - 1));
        let on = |key: &str| crate::game::prefs::setting(root, key).as_bool().unwrap_or(true);
        Look { theme, text, playful: on(crate::game::prefs::PLAYFUL), festive: on(crate::game::prefs::FESTIVE) }
    }

    pub fn save(&self, root: &std::path::Path) {
        let theme = match self.theme {
            ThemePick::System => serde_json::Value::Null,
            ThemePick::Light => "light".into(),
            ThemePick::Dark => "dark".into(),
        };
        crate::game::prefs::save_setting(root, crate::game::prefs::THEME, theme);
        crate::game::prefs::save_setting(root, crate::game::prefs::TEXT, self.text.map_or(serde_json::Value::Null, Into::into));
        // Kept only when off: on is how it starts.
        for (key, on) in [(crate::game::prefs::PLAYFUL, self.playful), (crate::game::prefs::FESTIVE, self.festive)] {
            crate::game::prefs::save_setting(root, key, if on { serde_json::Value::Null } else { false.into() });
        }
    }

    /// The step of `TEXT_STEPS` shown: the one picked, else the system's (`system`).
    pub fn step(&self, system: usize) -> usize {
        self.text.unwrap_or(system).min(TEXT_STEPS.len() - 1)
    }

    /// Puts it into the window (from the next frame on); `system`: the step of the system's text size.
    pub fn apply(&self, ctx: &egui::Context, system: usize) {
        ctx.set_theme(match self.theme {
            ThemePick::System => egui::ThemePreference::System,
            ThemePick::Light => egui::ThemePreference::Light,
            ThemePick::Dark => egui::ThemePreference::Dark,
        });
        ctx.set_zoom_factor(TEXT_STEPS[self.step(system)]);
        motion::set(self.playful);
        festive::set(self.festive);
    }
}

/// At the start of each frame: tells `Tone` the theme, keeps the smallest window as roomy as at the usual text
/// size, and moves between the text sizes with Ctrl and +, - (from the size shown), or 0 (back to the system's);
/// egui's own zoom would take any size. `system`: the step of the system's text size.
/// True when the text size was changed by the keys (to be saved).
pub fn look_frame(ctx: &egui::Context, look: &mut Look, system: usize) -> bool {
    LIGHT.store(!ctx.global_style().visuals.dark_mode, std::sync::atomic::Ordering::Relaxed);
    let before = look.text;
    let shown = look.step(system);
    ctx.input_mut(|i| {
        let ctrl = egui::Modifiers::COMMAND;
        if i.consume_key(ctrl, egui::Key::Plus) || i.consume_key(ctrl, egui::Key::Equals) {
            look.text = Some((shown + 1).min(TEXT_STEPS.len() - 1));
        }
        if i.consume_key(ctrl, egui::Key::Minus) {
            look.text = Some(shown.saturating_sub(1));
        }
        if i.consume_key(ctrl, egui::Key::Num0) {
            look.text = None;
        }
    });
    // The window's smallest size is in points: with bigger text it grows, but never past the screen. Raising the
    // smallest size does not make an open window bigger, so it is asked for too (a few times: the size it has is
    // known only a frame or two after the zoom).
    let zoom = ctx.zoom_factor();
    let key = egui::Id::unique("min-size-zoom");
    let (seen, tries) = ctx.data(|d| d.get_temp::<(f32, u8)>(key)).unwrap_or((0.0, 0));
    let tries = if seen == zoom { tries } else { 0 };
    if tries < 4 {
        let screen = ctx.input(|i| i.viewport().monitor_size).unwrap_or(vec2(f32::INFINITY, f32::INFINITY));
        let min = vec2(900.0, 560.0).min(screen - vec2(40.0, 80.0)).max(vec2(600.0, 400.0));
        if tries == 0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min));
        }
        let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
        if let Some(now) = ctx.input(|i| i.viewport().inner_rect).map(|r| r.size()).filter(|_| !maximized)
            && (now.x < min.x - 1.0 || now.y < min.y - 1.0)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(now.max(min)));
        }
        ctx.data_mut(|d| d.insert_temp(key, (zoom, tries + 1)));
    }
    if look.text != before {
        look.apply(ctx, system);
        return true;
    }
    false
}

/// The text sizes as a row of chips: «Как в системе», then each step in per cent; `group` names them for a screen
/// reader («Размер текста: 150 %»). True when one was picked.
pub fn text_steps(ui: &mut egui::Ui, pick: &mut Option<usize>, group: &str) -> bool {
    let before = *pick;
    let choices = std::iter::once((None, t!("common-as-system"))).chain(TEXT_STEPS.iter().enumerate().map(|(k, zoom)| (Some(k), t!("ui-text-step", n = (zoom * 100.0).round() as u32))));
    ui.horizontal_wrapped(|ui| {
        for (value, label) in choices {
            let chip = chip(ui, *pick == value, &label);
            name_for_reader(&chip, || t!("common-pick", group = group, choice = label.as_str()));
            if chip.clicked() {
                *pick = value;
            }
        }
    });
    *pick != before
}

/// Calm dark and light themes, rounder corners, roomier controls.
pub fn setup(ctx: &egui::Context) {
    ctx.options_mut(|o| o.zoom_with_keyboard = false); // Ctrl and + go through the text sizes (`look_frame`)
    ctx.add_plugin(FocusRing::default());
    emoji::setup(ctx);
    ctx.all_styles_mut(|s| {
        for font in s.text_styles.values_mut() {
            font.size *= 1.12;
        }
        // Windows' smallest text is 12 points: under it some languages do not read (egui's is 9, 10 here).
        s.text_styles.insert(egui::TextStyle::Small, FontId::proportional(12.0));
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(14.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        // Scroll bars: thin and quiet. The handle is always there as a thin line, as in Windows 11: a window
        // that shows only its top must say that there is more below. egui's own are white when pointed at and
        // wide enough to cover the text.
        let mut scroll = egui::style::ScrollStyle::floating();
        scroll.foreground_color = false;
        scroll.bar_width = 7.0;
        scroll.floating_width = 3.0;
        scroll.floating_allocated_width = 10.0; // the bar's own room: it lay over the ends of the lines
        scroll.dormant_handle_opacity = 0.7;
        scroll.active_handle_opacity = 0.85;
        scroll.interact_handle_opacity = 1.0;
        scroll.active_background_opacity = 0.0;
        scroll.interact_background_opacity = 0.15;
        s.spacing.scroll = scroll;
    });
    themes(ctx);
}

/// Puts into the window what `access` worked out: the contrast mode, and "less motion" (`calm`, `anim`).
pub fn follow(ctx: &egui::Context, contrast: bool, calm: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    let before = (CONTRAST.swap(contrast, Relaxed), CALM.swap(calm, Relaxed));
    if before != (contrast, calm) {
        themes(ctx);
    }
}

/// Both themes, in the usual colours or the contrast mode's, and how long egui's own moves last.
fn themes(ctx: &egui::Context) {
    let still = calm();
    for theme in [Theme::Dark, Theme::Light] {
        ctx.style_mut_of(theme, |s| {
            s.visuals = visuals(theme, contrast());
            // In the contrast mode a scroll bar has the colour of the words: in the grey of a button's fill it was
            // barely seen on black, and white on the light page.
            s.spacing.scroll.foreground_color = contrast();
            s.animation_time = if still { 0.0 } else { egui::Style::default().animation_time };
        });
    }
}

/// A theme's colours and shapes; `hc`: the contrast mode, where every word, edge and mark reads 7 : 1 on what it lies
/// on (XAG 102). Made anew from egui's own each time, so nothing of the other mode stays.
fn visuals(theme: Theme, hc: bool) -> egui::Visuals {
    let dark = theme == Theme::Dark;
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let w = &mut v.widgets;
    for w in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        w.corner_radius = CornerRadius::same(8);
    }
    // Under the pointer a button grows by a point: the only sign on a coloured one, whose fill and edge are its own.
    w.hovered.expansion = 1.0;
    v.window_corner_radius = CornerRadius::same(14);
    // Each theme its own shade: `*GREEN` here would give both the shade of the theme on at start.
    let (edge, link, text, gray) = match (dark, hc) {
        (true, false) => (EDGE.0, GREEN.0, TEXT.0, GRAY.0),
        (false, false) => (EDGE.1, GREEN.1, TEXT.1, GRAY.1),
        (true, true) => (EDGE.2, GREEN.2, TEXT.2, GRAY.2),
        (false, true) => (EDGE.3, GREEN.3, TEXT.3, GRAY.3),
    };
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, edge);
    v.hyperlink_color = link;
    v.widgets.noninteractive.fg_stroke.color = text;
    v.weak_text_color = Some(gray);
    let rgb = Color32::from_rgb;
    match (dark, hc) {
        (true, false) => {
            v.panel_fill = rgb(22, 24, 28);
            v.window_fill = rgb(30, 33, 38);
            v.faint_bg_color = rgb(32, 35, 41);
            v.extreme_bg_color = rgb(16, 18, 21);
            v.widgets.inactive.weak_bg_fill = rgb(44, 48, 56);
            v.widgets.hovered.weak_bg_fill = rgb(54, 59, 68);
            // The chosen line of a list (the game, a sort order) and marked text: deep green with white words. On the
            // full green egui's words read 2.4 : 1 and the grey line under the game's name 1.3 : 1.
            v.selection.bg_fill = rgb(28, 64, 50);
            v.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
        }
        (false, false) => {
            v.panel_fill = rgb(246, 247, 249);
            v.window_fill = Color32::WHITE;
            v.faint_bg_color = rgb(236, 238, 242);
            v.widgets.inactive.weak_bg_fill = rgb(226, 229, 235);
            // The box of a checkbox and the circle of a choice (buttons take `weak_bg_fill`): seen on a grey card too.
            v.widgets.inactive.bg_fill = rgb(204, 209, 218);
            // Pressed, or with the focus (the first button of each window just opened): egui's own dark grey (165) looked
            // like a button that is off.
            v.widgets.active.weak_bg_fill = rgb(206, 211, 220);
            v.widgets.active.bg_fill = rgb(186, 192, 203);
            // Text fields a shade darker than the page and the windows: white on a white window, one would not see
            // them.
            v.text_edit_bg_color = Some(rgb(232, 235, 240));
            // The chosen tab or chip: pale green with deep green words, a shade deeper than `GREEN` to read 4.5 : 1 on
            // it. The full green with egui's own words was green on green here.
            v.selection.bg_fill = rgb(200, 234, 212);
            v.selection.stroke = egui::Stroke::new(1.0, rgb(16, 104, 48));
        }
        // The contrast mode: near black (white) under white (black) words.
        (true, true) => {
            v.panel_fill = rgb(8, 9, 11);
            v.window_fill = rgb(18, 19, 23);
            v.faint_bg_color = rgb(24, 26, 31);
            v.extreme_bg_color = Color32::BLACK;
            v.widgets.inactive.weak_bg_fill = rgb(36, 39, 46);
            v.widgets.hovered.weak_bg_fill = rgb(52, 56, 65);
            v.selection.bg_fill = rgb(22, 74, 52);
            v.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
        }
        (false, true) => {
            v.panel_fill = Color32::WHITE;
            v.window_fill = Color32::WHITE;
            v.faint_bg_color = rgb(238, 240, 243);
            v.extreme_bg_color = rgb(250, 250, 250);
            v.widgets.inactive.weak_bg_fill = rgb(226, 229, 234);
            v.widgets.hovered.weak_bg_fill = rgb(212, 216, 223);
            v.widgets.active.weak_bg_fill = rgb(200, 205, 214);
            v.widgets.active.bg_fill = Color32::WHITE;
            v.widgets.inactive.bg_fill = Color32::WHITE;
            v.text_edit_bg_color = Some(Color32::WHITE);
            v.selection.bg_fill = rgb(196, 232, 208);
            v.selection.stroke = egui::Stroke::new(1.0, rgb(0, 80, 30));
        }
    }
    if hc {
        // The words of buttons as plain words; buttons, windows and lines edged like the fields.
        let line = egui::Stroke::new(1.0, edge);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.fg_stroke.color = text;
        }
        v.widgets.hovered.bg_stroke = line;
        v.widgets.noninteractive.bg_stroke = line;
        v.window_stroke = line;
    }
    v
}

/// The panel behind the side menu: a shade apart from the page.
pub fn side_fill(ui: &egui::Ui) -> Color32 {
    match (ui.visuals().dark_mode, contrast()) {
        (true, false) => Color32::from_rgb(17, 19, 22),
        (false, false) => Color32::from_rgb(234, 236, 240),
        (true, true) => Color32::BLACK,
        (false, true) => Color32::from_rgb(240, 241, 244),
    }
}

/// A big coloured button for the main action.
pub fn primary(ui: &mut egui::Ui, enabled: bool, text: &str, fill: impl Into<Color32>) -> egui::Response {
    ui.add_enabled(enabled, filled(Button::new(RichText::new(text).color(Color32::WHITE).strong()), fill))
}

/// A button with white words filled with `color`, made deep enough for them (`for_white`). Without the grey edge
/// of the other buttons: on a colour it looked like a frame around the button.
pub fn filled<'a>(button: Button<'a>, color: impl Into<Color32>) -> Button<'a> {
    button.fill(for_white(color.into())).stroke(egui::Stroke::NONE)
}

/// A small button with only an icon (under the logo): a square of 32 points, roomy enough for a finger or an
/// unsteady hand; its frame shows under the pointer and for the keyboard's focus.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon) -> egui::Response {
    icon_button_with(ui, icons::atom(icon, 18.0))
}

/// «Вернуть»'s arrow in its button (the message at the bottom, «Что менял Modivi», the first page): as the pointer
/// comes on (`k` from `turning`), it turns back a quarter round and returns, "back in time" (playful).
pub fn undo_icon<'a>(size: f32, k: Option<f32>) -> egui::Atom<'a> {
    let angle = k.map_or(0.0, |k| -std::f32::consts::FRAC_PI_2 * (k * std::f32::consts::PI).sin());
    icons::atom_moved(Icon::Undo, size, false, vec2(0.0, 0.0), angle)
}

/// An `icon_button` with an icon of its own making, 18 points (one that turns: `icons::atom_moved`).
pub fn icon_button_with(ui: &mut egui::Ui, icon: egui::Atom) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = vec2(7.0, 7.0);
        ui.add(Button::new(icon).frame_when_inactive(false).min_size(vec2(32.0, 32.0)))
    })
    .inner
}

/// Words in the link colour that lead to another part of Modivi. Unlike `ui.link` it is one widget even when its words
/// go over two rows: in a row that wraps, egui makes each row of a link a widget of its own, and Tab stopped on the
/// second one, which had no name for a screen reader.
pub fn link_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let color = ui.visuals().hyperlink_color;
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = vec2(2.0, 1.0);
        ui.add(Button::new(RichText::new(text.into()).color(color)).frame(false))
    })
    .inner
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A rounded label with a coloured background, drawn with its right edge at `right`. Its words are of `color`, made
/// paler or deeper where they would not read on `fill`.
pub fn pill_at(ui: &egui::Ui, right: egui::Pos2, text: &str, fill: impl Into<Color32>, color: impl Into<Color32>) -> egui::Rect {
    let fill = fill.into();
    let color = ink_over(ui.visuals(), color.into(), fill);
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(12.5), color);
    let size = galley.size() + vec2(14.0, 6.0);
    let rect = egui::Rect::from_min_size(egui::pos2(right.x - size.x, right.y - size.y / 2.0), size);
    ui.painter().rect_filled(rect, size.y / 2.0, fill);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    rect
}

/// A pill placed in the layout like a widget.
pub fn pill(ui: &mut egui::Ui, text: &str, fill: impl Into<Color32>, color: impl Into<Color32>) {
    let size = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(12.5), Color32::WHITE).size() + vec2(14.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    pill_at(ui, rect.right_center(), text, fill, color);
}

/// The light behind a chosen row or chip.
pub fn chosen_fill(v: &egui::Visuals) -> Color32 {
    ACCENT.gamma_multiply(if v.dark_mode { 0.24 } else { 0.16 })
}

/// A big green button with a white icon and white words (on the green, the theme's text colour would be dark in
/// the light theme). The caller sets its size and adds it.
pub fn green_button<'a>(icon: Icon, size: f32, text: impl Into<RichText>) -> Button<'a> {
    green_button_with(crate::ui::icons::atom_white(icon, size), text)
}

/// A `green_button` with an icon of its own making (one that moves: `icons::atom_moved`).
pub fn green_button_with<'a>(icon: egui::Atom<'a>, text: impl Into<RichText>) -> Button<'a> {
    filled(Button::new((icon, text.into().strong().color(Color32::WHITE))), ACCENT)
}

/// A small button for the side of a line («Убрать из очереди», «Отметить всё»). egui's own leaves its words no room over
/// and under them (17 points: the frame touched the letters); this one is as high as WCAG 2.2 asks of what is clicked.
pub fn small_button<'a>(ui: &mut egui::Ui, words: impl egui::IntoAtoms<'a>) -> egui::Response {
    ui.add(small(Button::new(words)))
}

/// `button` as a small one (`small_button`).
pub fn small(button: Button<'_>) -> Button<'_> {
    button.small().min_size(vec2(0.0, 24.0))
}

/// An icon at the side of a row that is a button («Показать в папке»): no frame, but 24 points wide, as wide as WCAG 2.2
/// asks. An icon alone is 15: hard to hit.
pub fn bare_icon(ui: &mut egui::Ui, icon: Icon) -> egui::Response {
    ui.add(Button::new(icons::atom(icon, 15.0)).frame(false).min_size(vec2(24.0, 24.0)))
}

/// A quiet card across the page: an icon and words on the left, buttons on the right (the rows at the bottom of
/// «Ещё»).
pub fn row_card(ui: &mut egui::Ui, icon: Icon, text: &str, buttons: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(14.0).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        level_row(
            ui,
            ui.spacing().interact_size.y,
            |ui| _ = crate::ui::icons::show(ui, icon, 20.0, ui.visuals().weak_text_color()),
            |ui| _ = ui.add(egui::Label::new(text).wrap()),
            buttons,
        );
    });
}

/// Buttons on the right of `egui::Sides`, added from left to right, so Tab reaches them in the order they are seen:
/// egui adds that side from its right end. The row takes the size it had the pass before (as high as its highest
/// button: a link beside a big one is in its middle); when that changes (the first pass, another language), the pass is
/// drawn again (egui's discard), so the guess is never seen.
pub fn in_order<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let id = ui.next_auto_id().with("in-order");
    let was = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(id));
    let size = was.unwrap_or(vec2(0.0, ui.spacing().interact_size.y));
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let (inner, used) = ui
        .allocate_ui_with_layout(size, layout, |room| {
            let mut row = room.new_child(egui::UiBuilder::new().max_rect(room.max_rect()).layout(layout));
            let inner = add(&mut row);
            let used = row.min_rect();
            // Wider than the guess: not told to the window. It would be as wide, and in this frame stand aside of its place.
            room.advance_cursor_after_rect(used.with_max_x(used.right().min(room.max_rect().right())));
            (inner, used.size())
        })
        .inner;
    let now = used.max(vec2(0.0, ui.spacing().interact_size.y));
    if was.is_none_or(|w| (w - now).abs().max_elem() > 0.5) {
        ui.ctx().data_mut(|d| d.insert_temp(id, now));
        ui.ctx().request_discard("in_order: the row's size");
    }
    inner
}

/// `egui::Sides::shrink_left` with both sides added as they are read: the left one first, then the right one from left
/// to right, so Tab and a screen reader go through the row in that order (`Sides` adds its right side first, and that
/// from its right end). `right_width`: the room kept for the right side, as wide as it was the pass before; `tall`: how
/// high the row is (as it was the pass before): both sides are in its middle. Returns how wide the right side came out:
/// told apart from what it was, the caller has the pass drawn again (as `in_order` does).
pub fn sides_of(ui: &mut egui::Ui, right_width: f32, tall: f32, left: impl FnOnce(&mut egui::Ui), right: impl FnOnce(&mut egui::Ui)) -> f32 {
    let mut row = ui.available_rect_before_wrap();
    row.max.y = row.min.y + tall;
    let edge = row.right() - right_width;
    let lead = row.with_max_x((edge - ui.spacing().item_spacing.x).max(row.left()));
    let side = |ui: &mut egui::Ui, rect: Rect| ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let mut l = side(ui, lead);
    left(&mut l);
    let mut r = side(ui, row.with_min_x(edge));
    right(&mut r);
    // Wider than the guess: not past the row's edge, or the window grows by it and in this frame stands aside of its place.
    let used = r.min_rect();
    ui.advance_cursor_after_rect(l.min_rect() | used.with_max_x(used.right().min(row.right())));
    used.width()
}

/// `egui::Sides::shrink_left` read from left to right (`sides_of`): the sides as wide and the row as high as they were the
/// pass before.
pub fn sides(ui: &mut egui::Ui, left: impl FnOnce(&mut egui::Ui), right: impl FnOnce(&mut egui::Ui)) {
    let id = ui.next_auto_id().with("sides");
    let was = ui.data(|d| d.get_temp::<egui::Vec2>(id));
    let least = ui.spacing().interact_size.y;
    let kept = was.unwrap_or(vec2(0.0, least));
    let mut tall = least;
    let left = |ui: &mut egui::Ui| {
        left(ui);
        tall = tall.max(ui.min_rect().height());
    };
    let mut other = least;
    let right = |ui: &mut egui::Ui| {
        right(ui);
        other = ui.min_rect().height();
    };
    let wide = sides_of(ui, kept.x, kept.y, left, right);
    let now = vec2(wide, tall.max(other));
    if was.is_none() || (kept - now).abs().max_elem() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, now));
        ui.ctx().request_discard("a row's sides");
        ui.ctx().request_repaint();
    }
}

/// A row with everything in its middle, however many lines its words take: egui puts a side in the middle of a line, so a
/// tick or a button beside two lines of words was too high. `lead`: what stands before the words (a tick, an icon);
/// `right`: the buttons, added as they are read (`sides_of`). The words are as tall, and the buttons as wide, as
/// they were the pass before; `least`: how tall the row is at the least.
pub fn level_row(ui: &mut egui::Ui, least: f32, lead: impl FnOnce(&mut egui::Ui), words: impl FnOnce(&mut egui::Ui), right: impl FnOnce(&mut egui::Ui)) {
    let id = ui.next_auto_id().with("level-row");
    let was = ui.data(|d| d.get_temp::<egui::Vec2>(id));
    let kept = was.unwrap_or(vec2(0.0, least));
    let tall = kept.y.max(least);
    let mut own = 0.0;
    let left = |ui: &mut egui::Ui| {
        lead(ui);
        own = ui
            .vertical(|ui| {
                ui.add_space((tall - kept.y) / 2.0);
                ui.vertical(words).response.rect.height()
            })
            .inner;
    };
    let now = vec2(sides_of(ui, kept.x, tall, left, right), own);
    if was.is_none() || (kept - now).abs().max_elem() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, now));
        ui.ctx().request_discard("a row's sides");
        ui.ctx().request_repaint(); // the words may wrap anew beside the buttons: one pass more than egui gives
    }
}

/// How wide the side menu is when it has room for its words, and when it has not (`compact`).
pub const MENU_WIDE: f32 = 264.0;
pub const MENU_COMPACT: f32 = 72.0;

/// Whether a menu's row or button this narrow shows its icon alone, its words in its tip (and for a screen reader).
pub fn compact(width: f32) -> bool {
    width < 100.0
}

/// A row of the side menu: icon, label, and a count on the right; in the compact menu the icon alone, a count
/// a dot over it. The light behind the chosen row is painted by the menu itself (`nav_light`), so it can slide from
/// row to row.
pub fn nav_item(ui: &mut egui::Ui, selected: bool, icon: Icon, label: &str, badge: Option<(String, Color32)>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let name = || badge.as_ref().map_or_else(|| label.to_string(), |(n, _)| t!("ui-tab-count", label = label, n = n.as_str()));
    tab_info(&resp, name, selected);
    let v = ui.visuals();
    if resp.hovered() && !selected {
        ui.painter().rect_filled(rect, 10.0, v.widgets.hovered.weak_bg_fill.gamma_multiply(0.7));
    }
    let text = v.strong_text_color();
    let mark = if selected { *GREEN } else { soft(v.text_color(), 0.8) };
    let narrow = compact(rect.width());
    let spot = Rect::from_center_size(if narrow { rect.center() } else { rect.left_center() + vec2(21.0, 0.0) }, vec2(19.0, 19.0));
    // Playful: the icon of a row picked with the pointer hops 2 points. Not with the keyboard: Tab and Enter go through
    // the menu too often for it.
    let jump = resp.id.with("hop");
    if resp.clicked_by(egui::PointerButton::Primary) {
        kick(ui.ctx(), jump);
    }
    let hopped = kicked(ui.ctx(), jump, play(RISE)).map_or(0.0, |k| 2.0 * (k * std::f32::consts::PI).sin());
    crate::ui::icons::paint(ui.painter(), spot.translate(vec2(0.0, -hopped)), icon, mark);
    if !narrow {
        ui.painter().text(rect.left_center() + vec2(42.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(16.5), text);
    }
    // Playful: a count that changed hops up and rolls to its new number (a reader hears the new one at once).
    let key = resp.id.with("count");
    let count = badge.as_ref().map(|(n, _)| n.clone());
    if let Some(Some(was)) = changed(ui.ctx(), key, &count) {
        ui.ctx().data_mut(|d| d.insert_temp(key.with("old"), was));
        kick(ui.ctx(), key);
    }
    let hop = kicked(ui.ctx(), key, play(POP));
    let up = vec2(0.0, hop.map_or(0.0, |k| 2.0 * (k * std::f32::consts::PI).sin()));
    match &badge {
        Some((count, color)) if !narrow => {
            let at = rect.right_center() - vec2(8.0, 0.0) - up;
            match hop.zip(ui.ctx().data(|d| d.get_temp::<String>(key.with("old")))) {
                Some((k, old)) => {
                    let pill = pill_at(ui, at, count, for_white(*color), Color32::TRANSPARENT);
                    roll(ui.painter(), pill, Align2::CENTER_CENTER, &old, count, k, &FontId::proportional(12.5), Color32::WHITE);
                }
                None => _ = pill_at(ui, at, count, for_white(*color), Color32::WHITE),
            }
        }
        &Some((_, color)) => {
            let at = spot.right_top() + vec2(1.0, 1.0) - up;
            ui.painter().circle(at, 4.5, color, egui::Stroke::new(2.0, side_fill(ui)));
        }
        None => {}
    }
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if narrow { resp.tip(name()) } else { resp }
}

/// A small grey caption above a group of rows in a window.
pub fn nav_caption(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).small().weak().strong());
}

/// The light behind the chosen menu row, painted into `slot` (reserved before the rows, so it is under them).
/// It slides to a newly chosen row (stretching on its way, playful: `slide`). `top` is where the rows begin, so
/// scrolling does not make it slide.
pub fn nav_light(ui: &egui::Ui, slot: egui::layers::ShapeIdx, top: f32, row: Option<Rect>) {
    let Some(row) = row else { return };
    let y = slide(ui.ctx(), egui::Id::unique("nav-light"), egui::Rangef::new(row.top() - top, row.bottom() - top), light_secs());
    let fill = chosen_fill(ui.visuals());
    let rect = Rect::from_x_y_ranges(row.x_range(), egui::Rangef::new(top + y.min, top + y.max));
    ui.painter().set(slot, egui::Shape::rect_filled(rect, 10.0, fill));
}

/// How long the light under a chosen tab or menu row takes to get to a new one: a little longer when it stretches.
fn light_secs() -> f32 {
    if playful() { SPRING } else { 0.22 }
}

/// Whether to show everything at once, with no motion: as the system asks (Windows' "Animation effects" off, macOS'
/// "Reduce motion"…), unless picked otherwise in «Специальные возможности» (`access`).
pub fn calm() -> bool {
    CALM.load(std::sync::atomic::Ordering::Relaxed)
}

/// How long a motion that explains a change lasts (a page coming in, a light sliding to the choice): `secs`, or
/// nothing when there is to be no motion (`calm`). The playful touches ask `play`.
pub fn anim(secs: f32) -> f32 {
    motion::lasts(secs, calm(), None)
}

/// When the thing kept under `id` last became `key` (a page, a screen), in the window's seconds: now, if it
/// just did.
pub fn since<K: Clone + PartialEq + Send + Sync + 'static>(ctx: &egui::Context, id: egui::Id, key: K) -> f64 {
    let now = ctx.input(|i| i.time);
    match ctx.data(|d| d.get_temp::<(K, f64)>(id)) {
        Some((k, since)) if k == key => since,
        _ => {
            ctx.data_mut(|d| d.insert_temp(id, (key, now)));
            now
        }
    }
}

/// At most `n` letters: a longer text is cut, and "…" says so.
pub fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n { s.chars().take(n.saturating_sub(1)).chain(['…']).collect() } else { s.to_string() }
}

/// Between two colours: `t` = 0 is `a`, 1 is `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// A colour that glides to a new one over `secs` when it changes, instead of jumping (the state at the top of
/// the first page going from orange to green).
pub fn glide(ctx: &egui::Context, id: egui::Id, target: impl Into<Color32>, secs: f32) -> Color32 {
    let target = target.into();
    let now = ctx.input(|i| i.time);
    let secs = anim(secs);
    let at = |from: Color32, to: Color32, since: f64| if secs <= 0.0 { to } else { mix(from, to, ease((now - since) as f32 / secs)) };
    let (from, to, since) = match ctx.data(|d| d.get_temp::<(Color32, Color32, f64)>(id)) {
        Some((from, to, since)) if to == target => (from, to, since),
        Some((from, to, since)) => (at(from, to, since), target, now),
        None => (target, target, now),
    };
    ctx.data_mut(|d| d.insert_temp(id, (from, to, since)));
    if now - since < secs as f64 {
        ctx.request_repaint();
    }
    at(from, to, since)
}

/// A row of choices in one rounded box, each with an icon and a count; the light under the chosen one slides
/// when the choice changes. The response is marked changed on a new choice. The last number is how many of them have an
/// update: a blue mark after the count, none for zero. In a narrow window that mark goes first (a blue dot by the icon
/// stands for it), then the counts, then the names (what goes is said on hover), so the row is never wider than the page.
pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, id: &str, items: &[(T, Icon, String, usize, usize)], current: &mut T) -> egui::Response {
    let (font, small) = (FontId::proportional(15.5), FontId::proportional(12.5));
    let width = |text: String, f: &FontId| ui.painter().layout_no_wrap(text, f.clone(), Color32::WHITE).size().x;
    let mark = |ups: usize| if ups > 0 { 20.0 + width(ups.to_string(), &small) + 8.0 } else { 0.0 };
    let cells: Vec<(f32, f32, f32)> = items.iter().map(|(_, _, l, n, ups)| (width(l.clone(), &font), width(n.to_string(), &small), mark(*ups))).collect();
    // padding, icon, then (gap, label), (gap, count) and (gap, updates) while they fit, padding
    let cell = |(t, c, u): (f32, f32, f32), parts: u8| {
        let part = |n: u8, wide: f32| if parts >= n { wide } else { 0.0 };
        14.0 + 18.0 + part(1, 8.0 + t) + part(2, 8.0 + c + 12.0) + part(3, if u > 0.0 { 6.0 + u } else { 0.0 }) + 14.0
    };
    let total = |parts: u8| cells.iter().map(|&c| cell(c, parts)).sum::<f32>() + 8.0;
    let parts = (0..=3).rev().find(|&p| total(p) <= ui.available_width()).unwrap_or(0);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(total(parts), 46.0), Sense::hover());
    let v = ui.visuals().clone();
    ui.painter().rect_filled(rect, 12.0, v.extreme_bg_color);
    let slot = ui.painter().add(egui::Shape::Noop);
    let mut x = rect.left() + 4.0;
    let mut light = None;
    for (k, ((value, icon, label, n, ups), c)) in items.iter().zip(&cells).enumerate() {
        let r = Rect::from_min_size(egui::pos2(x, rect.top() + 4.0), vec2(cell(*c, parts), 38.0));
        x += r.width();
        let hit = ui.interact(r, egui::Id::unique((id, k)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if hit.clicked() && *current != *value {
            *current = *value;
            resp.mark_changed();
        }
        let chosen = *current == *value;
        let said = || if *ups > 0 { t!("ui-tab-ups", label = label.as_str(), n = *n, ups = *ups) } else { t!("ui-tab-count", label = label.as_str(), n = *n) };
        tab_info(&hit, said, chosen);
        let hit = if *ups > 0 { hit.tip(said()) } else if parts == 0 { hit.tip(label) } else { hit };
        if chosen {
            light = Some(r);
        } else if hit.hovered() {
            ui.painter().rect_filled(r, 9.0, v.widgets.hovered.weak_bg_fill.gamma_multiply(0.5));
        }
        let color = if chosen { v.strong_text_color() } else { v.text_color() };
        let mark = Rect::from_center_size(r.left_center() + vec2(14.0 + 9.0, 0.0), vec2(18.0, 18.0));
        crate::ui::icons::paint(ui.painter(), mark, *icon, if chosen { *GREEN } else { v.text_color().gamma_multiply(0.8) });
        if *ups > 0 && parts < 3 {
            let at = mark.right_top() + vec2(1.0, 0.0);
            ui.painter().circle_filled(at, 6.0, if chosen { v.widgets.inactive.weak_bg_fill } else { v.extreme_bg_color });
            ui.painter().circle_filled(at, 4.0, *BLUE);
        }
        if parts == 0 {
            continue;
        }
        let text_left = r.left() + 14.0 + 18.0 + 8.0;
        ui.painter().text(egui::pos2(text_left, r.center().y), Align2::LEFT_CENTER, label, font.clone(), color);
        if parts == 1 {
            continue;
        }
        let (fill, fg) = if chosen { (ACCENT.gamma_multiply(0.3), *GREEN) } else { (v.widgets.inactive.weak_bg_fill, v.text_color()) };
        let pill = Rect::from_min_size(egui::pos2(text_left + c.0 + 8.0, r.center().y - 10.0), vec2(c.1 + 12.0, 20.0));
        ui.painter().rect_filled(pill, 10.0, fill);
        // The chosen one lies on the light under it.
        let under = if chosen { v.widgets.inactive.weak_bg_fill } else { tint_on(&v, Color32::TRANSPARENT) };
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, n.to_string(), small.clone(), ink_on(fg, under.blend(fill)));
        if *ups > 0 && parts > 2 {
            let up = Rect::from_min_size(egui::pos2(pill.right() + 6.0, pill.top()), vec2(c.2, 20.0));
            let tint = BLUE.gamma_multiply(0.18);
            let ink = ink_on(*BLUE, under.blend(tint));
            ui.painter().rect_filled(up, 10.0, tint);
            crate::ui::icons::paint(ui.painter(), Rect::from_center_size(up.left_center() + vec2(12.0, 0.0), vec2(12.0, 12.0)), Icon::Up, ink);
            ui.painter().text(up.left_center() + vec2(20.0, 0.0), Align2::LEFT_CENTER, ups.to_string(), small.clone(), ink);
        }
    }
    if let Some(r) = light {
        let ctx = ui.ctx();
        let x = slide(ctx, egui::Id::unique((id, "light")), egui::Rangef::new(r.left() - rect.left(), r.right() - rect.left()), light_secs());
        let shown = Rect::from_x_y_ranges(egui::Rangef::new(rect.left() + x.min, rect.left() + x.max), r.y_range());
        // Edged in green, as a chosen chip is: the light alone is 1.3–1.4 : 1 to the box.
        let light = egui::epaint::RectShape::new(shown, 9.0, v.widgets.inactive.weak_bg_fill, egui::Stroke::new(1.0, *GREEN), egui::StrokeKind::Inside);
        ui.painter().set(slot, light);
    }
    resp
}

/// Tells a screen reader that a hand-drawn widget is a tab, its name, and whether it is the one shown. Chosen, not
/// "pressed": `WidgetInfo::selected` would make it a toggle.
fn tab_info(resp: &egui::Response, name: impl Fn() -> String, chosen: bool) {
    resp.widget_info(|| WidgetInfo::labeled(accesskit::Role::Tab, resp.enabled(), name()));
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_selected(chosen));
}

/// Whether a screen reader (or another program that reads the window) listens: egui makes the tree of widgets only then.
pub fn reader(ui: &egui::Ui) -> bool {
    ui.ctx().accesskit_node_builder(ui.unique_id(), |_| ()).is_some()
}

pub fn choice_name(resp: &egui::Response, group: &str, choice: &str) {
    name_for_reader(resp, || t!("common-pick", group = group, choice = choice));
}

/// Names a widget for a screen reader where its own words do not say what it is for: a tick box without words, a
/// row, a button that is the same in every row. Worked out only while a reader listens.
pub fn name_for_reader(resp: &egui::Response, name: impl FnOnce() -> String) {
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_label(name()));
}

/// The same for one of a row of buttons with the same words («Подробнее», a folder's icon), a line each: a screen reader
/// goes from button to button, so each says whose it is.
pub fn whose_for_reader(resp: &egui::Response, words: &str, whose: &str) {
    name_for_reader(resp, || format!("{words} · {whose}"));
}

fn switch_track(dark: bool, high: bool, t: f32) -> Color32 {
    let off = if dark { Color32::from_gray(74) } else { Color32::from_gray(140) };
    deepen(mix(off, ACCENT, t), if high { 7.2 } else { 3.1 })
}

/// An on/off switch whose knob slides, `name` being what it switches (a reader says it with "on" or "off").
/// Returns the click; the caller does the switching.
pub fn switch(ui: &mut egui::Ui, on: bool, enabled: bool, name: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 22.0), if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::selected(accesskit::Role::Switch, enabled, on, name));
    let springy = playful();
    let t = ui.ctx().animate_bool_with_time(resp.id, on, anim(if springy { SPRING } else { 0.18 }));
    let fill = switch_track(ui.visuals().dark_mode, contrast(), t);
    let fill = if enabled { fill } else { fill.gamma_multiply(0.5) };
    ui.painter().rect_filled(rect, 11.0, fill);
    if contrast() {
        // Off, its grey track is barely apart from a card: edged like the fields, 7 : 1.
        ui.painter().rect_stroke(rect, 11.0, ui.visuals().widgets.inactive.bg_stroke, egui::StrokeKind::Inside);
    }
    // Playful: the knob runs a little past its end and settles back (a spring), stretches on its way, and widens
    // while the switch is held down, as under a finger. Kept inside the track.
    let k = if !springy { t } else if on { spring(t) } else { 1.0 - spring(1.0 - t) };
    let held = ui.ctx().animate_bool_with_time(resp.id.with("held"), resp.is_pointer_button_down_on(), play(0.1));
    let stretch = if springy { 28.0 * t * (1.0 - t) + 4.0 * held } else { 0.0 };
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, k).clamp(rect.left() + 10.0 + stretch / 2.0, rect.right() - 10.0 - stretch / 2.0);
    let knob = Rect::from_center_size(egui::pos2(x, rect.center().y), vec2(16.0 + stretch, 16.0));
    ui.painter().rect_filled(knob, 8.0, Color32::WHITE);
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

/// A tick box with its words, as egui's own (`ui.checkbox`): the same look, and a screen reader hears a check box,
/// its words and whether it is ticked; Tab, Space and Enter work as there. Playful, its tick draws itself and the box
/// gives a little as it is ticked (`TAP`); egui draws its tick at once, with no way to step in.
pub fn tick<'a>(ui: &mut egui::Ui, on: &mut bool, text: impl egui::IntoAtoms<'a>) -> egui::Response {
    use egui::NumExt as _;
    // The style egui gives its own tick box (the theme's colours for the state it is in), so both look alike.
    let id = ui.next_auto_id();
    let egui::widget_style::CheckboxStyle { atom_layout, check_size, checkbox_frame, checkbox_size, check_stroke } = ui.widget_style(id, &egui::class::Classes::default());
    let min_size = atom_layout.min_size.at_least(vec2(0.0, checkbox_size));
    let place = egui::IdSalt::new("tick-box");
    let mut atoms = text.into_atoms();
    atoms.push_left(egui::Atom::custom(place, vec2(checkbox_size, checkbox_size.at_least(min_size.y))));
    let words = atoms.text().map(String::from);
    let mut laid = atom_layout.apply(egui::WidgetAtom::new(atoms).sense(Sense::click())).min_size(min_size).allocate(ui);
    if laid.response.clicked() {
        *on = !*on;
        laid.response.mark_changed();
    }
    let ticked = *on;
    laid.response.widget_info(|| WidgetInfo::selected(accesskit::Role::CheckBox, ui.is_enabled(), ticked, words.as_deref().unwrap_or("")));
    if !ui.is_rect_visible(laid.response.rect) {
        return laid.response;
    }
    let shown = laid.paint(ui);
    let Some(rect) = shown.rect(place) else { return shown.response };
    let t = ui.ctx().animate_bool_with_time(shown.response.id.with("tick"), ticked, play(TAP));
    let square = Rect::from_center_size(egui::pos2(rect.left() + checkbox_size * 0.5, rect.center().y), vec2(checkbox_size, checkbox_size));
    // Half way the box is a point bigger: it gives, as a pressed key. 0 when still.
    let give = (t * std::f32::consts::PI).sin();
    let frame = square.expand(checkbox_frame.inner_margin.left as f32 + give);
    ui.painter().add(egui::epaint::RectShape::new(frame, checkbox_frame.corner_radius, checkbox_frame.fill, checkbox_frame.stroke, egui::StrokeKind::Inside));
    let mark = Rect::from_center_size(square.center(), vec2(check_size, check_size));
    along(ui.painter(), &[mark.left_center(), mark.center_bottom(), mark.right_top()], t, check_stroke);
    shown.response
}

/// A tick box painted in a line of a list that takes the click itself (the blocks to find in the world's search): as
/// `tick` draws it (egui's look for a tick box), still; `hovered` while the pointer is on it.
pub fn tick_box(ui: &egui::Ui, center: egui::Pos2, on: bool, hovered: bool) {
    let v = if hovered { &ui.visuals().widgets.hovered } else { &ui.visuals().widgets.inactive };
    let side = ui.spacing().icon_width;
    let square = Rect::from_center_size(center, vec2(side, side));
    let corner = v.corner_radius.at_most((0.3 * side).round() as u8);
    ui.painter().add(egui::epaint::RectShape::new(square, corner, v.bg_fill, v.bg_stroke, egui::StrokeKind::Inside));
    if on {
        let mark = Rect::from_center_size(center, egui::Vec2::splat(ui.spacing().icon_width_inner));
        along(ui.painter(), &[mark.left_center(), mark.center_bottom(), mark.right_top()], 1.0, v.fg_stroke);
    }
}

/// A slider that stays the same widget while rows come or go above it. egui numbers a slider by the widgets drawn
/// before it in its `Ui`, so a row that came in while it was dragged (the trim's own way «Свой», the bar that saves
/// settings) made it another widget, and the drag stopped. `salt` tells it from the other sliders of its `Ui`.
pub fn slider(ui: &mut egui::Ui, salt: impl egui::AsIdSalt, slider: egui::Slider<'_>) -> egui::Response {
    let id = ui.make_persistent_id(salt);
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| ui.add(slider)).inner
}

/// A choice in a row of rounded chips ("Все", "С обновлениями"…).
pub fn chip(ui: &mut egui::Ui, picked: bool, text: &str) -> egui::Response {
    chip_icon(ui, picked, None, text)
}

/// A choice in a row of rounded chips, with an icon in front. The picked one is tinted green and edged in green,
/// 4 : 1 and more to the page: a grey fill alone (1.2–1.3 : 1) looked like the others, and a search seemed to find
/// nothing when it looked only among the updates.
pub fn chip_icon(ui: &mut egui::Ui, picked: bool, icon: Option<Icon>, text: impl Into<egui::WidgetText>) -> egui::Response {
    // Playful: a chip just picked has its frame snap on from a little bigger.
    let snapping = snap(ui.ctx(), ui.next_auto_id(), picked);
    let v = ui.visuals();
    let (fill, line) = if picked { (chosen_fill(v), *GREEN) } else { (Color32::TRANSPARENT, v.widgets.inactive.bg_stroke.color) };
    let mark = if picked { *GREEN } else { v.text_color() };
    let b = match icon {
        Some(i) => Button::new((egui::Atom::paint(vec2(16.0, 16.0), move |ui, args| crate::ui::icons::paint(ui.painter(), args.rect, i, mark)), text)),
        None => Button::new(text),
    };
    let edge = egui::Stroke::new(1.0, line);
    let resp = ui.add(b.fill(fill).stroke(if snapping.is_some() { egui::Stroke::NONE } else { edge }).corner_radius(16.0).min_size(vec2(0.0, 34.0)));
    if let Some(s) = snapping {
        let hovered = if resp.hovered() { ui.visuals().widgets.hovered.expansion } else { 0.0 };
        ui.painter().rect_stroke(resp.rect.expand(hovered + s), 16.0, edge, egui::StrokeKind::Inside);
    }
    if resp.clicked() {
        kick(ui.ctx(), resp.id);
    }
    // The green says which is picked; a reader hears it as a pressed button.
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_toggled(if picked { accesskit::Toggled::True } else { accesskit::Toggled::False }));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A soft coloured button for an action that is welcome but not urgent ("Обновить" in a list).
pub fn soft_button(ui: &mut egui::Ui, enabled: bool, icon: Option<Icon>, text: &str, color: impl Into<Color32>) -> egui::Response {
    let color = color.into();
    let fill = color.gamma_multiply(0.18);
    let text = RichText::new(text).color(tint_ink(ui.visuals(), color, fill));
    let b = match icon {
        Some(i) => Button::new((crate::ui::icons::atom(i, 15.0), text)),
        None => Button::new(text),
    };
    ui.add_enabled(enabled, b.fill(fill).stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.45))))
}

/// The words of `color` on its own tint `fill`: lighter than the colour on the dark page, deeper on the light one, and
/// more where that is not enough (`ink_on`).
fn tint_ink(v: &egui::Visuals, color: Color32, fill: Color32) -> Color32 {
    ink_over(v, if v.dark_mode { mix(color, Color32::WHITE, 0.35) } else { mix(color, Color32::BLACK, 0.3) }, fill)
}

/// A bar of work going on, `part` full, with words on it: white on its deep green, the theme's own past it.
pub fn progress(ui: &mut egui::Ui, part: f32, words: &str) -> egui::Response {
    let resp = ui.add(egui::ProgressBar::new(part).fill(for_white(ACCENT)));
    name_for_reader(&resp, || words.to_string());
    let (r, v) = (resp.rect, ui.visuals());
    let edge = r.left() + (r.width() * part.clamp(0.0, 1.0)).max(r.height()); // as egui draws it: round at the least
    let galley = ui.painter().layout_no_wrap(words.to_string(), egui::TextStyle::Button.resolve(ui.style()), Color32::PLACEHOLDER);
    let at = r.left_center() + vec2(ui.spacing().item_spacing.x, -galley.size().y / 2.0);
    for (part, color) in [(r.with_max_x(edge), Color32::WHITE), (r.with_min_x(edge), v.text_color())] {
        ui.painter().with_clip_rect(part.intersect(ui.clip_rect())).galley(at, galley.clone(), color);
    }
    resp
}

/// A heading inside a window or a card, with its icon: the icon says what it is even in a language one cannot read.
pub fn section(ui: &mut egui::Ui, icon: Icon, title: &str) {
    ui.horizontal(|ui| {
        crate::ui::icons::show(ui, icon, 20.0, GREEN);
        let words = ui.label(RichText::new(title).strong().size(16.5));
        as_heading(&words, 2);
    });
}

/// A card of a page of settings («Специальные возможности», «Настройки»): its heading with an icon, a line about
/// it, then what `add` puts (choices, buttons).
pub fn section_card(ui: &mut egui::Ui, icon: Icon, title: &str, about: &str, add: impl FnOnce(&mut egui::Ui)) {
    card(ui, |ui| {
        section(ui, icon, title);
        if !about.is_empty() {
            hint(ui, about);
        }
        ui.add_space(6.0);
        add(ui);
    });
    ui.add_space(6.0);
}

/// A small grey caption above a group on a page.
pub fn caption(ui: &mut egui::Ui, text: &str) {
    let words = ui.label(RichText::new(text).size(14.5).weak().strong());
    as_heading(&words, 2);
}

/// Tells a screen reader that the words of `resp` head what follows (`level` 1: a page, 2: a part of it), so it can
/// jump from heading to heading (NVDA's H). egui gives words as a label's value; a heading says them as its name.
pub fn as_heading(resp: &egui::Response, level: usize) {
    resp.ctx.accesskit_node_builder(resp.id, |n| {
        n.set_role(accesskit::Role::Heading);
        n.set_level(level);
        if let Some(words) = n.value().map(str::to_owned) {
            n.clear_value();
            n.set_label(words);
        }
    });
}

/// An icon in a softly tinted green square, as the places of «Ещё» and the heads of the pages behind it have it.
/// `glow` (0..1) tints it deeper, under the pointer.
pub fn tinted_icon(p: &egui::Painter, rect: Rect, icon: Icon, glow: f32) {
    p.rect_filled(rect, rect.width() * 0.26, ACCENT.gamma_multiply(0.22 + 0.14 * glow));
    icons::paint(p, rect.shrink(rect.width() * 0.23), icon, GREEN);
}

/// How many columns of at least `min` points (with `gap` between) fit `width`, at most `most`; at least one.
pub fn columns(width: f32, gap: f32, min: f32, most: usize) -> usize {
    (1..=most.max(1)).rev().find(|&n| (width - (n - 1) as f32 * gap) / n as f32 >= min).unwrap_or(1)
}

/// The widest a page of rows and buttons gets: further apart, a button stands far from what it is for. Microsoft
/// keeps settings pages to ~1000–1100 px.
pub const PAGE_MAX: f32 = 1000.0;

/// The widest «Моя игра» and «Мои моды» get: wider than `PAGE_MAX`, for the worlds in a row and the rows of the lists,
/// but not a whole wide window, where «Убрать» was a screen away from its problem.
pub const HOME_MAX: f32 = 1200.0;

/// Keeps what follows at most `width` wide, never wider than the room there is: egui's `set_max_width` alone widens a
/// narrow page, and its right side was cut off.
pub fn page_width(ui: &mut egui::Ui, width: f32) {
    let room = ui.available_width();
    ui.set_max_width(room.min(width));
}

/// How far from the window's edge a page's scroll bar is drawn: in the middle of the margin.
const BAR_EDGE: f32 = 10.0;

/// What scrolls on a page: as wide as the page, its bar in the page's right margin, at the window's edge however narrow
/// the page is kept (`page_width`). The bar lay over the right edge of the cards. The page keeps its width with a bar or
/// without one, so nothing moves as the bar comes.
/// `key` is the page's own: it is where it was left when one comes back to it, and another page (another mod's) begins
/// at its top. The pages had one place for all of them: egui names what scrolls by where it stands, and they all stand
/// in the same panel.
pub fn page_scroll<R>(ui: &mut egui::Ui, key: impl std::hash::Hash + std::fmt::Debug, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::scroll_area::ScrollAreaOutput<R> {
    let page = ui.available_rect_before_wrap();
    let wide = page.with_max_x(page.right().max(ui.clip_rect().right() - BAR_EDGE));
    let id = egui::Id::unique(("page", key));
    let id = if ui.is_enabled() { id } else { id.with("preview") };
    let mut area = ui.new_child(egui::UiBuilder::new().scope_id(id).max_rect(wide));
    let out = egui::ScrollArea::vertical().auto_shrink(false).roomy(&mut area, |ui| {
        ui.set_max_width(page.width());
        add(ui)
    });
    ui.advance_cursor_after_rect(page);
    out
}

/// At the end of a page with something that scrolls sideways on it (a mod's pictures): brings what Tab has just reached
/// there into sight. `FocusRing` does it everywhere else, but egui scrolls only the innermost of two, here sideways.
pub fn show_focus(ui: &egui::Ui) {
    let Some(r) = ui.memory(|m| m.focused()).and_then(|id| ui.ctx().read_response(id)) else { return };
    let here = r.layer_id == ui.layer_id() && ui.min_rect().contains(r.rect.center());
    if here && r.gained_focus() && keyboard_used(ui.ctx()) && !r.interact_rect.contains_rect(r.rect) {
        ui.scroll_to_rect(r.rect, None);
    }
}

/// «← Назад» of a page one went into. Alt+← and the mouse's back button do the same, as in Windows' own apps, unless
/// a window is open over the page or a text field has the keys; while a list is open (the languages under the globe,
/// a drop-down) they only close it. One step back a frame, however many «Назад» are drawn in it: the mouse's button
/// is not consumed as a key is. The page's `name` tells pages apart: one just shown puts the keyboard's focus here
/// (when the keyboard is in use, or a screen reader listens), so Tab goes on from the page's top and a reader hears
/// that the page changed.
pub fn back_button(ui: &mut egui::Ui, name: &str) -> bool {
    let id = egui::Id::unique(("page-back", name));
    let button = Button::new((icons::atom(Icon::Left, 15.0), t!("common-back"))).min_size(vec2(0.0, 32.0));
    let resp = ui.push_id(id, |ui| ui.add(button)).inner.tip(t!("ui-back-keys"));
    let ctx = ui.ctx().clone();
    let pass = ctx.cumulative_pass_nr();
    let last = ctx.data(|d| d.get_temp::<u64>(id));
    ctx.data_mut(|d| d.insert_temp(id, pass));
    if last.is_none_or(|l| l + 1 < pass) && (keyboard_used(&ctx) || reader(ui)) {
        resp.request_focus();
    }
    let free = ctx.memory(|m| m.top_modal_layer()).is_none() && !ctx.text_edit_focused();
    let keys = free && ctx.input_mut(|i| i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowLeft) || i.pointer.button_pressed(egui::PointerButton::Extra1));
    if !(resp.clicked() || keys) {
        return false;
    }
    let (taken, frame) = (egui::Id::unique("page-back-taken"), ctx.cumulative_frame_nr());
    if ctx.data(|d| d.get_temp::<u64>(taken)) == Some(frame) {
        return false;
    }
    ctx.data_mut(|d| d.insert_temp(taken, frame));
    if keys && egui::Popup::is_any_open(&ctx) {
        egui::Popup::close_all(&ctx);
        return false;
    }
    true
}

/// The head of a page one goes into from another (the pages behind «Ещё»): «← Назад», then the page's icon in a
/// tinted square beside its title (a heading for a screen reader) and a line about it. True on «Назад» (or its keys).
pub fn sub_page_head(ui: &mut egui::Ui, icon: Icon, title: &str, about: &str) -> bool {
    let back = back_button(ui, title);
    ui.add_space(10.0);
    ui.horizontal_top(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
        tinted_icon(ui.painter(), r, icon, 0.0);
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let words = ui.add(egui::Label::new(RichText::new(title).size(26.0).strong()).wrap());
            as_heading(&words, 1);
            if !about.is_empty() {
                hint(ui, about);
            }
        });
    });
    ui.add_space(10.0);
    back
}

/// The project's picture; while it loads, or when there is none, a coloured square with the first letter.
pub fn icon(ui: &mut egui::Ui, url: &str, name: &str, size: f32) -> egui::Response {
    // A picture that comes while its letter shows comes in over the letter (0.15 s): that explains where it went.
    const LOADING: f64 = -1.0; // the letter shows while the picture loads; else when the picture came, in the window's seconds
    let key = egui::Id::unique(("icon-came", url));
    let came = ui.ctx().data(|d| d.get_temp::<f64>(key));
    if !url.is_empty() && let Some((texture, uv)) = crate::ui::images::icon(ui.ctx(), url) {
        let image = egui::Image::from_texture(egui::load::SizedTexture::new(texture, vec2(size, size))).uv(uv).corner_radius(size * 0.22);
        let (now, secs) = (ui.input(|i| i.time), anim(0.15) as f64);
        let shown = match came {
            Some(LOADING) if secs > 0.0 => {
                ui.ctx().data_mut(|d| d.insert_temp(key, now));
                Some(0.0)
            }
            Some(at) if at >= 0.0 && now - at < secs => Some(((now - at) / secs) as f32),
            Some(_) => {
                ui.ctx().data_mut(|d| d.remove::<f64>(key));
                None
            }
            None => None,
        };
        let resp = match shown {
            Some(k) => {
                let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
                letter(ui.painter(), rect, name);
                image.tint(Color32::WHITE.gamma_multiply(k)).paint_at(ui, rect);
                ui.ctx().request_repaint();
                resp
            }
            None => ui.add(image),
        };
        // Not read out: the name is always beside it, and a hundred "picture"s in a list say nothing.
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_hidden());
        return resp;
    }
    if !url.is_empty() && came.is_none() {
        ui.ctx().data_mut(|d| d.insert_temp(key, LOADING));
    }
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    letter(ui.painter(), rect, name);
    resp
}

/// A coloured square with the first letter of `name`: a picture's place while it loads, or when there is none.
fn letter(p: &egui::Painter, rect: Rect, name: &str) {
    let size = rect.width();
    p.rect_filled(rect, size * 0.22, letter_color(name));
    p.text(rect.center(), Align2::CENTER_CENTER, first_letter(name), FontId::proportional(size * 0.5), Color32::WHITE);
}

/// The colour a project's letter stands on while it has no picture, picked by its name (the map's badges have it too).
pub fn letter_color(name: &str) -> Color32 {
    let hash = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let hue = [(84, 110, 220), (40, 160, 120), (200, 110, 60), (150, 90, 200), (60, 140, 200), (190, 80, 120)];
    let (r, g, b) = hue[hash as usize % hue.len()];
    Color32::from_rgb(r, g, b)
}

/// The letter shown for a project with no picture: the first letter or digit of its name.
pub fn first_letter(name: &str) -> char {
    name.chars().find(|c| c.is_alphanumeric()).map_or('?', |c| c.to_uppercase().next().unwrap_or(c))
}

/// A mod in a list of what goes in: its picture, its name with its version, what it does.
#[derive(Clone, Debug, Default)]
pub struct Face {
    pub icon: String,    // its picture's address ("" for the first letter)
    pub title: String,
    pub version: String, // small, beside the name ("" for none)
    pub job: String,     // what it does, in the window's words
    pub letter: String,  // the name its letter is drawn from when it has no picture ("": `title`)
}

/// A mod's look (`model::Look`) as `mod_face` draws it.
pub fn face_of(l: &crate::game::model::Look) -> Face {
    Face { icon: l.icon.clone(), title: l.name.clone(), version: l.version.clone(), job: l.about.clone(), letter: l.letter.clone() }
}

/// A mod as the lists of what goes in show it («Подобрать моды», «Игра тормозит?», the question before): the
/// picture, the name and version, what it does under them; `more` adds lines under that. The picture is asked for
/// only once its place is on screen.
pub fn mod_face(ui: &mut egui::Ui, f: &Face, size: f32, more: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_top(|ui| {
        if ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size))) {
            icon(ui, &f.icon, if f.letter.is_empty() { &f.title } else { &f.letter }, size);
        } else {
            ui.add_space(size);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(&f.title).strong()).selectable(false));
                if !f.version.is_empty() {
                    ui.add(egui::Label::new(RichText::new(&f.version).small().weak()).selectable(false));
                }
            });
            if !f.job.is_empty() {
                ui.add(egui::Label::new(RichText::new(&f.job).weak()).wrap().selectable(false));
            }
            more(ui);
        });
    });
}

/// A failure, said for a person (`words`), with «Повторить» when it can be tried again (`retry`; true when pressed),
/// and what came from the network or the system as it was (`raw`) folded under «Подробности», to read or copy: it is
/// what one searches the internet for.
pub fn failure(ui: &mut egui::Ui, words: &str, raw: &str, retry: bool) -> bool {
    let mut again = false;
    ui.horizontal_top(|ui| {
        icons::show(ui, Icon::Alert, 16.0, *ORANGE);
        ui.add(egui::Label::new(RichText::new(words).color(ORANGE)).wrap());
    });
    if retry {
        again = ui.button((icons::atom(Icon::Refresh, 14.0), t!("ui-retry").as_str())).clicked();
    }
    details(ui, words, raw);
    again
}

/// The error as it came (to search for it, or send it), folded under «Подробности», with «Скопировать»; nothing when
/// `words` say it whole already.
pub fn details(ui: &mut egui::Ui, words: &str, raw: &str) {
    if !raw.is_empty() && !words.contains(raw) {
        egui::CollapsingHeader::new(RichText::new(t!("ui-details")).small().weak()).id_salt(("failure", raw)).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(raw).small()).wrap());
            if crate::ui::small_button(ui, t!("ui-copy")).clicked() {
                ui.ctx().copy_text(raw.to_string());
            }
        });
    }
}

pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(10.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    ui.add_space(4.0);
}

/// A full-width box softly tinted with `color` and outlined in it: one look for the cards that ask for attention
/// (a problem and its button, keys in each other's way, a note on a mod).
pub fn tinted(ui: &mut egui::Ui, color: impl Into<Color32>, add: impl FnOnce(&mut egui::Ui)) {
    let color = color.into();
    let frame = egui::Frame::new().fill(color.gamma_multiply(0.07)).stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.25)));
    frame.corner_radius(14.0).inner_margin(egui::Margin::symmetric(16, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// Slows down towards the end: 0..1 -> 0..1.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// A card to pick: icon, number, what it counts and a grey line under it. The picked one is outlined.
pub fn pick_card(ui: &mut egui::Ui, icon: Icon, n: usize, label: &str, sub: &str, color: impl Into<Color32>, picked: bool) -> egui::Response {
    let color = color.into();
    let dark = ui.visuals().dark_mode;
    let ink = tint_ink(ui.visuals(), color, color.gamma_multiply(if dark { 0.22 } else { 0.22 * 0.7 }));
    // Not stretched: inside columns egui would spread the words of a wrapped line to the full width.
    // Playful: a card just picked has its frame snap on from a little bigger.
    let key = ui.next_auto_id().with("pick-card");
    let snapping = snap(ui.ctx(), key, picked);
    let resp = ui.scope_builder(egui::UiBuilder::new().sense(Sense::click()).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
        let hovered = ui.response().hovered();
        let k = if picked { 0.22 } else if hovered { 0.15 } else { 0.08 };
        // Paler in the light theme: the full tint there took the grey line under 4.5 : 1.
        let fill = color.gamma_multiply(if dark { k } else { k * 0.7 });
        let stroke = egui::Stroke::new(1.5, if picked && snapping.is_none() { color } else { Color32::TRANSPARENT });
        egui::Frame::new().fill(fill).stroke(stroke).corner_radius(12.0).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::ui::icons::show(ui, icon, 22.0, color);
                ui.add(egui::Label::new(RichText::new(n.to_string()).size(24.0).strong().color(ink)).selectable(false));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(egui::Label::new(RichText::new(label).strong().color(ink)).truncate().selectable(false));
                    ui.add(egui::Label::new(RichText::new(sub).small().weak()).truncate().selectable(false));
                });
            });
        });
    });
    resp.response.widget_info(|| WidgetInfo::selected(accesskit::Role::RadioButton, ui.is_enabled(), picked, format!("{label} {n} {sub}")));
    if let Some(s) = snapping {
        ui.painter().rect_stroke(resp.response.rect.expand(s), 12.0, egui::Stroke::new(1.5, color), egui::StrokeKind::Inside);
    }
    if resp.response.clicked() {
        kick(ui.ctx(), key);
    }
    resp.response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A tinted box with a headline: "all good", "found problems", warnings.
pub fn banner(ui: &mut egui::Ui, color: impl Into<Color32>, title: &str, text: &str) {
    let color = color.into();
    let fill = color.gamma_multiply(0.14);
    let ink = ink_over(ui.visuals(), color, fill);
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.55)))
        .corner_radius(12.0)
        .inner_margin(egui::Margin::symmetric(18, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(20.0).strong().color(ink));
            if !text.is_empty() {
                term::text(ui, text, |r| r);
            }
        });
    ui.add_space(8.0);
}

/// One grey line telling what something is about; its marked words explained (`term`).
pub fn hint(ui: &mut egui::Ui, text: &str) {
    term::text(ui, text, |r| r.weak());
}

/// A page headline with a grey line under it.
/// A window's title, big and bold.
pub fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(22.0).strong());
    ui.add_space(4.0);
}

/// Between a window's edge and what is in it. Roomier than egui's 6 points: the cards inside keep 14–16 from their own
/// edges, the window as much from its.
pub const WINDOW_MARGIN: f32 = 20.0;

/// A window over the page (`egui::Modal`), `width` wide: its title, with an icon in the title's line when given, and
/// then what `body` draws. True when it was closed by Esc or a click outside it: a question takes that as «no».
pub fn dialog(ctx: &egui::Context, id: &str, width: f32, icon: Option<(Icon, Color32)>, text: &str, body: impl FnOnce(&mut egui::Ui)) -> bool {
    popup_dialog(ctx, id, width, icon, text, false, body)
}

/// Version selection and its confirmation replace one another and share a close button.
pub fn dismissible(ctx: &egui::Context, id: &str, width: f32, text: &str, body: impl FnOnce(&mut egui::Ui)) -> bool {
    popup_dialog(ctx, id, width, None, text, true, body)
}

fn popup_dialog(ctx: &egui::Context, id: &str, width: f32, icon: Option<(Icon, Color32)>, text: &str, dismiss: bool, body: impl FnOnce(&mut egui::Ui)) -> bool {
    let mut close = false;
    let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(WINDOW_MARGIN);
    let shown = egui::Modal::new(egui::Id::unique(id))
        .area(modal_area(ctx, id, text))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            risen(ui, frame, |ui| {
                ui.set_width(width);
                match icon {
                    Some((icon, color)) => {
                        ui.horizontal(|ui| {
                            icons::show(ui, icon, 24.0, color);
                            ui.label(RichText::new(text).size(22.0).strong());
                        });
                    }
                    None if dismiss => {
                        egui::Sides::new().shrink_left().show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(text).size(22.0).strong()).wrap());
                        }, |ui| {
                            let b = icon_button(ui, Icon::Close);
                            name_for_reader(&b, || t!("common-close"));
                            close = b.tip(t!("common-close")).clicked();
                        });
                    }
                    None => title(ui, text),
                }
                fit::under_title(ui, WINDOW_MARGIN, body);
            })
        });
    fit::drawn(ctx, shown.response.layer_id, shown.response.rect.height());
    close || shown.should_close()
}

/// A question's window (`frame` around what `add` draws) rising into place as it opens, while egui fades it in: from 6
/// points lower and a little smaller (0.97). Playful; windows do not spring, so it goes straight there. Only the
/// window moves: egui paints the shade over the page in the same layer, and turning the whole layer
/// (`set_transform_layer`) would move the shade too and bare the page's edges. Clicks go where the window will be.
fn risen<R>(ui: &mut egui::Ui, frame: egui::Frame, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (now, secs) = (ui.input(|i| i.time), play(RISE));
    let rising = opened_at(ui.ctx(), ui.layer_id()).map(|at| (now - at) as f32 / secs).filter(|k| secs > 0.0 && *k < 1.0);
    let first = ui.painter().add(egui::Shape::Noop);
    let inner = frame.show(ui, add);
    if let Some(k) = rising {
        let e = ease(k);
        let c = inner.response.rect.center().to_vec2();
        let to = egui::emath::TSTransform::from_translation(c + vec2(0.0, 6.0 * (1.0 - e)))
            * egui::emath::TSTransform::from_scaling(0.97 + 0.03 * e)
            * egui::emath::TSTransform::from_translation(-c);
        ui.ctx().graphics_mut(|g| {
            let list = g.entry(ui.layer_id());
            let last = list.next_idx();
            list.transform_range(first, last, to);
        });
        ui.ctx().request_repaint();
    }
    inner.inner
}

/// The place of a window over the page (`egui::Modal`), named by its title for a screen reader. The keyboard's focus
/// goes into the window as it opens, and back to where it was once it closes (`focus_back`): egui leaves it on the
/// page's button behind the window, where Tab cannot move it, and a screen reader would not know the window is there.
pub fn modal_area(ctx: &egui::Context, id: &str, title: &str) -> egui::Area {
    let area = egui::Modal::default_area(egui::Id::unique(id)).accessible_name(title);
    focus_in(ctx, area.layer());
    area
}

/// A window over the page that is open, for the keyboard's focus.
#[derive(Clone)]
struct Opened {
    layer: egui::LayerId,
    pass: u64,                // the last pass it was drawn in
    back: Option<egui::Id>,   // what had the focus when it opened
    inside: bool,             // the focus was put into it
    at: f64,                  // when it opened, in the window's seconds
}

fn opened_key() -> egui::Id {
    egui::Id::unique("windows-opened")
}

/// When the window over the page in `layer` opened (`modal_area`), in the window's seconds; None for one not open.
fn opened_at(ctx: &egui::Context, layer: egui::LayerId) -> Option<f64> {
    ctx.data(|d| d.get_temp::<Vec<Opened>>(opened_key()))?.iter().find(|o| o.layer == layer).map(|o| o.at)
}

/// Puts the focus on the first thing the window `layer` has, once egui keeps the focus in it (from its second pass:
/// only then is it the top window), and until it is there (a window still loading has nothing to take it). Not when
/// something in it (or over it) has the focus already, as a field or a map asked for.
fn focus_in(ctx: &egui::Context, layer: egui::LayerId) {
    let pass = ctx.cumulative_pass_nr();
    let mut list: Vec<Opened> = ctx.data(|d| d.get_temp(opened_key())).unwrap_or_default();
    let k = list.iter().position(|o| o.layer == layer).unwrap_or_else(|| {
        list.push(Opened { layer, pass, back: ctx.memory(|m| m.focused()), inside: false, at: ctx.input(|i| i.time) });
        list.len() - 1
    });
    list[k].pass = pass;
    if !list[k].inside && ctx.memory(|m| m.top_modal_layer()) == Some(layer) {
        let held = ctx.memory(|m| m.focused()).and_then(|f| ctx.read_response(f)).is_some_and(|r| ctx.memory(|m| m.allows_interaction(r.layer_id)));
        if held {
            list[k].inside = true; // from now on the focus is the player's: a click elsewhere leaves it nowhere
        } else {
            ctx.memory_mut(|m| {
                if let Some(f) = m.focused() {
                    m.surrender_focus(f);
                }
                m.move_focus(egui::FocusDirection::Next);
            });
        }
    }
    ctx.data_mut(|d| d.insert_temp(opened_key(), list));
}

/// Puts the focus of the window being drawn, as it opens, on `button`: the one that leaves all as it is, in a question
/// whose first button loses something. Enter pressed at once does no harm then.
pub fn focus_first(ui: &egui::Ui, button: &egui::Response) {
    let layer = ui.layer_id();
    let opening = || ui.data(|d| d.get_temp::<Vec<Opened>>(opened_key())).is_some_and(|all| all.iter().any(|w| w.layer == layer && !w.inside));
    if ui.memory(|m| m.top_modal_layer()) == Some(layer) && opening() {
        button.request_focus();
    }
}

/// At the end of each frame: a window over the page not drawn in it has closed, and the focus it had goes back to
/// what had it before the window opened (unless the focus is somewhere else by now).
pub fn focus_back(ctx: &egui::Context) {
    let Some(list) = ctx.data(|d| d.get_temp::<Vec<Opened>>(opened_key())) else { return };
    let pass = ctx.cumulative_pass_nr();
    let (open, closed): (Vec<Opened>, Vec<Opened>) = list.into_iter().partition(|o| o.pass == pass);
    if closed.is_empty() {
        return;
    }
    let lost = ctx.memory(|m| m.focused()).and_then(|f| ctx.read_response(f)).is_none_or(|r| closed.iter().any(|o| o.layer == r.layer_id));
    if let Some(back) = closed.iter().find_map(|o| o.back).filter(|_| lost) {
        ctx.memory_mut(|m| m.request_focus(back));
    }
    ctx.data_mut(|d| d.insert_temp(opened_key(), open));
}

/// A spinner and grey words next to it: something is on its way.
pub fn waiting(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        spinner(ui);
        ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
    });
}

/// The mark of a wait: a square of chunks filling in (playful), egui's spinner, or a still clock in its place when
/// there is to be no motion. The first two move for as long as the wait lasts; the clock says the same without moving
/// (and without waking the program every frame). A screen reader hears that something is on its way.
pub fn spinner(ui: &mut egui::Ui) -> egui::Response {
    let resp = if playful() {
        motion::chunks(ui)
    } else if !calm() {
        ui.spinner()
    } else {
        let size = ui.style().spacing.interact_size.y;
        let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        resp.widget_info(|| WidgetInfo::new(accesskit::Role::ProgressIndicator));
        icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(18.0, 18.0)), Icon::Clock, ui.visuals().strong_text_color());
        resp
    };
    name_for_reader(&resp, || t!("ui-waiting"));
    resp
}

/// The triangle of a part that folds, in `rect`: pointing right while folded, down while open.
pub fn fold_arrow(p: &egui::Painter, rect: Rect, open: bool, color: Color32) {
    let points = if open {
        vec![rect.left_top(), rect.right_top(), egui::pos2(rect.center().x, rect.bottom())]
    } else {
        vec![rect.left_top(), egui::pos2(rect.right(), rect.center().y), rect.left_bottom()]
    };
    p.add(egui::Shape::convex_polygon(points, color, egui::Stroke::NONE));
}

pub fn page_title(ui: &mut egui::Ui, title: &str, about: &str) {
    let words = ui.label(RichText::new(title).size(26.0).strong());
    as_heading(&words, 1);
    if !about.is_empty() {
        hint(ui, about);
    }
    ui.add_space(8.0);
}

/// A status dot (drawn: the built-in fonts have no icon glyphs).
pub fn dot(ui: &mut egui::Ui, color: impl Into<Color32>) {
    let color = color.into();
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 5.0, color);
}

/// A list in a window with more below than shows: its foot fades into the window (the scroll bar is thin, and shows
/// only on hover).
pub fn fade_below<R>(ui: &egui::Ui, out: &egui::scroll_area::ScrollAreaOutput<R>) {
    if out.content_size.y - out.inner_rect.height() - out.state.clamped_offset().y > 1.0 {
        let r = out.inner_rect;
        fade(ui.painter(), Rect::from_min_max(egui::pos2(r.left(), r.bottom() - 44.0), r.right_bottom()), ui.visuals().window_fill);
    }
}

/// Fades `rect` from clear at the top into `color` at the bottom: "there is more below".
pub fn fade(p: &egui::Painter, rect: Rect, color: Color32) {
    let mut mesh = egui::Mesh::default();
    let clear = Color32::TRANSPARENT;
    for (pos, c) in [(rect.left_top(), clear), (rect.right_top(), clear), (rect.right_bottom(), color), (rect.left_bottom(), color)] {
        mesh.colored_vertex(pos, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

/// A small dot in front of a line of text, in the middle of its first line.
pub fn bullet(ui: &mut egui::Ui, color: impl Into<Color32>) {
    let color = color.into();
    let h = ui.text_style_height(&egui::TextStyle::Body);
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, h), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
}

/// One point of a list: a dot, and the words after it wrapped under each other. Their look (a colour) is in `text`.
pub fn point(ui: &mut egui::Ui, color: impl Into<Color32>, text: impl Into<egui::WidgetText>) {
    ui.horizontal_top(|ui| {
        bullet(ui, color);
        ui.add(egui::Label::new(text).wrap());
    });
}

// ---------- the pixel logo ----------

/// "Modivi" in a tiny pixel alphabet, like the game's own letters: 7 rows, each letter as wide as its rows
/// ("i" is one cell wide, as in the game's font), one empty column between letters.
const LETTERS: [[&str; 7]; 6] = [
    ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"], // M
    [".....", ".....", ".###.", "#...#", "#...#", "#...#", ".###."], // o
    ["....#", "....#", ".####", "#...#", "#...#", "#...#", ".####"], // d
    ["#", ".", "#", "#", "#", "#", "#"],                               // i
    [".....", ".....", "#...#", "#...#", "#...#", ".#.#.", "..#.."], // v
    ["#", ".", "#", "#", "#", "#", "#"],                               // i
];

/// The cells of the word, (column, row), and its size in cells.
pub fn logo_cells() -> (Vec<(i32, i32)>, (i32, i32)) {
    let (mut cells, mut left) = (Vec::new(), 0);
    for letter in &LETTERS {
        for (y, row) in letter.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == '#' {
                    cells.push((left + x as i32, y as i32));
                }
            }
        }
        left += letter[0].len() as i32 + 1;
    }
    (cells, (left - 1, 7))
}

/// The colour of a logo cell: light green on top, like grass, the app's green below.
pub fn logo_color(row: i32) -> Color32 {
    mix(Color32::from_rgb(140, 230, 120), ACCENT, row as f32 / 6.0)
}

/// Paints one logo cell with its shadow.
pub fn logo_cell(p: &egui::Painter, at: egui::Pos2, px: f32, row: i32, alpha: f32) {
    let r = Rect::from_min_size(at, vec2(px, px));
    // On the light page a soft shadow: a dark one there looks like a smudge.
    let shade = if LIGHT.load(std::sync::atomic::Ordering::Relaxed) { 45.0 } else { 110.0 };
    p.rect_filled(r.translate(vec2(px, px) * 0.45), 0.0, Color32::from_black_alpha((shade * alpha) as u8));
    p.rect_filled(r, 0.0, logo_color(row).gamma_multiply(alpha));
}

/// The app's name in pixel letters.
pub fn logo(ui: &mut egui::Ui, px: f32) -> egui::Response {
    waving_logo(ui, px, None, false)
}

/// The logo at the top of the side menu, with a little secret: a click on it makes its letters hop one after another,
/// a wave (playful, 0.6 s), as the game's own title words bounce. The pointer's alone: it does nothing, so it is no stop
/// of Tab.
pub fn menu_logo(ui: &mut egui::Ui, px: f32) -> egui::Response {
    let id = ui.next_auto_id().with("wave");
    let wave = kicked(ui.ctx(), id, play(CHEER));
    let resp = waving_logo(ui, px, wave, festive::on());
    if resp.hovered() && playful() && ui.input(|i| i.pointer.primary_clicked()) {
        kick(ui.ctx(), id);
        ui.ctx().request_repaint();
    }
    resp
}

/// The logo with its letters hopping `wave` (0..1) of the way of a wave: each a cell's height, the next a little later.
/// `snowy`: with the winter look's snow on them.
fn waving_logo(ui: &mut egui::Ui, px: f32, wave: Option<f32>, snowy: bool) -> egui::Response {
    let (cells, (w, h)) = logo_cells();
    let (rect, resp) = ui.allocate_exact_size(vec2(w as f32 * px + px, h as f32 * px + px), Sense::hover());
    let (late, long) = (0.08, 1.0 - 0.08 * (LETTERS.len() - 1) as f32); // a letter starts this much after the one before
    let hop = |x: i32| wave.map_or(0.0, |k| px * (((k - late * letter_of(x) as f32) / long).clamp(0.0, 1.0) * std::f32::consts::PI).sin());
    for &(x, y) in &cells {
        logo_cell(ui.painter(), rect.min + vec2(x as f32 * px, y as f32 * px - hop(x)), px, y, 1.0);
    }
    if snowy {
        festive::paint(ui.painter(), rect.min, px, &cells, hop);
    }
    resp
}

/// Which letter of the logo the cells in column `x` are of.
fn letter_of(x: i32) -> usize {
    let mut right = 0;
    for (k, letter) in LETTERS.iter().enumerate() {
        right += letter[0].len() as i32 + 1;
        if x < right {
            return k;
        }
    }
    LETTERS.len() - 1
}

// ---------- words ----------

pub fn tag(channel: &str) -> &'static str {
    match channel {
        "beta" => ts!("ui-tag-beta"),
        "alpha" => ts!("ui-tag-alpha"),
        _ => "",
    }
}

pub fn version_of(it: &Item) -> &str {
    if it.local.version.is_empty() { it.current.as_ref().map_or("", |c| c.version.as_str()) } else { &it.local.version }
}

/// One line about what a file is: its Modrinth description, its own, or just its file name.
pub fn about(it: &Item) -> String {
    let d = it.project.as_ref().map(|p| p.description.as_str()).filter(|d| !d.is_empty()).unwrap_or(&it.local.description);
    let d = d.lines().next().unwrap_or("").trim();
    if d.is_empty() { it.file.clone() } else { d.to_string() }
}

pub fn icon_of(it: &Item) -> &str {
    it.project.as_ref().map_or("", |p| p.icon.as_str())
}

pub fn short_list(names: &[&str], max: usize) -> String {
    let sep = t!("common-list-sep");
    if names.len() <= max { names.join(&sep) } else { t!("ui-short-list", names = names[..max].join(&sep), rest = names.len() - max) }
}

pub fn category_ru(c: &str) -> &str {
    match c {
        "adventure" => ts!("ui-category-adventure"),
        "cursed" => ts!("ui-category-cursed"),
        "decoration" => ts!("ui-category-decoration"),
        "economy" => ts!("ui-category-economy"),
        "equipment" => ts!("ui-category-equipment"),
        "food" => ts!("ui-category-food"),
        "game-mechanics" => ts!("ui-category-game-mechanics"),
        "library" => ts!("ui-category-library"),
        "magic" => ts!("ui-category-magic"),
        "management" => ts!("ui-category-management"),
        "minigame" => ts!("ui-category-minigame"),
        "mobs" => ts!("ui-category-mobs"),
        "optimization" => ts!("ui-category-optimization"),
        "social" => ts!("ui-category-social"),
        "storage" => ts!("ui-category-storage"),
        "technology" => ts!("ui-category-technology"),
        "transportation" => ts!("ui-category-transportation"),
        "utility" => ts!("ui-category-utility"),
        "worldgen" => ts!("ui-category-worldgen"),
        other => other,
    }
}

/// Where a mod is needed, in words: "в игре и на сервере", "только в игре"… `a_mod`: it is one; a resource pack or a
/// shader is not called «клиентский мод».
pub fn sides_ru(client: &str, server: &str, a_mod: bool) -> String {
    let need = |s: &str| matches!(s, "required" | "optional");
    match (need(client), need(server)) {
        (true, true) if server == "optional" => t!("ui-sides-both-optional"),
        (true, true) => t!("ui-sides-both"),
        (true, false) if a_mod => t!("ui-sides-client"),
        (true, false) => t!("ui-sides-client-plain"),
        (false, true) if a_mod => t!("ui-sides-server"),
        (false, true) => t!("ui-sides-server-plain"),
        _ => String::new(),
    }
}

/// A number with one digit after the point, in two parts ("2.5" -> 2 and 5): the text puts its own sign
/// between them. Rounded as `{:.1}` rounds.
pub fn tenths(x: f64) -> (u64, u64) {
    let s = format!("{x:.1}");
    let (whole, tenth) = s.split_once('.').unwrap_or((&s, "0"));
    (whole.parse().unwrap_or(0), tenth.parse().unwrap_or(0))
}

/// A whole number with its thousands set apart as the language does it ("10 557", "10,557", "10.557"): Fluent does
/// not.
pub fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let sep = t!("ui-thousands");
    let mut out = String::new();
    for (k, c) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            out.push_str(&sep);
        }
        out.push(c);
    }
    out
}

pub fn count_ru(n: u64) -> String {
    match n {
        1_000_000.. => {
            let (whole, tenth) = tenths(n as f64 / 1e6);
            t!("ui-count-millions", whole = whole, tenth = tenth)
        }
        1_000.. => t!("ui-count-thousands", n = n / 1000),
        _ => n.to_string(),
    }
}

/// The number that picks the plural form of the words after `count_ru(n)`: `n` itself, but said in thousands or
/// millions it is "1 тыс. скачиваний", not "скачивание" (1000 takes the form of "many" in every language).
pub fn plural_of(n: u64) -> u64 {
    n.min(1000)
}

pub fn size_text(bytes: u64) -> String {
    size_as(bytes, bytes)
}

/// As `size_as`, with tenths of a megabyte under ten: a mod of a few megabytes coming shows its way («2,1 из 4,8 МБ»).
pub fn size_fine(bytes: u64, like: u64) -> String {
    if (1_048_576..10_485_760).contains(&like) {
        let (whole, tenth) = tenths(bytes as f64 / 1_048_576.0);
        return t!("ui-size-mb-tenths", whole = whole, tenth = tenth);
    }
    size_as(bytes, like)
}

/// `bytes` in the unit `like` would be said in (a number counting up to `like` keeps its unit on the way).
pub fn size_as(bytes: u64, like: u64) -> String {
    match like {
        1_073_741_824.. => {
            let (whole, tenth) = tenths(bytes as f64 / 1_073_741_824.0);
            t!("ui-size-gb", whole = whole, tenth = tenth)
        }
        1_048_576.. => t!("ui-size-mb", n = (bytes as f64 / 1_048_576.0).round_ties_even() as u64),
        _ => t!("ui-size-kb", n = bytes / 1024),
    }
}

/// "2026-11-01T12:00:00Z" -> "1 ноября".
pub fn day(date: &str) -> String {
    let (Some(m), Some(d)) = (date.get(5..7).and_then(|m| m.parse::<usize>().ok()), date.get(8..10).and_then(|d| d.parse::<u32>().ok())) else {
        return String::new();
    };
    t!("ui-day", day = d, month = m)
}

pub fn ago(secs: u64) -> String {
    let (m, h, d) = (secs / 60, secs / 3600, secs / 86400);
    match secs {
        0..60 => t!("ui-ago-now"),
        60..3600 => t!("ui-ago-minutes", n = m),
        3600..86400 => t!("ui-ago-hours", n = h),
        _ => t!("ui-ago-days", n = d),
    }
}

pub fn files(n: usize) -> String {
    t!("ui-files", n = n)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window stands in its place from its first frame, and when its buttons change: their width, not known yet, does not
    /// push it aside (a click then went past what it was over).
    #[test]
    fn a_window_stands_still_while_its_buttons_are_measured() {
        for kind in 0..3 {
            let ctx = egui::Context::default();
            let frame = |words: &str| {
                let mut at = Rect::NOTHING;
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000.0, 700.0))), ..Default::default() };
                ctx.run_ui(input, |ui| {
                    let right = |ui: &mut egui::Ui| _ = ui.button(words);
                    at = egui::Modal::new(egui::Id::unique("w")).show(ui.ctx(), |ui| {
                        ui.set_width(600.0);
                        match kind {
                            0 => sides(ui, |ui| _ = ui.label("a"), right),
                            1 => level_row(ui, 24.0, |_| {}, |ui| _ = ui.label("a"), right),
                            _ => _ = egui::Sides::new().shrink_left().show(ui, |ui| _ = ui.label("a"), |ui| in_order(ui, right)),
                        }
                    }).response.rect;
                }).textures_delta.clear();
                at
            };
            let first = frame("Open the folder of this world");
            for words in ["Open the folder of this world", "Open the folder of this world, the longer words"] {
                let next = frame(words);
                assert_eq!((first.left(), first.right()), (next.left(), next.right()), "{kind}: «{words}»");
            }
            assert!((first.center().x - 500.0).abs() < 1.0, "{kind}: {first:?}");
        }
    }

    /// The tick, the words and the button of a row share one middle line, with one line of words and with four, and a
    /// row whose words became fewer is low again. A small button is no lower than the 24 points a pointer needs.
    #[test]
    fn a_row_stands_in_its_middle() {
        let ctx = egui::Context::default();
        let row = |lines: usize| {
            let mut at = [Rect::NOTHING; 4];
            for _ in 0..4 {
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 400.0))), ..Default::default() };
                ctx.run_ui(input, |ui| {
                    let (mut on, mut lead, mut words, mut button) = (false, Rect::NOTHING, Rect::NOTHING, Rect::NOTHING);
                    let whole = ui.vertical(|ui| {
                        level_row(
                            ui,
                            30.0,
                            |ui| {
                                tick(ui, &mut on, "");
                                lead = Rect::from_center_size(ui.max_rect().center(), egui::Vec2::splat(18.0));
                            },
                            |ui| words = ui.vertical(|ui| for k in 0..lines { ui.label(format!("line {k}")); }).response.rect,
                            |ui| button = small_button(ui, "Undo").rect,
                        );
                    });
                    at = [lead, words, button, whole.response.rect];
                }).textures_delta.clear();
            }
            at
        };
        for lines in [1, 4, 1] {
            let [lead, words, button, whole] = row(lines);
            let mid = whole.center().y;
            assert!([lead, words, button].iter().all(|r| (r.center().y - mid).abs() < 1.0), "{lines}: {lead:?} {words:?} {button:?} in {whole:?}");
            assert!(button.height() >= 24.0 && (lines > 1) == (whole.height() > 60.0), "{button:?} in {whole:?}");
        }
    }

    /// The words of a wait go on the next line in a narrow window, not past its edge.
    #[test]
    fn a_waits_words_stay_in_the_window() {
        let ctx = egui::Context::default();
        let mut over = 0.0;
        ctx.run_ui(Default::default(), |ui| {
            ui.set_max_width(200.0);
            let edge = ui.max_rect().right();
            waiting(ui, "Checking which of these updates work together with your mods");
            over = ui.min_rect().right() - edge;
        }).textures_delta.clear();
        assert!(over <= 0.5, "{over} points too wide");
    }

    /// Tab goes through a row with two sides from left to right, and the sides are in its middle.
    #[test]
    fn sides_are_read_from_the_left() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let frame = |keys: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 200.0))), events: keys, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                sides(ui, |ui| _ = ui.button("a"), |ui| {
                    ui.add(Button::new("b").min_size(vec2(0.0, 50.0)));
                    _ = ui.button("c");
                });
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().unwrap()
        };
        let t = frame(vec![]);
        assert!(crate::testkit::level(&t, "a", "b") && crate::testkit::level(&t, "b", "c"));
        assert_eq!(crate::testkit::place(&t, "c").unwrap().x1.round(), 400.0);
        let mut order = Vec::new();
        for _ in 0..3 {
            frame(vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
            let t = frame(vec![]);
            order.push(t.nodes.iter().find(|(id, _)| *id == t.focus).and_then(|(_, n)| n.label().map(String::from)).unwrap());
        }
        assert_eq!(order, ["a", "b", "c"]);
    }

    /// Buttons with the same words in rows one under another are told apart by a screen reader.
    #[test]
    fn a_rows_button_says_whose_it_is() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            for name in ["Fox", "Owl"] {
                whose_for_reader(&small_button(ui, "Open"), "Open", name);
            }
        });
        out.textures_delta.clear();
        let t = out.platform_output.accesskit_update.take().unwrap();
        let named: Vec<_> = t.nodes.iter().filter(|(_, n)| n.role() == accesskit::Role::Button).filter_map(|(_, n)| n.label()).collect();
        assert_eq!(named, ["Open · Fox", "Open · Owl"]);
    }

    /// The light theme's button with the focus is a little deeper than one at rest, not as grey as one that is off.
    #[test]
    fn a_focused_button_looks_live() {
        for hc in [false, true] {
            let w = visuals(Theme::Light, hc).widgets;
            let step = crate::testkit::contrast(w.active.weak_bg_fill, w.inactive.weak_bg_fill);
            assert!((1.1..1.4).contains(&step), "{step}");
            assert!(crate::testkit::contrast(w.active.text_color(), w.active.weak_bg_fill) > 7.0);
        }
    }

    /// Small buttons, and icons that are buttons, are at least 24 points each way: the least that is easy to hit.
    #[test]
    fn small_buttons_are_easy_to_hit() {
        let ctx = egui::Context::default();
        let mut sizes = Vec::new();
        ctx.run_ui(Default::default(), |ui| {
            sizes = ui.horizontal(|ui| vec![small_button(ui, "I").rect.height(), ui.add(small(Button::new("I"))).rect.height(), bare_icon(ui, Icon::Folder).rect.size().min_elem()]).inner;
        }).textures_delta.clear();
        assert!(sizes.iter().all(|&s| s >= 24.0), "{sizes:?}");
    }

    /// egui names a block that unfolds by its heading. With a number in it, a new number is a new block, closed again
    /// (as «Просто к сведению» was after every change), so such a block has a name of its own.
    #[test]
    fn headings_with_numbers_have_names_of_their_own() {
        let (mut dirs, mut seen) = (vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")], 0);
        while let Some(dir) = dirs.pop() {
            for path in std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                let code = std::fs::read_to_string(&path).unwrap_or_default();
                for block in code.split(concat!("CollapsingHeader", "::new(")).skip(1) {
                    let made = block.split(".show").next().unwrap_or_default();
                    seen += 1;
                    assert!(!(made.contains(" = ") || made.contains("format!")) || made.contains(".id_salt("), "{}: {made}", path.display());
                }
            }
        }
        assert!(seen > 5, "{seen}");
    }

    /// The words come out as they did when they were written in the code.
    #[test]
    fn words_in_russian() {
        crate::i18n::set("ru");
        assert_eq!((tag("beta"), tag("alpha"), tag("release")), (" (бета)", " (альфа)", ""));
        assert_eq!(short_list(&["a", "b", "c"], 2), "a, b и ещё\u{a0}1");
        assert_eq!(short_list(&["a", "b"], 2), "a, b");
        assert_eq!(category_ru("worldgen"), "Генерация мира");
        assert_eq!(sides_ru("required", "optional", true), "в игре; на сервере — по желанию");
        assert_eq!(sides_ru("required", "unsupported", false), "только в игре"); // a resource pack: no «клиентский мод»
        assert_eq!([count_ru(999), count_ru(15_300), count_ru(1_250_000), count_ru(2_000_000)], ["999", "15\u{a0}тыс.", "1,2\u{a0}млн", "2,0\u{a0}млн"]);
        assert_eq!([grouped(7), grouped(999), grouped(10_557), grouped(1_234_567)], ["7", "999", "10\u{a0}557", "1\u{a0}234\u{a0}567"]);
        assert_eq!([size_text(1000), size_text(5 << 20), size_text(5 << 29)], ["0\u{a0}КБ", "5\u{a0}МБ", "2,5\u{a0}ГБ"]);
        assert_eq!([day("2026-11-01T12:00:00Z"), day("2026-05-09"), day("2026-13-05")], ["1 ноября", "9 мая", "5 "]);
        assert_eq!([ago(5), ago(60), ago(180), ago(11 * 60), ago(21 * 3600), ago(2 * 86400)], ["только что", "1 минуту назад", "3 минуты назад", "11 минут назад", "21 час назад", "2 дня назад"]);
        assert_eq!([files(0), files(1), files(3), files(12), files(22)], ["0 файлов", "1 файл", "3 файла", "12 файлов", "22 файла"]);
    }

    /// Links read at least 4.5 : 1 on the windows and the page of each theme, and so do the deeper shades on white.
    /// The edges of checkboxes and fields, a chosen chip's edge and the ring of the keyboard's focus are 3 : 1 to
    /// all that they lie on; white words on the coloured buttons 4.5 : 1.
    #[test]
    fn colours_read_in_both_themes() {
        use crate::testkit::contrast;
        for (theme, green) in [(Theme::Dark, GREEN.0), (Theme::Light, GREEN.1)] {
            let v = visuals(theme, false);
            for back in [v.window_fill, v.panel_fill] {
                let c = contrast(v.hyperlink_color, back);
                assert!(c >= 4.5, "{theme:?}: links {c:.2} : 1");
            }
            // Checkboxes and fields lie on the page, windows and cards; a field's own fill is the deepest.
            for back in [v.window_fill, v.panel_fill, v.faint_bg_color, v.text_edit_bg_color()] {
                let edge = contrast(v.widgets.inactive.bg_stroke.color, back);
                assert!(edge >= 3.0, "{theme:?}: edge {edge:.2} : 1 on {back:?}");
                let chip = contrast(green, back);
                assert!(chip >= 3.0, "{theme:?}: chosen chip {chip:.2} : 1 on {back:?}");
                let ring = contrast(v.widgets.active.bg_stroke.color, back);
                assert!(ring >= 3.0, "{theme:?}: focus ring {ring:.2} : 1 on {back:?}");
            }
        }
        for tone in [RED, ORANGE, BLUE, GREEN, ACCENT_TEXT, GRAY] {
            let c = contrast(tone.1, Color32::WHITE);
            assert!(c >= 4.5, "{tone:?}: {c:.2} : 1");
        }
        for fill in [ACCENT, RED.0, RED.1, ORANGE.0, ORANGE.1, BLUE.0, Color32::from_rgb(88, 94, 106)] {
            let c = contrast(Color32::WHITE, deepen(fill, 4.6));
            assert!(c >= 4.5, "white on {fill:?}: {c:.2} : 1");
        }
        // The fill already dark enough stays as it is.
        assert_eq!(deepen(RED.1, 4.6), RED.1);
    }

    /// Small words on a colour read 4.5 : 1 in both themes, 7 : 1 in the contrast mode: each tone on the page, windows and
    /// cards, on a card tinted with it, in a pill, on a soft button, a picked card and a banner, a count over the light of
    /// the chosen tab, and white on a bar of work.
    #[test]
    fn words_on_a_tint_read_in_all_four_looks() {
        use crate::testkit::contrast as ratio;
        for (theme, hc) in [(Theme::Dark, false), (Theme::Light, false), (Theme::Dark, true), (Theme::Light, true)] {
            let v = visuals(theme, hc);
            let (least, asked) = if hc { (7.0, 7.1) } else { (4.5, 4.6) };
            let backs = [v.panel_fill, v.window_fill, v.faint_bg_color];
            for t in [RED, ORANGE, BLUE, GREEN, ACCENT_TEXT] {
                let own = match (hc, theme) { (false, Theme::Dark) => t.0, (false, _) => t.1, (true, Theme::Dark) => t.2, _ => t.3 };
                for back in backs {
                    for under in [back, back.blend(own.gamma_multiply(0.07))] {
                        assert!(ratio(own, under) >= least, "{theme:?} {hc}: {own:?} {:.2} : 1 on {under:?}", ratio(own, under));
                    }
                }
                for tint in [0.12, 0.14, 0.16, 0.18, 0.22, 0.25, 0.28, 0.3] {
                    for fill in [own, ACCENT].map(|c| c.gamma_multiply(tint)) {
                        let ink = ink_at(own, tint_on(&v, fill), asked);
                        for back in backs {
                            let c = ratio(ink, back.blend(fill));
                            assert!(c >= least, "{theme:?} {hc}: {own:?} at {tint}: {c:.2} : 1");
                        }
                        let light = v.widgets.inactive.weak_bg_fill.blend(fill);
                        assert!(ratio(ink_at(own, light, asked), light) >= least, "{theme:?} {hc}: a count, {own:?}");
                        // Still the same colour: its strongest part stays the strongest.
                        let top = |c: Color32| (0..3).max_by_key(|&k| c[k]);
                        assert_eq!(top(ink), top(own), "{theme:?} {hc}: {own:?} became {ink:?}");
                    }
                }
            }
            assert!(ratio(Color32::WHITE, deepen(ACCENT, if hc { 7.2 } else { 4.6 })) >= least);
            assert!(ratio(v.text_color(), v.extreme_bg_color) >= least, "past the bar's end");
        }
    }

    #[test]
    fn switch_knob_stands_out_throughout_the_slide() {
        for dark in [false, true] {
            for high in [false, true] {
                for k in 0..=100 {
                    let fill = switch_track(dark, high, k as f32 / 100.0);
                    assert!(crate::testkit::contrast(Color32::WHITE, fill) >= if high { 7.0 } else { 3.0 });
                }
            }
        }
    }

    /// The contrast mode: every word, edge, mark and the focus ring reads 7 : 1 on all it lies on (the page, windows,
    /// cards, fields, a button), in both themes (XAG 102); so do white words on the coloured buttons.
    #[test]
    fn contrast_mode_reads_seven_to_one() {
        use crate::testkit::contrast;
        let shade = |t: Tone, theme: Theme| if theme == Theme::Dark { t.2 } else { t.3 };
        for theme in [Theme::Dark, Theme::Light] {
            let v = visuals(theme, true);
            let backs = [v.window_fill, v.panel_fill, v.faint_bg_color, v.text_edit_bg_color(), v.extreme_bg_color];
            let marks = [
                ("text", v.text_color()),
                ("button words", v.widgets.inactive.fg_stroke.color),
                ("grey words", v.weak_text_color()),
                ("link", v.hyperlink_color),
                ("edge", v.widgets.inactive.bg_stroke.color),
                ("window edge", v.window_stroke.color),
                ("focus ring", v.widgets.active.bg_stroke.color),
            ];
            let tones = [RED, ORANGE, BLUE, GREEN, ACCENT_TEXT, GRAY, EDGE, TEXT, PURPLE, TEAL, PINK, OLIVE].map(|t| ("tone", shade(t, theme)));
            for back in backs {
                for (what, mark) in marks.iter().chain(&tones) {
                    let c = contrast(*mark, back);
                    assert!(c >= 7.0, "{theme:?}: {what} {mark:?} is {c:.2} : 1 on {back:?}");
                }
            }
            // A button's words on its own fill, and the words of a chosen line on its light.
            for (what, mark, back) in [("button", v.widgets.inactive.fg_stroke.color, v.widgets.inactive.weak_bg_fill), ("chosen", v.selection.stroke.color, v.selection.bg_fill)] {
                let c = contrast(mark, back);
                assert!(c >= 7.0, "{theme:?}: {what} {c:.2} : 1");
            }
        }
        for fill in [ACCENT, RED.2, RED.3, ORANGE.2, BLUE.2, GREEN.2, Color32::from_rgb(88, 94, 106)] {
            let c = contrast(Color32::WHITE, deepen(fill, 7.2));
            assert!(c >= 7.0, "white on {fill:?}: {c:.2} : 1");
        }
    }

    /// The playful touches and the winter look are on unless switched off, each on its own, and only "off" is kept in the
    /// settings.
    #[test]
    fn look_switches_are_kept() {
        use crate::game::prefs::{FESTIVE, PLAYFUL, setting};
        let root = crate::testkit::temp("look-playful");
        let mut look = Look::load(&root);
        assert!(look.playful, "on from the start");
        look.playful = false;
        look.save(&root);
        assert_eq!(setting(&root, PLAYFUL), serde_json::Value::Bool(false));
        assert_eq!(Look::load(&root), look, "read back off, the rest as it was");
        look.playful = true;
        look.save(&root);
        assert!(Look::load(&root).playful);
        assert!(setting(&root, PLAYFUL).is_null(), "on is how it starts: nothing kept");
        look.festive = false;
        look.save(&root);
        assert_eq!((setting(&root, FESTIVE), setting(&root, PLAYFUL)), (false.into(), serde_json::Value::Null));
        assert_eq!(Look::load(&root), look);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The tick box drawn here is egui's to the keyboard and a screen reader: Tab reaches it, Space and Enter tick and
    /// untick it, and a reader hears a check box with its words and whether it is ticked.
    #[test]
    fn tick_box_as_egui_has_it() {
        use egui::accesskit::{Role, Toggled, TreeUpdate};
        let ctx = egui::Context::default();
        setup(&ctx);
        ctx.enable_accesskit();
        let frame = |events: Vec<egui::Event>, on: &mut bool| -> TreeUpdate {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 300.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| _ = tick(ui, on, "Проверять"));
            out.textures_delta.clear(); // no video card here to take the font texture
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let key = |key| vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
        let said = |t: &TreeUpdate| t.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox).map(|(_, n)| (n.label().map(str::to_string), n.toggled(), n.supports_action(egui::accesskit::Action::Focus)));
        let mut on = false;
        assert_eq!(said(&frame(vec![], &mut on)), Some((Some("Проверять".to_string()), Some(Toggled::False), true)));
        frame(key(egui::Key::Tab), &mut on);
        frame(key(egui::Key::Space), &mut on);
        assert!(on, "Space ticks it");
        assert_eq!(said(&frame(vec![], &mut on)).map(|s| s.1), Some(Some(Toggled::True)), "a reader hears it ticked");
        frame(key(egui::Key::Enter), &mut on);
        assert!(!on, "Enter unticks it");
    }

    /// The focus ring shows after Tab and goes with a press of the mouse, which takes the focus off the button too;
    /// a text field clicked keeps its focus and gets no ring.
    #[test]
    fn focus_ring_only_for_the_keyboard() {
        let ctx = egui::Context::default();
        setup(&ctx);
        let field = egui::Id::unique("field");
        let mut text = String::new();
        // Each frame: whether a ring was drawn, what has the focus, and where the button and the field are.
        let mut frame = |events: Vec<egui::Event>| {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 300.0));
            let mut at = (Rect::NOTHING, Rect::NOTHING);
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                at = (ui.button("A").rect, ui.add(egui::TextEdit::singleline(&mut text).id(field)).rect);
            });
            out.textures_delta.clear(); // no video card here to take the font texture
            let ring = out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.width == 2.0 && r.fill == Color32::TRANSPARENT));
            (ring, ctx.memory(|m| m.focused()), at.0.center(), at.1.center())
        };
        let tab = || egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        let press = |at: egui::Pos2, pressed| vec![egui::Event::PointerMoved(at), egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }];

        let (ring, focused, on_button, on_field) = frame(vec![]);
        assert!(!ring && focused.is_none());
        let (ring, focused, ..) = frame(vec![tab()]);
        assert!(ring && focused.is_some() && focused != Some(field), "Tab: a ring around the button");
        assert!(frame(vec![]).0, "the ring stays while nothing else happens");
        let (ring, focused, ..) = frame(press(on_button, true));
        assert!(!ring && focused.is_none(), "a press of the mouse on it: no ring, no focus");
        frame(press(on_button, false));
        assert!(frame(vec![tab()]).0, "Tab again: the ring is back");
        frame(press(on_field, true));
        let (ring, focused, ..) = frame(press(on_field, false));
        assert!(!ring && focused == Some(field), "a field clicked keeps its focus, with no ring");
    }

    /// Whether the keyboard is in use is each window's own: a press of the mouse in another (a test drawing at the
    /// same time) leaves it as it is. It was one flag for the whole program, and `links_for_the_keyboard` failed now
    /// and then in a full run.
    #[test]
    fn the_keyboard_is_each_windows_own() {
        let (a, b) = (egui::Context::default(), egui::Context::default());
        setup(&a);
        setup(&b);
        let run = |ctx: &egui::Context, e: egui::Event| ctx.run_ui(egui::RawInput { events: vec![e], ..Default::default() }, |ui| drop(ui.label("x"))).textures_delta.clear();
        run(&a, egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() });
        run(&b, egui::Event::PointerButton { pos: egui::pos2(1.0, 1.0), button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
        assert!(keyboard_used(&a) && !keyboard_used(&b));
    }

    /// Tab down a list in a window and back up: what it reaches is in sight, though nothing in the list sees to it.
    #[test]
    fn a_list_in_a_window_follows_tab() {
        let ctx = egui::Context::default();
        setup(&ctx);
        let mut time = 0.0;
        let mut draw = |events: Vec<egui::Event>| {
            time += 0.1;
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 400.0));
            ctx.run_ui(egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                egui::Modal::new(egui::Id::unique("list")).show(ui.ctx(), |ui| {
                    egui::ScrollArea::vertical().max_height(150.0).roomy(ui, |ui| (0..30).for_each(|k| drop(ui.button(format!("row {k}")))));
                });
            })
            .textures_delta
            .clear();
        };
        draw(Vec::new());
        let mut reached = std::collections::HashSet::new();
        for modifiers in [[egui::Modifiers::NONE; 30], [egui::Modifiers::SHIFT; 30]].concat() {
            draw(vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers }]);
            (0..8).for_each(|_| draw(Vec::new()));
            let r = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).expect("a row has the focus");
            assert!(r.interact_rect.expand(1.0).contains_rect(r.rect), "{:?} is seen as {:?}", r.rect, r.interact_rect);
            reached.insert(r.id);
        }
        assert_eq!(reached.len(), 30);
    }

    /// A page keeps its width whether it scrolls or not, and the bar is drawn right of it, inside the window.
    #[test]
    fn the_scroll_bar_lies_beside_the_page() {
        let ctx = egui::Context::default();
        setup(&ctx);
        for (wide, most) in [(900.0, f32::INFINITY), (2600.0, 1200.0)] {
            let mut widths = Vec::new();
            for rows in [2, 200] {
                let mut seen = None;
                for k in 0..6 {
                    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(wide, 400.0));
                    let input = egui::RawInput { time: Some(k as f64), screen_rect: Some(screen), ..Default::default() };
                    ctx.run_ui(input, |ui| {
                        let body = egui::Frame::new().inner_margin(egui::Margin { left: 28, right: 28, top: 4, bottom: 12 });
                        egui::CentralPanel::default().frame(body).show(ui, |ui| {
                            ui.scope(|ui| {
                                page_width(ui, most);
                                let out = page_scroll(ui, "test", |ui| {
                                    for _ in 0..rows {
                                        ui.label("x");
                                    }
                                    ui.available_rect_before_wrap()
                                });
                                // The bar has its own room, beside what scrolls.
                                let bar = if rows > 100 { ui.spacing().scroll.allocated_width() } else { 0.0 };
                                let area = out.inner_rect;
                                seen = Some((out.inner, area.with_max_x(area.right() + bar)));
                            });
                        });
                    })
                    .textures_delta
                    .clear();
                }
                let (page, area) = seen.expect("a page");
                assert!(page.right() <= (wide - 28.0).min(28.0 + most), "{page:?}");
                assert!(area.right() - page.right() >= 14.0, "room for the bar: {area:?} {page:?}");
                assert!(area.right() <= wide - 8.0 && area.right() > wide - 28.0, "in the page's margin: {area:?}");
                widths.push(page.width());
            }
            assert_eq!(widths[0], widths[1], "a bar takes no room from the page");
        }
    }
}
