//! The `@mod` filter of the world's search as the window shows it (whom things come from: `owners.rs`): the mods offered
//! after `@`, the funnel at the end of the field with its list of mods to tick, and the chips under the field. They all
//! only change the field's words: what is typed is the filter's one state, for the eyes, the mouse and a screen reader
//! alike, and it can be copied and taken back as any words.

use super::owners::{Filter, One, Owners};
use super::stack::Stack;
use super::thing_icons::Icons;
use crate::matching;
use crate::ui::suggest::{Offer, mod_icon};
use crate::ui::{GREEN, Icon, Roomy, Tip, chosen_fill, grouped, name_for_reader, tick};
use eframe::egui::{self, Pos2, Rect, RichText, Sense, WidgetInfo, accesskit, pos2, vec2};

/// The picture of one of them: a mod's icon if the list of mods has loaded it, else its first letter; the game's, a grass
/// block from the world's pictures of things.
pub(super) fn paint(p: &egui::Painter, rect: Rect, icons: &Icons, one: &One) {
    if one.game {
        icons.paint(p, rect, &Stack { id: "minecraft:grass_block".to_string(), n: 1, ..Default::default() }, &one.name);
    } else {
        mod_icon(p, rect, &one.icon, &one.name);
    }
}

/// The lines offered after `@` (`typed` the letters after it), and which of `Owners::list` each is.
pub(super) fn offers(owners: &Owners, typed: &str) -> (Vec<usize>, Vec<Offer>) {
    let ks = owners.offered(typed);
    let offers = ks.iter().map(|&k| &owners.list[k]).map(|o| Offer { name: o.name.clone(), word: o.word.clone(), n: o.n }).collect();
    (ks, offers)
}

/// "+2": how many more mods than the first one the funnel keeps to.
fn plus(ui: &egui::Ui, more: usize) -> Option<std::sync::Arc<egui::Galley>> {
    (more > 0).then(|| ui.painter().layout_no_wrap(format!("+{more}"), egui::FontId::proportional(12.5), ui.visuals().text_color()))
}

/// How wide the funnel is: the field leaves it this much room at its right end.
pub(super) fn funnel_width(ui: &egui::Ui, kept: &[usize]) -> f32 {
    24.0 + plus(ui, kept.len().saturating_sub(1)).map_or(0.0, |g| g.size().x + 2.0)
}

/// The funnel at the right end of the field (`field` its rect): it opens the mods to keep to (`ticks`). Keeping to some,
/// it shows the first one's picture, and "+2" for the others.
pub(super) fn funnel(ui: &mut egui::Ui, id: egui::Id, field: Rect, kept: &[usize], owners: &Owners, icons: &Icons, open: bool) -> egui::Response {
    let plus = plus(ui, kept.len().saturating_sub(1));
    let width = funnel_width(ui, kept);
    let rect = Rect::from_min_size(pos2(field.right() - 4.0 - width, field.center().y - 12.0), vec2(width, 24.0));
    let resp = ui.interact(rect, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let name = match kept.first() {
        Some(&k) => t!("world_find-funnel-of", name = owners.list[k].name.as_str()),
        None => t!("world_find-funnel"),
    };
    resp.widget_info(|| WidgetInfo::labeled(accesskit::Role::Button, true, &name));
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_expanded(open));
    let v = ui.visuals().clone();
    if open {
        ui.painter().rect_filled(rect, 5.0, chosen_fill(&v));
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 5.0, v.widgets.hovered.weak_bg_fill);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 5.0, v.selection.stroke, egui::StrokeKind::Inside);
    }
    let square = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(16.0, 16.0));
    match kept.first() {
        Some(&k) => paint(ui.painter(), square, icons, &owners.list[k]),
        None => crate::ui::icons::paint(ui.painter(), square, Icon::Funnel, if open { *GREEN } else { v.text_color() }),
    }
    if let Some(g) = plus {
        ui.painter().galley(pos2(rect.left() + 22.0, rect.center().y - g.size().y / 2.0), g, v.text_color());
    }
    // Its tip would cover the list it opened.
    if open { resp } else { resp.tip(name) }
}

/// The mods to keep to, beside the list (`at` its top left): a tick for each that something found would come from (the
/// game first, then by how much) and for each kept to already, «Убрать фильтр» under them. It closes on a click outside it,
/// but for one on the funnel (`funnel`), which opens and closes it itself. Returns the new words when a tick changed them.
pub(super) fn ticks(ui: &egui::Ui, at: Pos2, text: &str, owners: &Owners, icons: &Icons, open: &mut bool, funnel: &egui::Response) -> Option<String> {
    let kept = owners.kept(text);
    let mut list = owners.offered("");
    let gone: Vec<usize> = kept.iter().copied().filter(|k| !list.contains(k)).collect();
    list.extend(gone);
    let mut new = None;
    let shown = egui::Area::new(egui::Id::unique("world-find-ticks")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).inner_margin(10).show(ui, |ui| {
            ui.set_width(280.0);
            ui.label(RichText::new(t!("world_find-ticks")).strong());
            crate::ui::hint(ui, &t!("world_find-ticks.text"));
            ui.add_space(4.0);
            if list.is_empty() {
                crate::ui::hint(ui, &t!("world_find-none"));
            }
            egui::ScrollArea::vertical().max_height(320.0).roomy(ui, |ui| {
                for &k in &list {
                    let one = &owners.list[k];
                    let mut on = kept.contains(&k);
                    let pic = egui::Atom::paint(vec2(18.0, 18.0), move |ui, args| paint(ui.painter(), args.rect, icons, one));
                    let resp = tick(ui, &mut on, (pic, one.name.as_str(), egui::Atom::grow(), RichText::new(grouped(one.n)).weak()));
                    name_for_reader(&resp, || format!("{}, {}", one.name, one.n));
                    if resp.changed() {
                        new = Some(if on { owners.keep(text, k) } else { owners.unkeep(text, k) });
                    }
                }
            });
            if text.contains('@') {
                ui.add_space(4.0);
                if ui.button(t!("world_find-unfilter")).clicked() {
                    new = Some(matching::without_mods(text));
                }
            }
        });
    });
    crate::ui::suggest::over(ui, shown.response.layer_id);
    if shown.response.clicked_elsewhere() && !funnel.clicked() {
        *open = false;
    }
    new
}

/// Under the field, while `@` keeps to some mods or keeps some out: «Только из мода:» and «Без мода:», a chip for each
/// filter typed (its mod's picture and name, or the word typed when it means none) with a cross that takes it away.
/// Returns the new words when a cross was clicked, and the crosses (stops of Tab that keep the list open).
pub(super) fn chips(ui: &mut egui::Ui, text: &str, owners: &Owners, icons: &Icons) -> (Option<String>, Vec<egui::Id>) {
    let filters = owners.filters(text);
    let (mut new, mut stops) = (None, Vec::new());
    for not in [false, true] {
        let these: Vec<&Filter> = filters.iter().filter(|f| f.not == not).collect();
        if these.is_empty() {
            continue;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(if not { t!("world_find-without-mods") } else { t!("world_find-only-mods") }).weak());
            for f in these {
                let names: Vec<&str> = f.meant.iter().map(|&k| owners.list[k].name.as_str()).collect();
                let label = match names.len() {
                    0 => text[f.at.clone()].trim_start_matches('-').to_string(),
                    1 | 2 => names.join(", "),
                    n => format!("{}, {} +{}", names[0], names[1], n - 2),
                };
                let cross = chip(ui, &label, f.meant.first().map(|&k| &owners.list[k]), icons, not);
                stops.push(cross.id);
                if cross.clicked() {
                    new = Some(matching::put(text, f.at.clone(), ""));
                }
            }
        });
    }
    (new, stops)
}

/// A chip: the mod's picture, its name, a cross; green where it keeps to the mod. Returns the cross.
fn chip(ui: &mut egui::Ui, label: &str, one: Option<&One>, icons: &Icons, not: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let (fill, edge) = if not { (egui::Color32::TRANSPARENT, v.widgets.inactive.bg_stroke.color) } else { (chosen_fill(&v), *GREEN) };
    let frame = egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, edge)).corner_radius(12.0).inner_margin(egui::Margin { left: 6, right: 3, top: 2, bottom: 2 });
    frame
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if let Some(one) = one {
                let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                paint(ui.painter(), r, icons, one);
            }
            ui.label(label);
            let (r, cross) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
            let cross = cross.on_hover_cursor(egui::CursorIcon::PointingHand);
            let name = t!("world_find-unfilter-one", name = label);
            cross.widget_info(|| WidgetInfo::labeled(accesskit::Role::Button, true, &name));
            if cross.hovered() || cross.has_focus() {
                ui.painter().circle_filled(r.center(), 9.0, v.widgets.hovered.weak_bg_fill);
            }
            if cross.has_focus() {
                ui.painter().circle_stroke(r.center(), 9.0, v.selection.stroke);
            }
            crate::ui::icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(12.0, 12.0)), Icon::Close, v.text_color());
            cross.tip(name)
        })
        .inner
}

/// What to say when `@` keeps to a mod that is not there, or to mods nothing in the world comes from (`nothing`: the list
/// shows no line of its own, and nothing but filters is typed).
pub(super) fn missing(text: &str, owners: &Owners, nothing: bool) -> Option<String> {
    let filters = owners.filters(text);
    if let Some(f) = filters.iter().find(|f| !f.not && f.meant.is_empty()) {
        return Some(t!("world_find-no-mod", name = text[f.at.clone()].trim_start_matches('@')));
    }
    let names: Vec<&str> = owners.kept(text).into_iter().map(|k| owners.list[k].name.as_str()).collect();
    (nothing && !names.is_empty() && matching::without_mods(text).is_empty()).then(|| t!("world_find-mod-empty", name = names.join(", ")))
}
