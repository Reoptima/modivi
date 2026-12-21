//! The task index lives only as long as Help. Keep labels in Fluent so a renamed control
//! also changes in the instructions that refer to it.
use super::{Icon, Place, search_keys};
use crate::matching::{Query, fold};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Destination {
    Page(Place),
    Queue,
    Search,
}

pub(super) struct Topic {
    pub icon: Icon,
    pub destination: Destination,
    pub name: String,
    pub open: String,
    pub answer: String,
    pub steps: String,
    pub note: String,
    title: String,
    words: String,
    body: String,
}

impl Topic {
    fn new(icon: Icon, destination: Destination, [name, words, answer, steps, note, open]: [String; 6]) -> Self {
        let title = fold(&name);
        let words = fold(&words);
        let body = fold(&format!("{answer} {steps} {note}"));
        Self { icon, destination, name, open, answer, steps, note, title, words, body }
    }
}

pub(super) struct Book {
    pub lang: &'static str,
    pub groups: [String; 4],
    pub topics: Vec<Topic>,
    stop: String,
}

impl Book {
    pub fn new() -> Self {
        use Destination::{Page, Queue, Search};
        let topics = vec![
            Topic::new(Icon::Bolt, Page(Place::Crashes), [
                t!("answers-crash"), t!("answers-crash.words"), t!("answers-crash.answer"),
                t!("answers-crash.steps"), t!("answers-crash.note"), t!("answers-crash.open"),
            ]),
            Topic::new(Icon::Clock, Page(Place::History), [
                t!("answers-undo"), t!("answers-undo.words"), t!("answers-undo.answer"),
                t!("answers-undo.steps"), t!("answers-undo.note"), t!("answers-undo.open"),
            ]),
            Topic::new(Icon::Cube, Page(Place::Mods), [
                t!("answers-library"), t!("answers-library.words"), t!("answers-library.answer"),
                t!("answers-library.steps"), t!("answers-library.note"), t!("answers-library.open"),
            ]),
            Topic::new(Icon::Down, Queue, [
                t!("answers-queue"), t!("answers-queue.words"), t!("answers-queue.answer"),
                t!("answers-queue.steps"), t!("answers-queue.note"), t!("answers-queue.open"),
            ]),
            Topic::new(Icon::Gauge, Page(Place::Speed), [
                t!("answers-speed"), t!("answers-speed.words"), t!("answers-speed.answer"),
                t!("answers-speed.steps"), t!("answers-speed.note"), t!("answers-speed.open"),
            ]),
            Topic::new(Icon::Bolt, Page(Place::Crashes), [
                t!("answers-issues"), t!("answers-issues.words"), t!("answers-issues.answer"),
                t!("answers-issues.steps"), t!("answers-issues.note"), t!("answers-issues.open"),
            ]),
            Topic::new(Icon::Folder, Page(Place::Game), [
                t!("answers-game"), t!("answers-game.words"), t!("answers-game.answer"),
                t!("answers-game.steps"), t!("answers-game.note"), t!("answers-game.open"),
            ]),
            Topic::new(Icon::Choose, Page(Place::Quiz), [
                t!("answers-quiz"), t!("answers-quiz.words"), t!("answers-quiz.answer"),
                t!("answers-quiz.steps"), t!("answers-quiz.note"), t!("answers-quiz.open"),
            ]),
            Topic::new(Icon::Search, Page(Place::Catalog), [
                t!("answers-catalog"), t!("answers-catalog.words"), t!("answers-catalog.answer"),
                t!("answers-catalog.steps"), t!("answers-catalog.note"), t!("answers-catalog.open"),
            ]),
            Topic::new(Icon::Cube, Page(Place::Mods), [
                t!("answers-mods"), t!("answers-mods.words"), t!("answers-mods.answer"),
                t!("answers-mods.steps"), t!("answers-mods.note"), t!("answers-mods.open"),
            ]),
            Topic::new(Icon::Up, Page(Place::Upgrade), [
                t!("answers-upgrade"), t!("answers-upgrade.words"), t!("answers-upgrade.answer"),
                t!("answers-upgrade.steps"), t!("answers-upgrade.note"), t!("answers-upgrade.open"),
            ]),
            Topic::new(Icon::Sliders, Page(Place::Tune), [
                t!("answers-tune"), t!("answers-tune.words"), t!("answers-tune.answer"),
                t!("answers-tune.steps"), t!("answers-tune.note"), t!("answers-tune.open"),
            ]),
            Topic::new(Icon::Map, Page(Place::Home), [
                t!("answers-map"), t!("answers-map.words"), t!("answers-map.answer"),
                t!("answers-map.steps"), t!("answers-map.note"), t!("answers-map.open"),
            ]),
            Topic::new(Icon::Map, Page(Place::Home), [
                t!("answers-trim"), t!("answers-trim.words"), t!("answers-trim.answer"),
                t!("answers-trim.steps"), t!("answers-trim.note"), t!("answers-trim.open"),
            ]),
            Topic::new(Icon::Disk, Page(Place::Cleaning), [
                t!("answers-disk"), t!("answers-disk.words"), t!("answers-disk.answer"),
                t!("answers-disk.steps"), t!("answers-disk.note"), t!("answers-disk.open"),
            ]),
            Topic::new(Icon::Picture, Page(Place::Packs), [
                t!("answers-packs"), t!("answers-packs.words"), t!("answers-packs.answer"),
                t!("answers-packs.steps"), t!("answers-packs.note"), t!("answers-packs.open"),
            ]),
            Topic::new(Icon::Sun, Page(Place::Shaders), [
                t!("answers-shaders"), t!("answers-shaders.words"), t!("answers-shaders.answer"),
                t!("answers-shaders.steps"), t!("answers-shaders.note"), t!("answers-shaders.open"),
            ]),
            Topic::new(Icon::Map, Page(Place::Datapacks), [
                t!("answers-data"), t!("answers-data.words"), t!("answers-data.answer"),
                t!("answers-data.steps"), t!("answers-data.note"), t!("answers-data.open"),
            ]),
            Topic::new(Icon::Share, Page(Place::Share), [
                t!("answers-share"), t!("answers-share.words"), t!("answers-share.answer"),
                t!("answers-share.steps"), t!("answers-share.note"), t!("answers-share.open"),
            ]),
            Topic::new(Icon::Friends, Page(Place::Server), [
                t!("answers-server"), t!("answers-server.words"), t!("answers-server.answer"),
                t!("answers-server.steps"), t!("answers-server.note"), t!("answers-server.open"),
            ]),
            Topic::new(Icon::Keyboard, Page(Place::Keys), [
                t!("answers-keys"), t!("answers-keys.words"), t!("answers-keys.answer"),
                t!("answers-keys.steps"), t!("answers-keys.note"), t!("answers-keys.open"),
            ]),
            Topic::new(Icon::Gear, Page(Place::Settings), [
                t!("answers-setup"), t!("answers-setup.words"), t!("answers-setup.answer"),
                t!("answers-setup.steps"), t!("answers-setup.note"), t!("answers-setup.open"),
            ]),
            Topic::new(Icon::Access, Page(Place::Access), [
                t!("answers-access"), t!("answers-access.words"), t!("answers-access.answer"),
                t!("answers-access.steps"), t!("answers-access.note"), t!("answers-access.open"),
            ]),
            Topic::new(Icon::Search, Search, [
                t!("answers-search"), t!("answers-search.words"), t!("answers-search.answer"),
                t!("answers-search.steps", keys = search_keys()), t!("answers-search.note"), t!("answers-search.open"),
            ]),
        ];
        Self {
            lang: crate::i18n::current(),
            groups: [t!("answers-fix"), t!("answers-install"), t!("answers-files"), t!("answers-more")],
            topics,
            stop: fold(&t!("answers-stop")),
        }
    }

    pub fn query(&self, raw: &str) -> Query {
        let folded = fold(raw);
        let words = folded.split_whitespace().filter(|w| !self.stop.split_whitespace().any(|s| s == *w)).collect::<Vec<_>>();
        if words.is_empty() { Query::new(raw) } else { Query::new(&words.join(" ")) }
    }

    pub fn ranked(&self, q: &Query) -> Vec<usize> {
        let n = q.toks().len();
        if n == 0 {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for (i, t) in self.topics.iter().enumerate() {
            let (count, direct, score) = q.rate(&[(1.0, &t.title), (0.96, &t.words), (0.55, &t.body)], 1);
            // Allow a stray word in a sentence, but don't match a lone incidental word.
            if count == n || (n >= 3 && count + 1 == n && direct > 0) {
                hits.push((i, score));
            }
        }
        hits.sort_by(|a, b| b.1.total_cmp(&a.1));
        hits.into_iter().map(|h| h.0).collect()
    }
}

pub(super) fn empty() -> String { t!("answers-empty") }
pub(super) fn blocked() -> String { t!("answers-blocked") }
pub(super) fn walk() -> String { t!("answers-walk") }
pub(super) fn no_queue() -> String { t!("answers-noqueue") }
pub(super) fn results() -> String { t!("answers-results") }
pub(super) fn tip() -> String { t!("answers-tip") }
pub(super) fn glossary() -> String { t!("answers-glossary") }
pub(super) fn back() -> String { t!("answers-back") }
