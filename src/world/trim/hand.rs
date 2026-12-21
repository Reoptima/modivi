//! Marking chunks by hand for the trim (a brush, a frame, a chunk's card), and the history of the trim's choices:
//! Ctrl+Z and Ctrl+Y take a step back or do it again (the marks, the way, «Настроить»), said over the map for a moment.
//! Nothing of it is written anywhere: the trim itself is undone in the history of changes.

use super::ways::{Set, Way, put, set_of, way_name};
use super::{Trim, here};
use crate::ui::icons::Icon;
use crate::ui::*;
use crate::world::cut::{Pos, Rules};
use crate::world::map::{chunks_rect, plate, to_screen};
use crate::world::{Tab, View, Win};
use eframe::egui::{self, Color32, Rect, RichText, vec2};
use std::collections::{HashMap, HashSet};

/// What a drag on the map does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tool {
    Look, // moves the map
    Keep, // pins chunks: never taken
    Cut,  // picks chunks: taken too
    Erase,
}

/// The brush that marks all of a frame drawn on the map (the others are 1, 3, 5 chunks wide).
const FRAME: i32 = 3;

/// A chunk's mark by hand, as the steps keep it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hand {
    Rules, // no mark: as the rules decide
    Keep,
    Cut,
}

fn hand_of(keep: &HashSet<Pos>, cut: &HashSet<Pos>, at: Pos) -> Hand {
    if keep.contains(&at) {
        Hand::Keep
    } else if cut.contains(&at) {
        Hand::Cut
    } else {
        Hand::Rules
    }
}

fn set_hand(keep: &mut HashSet<Pos>, cut: &mut HashSet<Pos>, at: Pos, h: Hand) {
    keep.remove(&at);
    cut.remove(&at);
    match h {
        Hand::Keep => keep.insert(at),
        Hand::Cut => cut.insert(at),
        Hand::Rules => false,
    };
}

/// The trim's choices besides the marks by hand: the way and «Настроить», as a step keeps them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Choice {
    pub(super) set: Set,
    pub(super) own: Option<Set>,
    pub(super) all_dims: bool,
}

/// What a step was, for its words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum What {
    Mark(Tool), // the brush or a frame on the map
    Card(Tool), // a choice in a chunk's card
    Clear,      // «Сбросить отметки»
    Spare,      // «Не убирать важное»: the chunks picked by hand with something important left to the rules
    Way(Way),
    Tune, // a setting under «Настроить»
}

/// What a step changed, both ways: chunks as they were and became (only those that changed, in the dimension
/// numbered as `Win::dim`), or the choices before and after.
#[derive(Debug)]
pub(super) enum Change {
    Marks(usize, Vec<(Pos, Hand, Hand)>),
    Rules(Choice, Choice),
}

#[derive(Debug)]
struct Step {
    what: What,
    change: Change,
}

impl Step {
    fn chunks(&self) -> usize {
        match &self.change {
            Change::Marks(_, l) => l.len(),
            Change::Rules(..) => 0,
        }
    }
}

/// The steps of the trim's choices, one after another (Photoshop's history: a stroke of the brush is one step, so
/// is a slider dragged). Nothing of it is written anywhere: the trim itself is undone in the history of changes.
#[derive(Default)]
pub(super) struct History {
    steps: Vec<Step>,
    done: usize, // the steps before this are done; those from it were taken back and can be done again
    open: bool,  // the last step still grows: the brush is held, a slider dragged
}

/// The history keeps at most this many steps, and this many chunks in all of them (12 bytes each: about 6 MB if a
/// frame takes in half a million chunks); the oldest go first, the newest always stays.
const STEPS: usize = 100;
const CHUNKS: usize = 500_000;

impl History {
    /// A step taken: into the open one if it is the same kind of step in the same place, else a new one (the steps
    /// taken back can no longer be done again). `open`: it may still grow.
    pub(super) fn push(&mut self, what: What, change: Change, open: bool) {
        let merge = self.open
            && self.done == self.steps.len()
            && self.steps.last().is_some_and(|s| {
                s.what == what
                    && match (&s.change, &change) {
                        (Change::Marks(a, _), Change::Marks(b, _)) => a == b,
                        (Change::Rules(..), Change::Rules(..)) => true,
                        _ => false,
                    }
            });
        self.open = open;
        if let (true, Some(last)) = (merge, self.steps.last_mut()) {
            let back = match (&mut last.change, change) {
                (Change::Marks(_, list), Change::Marks(_, more)) => {
                    list.extend(more);
                    false
                }
                (Change::Rules(before, after), Change::Rules(_, now)) => {
                    *after = now;
                    *before == now // dragged back where it started: no step
                }
                _ => false,
            };
            if back {
                self.steps.pop();
                self.done = self.steps.len();
            }
            return;
        }
        self.steps.truncate(self.done);
        self.steps.push(Step { what, change });
        let mut chunks: usize = self.steps.iter().map(Step::chunks).sum();
        while self.steps.len() > STEPS || (chunks > CHUNKS && self.steps.len() > 1) {
            chunks -= self.steps.remove(0).chunks();
        }
        self.done = self.steps.len();
    }

    /// The step Ctrl+Z (`back`) or Ctrl+Y would take, if there is one.
    fn next(&self, back: bool) -> Option<&Step> {
        if back { self.done.checked_sub(1).and_then(|k| self.steps.get(k)) } else { self.steps.get(self.done) }
    }
}

/// A step taken back or again (or «Не убирать важное», «Показать»), said over the map for a moment, its chunks outlined
/// (in their dimension, `Win::dim`).
pub(super) struct Flash {
    pub(super) text: String,
    icon: Option<Icon>,
    since: f64,
    pub(super) area: Option<(usize, Pos, Pos)>,
}

/// How long the words of a step taken back stay (iD shows its own for two seconds), and how long they fade.
const FLASH: f64 = 2.5;
const FADE: f32 = 0.3;

impl Trim {
    /// Dimension `to` (`Win::dim`) is shown: the plan was the one before's; its marks by hand are kept for when it is
    /// shown again (not lost on a look at the Nether), and those of `to` come back.
    pub(in crate::world) fn new_dim(&mut self, to: usize) {
        self.cancel_frame();
        let marks = (std::mem::take(&mut self.rules.keep), std::mem::take(&mut self.rules.cut));
        if let Some(from) = self.shown
            && !(marks.0.is_empty() && marks.1.is_empty())
        {
            self.others.insert(from, marks);
        }
        (self.rules.keep, self.rules.cut) = self.others.remove(&to).unwrap_or_default();
        self.shown = Some(to);
        (self.plan, self.codes, self.changed) = (None, HashMap::new(), self.changed + 1);
    }

    pub(super) fn choice(&self) -> Choice {
        Choice { set: set_of(&self.rules), own: self.own, all_dims: self.all_dims }
    }

    /// Chunks marked by hand in the dimension shown: the step, `open` while the brush is held.
    fn marked(&mut self, what: What, list: Vec<(Pos, Hand, Hand)>, open: bool) {
        if list.is_empty() {
            return;
        }
        self.changed += 1;
        let dim = self.shown.unwrap_or(0);
        self.history.push(what, Change::Marks(dim, list), open);
    }
}

/// A chunk marked with `tool`, as a step keeps it: as it was and as it became; None: it was so already.
fn mark_step(r: &mut Rules, at: Pos, tool: Tool) -> Option<(Pos, Hand, Hand)> {
    let was = hand_of(&r.keep, &r.cut, at);
    mark_chunk(r, at, tool).then(|| (at, was, hand_of(&r.keep, &r.cut, at)))
}

/// The words of a step, after «Отменено:» and in the buttons' tips.
fn step_text(s: &Step) -> String {
    let n = s.chunks();
    match s.what {
        What::Mark(Tool::Keep) | What::Card(Tool::Keep) => t!("world_trim-step-keep", n = n),
        What::Mark(Tool::Cut) | What::Card(Tool::Cut) => t!("world_trim-step-cut", n = n),
        What::Mark(_) => t!("world_trim-step-erase", n = n),
        What::Card(_) => t!("world_trim-step-rules", n = n),
        What::Clear => t!("world_trim-step-clear"),
        What::Spare => t!("world_trim-step-spare", n = n),
        What::Way(k) => t!("world_trim-step-way", way = way_name(k)),
        What::Tune => t!("world_trim-step-tune"),
    }
}

impl Trim {
    /// Takes the last step back (`back`), or does again the one taken back last: the marks by hand (in their own
    /// dimension, shown or not), the way and «Настроить» as they were. The words of it, and the chunks it changed
    /// (their dimension, corners); the words alone when there is nothing to take.
    pub(super) fn step(&mut self, back: bool) -> (String, Option<(usize, Pos, Pos)>) {
        self.history.open = false;
        let Some(step) = self.history.next(back) else {
            let text = match (back, self.trimmed) {
                (true, true) => t!("world_trim-undo-trimmed"),
                (true, false) => t!("world_trim-undo.none"),
                (false, _) => t!("world_trim-redo.none"),
            };
            return (text, None);
        };
        let text = if back { t!("world_trim-undone", step = step_text(step)) } else { t!("world_trim-redone", step = step_text(step)) };
        let k = if back { self.history.done - 1 } else { self.history.done };
        self.history.done = if back { k } else { k + 1 };
        self.changed += 1;
        match &self.history.steps[k].change {
            Change::Rules(before, after) => {
                let c = if back { *before } else { *after };
                put(&mut self.rules, c.set);
                (self.own, self.all_dims) = (c.own, c.all_dims);
                (text, None)
            }
            Change::Marks(dim, list) => {
                let (keep, cut) = if self.shown == Some(*dim) {
                    (&mut self.rules.keep, &mut self.rules.cut)
                } else {
                    let e = self.others.entry(*dim).or_default();
                    (&mut e.0, &mut e.1)
                };
                // Back from the last chunk to the first: a chunk changed twice ends as it was before the first.
                if back {
                    list.iter().rev().for_each(|&(at, was, _)| set_hand(keep, cut, at, was));
                } else {
                    list.iter().for_each(|&(at, _, now)| set_hand(keep, cut, at, now));
                }
                (text, corners(list.iter().map(|c| c.0)).map(|(a, b)| (*dim, a, b)))
            }
        }
    }
}

/// Ctrl+Z (`back`) or Ctrl+Y: a step of the trim's choices taken back or done again, nothing written (`Trim::step`).
/// What changed is said over the map and its chunks outlined, on the trim's tab; the map goes to them when they are
/// out of sight, in their own dimension if it is another, as iD, the map editor of OpenStreetMap, does. `rect`: the map.
pub(in crate::world) fn undo(w: &mut Win, rect: Rect, back: bool, now: f64) {
    w.trim.cancel_frame();
    let had = w.trim.history.next(back).is_some();
    let (text, area) = w.trim.step(back);
    let icon = had.then_some(if back { Icon::Undo } else { Icon::Redo });
    w.trim.flash = Some(Flash { text, icon, since: now, area });
    if !had {
        return;
    }
    w.tab = Tab::Trim; // where the change is seen
    if let Some(m) = w.map.as_mut() {
        m.dirty = true;
    }
    let Some((dim, a, b)) = area else { return };
    let (x, z) = ((a.0 + b.0 + 1) as f64 * 8.0, (a.1 + b.1 + 1) as f64 * 8.0); // their middle, in blocks
    if dim != w.dim {
        let scale = w.map.as_ref().map_or(0.5, |m| m.view.scale);
        w.go = Some((dim, Some(View { x, z, scale })));
    } else if let Some(m) = w.map.as_mut()
        && !chunks_rect(m.view, rect, a, b).intersects(rect)
    {
        let scale = m.target().scale;
        m.go_to(crate::world::View { x, z, scale }, crate::world::map::FLY);
    }
}

/// The corners of the chunks (lowest x and z, highest x and z); None for none.
fn corners(chunks: impl Iterator<Item = Pos>) -> Option<(Pos, Pos)> {
    chunks.fold(None, |c, (x, z)| Some(c.map_or(((x, z), (x, z)), |(a, b): (Pos, Pos)| ((a.0.min(x), a.1.min(z)), (b.0.max(x), b.1.max(z))))))
}

/// «Не убирать важное»: the chunks picked by hand that the plan warns of (`cut::Plan::important`) are left to the rules
/// again, as one step: the rules keep each of them (players stayed there long, or it is near a mark or a find). Said
/// over the map for a moment, the chunks outlined, as a step taken back is.
pub(super) fn spare(t: &mut Trim, now: f64) {
    let Some(p) = &t.plan else { return };
    let list: Vec<(Pos, Hand, Hand)> = p.important().filter(|at| t.rules.cut.contains(at)).map(|at| (at, Hand::Cut, Hand::Rules)).collect();
    for (at, ..) in &list {
        t.rules.cut.remove(at);
    }
    let area = corners(list.iter().map(|c| c.0)).map(|(a, b)| (t.shown.unwrap_or(0), a, b));
    t.flash = Some(Flash { text: t!("world_trim-spared", n = list.len()), icon: Some(Icon::Pin), since: now, area });
    t.marked(What::Spare, list, false);
}

/// «Показать»: the map goes to the chunks picked by hand that the plan warns of, all of them in sight (no nearer than it
/// is, or than a block a point), and outlines them for a moment with how many there are. They keep the warning's orange
/// on the map (`draw::IMPORTANT`).
pub(super) fn show_important(w: &mut Win, now: f64) {
    let Some(p) = &w.trim.plan else { return };
    let Some((a, b)) = corners(p.important()) else { return };
    w.trim.flash = Some(Flash { text: t!("world_trim-shown", n = p.warned()), icon: None, since: now, area: Some((w.dim, a, b)) });
    if let Some(m) = w.map.as_mut() {
        let corner = (a.0 as f64 * 16.0, a.1 as f64 * 16.0);
        let v = crate::world::map::fit(w.trim.map_at, corner, ((b.0 - a.0 + 1) as f64 * 16.0, (b.1 - a.1 + 1) as f64 * 16.0));
        m.go_to(View { scale: v.scale.min(m.target().scale.max(1.0)), ..v }, crate::world::map::FLY);
    }
}

/// Whether a drag on the map marks chunks: a tool other than looking, on the trim's tab.
pub(in crate::world) fn painting(w: &Win) -> bool {
    w.tab == Tab::Trim && w.trim.tool != Tool::Look
}

pub(in crate::world) fn framing(w: &Win) -> bool {
    painting(w) && w.trim.brush == FRAME
}

pub(in crate::world) fn frame_target(t: &Trim, at: Pos) -> String {
    let text = |(x, z): Pos| t!("world_map-here", x = x, z = z);
    match t.anchor {
        None => text(at),
        Some(a) => format!("{} → {} ({} × {})", text(a), text(at), a.0.abs_diff(at.0) + 1, a.1.abs_diff(at.1) + 1),
    }
}

/// One history step per rectangle. Far apart corners can span millions of
/// empty chunks: only visit regions that exist for large frames.
fn mark(t: &mut Trim, (x0, z0): Pos, (x1, z1): Pos, open: bool, present: &HashSet<Pos>) {
    let mut list = Vec::new();
    let (left, right, top, bottom) = (x0.min(x1), x0.max(x1), z0.min(z1), z0.max(z1));
    let mut fill = |x0, x1, z0, z1| {
        for cx in x0..=x1 {
            for cz in z0..=z1 {
                list.extend(mark_step(&mut t.rules, (cx, cz), t.tool));
            }
        }
    };
    if (right as i64 - left as i64 + 1) * (bottom as i64 - top as i64 + 1) > CHUNKS as i64 {
        for &(rx, rz) in present {
            let (x, z) = (rx * 32, rz * 32);
            if x <= right && x + 31 >= left && z <= bottom && z + 31 >= top {
                fill(x.max(left), (x + 31).min(right), z.max(top), (z + 31).min(bottom));
            }
        }
    } else {
        fill(left, right, top, bottom);
    }
    t.marked(What::Mark(t.tool), list, open);
}

/// A drag or two separate clicks/keypresses, with the same inclusive endpoints.
pub(in crate::world) fn hand(t: &mut Trim, resp: &egui::Response, at: Option<Pos>, present: &HashSet<Pos>) {
    if t.brush == FRAME {
        let primary = egui::PointerButton::Primary;
        if resp.drag_started_by(primary) {
            t.cancel_frame();
            t.frame = at.map(|p| (p, p));
        }
        if resp.drag_stopped_by(primary) {
            if let Some((from, to)) = t.frame.take() {
                mark(t, from, at.unwrap_or(to), false, present);
            }
        } else if resp.clicked() && let Some(at) = at {
            if let Some(from) = t.anchor.take() {
                t.frame = None;
                mark(t, from, at, false, present);
            } else {
                t.anchor = Some(at);
                t.frame = Some((at, at));
            }
        } else if let Some(pos) = at && let Some((_, to)) = &mut t.frame
            && (t.anchor.is_some() || resp.dragged_by(primary))
        {
            *to = pos;
        }
    } else {
        // The right and the middle button move the map while marking (`map::map_ui`): only the left one marks.
        let down = resp.is_pointer_button_down_on() && resp.ctx.input(|i| i.pointer.primary_down());
        if (down || resp.clicked())
            && let Some(at) = at
        {
            let b = t.brush;
            mark(t, (at.0 - b, at.1 - b), (at.0 + b, at.1 + b), down, present);
        }
    }
}

/// Marking by hand, in the trim's side: the tools, the brush's size, how many are marked and «Сбросить отметки». A
/// stroke of the brush or a slider let go: the next change is a step of its own.
pub(super) fn tools(ui: &mut egui::Ui, t: &mut Trim) {
    caption(ui, &t!("world_trim-hand"));
    ui.horizontal_wrapped(|ui| {
        for (tool, icon, text) in [(Tool::Look, Icon::Search, t!("world_trim-tool-look")), (Tool::Keep, Icon::Pin, t!("world_trim-tool-keep")), (Tool::Cut, Icon::Trash, t!("world_trim-tool-cut")), (Tool::Erase, Icon::Refresh, t!("world_trim-tool-erase"))] {
            if chip_icon(ui, t.tool == tool, Some(icon), text).clicked() {
                t.cancel_frame();
                t.tool = tool;
            }
        }
    });
    if t.tool == Tool::Look {
        hint(ui, &t!("world_trim-hand.text"));
    } else {
        ui.horizontal(|ui| {
            ui.label(t!("world_trim-brush"));
            for (b, text) in [(0, "1".to_string()), (1, "3".to_string()), (2, "5".to_string()), (FRAME, t!("world_trim-brush-frame"))] {
                if chip(ui, t.brush == b, &text).clicked() {
                    t.cancel_frame();
                    t.brush = b;
                }
            }
        });
        if t.brush == FRAME {
            hint(ui, &t!("world_trim-brush-frame.tip"));
        }
    }
    if !t.rules.keep.is_empty() || !t.rules.cut.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t!("world_trim-hand-count", keep = t.rules.keep.len(), cut = t.rules.cut.len())).weak());
            if ui.add(egui::Button::new(t!("world_trim-hand-clear")).min_size(vec2(0.0, 28.0))).clicked() {
                t.cancel_frame();
                let keep = std::mem::take(&mut t.rules.keep).into_iter().map(|at| (at, Hand::Keep, Hand::Rules));
                let cut = std::mem::take(&mut t.rules.cut).into_iter().map(|at| (at, Hand::Cut, Hand::Rules));
                t.marked(What::Clear, keep.chain(cut).collect(), false);
            }
        });
    }
    if !ui.input(|i| i.pointer.any_down()) {
        t.history.open = false;
    }
}

/// A chunk pinned (`Tool::Keep`), picked (`Tool::Cut`) or left to the rules (`Tool::Erase`). True: that changed it.
pub(super) fn mark_chunk(r: &mut Rules, at: Pos, tool: Tool) -> bool {
    match tool {
        Tool::Keep => r.cut.remove(&at) | r.keep.insert(at),
        Tool::Cut => r.keep.remove(&at) | r.cut.insert(at),
        Tool::Erase => r.keep.remove(&at) | r.cut.remove(&at),
        Tool::Look => false,
    }
}

/// On the map: the frame being drawn, and the brush around the chunk under the pointer.
pub(in crate::world) fn draw_hand(w: &Win, painter: &egui::Painter, rect: Rect, view: View, under: Option<Pos>) {
    // The chunks a step taken back or again changed, outlined as the chunk clicked is, while its words are said.
    if let Some(f) = &w.trim.flash
        && let Some((_, a, b)) = f.area.filter(|a| a.0 == w.dim)
        && let Some(seen) = flash_seen(f, painter.ctx().input(|i| i.time))
    {
        let r = chunks_rect(view, rect, a, b);
        painter.rect_stroke(r, 1.0, egui::Stroke::new(4.0, Color32::from_black_alpha(190).gamma_multiply(seen)), egui::StrokeKind::Outside);
        painter.rect_stroke(r, 1.0, egui::Stroke::new(2.0, Color32::WHITE.gamma_multiply(seen)), egui::StrokeKind::Outside);
    }
    if let Some(((ax, az), (bx, bz))) = w.trim.frame {
        let r = chunks_rect(view, rect, (ax.min(bx), az.min(bz)), (ax.max(bx), az.max(bz)));
        painter.rect(r, 1.0, Color32::from_white_alpha(30), egui::Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);
    }
    if painting(w)
        && w.trim.brush != FRAME
        && let Some((cx, cz)) = under
    {
        let b = w.trim.brush;
        let side = (16.0 * (2 * b + 1) as f64 * view.scale) as f32;
        let corner = to_screen(view, rect, (cx - b) as f64 * 16.0, (cz - b) as f64 * 16.0);
        painter.rect_stroke(Rect::from_min_size(corner, vec2(side, side)), 1.0, egui::Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);
    }
}

/// «Отменить» and «Повторить», each with its arrow and, on hovering, the step it takes and its keys. True: back.
pub(super) fn undo_buttons(ui: &mut egui::Ui, t: &Trim) -> Option<bool> {
    let mut press = None;
    // On two lines where the map is narrow (the trim's, big text): not past the plate's width.
    ui.horizontal_wrapped(|ui| {
        for back in [true, false] {
            let (icon, text) = if back { (Icon::Undo, t!("world_trim-undo")) } else { (Icon::Redo, t!("world_trim-redo")) };
            let (cmd, z) = (egui::Modifiers::COMMAND, egui::Key::Z);
            let keys = if back { shortcut(cmd, z) } else { t!("world_trim-redo.keys", redo = shortcut(cmd, egui::Key::Y), also = shortcut(cmd | egui::Modifiers::SHIFT, z)) };
            let step = t.history.next(back);
            let tip = match step {
                Some(s) if back => t!("world_trim-undo.tip", step = step_text(s)),
                Some(s) => t!("world_trim-redo.tip", step = step_text(s)),
                None if back && t.trimmed => t!("world_trim-undo-trimmed"),
                None if back => t!("world_trim-undo.none"),
                None => t!("world_trim-redo.none"),
            };
            let shown = |ui: &mut egui::Ui| {
                ui.label(&tip);
                ui.label(RichText::new(&keys).weak());
            };
            let b = egui::Button::new((crate::ui::icons::atom(icon, 16.0), text)).min_size(vec2(0.0, 30.0));
            let b = ui.add_enabled(step.is_some(), b).tip_ui(shown).on_disabled_hover_ui(shown);
            b.ctx.accesskit_node_builder(b.id, |n| n.set_description(tip.as_str()));
            if b.clicked() {
                press = Some(back);
            }
        }
    });
    press
}

/// What a step taken back or again changed, for a moment: its words on a plate over the middle of the map's foot
/// (`above`: the top of its line), as iD flashes them in its own; its chunks outlined (`draw_hand`).
pub(in crate::world) fn flash(ui: &mut egui::Ui, w: &mut Win, rect: Rect, above: f32) {
    let now = ui.input(|i| i.time);
    let Some(f) = &w.trim.flash else { return };
    let Some(seen) = flash_seen(f, now) else {
        w.trim.flash = None;
        return;
    };
    // Still: woken when it starts to fade; fading: each frame, for a third of a second.
    if now - f.since < FLASH { ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(FLASH - (now - f.since))) } else { ui.ctx().request_repaint() }
    let was = ui.opacity();
    ui.multiply_opacity(seen);
    plate(
        ui,
        "trim-flash",
        |s| egui::pos2(rect.center().x - s.x / 2.0, above - s.y),
        |ui| {
            ui.horizontal(|ui| {
                if let Some(icon) = f.icon {
                    crate::ui::icons::show(ui, icon, 18.0, *GREEN);
                }
                ui.label(&f.text);
            })
        },
    );
    ui.set_opacity(was);
}

/// How much of a flash is seen at `now`: all of it, then fading out (at once if animations are off). None: gone.
fn flash_seen(f: &Flash, now: f64) -> Option<f32> {
    let fade = anim(FADE) as f64;
    let age = now - f.since;
    if age >= FLASH + fade {
        None
    } else if age <= FLASH {
        Some(1.0)
    } else {
        Some((1.0 - (age - FLASH) / fade) as f32)
    }
}

/// The trim's part of a chunk's card (`side::chunk_card`), on its tab: what the trim does with it and why, and
/// the choice for this one chunk: «Не трогать», «Убрать», or as the rules decide.
pub(in crate::world) fn card(ui: &mut egui::Ui, w: &mut Win, at: Pos) {
    if w.tab != Tab::Trim {
        return;
    }
    let t = &mut w.trim;
    ui.add_space(6.0);
    caption(ui, &t!("world-tab-trim"));
    if let Some(line) = here(t, true, at) {
        ui.add(egui::Label::new(line).wrap());
    }
    let now = if t.rules.keep.contains(&at) {
        Tool::Keep
    } else if t.rules.cut.contains(&at) {
        Tool::Cut
    } else {
        Tool::Erase
    };
    ui.horizontal_wrapped(|ui| {
        let choices = [
            (Tool::Keep, Icon::Pin, t!("world_trim-card-keep"), t!("world_trim-card-keep.tip")),
            (Tool::Cut, Icon::Trash, t!("world_trim-card-cut"), t!("world_trim-card-cut.tip")),
            (Tool::Erase, Icon::Sliders, t!("world_trim-card-rules"), t!("world_trim-card-rules.tip")),
        ];
        for (tool, icon, text, tip) in choices {
            if chip_icon(ui, now == tool, Some(icon), text).tip(tip).clicked() {
                let step = mark_step(&mut t.rules, at, tool);
                t.marked(What::Card(tool), step.into_iter().collect(), false);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::ways::way_of;
    use super::*;

    /// What a trim tells comes to its own world's window: another world opened meanwhile hears nothing of it. Once it is
    /// done, the chunks picked by hand in the dimension trimmed go and another dimension's picks stay (the map went there
    /// meanwhile); a trim that wrote nothing leaves the picks and the steps to take back as they were.
    #[test]
    fn a_trim_tells_its_own_world() {
        use crate::world::{Msg, cut};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("trim-news");
        for w in ["A", "B"] {
            std::fs::create_dir_all(root.join("saves").join(w).join("region")).unwrap();
            std::fs::write(root.join("saves").join(w).join("level.dat"), b"x").unwrap();
        }
        let (a, b) = (root.join("saves/A"), root.join("saves/B"));
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&b);
        app.world_msg(Msg::Step(a.clone(), 3, 10));
        assert_eq!(app.world.win.as_ref().unwrap().trim.trimming, None, "A's trim, B's window");
        app.world_msg(Msg::Step(b.clone(), 3, 10));
        assert_eq!(app.world.win.as_ref().unwrap().trim.trimming, Some((3, 10)));
        // The Nether's picks put aside, the Overworld's shown, a step to take back; the trim began in the Nether.
        let set = |app: &mut crate::App| {
            let t = &mut app.world.win.as_mut().unwrap().trim;
            t.new_dim(1);
            t.rules.cut.insert((5, 5));
            t.new_dim(0);
            let list = mark_step(&mut t.rules, (1, 1), Tool::Cut).into_iter().collect();
            t.marked(What::Mark(Tool::Cut), list, false);
            t.began = Some(1);
        };
        set(&mut app);
        app.world_trimmed(&b, cut::Done { stopped: true, ..Default::default() }, &[], 1.0);
        let t = &app.world.win.as_ref().unwrap().trim;
        assert!(t.rules.cut.contains(&(1, 1)) && t.others.get(&1).is_some_and(|o| o.1.contains(&(5, 5))), "nothing written: every pick stays");
        assert_eq!((t.history.steps.len(), t.trimming), (1, None), "and the step");
        assert!(t.result.as_ref().is_some_and(|r| !r.1), "a trim stopped is not told in green");
        set(&mut app);
        let one = crate::game::changes::Undo { dir: "saves/B/region".into(), old: Some("r.0.0.mca".into()), ..Default::default() };
        app.world.win.as_mut().unwrap().trim.others.get_mut(&1).unwrap().1.insert((33, 0));
        let mut removed = cut::Bits::default();
        removed.set(5 + 32 * 5);
        app.world_trimmed(&b, cut::Done { steps: vec![one], chunks: 1, removed: [((0, 0), removed)].into(), ..Default::default() }, &[], 2.0);
        let t = &app.world.win.as_ref().unwrap().trim;
        assert!(t.rules.cut.contains(&(1, 1)), "the Overworld was not trimmed: its pick stays");
        assert_eq!(t.others[&1].1, [(33, 0)].into(), "only the Nether pick actually removed goes");
        assert!(t.history.steps.is_empty(), "the world is another now");
        assert!(t.result.as_ref().is_some_and(|r| r.1));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The right and the middle button drag the map while a tool marks (`map::map_ui`): they mark nothing; the left one
    /// marks where it goes. In frames of egui over a map 32 chunks wide, a block a point.
    #[test]
    fn two_clicks_mark_the_same_signed_rectangle_as_one_drag() {
        let ctx = egui::Context::default();
        let mut t = Trim::default();
        t.new_dim(0);
        t.tool = Tool::Cut;
        t.brush = FRAME;
        let at = |x, z| egui::pos2(200. + x as f32 * 16., 200. + z as f32 * 16.);
        let (p, q) = (at(-1, -4), at(1, 2));
        let down = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let draw = |t: &mut Trim, events| {
            let mut out = ctx.run_ui(egui::RawInput { events, screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(512., 512.))), ..Default::default() }, |ui| {
                let r = ui.interact(ui.max_rect(), egui::Id::unique("frame"), egui::Sense::click_and_drag());
                let point = if r.drag_started() { ui.input(|i| i.pointer.press_origin()) } else { r.interact_pointer_pos().or(r.hover_pos()) };
                hand(t, &r, point.map(|p| (((p.x - 200.) / 16.) as i32, ((p.y - 200.) / 16.) as i32)), &HashSet::new());
            });
            out.textures_delta.clear();
        };
        draw(&mut t, vec![]);
        for pos in [q, p] { draw(&mut t, vec![egui::Event::PointerMoved(pos), down(pos, true), down(pos, false)]); }
        let wanted: HashSet<_> = (-1..=1).flat_map(|x| (-4..=2).map(move |z| (x, z))).collect();
        assert_eq!(t.rules.cut, wanted);
        t.step(true);
        assert!(t.rules.cut.is_empty());
        draw(&mut t, vec![egui::Event::PointerMoved(p), down(p, true)]);
        draw(&mut t, vec![egui::Event::PointerMoved(p + vec2(7., 0.))]);
        draw(&mut t, vec![egui::Event::PointerMoved(q)]);
        draw(&mut t, vec![down(q, false)]);
        assert_eq!(t.rules.cut, wanted);
    }

    #[test]
    fn only_the_left_button_marks() {
        let ctx = egui::Context::default();
        for (button, marks) in [(egui::PointerButton::Secondary, false), (egui::PointerButton::Middle, false), (egui::PointerButton::Primary, true)] {
            let mut t = Trim::default();
            t.new_dim(0);
            t.tool = Tool::Cut;
            let mut at = egui::pos2(40.0, 40.0);
            for k in 0..5 {
                let press = |pressed| egui::Event::PointerButton { pos: at, button, pressed, modifiers: Default::default() };
                let events = match k {
                    0 => vec![egui::Event::PointerMoved(at), press(true)],
                    4 => vec![press(false)],
                    _ => {
                        at.x += 40.0;
                        vec![egui::Event::PointerMoved(at)]
                    }
                };
                let mut out = ctx.run_ui(egui::RawInput { events, screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(512.0, 512.0))), ..Default::default() }, |ui| {
                    let resp = ui.interact(ui.max_rect(), egui::Id::unique("map"), egui::Sense::click_and_drag());
                    let p = resp.interact_pointer_pos().or(resp.hover_pos());
                    hand(&mut t, &resp, p.map(|p| ((p.x as i32) >> 4, (p.y as i32) >> 4)), &HashSet::new());
                });
                out.textures_delta.clear();
            }
            assert_eq!(!t.rules.cut.is_empty(), marks, "{button:?}: {:?}", t.rules.cut);
        }
    }

    /// A stroke of the brush over several frames is one step, a choice in a card another; Ctrl+Z takes them back
    /// newest first, saying which, and Ctrl+Y does them again; a new step after a step taken back cannot be redone.
    /// «Сбросить отметки» comes back whole.
    #[test]
    fn marks_back_and_again() {
        let mut t = Trim::default();
        t.new_dim(0);
        let stroke = |t: &mut Trim, chunks: &[Pos], tool: Tool, open: bool| {
            let list = chunks.iter().filter_map(|&at| mark_step(&mut t.rules, at, tool)).collect();
            t.marked(What::Mark(tool), list, open);
        };
        // Three frames of one stroke (the last chunk again: no change), then the brush let go.
        stroke(&mut t, &[(0, 0), (1, 0)], Tool::Keep, true);
        stroke(&mut t, &[(1, 0), (2, 1)], Tool::Keep, true);
        stroke(&mut t, &[(2, 1)], Tool::Keep, false);
        let card = mark_step(&mut t.rules, (1, 0), Tool::Cut);
        t.marked(What::Card(Tool::Cut), card.into_iter().collect(), false);
        assert_eq!(t.history.steps.len(), 2, "the stroke is one step, the card another");
        assert!(t.rules.cut.contains(&(1, 0)) && t.rules.keep.len() == 2);

        let (text, area) = t.step(true);
        assert_eq!(text, t!("world_trim-undone", step = t!("world_trim-step-cut", n = 1)));
        assert_eq!(area, Some((0, (1, 0), (1, 0))));
        assert!(t.rules.keep.contains(&(1, 0)) && t.rules.cut.is_empty(), "back to «Не трогать», as before the card");
        let (text, area) = t.step(true);
        assert_eq!(text, t!("world_trim-undone", step = t!("world_trim-step-keep", n = 3)));
        assert_eq!(area, Some((0, (0, 0), (2, 1))), "the corners of what the stroke changed");
        assert!(t.rules.keep.is_empty() && t.rules.cut.is_empty());
        assert_eq!(t.step(true), (t!("world_trim-undo.none"), None));

        let (text, _) = t.step(false);
        assert_eq!(text, t!("world_trim-redone", step = t!("world_trim-step-keep", n = 3)));
        assert_eq!(t.rules.keep.len(), 3);
        // A new step: the card taken back can no longer be done again.
        stroke(&mut t, &[(9, 9)], Tool::Cut, false);
        assert!(t.history.next(false).is_none() && t.history.steps.len() == 2);
        assert_eq!(t.step(false).0, t!("world_trim-redo.none"));

        // «Сбросить отметки» and back.
        let (keep, cut) = (t.rules.keep.clone(), t.rules.cut.clone());
        let all = std::mem::take(&mut t.rules.keep).into_iter().map(|at| (at, Hand::Keep, Hand::Rules));
        let list = all.chain(std::mem::take(&mut t.rules.cut).into_iter().map(|at| (at, Hand::Cut, Hand::Rules))).collect();
        t.marked(What::Clear, list, false);
        t.step(true);
        assert_eq!((t.rules.keep.clone(), t.rules.cut.clone()), (keep, cut));
        // After a trim the steps start again, and Ctrl+Z says where the trim is undone.
        (t.history, t.trimmed) = (History::default(), true);
        assert_eq!(t.step(true), (t!("world_trim-undo-trimmed"), None));
    }

    /// A slider dragged over several frames is one step, dropped if it is let go where it was taken; a way chosen is
    /// a step of its own; taking them back puts the way and «Настроить» as they were, the player's own way too.
    #[test]
    fn ways_and_settings_back() {
        let mut t = Trim::default();
        let start = t.choice();
        // As «Настроить» does it each frame of a drag.
        let drag = |t: &mut Trim, minutes: u32, open: bool| {
            let was = t.choice();
            t.rules.minutes = minutes;
            if way_of(&t.rules, t.far.0) == Way::Own {
                t.own = Some(set_of(&t.rules));
            }
            t.history.push(What::Tune, Change::Rules(was, t.choice()), open);
        };
        drag(&mut t, 3, true);
        drag(&mut t, 5, false);
        assert_eq!(t.history.steps.len(), 1, "one drag, one step");
        let own = t.choice();
        drag(&mut t, 15, true);
        drag(&mut t, 5, false);
        assert_eq!(t.history.steps.len(), 1, "let go where it was taken: no step");
        assert_eq!(t.choice(), own);
        let was = t.choice();
        put(&mut t.rules, Way::Gentle.set(t.far.0).unwrap());
        t.history.push(What::Way(Way::Gentle), Change::Rules(was, t.choice()), false);
        assert_eq!(t.step(true).0, t!("world_trim-undone", step = t!("world_trim-step-way", way = t!("world_trim-way-gentle"))));
        assert_eq!(t.choice(), own);
        assert_eq!(way_of(&t.rules, t.far.0), Way::Own);
        assert_eq!(t.step(true).0, t!("world_trim-undone", step = t!("world_trim-step-tune")));
        assert_eq!((t.choice().set, way_of(&t.rules, t.far.0)), (start.set, Way::Usual));
        t.step(false);
        t.step(false);
        assert_eq!(way_of(&t.rules, t.far.0), Way::Gentle);
    }

    /// The marks by hand of a dimension wait while another is shown (they were lost on a look at the Nether); a
    /// step of the dimension not shown is taken back in its own marks, and says where it was.
    #[test]
    fn marks_of_each_dimension() {
        let mut t = Trim::default();
        t.new_dim(0);
        let one = |t: &mut Trim, at: Pos, tool: Tool| {
            let s = mark_step(&mut t.rules, at, tool);
            t.marked(What::Card(tool), s.into_iter().collect(), false);
        };
        one(&mut t, (5, 5), Tool::Keep);
        t.new_dim(1);
        assert!(t.rules.keep.is_empty(), "the Nether has marks of its own");
        one(&mut t, (7, 7), Tool::Cut);
        assert_eq!(t.step(true).1, Some((1, (7, 7), (7, 7))));
        assert!(t.rules.cut.is_empty());
        assert_eq!(t.step(true).1, Some((0, (5, 5), (5, 5))), "taken back in the Overworld, not shown");
        assert!(t.others.get(&0).is_none_or(|(k, _)| k.is_empty()));
        t.step(false);
        t.new_dim(0);
        assert!(t.rules.keep.contains(&(5, 5)), "done again there, and shown when it is");
        assert!(!t.others.contains_key(&1), "the Nether has no marks left to keep");
    }

    /// The history keeps the newest steps: at most `STEPS`, and at most `CHUNKS` chunks in all, but always the last.
    #[test]
    fn the_history_stays_small() {
        let mut h = History::default();
        let one = |k: i32| Change::Marks(0, vec![((k, 0), Hand::Rules, Hand::Keep)]);
        for k in 0..(STEPS as i32 + 50) {
            h.push(What::Mark(Tool::Keep), one(k), false);
        }
        assert_eq!((h.steps.len(), h.done), (STEPS, STEPS));
        assert!(matches!(&h.steps[0].change, Change::Marks(_, l) if l[0].0 == (50, 0)), "the oldest went");
        let big = (0..CHUNKS as i32 + 10).map(|k| ((k, 1), Hand::Rules, Hand::Cut)).collect();
        h.push(What::Mark(Tool::Cut), Change::Marks(0, big), false);
        assert_eq!((h.steps.len(), h.done), (1, 1), "one frame bigger than all: kept alone");
        assert_eq!(std::mem::size_of::<(Pos, Hand, Hand)>(), 12);
    }
}
