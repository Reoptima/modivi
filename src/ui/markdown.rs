//! Modrinth descriptions are Markdown mixed with HTML. This reads both into a few simple blocks (text,
//! pictures, tables, lists, quotes, code, fold-outs) and draws them with plain egui, laid out like
//! modrinth.com: a picture keeps its own size or the `width`/`height` the author gave (never wider than the
//! page), pictures sit side by side while they fit, tables keep their grid, and `<center>` / `align="center"`
//! centre what is inside them.
//!
//! Pictures load only when they scroll into view: a long description can hold dozens of big ones.
//! Badges (shields.io and other SVG files) are dropped: egui cannot draw SVG.

use eframe::egui::{self, Align, Color32, FontId, Rect, Sense, Stroke, TextFormat, Ui, Vec2, pos2, text::LayoutJob, vec2};
use crate::ui::images::Shelf;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// A piece of a description.
pub enum Block {
    /// Text and pictures; `level` 1–6 for a heading, 0 for plain text.
    Para { level: u8, align: Align, items: Vec<Inline> },
    Rule,
    Code(String),
    Quote(Vec<Block>),
    /// The first number (None: bullets) and the items.
    List(Option<u64>, Vec<Vec<Block>>),
    /// Rows of cells; `true` if the first row is a header.
    Table(Vec<Vec<Vec<Inline>>>, bool),
    /// A fold-out: its title, what is inside, whether it starts open.
    Details(String, Vec<Block>, bool),
    /// Only in an article: a picture on its own, with its caption under it.
    Figure(Pic),
    /// Only in an article: pictures to leaf through, one at a time.
    Gallery(Vec<Pic>),
}

pub enum Inline {
    /// Text, its look, and the link it is part of.
    Text(String, Look, Option<String>),
    Pic(Pic),
    Break,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Look {
    bold: bool,
    em: bool,
    code: bool,
    strike: bool,
}

pub struct Pic {
    url: String,
    link: Option<String>,
    width: Option<Len>,
    height: Option<f32>,
    video: bool, // a YouTube video: its cover with a play sign
    alt: String, // its alt text: in an article, the caption
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Len {
    Px(f32),
    Part(f32), // a share of the page width ("50%")
}

// ---------- reading ----------

/// Reads a description. `keep` says which characters the fonts can draw (the others are left out, with the room they
/// would take). Returns the blocks and the addresses of all pictures (to free them when the page closes).
pub fn clean(body: &str, keep: impl Fn(char) -> bool) -> (Vec<Block>, Vec<String>) {
    read(body, &keep, None)
}

/// `base`: for an article's own pictures, given by a bare file name (`![…](cover.webp)`): what goes before it.
fn read(body: &str, keep: &dyn Fn(char) -> bool, base: Option<&str>) -> (Vec<Block>, Vec<String>) {
    let mut r = Reader { stack: vec![open(Frame::Root)], aligns: Vec::new(), links: Vec::new(), look: [0; 4], pre: None, html: None, alt: 0, alt_text: None, pictures: Vec::new(), keep, base };
    for event in Parser::new_ext(body, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH) {
        r.event(event);
    }
    while r.stack.len() > 1 {
        r.pop();
    }
    r.end_para();
    let blocks = r.stack.pop().map(|o| o.blocks).unwrap_or_default();
    (blocks, r.pictures)
}

/// What is being filled: the page itself or something inside it.
enum Frame {
    Root,
    Quote,
    List(Option<u64>, Vec<Vec<Block>>),
    Item,
    Details(String, bool),
    Summary,
    Table(Vec<Vec<Vec<Inline>>>, bool),
    Cell,
}

struct Open {
    frame: Frame,
    blocks: Vec<Block>,
    inl: Vec<Inline>, // the paragraph being filled
    level: u8,
}

fn open(frame: Frame) -> Open {
    Open { frame, blocks: Vec::new(), inl: Vec::new(), level: 0 }
}

struct Reader<'a> {
    stack: Vec<Open>,
    aligns: Vec<(String, Align)>, // HTML tags that set alignment, innermost last
    links: Vec<Option<String>>,
    look: [u8; 4], // how deep inside bold, italic, code, strike-through
    pre: Option<String>,  // inside a code block
    html: Option<String>, // an HTML block, read as a whole once it ends
    alt: u32,             // inside a Markdown picture: its alt text is not shown
    alt_text: Option<String>, // but kept for the picture, if it was taken
    pictures: Vec<String>,
    keep: &'a dyn Fn(char) -> bool,
    base: Option<&'a str>,
}

impl Reader<'_> {
    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => self.end_para(),
                Tag::Heading { level, .. } => {
                    self.end_para();
                    self.top().level = level as u8;
                }
                Tag::BlockQuote(_) => self.push(Frame::Quote),
                Tag::CodeBlock(_) => {
                    self.end_para();
                    self.pre = Some(String::new());
                }
                Tag::HtmlBlock => self.html = Some(String::new()),
                Tag::List(start) => self.push(Frame::List(start, Vec::new())),
                Tag::Item => self.push(Frame::Item),
                Tag::Table(_) => self.push(Frame::Table(Vec::new(), false)),
                Tag::TableHead => self.row(true),
                Tag::TableRow => self.row(false),
                Tag::TableCell => self.push(Frame::Cell),
                Tag::Strong => self.look[0] += 1,
                Tag::Emphasis => self.look[1] += 1,
                Tag::Strikethrough => self.look[3] += 1,
                Tag::Link { dest_url, .. } => self.links.push(link(&dest_url)),
                Tag::Image { dest_url, .. } => {
                    if self.alt == 0 {
                        self.alt_text = self.pic(&dest_url, "", None, None, false).then(String::new);
                    }
                    self.alt += 1;
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph | TagEnd::Heading(_) => self.end_para(),
                TagEnd::BlockQuote(_) => self.close(|f| matches!(f, Frame::Quote)),
                TagEnd::CodeBlock => {
                    if let Some(code) = self.pre.take() {
                        self.code(&code);
                    }
                }
                TagEnd::HtmlBlock => {
                    if let Some(html) = self.html.take() {
                        self.read_html(&html);
                    }
                }
                TagEnd::List(_) => self.close(|f| matches!(f, Frame::List(..))),
                TagEnd::Item => self.close(|f| matches!(f, Frame::Item)),
                TagEnd::Table => self.close(|f| matches!(f, Frame::Table(..))),
                TagEnd::TableCell => self.close(|f| matches!(f, Frame::Cell)),
                TagEnd::Strong => self.look[0] = self.look[0].saturating_sub(1),
                TagEnd::Emphasis => self.look[1] = self.look[1].saturating_sub(1),
                TagEnd::Strikethrough => self.look[3] = self.look[3].saturating_sub(1),
                TagEnd::Link => drop(self.links.pop()),
                TagEnd::Image => {
                    self.alt = self.alt.saturating_sub(1);
                    if let (0, Some(alt)) = (self.alt, self.alt_text.take())
                        && let Some(Inline::Pic(p)) = self.top().inl.last_mut()
                    {
                        p.alt = squash(&alt);
                    }
                }
                _ => {}
            },
            Event::Text(t) => match &mut self.pre {
                Some(code) => code.push_str(&t),
                None if self.alt == 0 => self.text(&t),
                None => {
                    let keep = self.keep;
                    if let Some(alt) = &mut self.alt_text {
                        alt.extend(t.chars().filter(|c| shown(*c, keep)));
                    }
                }
            },
            Event::Code(t) => {
                self.look[2] += 1;
                self.text(&t);
                self.look[2] -= 1;
            }
            Event::Html(h) => match &mut self.html {
                Some(html) => html.push_str(&h),
                None => self.read_html(&h),
            },
            Event::InlineHtml(h) => self.read_html(&h),
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.top().inl.push(Inline::Break),
            Event::Rule => self.rule(),
            _ => {}
        }
    }

    fn top(&mut self) -> &mut Open {
        self.stack.last_mut().expect("the page itself is never closed")
    }

    fn align(&self) -> Align {
        self.aligns.last().map_or(Align::Min, |a| a.1)
    }

    fn text(&mut self, raw: &str) {
        if self.alt > 0 {
            return;
        }
        let [bold, em, code, strike] = self.look.map(|n| n > 0);
        let look = Look { bold, em, code, strike };
        let link = self.links.last().cloned().flatten();
        let keep = self.keep;
        let inl = &mut self.top().inl;
        // Runs of spaces and line breaks show as one space, as in a browser.
        let mut space = matches!(inl.last(), Some(Inline::Text(t, ..)) if t.ends_with(' '));
        let mut s = String::with_capacity(raw.len());
        for c in raw.chars().filter(|c| shown(*c, keep)) {
            if !c.is_whitespace() {
                s.push(c);
            } else if !space {
                s.push(' ');
            }
            space = c.is_whitespace();
        }
        if s.is_empty() {
            return;
        }
        if let Some(Inline::Text(t, l, k)) = inl.last_mut() && *l == look && *k == link {
            t.push_str(&s);
            return;
        }
        inl.push(Inline::Text(s, look, link));
    }

    /// Adds a picture; false if it cannot be shown (SVG, a badge, not from the web).
    fn pic(&mut self, src: &str, alt: &str, width: Option<Len>, height: Option<f32>, video: bool) -> bool {
        let src = src.trim().split('#').next().unwrap_or("");
        let url = match (src.strip_prefix("http://"), src.strip_prefix("//")) {
            (Some(rest), _) | (_, Some(rest)) => format!("https://{rest}"),
            _ => src.to_string(),
        };
        // An article's own picture: a plain file name next to the text, nothing that could lead elsewhere.
        let own = self.base.filter(|_| !url.is_empty() && !url.starts_with('.') && url.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)));
        let url = own.map_or(url, |base| format!("{base}{src}"));
        let low = url.to_ascii_lowercase();
        let badge = low.contains("shields.io") || low.contains("badge") || low.ends_with(".svg") || low.contains(".svg?");
        if badge || !(low.starts_with("https://") || own.is_some()) {
            return false;
        }
        if !self.pictures.contains(&url) {
            self.pictures.push(url.clone());
        }
        let link = self.links.last().cloned().flatten();
        let alt = squash(&entities(alt));
        self.top().inl.push(Inline::Pic(Pic { url, link, width, height, video, alt }));
        true
    }

    fn code(&mut self, code: &str) {
        let code: String = code.chars().filter(|c| shown(*c, self.keep)).collect();
        let code = code.trim_end().trim_start_matches(['\n', '\r']);
        if !code.is_empty() {
            self.end_para();
            self.top().blocks.push(Block::Code(code.to_string()));
        }
    }

    fn rule(&mut self) {
        self.end_para();
        self.top().blocks.push(Block::Rule);
    }

    /// Ends the paragraph being filled (inside a table cell or a fold-out title: a line break).
    fn end_para(&mut self) {
        let align = self.align();
        let top = self.top();
        let level = std::mem::take(&mut top.level);
        match top.frame {
            Frame::Cell | Frame::Summary => {
                if top.inl.last().is_some_and(|i| !matches!(i, Inline::Break)) {
                    top.inl.push(Inline::Break);
                }
            }
            Frame::List(..) | Frame::Table(..) => top.inl.clear(), // spaces between items or cells
            _ => {
                let items = trim(std::mem::take(&mut top.inl));
                if !items.is_empty() {
                    top.blocks.push(Block::Para { level, align, items });
                }
            }
        }
    }

    fn push(&mut self, frame: Frame) {
        self.end_para();
        self.stack.push(open(frame));
    }

    /// Closes the innermost open `which` and everything inside it; a stray closing tag is ignored.
    fn close(&mut self, which: impl Fn(&Frame) -> bool) {
        if let Some(at) = self.stack.iter().rposition(|o| which(&o.frame)).filter(|&at| at > 0) {
            while self.stack.len() > at {
                self.pop();
            }
        }
    }

    fn pop(&mut self) {
        self.end_para();
        let Some(o) = self.stack.pop() else { return };
        let parent = self.top();
        match o.frame {
            Frame::Root => {}
            Frame::Quote => parent.blocks.push(Block::Quote(o.blocks)),
            Frame::List(start, items) => parent.blocks.push(Block::List(start, items)),
            Frame::Item => match &mut parent.frame {
                Frame::List(_, items) => items.push(o.blocks),
                _ => parent.blocks.extend(o.blocks),
            },
            Frame::Details(title, open) => {
                let title = if title.is_empty() { t!("markdown-details") } else { title };
                parent.blocks.push(Block::Details(title, o.blocks, open));
            }
            Frame::Summary => {
                if let Frame::Details(title, _) = &mut parent.frame {
                    *title = plain(&o.inl);
                }
            }
            Frame::Table(rows, head) => {
                if rows.iter().any(|r| !r.is_empty()) {
                    parent.blocks.push(Block::Table(rows, head));
                }
            }
            Frame::Cell => {
                if let Frame::Table(rows, _) = &mut parent.frame {
                    if rows.is_empty() {
                        rows.push(Vec::new());
                    }
                    if let Some(row) = rows.last_mut() {
                        row.push(trim(o.inl));
                    }
                }
            }
        }
    }

    /// A new table row (closing a cell left open).
    fn row(&mut self, head: bool) {
        if matches!(self.top().frame, Frame::Cell) {
            self.pop();
        }
        if let Frame::Table(rows, h) = &mut self.top().frame {
            rows.push(Vec::new());
            *h |= head && rows.len() == 1;
        }
    }

    /// HTML: text and tags. The usual tags are understood; the rest are dropped, keeping their text.
    fn read_html(&mut self, s: &str) {
        let mut rest = s;
        while let Some(lt) = rest.find('<') {
            self.html_text(&rest[..lt]);
            let tail = &rest[lt..];
            if let Some(after) = tail.strip_prefix("<!--") {
                rest = after.find("-->").map_or("", |e| &after[e + 3..]);
                continue;
            }
            let is_tag = tail[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!');
            match tag_end(tail).filter(|_| is_tag) {
                Some(end) => {
                    self.tag(&tail[1..end]);
                    rest = &tail[end + 1..];
                }
                None => {
                    self.html_text("<"); // "a < b"
                    rest = &tail[1..];
                }
            }
        }
        self.html_text(rest);
    }

    /// Text between HTML tags: entities decoded.
    fn html_text(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        let s = entities(s);
        match &mut self.pre {
            Some(code) => code.push_str(&s),
            None => self.text(&s),
        }
    }

    fn tag(&mut self, raw: &str) {
        let close = raw.starts_with('/');
        let name = raw.trim_start_matches('/').split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or("").to_ascii_lowercase();
        let bump = |n: &mut u8| *n = if close { n.saturating_sub(1) } else { n.saturating_add(1) };
        match (name.as_str(), close) {
            ("br", _) => self.top().inl.push(Inline::Break),
            ("img", false) => {
                if let Some(src) = attr(raw, "src") {
                    self.pic(&src, &attr(raw, "alt").unwrap_or_default(), width(raw), length(raw, "height"), false);
                }
            }
            ("iframe", false) => {
                if let Some(id) = attr(raw, "src").and_then(|s| youtube(&s)) {
                    self.links.push(Some(format!("https://www.youtube.com/watch?v={id}")));
                    let size = (width(raw).unwrap_or(Len::Px(560.0)), length(raw, "height").unwrap_or(315.0));
                    self.pic(&format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"), "", Some(size.0), Some(size.1), true);
                    self.links.pop();
                }
            }
            ("a", false) => self.links.push(attr(raw, "href").and_then(|h| link(&h))),
            ("a", true) => drop(self.links.pop()),
            ("b" | "strong", _) => bump(&mut self.look[0]),
            ("i" | "em", _) => bump(&mut self.look[1]),
            ("code" | "kbd" | "tt", _) => bump(&mut self.look[2]),
            ("s" | "del" | "strike", _) => bump(&mut self.look[3]),
            ("pre", false) => {
                self.end_para();
                self.pre = Some(String::new());
            }
            ("pre", true) => {
                if let Some(code) = self.pre.take() {
                    self.code(&code);
                }
            }
            ("hr", _) => self.rule(),
            ("ul" | "ol", false) => {
                let start = (name == "ol").then(|| attr(raw, "start").and_then(|s| s.trim().parse().ok()).unwrap_or(1));
                self.push(Frame::List(start, Vec::new()));
            }
            ("ul" | "ol", true) => self.close(|f| matches!(f, Frame::List(..))),
            ("li", false) => {
                if matches!(self.top().frame, Frame::Item) {
                    self.pop();
                }
                if !matches!(self.top().frame, Frame::List(..)) {
                    self.push(Frame::List(None, Vec::new()));
                }
                self.push(Frame::Item);
            }
            ("li", true) => self.close(|f| matches!(f, Frame::Item)),
            ("blockquote", false) => self.push(Frame::Quote),
            ("blockquote", true) => self.close(|f| matches!(f, Frame::Quote)),
            ("details", false) => self.push(Frame::Details(String::new(), raw.split_whitespace().any(|w| w.eq_ignore_ascii_case("open")))),
            ("details", true) => self.close(|f| matches!(f, Frame::Details(..))),
            ("summary", false) => self.push(Frame::Summary),
            ("summary", true) => self.close(|f| matches!(f, Frame::Summary)),
            ("table", false) => self.push(Frame::Table(Vec::new(), false)),
            ("table", true) => self.close(|f| matches!(f, Frame::Table(..))),
            ("tr", false) => self.row(false),
            ("td" | "th", false) => {
                if matches!(self.top().frame, Frame::Cell) {
                    self.pop();
                }
                let Frame::Table(rows, head) = &mut self.top().frame else { return };
                if rows.is_empty() {
                    rows.push(Vec::new());
                }
                *head |= name == "th" && rows.len() == 1;
                self.push(Frame::Cell);
            }
            ("td" | "th" | "tr", true) => {
                if matches!(self.top().frame, Frame::Cell) {
                    self.pop();
                }
            }
            ("p" | "div" | "center" | "section" | "header" | "footer" | "figure" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6", _) => {
                self.end_para();
                if close {
                    if let Some(at) = self.aligns.iter().rposition(|(n, _)| *n == name) {
                        self.aligns.truncate(at);
                    }
                } else {
                    let align = if name == "center" { Some(Align::Center) } else { align_of(raw) };
                    self.aligns.push((name.clone(), align.unwrap_or(self.align())));
                    if let Some(level) = name.strip_prefix('h').and_then(|l| l.parse().ok()) {
                        self.top().level = level;
                    }
                }
            }
            _ => {}
        }
    }
}

/// Whether a character is shown: the fonts must have it, and what joins emoji stays with them. Other invisible marks go,
/// so a line of nothing but them is a blank one.
fn shown(c: char, keep: &dyn Fn(char) -> bool) -> bool {
    (c.is_ascii() || super::emoji::drawn(c, keep)) && !matches!(c, '\u{200B}' | '\u{200C}' | '\u{200E}' | '\u{200F}' | '\u{2060}'..='\u{206F}' | '\u{FE00}'..='\u{FE0D}')
}

/// Drops blank lines and spaces at the start and end of a paragraph.
fn trim(mut items: Vec<Inline>) -> Vec<Inline> {
    let blank = |i: &Inline| match i {
        Inline::Break => true,
        Inline::Text(t, ..) => t.trim().is_empty(),
        Inline::Pic(_) => false,
    };
    while items.last().is_some_and(blank) {
        items.pop();
    }
    let start = items.iter().position(|i| !blank(i)).unwrap_or(items.len());
    items.drain(..start);
    if let Some(Inline::Text(t, ..)) = items.first_mut() {
        *t = t.trim_start().to_string();
    }
    if let Some(Inline::Text(t, ..)) = items.last_mut() {
        *t = t.trim_end().to_string();
    }
    items
}

/// Where a tag ends: the first `>` outside quotes.
fn tag_end(s: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

/// The value of `name="…"` (or '…', or bare) in a tag.
fn attr(tag: &str, name: &str) -> Option<String> {
    let low = tag.to_ascii_lowercase(); // same byte positions as `tag`
    let mut from = 0;
    while let Some(i) = low[from..].find(name) {
        let at = from + i;
        from = at + name.len();
        let rest = low[from..].trim_start();
        if !low[..at].ends_with(char::is_whitespace) || !rest.starts_with('=') {
            continue;
        }
        let value = tag[tag.len() - rest.len() + 1..].trim_start();
        let quote = value.chars().next()?;
        return if quote == '"' || quote == '\'' {
            value[1..].split(quote).next().map(String::from)
        } else {
            value.split(|c: char| c.is_whitespace() || c == '>').next().map(|v| v.trim_end_matches('/').to_string())
        };
    }
    None
}

/// A CSS property from the tag's `style`.
fn style(tag: &str, prop: &str) -> Option<String> {
    attr(tag, "style")?.split(';').find_map(|d| d.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case(prop)).map(|(_, v)| v.trim().to_string()))
}

/// A length in pixels ("50", "50px").
fn length(tag: &str, name: &str) -> Option<f32> {
    let v = attr(tag, name).or_else(|| style(tag, name))?;
    v.trim().trim_end_matches("px").trim().parse().ok().filter(|v: &f32| *v > 0.0)
}

fn width(tag: &str) -> Option<Len> {
    let v = attr(tag, "width").or_else(|| style(tag, "width"))?;
    match v.trim().strip_suffix('%') {
        Some(p) => p.trim().parse::<f32>().ok().filter(|p| *p > 0.0).map(|p| Len::Part((p / 100.0).min(1.0))),
        None => length(tag, "width").map(Len::Px),
    }
}

fn align_of(tag: &str) -> Option<Align> {
    match attr(tag, "align").or_else(|| style(tag, "text-align"))?.trim().to_ascii_lowercase().as_str() {
        "center" | "middle" => Some(Align::Center),
        "right" => Some(Align::Max),
        "left" | "justify" => Some(Align::Min),
        _ => None,
    }
}

/// A link that can be opened: web addresses, and Modrinth's own short ones ("/mod/sodium").
fn link(href: &str) -> Option<String> {
    let h = href.trim();
    if h.starts_with("https://") || h.starts_with("http://") {
        Some(h.to_string())
    } else if let Some(rest) = h.strip_prefix("//") {
        Some(format!("https://{rest}"))
    } else {
        h.starts_with('/').then(|| format!("https://modrinth.com{h}"))
    }
}

/// The video in a YouTube player ("…youtube.com/embed/ID").
fn youtube(src: &str) -> Option<String> {
    let id = src.split_once("youtube")?.1.split("/embed/").nth(1)?.split(['?', '&', '/', '"']).next()?;
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then(|| id.to_string())
}

/// `&amp;`, `&#183;` and the other common HTML entities.
fn entities(s: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(s.len()), s);
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 1..];
        let semi = tail.find(';').filter(|&n| n > 0 && n <= 10);
        let c = semi.and_then(|n| match &tail[..n] {
            "nbsp" | "ensp" | "emsp" | "thinsp" => Some(' '),
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            "hellip" => Some('…'),
            "middot" => Some('·'),
            "bull" => Some('•'),
            "laquo" => Some('«'),
            "raquo" => Some('»'),
            "copy" => Some('©'),
            name => {
                let n = name.strip_prefix('#')?;
                let code = match n.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => n.parse().ok(),
                };
                code.and_then(char::from_u32)
            }
        });
        match (semi, c) {
            (Some(n), Some(c)) => {
                out.push(c);
                rest = &tail[n + 1..];
            }
            _ => {
                out.push('&');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

// ---------- drawing ----------

/// Text size for plain text and headings 1–6 (headings stay modest: the page has its own big title).
const SCALE: [f32; 7] = [1.0, 1.6, 1.35, 1.15, 1.0, 0.95, 0.9];
const GAP: f32 = 4.0; // between pictures side by side
/// An article's lead: plain text, a little bigger (the size of a small heading, so no new letters are drawn).
const LEAD: u8 = 9;

/// Draws a description with the page's width.
pub fn show(ui: &mut Ui, blocks: &[Block]) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0; // spacing is set below, as on modrinth.com
        for (n, b) in blocks.iter().enumerate() {
            if n > 0 {
                ui.add_space(match (&blocks[n - 1], b) {
                    (Block::Para { level: 1.., .. }, _) => 6.0,
                    (_, Block::Para { level: 1..=2, .. }) => 20.0,
                    (_, Block::Para { level: 3.., .. }) => 14.0,
                    _ => 10.0,
                });
            }
            ui.push_id(n, |ui| block(ui, b));
        }
    });
}

fn block(ui: &mut Ui, b: &Block) {
    match b {
        Block::Para { level, align, items } => inline(ui, items, *level, *align, false),
        Block::Rule => {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
        }
        Block::Code(code) => {
            egui::Frame::new().fill(ui.visuals().code_bg_color).corner_radius(6).inner_margin(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(egui::RichText::new(code).monospace()).wrap());
            });
        }
        Block::Quote(inner) => {
            let rect = ui.horizontal(|ui| {
                ui.add_space(14.0);
                ui.vertical(|ui| show(ui, inner));
            });
            let rect = rect.response.rect;
            ui.painter().vline(rect.left() + 3.0, rect.y_range(), Stroke::new(3.0, ui.visuals().widgets.noninteractive.bg_stroke.color));
        }
        Block::List(start, items) => {
            let size = body_size(ui);
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    ui.add_space(4.0);
                }
                ui.push_id(i, |ui| {
                    ui.horizontal_top(|ui| {
                        let mark = start.map_or_else(|| "•".to_string(), |s| format!("{}.", s + i as u64));
                        let galley = ui.painter().layout_job(LayoutJob::single_section(mark, format(size, ui.visuals().text_color())));
                        let (rect, _) = ui.allocate_exact_size(vec2(18.0, galley.size().y), Sense::hover());
                        ui.painter().galley(pos2(rect.right() - galley.size().x, rect.top()), galley, Color32::PLACEHOLDER);
                        ui.vertical(|ui| show(ui, item));
                    });
                });
            }
        }
        Block::Table(rows, head) => table(ui, rows, *head),
        Block::Details(title, inner, open) => {
            egui::CollapsingHeader::new(egui::RichText::new(title).strong()).default_open(*open).show(ui, |ui| {
                ui.add_space(4.0);
                show(ui, inner);
            });
        }
        // Only an article has these (`split`), and it draws them itself (`show_article`).
        Block::Figure(_) | Block::Gallery(_) => {}
    }
}

fn body_size(ui: &Ui) -> f32 {
    ui.style().text_styles.get(&egui::TextStyle::Body).map_or(14.0, |f| f.size)
}

fn format(size: f32, color: Color32) -> TextFormat {
    let mut f = TextFormat::simple(FontId::proportional(size), color);
    f.line_height = Some(size * 1.4); // roomy lines, as on modrinth.com
    f
}

/// A paragraph: text runs and rows of pictures, one under the other.
fn inline(ui: &mut Ui, items: &[Inline], level: u8, align: Align, strong: bool) {
    let (mut text, mut row, mut drawn) = (Vec::new(), Vec::new(), false);
    for (n, item) in items.iter().enumerate() {
        match item {
            Inline::Pic(p) => {
                lines(ui, &mut text, level, align, strong, &mut drawn);
                row.push((n, p));
            }
            Inline::Break if !row.is_empty() => pictures(ui, &mut row, align, &mut drawn),
            Inline::Text(t, ..) if !row.is_empty() && t.trim().is_empty() => {}
            _ => {
                pictures(ui, &mut row, align, &mut drawn);
                text.push(item);
            }
        }
    }
    lines(ui, &mut text, level, align, strong, &mut drawn);
    pictures(ui, &mut row, align, &mut drawn);
}

/// Text, wrapped to the page; links open in the browser.
fn lines(ui: &mut Ui, items: &mut Vec<&Inline>, level: u8, align: Align, strong: bool, drawn: &mut bool) {
    if items.is_empty() {
        return;
    }
    let size = body_size(ui) * if level == LEAD { 1.15 } else { SCALE[level.min(6) as usize] };
    let level = if level == LEAD { 0 } else { level };
    let v = ui.visuals();
    let (mut job, mut links, mut chars) = (LayoutJob::default(), Vec::new(), 0);
    for item in items.drain(..) {
        let (s, look, link) = match item {
            Inline::Text(s, look, link) => (s.as_str(), *look, link.as_deref()),
            _ => ("\n", Look::default(), None),
        };
        let s = if job.text.is_empty() { s.trim_start() } else { s };
        if s.is_empty() {
            continue;
        }
        let color = if link.is_some() {
            v.hyperlink_color
        } else if look.bold || strong || level > 0 {
            v.strong_text_color()
        } else {
            v.text_color()
        };
        let mut f = format(size, color);
        if look.code {
            f.font_id = FontId::monospace(size * 0.9);
            f.background = v.code_bg_color;
        }
        f.italics = look.em;
        if look.strike {
            f.strikethrough = Stroke::new(1.0, color);
        }
        job.append(s, 0.0, f);
        let n = s.chars().count();
        if let Some(l) = link {
            links.push((chars..chars + n, l));
        }
        chars += n;
    }
    let end = job.text.trim_end().len();
    job.text.truncate(end);
    job.sections.retain_mut(|s| {
        s.byte_range.end = s.byte_range.end.min(end.into());
        s.byte_range.start < s.byte_range.end
    });
    if job.text.is_empty() {
        return;
    }
    if std::mem::replace(drawn, true) {
        ui.add_space(GAP);
    }
    job.wrap.max_width = ui.available_width();
    job.halign = align;
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let sense = if links.is_empty() { Sense::hover() } else { Sense::click() };
    let resp = ui.with_layout(egui::Layout::top_down(align), |ui| ui.add(egui::Label::new(galley.clone()).sense(sense))).inner;
    if !links.is_empty() {
        keyboard_links(ui, &resp, galley.text(), &links);
    }
    let Some(pointer) = resp.hover_pos().filter(|_| !links.is_empty()) else { return };
    let origin = match align {
        Align::Min => resp.rect.left_top(),
        Align::Center => resp.rect.center_top(),
        Align::Max => resp.rect.right_top(),
    };
    // Which character is under the pointer: the cursor falls between two, take the one the pointer is on.
    let at = pointer - origin;
    let cursor = galley.cursor_from_pos(at);
    let n = if at.x < galley.pos_from_cursor(cursor).min.x { cursor.index.0.saturating_sub(1) } else { cursor.index.0 };
    if let Some((_, url)) = links.iter().find(|(r, _)| r.contains(&n)) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if resp.clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(*url));
        }
    }
}

/// Under a text with links, while the keyboard is on it or on one of them: each link as one of its own. Without a
/// mouse there is no pointing at a word of the text, and a screen reader reads the text as a whole. `links`: the
/// characters of `text` each link is on.
fn keyboard_links(ui: &mut Ui, text: &egui::Response, words: &str, links: &[(std::ops::Range<usize>, &str)]) {
    let id = text.id.with("links");
    let shown: Vec<egui::Id> = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    if !(super::keyboard_focus(text) || shown.iter().any(|l| ui.memory(|m| m.has_focus(*l)))) {
        if !shown.is_empty() {
            ui.ctx().data_mut(|d| d.remove::<Vec<egui::Id>>(id));
        }
        return;
    }
    // A link of several looks (a bold word in it) is several pieces of the text: one link.
    let chars: Vec<char> = words.chars().collect();
    let mut merged: Vec<(String, &str, usize)> = Vec::new();
    for (r, url) in links {
        let piece: String = chars.get(r.start.min(chars.len())..r.end.min(chars.len())).unwrap_or_default().iter().collect();
        match merged.last_mut() {
            Some((words, last, end)) if last == url && *end == r.start => {
                words.push_str(&piece);
                *end = r.end;
            }
            _ => merged.push((piece, url, r.end)),
        }
    }
    let ids = ui.horizontal_wrapped(|ui| merged.iter().filter(|(w, ..)| !w.trim().is_empty()).map(|(w, url, _)| ui.hyperlink_to(w.trim(), *url).id).collect::<Vec<_>>()).inner;
    ui.ctx().data_mut(|d| d.insert_temp(id, ids));
}

/// Pictures side by side, as many as fit on a line.
fn pictures(ui: &mut Ui, row: &mut Vec<(usize, &Pic)>, align: Align, drawn: &mut bool) {
    if row.is_empty() {
        return;
    }
    let max = ui.available_width();
    let ppp = ui.ctx().pixels_per_point();
    let sized: Vec<_> = row
        .drain(..)
        .filter_map(|(n, p)| {
            let uri = sized(&p.url, wide(p.width, max) * ppp);
            let size = size_of(ui, p, &uri, max)?;
            Some((n, p, uri, size))
        })
        .collect();
    let mut i = 0;
    while i < sized.len() {
        let (mut j, mut w) = (i + 1, sized[i].3.x);
        while j < sized.len() && w + GAP + sized[j].3.x <= max + 0.5 {
            w += GAP + sized[j].3.x;
            j += 1;
        }
        let h = sized[i..j].iter().map(|s| s.3.y).fold(0.0, f32::max);
        if std::mem::replace(drawn, true) {
            ui.add_space(GAP);
        }
        let (rect, _) = ui.allocate_exact_size(vec2(max, h), Sense::hover());
        let mut x = rect.left()
            + match align {
                Align::Min => 0.0,
                Align::Center => (max - w) / 2.0,
                Align::Max => max - w,
            };
        for (n, p, uri, size) in &sized[i..j] {
            let r = Rect::from_min_size(pos2(x, rect.bottom() - size.y), *size);
            let sense = if p.link.is_some() { Sense::click() } else { Sense::hover() };
            let resp = ui.interact(r, ui.scope_id().with(("pic", n)), sense);
            crate::screens::mod_page::picture(ui, r, uri);
            if p.video && ui.is_rect_visible(r) {
                play_sign(ui.painter(), r, 0.1);
            }
            open_link(ui, resp, p);
            x += size.x + GAP;
        }
        i = j;
    }
}

/// How wide a picture is drawn on a page `max` wide: the width the author gave, never wider than the page.
fn wide(width: Option<Len>, max: f32) -> f32 {
    match width {
        Some(Len::Px(w)) => w.min(max),
        Some(Len::Part(f)) => f * max,
        None => max,
    }
}

/// The address to load a picture by. Drawn small (an icon, a table cell), a picture from the web loads as a 360 px
/// copy: enough, and far less memory. An article's own pictures are there only whole.
fn sized(url: &str, px: f32) -> String {
    if px <= 360.0 && url.starts_with("https://") { format!("{url}#thumb") } else { url.to_string() }
}

/// The sign of a video over its cover: a dark circle and a white triangle, `k` of the picture's smaller side.
fn play_sign(p: &egui::Painter, r: Rect, k: f32) {
    let (c, s) = (r.center(), r.size().min_elem() * k);
    p.circle_filled(c, s * 1.7, Color32::from_black_alpha(170));
    p.add(egui::Shape::convex_polygon(vec![c + vec2(-0.6 * s, -s), c + vec2(-0.6 * s, s), c + vec2(s, 0.0)], Color32::WHITE, Stroke::NONE));
}

/// A picture that is a link: the pointing hand over it, and a click opens the link in the browser.
fn open_link(ui: &Ui, resp: egui::Response, pic: &Pic) {
    let Some(link) = &pic.link else { return };
    let label = if pic.alt.trim().is_empty() { link } else { &pic.alt };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Link, ui.is_enabled(), label));
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(link));
    }
}

/// How big a picture is drawn: the size the author gave, else its own (known once loaded; a 16:9 guess
/// before), never wider than `max`. None: it cannot be shown.
fn size_of(ui: &Ui, p: &Pic, uri: &str, max: f32) -> Option<Vec2> {
    let known = crate::screens::mod_page::picture_size(ui, uri);
    if known == Some(Vec2::ZERO) {
        return None;
    }
    let ratio = known.map_or(0.5625, |k| k.y / k.x.max(1.0));
    let w = match p.width {
        Some(Len::Px(w)) => Some(w),
        Some(Len::Part(f)) => Some(f * max),
        None => None,
    };
    let (w, h) = match (w, p.height) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => (w, w * ratio),
        (None, Some(h)) => (h / ratio, h),
        (None, None) => known.map_or((max, max * ratio), |k| (k.x, k.y)),
    };
    Some(if w > max { vec2(max, h * max / w) } else { vec2(w, h) })
}

/// A table with lines between cells. Columns get the width their contents want, shrunk to fit the page.
fn table(ui: &mut Ui, rows: &[Vec<Vec<Inline>>], head: bool) {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    if cols == 0 {
        return;
    }
    let pad = vec2(10.0, 6.0);
    let font = FontId::proportional(body_size(ui));
    let mut want = vec![20.0_f32; cols];
    for row in rows {
        for (c, cell) in row.iter().enumerate() {
            want[c] = want[c].max(natural(ui, cell, &font));
        }
    }
    let room = (ui.available_width() - cols as f32 * 2.0 * pad.x).max(cols as f32 * 20.0);
    let scale = (room / want.iter().sum::<f32>()).min(1.0);
    let widths: Vec<f32> = want.iter().map(|w| w * scale + 2.0 * pad.x).collect();
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    let (left, top) = (ui.cursor().left(), ui.cursor().top());
    let mut y = top;
    for (r, row) in rows.iter().enumerate() {
        let bg = ui.painter().add(egui::Shape::Noop);
        let (mut x, mut h) = (left, 0.0_f32);
        for (c, w) in widths.iter().enumerate() {
            let inner = Rect::from_min_size(pos2(x, y) + pad, vec2(w - 2.0 * pad.x, 100_000.0));
            let mut cell = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt((r, c)));
            if let Some(items) = row.get(c) {
                inline(&mut cell, items, 0, Align::Min, head && r == 0);
            }
            h = h.max(cell.min_rect().height());
            x += w;
        }
        let row_rect = Rect::from_min_max(pos2(left, y), pos2(x, y + h + 2.0 * pad.y));
        if head && r == 0 {
            ui.painter().set(bg, egui::Shape::rect_filled(row_rect, 0.0, ui.visuals().faint_bg_color));
        }
        let mut x = left;
        for w in &widths {
            let cell = Rect::from_min_size(pos2(x, row_rect.top()), vec2(*w, row_rect.height()));
            ui.painter().rect_stroke(cell, 0.0, stroke, egui::StrokeKind::Middle);
            x += w;
        }
        y = row_rect.bottom();
    }
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(left + widths.iter().sum::<f32>(), y)), Sense::hover());
}

/// How wide a cell would like to be: its text on one line, or its pictures side by side.
fn natural(ui: &Ui, cell: &[Inline], font: &FontId) -> f32 {
    let (mut text, mut pics) = (String::new(), 0.0);
    for item in cell {
        match item {
            Inline::Text(t, ..) => text.push_str(t),
            Inline::Break => text.push('\n'),
            Inline::Pic(p) => {
                let known = crate::screens::mod_page::picture_size(ui, &format!("{}#thumb", p.url)).or_else(|| crate::screens::mod_page::picture_size(ui, &p.url));
                pics += GAP + match p.width {
                    Some(Len::Px(w)) => w,
                    _ => known.map_or(200.0, |k| k.x),
                };
            }
        }
    }
    let text = if text.trim().is_empty() { 0.0 } else { ui.painter().layout_no_wrap(text, font.clone(), Color32::WHITE).size().x };
    text.max(pics)
}

// ---------- an article ----------

/// An article in a window of its own (what is new in Modivi): Markdown read as for a description, then laid out
/// like a magazine page.
/// - A picture before the first heading is the cover, across the whole window, slowly coming closer.
/// - That heading is the title; the paragraph after it is the lead, in bigger letters.
/// - A picture on its own is a figure, with its alt text as the caption: `![The caption](file.webp)`.
/// - Several pictures on their own, one per line in one paragraph, are a gallery to leaf through.
///
/// Pictures inside a paragraph come out of it as figures, so that they load the article's way: only when seen, no
/// bigger than drawn (`images::Shelf`). Pictures inside lists, quotes, tables and fold-outs stay there and load as
/// in a description. Each piece fades in the first time it scrolls into view.
pub struct Article {
    pub title: String,
    cover: Option<Pic>,
    lead: Vec<Inline>,
    blocks: Vec<Block>,
    /// Every picture's address, to let go of them when the window closes.
    pub pictures: Vec<String>,
    opened: Option<f64>,
    seen: Vec<Option<f64>>, // per piece (the head, the lead, each block): since when it shows
    slides: Vec<Slide>,     // per gallery
}

/// Which picture a gallery shows.
#[derive(Clone, Copy, Default)]
struct Slide {
    at: usize,          // the picture shown, or coming
    from: usize,        // the one before, fading out
    since: Option<f64>, // when the change began: once the new picture was there
    dir: f32,           // 1: forward, -1: back
}

impl Slide {
    /// Goes to picture `to`. One still coming in becomes the one going out.
    fn go(&mut self, to: usize, forward: bool) {
        *self = Slide { at: to, from: if self.since.is_some() { self.at } else { self.from }, since: None, dir: if forward { 1.0 } else { -1.0 } };
    }
}

/// The words around an article that are not part of it.
pub struct Head<'a> {
    pub kicker: &'a str, // a small line in a pill above the title
    pub title: &'a str,  // when the article has no title of its own
    pub sub: Option<&'a str>,
}

/// Reads an article. `base`: put before the bare file names of its own pictures ("news:" + "cover.webp").
pub fn article(body: &str, keep: impl Fn(char) -> bool, base: Option<&str>) -> Article {
    let (blocks, pictures) = read(body, &keep, base);
    let mut a = Article { title: String::new(), cover: None, lead: Vec::new(), blocks: Vec::new(), pictures, opened: None, seen: Vec::new(), slides: Vec::new() };
    let mut lead_next = false;
    for b in blocks {
        match b {
            Block::Para { level: 1, items, .. } if a.title.is_empty() && a.blocks.is_empty() => {
                a.title = plain(&items);
                lead_next = true;
                continue;
            }
            Block::Para { level: 0, items, .. } if lead_next && !items.iter().any(|i| matches!(i, Inline::Pic(_))) => a.lead = items,
            Block::Para { level, align, items } => {
                for piece in split(level, align, items) {
                    match piece {
                        Block::Figure(p) if a.title.is_empty() && a.cover.is_none() && a.blocks.is_empty() => a.cover = Some(p),
                        other => a.blocks.push(other),
                    }
                }
            }
            other => a.blocks.push(other),
        }
        lead_next = false;
    }
    a.seen = vec![None; a.blocks.len() + 2];
    a.slides = vec![Slide::default(); a.blocks.iter().filter(|b| matches!(b, Block::Gallery(_))).count()];
    a
}

impl Article {
    /// Nothing to read in it.
    pub fn is_empty(&self) -> bool {
        self.title.is_empty() && self.cover.is_none() && self.lead.is_empty() && self.blocks.is_empty()
    }

    /// The pictures shown as figures, gallery pictures and the cover, with their captions.
    #[cfg(test)]
    pub fn figures(&self) -> Vec<(&str, Option<&str>)> {
        let mut out: Vec<&Pic> = self.cover.iter().collect();
        for b in &self.blocks {
            match b {
                Block::Figure(p) => out.push(p),
                Block::Gallery(ps) => out.extend(ps),
                _ => {}
            }
        }
        out.into_iter().map(|p| (p.url.as_str(), caption(p))).collect()
    }

    pub fn has_cover(&self) -> bool {
        self.cover.is_some()
    }

    #[cfg(test)]
    pub fn galleries(&self) -> usize {
        self.slides.len()
    }
}

/// The text of a paragraph, without its pictures.
fn plain(items: &[Inline]) -> String {
    squash(&items.iter().map(|i| if let Inline::Text(t, ..) = i { t.as_str() } else { " " }).collect::<String>())
}

/// Runs of spaces and line breaks as one space, none at the ends.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A paragraph cut into its text and its pictures: one picture on its own is a figure, several in a row a gallery.
fn split(level: u8, align: Align, items: Vec<Inline>) -> Vec<Block> {
    fn text(out: &mut Vec<Block>, items: &mut Vec<Inline>, level: u8, align: Align) {
        let items = trim(std::mem::take(items));
        if !items.is_empty() {
            out.push(Block::Para { level, align, items });
        }
    }
    fn pics(out: &mut Vec<Block>, ps: &mut Vec<Pic>) {
        match ps.len() {
            0 => {}
            1 => out.extend(ps.pop().map(Block::Figure)),
            _ => out.push(Block::Gallery(std::mem::take(ps))),
        }
    }
    let (mut out, mut words, mut ps) = (Vec::new(), Vec::new(), Vec::new());
    for item in items {
        match item {
            Inline::Pic(p) => {
                text(&mut out, &mut words, level, align);
                ps.push(p);
            }
            Inline::Break if !ps.is_empty() => {}
            Inline::Text(t, ..) if !ps.is_empty() && t.trim().is_empty() => {}
            other => {
                pics(&mut out, &mut ps);
                words.push(other);
            }
        }
    }
    text(&mut out, &mut words, level, align);
    pics(&mut out, &mut ps);
    out
}

/// A picture's caption: its alt text, unless it is only what an editor puts there by itself ("image", a file name).
fn caption(p: &Pic) -> Option<&str> {
    let alt = p.alt.trim();
    let low = alt.to_lowercase();
    let made = ["", "image", "img", "picture", "screenshot", "изображение", "картинка"].contains(&low.as_str())
        || [".png", ".jpg", ".jpeg", ".webp", ".gif"].iter().any(|e| low.ends_with(e))
        || low.starts_with("screenshot 20")
        || low.starts_with("снимок экрана");
    (!made).then_some(alt)
}

/// How long things move, in seconds (none when the system asks for calm).
const APPEAR: f32 = 0.5; // a piece fading in
const TURN: f32 = 0.45; // a gallery going to the next picture
const COMING: f32 = 0.35; // a picture appearing once loaded
const CLOSER: f32 = 14.0; // the cover coming closer, once

/// Draws an article. The cover goes edge to edge; everything else keeps `pad` from the sides.
pub fn show_article(ui: &mut Ui, a: &mut Article, shelf: &mut Shelf, pad: f32, head: &Head) {
    let now = ui.input(|i| i.time);
    let opened = *a.opened.get_or_insert(now);
    let mut delay = 0.0; // pieces that come into view together appear one after another
    ui.spacing_mut().item_spacing.y = 0.0;
    if let Some(c) = &a.cover {
        cover(ui, c, shelf, now - opened);
    } else {
        ui.add_space(30.0);
    }
    let side = egui::Margin { left: pad as i8, right: pad as i8, top: 0, bottom: 0 };
    egui::Frame::new().inner_margin(side).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let (seen, rest) = a.seen.split_at_mut(2);
        appear(ui, &mut seen[0], now, &mut delay, |ui| {
            if !head.kicker.is_empty() {
                crate::ui::pill(ui, head.kicker, crate::ui::ACCENT.gamma_multiply(0.16), crate::ui::GREEN);
                ui.add_space(10.0);
            }
            let title = if a.title.is_empty() { head.title } else { a.title.as_str() };
            ui.add(egui::Label::new(egui::RichText::new(title).size(26.0).strong()).wrap());
            if let Some(sub) = head.sub {
                ui.add_space(4.0);
                crate::ui::hint(ui, sub);
            }
        });
        if !a.lead.is_empty() {
            ui.add_space(12.0);
            appear(ui, &mut seen[1], now, &mut delay, |ui| inline(ui, &a.lead, LEAD, Align::Min, false));
        }
        let mut galleries = a.slides.iter_mut();
        for (n, (b, seen)) in a.blocks.iter().zip(rest).enumerate() {
            ui.add_space(match (n.checked_sub(1).map(|p| &a.blocks[p]), b) {
                (Some(Block::Para { level: 1.., .. }), _) => 8.0,
                (_, Block::Para { level: 1..=2, .. }) => 30.0,
                (_, Block::Para { level: 3.., .. }) => 20.0,
                (_, Block::Figure(_) | Block::Gallery(_)) | (Some(Block::Figure(_) | Block::Gallery(_)), _) => 18.0,
                _ => 12.0,
            });
            let slide = if matches!(b, Block::Gallery(_)) { galleries.next() } else { None };
            ui.push_id(n, |ui| {
                appear(ui, seen, now, &mut delay, |ui| match (b, slide) {
                    (Block::Figure(p), _) => figure(ui, p, shelf),
                    (Block::Gallery(ps), Some(s)) => gallery(ui, ps, s, shelf, now),
                    (Block::Para { level: 1..=2, .. }, _) => {
                        // A section: a short green line at its left, in the margin.
                        let r = ui.scope(|ui| block(ui, b)).response.rect;
                        let bar = Rect::from_min_size(pos2(r.left() - pad / 2.0 - 2.0, r.top() + 3.0), vec2(4.0, (r.height() - 6.0).max(8.0)));
                        ui.painter().rect_filled(bar, 2.0, crate::ui::ACCENT);
                    }
                    _ => block(ui, b),
                })
            });
        }
    });
    shelf.trim(now);
}

/// Draws one piece of the article, fading it in (and up a little) the first time it scrolls into view.
fn appear(ui: &mut Ui, seen: &mut Option<f64>, now: f64, delay: &mut f64, add: impl FnOnce(&mut Ui)) {
    let time = crate::ui::anim(APPEAR) as f64;
    if seen.is_none() && ui.cursor().top() < ui.clip_rect().bottom() - 12.0 {
        *seen = Some(now + *delay);
        *delay += 0.08;
    }
    let k = match *seen {
        Some(since) if time > 0.0 => crate::ui::ease(((now - since) / time) as f32),
        Some(_) => 1.0,
        None => 0.0,
    };
    if seen.is_some() && k < 1.0 {
        ui.ctx().request_repaint();
    }
    ui.scope(|ui| {
        ui.multiply_opacity(k);
        ui.with_visual_transform(egui::emath::TSTransform::from_translation(vec2(0.0, (1.0 - k) * 16.0)), add);
    });
}

/// The cover: across the whole window, fading into it at the bottom, and coming slowly closer once.
fn cover(ui: &mut Ui, p: &Pic, shelf: &mut Shelf, age: f64) {
    let w = ui.available_width();
    let ratio = shelf.size(ui.ctx(), &p.url).map_or(0.42, |s| s.y / s.x.max(1.0)).clamp(0.3, 0.56);
    let (rect, _) = ui.allocate_exact_size(vec2(w, (w * ratio).round()), Sense::hover());
    let time = crate::ui::anim(CLOSER) as f64;
    let t = if time > 0.0 { (age / time).min(1.0) as f32 } else { 1.0 };
    let t = t * t * (3.0 - 2.0 * t); // slow at both ends
    if time > 0.0 && t < 1.0 && ui.is_rect_visible(rect) {
        // Slow movement: thirty pictures a second are plenty, it stops by itself, and not while scrolled away.
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
    let (zoom, focus) = if time > 0.0 { (1.0 + 0.07 * t, vec2(0.5 + 0.03 * t, 0.5 - 0.03 * t)) } else { (1.0, vec2(0.5, 0.5)) };
    let round = egui::CornerRadius { nw: 16, ne: 16, sw: 0, se: 0 };
    picture(ui, shelf, &p.url, rect, rect, zoom, focus, 1.0, round);
    let fill = ui.visuals().window_fill;
    crate::ui::fade(ui.painter(), Rect::from_min_max(pos2(rect.left(), rect.bottom() - rect.height() * 0.45), rect.max), fill);
}

/// A picture with its caption under it, as wide as the page (or as the width the author gave), not too tall.
fn figure(ui: &mut Ui, p: &Pic, shelf: &mut Shelf) {
    let max = ui.available_width();
    let ratio = shelf.size(ui.ctx(), &p.url).map_or(0.5625, |s| s.y / s.x.max(1.0)).clamp(0.2, 2.0);
    let w = wide(p.width, max).min(560.0 / ratio); // a tall picture (a phone's screen) gets narrower, not endless
    let sense = if p.link.is_some() { Sense::click() } else { Sense::hover() };
    let (row, resp) = ui.allocate_exact_size(vec2(max, (w * ratio).round()), sense);
    let rect = Rect::from_center_size(row.center(), vec2(w, row.height()));
    if ui.is_rect_visible(rect) {
        picture(ui, shelf, &p.url, rect, rect, 1.0, vec2(0.5, 0.5), 1.0, egui::CornerRadius::same(10));
        ui.painter().rect_stroke(rect, 10.0, ui.visuals().widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
        if p.video {
            play_sign(ui.painter(), rect, 0.08);
        }
    }
    open_link(ui, resp, p);
    if let Some(text) = caption(p) {
        ui.add_space(8.0);
        under(ui, text);
    }
}

/// A caption: small grey words in the middle under a picture.
fn under(ui: &mut Ui, text: &str) {
    ui.with_layout(egui::Layout::top_down(Align::Center), |ui| {
        ui.add(egui::Label::new(egui::RichText::new(text).small().weak()).wrap().halign(Align::Center));
    });
}

/// Pictures to leaf through: arrows at the sides, dots under them, the arrow keys while pointed at, a swipe, or a
/// click on the picture for the next one. The picture changes once the next one is there: one fades out while
/// the other comes in, sliding a little the way the pictures go.
fn gallery(ui: &mut Ui, ps: &[Pic], s: &mut Slide, shelf: &mut Shelf, now: f64) {
    let n = ps.len().max(1);
    let max = ui.available_width();
    let ratio = ps.iter().filter_map(|p| shelf.size(ui.ctx(), &p.url)).map(|v| v.y / v.x.max(1.0)).fold(0.0, f32::max);
    let ratio = if ratio > 0.0 { ratio.clamp(0.35, 0.8) } else { 0.5625 };
    let (rect, resp) = ui.allocate_exact_size(vec2(max, (max * ratio).round()), Sense::click_and_drag());
    let mut go: Option<usize> = None;
    let at = s.at;
    let name = |i: usize| t!("common-picture", n = i + 1, total = n);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, name(at)));
    let step = |by: isize| ((at as isize + by).rem_euclid(n as isize)) as usize;
    if resp.hovered() {
        ui.input_mut(|i| {
            if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                go = Some(step(1));
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                go = Some(step(-1));
            }
        });
    }
    if resp.drag_stopped() {
        let dx = ui.input(|i| i.pointer.press_origin().zip(i.pointer.interact_pos()).map_or(0.0, |(a, b)| b.x - a.x));
        if dx.abs() > 40.0 {
            go = Some(step(if dx < 0.0 { 1 } else { -1 }));
        }
    } else if resp.clicked() {
        go = Some(step(1));
    }
    let visible = ui.is_rect_visible(rect);
    let round = egui::CornerRadius::same(10);
    // The stage the pictures stand on: a shade darker than the page in the dark theme, a light grey in the light one.
    let v = ui.visuals();
    ui.painter().rect_filled(rect, round, if v.dark_mode { v.extreme_bg_color } else { v.faint_bg_color });
    // The arrows: pressed now, painted over the pictures below.
    let mut arrows = Vec::new();
    if n > 1 {
        for (dir, x) in [(-1isize, rect.left() + 30.0), (1, rect.right() - 30.0)] {
            let spot = Rect::from_center_size(pos2(x, rect.center().y), vec2(40.0, 40.0));
            let r = ui.interact(spot, ui.scope_id().with(("arrow", dir)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, if dir < 0 { t!("markdown-previous") } else { t!("markdown-next") }));
            if r.clicked() {
                go = Some(step(dir));
            }
            arrows.push((spot.center(), dir as f32, r.hovered()));
        }
    }
    if let Some(to) = go.filter(|&to| to != s.at) {
        s.go(to, to == step(1));
    }
    if visible {
        let px = (max * ui.ctx().pixels_per_point()).ceil() as u32;
        let time = crate::ui::anim(TURN) as f64;
        if s.since.is_none() && s.at != s.from {
            // The new picture goes in once it is there (or cannot be): no empty frame in between.
            if shelf.get(ui.ctx(), &ps[s.at].url, px, now).is_some() || shelf.failed(&ps[s.at].url) {
                s.since = Some(now);
            }
        }
        let k = match s.since {
            _ if s.at == s.from => 1.0,
            Some(t) if time > 0.0 => crate::ui::ease(((now - t) / time) as f32),
            Some(_) => 1.0,
            None => 0.0,
        };
        let shift = 26.0 * s.dir;
        if k < 1.0 {
            let p = &ps[s.from.min(n - 1)];
            let own = fit(rect, shelf.size(ui.ctx(), &p.url));
            picture(ui, shelf, &p.url, own.translate(vec2(-shift * k, 0.0)), rect, 1.0, vec2(0.5, 0.5), 1.0 - k, round);
            ui.ctx().request_repaint();
        }
        if k > 0.0 {
            let p = &ps[s.at.min(n - 1)];
            let own = fit(rect, shelf.size(ui.ctx(), &p.url));
            picture(ui, shelf, &p.url, own.translate(vec2(shift * (1.0 - k), 0.0)), rect, 1.0, vec2(0.5, 0.5), k, round);
        }
        if k >= 1.0 {
            s.from = s.at;
            s.since = None;
        }
        // The next one is got ready while this one is looked at.
        let _ = shelf.get(ui.ctx(), &ps[step(1)].url, px, now);
        for (c, dir, hovered) in arrows {
            ui.painter().circle_filled(c, 18.0, Color32::from_black_alpha(if hovered { 190 } else { 120 }));
            let d = dir * 3.5;
            let line = vec![c + vec2(-d, -7.0), c + vec2(d, 0.0), c + vec2(-d, 7.0)];
            ui.painter().add(egui::Shape::line(line, Stroke::new(2.5, Color32::WHITE)));
        }
    }
    // The dots: the light one glides to the picture shown; each dot is a way to it.
    ui.add_space(12.0);
    if n > 1 {
        let (row, _) = ui.allocate_exact_size(vec2(max, 12.0), Sense::hover());
        let gap = 16.0;
        let left = row.center().x - gap * (n as f32 - 1.0) / 2.0;
        let faint = ui.visuals().text_color().gamma_multiply(0.3);
        for i in 0..n {
            let c = pos2(left + gap * i as f32, row.center().y);
            let dot = ui.interact(Rect::from_center_size(c, vec2(gap, 18.0)), ui.scope_id().with(("dot", i)), Sense::click());
            dot.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::RadioButton, true, i == s.at, name(i)));
            if dot.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && i != s.at {
                s.go(i, i > s.at);
            }
            ui.painter().circle_filled(c, 3.0, faint);
        }
        let x = ui.ctx().animate_value_with_time(ui.scope_id().with("light"), left + gap * s.at as f32, crate::ui::anim(0.25));
        let pill = Rect::from_center_size(pos2(x, row.center().y), vec2(16.0, 6.0));
        ui.painter().rect_filled(pill, 3.0, crate::ui::GREEN);
        ui.add_space(8.0);
    }
    if let Some(text) = caption(&ps[s.at.min(n - 1)]) {
        under(ui, text);
    }
}

/// The part of `frame` a picture of `size` takes when it is shown whole, in the middle.
fn fit(frame: Rect, size: Option<Vec2>) -> Rect {
    let Some(size) = size.filter(|s| s.x > 0.0 && s.y > 0.0) else { return frame };
    let s = (frame.width() / size.x).min(frame.height() / size.y);
    Rect::from_center_size(frame.center(), size * s)
}

/// Paints a picture into `rect` (cut to fill it, `zoom`ed in around `focus`, kept inside `clip`), once it is
/// there: it fades in as it comes. A soft plate until then.
#[allow(clippy::too_many_arguments)]
fn picture(ui: &Ui, shelf: &mut Shelf, uri: &str, rect: Rect, clip: Rect, zoom: f32, focus: Vec2, alpha: f32, round: egui::CornerRadius) {
    let painter = ui.painter_at(clip);
    if !painter.clip_rect().intersects(rect) || alpha <= 0.0 {
        return;
    }
    let now = ui.input(|i| i.time);
    let px = (rect.width() * zoom * ui.ctx().pixels_per_point()).ceil() as u32;
    let Some((texture, came)) = shelf.get(ui.ctx(), uri, px, now) else {
        if !shelf.failed(uri) {
            painter.rect_filled(rect, round, ui.visuals().faint_bg_color.gamma_multiply(alpha));
        }
        return;
    };
    let time = crate::ui::anim(COMING) as f64;
    let fade = if time > 0.0 { crate::ui::ease(((now - came) / time) as f32) } else { 1.0 };
    if fade < 1.0 {
        ui.ctx().request_repaint();
    }
    let (t, r) = (texture.size_vec2(), rect.size());
    let scale = (r.x / t.x).max(r.y / t.y) * zoom;
    let half = vec2(r.x / (t.x * scale), r.y / (t.y * scale)) / 2.0;
    let c = pos2(focus.x.clamp(half.x, 1.0 - half.x), focus.y.clamp(half.y, 1.0 - half.y));
    let uv = Rect::from_min_max(c - half, c + half);
    let tint = Color32::WHITE.gamma_multiply(alpha * fade);
    painter.add(egui::epaint::RectShape::filled(rect, round, tint).with_texture(texture.id(), uv));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(body: &str) -> (Vec<Block>, Vec<String>) {
        clean(body, |c| (c as u32) < 0x2000) // like the real font: no emoji
    }

    fn text(items: &[Inline]) -> String {
        items.iter().map(|i| if let Inline::Text(t, ..) = i { t.as_str() } else { "|" }).collect()
    }

    fn pics(items: &[Inline]) -> Vec<&Pic> {
        items.iter().filter_map(|i| if let Inline::Pic(p) = i { Some(p) } else { None }).collect()
    }

    #[test]
    fn picture_controls_for_reader() {
        use egui::accesskit::Role;
        let ctx = egui::Context::default();
        crate::ui::setup(&ctx);
        ctx.enable_accesskit();
        let pictures = ["Caption", ""].map(|alt| Pic {
            url: String::new(), link: Some("https://example.org/".into()), width: None, height: None, video: false, alt: alt.into(),
        });
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.set_width(400.0);
            let mut shelf = Shelf::default();
            gallery(ui, &pictures, &mut Slide::default(), &mut shelf, 0.0);
            for pic in &pictures {
                figure(ui, pic, &mut shelf);
            }
        });
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.unwrap();
        let named = |role, label: &str| tree.nodes.iter().any(|(_, n)| n.role() == role && n.label() == Some(label));
        assert!(named(Role::Button, &t!("markdown-previous")) && named(Role::Button, &t!("markdown-next")));
        assert!(named(Role::RadioButton, &t!("common-picture", n = 2, total = 2)));
        assert!(named(Role::Link, "Caption") && named(Role::Link, "https://example.org/"));
    }

    /// Tab reaches a text with links as a whole; then its links are links of their own under it, Tab goes on to
    /// them, and a press of the mouse puts them away. A bold word in a link stays in that link.
    #[test]
    fn links_for_the_keyboard() {
        use egui::accesskit::Role;
        let ctx = egui::Context::default();
        crate::ui::setup(&ctx);
        ctx.enable_accesskit();
        let (blocks, _) = read("See [the **wiki**](https://example.com/wiki) or [Discord](https://example.com/d).");
        let frame = |events: Vec<egui::Event>| -> Vec<String> {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 300.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| show(ui, &blocks));
            out.textures_delta.clear(); // no video card here to take the font texture
            let tree = out.platform_output.accesskit_update.take().expect("AccessKit is on");
            tree.nodes.iter().filter(|(_, n)| n.role() == Role::Link).filter_map(|(_, n)| n.label().map(str::to_string)).collect()
        };
        let tab = || egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        let press = |pressed| vec![egui::Event::PointerMoved(pos2(300.0, 250.0)), egui::Event::PointerButton { pos: pos2(300.0, 250.0), button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }];
        assert!(frame(vec![]).is_empty(), "only the mouse: no links of their own");
        frame(vec![tab()]);
        assert_eq!(frame(vec![]), ["the wiki", "Discord"], "Tab on the text: its links under it");
        frame(vec![tab()]);
        assert_eq!(frame(vec![]), ["the wiki", "Discord"], "Tab on its first link: they stay");
        frame(press(true));
        frame(press(false));
        assert!(frame(vec![]).is_empty(), "a press of the mouse: they go");
    }

    #[test]
    fn html_and_markdown() {
        let body = r#"<center><h1 align="center">Hello</h1><img src="https://cdn.modrinth.com/a.png" width=300></center>

Text with <b>bold</b> and a <a href="https://x.org">link</a>, a&nbsp;&amp;&#183;b.<br>
<!-- hidden > note -->a < b
![badge](https://img.shields.io/x.svg) ![shot](https://i.imgur.com/s.png "title")"#;
        let (blocks, pics_) = read(body);
        assert_eq!(pics_, vec!["https://cdn.modrinth.com/a.png", "https://i.imgur.com/s.png"]);
        let Block::Para { level: 1, align: Align::Center, items } = &blocks[0] else { panic!("heading") };
        assert_eq!(text(items), "Hello");
        let Block::Para { level: 0, align: Align::Center, items } = &blocks[1] else { panic!("centred picture") };
        assert_eq!(pics(items)[0].width, Some(Len::Px(300.0)));
        // A line starting with "<!--" ends the paragraph (CommonMark), so the rest is in the next ones.
        let items: Vec<&Inline> = blocks[2..].iter().flat_map(|b| if let Block::Para { align: Align::Min, items, .. } = b { items.iter() } else { [].iter() }).collect();
        let t: String = items.iter().map(|i| if let Inline::Text(t, ..) = i { t.as_str() } else { "|" }).collect();
        assert!(t.contains("Text with bold and a link, a &·b.") && t.contains("a < b") && !t.contains("hidden"), "{t}");
        assert!(items.iter().any(|i| matches!(i, Inline::Text(t, l, _) if t == "bold" && l.bold)));
        assert!(items.iter().any(|i| matches!(i, Inline::Text(t, _, Some(k)) if t == "link" && k == "https://x.org")));
        assert_eq!(items.iter().filter(|i| matches!(i, Inline::Pic(_))).count(), 1);
    }

    /// Emoji the fonts have stay with the marks that join them; without such fonts all of it goes, and no blank line is
    /// left.
    #[test]
    fn emoji_and_their_marks() {
        let body = "# 👨\u{200D}👩 Mod \u{200B}❤\u{FE0F}\n\n👨\u{200D}👩\n\nText";
        let said = |keep: &dyn Fn(char) -> bool| -> Vec<String> {
            let (blocks, _) = clean(body, keep);
            blocks.iter().map(|b| if let Block::Para { items, .. } = b { text(items) } else { panic!() }).collect()
        };
        assert_eq!(said(&|_| true), ["👨\u{200D}👩 Mod ❤\u{FE0F}", "👨\u{200D}👩", "Text"]);
        assert_eq!(said(&|c| (c as u32) < 0x2000), ["Mod", "Text"]);
    }

    #[test]
    fn table_of_linked_pictures() {
        // The RPG Series banner grid.
        let body = "## ✨ More\n\n| [![A](https://cdn.modrinth.com/a.png)](https://modrinth.com/mod/a) | [![B](https://cdn.modrinth.com/b.png)](https://modrinth.com/mod/b) |\n|---|---|\n| [![C](https://cdn.modrinth.com/c.png)](https://modrinth.com/mod/c) | [![D](https://cdn.modrinth.com/d.png)](/mod/d) |";
        let (blocks, _) = read(body);
        let Block::Para { level: 2, items, .. } = &blocks[0] else { panic!() };
        assert_eq!(text(items), "More");
        let Block::Table(rows, true) = &blocks[1] else { panic!("table") };
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.len() == 2 && r.iter().all(|c| c.len() == 1)));
        let Inline::Pic(d) = &rows[1][1][0] else { panic!() };
        assert_eq!(d.link.as_deref(), Some("https://modrinth.com/mod/d"));
    }

    #[test]
    fn centred_buttons_and_fold_outs() {
        // Fresh Animations: pictures in Markdown links, a height, a fold-out with Markdown inside.
        let body = "<center>\n\n[<img src=\"https://imgur.com/a.png\" height=\"57\"/>](https://ko-fi.com/x)\n[<img src=\"https://imgur.com/b.png\" height=\"57\"/>](https://patreon.com/x)\n\n</center>\n\n<details>\n  <summary>show FAQs</summary>\n\n### Is it a mod?\n> Nope, a pack.\n\n- one\n- two\n</details>\n\n<p align=\"center\" style=\"text-align: center;\">\n  <a href=\"https://discord.gg/x\"><img src=\"https://x.io/d.png\" style=\"margin: 5px 10px;\"></a>\n  <a href=\"https://github.com/x\"><img src=\"https://x.io/g.png\" width=\"49%\"></a>\n</p>\n\n<iframe src=\"https://www.youtube.com/embed/rR8W-f9YhYA\" height=\"358\" width=\"638\"></iframe>";
        let (blocks, _) = read(body);
        let Block::Para { align: Align::Center, items, .. } = &blocks[0] else { panic!("centred") };
        let p = pics(items);
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].height, p[0].link.as_deref()), (Some(57.0), Some("https://ko-fi.com/x")));
        assert!(text(items).trim_matches(['|', ' ']).is_empty(), "no stray brackets: {:?}", text(items));
        let Block::Details(title, inner, false) = &blocks[1] else { panic!("fold-out") };
        assert_eq!(title, "show FAQs");
        assert!(matches!(&inner[0], Block::Para { level: 3, .. }));
        assert!(matches!(&inner[1], Block::Quote(_)));
        assert!(matches!(&inner[2], Block::List(None, items) if items.len() == 2));
        let Block::Para { align: Align::Center, items, .. } = &blocks[2] else { panic!("p align") };
        let p = pics(items);
        assert_eq!(p.len(), 2);
        assert_eq!(p[1].width, Some(Len::Part(0.49)));
        let Block::Para { items, .. } = &blocks[3] else { panic!("video") };
        let v = pics(items)[0];
        assert!(v.video && v.url == "https://i.ytimg.com/vi/rR8W-f9YhYA/hqdefault.jpg");
        assert_eq!(v.link.as_deref(), Some("https://www.youtube.com/watch?v=rR8W-f9YhYA"));
    }

    #[test]
    fn html_tables_lists_and_code() {
        let body = "<table><tr><th>Name</th><th>Note</th></tr><tr><td>A<br>b</td><td><img src=\"https://x.io/i.png\"></td></tr></table>\n\n<ul><li>one<li>two</ul>\n\n```\nfn main() {}\n```";
        let (blocks, _) = read(body);
        let Block::Table(rows, true) = &blocks[0] else { panic!("table") };
        assert_eq!(text(&rows[0][1]), "Note");
        assert!(matches!(rows[1][0][1], Inline::Break));
        assert!(matches!(&blocks[1], Block::List(None, items) if items.len() == 2));
        assert!(matches!(&blocks[2], Block::Code(c) if c == "fn main() {}"));
    }

    /// Drawn small, a picture from the web loads as a small copy; an article's own picture only whole (it has no
    /// small copy, and would not show).
    #[test]
    fn small_copies_only_from_the_web() {
        assert_eq!(sized("https://x.io/a.png", 200.0), "https://x.io/a.png#thumb");
        assert_eq!(sized("https://x.io/a.png", 900.0), "https://x.io/a.png");
        assert_eq!(sized("news:keys.ru.webp", 200.0), "news:keys.ru.webp");
    }

    #[test]
    fn attributes() {
        assert_eq!(attr(r#"img data-src="no" src="yes" alt='a > b'"#, "src").as_deref(), Some("yes"));
        assert_eq!(attr("img src=https://x/y.png width=50/", "width").as_deref(), Some("50"));
        assert_eq!(width(r#"img style="max-width: 100%; width: 300px""#), Some(Len::Px(300.0)));
        assert_eq!(tag_end(r#"<img alt="a > b">rest"#), Some(16));
        assert_eq!(link("#install"), None);
    }

    /// An article: the cover, the title and the lead, figures with captions, a gallery, pictures taken out of text,
    /// and its own pictures by bare file names (nothing that leads out of its folder).
    #[test]
    fn an_article() {
        let body = "![](cover.webp)\n\n# Big news\n\nThe lead, *in short*.\n\n## Start\n\nText before ![A picture in the text](inline.webp) and after.\n\n\
                    ![The keys](keys.webp)\n\n![One](a.webp)\n![Two **bold**](b.webp)\n![image](c.webp)\n\n\
                    ![](../secret.png) ![](sub/x.webp) ![](https://example.org/web.png) <img src=\"https://example.org/g.png\" alt=\"From GitHub\">";
        let a = article(body, |_| true, Some("news:"));
        assert!(a.has_cover() && a.title == "Big news");
        assert_eq!(plain(&a.lead), "The lead, in short.");
        assert_eq!(a.galleries(), 2);
        let figures = a.figures();
        let want = [
            ("news:cover.webp", None),
            ("news:inline.webp", Some("A picture in the text")),
            ("news:keys.webp", Some("The keys")),
            ("news:a.webp", Some("One")),
            ("news:b.webp", Some("Two bold")),
            ("news:c.webp", None), // "image" is what an editor writes by itself
            ("https://example.org/web.png", None),
            ("https://example.org/g.png", Some("From GitHub")),
        ];
        assert_eq!(figures, want);
        assert!(!a.pictures.iter().any(|p| p.contains("secret") || p.contains("sub")), "{:?}", a.pictures);
        // The text around the picture stays, in two paragraphs.
        let texts: Vec<String> = a.blocks.iter().filter_map(|b| if let Block::Para { level: 0, items, .. } = b { Some(plain(items)) } else { None }).collect();
        assert_eq!(texts, ["Text before", "and after."]);
        // The last two web pictures, one after the other, are a gallery of their own.
        assert!(matches!(a.blocks.last(), Some(Block::Gallery(ps)) if ps.len() == 2));
        // Without its own folder, bare names are not pictures (descriptions and release notes).
        assert!(article("![x](cover.webp)\n\n# T", |_| true, None).figures().is_empty());
        // A description read as before: its pictures keep their alt text, and nothing else changes.
        let (blocks, _) = read("![The alt](https://x.io/p.png)");
        let Block::Para { items, .. } = &blocks[0] else { panic!() };
        assert_eq!(pics(items)[0].alt, "The alt");
        assert!(article("", |_| true, None).is_empty());
    }
}
