//! «Место на диске» on screen: the bar of groups, what can be freed, the mods' settings that fill the disk and the
//! scheme of far land, every part by group, other launchers; and the same for one world inside its window.

use crate::apply::Fix;
use crate::game::space::*;
use crate::game::{model, prefs};
use crate::ui::*;
use crate::world::copies_all_view::{Came, Copies};
use crate::{App, Msg, Tab};
use eframe::egui::{self, Button, Color32, RichText, vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Seconds the main button of a question waits, so that what it does is read first (as when saving mods' settings).
const WAIT: f64 = 3.0;

/// The screen's state; `App::space`.
#[derive(Default)]
pub struct Space {
    counted: Option<Box<Counted>>,
    counting: bool,
    pending: Option<bool>, // a request during a count, true if the cache must be bypassed
    asked: f64,   // when the last count was started (the window's seconds)
    pub(crate) again: bool, // count again when the batch running now is done
    ticks: HashMap<PathBuf, bool>, // the player's own ticks in «Можно освободить»
    ask: Option<Ask>,
    picks: HashMap<Knob, Option<u64>>, // a value picked for a mod's setting, not written yet
    leave: bool,                       // the world's window closes: the mod's settings were opened from it
    pub(crate) copies: Copies,         // «Копии миров», unfolded
}

impl Space {
    /// The count of the game shown, if there is one.
    fn of(&self, root: &Path) -> Option<&Counted> {
        self.counted.as_deref().filter(|c| c.root == root)
    }

    /// Whether a window of this screen is open (the tour waits for it).
    pub fn asking(&self) -> bool {
        self.ask.is_some() || self.copies.asking()
    }

    /// What the question open now would do.
    #[cfg(test)]
    pub fn asked(&self) -> Option<&[Fix]> {
        self.ask.as_ref().map(|a| &a.fixes[..])
    }

    fn ticked(&self, p: &Part) -> bool {
        self.ticks.get(&p.path).copied().unwrap_or_else(|| p.ticked())
    }

    /// Once after «Открыть настройки мода» in a world's window: the window closes, so the mod's settings show.
    pub fn leave_world(&mut self) -> bool {
        std::mem::take(&mut self.leave)
    }
}

pub enum Event {
    Counted(Box<Counted>),
    Copies(Box<Came>),
}

/// A question before something is done, whose button waits a few seconds.
struct Ask {
    title: String,
    text: String,
    warn: Vec<(String, String)>, // read before the rest: a headline, if any, and what it says
    rows: Vec<(String, String, u64)>, // what, what happens after, bytes
    fixes: Vec<Fix>,
    ok: String,
    deleting: Option<Waiting>, // deleting for good, which the game must be closed for, and its kind (whose wait can be
                                // switched off); None: a setting written
    always: bool, // it waits whatever was switched off
    opened: f64,
    at: Option<crate::own_server::Server>, // a server's folder («Свой сервер»), not the game
}

fn group_name(g: Group) -> String {
    match g {
        Group::Worlds => t!("space-group-worlds"),
        Group::Caches => t!("space-group-caches"),
        Group::Build => t!("space-group-build"),
        Group::Game => t!("space-group-game"),
        Group::Yours => t!("space-group-yours"),
        Group::Logs => t!("space-group-logs"),
        Group::Modivi => t!("space-group-modivi"),
        Group::Other => t!("space-group-other"),
    }
}

fn group_color(g: Group) -> Color32 {
    match g {
        Group::Worlds => *BLUE,
        Group::Caches => *ORANGE,
        Group::Build => ACCENT,
        Group::Game => *PURPLE,
        Group::Yours => *TEAL,
        Group::Logs => *PINK,
        Group::Modivi => *OLIVE,
        Group::Other => *GRAY,
    }
}

fn dim_name(id: &str) -> String {
    match id {
        "minecraft:overworld" => t!("space-dim-overworld"),
        "minecraft:the_nether" => t!("space-dim-nether"),
        "minecraft:the_end" => t!("space-dim-end"),
        _ => id.to_string(),
    }
}

/// A part's name in a row.
fn title(p: &Part) -> String {
    use What::*;
    match p.what {
        World | Other => p.name.clone(),
        Mods => t!("space-what-mods"),
        Packs => t!("space-what-packs"),
        Shaders => t!("space-what-shaders"),
        Config => t!("space-what-config"),
        Versions => t!("space-what-versions"),
        Libraries => t!("space-what-libraries"),
        Assets => t!("space-what-assets"),
        Runtime => t!("space-what-runtime"),
        Launcher => t!("space-what-launcher"),
        Screenshots => t!("space-what-screenshots"),
        XaeroMap => t!("space-what-xaero-map"),
        XaeroPoints => t!("space-what-xaero-points"),
        JourneyMap => t!("space-what-journeymap"),
        Logs => t!("space-what-logs"),
        OldLogs => t!("space-what-old-logs"),
        Crashes => t!("space-what-crashes"),
        OldCrashes => t!("space-what-old-crashes"),
        Backups => t!("space-what-backups"),
        OldBackups => t!("space-what-old-backups"),
        Icons => t!("space-what-icons"),
        Downloads => t!("space-what-downloads"),
        Modivi => t!("space-what-modivi"),
        Voxy => t!("space-what-voxy"),
        VoxyServers => t!("space-what-voxy-servers"),
        Vss => t!("space-what-vss", name = &p.name),
        VssClient => t!("space-what-vss-client", name = &p.name),
        Dh => t!("space-what-dh"),
        DhServers => t!("space-what-dh-servers"),
        Bobby => t!("space-what-bobby"),
        FabricCopies => t!("space-what-fabric"),
        MixinOut => t!("space-what-mixin"),
        Recordings => t!("space-what-recordings", name = &p.name),
        ReplayCache => t!("space-what-replay-cache"),
        WorldBackups => t!("space-what-world-backups"),
        WebMap => t!("space-what-web-map", name = &p.name),
        VoxelMap => t!("space-what-voxelmap"),
        Schematics => t!("space-what-schematics"),
        Farsight => t!("space-what-farsight"),
        Essential => "Essential".to_string(),
        BlockLog => t!("space-what-block-log"),
        Loose => t!("space-what-loose"),
        Terrain => t!("space-what-terrain", dim = dim_name(&p.dim)),
        Players => t!("space-what-players"),
        WorldData => t!("space-what-world-data"),
        Datapacks => t!("space-what-datapacks"),
        WorldRest => t!("space-what-world-rest"),
    }
}

/// What a part is, for the tip.
fn about(p: &Part) -> String {
    use What::*;
    match p.what {
        World => t!("space-what-world.tip"),
        Other => t!("space-what-other.tip"),
        Mods => t!("space-what-mods.tip"),
        Packs => t!("space-what-packs.tip"),
        Shaders => t!("space-what-shaders.tip"),
        Config => t!("space-what-config.tip"),
        Versions => t!("space-what-versions.tip"),
        Libraries => t!("space-what-libraries.tip"),
        Assets => t!("space-what-assets.tip"),
        Runtime => t!("space-what-runtime.tip"),
        Launcher => t!("space-what-launcher.tip"),
        Screenshots => t!("space-what-screenshots.tip"),
        XaeroMap => t!("space-what-xaero-map.tip"),
        XaeroPoints => t!("space-what-xaero-points.tip"),
        JourneyMap => t!("space-what-journeymap.tip"),
        Logs => t!("space-what-logs.tip"),
        OldLogs => t!("space-what-old-logs.tip"),
        Crashes => t!("space-what-crashes.tip"),
        OldCrashes => t!("space-what-old-crashes.tip"),
        Backups => t!("space-what-backups.tip"),
        OldBackups => t!("space-what-old-backups.tip"),
        Icons => t!("space-what-icons.tip"),
        Downloads => t!("space-what-downloads.tip"),
        Modivi => t!("space-what-modivi.tip"),
        Voxy => t!("space-what-voxy.tip"),
        VoxyServers => t!("space-what-voxy-servers.tip"),
        Vss => t!("space-what-vss.tip"),
        VssClient => t!("space-what-vss-client.tip"),
        Dh => t!("space-what-dh.tip"),
        DhServers => t!("space-what-dh-servers.tip"),
        Bobby => t!("space-what-bobby.tip"),
        FabricCopies => t!("space-what-fabric.tip"),
        MixinOut => t!("space-what-mixin.tip"),
        Recordings => t!("space-what-recordings.tip"),
        ReplayCache => t!("space-what-replay-cache.tip"),
        WorldBackups => t!("space-what-world-backups.tip"),
        WebMap => t!("space-what-web-map.tip"),
        VoxelMap => t!("space-what-voxelmap.tip"),
        Schematics => t!("space-what-schematics.tip"),
        Farsight => t!("space-what-farsight.tip"),
        Essential => t!("space-what-essential.tip"),
        BlockLog => t!("space-what-block-log.tip"),
        Loose => t!("space-what-loose.tip"),
        Terrain => t!("space-what-terrain.tip"),
        Players => t!("space-what-players.tip"),
        WorldData => t!("space-what-world-data.tip"),
        Datapacks => t!("space-what-datapacks.tip"),
        WorldRest => t!("space-what-world-rest.tip"),
    }
}

/// What happens once it is deleted.
fn after(p: &Part) -> String {
    use What::*;
    if p.label == Label::Leftover {
        return t!("space-after-leftover");
    }
    match p.what {
        OldLogs => t!("space-what-old-logs.after"),
        OldCrashes => t!("space-what-old-crashes.after"),
        OldBackups => t!("space-what-old-backups.after"),
        Icons => t!("space-what-icons.after"),
        Downloads => t!("space-what-downloads.after"),
        Voxy => t!("space-what-voxy.after"),
        VoxyServers => t!("space-what-voxy-servers.after"),
        Vss => t!("space-what-vss.after"),
        Dh => t!("space-what-dh.after"),
        DhServers => t!("space-what-dh-servers.after"),
        Bobby => t!("space-what-bobby.after"),
        FabricCopies => t!("space-what-fabric.after"),
        MixinOut => t!("space-what-mixin.after"),
        ReplayCache => t!("space-what-replay-cache.after"),
        Farsight => t!("space-what-farsight.after"),
        _ => String::new(),
    }
}

/// A mark's words, what it means, and its colour; None for no mark.
fn label_words(l: Label) -> Option<(String, String, Color32)> {
    Some(match l {
        Label::Needed => (t!("space-label-needed"), t!("space-label-needed.tip"), *GRAY),
        Label::Regen => (t!("space-label-regen"), t!("space-label-regen.tip"), *GREEN),
        Label::Leftover => (t!("space-label-leftover"), t!("space-label-leftover.tip"), *ORANGE),
        Label::Old => (t!("space-label-old"), t!("space-label-old.tip"), *ORANGE),
        Label::Yours => (t!("space-label-yours"), t!("space-label-yours.tip"), *BLUE),
        Label::Unknown => return None,
    })
}

fn label_pill(ui: &mut egui::Ui, words: Option<(String, String, Color32)>) {
    let Some((text, tip, color)) = words else { return };
    let fill = color.gamma_multiply(0.16);
    let r = ui.scope(|ui| pill(ui, &text, fill, color)).response;
    r.tip(tip);
}

/// The heading of a group's card. It wraps: a long one in large letters would push every card under it wider.
fn group_head(ui: &mut egui::Ui, color: Color32, name: &str, size: &str) {
    ui.horizontal_wrapped(|ui| {
        dot(ui, color);
        caption(ui, name);
        ui.label(RichText::new(size).weak());
    });
}

/// A group under the bar: its dot, name and size as one piece, so a line breaks before it and not inside it. Only a
/// name wider than the whole line (German, in large letters) takes several lines, instead of pushing the page wider.
fn legend_item(ui: &mut egui::Ui, color: Color32, name: &str, size: &str) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let gap = 6.0;
    let size = ui.painter().layout_no_wrap(size.to_string(), font.clone(), ui.visuals().weak_text_color());
    let room = ui.max_rect().width() - 10.0 - gap - gap - size.size().x;
    let name = ui.painter().layout(name.to_string(), font, ui.visuals().text_color(), room.max(40.0));
    let high = name.size().y.max(size.size().y);
    let (rect, _) = ui.allocate_exact_size(vec2(10.0 + gap + name.size().x + gap + size.size().x, high), egui::Sense::hover());
    let p = ui.painter();
    p.circle_filled(egui::pos2(rect.left() + 5.0, rect.center().y), 5.0, color);
    let x = rect.left() + 10.0 + gap;
    p.galley(egui::pos2(x, rect.center().y - name.size().y / 2.0), name.clone(), Color32::PLACEHOLDER);
    p.galley(egui::pos2(x + name.size().x + gap, rect.center().y - size.size().y / 2.0), size, Color32::PLACEHOLDER);
}

/// How wide a line of text is, without wrapping.
pub(crate) fn text_width(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
    ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), font, Color32::WHITE).size().x)
}

/// A name and a grey line after it as one text, cut with "…" to `room`: a long name or world never pushes the row
/// wider than the window.
fn name_line(ui: &mut egui::Ui, name: &str, after: &str, room: f32) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    let style = ui.style().clone();
    RichText::new(name).strong().append_to(&mut job, &style, egui::FontSelection::Default, egui::Align::Center);
    if !after.is_empty() {
        RichText::new(format!("  {after}")).color(ui.visuals().weak_text_color()).append_to(&mut job, &style, egui::FontSelection::Default, egui::Align::Center);
    }
    ui.scope(|ui| {
        ui.set_max_width(room.max(24.0));
        ui.add(egui::Label::new(job).truncate())
    })
    .inner
}

/// A bar of coloured pieces, as wide as the row, with a thin gap between them.
fn bar(ui: &mut egui::Ui, pieces: &[(Color32, u64)]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 7.0, ui.visuals().widgets.inactive.weak_bg_fill);
    let all: u64 = pieces.iter().map(|x| x.1).sum();
    if all == 0 {
        return;
    }
    let mut x = rect.left();
    for (color, bytes) in pieces {
        let w = rect.width() * *bytes as f32 / all as f32;
        if w < 1.0 {
            continue;
        }
        let r = egui::Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2((x + w - 1.5).max(x + 1.0), rect.bottom()));
        p.rect_filled(r, 4.0, *color);
        x += w;
    }
}

/// What a row asks for.
#[derive(Default)]
struct RowAct {
    reveal: Option<PathBuf>,
    world: Option<PathBuf>,
    tick: Option<(PathBuf, bool)>,
    copies: bool, // «Копии миров»: unfold it, or fold it
}

/// «Копии миров» among the parts: its button unfolds the list under it (`copies_all_view`).
fn copies_row(ui: &mut egui::Ui, p: &Part, open: bool, act: &mut RowAct) -> egui::Response {
    let small = egui::FontId::proportional(12.5);
    let body = egui::TextStyle::Body.resolve(ui.style());
    let words = label_words(p.label);
    let gap = ui.spacing().item_spacing.x;
    let name = 10.0 + gap + text_width(ui, &title(p), body.clone()) + gap;
    let mark = words.as_ref().map_or(0.0, |(t, ..)| text_width(ui, t, small.clone()) + 14.0 + gap);
    let button = text_width(ui, &crate::world::copies_all_view::fold_words(open), body) + 2.0 * ui.spacing().button_padding.x + 13.0 + gap;
    let size = text_width(ui, &size_text(p.size.bytes), egui::TextStyle::Monospace.resolve(ui.style()));
    let end = size + gap + button + gap + 33.0;
    let room = ui.available_width() - end;
    let head = |ui: &mut egui::Ui, room: f32, marked: bool| {
        dot(ui, group_color(p.what.group()));
        name_line(ui, &title(p), "", room).tip(about(p));
        if marked {
            label_pill(ui, words);
        }
    };
    let mut tail = |ui: &mut egui::Ui| {
        ui.label(RichText::new(size_text(p.size.bytes)).monospace()).tip(files(p.size.files as usize));
        let b = crate::world::copies_all_view::fold(ui, open);
        act.copies |= b.clicked();
        b
    };
    let mut reveal = |ui: &mut egui::Ui| {
        let b = crate::ui::bare_icon(ui, Icon::Folder).tip(t!("space-reveal"));
        whose_for_reader(&b, &t!("space-reveal"), &title(p));
        if b.clicked() {
            act.reveal = Some(p.path.clone());
        }
    };
    // Narrow, or in large letters: the name keeps its whole line, the mark is left out, the rest goes under it.
    if room < name {
        ui.horizontal(|ui| {
            let room = ui.available_width() - 10.0 - gap;
            head(ui, room, false);
        });
        return ui.horizontal_wrapped(|ui| {
            let b = tail(ui);
            reveal(ui);
            b
        }).inner;
    }
    let marked = room >= name + mark;
    let mut fold = None;
    crate::ui::sides(ui, |ui| head(ui, room, marked), |ui| {
        fold = Some(tail(ui));
        reveal(ui);
    });
    fold.expect("drawn")
}

/// One part in a list: a dot of its group, its name (and its world, unless the list is the world's own), its mark,
/// its size, and buttons. `tick`: it is in «Можно освободить», ticked or not.
fn part_row(ui: &mut egui::Ui, p: &Part, tick: Option<bool>, world_button: bool, in_world: bool, act: &mut RowAct) {
    ui.push_id((&p.path, p.what as u8, &p.dim), |ui| {
        crate::ui::sides(
            ui,
            |ui| {
                if let Some(on) = tick {
                    let mut v = on;
                    let tick = crate::ui::tick(ui, &mut v, "");
                    name_for_reader(&tick, || format!("{} {}", title(p), p.world));
                    if tick.changed() {
                        act.tick = Some((p.path.clone(), v));
                    }
                } else {
                    dot(ui, group_color(p.what.group()));
                }
                let mut tip = about(p);
                let then = if p.clean.is_some() { after(p) } else { String::new() };
                if !then.is_empty() {
                    tip = format!("{tip}\n\n{then}");
                }
                let place = if !in_world && !p.world.is_empty() && p.what.group() == Group::Caches { t!("space-in-world", name = &p.world) } else { String::new() };
                // The mark keeps its room; the name and its world are cut instead. In a narrow window, where only a letter
                // of the name would be left, there is no mark.
                let mut words = label_words(p.label);
                let mark = words.as_ref().map_or(0.0, |(t, ..)| text_width(ui, t, egui::FontId::proportional(12.5)) + 14.0 + ui.spacing().item_spacing.x);
                let mut room = ui.available_width() - mark;
                if room < text_width(ui, &title(p), egui::TextStyle::Body.resolve(ui.style())).min(100.0) {
                    (room, words) = (room + mark, None);
                }
                name_line(ui, &title(p), &place, room).tip(tip);
                label_pill(ui, words);
            },
            |ui| {
                ui.label(RichText::new(size_text(p.size.bytes)).monospace()).tip(files(p.size.files as usize));
                if world_button {
                    let b = ui.button(t!("space-world-open")).tip(t!("space-world-open.tip"));
                    whose_for_reader(&b, &t!("space-world-open"), &title(p));
                    if b.clicked() {
                        act.world = Some(p.path.clone());
                    }
                }
                let b = crate::ui::bare_icon(ui, Icon::Folder).tip(t!("space-reveal"));
                whose_for_reader(&b, &t!("space-reveal"), &title(p));
                if b.clicked() {
                    act.reveal = Some(p.path.clone());
                }
            },
        );
    });
}

// ---------- the mods' settings and far land, in words and drawn ----------

/// A value of a setting in words: chunks, a size, or what "off" is for it.
fn value_text(knob: Knob, v: Option<u64>) -> String {
    match (knob, v) {
        (Knob::VssLand, None) => t!("space-value-land-off"),
        (Knob::VssStore, None) => t!("space-value-store-off"),
        (Knob::GenRadius, None) => t!("space-value-gen-off"),
        (Knob::GenDetail, None | Some(0)) => t!("space-value-ring-off"),
        (Knob::VssStore, Some(0)) => t!("space-value-unlimited"),
        (Knob::VssStore, Some(m)) => t!("space-value-cap", size = cap_text(m)),
        (_, Some(n)) => t!("space-value-chunks", n = n),
    }
}

/// A limit of Voxy Server Side's store (MiB): whole gigabytes as such ("5 ГБ", not "5.0 ГБ").
fn cap_text(mib: u64) -> String {
    if mib >= 1024 && mib.is_multiple_of(1024) { t!("space-gb", n = mib / 1024) } else { size_text(mib << 20) }
}

/// The setting's name in the question.
fn knob_name(h: &Hint) -> String {
    match h.knob {
        Knob::VssLand => t!("space-knob-land", name = &h.name),
        Knob::VssStore => t!("space-knob-store", name = &h.name),
        Knob::GenRadius => t!("space-knob-gen", name = &h.name),
        Knob::GenDetail => t!("space-knob-detail", name = &h.name),
    }
}

/// What a setting fills now, and how the mod explains it.
fn hint_head(h: &Hint, far: &Far) -> (String, String) {
    let (name, size) = (&h.name, size_text(h.size));
    let chunks = h.now.unwrap_or(0);
    match h.knob {
        Knob::VssLand => (t!("space-hint-land", name = name, chunks = chunks, size = size), t!("space-hint-land.more")),
        Knob::VssStore => {
            let head = match h.now {
                Some(m) if m > 0 => t!("space-hint-store-cap", name = name, cap = cap_text(m), size = size),
                _ => t!("space-hint-store", name = name, size = size),
            };
            (head, t!("space-hint-store.more"))
        }
        Knob::GenRadius => {
            let ticket = far.voxygen.is_some_and(|g| g.1);
            (t!("space-hint-gen", name = name, chunks = chunks, size = size), if ticket { t!("space-hint-gen.ticket") } else { t!("space-hint-gen.more") })
        }
        Knob::GenDetail => (t!("space-hint-detail", name = name, chunks = chunks, size = size), t!("space-hint-detail.more")),
    }
}

/// What picking `v` gives, from the mods' own words.
fn value_about(h: &Hint, v: Option<u64>, far: &Far) -> String {
    let mut lines: Vec<String> = Vec::new();
    if v == h.now {
        lines.push(t!("space-about-now"));
    }
    match (h.knob, v) {
        (Knob::VssLand, None) => lines.push(t!("space-about-land-off", name = &h.name)),
        (Knob::GenRadius, None) => lines.push(match &far.vss {
            Some((name, ..)) => t!("space-about-gen-off-vss", name = name),
            None => t!("space-about-gen-off"),
        }),
        (Knob::VssLand | Knob::GenRadius, Some(n)) => {
            lines.push(if h.knob == Knob::VssLand { t!("space-about-land", n = n, blocks = n * 16) } else { t!("space-about-gen", n = n, blocks = n * 16) });
            // A radius twice as far takes about four times the room ("Doubling a radius covers roughly four times
            // the area", Voxy Server Side's settings).
            if let Some(was) = h.now.filter(|&w| w > 0 && w != n) {
                let k = (was as f64 / n as f64).powi(2);
                lines.push(match k {
                    k if k >= 1.5 => t!("space-about-less", k = k.round() as u64),
                    k if k > 1.0 => t!("space-about-bit-less"),
                    k if k > 1.0 / 1.5 => t!("space-about-bit-more"),
                    k => t!("space-about-more", k = (1.0 / k).round() as u64),
                });
            }
            if let Some(d) = far.voxy {
                if n == d {
                    lines.push(t!("space-about-voxy-same"));
                } else if n > d {
                    lines.push(t!("space-about-voxy-far", n = d));
                }
            }
            // "Fresh-install defaults ... Overworld radius": 512.
            if h.knob == Knob::VssLand && n == 512 {
                lines.push(t!("space-about-default"));
            }
        }
        (Knob::VssStore, None) => lines.push(t!("space-about-store-off")),
        (Knob::VssStore, Some(0)) => lines.push(t!("space-about-unlimited")),
        (Knob::VssStore, Some(m)) => {
            lines.push(t!("space-about-cap", size = cap_text(m)));
            if (m << 20) < h.size {
                lines.push(t!("space-about-cap-slow"));
            }
        }
        (Knob::GenDetail, None | Some(0)) => lines.push(t!("space-about-detail-off")),
        (Knob::GenDetail, Some(n)) => {
            lines.push(t!("space-about-detail", n = n));
            if let Some(was) = h.now.filter(|&w| w != n) {
                lines.push(if n < was { t!("space-about-narrower") } else { t!("space-about-wider") });
            }
        }
    }
    lines.join(" ")
}

/// One ring of the scheme: how far, its colour, whether it is a line of dashes (what a mod makes or builds),
/// its name and its line.
struct Ring {
    chunks: u64,
    color: Color32,
    dashed: bool,
    name: String,
    line: String,
}

fn rings(far: &Far) -> Vec<Ring> {
    let mut out = Vec::new();
    if let Some(n) = far.view {
        out.push(Ring { chunks: n, color: *BLUE, dashed: false, name: t!("space-far-view"), line: t!("space-far-view.line", n = n) });
    }
    if let Some(n) = far.voxy {
        out.push(Ring { chunks: n, color: *GREEN, dashed: false, name: t!("space-far-voxy"), line: t!("space-far-voxy.line", n = n) });
    }
    if let Some((name, n, make)) = &far.vss {
        let (title, line) = if *make { (t!("space-far-vss-make", name = name), t!("space-far-vss-make.line", n = *n)) } else { (t!("space-far-vss-send", name = name), t!("space-far-vss-send.line", n = *n)) };
        out.push(Ring { chunks: *n, color: if *make { *ORANGE } else { *GRAY }, dashed: true, name: title, line });
    }
    if let Some((n, ticket)) = far.voxygen {
        let line = if ticket { t!("space-far-gen.ticket", n = n) } else { t!("space-far-gen.line", n = n) };
        out.push(Ring { chunks: n, color: *PURPLE, dashed: true, name: t!("space-far-gen", name = "Voxygen"), line });
    }
    out
}

/// A circle of dashes.
fn dashed_circle(p: &egui::Painter, c: egui::Pos2, r: f32, stroke: egui::Stroke) {
    let n = ((r * std::f32::consts::TAU / 4.0) as usize).max(24);
    let pts: Vec<egui::Pos2> = (0..=n).map(|i| c + r * egui::Vec2::angled(i as f32 / n as f32 * std::f32::consts::TAU)).collect();
    p.extend(egui::Shape::dashed_line(&pts, stroke, 5.0, 4.0));
}

/// The scheme of far land: the player in the middle, and how far each thing reaches around, from the settings
/// files, each ring with its chunks; beside it, what each ring is. Not to scale (the game's own view would be a
/// dot): a radius grows as the square root of its chunks.
fn far_scheme(ui: &mut egui::Ui, far: &Far) {
    // The game's own ring alone says nothing.
    if !far.any() {
        return;
    }
    let list = rings(far);
    let draw = |ui: &mut egui::Ui| {
        let side = 210.0;
        let (rect, _) = ui.allocate_exact_size(vec2(side, side), egui::Sense::hover());
        let p = ui.painter_at(rect);
        let c = rect.center();
        let most = list.iter().map(|r| r.chunks).max().unwrap_or(1).max(1) as f32;
        let radius = |n: u64| (side / 2.0 - 6.0) * (n as f32 / most).sqrt().max(0.08);
        let mut order: Vec<&Ring> = list.iter().collect();
        order.sort_by_key(|r| std::cmp::Reverse(r.chunks));
        for r in &order {
            p.circle_filled(c, radius(r.chunks), r.color.gamma_multiply(if r.dashed { 0.10 } else { 0.22 }));
        }
        for r in &order {
            let stroke = egui::Stroke::new(1.6, r.color);
            if r.dashed {
                dashed_circle(&p, c, radius(r.chunks), stroke);
            } else {
                p.circle_stroke(c, radius(r.chunks), stroke);
            }
        }
        // Each ring's chunks on its edge, the rings at different angles so the numbers do not meet.
        let font = egui::FontId::proportional(12.5);
        for (k, r) in order.iter().enumerate() {
            let a = (-90.0 + 32.0 * k as f32).to_radians();
            let at = c + radius(r.chunks) * egui::Vec2::angled(a);
            let g = p.layout_no_wrap(r.chunks.to_string(), font.clone(), r.color);
            let back = egui::Rect::from_center_size(at, g.size() + vec2(6.0, 2.0));
            p.rect_filled(back, 4.0, ui.visuals().panel_fill.gamma_multiply(0.85));
            p.galley(back.min + vec2(3.0, 1.0), g, r.color);
        }
        // The player.
        p.circle_filled(c, 4.5, ui.visuals().strong_text_color());
        p.circle_stroke(c, 4.5, egui::Stroke::new(1.5, ui.visuals().panel_fill));
    };
    let legend = |ui: &mut egui::Ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 4.5, ui.visuals().strong_text_color());
            ui.label(RichText::new(t!("space-far-you")).strong());
        });
        for r in &list {
            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(14.0, 18.0), egui::Sense::hover());
                let at = egui::pos2(rect.center().x, rect.top() + 9.0);
                ui.painter().circle_filled(at, 6.0, r.color.gamma_multiply(if r.dashed { 0.10 } else { 0.22 }));
                if r.dashed {
                    dashed_circle(ui.painter(), at, 6.0, egui::Stroke::new(1.5, r.color));
                } else {
                    ui.painter().circle_stroke(at, 6.0, egui::Stroke::new(1.5, r.color));
                }
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(&r.name).strong()).wrap());
                    ui.add(egui::Label::new(RichText::new(&r.line).weak()).wrap());
                });
            });
        }
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(t!("space-far-scale")).weak().small()).wrap());
    };
    if ui.available_width() >= 560.0 {
        ui.horizontal_top(|ui| {
            draw(ui);
            ui.add_space(12.0);
            ui.vertical(legend);
        });
    } else {
        ui.vertical_centered(draw);
        ui.add_space(6.0);
        legend(ui);
    }
}

/// What each file of far land in this world is, what goes if it is deleted, and how the trim bears on it: the
/// mods' own words (Voxy Server Side's settings and README, Voxygen's texts, Distant Horizons' wiki).
fn far_why(ui: &mut egui::Ui, w: &WorldSpace, far: &Far) {
    let sum = |what: What| -> u64 { w.parts.iter().filter(|p| p.what == what).map(|p| p.size.bytes).sum() };
    let vss = far.vss.as_ref();
    let row = |ui: &mut egui::Ui, color: Color32, head: String, what: String, after: String| {
        ui.add_space(6.0);
        ui.horizontal_top(|ui| {
            bullet(ui, color);
            ui.vertical(|ui| {
                ui.add(egui::Label::new(RichText::new(head).strong()).wrap());
                ui.add(egui::Label::new(what).wrap());
                ui.add(egui::Label::new(RichText::new(after).weak()).wrap());
            });
        });
    };
    let land = sum(What::Terrain);
    if land > 0 {
        let mut what = t!("space-why-land.what");
        if let Some((name, n, true)) = vss {
            what = format!("{what} {}", t!("space-why-land.vss", name = name, n = *n));
        }
        row(ui, *BLUE, t!("space-why-land", size = size_text(land)), what, t!("space-why-land.after"));
    }
    let voxy = sum(What::Voxy);
    if voxy > 0 {
        let mut after = t!("space-why-voxy.after");
        if let Some((name, ..)) = vss {
            after = format!("{after} {}", t!("space-why-voxy.vss", name = name));
        }
        if far.voxygen.is_some() {
            after = format!("{after} {}", t!("space-why-voxy.gen", name = "Voxygen"));
        }
        row(ui, *GREEN, t!("space-why-voxy", size = size_text(voxy)), t!("space-why-voxy.what"), after);
    }
    if let Some(p) = w.parts.iter().find(|p| p.what == What::Vss) {
        let size = size_text(sum(What::Vss));
        row(ui, *ORANGE, t!("space-why-store", name = &p.name, size = size), t!("space-why-store.what"), t!("space-why-store.after"));
    }
    let dh = sum(What::Dh);
    if dh > 0 {
        row(ui, *PURPLE, t!("space-why-dh", size = size_text(dh)), t!("space-why-dh.what"), t!("space-why-dh.after"));
    }
    if land > 0 && (voxy > 0 || dh > 0 || w.parts.iter().any(|p| p.what == What::Vss)) {
        ui.add_space(10.0);
        let mut text = t!("space-why-trim.text");
        if let Some((name, n, true)) = vss {
            text = format!("{text} {}", t!("space-why-trim.vss", name = name, n = *n));
        }
        banner(ui, *BLUE, &t!("space-why-trim"), &text);
    }
}

impl App {
    /// Counts in the background, unless a count runs. Needs the report: a cache is a leftover when no mod of the
    /// game owns it.
    pub(crate) fn space_count(&mut self, fresh: bool) {
        if self.space.counting || self.report.is_none() {
            self.space.pending = Some(fresh || self.space.pending == Some(true));
            return;
        }
        let Some(r) = &self.report else { return };
        let fresh = self.space.pending.take() == Some(true) || fresh;
        let mut others: Vec<Place> = Vec::new();
        for (launcher, dir) in crate::launcher::others::homes() {
            let games = self.games.iter().filter(|g| g.profile.launcher == launcher).map(|g| (g.name.clone(), g.dir.clone())).collect();
            others.push(Place { title: crate::launcher::others::title(launcher).to_string(), dir, games });
        }
        let main = prefs::main_root();
        if self.root != main {
            others.insert(0, Place { title: t!("space-official"), dir: main, games: Vec::new() });
        }
        let job = Job { root: self.root.clone(), cache: prefs::shared(&self.root).join(CACHE), mods: installed(r), others, fresh };
        self.space.counting = true;
        self.space.asked = self.ctx.input(|i| i.time);
        self.spawn(move || {
            crate::os::give_way(true);
            Msg::Space(Event::Counted(Box::new(count(&job))))
        });
    }

    pub(crate) fn space_msg(&mut self, e: Event) {
        match e {
            Event::Counted(c) => {
                self.space.counting = false;
                self.space.counted = Some(c);
                if self.space.pending.is_some() && self.report.is_some() {
                    self.space_count(false);
                }
            }
            Event::Copies(came) => self.space.copies.arrived(*came),
        }
    }

    /// After a check of the game: the first of a session counts the disk for the main page's line (in the
    /// background, mostly only looking at folders); after a cleaning, or another game shown, it counts again.
    pub(crate) fn space_scanned(&mut self) {
        self.copies_changed();
        if std::mem::take(&mut self.space.again) || self.space.pending.is_some() || self.space.of(&self.root).is_none() {
            self.space_count(false);
        }
    }

    /// Opens «Место на диске», counting again if the count is more than a minute old.
    pub(crate) fn open_space(&mut self) {
        self.sub_page(Tab::Space);
        let now = self.ctx.input(|i| i.time);
        if self.space.of(&self.root).is_none() || now - self.space.asked > 60.0 {
            self.space_count(false);
        }
    }

    /// The quiet line on the main page, when more than a gigabyte can be freed.
    pub(crate) fn space_note(&mut self, ui: &mut egui::Ui) {
        let Some(c) = self.space.of(&self.root) else { return };
        let free: u64 = c.freeable().map(|p| p.size.bytes).sum();
        if free <= GIB {
            return;
        }
        let mut open = false;
        ui.add_space(14.0);
        egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            level_row(
                ui,
                30.0,
                |ui| _ = crate::ui::icons::show(ui, Icon::Disk, 18.0, ui.visuals().weak_text_color()),
                |ui| _ = ui.add(egui::Label::new(t!("space-home", size = size_text(free))).wrap()),
                |ui| open = ui.add(Button::new(RichText::new(t!("space-title")).color(GREEN)).frame(false)).clicked(),
            );
        });
        if open {
            self.open_space();
        }
    }

    /// «Место на диске».
    pub(crate) fn space_page(&mut self, ui: &mut egui::Ui) {
        if sub_page_head(ui, Icon::Disk, &t!("space-title"), &t!("space-about")) {
            self.sub_back();
        }
        page_width(ui, PAGE_MAX);
        let now = crate::time::now();
        let counting = self.space.counting;
        let mut again = false;
        ui.horizontal(|ui| {
            if counting {
                // The first count already has a spinner in the middle of the page.
                if self.space.of(&self.root).is_some() {
                    crate::ui::spinner(ui);
                }
                ui.label(RichText::new(t!("space-counting")).weak());
            } else if let Some(c) = self.space.of(&self.root) {
                ui.label(RichText::new(t!("space-counted", when = ago(now.saturating_sub(c.at)))).weak());
            }
            again = ui.add_enabled(!counting, Button::new((crate::ui::icons::atom(Icon::Refresh, 14.0), t!("space-again")))).tip(t!("space-again.tip")).clicked();
        });
        if again {
            self.space_count(true);
        }
        ui.add_space(8.0);
        let Some(c) = self.space.of(&self.root).cloned() else {
            if self.report.is_none() {
                hint(ui, &t!("main-loading"));
                return;
            }
            if !counting {
                self.space_count(false);
            }
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                crate::ui::spinner(ui);
                hint(ui, &t!("space-first"));
            });
            return;
        };
        let mut act = RowAct::default();
        self.space_overview(ui, &c);
        self.space_free(ui, &c.parts, &mut act, false);
        self.copies_line(ui, c.parts.iter().filter(|p| p.what == What::WorldBackups).map(|p| p.size.bytes).sum());
        if !c.hints.is_empty() && c.far.any() {
            ui.add_space(14.0);
            caption(ui, &t!("space-far-title"));
            card(ui, |ui| far_scheme(ui, &c.far));
        }
        self.space_hints(ui, &c.hints, &c.far, false);
        // Every part, by group.
        for g in GROUPS {
            let list: Vec<&Part> = c.parts.iter().filter(|p| p.what.group() == g).collect();
            if list.is_empty() {
                continue;
            }
            let sum: u64 = list.iter().map(|p| p.size.bytes).sum();
            ui.add_space(14.0);
            group_head(ui, group_color(g), &group_name(g), &size_text(sum));
            card(ui, |ui| {
                for p in list {
                    if p.what != What::WorldBackups {
                        part_row(ui, p, None, p.what == What::World, false, &mut act);
                        continue;
                    }
                    let row = copies_row(ui, p, self.space.copies.is_open(), &mut act);
                    if self.space.copies.take_show() {
                        row.scroll_to_me(Some(egui::Align::Min));
                    }
                    if self.space.copies.is_open() {
                        self.copies_list(ui);
                    }
                }
                // The last ones are gone, and their row with them.
                if g == Group::Worlds && self.space.copies.is_open() && !c.parts.iter().any(|p| p.what == What::WorldBackups) {
                    hint(ui, &t!("copies_all_view-none"));
                }
            });
        }
        if act.copies {
            self.space.copies.toggle();
        }
        self.space_biggest(ui);
        self.space_others(ui, &c.others);
        self.space_acts(act);
    }

    /// The five biggest mods and packs: one not needed is removed on its page, into the backup as always.
    fn space_biggest(&mut self, ui: &mut egui::Ui) {
        let Some(r) = &self.report else { return };
        let mut big: Vec<usize> = (0..r.items.len()).filter(|&i| r.items[i].local.size > 0).collect();
        big.sort_by_key(|&i| std::cmp::Reverse(r.items[i].local.size));
        big.truncate(5);
        if big.is_empty() {
            return;
        }
        let mut open = None;
        ui.add_space(14.0);
        caption(ui, &t!("space-big"));
        hint(ui, &t!("space-big.hint"));
        card(ui, |ui| {
            for &i in &big {
                let it = &r.items[i];
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        // A link that is cut with "…" in a narrow window (egui's own link is never cut).
                        let link = egui::Label::new(RichText::new(it.name()).color(ui.visuals().hyperlink_color)).truncate().sense(egui::Sense::click());
                        if ui.add(link).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            open = Some(crate::screens::mod_page::page_for(r, i, Tab::Space));
                        }
                    },
                    |ui| ui.label(RichText::new(size_text(it.local.size)).monospace()),
                );
            }
        });
        if let Some(p) = open {
            self.open_page(p);
        }
    }

    fn space_acts(&mut self, act: RowAct) {
        if let Some(p) = act.reveal {
            crate::os::reveal(&p);
        }
        if let Some(w) = act.world {
            self.open_world(&w);
        }
        if let Some((p, on)) = act.tick {
            self.space.ticks.insert(p, on);
        }
    }

    /// The whole game folder as one bar, by group, with what each group is.
    fn space_overview(&mut self, ui: &mut egui::Ui, c: &Counted) {
        let sums: Vec<(Group, u64)> = GROUPS.iter().map(|&g| (g, c.parts.iter().filter(|p| p.what.group() == g).map(|p| p.size.bytes).sum())).filter(|x| x.1 > 0).collect();
        tinted(ui, ACCENT, |ui| {
            ui.horizontal(|ui| {
                crate::ui::icons::show(ui, Icon::Disk, 24.0, GREEN);
                ui.label(RichText::new(t!("space-folder", size = size_text(c.total.bytes))).size(20.0).strong());
            });
            let all = c.everything();
            if all > c.total.bytes {
                hint(ui, &t!("space-everything", size = size_text(all)));
            }
            ui.add_space(6.0);
            bar(ui, &sums.iter().map(|(g, b)| (group_color(*g), *b)).collect::<Vec<_>>());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(18.0, 2.0);
                for (g, b) in &sums {
                    legend_item(ui, group_color(*g), &group_name(*g), &size_text(*b));
                }
            });
        });
    }

    /// «Можно освободить»: each part that may be deleted, with a tick, and the button that asks first.
    fn space_free(&mut self, ui: &mut egui::Ui, parts: &[Part], act: &mut RowAct, in_world: bool) {
        let list: Vec<&Part> = parts.iter().filter(|p| p.freeable()).collect();
        ui.add_space(12.0);
        if list.is_empty() {
            if !in_world {
                hint(ui, &t!("space-free-none"));
            }
            return;
        }
        let chosen: Vec<&Part> = list.iter().copied().filter(|p| self.space.ticked(p)).collect();
        let sum: u64 = chosen.iter().map(|p| p.size.bytes).sum();
        let mut go = false;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                crate::ui::icons::show(ui, Icon::Trash, 18.0, GREEN);
                ui.label(RichText::new(t!("space-free-title")).strong().size(16.5));
            });
            hint(ui, &t!("space-free-hint"));
            ui.add_space(4.0);
            for p in &list {
                part_row(ui, p, Some(self.space.ticked(p)), false, in_world, act);
            }
            ui.add_space(6.0);
            let b = Button::new((crate::ui::icons::atom(Icon::Trash, 15.0), t!("space-free-button", size = size_text(sum)))).min_size(vec2(0.0, 34.0));
            go = ui.add_enabled(!chosen.is_empty(), b).clicked();
        });
        if go {
            let rows = chosen.iter().map(|p| (where_title(p), after(p), p.size.bytes)).collect();
            let fixes = chosen.iter().filter_map(|p| p.clean.clone()).map(Fix::Clean).collect();
            self.space_ask(t!("space-ask", size = size_text(sum)), t!("space-ask.text"), rows, fixes, t!("space-ask-go"), Some(Waiting::Space));
        }
    }

    pub(crate) fn space_ask(&mut self, title: String, text: String, rows: Vec<(String, String, u64)>, fixes: Vec<Fix>, ok: String, deleting: Option<Waiting>) {
        let opened = self.ctx.input(|i| i.time);
        self.space.ask = Some(Ask { title, text, warn: Vec::new(), rows, fixes, ok, deleting, always: false, opened, at: None });
    }

    /// The question just asked warns of this too; `always`: its wait cannot be switched off.
    pub(crate) fn space_ask_warn(&mut self, warn: Vec<(String, String)>, always: bool) {
        if let Some(a) = &mut self.space.ask {
            (a.warn, a.always) = (warn, always);
        }
    }

    /// The question just asked is about a server's folder: what it deletes is there.
    pub(crate) fn space_ask_at(&mut self, at: Option<crate::own_server::Server>) {
        if let Some(a) = &mut self.space.ask {
            a.at = at;
        }
    }

    /// The mod settings that fill the disk: what each fills, the values to pick with what each gives, the button
    /// that writes the picked one (after a question, into the history), the mod's settings at this setting, its file.
    /// `in_world`: drawn in a world's window, which closes for the mod's settings.
    fn space_hints(&mut self, ui: &mut egui::Ui, hints: &[Hint], far: &Far, in_world: bool) {
        let mut ask = None;
        let mut show = None;
        let mut tune = None;
        for h in hints {
            ui.add_space(8.0);
            ui.push_id(h.knob, |ui| {
                tinted(ui, *ORANGE, |ui| {
                    let (head, more) = hint_head(h, far);
                    ui.horizontal_top(|ui| {
                        crate::ui::icons::show(ui, Icon::Sliders, 18.0, ORANGE);
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(RichText::new(head).strong()).wrap());
                            hint(ui, &more);
                        });
                    });
                    ui.add_space(6.0);
                    let picked = self.space.picks.get(&h.knob).copied().unwrap_or(h.now);
                    ui.horizontal_wrapped(|ui| {
                        for v in h.values(far) {
                            let words = value_text(h.knob, v);
                            let words = if v == h.now { t!("space-value-now", value = words) } else { words };
                            let choice = chip(ui, v == picked, &words);
                            choice_name(&choice, &knob_name(h), &words);
                            if choice.clicked() {
                                self.space.picks.insert(h.knob, v);
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(value_about(h, picked, far)).wrap());
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        // Only once another value is picked: the one now needs no button.
                        if let Some(text) = h.written(picked).filter(|_| picked != h.now) {
                            let label = t!("space-hint-set", value = value_text(h.knob, picked));
                            let set = soft_button(ui, true, Some(Icon::Sliders), &label, ORANGE);
                            choice_name(&set, &knob_name(h), &label);
                            if set.clicked() {
                                ask = Some((h.clone(), picked, text));
                            }
                        }
                        if self.tune_target(h).is_some() && ui.button(t!("space-hint-tune")).tip(t!("space-hint-tune.tip")).clicked() {
                            tune = Some(h.clone());
                        }
                        if ui.button(t!("space-hint-file")).clicked() {
                            show = Some(h.file.clone());
                        }
                    });
                });
            });
        }
        if let Some(f) = show {
            crate::os::reveal(&f);
        }
        if let Some(h) = tune
            && let Some(target) = self.tune_target(&h)
        {
            self.space.leave = in_world;
            self.open_tune_at(target, h.find().to_string(), None);
        }
        if let Some((h, v, text)) = ask {
            let then = format!("{}\n{}", t!("space-ask-was", was = value_text(h.knob, h.now)), value_about(&h, v, far));
            let rows = vec![(t!("space-ask-row", setting = knob_name(&h), then = value_text(h.knob, v)), then, 0)];
            let said = crate::game::changes::Said { name: h.name.clone(), setting: knob_name(&h), from: value_text(h.knob, h.now), to: value_text(h.knob, v), why: String::new() };
            self.space_ask(t!("space-ask-setting", name = &h.name), t!("space-ask-setting.text"), rows, vec![Fix::edit(&h.file, &h.text, text).saying(vec![said])], t!("space-ask-setting.ok"), None);
            self.space.picks.remove(&h.knob);
        }
    }

    /// The mod's settings in Modivi's editor, if it reads this kind of file and the mod is in the game.
    fn tune_target(&self, h: &Hint) -> Option<crate::screens::settings::Target> {
        crate::game::config::format_of(&h.file)?;
        let r = self.report.as_ref()?;
        let it = r.items.iter().filter(|it| it.kind == model::Kind::Mod && it.local.id == h.id).max_by_key(|it| it.enabled)?;
        let mut target = crate::screens::settings::target_of(r, &it.path)?;
        if let crate::screens::settings::Target::Mod { files, .. } = &mut target
            && !files.contains(&h.file)
        {
            files.push(h.file.clone());
        }
        Some(target)
    }

    /// The other launchers: their games and their own files.
    fn space_others(&mut self, ui: &mut egui::Ui, others: &[Other]) {
        if others.is_empty() {
            return;
        }
        let mut reveal = None;
        let mut switch = None;
        ui.add_space(14.0);
        caption(ui, &t!("space-others"));
        hint(ui, &t!("space-others.about"));
        for o in others {
            card(ui, |ui| {
                ui.push_id(&o.dir, |ui| {
                    egui::Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            ui.add(egui::Label::new(RichText::new(&o.title).strong()).truncate());
                        },
                        |ui| {
                            let b = crate::ui::bare_icon(ui, Icon::Folder).tip(t!("space-reveal"));
                            whose_for_reader(&b, &t!("space-reveal"), &o.title);
                            if b.clicked() {
                                reveal = Some(o.dir.clone());
                            }
                            ui.label(RichText::new(size_text(o.total)).monospace().strong());
                        },
                    );
                    for (name, dir, bytes, shown) in &o.games {
                        egui::Sides::new().shrink_left().show(
                            ui,
                            |ui| {
                                ui.add_space(14.0);
                                let note = if *shown { t!("space-others-shown") } else { String::new() };
                                let room = ui.available_width();
                                name_line(ui, name, &note, room);
                            },
                            |ui| {
                                if !*shown {
                                    let b = crate::ui::small_button(ui, t!("space-others-open")).tip(t!("space-others-open.tip"));
                                    whose_for_reader(&b, &t!("space-others-open"), name);
                                    if b.clicked() {
                                        switch = Some(dir.clone());
                                    }
                                }
                                ui.label(RichText::new(size_text(*bytes)).monospace());
                            },
                        );
                    }
                    if o.shared > 0 {
                        egui::Sides::new().shrink_left().show(
                            ui,
                            |ui| {
                                ui.add_space(14.0);
                                ui.add(egui::Label::new(RichText::new(t!("space-others-shared")).weak()).truncate());
                            },
                            |ui| ui.label(RichText::new(size_text(o.shared)).monospace().weak()),
                        );
                    }
                });
            });
        }
        if let Some(p) = reveal {
            crate::os::open(&p);
        }
        if let Some(dir) = switch {
            let k = self.games.iter().position(|g| g.dir == dir);
            if k.is_some() || dir == prefs::main_root() {
                self.switch_game(k);
                self.tab = Tab::Space;
            }
        }
    }

    /// The world's space by parts and its mods' caches, with what can be freed: drawn inside the world's window
    /// (`world/mod.rs` calls it).
    pub(crate) fn world_space_ui(&mut self, ui: &mut egui::Ui, dir: &Path, checked: &mut bool) {
        let Some(w) = self.space.of(&self.root).and_then(|c| c.world(dir)).cloned() else {
            // Not counted yet, or made after the count: counted once more, not again and again.
            let now = ui.input(|i| i.time);
            if !std::mem::replace(checked, true) && !self.space.counting && (self.space.of(&self.root).is_none() || now - self.space.asked > 60.0) {
                self.space_count(false);
            }
            if self.space.counting {
                ui.horizontal(|ui| {
                    crate::ui::spinner(ui);
                    hint(ui, &t!("space-counting"));
                });
            } else if ui.button((crate::ui::icons::atom(Icon::Refresh, 14.0), t!("space-again"))).clicked() {
                self.space_count(true);
            }
            return;
        };
        let caches: u64 = w.parts.iter().filter(|p| p.what.group() == Group::Caches).map(|p| p.size.bytes).sum();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t!("space-world-total", size = size_text(w.total.bytes))).strong());
            if caches > 0 {
                ui.label(RichText::new(t!("space-world-caches", size = size_text(caches))).weak());
            }
        });
        // Each part its own colour: the land of each dimension a shade of the worlds' blue (towards the words' colour,
        // so it stays as easy to see on either page), caches orange.
        let words = ui.visuals().strong_text_color();
        let color = |k: usize, p: &Part| match p.what {
            What::Terrain => mix(*BLUE, words, 0.18 * k.min(3) as f32),
            _ => group_color(p.what.group()),
        };
        let mut lands = 0;
        let pieces: Vec<(Color32, u64)> = w
            .parts
            .iter()
            .map(|p| {
                let c = color(lands, p);
                lands += (p.what == What::Terrain) as usize;
                (c, p.size.bytes)
            })
            .collect();
        ui.add_space(4.0);
        bar(ui, &pieces);
        ui.add_space(6.0);
        let mut act = RowAct::default();
        for p in w.parts.iter().filter(|p| !p.freeable()) {
            part_row(ui, p, None, false, true, &mut act);
        }
        // Far land: drawn, and each of its files in words, before what may be freed of it.
        let (hints, far) = self.space.of(&self.root).map_or_else(Default::default, |c| (c.hints.clone(), c.far.clone()));
        let has = |what: What| w.parts.iter().any(|p| p.what == what);
        if has(What::Voxy) || has(What::Vss) || has(What::Dh) {
            ui.add_space(12.0);
            card(ui, |ui| {
                ui.label(RichText::new(t!("space-far-title")).strong().size(16.5));
                ui.add_space(4.0);
                far_scheme(ui, &far);
                ui.add_space(8.0);
                ui.label(RichText::new(t!("space-why-title")).strong());
                far_why(ui, &w, &far);
            });
        }
        self.space_free(ui, &w.parts, &mut act, true);
        let here: Vec<Hint> = hints.into_iter().filter(|h| if matches!(h.knob, Knob::VssLand | Knob::VssStore) { has(What::Vss) } else { has(What::Voxy) }).collect();
        self.space_hints(ui, &here, &far, true);
        self.space_acts(act);
    }

    /// The question before deleting or changing a setting: its button opens after a few seconds.
    pub(crate) fn space_window(&mut self, ctx: &egui::Context) {
        self.copies_back_window(ctx);
        let Some(a) = &self.space.ask else { return };
        let now = ctx.input(|i| i.time);
        // Not an animation: the wait stays when the system's animations are off. A kind of deleting whose wait was
        // switched off opens at once.
        let skip = a.deleting.filter(|_| !a.always);
        let left = if skip.is_some_and(|k| !self.waits.on(k)) { 0.0 } else { (WAIT - (now - a.opened)).max(0.0) };
        let forever = a.deleting.is_some();
        // What may go while the game is open (a backup, old logs) does not wait for it, as `App::run` does not.
        let blocked = forever && self.play.running && !a.fixes.iter().all(|f| matches!(f, Fix::Clean(c) if c.anytime()));
        let (why, cancel) = (if blocked { t!("space-ask-game") } else { t!("space-ask-wait") }, t!("common-cancel"));
        let (icon, color) = if forever { (Icon::Trash, *ORANGE) } else { (Icon::Sliders, *GREEN) };
        let mut ask = WaitAsk {
            id: "space-ask",
            icon: (icon, color),
            title: &a.title,
            go: (if forever { Icon::Trash } else { Icon::Check }, &a.ok, if forever { *RED } else { ACCENT }),
            can: !blocked,
            left,
            wait: WAIT,
            why: &why,
            back: (&cancel, None),
            skip: skip.map(|k| (k, self.waits)),
        };
        let answer = wait_ask(ctx, &mut ask, |ui| {
            if !a.text.is_empty() {
                ui.add(egui::Label::new(a.text.as_str()).wrap());
                ui.add_space(6.0);
            }
            for (head, text) in &a.warn {
                if head.is_empty() {
                    tinted(ui, *ORANGE, |ui| {
                        ui.horizontal_top(|ui| {
                            crate::ui::icons::show(ui, Icon::Alert, 17.0, *ORANGE);
                            ui.add(egui::Label::new(text).wrap());
                        });
                    });
                } else {
                    banner(ui, *ORANGE, head, text);
                }
                ui.add_space(6.0);
            }
            ui.vertical(|ui| {
                for (what, then, bytes) in &a.rows {
                    ui.horizontal_top(|ui| {
                        bullet(ui, color);
                        ui.vertical(|ui| {
                            ui.scope(|ui| {
                                ui.spacing_mut().interact_size.y = 0.0; // by its dot, not in the middle of a button's height
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(what).strong());
                                    if *bytes > 0 {
                                        ui.label(RichText::new(size_text(*bytes)).weak());
                                    }
                                });
                            });
                            if !then.is_empty() {
                                ui.add(egui::Label::new(RichText::new(then).weak()).wrap());
                            }
                        });
                    });
                }
            });
            if blocked {
                ui.add_space(6.0);
                banner(ui, ORANGE, &t!("space-ask-game"), &t!("space-ask-game.text"));
            }
        });
        if let Some((_, waits)) = ask.skip.filter(|(_, w)| *w != self.waits) {
            self.waits = waits;
            self.waits.save(&self.root);
        }
        if blocked && left <= 0.0 {
            ctx.request_repaint_after(std::time::Duration::from_secs(1)); // waits for the game to close (looked for every few seconds)
        }
        match answer {
            Some(true) => {
                let a = self.space.ask.take().expect("asked");
                self.space.again = true;
                self.run_at(a.at, a.fixes);
            }
            Some(false) => self.space.ask = None,
            None => {}
        }
    }
}

#[cfg(test)]
impl App {
    /// «Место на диске» with the game folder counted at once, without the other launchers' ones.
    pub(crate) fn space_counted(&mut self) {
        let job = Job { root: self.root.clone(), cache: self.root.join("modivi/space.tsv"), mods: Default::default(), others: Vec::new(), fresh: true };
        self.space.counted = Some(Box::new(count(&job)));
        self.space.asked = self.ctx.input(|i| i.time);
        self.tab = Tab::Space;
    }
}

/// A part's name with its world, for the question.
fn where_title(p: &Part) -> String {
    if p.world.is_empty() || p.what.group() != Group::Caches { title(p) } else { t!("space-in-world-full", what = title(p), name = &p.world) }
}

#[test]
fn one_spinner_during_the_first_count_and_a_recount() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let root = crate::testkit::game_folder("space-spinner");
    let mut app = App::before_check(&ctx, root.clone());
    app.report = Some(model::Report::default());
    app.space.counting = true;
    for counted in [None, Some(Box::new(Counted { root: root.clone(), ..Default::default() }))] {
        app.space.counted = counted;
        let mut out = ctx.run_ui(Default::default(), |ui| app.space_page(ui));
        let tree = out.platform_output.accesskit_update.take().unwrap();
        out.textures_delta.clear();
        assert_eq!(tree.nodes.iter().filter(|(_, n)| n.role() == egui::accesskit::Role::ProgressIndicator).count(), 1);
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_recount_waits_for_the_first_count() {
    let mut app = App::before_check(&egui::Context::default(), crate::testkit::game_folder("recount"));
    app.space.counting = true;
    app.space_count(true);
    app.space.again = true;
    app.space_scanned();
    assert_eq!(app.space.pending, Some(true));
}

#[test]
fn a_missing_world_does_not_restart_counts_each_minute() {
    let root = crate::testkit::game_folder("space-missing-world");
    let ctx = egui::Context::default();
    let mut app = App::before_check(&ctx, root.clone());
    app.space.counted = Some(Box::new(Counted { root: root.clone(), ..Default::default() }));
    let mut checked = false;
    for now in [70.0, 140.0, 210.0] {
        let mut out = ctx.run_ui(egui::RawInput { time: Some(now), ..Default::default() }, |ui| {
            app.world_space_ui(ui, &root.join("saves/missing"), &mut checked);
        });
        out.textures_delta.clear();
        // Without a report, a request is only queued. No real disk scan runs.
        assert_eq!(app.space.pending.take(), (now == 70.0).then_some(false));
    }
    let _ = std::fs::remove_dir_all(root);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long group's name in a narrow window goes on the next line, not past the card's edge: in the legend and in the
    /// heading of its card.
    #[test]
    fn the_legend_fits_a_narrow_window() {
        let ctx = egui::Context::default();
        let mut right: f32 = 0.0;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.set_max_width(220.0);
            let edge = ui.max_rect().right(); // it moves with what is too wide
            ui.horizontal_wrapped(|ui| {
                legend_item(ui, Color32::WHITE, "Welten", "3,9 GB");
                legend_item(ui, Color32::WHITE, "Mods, Ressourcenpakete und Einstellungen", "210 MB");
            });
            group_head(ui, Color32::WHITE, "Mods, Ressourcenpakete und Einstellungen", "210 MB");
            right = ui.min_rect().right() - edge;
        });
        out.textures_delta.clear();
        assert!(right <= 0.5, "{right} points too wide");
    }

    /// The row of the copies keeps inside the card at any width, folded or not.
    #[test]
    fn the_row_of_copies_fits() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let part = Part { what: What::WorldBackups, path: "backups".into(), size: Size { bytes: 14 << 30, files: 9, newest: 0 }, label: Label::Yours, name: String::new(), world: String::new(), dim: String::new(), clean: None };
        for wide in [230.0, 300.0, 380.0, 460.0, 700.0] {
            for open in [false, true] {
                let mut over = 0.0;
                let mut out = ctx.run_ui(Default::default(), |ui| {
                    ui.set_max_width(wide);
                    let edge = ui.max_rect();
                    copies_row(ui, &part, open, &mut RowAct::default());
                    over = (ui.min_rect().right() - edge.right()).max(edge.left() - ui.min_rect().left());
                });
                out.textures_delta.clear();
                assert!(over <= 0.5, "{over} points too wide in {wide}");
            }
        }
    }
}
