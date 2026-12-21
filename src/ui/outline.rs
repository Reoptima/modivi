//! Modrinth's category pictures: small SVGs drawn with lines (Feather and Lucide icons). Only what they use is
//! read: `path`, `line`, `polyline`, `polygon`, `rect`, `circle`, `ellipse`, and `translate`, `scale`, `rotate`,
//! `matrix`. Every shape is drawn as its outline, which is how nearly all of them are meant to look; a filled one
//! (two of them) shows as a thin outline. No library: the pictures are a few dozen lines each.

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke};

/// A picture as lines in a box of 0..1 on both sides.
#[derive(Clone, Debug, Default)]
pub(crate) struct Outline {
    lines: Vec<Line>,
}

#[derive(Clone, Debug)]
struct Line {
    points: Vec<Pos2>,
    closed: bool,
    width: f32, // of the box
}

/// The style a shape inherits from the groups around it.
#[derive(Clone, Copy)]
struct Style {
    stroke: bool,
    fill: bool,
    width: f32,
    m: [f32; 6], // a b c d e f: x' = a x + c y + e, y' = b x + d y + f
}

const ONE: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn times(p: [f32; 6], q: [f32; 6]) -> [f32; 6] {
    [p[0] * q[0] + p[2] * q[1], p[1] * q[0] + p[3] * q[1], p[0] * q[2] + p[2] * q[3], p[1] * q[2] + p[3] * q[3], p[0] * q[4] + p[2] * q[5] + p[4], p[1] * q[4] + p[3] * q[5] + p[5]]
}

fn apply(m: &[f32; 6], (x, y): (f32, f32)) -> (f32, f32) {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

/// `translate(3 .7) scale(1.2)` and the like, as one matrix.
fn transform(s: &str) -> [f32; 6] {
    let mut m = ONE;
    for part in s.split(')') {
        let Some((name, args)) = part.split_once('(') else { continue };
        let a = numbers(args);
        let at = |i: usize, or: f32| a.get(i).copied().unwrap_or(or);
        let step = match name.trim().trim_start_matches(',').trim() {
            "translate" => [1.0, 0.0, 0.0, 1.0, at(0, 0.0), at(1, 0.0)],
            "scale" => [at(0, 1.0), 0.0, 0.0, at(1, at(0, 1.0)), 0.0, 0.0],
            "rotate" => {
                let (sin, cos) = at(0, 0.0).to_radians().sin_cos();
                let (cx, cy) = (at(1, 0.0), at(2, 0.0));
                // About (cx, cy): move there, turn, move back.
                times(times([1.0, 0.0, 0.0, 1.0, cx, cy], [cos, sin, -sin, cos, 0.0, 0.0]), [1.0, 0.0, 0.0, 1.0, -cx, -cy])
            }
            "matrix" if a.len() == 6 => [a[0], a[1], a[2], a[3], a[4], a[5]],
            _ => ONE,
        };
        m = times(m, step);
    }
    m
}

/// The numbers in a list such as "16.24 7.76 14.12,14.12" or "M2.27-1.5.5": signs and second points start new ones.
fn numbers(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut n = Numbers { s: s.as_bytes(), at: 0 };
    while let Some(x) = n.next() {
        out.push(x);
    }
    out
}

/// Reads numbers (and, for arcs, one-digit flags) one at a time.
struct Numbers<'a> {
    s: &'a [u8],
    at: usize,
}

impl Numbers<'_> {
    fn skip(&mut self) {
        while self.at < self.s.len() && (self.s[self.at].is_ascii_whitespace() || self.s[self.at] == b',') {
            self.at += 1;
        }
    }

    /// Is a number next (not a command letter, not the end)?
    fn ahead(&mut self) -> bool {
        self.skip();
        self.s.get(self.at).is_some_and(|c| c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.'))
    }

    fn next(&mut self) -> Option<f32> {
        if !self.ahead() {
            return None;
        }
        let start = self.at;
        if matches!(self.s[self.at], b'-' | b'+') {
            self.at += 1;
        }
        let (mut dot, mut exp) = (false, false);
        while let Some(&c) = self.s.get(self.at) {
            match c {
                b'0'..=b'9' => {}
                b'.' if !dot && !exp => dot = true,
                b'e' | b'E' if !exp => {
                    exp = true;
                    if matches!(self.s.get(self.at + 1), Some(b'-' | b'+')) {
                        self.at += 1;
                    }
                }
                _ => break,
            }
            self.at += 1;
        }
        std::str::from_utf8(&self.s[start..self.at]).ok()?.parse().ok()
    }

    /// An arc's flag: a single 0 or 1, which may stand right against the next number ("0 011 5").
    fn flag(&mut self) -> Option<bool> {
        self.skip();
        let c = *self.s.get(self.at)?;
        self.at += 1;
        match c {
            b'0' => Some(false),
            b'1' => Some(true),
            _ => None,
        }
    }
}

/// Points along an elliptical arc, from `from` to `to` (SVG's endpoint form, with its flags), `from` left out.
#[allow(clippy::too_many_arguments)] // SVG's own seven numbers
fn arc(from: (f32, f32), rx: f32, ry: f32, turn: f32, large: bool, sweep: bool, to: (f32, f32), out: &mut Vec<(f32, f32)>) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx < 1e-6 || ry < 1e-6 || from == to {
        out.push(to);
        return;
    }
    let (sin, cos) = turn.to_radians().sin_cos();
    let (dx, dy) = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    // Too small a radius for the two ends: SVG scales it up until it just fits.
    let grow = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if grow > 1.0 {
        (rx, ry) = (rx * grow.sqrt(), ry * grow.sqrt());
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let k = if den > 0.0 { (num / den).max(0.0).sqrt() } else { 0.0 } * if large == sweep { -1.0 } else { 1.0 };
    let (cx1, cy1) = (k * rx * y1 / ry, -k * ry * x1 / rx);
    let (cx, cy) = (cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.0, sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.0);
    let angle = |ux: f32, uy: f32| uy.atan2(ux);
    let start = angle((x1 - cx1) / rx, (y1 - cy1) / ry);
    let mut span = angle((-x1 - cx1) / rx, (-y1 - cy1) / ry) - start;
    let tau = std::f32::consts::TAU;
    if sweep && span < 0.0 {
        span += tau;
    } else if !sweep && span > 0.0 {
        span -= tau;
    }
    let n = ((span.abs() / (tau / 24.0)).ceil() as usize).max(2);
    for i in 1..=n {
        let a = start + span * i as f32 / n as f32;
        let (x, y) = (rx * a.cos(), ry * a.sin());
        out.push((cos * x - sin * y + cx, sin * x + cos * y + cy));
    }
}

fn bezier(p: [(f32, f32); 4], out: &mut Vec<(f32, f32)>) {
    for i in 1..=10 {
        let t = i as f32 / 10.0;
        let u = 1.0 - t;
        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        out.push((a * p[0].0 + b * p[1].0 + c * p[2].0 + d * p[3].0, a * p[0].1 + b * p[1].1 + c * p[2].1 + d * p[3].1));
    }
}

/// A path's `d` as runs of points, each with whether it closes.
fn path(d: &str) -> Vec<(Vec<(f32, f32)>, bool)> {
    let mut runs = Vec::new();
    let mut run: Vec<(f32, f32)> = Vec::new();
    let mut n = Numbers { s: d.as_bytes(), at: 0 };
    let (mut cur, mut start, mut ctrl) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32), None::<(f32, f32)>);
    let mut cmd = b'M';
    let end = |run: &mut Vec<(f32, f32)>, runs: &mut Vec<(Vec<(f32, f32)>, bool)>, closed: bool| {
        if run.len() > 1 {
            runs.push((std::mem::take(run), closed));
        } else {
            run.clear();
        }
    };
    loop {
        n.skip();
        if let Some(&c) = n.s.get(n.at) {
            if c.is_ascii_alphabetic() {
                cmd = c;
                n.at += 1;
            } else if !n.ahead() {
                n.at += 1; // something it does not know: step over it
                continue;
            }
        } else {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { cur } else { (0.0, 0.0) };
        let pt = |n: &mut Numbers| Some((n.next()? + base.0, n.next()? + base.1));
        let up = cmd.to_ascii_uppercase();
        // A line drawn right after a "Z" starts where that one closed.
        if up != b'M' && up != b'Z' && run.is_empty() {
            run.push(cur);
        }
        match up {
            b'Z' => {
                end(&mut run, &mut runs, true);
                cur = start;
                ctrl = None;
                cmd = if rel { b'l' } else { b'L' }; // stray numbers after it: lines on from here, never a loop
                continue;
            }
            b'M' => {
                let Some(p) = pt(&mut n) else { break };
                end(&mut run, &mut runs, false);
                (cur, start) = (p, p);
                run.push(p);
                cmd = if rel { b'l' } else { b'L' }; // more pairs after a move are lines
                ctrl = None;
            }
            b'L' => {
                let Some(p) = pt(&mut n) else { break };
                cur = p;
                run.push(p);
                ctrl = None;
            }
            b'H' => {
                let Some(x) = n.next() else { break };
                cur.0 = x + base.0;
                run.push(cur);
                ctrl = None;
            }
            b'V' => {
                let Some(y) = n.next() else { break };
                cur.1 = y + base.1;
                run.push(cur);
                ctrl = None;
            }
            b'C' | b'S' => {
                let c1 = if cmd.eq_ignore_ascii_case(&b'C') {
                    let Some(p) = pt(&mut n) else { break };
                    p
                } else {
                    // The first control point mirrors the last one, if the step before was a curve.
                    ctrl.map_or(cur, |c| (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1))
                };
                let (Some(c2), Some(p)) = (pt(&mut n), pt(&mut n)) else { break };
                bezier([cur, c1, c2, p], &mut run);
                (cur, ctrl) = (p, Some(c2));
            }
            b'Q' | b'T' => {
                let c = if cmd.eq_ignore_ascii_case(&b'Q') {
                    let Some(p) = pt(&mut n) else { break };
                    p
                } else {
                    ctrl.map_or(cur, |c| (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1))
                };
                let Some(p) = pt(&mut n) else { break };
                // A quadratic curve is a cubic one with its control points two thirds of the way to `c`.
                let third = |a: (f32, f32)| (a.0 + 2.0 / 3.0 * (c.0 - a.0), a.1 + 2.0 / 3.0 * (c.1 - a.1));
                bezier([cur, third(cur), third(p), p], &mut run);
                (cur, ctrl) = (p, Some(c));
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(turn)) = (n.next(), n.next(), n.next()) else { break };
                let (Some(large), Some(sweep)) = (n.flag(), n.flag()) else { break };
                let Some(p) = pt(&mut n) else { break };
                arc(cur, rx, ry, turn, large, sweep, p, &mut run);
                cur = p;
                ctrl = None;
            }
            _ => {
                // An unknown command: skip its numbers.
                while n.next().is_some() {}
            }
        }
    }
    end(&mut run, &mut runs, false);
    runs
}

/// `name="value"` pairs of one tag.
fn attrs(tag: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = tag;
    while let Some(eq) = rest.find('=') {
        let name = rest[..eq].trim().rsplit(|c: char| c.is_whitespace()).next().unwrap_or("");
        let after = rest[eq + 1..].trim_start();
        let Some(q) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else { break };
        let Some(close) = after[1..].find(q) else { break };
        out.push((name, &after[1..1 + close]));
        rest = &after[close + 2..];
    }
    out
}

/// Reads a picture. None when there is nothing to draw in it.
pub(crate) fn read(svg: &str) -> Option<Outline> {
    let mut lines = Vec::new();
    let mut stack: Vec<Style> = vec![Style { stroke: false, fill: true, width: 1.0, m: ONE }];
    let mut view: Option<(f32, f32, f32)> = None; // x, y, size
    let mut rest = svg;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>') else { break };
        let tag = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if tag.starts_with('/') {
            if stack.len() > 1 {
                stack.pop();
            }
            continue;
        }
        let alone = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let name = tag.split(|c: char| c.is_whitespace()).next().unwrap_or("");
        let a = attrs(&tag[name.len()..]);
        let get = |k: &str| a.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
        let num = |k: &str| get(k).and_then(|v| v.trim().trim_end_matches("px").parse::<f32>().ok()).unwrap_or(0.0);
        let mut st = *stack.last()?;
        if let Some(v) = get("stroke") {
            st.stroke = v != "none";
        }
        if let Some(v) = get("fill") {
            st.fill = v != "none";
        }
        if let Some(w) = get("stroke-width").and_then(|v| v.trim().parse().ok()) {
            st.width = w;
        }
        if let Some(t) = get("transform") {
            st.m = times(st.m, transform(t));
        }
        if name == "svg" {
            let vb = get("viewBox").map(numbers).filter(|v| v.len() == 4);
            view = Some(vb.map_or((0.0, 0.0, 24.0), |v| (v[0], v[1], v[2].max(v[3]))));
        }
        let mut shapes: Vec<(Vec<(f32, f32)>, bool)> = Vec::new();
        match name {
            "path" => shapes = path(get("d").unwrap_or("")),
            "line" => shapes.push((vec![(num("x1"), num("y1")), (num("x2"), num("y2"))], false)),
            "polyline" | "polygon" => {
                let v = numbers(get("points").unwrap_or(""));
                shapes.push((v.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])).collect(), name == "polygon"));
            }
            "circle" | "ellipse" => {
                let (cx, cy) = (num("cx"), num("cy"));
                let (rx, ry) = if name == "circle" { (num("r"), num("r")) } else { (num("rx"), num("ry")) };
                let round = (0..32).map(|i| i as f32 / 32.0 * std::f32::consts::TAU).map(|t| (cx + rx * t.cos(), cy + ry * t.sin())).collect();
                shapes.push((round, true));
            }
            "rect" => {
                let (x, y, w, h) = (num("x"), num("y"), num("width"), num("height"));
                let rx = get("rx").map(|_| num("rx")).or(get("ry").map(|_| num("ry"))).unwrap_or(0.0).min(w / 2.0);
                let ry = get("ry").map(|_| num("ry")).unwrap_or(rx).min(h / 2.0);
                let mut p = Vec::new();
                if rx > 0.0 && ry > 0.0 {
                    p.push((x + rx, y));
                    p.push((x + w - rx, y));
                    arc((x + w - rx, y), rx, ry, 0.0, false, true, (x + w, y + ry), &mut p);
                    p.push((x + w, y + h - ry));
                    arc((x + w, y + h - ry), rx, ry, 0.0, false, true, (x + w - rx, y + h), &mut p);
                    p.push((x + rx, y + h));
                    arc((x + rx, y + h), rx, ry, 0.0, false, true, (x, y + h - ry), &mut p);
                    p.push((x, y + ry));
                    arc((x, y + ry), rx, ry, 0.0, false, true, (x + rx, y), &mut p);
                } else {
                    p = vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
                }
                shapes.push((p, true));
            }
            _ => {}
        }
        if st.stroke || st.fill {
            let (vx, vy, size) = view.unwrap_or((0.0, 0.0, 24.0));
            // A filled shape with no line of its own shows as a thin outline, as wide as a line of a 24 box.
            let width = if st.stroke { st.width } else { 0.0 };
            let scale = (st.m[0] * st.m[3] - st.m[1] * st.m[2]).abs().sqrt();
            let width = (width * scale / size).max(if st.fill { 1.2 / 24.0 } else { 0.0 });
            for (pts, closed) in shapes {
                let mut points: Vec<Pos2> = pts.into_iter().map(|p| apply(&st.m, p)).map(|(x, y)| Pos2::new((x - vx) / size, (y - vy) / size)).collect();
                // A point twice in a row (a path closed where it began, "h0" dots) is a line of no length: drawn,
                // its corner would stick out as a spike.
                points.dedup_by(|a, b| (*a - *b).length() < 1e-4);
                if closed && points.len() > 2 && (points[0] - points[points.len() - 1]).length() < 1e-4 {
                    points.pop();
                }
                if !points.is_empty() && width > 0.0 {
                    lines.push(Line { points, closed, width });
                }
            }
        }
        if !alone {
            stack.push(st);
        }
    }
    (!lines.is_empty()).then_some(Outline { lines })
}

impl Outline {
    /// Draws the picture into `rect` (a square) with lines of `color`.
    pub(crate) fn paint(&self, p: &egui::Painter, rect: Rect, color: Color32) {
        let s = rect.width().min(rect.height());
        let o = rect.center() - egui::vec2(s, s) / 2.0;
        for l in &self.lines {
            let w = (l.width * s).max(1.1);
            let pts: Vec<Pos2> = l.points.iter().map(|q| o + q.to_vec2() * s).collect();
            // A line no longer than it is wide is a dot (Feather draws dots so, with round ends).
            let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
            if (hi - lo).length() < w {
                p.circle_filled(lo + (hi - lo) / 2.0, w / 2.0, color);
            } else if l.closed {
                p.add(Shape::closed_line(pts, Stroke::new(w, color)));
            } else {
                p.add(Shape::line(pts, Stroke::new(w, color)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(o: &Outline) -> (Pos2, Pos2) {
        let all = o.lines.iter().flat_map(|l| l.points.iter().copied());
        all.fold((Pos2::new(9.0, 9.0), Pos2::new(-9.0, -9.0)), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }

    /// Modrinth's "adventure": a circle and a closed polygon, drawn with lines of 2 in a box of 24.
    #[test]
    fn reads_shapes() {
        let svg = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>"#;
        let o = read(svg).unwrap();
        assert_eq!(o.lines.len(), 2);
        assert!(o.lines.iter().all(|l| l.closed && (l.width - 2.0 / 24.0).abs() < 1e-4));
        let (lo, hi) = bounds(&o);
        assert!((lo.x - 2.0 / 24.0).abs() < 0.01 && (hi.y - 22.0 / 24.0).abs() < 0.01, "{lo:?} {hi:?}");
    }

    /// Paths: relative commands, compact numbers, arcs (with flags written together), and curves.
    #[test]
    fn reads_paths() {
        // Half a circle over the top: from (2,12) to (22,12) through (12,2).
        let top = path("M2 12A10 10 0 0 1 22 12");
        let ys: Vec<f32> = top[0].0.iter().map(|p| p.1).collect();
        assert!(ys.iter().cloned().fold(f32::MAX, f32::min) < 2.1, "{ys:?}");
        let end = *top[0].0.last().unwrap();
        assert!((end.0 - 22.0).abs() < 1e-3 && (end.1 - 12.0).abs() < 1e-3, "{end:?}");
        // The same, relative, with the flags against the next number, as minified icons have it.
        let rel = path("m2 12a10 10 0 0122-0");
        assert!((rel[0].0.last().unwrap().0 - 24.0).abs() < 1e-4);
        // "h0" is a dot; a closing "z" closes; "M15.38,8.82A3,3,0,0,0,16,7h0" reads commas.
        let runs = path("M3 3h18v18H3z M15.38,8.82A3,3,0,0,0,16,7h0");
        assert!(runs[0].1 && runs[0].0.len() == 4, "{runs:?}");
        assert_eq!(runs[1].0.last(), Some(&(16.0, 7.0)));
        assert_eq!(numbers("-.5.5-1e1"), vec![-0.5, 0.5, -10.0]);
        // A smooth curve carries on from the last control point.
        let s = path("M0 0C0 10 10 10 10 0S20 -10 20 0");
        assert_eq!(s[0].0.last(), Some(&(20.0, 0.0)));
    }

    /// Transforms move the shapes; an element with neither line nor fill is not drawn; filled ones get a thin
    /// outline.
    #[test]
    fn styles_and_transforms() {
        let svg = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor"><circle cx="7.618" cy="6.578" r="5.422" transform="translate(3.143 .726) scale(1.16268)"/><circle cx="7.618" cy="6.578" r="5.422" transform="translate(-.862 7.796) scale(1.16268)"/></svg>"#;
        let o = read(svg).unwrap();
        let centre = |l: &Line| l.points.iter().fold(egui::Vec2::ZERO, |a, p| a + p.to_vec2()) / l.points.len() as f32;
        assert!((centre(&o.lines[0]) - centre(&o.lines[1])).length() > 0.2);
        let mobs = "<svg viewBox=\"0 0 24 24\">\n  <path fill=\"none\" d=\"M0 0h24v24H0z\"/>\n  <path fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" d=\"M3 3h18v18H3z\"/>\n  <path stroke=\"currentColor\" fill=\"currentColor\" d=\"M6 6h4v4H6zm8 0h4v4h-4z\"/>\n</svg>";
        let o = read(mobs).unwrap();
        assert_eq!(o.lines.len(), 3, "the invisible frame is left out");
        // A rotation about a point keeps that point where it is.
        let m = transform("rotate(90 12 12)");
        let (x, y) = apply(&m, (12.0, 12.0));
        assert!((x - 12.0).abs() < 1e-4 && (y - 12.0).abs() < 1e-4);
        assert!(read("").is_none() && read("<svg viewBox=\"0 0 24 24\"></svg>").is_none());
        // A closed path that ends where it began keeps no second copy of that point.
        let cartoon = read(r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor"><path d="M7 15c-2 0-3 1-3 3a3 3 0 0 0 3-3z"/></svg>"#).unwrap();
        let l = &cartoon.lines[0];
        assert!(l.closed && (l.points[0] - *l.points.last().unwrap()).length() > 1e-4);
    }
}
