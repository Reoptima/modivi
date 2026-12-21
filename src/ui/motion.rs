//! The playful touches of the window (`play`): motion that only feels nice and says nothing new — a springy switch, a
//! tab light that stretches after a click, a tick that draws itself, sparks once everything is fixed, a wait of
//! chunks. They come only in answer to what the player did or waited for; nothing moves by itself while the window
//! idles, and frames are asked for only while something moves. Their own switch in «Настройки» → «Вид» turns them
//! off (`Look::playful`), and so does what stills all motion (`calm`). What explains a change asks `anim` instead and
//! stays with them off.

use super::{ACCENT, GREEN, calm, ease, mix};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, WidgetInfo, accesskit, vec2};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// The playful touches, as picked in «Настройки» → «Вид» (on unless switched off): set by `Look::apply`.
static PLAYFUL: AtomicBool = AtomicBool::new(true);

// How long the playful touches last: the more often a thing is done, the shorter and quieter its motion.
/// A tick drawing itself.
pub const TAP: f32 = 0.12;
/// A chosen chip's or card's frame snapping on; a card's icon lifting under the pointer.
pub const SNAP: f32 = 0.15;
/// A switch's knob, the light under a chosen tab.
pub const SPRING: f32 = 0.26;
/// A count, a message, a version that changed.
pub const POP: f32 = 0.25;
/// The end of a job: everything fixed, room freed; the logo's wave of letters.
pub const CHEER: f32 = 0.6;
/// A question's window rising into place as it opens; the icon of a menu row picked hopping.
pub const RISE: f32 = 0.2;
/// An answer to the pointer: the gear turning as it comes on, «Вернуть»'s arrow going back; a button pressed before
/// its time shaking its head.
pub const NUDGE: f32 = 0.3;

/// Puts the switch of «Настройки» → «Вид» into the window.
pub(super) fn set(on: bool) {
    PLAYFUL.store(on, Relaxed);
}

/// Whether the playful touches are on: their switch, and no call for calm (less motion, or the system's animation
/// effects off), which stills everything.
pub fn playful() -> bool {
    !calm() && PLAYFUL.load(Relaxed)
}

/// How long a playful touch lasts: `secs`, or nothing when they are off (`playful`).
pub fn play(secs: f32) -> f32 {
    lasts(secs, calm(), Some(PLAYFUL.load(Relaxed)))
}

/// How long a motion lasts: none with calm; a playful one (`playful` Some) also none with its switch off. One rule for
/// `anim` (None: it explains) and `play`.
pub(super) fn lasts(secs: f32, calm: bool, playful: Option<bool>) -> f32 {
    if calm || playful == Some(false) { 0.0 } else { secs }
}

/// A playful motion's way, 0..1 eased to its end: a little past it and back (a spring, about a tenth), or plainly when
/// the playful touches are off. For where a small thing is and how big, never for a colour or how see-through.
pub fn spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if playful() { egui::emath::easing::back_out(t) } else { ease(t) }
}

/// Starts a one-off motion under `id` (a count that hops, a pick snapping on): `kicked` tells how far it is.
pub fn kick(ctx: &egui::Context, id: egui::Id) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(id.with("kick"), now));
}

/// How far (0..1) the motion `kick` started under `id` has come, `secs` long (a `play`): None before one, once it is
/// over (and then nothing of it is kept) or with the playful touches off. Asks for frames only while it goes.
pub fn kicked(ctx: &egui::Context, id: egui::Id, secs: f32) -> Option<f32> {
    let key = id.with("kick");
    let since = ctx.data(|d| d.get_temp::<f64>(key))?;
    let age = (ctx.input(|i| i.time) - since) as f32;
    if secs <= 0.0 || age >= secs {
        ctx.data_mut(|d| d.remove::<f64>(key));
        return None;
    }
    ctx.request_repaint();
    Some((age / secs).max(0.0))
}

/// How high (points) a card's icon or picture is lifted while the pointer is `over` the card (kept under `id`): 2,
/// coming up with a little spring (`SNAP`); 0 with the playful touches off. «Ещё», the worlds on the first page.
pub fn lifted(ctx: &egui::Context, id: egui::Id, over: bool) -> f32 {
    if !playful() {
        return 0.0;
    }
    2.0 * ctx.animate_bool_with_time_and_easing(id.with("lift"), over, SNAP, egui::emath::easing::back_out)
}

/// A button whose icon moves once as the pointer comes onto it (`NUDGE` long, playful): `add` makes the button, given
/// how far (0..1) that motion has come, None while still. A button is drawn before it is known whether the pointer is
/// on it, so the motion starts the frame after. Only the pointer: the keyboard's focus moving (Tab) is too frequent.
pub fn turning(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui, Option<f32>) -> egui::Response) -> egui::Response {
    let id = ui.next_auto_id().with("turning");
    let k = kicked(ui.ctx(), id, play(NUDGE));
    let resp = add(ui, k);
    if changed(ui.ctx(), id, &resp.hovered()) == Some(false) && playful() {
        kick(ui.ctx(), id);
        ui.ctx().request_repaint();
    }
    resp
}

/// What was kept under `id`, in the frame `value` becomes another; None while it stays, and the first time it is seen:
/// a page just opened shows what is, without motion.
pub fn changed<T: Clone + PartialEq + Send + Sync + 'static>(ctx: &egui::Context, id: egui::Id, value: &T) -> Option<T> {
    let key = id.with("was");
    let was = ctx.data(|d| d.get_temp::<T>(key));
    if was.as_ref() == Some(value) {
        return None;
    }
    ctx.data_mut(|d| d.insert_temp(key, value.clone()));
    was
}

/// Where a light under a chosen item is (`target`, along one axis), gliding there in `secs` when it moves: it explains
/// where the choice went (`anim`). Playful, the edge on the side it goes leads and the other follows, so it stretches
/// and settles (Material's elastic tab indicator); else both edges go together. A first call puts it at `target`.
pub fn slide(ctx: &egui::Context, id: egui::Id, target: egui::Rangef, secs: f32) -> egui::Rangef {
    let now = ctx.input(|i| i.time);
    let secs = super::anim(secs);
    let (from, to, since) = match ctx.data(|d| d.get_temp::<(egui::Rangef, egui::Rangef, f64)>(id)) {
        Some(was) if was.1 == target => was,
        Some((from, to, since)) => (slid(from, to, (now - since) as f32, secs), target, now),
        None => (target, target, now),
    };
    ctx.data_mut(|d| d.insert_temp(id, (from, to, since)));
    let age = (now - since) as f32;
    if age < secs {
        ctx.request_repaint();
    }
    slid(from, to, age, secs)
}

/// The light `age` seconds into its way from `from` to `to` (see `slide`).
fn slid(from: egui::Rangef, to: egui::Rangef, age: f32, secs: f32) -> egui::Rangef {
    if secs <= 0.0 {
        return to;
    }
    let lead = if playful() { 0.55 } else { 1.0 };
    let (min_k, max_k) = if to.min > from.min { (age / secs, age / (secs * lead)) } else { (age / (secs * lead), age / secs) };
    egui::Rangef::new(egui::lerp(from.min..=to.min, ease(min_k)), egui::lerp(from.max..=to.max, ease(max_k)))
}

/// How much bigger, in points, the frame of a pick is drawn while it snaps on after a click on it (`kick` under
/// `id`): from 4 to its place, a little past it on the way (a spring), as the frame of a chunk on the world's map.
/// None while still, or not `picked`.
pub fn snap(ctx: &egui::Context, id: egui::Id, picked: bool) -> Option<f32> {
    kicked(ctx, id, play(SNAP)).filter(|_| picked).map(|k| 4.0 * (1.0 - spring(k)))
}

/// A line through `points` drawn `k` (0..1) of its length: a tick that draws itself as `k` grows.
pub fn along(p: &egui::Painter, points: &[Pos2], k: f32, stroke: egui::Stroke) {
    let line = drawn(points, k);
    if line.len() > 1 {
        p.add(egui::Shape::line(line, stroke));
    }
}

/// The part of the line through `points` that is `k` of its length.
fn drawn(points: &[Pos2], k: f32) -> Vec<Pos2> {
    let mut left = points.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() * k.clamp(0.0, 1.0);
    let mut line: Vec<Pos2> = points.iter().take(1).copied().collect();
    for w in points.windows(2) {
        let len = w[0].distance(w[1]);
        if left <= 0.0 || len <= 0.0 {
            break;
        }
        line.push(w[0] + (w[1] - w[0]) * (left / len).min(1.0));
        left -= len;
    }
    line
}

/// Words going from `old` to `new` in `rect` (`k` from 0 to 1): the old leave upwards and fade, the new come in from
/// below, as the count on the first page rolls. One font size, so no new letters go into the font texture.
#[allow(clippy::too_many_arguments)] // a text's place, both texts, the way and the look
pub fn roll(p: &egui::Painter, rect: Rect, align: Align2, old: &str, new: &str, k: f32, font: &FontId, color: Color32) {
    let p = p.with_clip_rect(rect.intersect(p.clip_rect()));
    let (at, e, dy) = (align.pos_in_rect(&rect), ease(k), rect.height());
    p.text(at - vec2(0.0, dy * e), align, old, font.clone(), color.gamma_multiply(1.0 - e));
    p.text(at + vec2(0.0, dy * (1.0 - e)), align, new, font.clone(), color.gamma_multiply(e));
}

/// The playful wait: a little square of nine chunks filling in from the middle round, as the game's own screen does
/// while a world is made, then emptying again (1.6 s a round). It moves only while the wait shows, as egui's spinner.
pub(super) fn chunks(ui: &mut egui::Ui) -> egui::Response {
    let size = ui.style().spacing.interact_size.y;
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    resp.widget_info(|| WidgetInfo::new(accesskit::Role::ProgressIndicator));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    ui.ctx().request_repaint();
    // The order the game fills them in: the middle, then round it.
    const ORDER: [(f32, f32); 9] = [(1.0, 1.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0), (0.0, 2.0), (0.0, 1.0), (0.0, 0.0)];
    let cycle = 1.6;
    let phase = (ui.input(|i| i.time) % cycle / cycle) as f32; // filling for 0.7 of it, full, then emptying
    let (cell, gap) = (4.6, 1.4);
    let o = rect.center() - vec2(cell * 1.5 + gap, cell * 1.5 + gap);
    let p = ui.painter();
    let v = ui.visuals();
    let back = cell * 3.0 + gap * 4.0;
    p.rect_filled(Rect::from_center_size(rect.center(), vec2(back, back)), 3.0, v.extreme_bg_color);
    if super::contrast() {
        p.rect_stroke(Rect::from_center_size(rect.center(), vec2(back, back)), 3.0, v.widgets.inactive.bg_stroke, egui::StrokeKind::Outside);
    }
    for (k, (x, y)) in ORDER.iter().enumerate() {
        let at = k as f32 / 9.0 * 0.7;
        let filled = ((phase - at) / 0.08).clamp(0.0, 1.0) * (1.0 - ((phase - 0.85) / 0.15).clamp(0.0, 1.0));
        let r = Rect::from_min_size(o + vec2(x * (cell + gap), y * (cell + gap)), vec2(cell, cell));
        let r = Rect::from_center_size(r.center(), r.size() * (0.55 + 0.45 * egui::emath::easing::back_out(filled)));
        let green = if (*x + *y) as i32 % 2 == 0 { ACCENT } else { *GREEN };
        p.rect_filled(r, 1.0, mix(v.widgets.inactive.weak_bg_fill, green, filled));
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The playful touches stop with their switch off and with calm; what explains a change stops only with calm.
    #[test]
    fn playful_touches_have_their_own_switch() {
        assert_eq!(lasts(0.3, false, Some(true)), 0.3, "on");
        assert_eq!(lasts(0.3, false, Some(false)), 0.0, "playful, switched off");
        assert_eq!(lasts(0.3, true, Some(true)), 0.0, "playful, less motion");
        assert_eq!(lasts(0.3, false, None), 0.3, "explaining, the playful ones switched off or not");
        assert_eq!(lasts(0.3, true, None), 0.0, "explaining, less motion");
    }

    /// A line drawn a part of its way ends that far along it; drawn whole, it is the line.
    #[test]
    fn a_tick_draws_itself() {
        let pts = [egui::pos2(0.0, 0.0), egui::pos2(3.0, 4.0), egui::pos2(3.0, 9.0)]; // 5 + 5 long
        assert_eq!(drawn(&pts, 0.0), vec![pts[0]], "nothing yet");
        assert_eq!(drawn(&pts, 0.5).last().copied(), Some(pts[1]));
        assert_eq!(drawn(&pts, 0.75).last().copied(), Some(egui::pos2(3.0, 6.5)));
        assert_eq!(drawn(&pts, 1.0), pts.to_vec());
    }
}
