//! Small line icons, drawn with the painter: the built-in fonts have no icon glyphs, and an icon font or
//! pictures would be one more thing to load. Each icon is a few lines and circles in a square.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Shape, Stroke, vec2};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Icon {
    Alert,
    Cube,
    Books,
    Picture,
    Sun,
    Globe,
    Bolt,
    Search,
    Funnel, // a search kept to some mods: a funnel, as filters are drawn
    Up,
    Share,
    Clock,
    Trash,
    Gear,
    Folder,
    Out, // opens outside Modivi, in the browser: a link
    Play,
    Pause, // two bars: the work waits until «Продолжить»
    Refresh,
    Undo, // takes the last step back: a hooked arrow pointing back
    Redo, // does it again: the same arrow, mirrored
    Check,
    Help,
    Info, // a note, nothing to mend: the letter i in a ring
    Power, // switched off
    Pin,   // a mod pinned to its version: "Update all" leaves it alone
    Home,
    Dots, // "more"
    Chip, // the computer's memory
    Card, // a graphics card: a board with its fan
    Disk, // the computer's disk: «Место на диске»
    Keyboard, // the game's keys
    Gauge,    // the game's speed
    Map,  // datapacks: they live in worlds (the globe is the language)
    Layers, // what a world's map shows over its colours
    Target, // the map goes to the player ("to me", as map mods have it)
    Fit,    // the map shows the whole world
    Plus,   // adds something new: «Добавить новое» (the magnifier is for searching)
    Close,  // closes a card on the map (the font has no cross)
    List,   // the lists of what is in a world, opened over its map
    Land,   // a world's map seen from above, on the land's top (not cut lower down)
    Down, // take: the other way from Up
    Left,  // with Up and Down: moves a world's map that way
    Right,
    Wifi,
    Sliders, // a mod's or a shader's own settings (the gear is Modivi's)
    Next,    // into a part of the settings
    Moon,    // the dark theme
    Contrast, // how the window looks; the theme "as the system says"
    Friends, // playing with friends: their server
    Heart,   // supporting Modivi
    Access,  // «Специальные возможности»: a person with arms held out, in a ring, as systems mark it
    TextSize, // the size of the text: a big letter and a small one
    Motion,   // less motion: a ball and the lines it leaves behind
    Message,  // the messages at the bottom of the window: a speech bubble
    Choose,   // «Подобрать моды»: a list with ticks, as answers given
    Server,   // «Свой сервер»: two boxes stacked, as a server rack, each with its light
    Star,     // a star on GitHub, as GitHub draws its own
    Apps,     // the system's menu of programs: four tiles
    Copy,     // copies to the clipboard: two sheets, one over the other
    Eye,      // fair play on a world's map: what one could see oneself
    Bare,     // a world's map alone, all over it hidden (F1): arrows out to two corners, as for a full screen
    TurnLeft, // the 3D view turns: an arrow round over the top, as a turntable seen from the front
    TurnRight,
    TiltUp, // the 3D view looks from higher up: an arrow up round the side
    TiltDown,
    Rise, // flying in 3D: up, an arrow up from the ground (a line under it)
    Sink, // down to the ground
    Gem,  // traders: an emerald
    Cup,  // advancements: a cup with two handles
    Paw,  // mobs: a paw's print
    Ruler, // «Изучить»: a ruler lying aslant, with its marks
    XRay,  // «Рентген» in 3D: a block as its edges only, near and far, and what lies in it seen through
    Spark, // AI apps: a star of four points and a small one, as they mark themselves
    Moves, // the buttons that move a world's map and 3D view, shown or hidden: four arrows out from the middle
}

/// The tick of `Icon::Check`, in parts of its square.
const CHECK: [(f32, f32); 3] = [(0.16, 0.52), (0.41, 0.76), (0.86, 0.26)];

/// The points of `Icon::Check`'s tick in `rect` (a square): to draw it a part of its way (`ui::along`).
pub fn check_in(rect: Rect) -> [Pos2; 3] {
    let s = rect.width().min(rect.height());
    let o = rect.center() - vec2(s, s) / 2.0;
    CHECK.map(|(x, y)| Pos2::new(o.x + x * s, o.y + y * s))
}

/// `Icon::Check` drawn `k` (0..1) of its way, with the icon's own line: a tick that draws itself.
pub fn check(p: &egui::Painter, rect: Rect, k: f32, color: impl Into<Color32>) {
    let s = rect.width().min(rect.height());
    crate::ui::along(p, &check_in(rect), k, Stroke::new((s * 0.085).max(1.3), color.into()));
}

/// Draws `icon` into `rect` (a square) with lines of `color`.
pub fn paint(p: &egui::Painter, rect: Rect, icon: Icon, color: impl Into<Color32>) {
    turned(p, rect, icon, color, 0.0);
}

/// `paint`, the icon turned `angle` radians round its middle (clockwise on the screen; less than 0 the other way): the
/// gear under the pointer, «Вернуть»'s arrow going back. Its lines and dots turn, the boxes of some icons do not: for
/// round icons.
pub fn turned(p: &egui::Painter, rect: Rect, icon: Icon, color: impl Into<Color32>, angle: f32) {
    let color = color.into();
    let s = rect.width().min(rect.height());
    let o = rect.center() - vec2(s, s) / 2.0;
    let (sin, cos) = angle.sin_cos();
    let at = |x: f32, y: f32| {
        let d = vec2((x - 0.5) * s, (y - 0.5) * s);
        if angle == 0.0 { Pos2::new(o.x + x * s, o.y + y * s) } else { rect.center() + vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos) }
    };
    let stroke = Stroke::new((s * 0.085).max(1.3), color);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), stroke));
    };
    let closed = |pts: &[(f32, f32)]| {
        p.add(Shape::closed_line(pts.iter().map(|&(x, y)| at(x, y)).collect(), stroke));
    };
    let circle = |x: f32, y: f32, r: f32| {
        p.circle_stroke(at(x, y), r * s, stroke);
    };
    let arc = |x: f32, y: f32, r: f32, from: f32, to: f32| -> Vec<Pos2> {
        (0..=16).map(|i| from + (to - from) * i as f32 / 16.0).map(|a| at(x + r * a.cos(), y + r * a.sin())).collect()
    };
    match icon {
        Icon::Alert => {
            closed(&[(0.5, 0.1), (0.94, 0.86), (0.06, 0.86)]);
            line(&[(0.5, 0.38), (0.5, 0.6)]);
            p.circle_filled(at(0.5, 0.73), s * 0.055, color);
        }
        Icon::Cube => {
            closed(&[(0.5, 0.08), (0.9, 0.28), (0.5, 0.48), (0.1, 0.28)]);
            line(&[(0.1, 0.28), (0.1, 0.72), (0.5, 0.92), (0.9, 0.72), (0.9, 0.28)]);
            line(&[(0.5, 0.48), (0.5, 0.92)]);
        }
        Icon::Books => {
            closed(&[(0.1, 0.14), (0.31, 0.14), (0.31, 0.88), (0.1, 0.88)]);
            closed(&[(0.37, 0.24), (0.57, 0.24), (0.57, 0.88), (0.37, 0.88)]);
            closed(&[(0.62, 0.2), (0.79, 0.15), (0.95, 0.83), (0.78, 0.88)]);
        }
        Icon::Picture => {
            p.rect_stroke(Rect::from_min_max(at(0.08, 0.15), at(0.92, 0.85)), s * 0.1, stroke, egui::StrokeKind::Middle);
            line(&[(0.14, 0.78), (0.4, 0.48), (0.58, 0.66), (0.7, 0.54), (0.86, 0.72)]);
            circle(0.68, 0.33, 0.07);
        }
        Icon::Sun => {
            circle(0.5, 0.5, 0.19);
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0;
                line(&[(0.5 + 0.31 * a.cos(), 0.5 + 0.31 * a.sin()), (0.5 + 0.45 * a.cos(), 0.5 + 0.45 * a.sin())]);
            }
        }
        Icon::Globe => {
            circle(0.5, 0.5, 0.42);
            let oval: Vec<Pos2> = (0..=24).map(|i| i as f32 * TAU / 24.0).map(|a| at(0.5 + 0.18 * a.cos(), 0.5 + 0.42 * a.sin())).collect();
            p.add(Shape::line(oval, stroke));
            line(&[(0.08, 0.5), (0.92, 0.5)]);
        }
        Icon::Bolt => closed(&[(0.58, 0.04), (0.18, 0.56), (0.46, 0.56), (0.38, 0.96), (0.82, 0.4), (0.54, 0.4), (0.64, 0.04)]),
        Icon::Search => {
            circle(0.42, 0.42, 0.28);
            line(&[(0.63, 0.63), (0.9, 0.9)]);
        }
        Icon::Funnel => {
            closed(&[(0.1, 0.16), (0.9, 0.16), (0.58, 0.52), (0.58, 0.86), (0.42, 0.76), (0.42, 0.52)]);
        }
        Icon::Up => {
            line(&[(0.5, 0.9), (0.5, 0.14)]);
            line(&[(0.2, 0.43), (0.5, 0.12), (0.8, 0.43)]);
        }
        Icon::Down => {
            line(&[(0.5, 0.1), (0.5, 0.86)]);
            line(&[(0.2, 0.57), (0.5, 0.88), (0.8, 0.57)]);
        }
        Icon::Left => {
            line(&[(0.9, 0.5), (0.14, 0.5)]);
            line(&[(0.43, 0.2), (0.12, 0.5), (0.43, 0.8)]);
        }
        Icon::Right => {
            line(&[(0.1, 0.5), (0.86, 0.5)]);
            line(&[(0.57, 0.2), (0.88, 0.5), (0.57, 0.8)]);
        }
        Icon::Wifi => {
            for r in [0.2, 0.41, 0.62] {
                p.add(Shape::line(arc(0.5, 0.86, r, -0.375 * TAU, -0.125 * TAU), stroke));
            }
            p.circle_filled(at(0.5, 0.84), s * 0.07, color);
        }
        Icon::Share => {
            for (x, y) in [(0.24, 0.5), (0.76, 0.2), (0.76, 0.8)] {
                circle(x, y, 0.12);
            }
            line(&[(0.34, 0.44), (0.66, 0.26)]);
            line(&[(0.34, 0.56), (0.66, 0.74)]);
        }
        Icon::Clock => {
            circle(0.5, 0.5, 0.42);
            line(&[(0.5, 0.24), (0.5, 0.5), (0.7, 0.62)]);
        }
        Icon::Trash => {
            line(&[(0.12, 0.24), (0.88, 0.24)]);
            line(&[(0.38, 0.24), (0.4, 0.1), (0.6, 0.1), (0.62, 0.24)]);
            closed(&[(0.22, 0.24), (0.29, 0.9), (0.71, 0.9), (0.78, 0.24)]);
            line(&[(0.43, 0.4), (0.44, 0.76)]);
            line(&[(0.57, 0.4), (0.56, 0.76)]);
        }
        Icon::Gear => {
            circle(0.5, 0.5, 0.15);
            circle(0.5, 0.5, 0.31);
            let teeth = Stroke::new(stroke.width * 1.9, color);
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0;
                p.line_segment([at(0.5 + 0.31 * a.cos(), 0.5 + 0.31 * a.sin()), at(0.5 + 0.45 * a.cos(), 0.5 + 0.45 * a.sin())], teeth);
            }
        }
        Icon::Folder => closed(&[(0.07, 0.2), (0.38, 0.2), (0.47, 0.31), (0.93, 0.31), (0.93, 0.83), (0.07, 0.83)]),
        Icon::Out => {
            // A box with an arrow leaving it at the top right corner.
            line(&[(0.44, 0.16), (0.16, 0.16), (0.16, 0.84), (0.84, 0.84), (0.84, 0.56)]);
            line(&[(0.46, 0.54), (0.86, 0.14)]);
            line(&[(0.56, 0.14), (0.86, 0.14), (0.86, 0.44)]);
        }
        Icon::Play => {
            p.add(Shape::convex_polygon(vec![at(0.24, 0.12), at(0.88, 0.5), at(0.24, 0.88)], color, Stroke::NONE));
        }
        Icon::Pause => {
            for x in [0.24, 0.6] {
                p.rect_filled(Rect::from_min_max(at(x, 0.14), at(x + 0.16, 0.86)), s * 0.04, color);
            }
        }
        Icon::Refresh => {
            let pts = arc(0.5, 0.5, 0.36, -0.35 * TAU, 0.55 * TAU);
            let end = pts[pts.len() - 1];
            p.add(Shape::line(pts, stroke));
            // The arrow head at the end of the arc, pointing on along it.
            p.add(Shape::convex_polygon(vec![end + vec2(-0.16, -0.02) * s, end + vec2(0.13, -0.08) * s, end + vec2(0.0, 0.17) * s], color, Stroke::NONE));
        }
        Icon::Undo | Icon::Redo => {
            // Back along the top, round the right and under (redo: the same, mirrored).
            let m = |x: f32| if icon == Icon::Redo { 1.0 - x } else { x };
            let (from, to) = if icon == Icon::Redo { (0.75 * TAU, 0.25 * TAU) } else { (-0.25 * TAU, 0.25 * TAU) };
            let mut pts = vec![at(m(0.14), 0.36)];
            pts.extend(arc(m(0.6), 0.58, 0.22, from, to));
            pts.push(at(m(0.34), 0.8));
            p.add(Shape::line(pts, stroke));
            line(&[(m(0.34), 0.17), (m(0.13), 0.36), (m(0.34), 0.55)]);
        }
        Icon::TurnLeft | Icon::TurnRight => {
            // Half an ellipse over the top, the head at its end pointing to the front (down); left: mirrored.
            let m = |x: f32| if icon == Icon::TurnLeft { 1.0 - x } else { x };
            let pts: Vec<Pos2> = (0..=16).map(|i| TAU / 2.0 + TAU / 2.0 * i as f32 / 16.0).map(|a| at(m(0.48 + 0.38 * a.cos()), 0.56 + 0.26 * a.sin())).collect();
            p.add(Shape::line(pts, stroke));
            line(&[(m(0.72), 0.44), (m(0.86), 0.62), (m(0.98), 0.44)]);
        }
        Icon::TiltUp | Icon::TiltDown => {
            // Half an ellipse round the right side, the head at its top end pointing left; down: mirrored upside down.
            let m = |y: f32| if icon == Icon::TiltDown { 1.0 - y } else { y };
            let pts: Vec<Pos2> = (0..=16).map(|i| TAU / 4.0 - TAU / 2.0 * i as f32 / 16.0).map(|a| at(0.44 + 0.3 * a.cos(), m(0.52 + 0.38 * a.sin()))).collect();
            p.add(Shape::line(pts, stroke));
            line(&[(0.6, m(0.02)), (0.42, m(0.14)), (0.6, m(0.28))]);
        }
        Icon::Rise => {
            line(&[(0.5, 0.74), (0.5, 0.12)]);
            line(&[(0.24, 0.38), (0.5, 0.12), (0.76, 0.38)]);
            line(&[(0.16, 0.9), (0.84, 0.9)]);
        }
        Icon::Sink => {
            line(&[(0.5, 0.1), (0.5, 0.7)]);
            line(&[(0.24, 0.46), (0.5, 0.72), (0.76, 0.46)]);
            line(&[(0.16, 0.9), (0.84, 0.9)]);
        }
        Icon::Check => line(&CHECK),
        Icon::Help => {
            circle(0.5, 0.5, 0.42);
            let mut pts = arc(0.5, 0.38, 0.14, 0.5 * TAU, 1.15 * TAU);
            pts.extend([at(0.5, 0.56), at(0.5, 0.62)]);
            p.add(Shape::line(pts, stroke));
            p.circle_filled(at(0.5, 0.75), s * 0.055, color);
        }
        Icon::Info => {
            circle(0.5, 0.5, 0.42);
            p.circle_filled(at(0.5, 0.31), s * 0.062, color);
            line(&[(0.5, 0.46), (0.5, 0.72)]);
        }
        Icon::Power => {
            p.add(Shape::line(arc(0.5, 0.55, 0.36, -TAU / 6.0, TAU * 2.0 / 3.0), stroke));
            line(&[(0.5, 0.08), (0.5, 0.48)]);
        }
        Icon::Pin => {
            // A push pin seen from the side: its head, its body widening down, and the needle.
            line(&[(0.28, 0.1), (0.72, 0.1)]);
            closed(&[(0.37, 0.1), (0.37, 0.4), (0.2, 0.58), (0.8, 0.58), (0.63, 0.4), (0.63, 0.1)]);
            line(&[(0.5, 0.58), (0.5, 0.94)]);
        }
        Icon::Home => {
            line(&[(0.08, 0.48), (0.5, 0.12), (0.92, 0.48)]);
            line(&[(0.2, 0.4), (0.2, 0.88), (0.8, 0.88), (0.8, 0.4)]);
            line(&[(0.41, 0.88), (0.41, 0.64), (0.59, 0.64), (0.59, 0.88)]);
        }
        Icon::Dots => {
            for x in [0.18, 0.5, 0.82] {
                p.circle_filled(at(x, 0.5), s * 0.075, color);
            }
        }
        Icon::Map => {
            closed(&[(0.07, 0.22), (0.36, 0.1), (0.64, 0.22), (0.93, 0.1), (0.93, 0.78), (0.64, 0.9), (0.36, 0.78), (0.07, 0.9)]);
            line(&[(0.36, 0.1), (0.36, 0.78)]);
            line(&[(0.64, 0.22), (0.64, 0.9)]);
        }
        Icon::Layers => {
            // Sheets lying one over the other, seen from aside: the top one whole, the edges of two under it.
            closed(&[(0.5, 0.1), (0.92, 0.33), (0.5, 0.56), (0.08, 0.33)]);
            line(&[(0.08, 0.5), (0.5, 0.73), (0.92, 0.5)]);
            line(&[(0.08, 0.67), (0.5, 0.9), (0.92, 0.67)]);
        }
        Icon::Target => {
            circle(0.5, 0.5, 0.28);
            p.circle_filled(at(0.5, 0.5), s * 0.09, color);
            for (a, b) in [((0.5, 0.04), (0.5, 0.2)), ((0.5, 0.8), (0.5, 0.96)), ((0.04, 0.5), (0.2, 0.5)), ((0.8, 0.5), (0.96, 0.5))] {
                line(&[a, b]);
            }
        }
        Icon::Fit => {
            for c in [[(0.1, 0.36), (0.1, 0.1), (0.36, 0.1)], [(0.64, 0.1), (0.9, 0.1), (0.9, 0.36)], [(0.9, 0.64), (0.9, 0.9), (0.64, 0.9)], [(0.36, 0.9), (0.1, 0.9), (0.1, 0.64)]] {
                line(&c);
            }
        }
        Icon::Plus => {
            line(&[(0.5, 0.16), (0.5, 0.84)]);
            line(&[(0.16, 0.5), (0.84, 0.5)]);
        }
        Icon::Close => {
            line(&[(0.22, 0.22), (0.78, 0.78)]);
            line(&[(0.78, 0.22), (0.22, 0.78)]);
        }
        Icon::Land => {
            // Two hills on the ground's line: the land as a map shows it from above.
            closed(&[(0.05, 0.82), (0.36, 0.3), (0.53, 0.58), (0.67, 0.42), (0.95, 0.82)]);
        }
        Icon::Choose => {
            for y in [0.24, 0.5, 0.76] {
                line(&[(0.08, y), (0.17, y + 0.08), (0.32, y - 0.09)]);
                line(&[(0.44, y), (0.92, y)]);
            }
        }
        Icon::List => {
            for y in [0.25, 0.5, 0.75] {
                p.circle_filled(at(0.14, y), s * 0.07, color);
                line(&[(0.3, y), (0.9, y)]);
            }
        }
        Icon::Sliders => {
            for (y, knob) in [(0.22, 0.66), (0.5, 0.32), (0.78, 0.56)] {
                line(&[(0.1, y), (0.9, y)]);
                p.circle_filled(at(knob, y), s * 0.11, color);
            }
        }
        Icon::Next => line(&[(0.36, 0.16), (0.7, 0.5), (0.36, 0.84)]),
        Icon::Keyboard => {
            p.rect_stroke(Rect::from_min_max(at(0.05, 0.22), at(0.95, 0.78)), s * 0.1, stroke, egui::StrokeKind::Middle);
            for (y, xs) in [(0.38, &[0.2, 0.35, 0.5, 0.65, 0.8][..]), (0.5, &[0.27, 0.42, 0.57, 0.72][..])] {
                for &x in xs {
                    p.circle_filled(at(x, y), s * 0.045, color);
                }
            }
            line(&[(0.3, 0.64), (0.7, 0.64)]);
        }
        Icon::Gauge => {
            p.add(Shape::line(arc(0.5, 0.66, 0.42, 0.5 * TAU, TAU), stroke));
            let a = -0.14 * TAU; // the needle, far to the right: fast
            line(&[(0.5, 0.66), (0.5 + 0.3 * a.cos(), 0.66 + 0.3 * a.sin())]);
            p.circle_filled(at(0.5, 0.66), s * 0.075, color);
        }
        Icon::Moon => {
            // A crescent: a big arc, and a smaller one bitten out of it.
            let mut pts = arc(0.5, 0.5, 0.4, 0.038 * TAU, 0.741 * TAU);
            pts.extend(arc(0.74, 0.3, 0.33, 0.603 * TAU, 0.176 * TAU));
            p.add(Shape::closed_line(pts, stroke));
        }
        Icon::Contrast => {
            circle(0.5, 0.5, 0.4);
            let half: Vec<Pos2> = arc(0.5, 0.5, 0.4, -0.25 * TAU, 0.25 * TAU);
            p.add(Shape::convex_polygon(half, color, Stroke::NONE));
        }
        Icon::Friends => {
            // Two heads and shoulders, the one behind a little smaller.
            circle(0.66, 0.3, 0.12);
            p.add(Shape::line(arc(0.66, 0.78, 0.22, 0.5 * TAU, TAU), stroke));
            circle(0.36, 0.4, 0.14);
            p.add(Shape::line(arc(0.36, 0.92, 0.26, 0.5 * TAU, TAU), stroke));
        }
        Icon::Gem => {
            closed(&[(0.34, 0.06), (0.66, 0.06), (0.86, 0.3), (0.86, 0.7), (0.66, 0.94), (0.34, 0.94), (0.14, 0.7), (0.14, 0.3)]);
            closed(&[(0.42, 0.26), (0.58, 0.26), (0.66, 0.4), (0.66, 0.6), (0.58, 0.74), (0.42, 0.74), (0.34, 0.6), (0.34, 0.4)]);
        }
        Icon::Cup => {
            line(&[(0.24, 0.1), (0.76, 0.1), (0.74, 0.36), (0.64, 0.54), (0.5, 0.6), (0.36, 0.54), (0.26, 0.36), (0.24, 0.1)]);
            line(&[(0.24, 0.18), (0.08, 0.18), (0.1, 0.34), (0.28, 0.42)]);
            line(&[(0.76, 0.18), (0.92, 0.18), (0.9, 0.34), (0.72, 0.42)]);
            line(&[(0.5, 0.6), (0.5, 0.82)]);
            line(&[(0.28, 0.9), (0.72, 0.9)]);
        }
        Icon::Paw => {
            for (x, y) in [(0.2, 0.42), (0.4, 0.2), (0.62, 0.2), (0.82, 0.42)] {
                p.circle_filled(at(x, y), s * 0.1, color);
            }
            closed(&[(0.51, 0.46), (0.68, 0.58), (0.76, 0.76), (0.64, 0.86), (0.51, 0.8), (0.38, 0.86), (0.26, 0.76), (0.34, 0.58)]);
        }
        Icon::Ruler => {
            closed(&[(0.08, 0.66), (0.66, 0.08), (0.92, 0.34), (0.34, 0.92)]);
            // Its marks from the upper edge inward, every other one longer.
            for (k, long) in [(0.2, false), (0.35, true), (0.5, false), (0.65, true), (0.8, false)] {
                let d = if long { 0.14 } else { 0.08 };
                let (x, y) = (0.08 + k * 0.58, 0.66 - k * 0.58);
                line(&[(x, y), (x + d, y + d)]);
            }
        }
        Icon::XRay => {
            closed(&[(0.1, 0.36), (0.64, 0.36), (0.64, 0.9), (0.1, 0.9)]);
            closed(&[(0.36, 0.1), (0.9, 0.1), (0.9, 0.64), (0.36, 0.64)]);
            for (a, b) in [((0.1, 0.36), (0.36, 0.1)), ((0.64, 0.36), (0.9, 0.1)), ((0.64, 0.9), (0.9, 0.64)), ((0.1, 0.9), (0.36, 0.64))] {
                line(&[a, b]);
            }
            p.circle_filled(at(0.5, 0.5), s * 0.1, color);
        }
        Icon::Moves => {
            line(&[(0.5, 0.08), (0.5, 0.92)]);
            line(&[(0.08, 0.5), (0.92, 0.5)]);
            for head in [[(0.35, 0.23), (0.5, 0.08), (0.65, 0.23)], [(0.35, 0.77), (0.5, 0.92), (0.65, 0.77)], [(0.23, 0.35), (0.08, 0.5), (0.23, 0.65)], [(0.77, 0.35), (0.92, 0.5), (0.77, 0.65)]] {
                line(&head);
            }
        }
        Icon::Heart => {
            // Two round lobes meeting at a notch on top, and a point at the bottom.
            let mut pts = vec![at(0.5, 0.86)];
            pts.extend(arc(0.31, 0.38, 0.2, 0.4 * TAU, 0.95 * TAU));
            pts.extend(arc(0.69, 0.38, 0.2, 0.55 * TAU, 1.1 * TAU));
            p.add(Shape::closed_line(pts, stroke));
        }
        Icon::Access => {
            circle(0.5, 0.5, 0.44);
            p.circle_filled(at(0.5, 0.25), s * 0.075, color);
            line(&[(0.24, 0.37), (0.5, 0.42), (0.76, 0.37)]);
            line(&[(0.5, 0.42), (0.5, 0.6)]);
            line(&[(0.37, 0.8), (0.5, 0.6), (0.63, 0.8)]);
        }
        Icon::TextSize => {
            line(&[(0.06, 0.84), (0.33, 0.16), (0.6, 0.84)]);
            line(&[(0.17, 0.57), (0.49, 0.57)]);
            line(&[(0.6, 0.84), (0.77, 0.44), (0.94, 0.84)]);
            line(&[(0.67, 0.68), (0.87, 0.68)]);
        }
        Icon::Motion => {
            circle(0.66, 0.5, 0.22);
            line(&[(0.1, 0.34), (0.36, 0.34)]);
            line(&[(0.04, 0.5), (0.36, 0.5)]);
            line(&[(0.1, 0.66), (0.36, 0.66)]);
        }
        Icon::Message => {
            closed(&[(0.1, 0.16), (0.9, 0.16), (0.9, 0.68), (0.46, 0.68), (0.26, 0.86), (0.28, 0.68), (0.1, 0.68)]);
            line(&[(0.26, 0.34), (0.74, 0.34)]);
            line(&[(0.26, 0.5), (0.6, 0.5)]);
        }
        Icon::Chip => {
            p.rect_stroke(Rect::from_min_max(at(0.22, 0.22), at(0.78, 0.78)), s * 0.07, stroke, egui::StrokeKind::Middle);
            p.rect_stroke(Rect::from_min_max(at(0.38, 0.38), at(0.62, 0.62)), 0.0, stroke, egui::StrokeKind::Middle);
            for k in [0.36, 0.5, 0.64] {
                line(&[(k, 0.06), (k, 0.22)]);
                line(&[(k, 0.78), (k, 0.94)]);
                line(&[(0.06, k), (0.22, k)]);
                line(&[(0.78, k), (0.94, k)]);
            }
        }
        Icon::Card => {
            p.rect_stroke(Rect::from_min_max(at(0.14, 0.24), at(0.96, 0.72)), s * 0.07, stroke, egui::StrokeKind::Middle);
            line(&[(0.04, 0.1), (0.04, 0.9)]); // the plate it is screwed on by
            line(&[(0.04, 0.34), (0.14, 0.34)]);
            circle(0.66, 0.48, 0.14);
            line(&[(0.28, 0.4), (0.4, 0.4)]);
            line(&[(0.28, 0.56), (0.4, 0.56)]);
            line(&[(0.3, 0.72), (0.3, 0.84), (0.66, 0.84), (0.66, 0.72)]);
        }
        Icon::Server => {
            for (top, bottom) in [(0.12, 0.46), (0.54, 0.88)] {
                p.rect_stroke(Rect::from_min_max(at(0.12, top), at(0.88, bottom)), s * 0.08, stroke, egui::StrokeKind::Middle);
                let mid = (top + bottom) / 2.0;
                p.circle_filled(at(0.28, mid), s * 0.055, color);
                line(&[(0.48, mid), (0.74, mid)]);
            }
        }
        Icon::Spark => {
            closed(&[(0.42, 0.14), (0.52, 0.48), (0.84, 0.58), (0.52, 0.68), (0.42, 0.94), (0.32, 0.68), (0.04, 0.58), (0.32, 0.48)]);
            line(&[(0.82, 0.06), (0.82, 0.32)]);
            line(&[(0.69, 0.19), (0.95, 0.19)]);
        }
        Icon::Star => {
            // Five points, the inner corners at 0.4 of the outer ones, as GitHub's star.
            let pts: Vec<(f32, f32)> = (0..10)
                .map(|k| {
                    let a = -0.25 * TAU + k as f32 * TAU / 10.0;
                    let r = if k % 2 == 0 { 0.44 } else { 0.18 };
                    (0.5 + r * a.cos(), 0.54 + r * a.sin())
                })
                .collect();
            closed(&pts);
        }
        Icon::Apps => {
            for (x, y) in [(0.12, 0.12), (0.56, 0.12), (0.12, 0.56), (0.56, 0.56)] {
                p.rect_stroke(Rect::from_min_max(at(x, y), at(x + 0.32, y + 0.32)), s * 0.07, stroke, egui::StrokeKind::Middle);
            }
        }
        Icon::Copy => {
            p.rect_stroke(Rect::from_min_max(at(0.34, 0.1), at(0.9, 0.7)), s * 0.08, stroke, egui::StrokeKind::Middle);
            line(&[(0.66, 0.78), (0.66, 0.9), (0.1, 0.9), (0.1, 0.32), (0.24, 0.32)]);
        }
        Icon::Eye => {
            // The lids: two arcs meeting at the corners; the iris in the middle.
            let lid = |up: bool| -> Vec<Pos2> {
                (0..=16).map(|i| {
                    let t = i as f32 / 16.0;
                    let y = 0.5 + if up { -0.3 } else { 0.3 } * (std::f32::consts::PI * t).sin();
                    at(0.06 + 0.88 * t, y)
                }).collect()
            };
            p.add(Shape::line(lid(true), stroke));
            p.add(Shape::line(lid(false), stroke));
            circle(0.5, 0.5, 0.13);
        }
        Icon::Bare => {
            line(&[(0.56, 0.44), (0.86, 0.14)]);
            line(&[(0.56, 0.14), (0.86, 0.14), (0.86, 0.44)]);
            line(&[(0.44, 0.56), (0.14, 0.86)]);
            line(&[(0.14, 0.56), (0.14, 0.86), (0.44, 0.86)]);
        }
        Icon::Disk => {
            // A drive, as the system draws one: a box, a line across its foot, a light at the right.
            p.rect_stroke(Rect::from_min_max(at(0.1, 0.24), at(0.9, 0.76)), s * 0.1, stroke, egui::StrokeKind::Middle);
            line(&[(0.1, 0.56), (0.9, 0.56)]);
            p.circle_filled(at(0.74, 0.66), s * 0.05, color);
            line(&[(0.2, 0.66), (0.5, 0.66)]);
        }
    }
}

/// An icon inside a button, next to its text: `Button::new((icons::atom(Icon::Play, 18.0), "Играть"))`.
/// It takes the button's text colour.
pub fn atom<'a>(icon: Icon, size: f32) -> egui::Atom<'a> {
    egui::Atom::paint(vec2(size, size), move |ui, args| paint(ui.painter(), args.rect, icon, args.fallback_text_color))
}

/// An icon in a filled green button, white like its words: the text colour of the theme would be dark there on
/// the light theme.
pub fn atom_white<'a>(icon: Icon, size: f32) -> egui::Atom<'a> {
    egui::Atom::paint(vec2(size, size), move |ui, args| paint(ui.painter(), args.rect, icon, Color32::WHITE))
}

/// An icon in a button drawn `shift` away from its place and turned `angle` radians (`turned`), white (`atom_white`)
/// or in the button's text colour (`atom`): a playful touch, as «Играть»'s triangle pushing forward or the gear
/// turning. Its place in the button stays.
pub fn atom_moved<'a>(icon: Icon, size: f32, white: bool, shift: egui::Vec2, angle: f32) -> egui::Atom<'a> {
    egui::Atom::paint(vec2(size, size), move |ui, args| {
        let color = if white { Color32::WHITE } else { args.fallback_text_color };
        turned(ui.painter(), args.rect.translate(shift), icon, color, angle);
    })
}

/// An icon placed in the layout like a widget.
pub fn show(ui: &mut egui::Ui, icon: Icon, size: f32, color: impl Into<Color32>) -> egui::Response {
    let color = color.into();
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, icon, color);
    }
    resp
}
