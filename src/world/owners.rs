//! Whom what the world's search finds comes from, for `@mod` (`matching::Ask`): the game, a mod (by namespace:
//! `Win::mods`), a datapack (of structures), or a namespace no mod of the game folder has any more. And how many lines of
//! the list each would add with the words typed: `@`'s suggestions, and the line of what `@` keeps out.

use crate::matching::{self, ModWord, Owner, Whose, squash};
use std::collections::HashMap;

/// One of them, as the suggestions show it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct One {
    pub name: String, // "Farmer's Delight", "Minecraft", a datapack's or a namespace
    pub word: String, // what `@` takes for it: "farmersdelight"
    pub icon: String, // its icon's address ("": none)
    pub game: bool,
    pub n: usize, // how many lines it would add
}

/// A mod as `by_namespace` takes it: its id, name and icon, its namespaces (`Local::content`) and those of them with
/// blocks, items or creatures of its own (`Local::things`).
pub(super) struct Claim<'a> {
    pub id: &'a str,
    pub name: String,
    pub icon: String,
    pub content: &'a [String],
    pub things: &'a [String],
}

/// Which mod each namespace is of: its name and its icon (`Win::mods`, `Win::icons`). A namespace several mods have (common
/// tags under `c`, a library's files that other mods bring along) is the mod's whose id it is, else the one mod with things
/// of its own there, else nobody's: it stands for itself then.
pub(super) fn by_namespace(mods: &[Claim]) -> (HashMap<String, String>, HashMap<String, String>) {
    let mut claims: HashMap<&str, Vec<usize>> = HashMap::new();
    for (k, m) in mods.iter().enumerate() {
        for ns in m.content {
            claims.entry(ns.as_str()).or_default().push(k);
        }
    }
    let (mut names, mut icons) = (HashMap::new(), HashMap::new());
    for (ns, ks) in claims {
        let own: Vec<usize> = ks.iter().copied().filter(|&k| mods[k].things.iter().any(|t| t == ns)).collect();
        let one = match ks[..] {
            [k] => Some(k),
            _ => ks.iter().copied().find(|&k| mods[k].id == ns).or((own.len() == 1).then(|| own[0])),
        };
        if let Some(k) = one {
            names.insert(ns.to_string(), mods[k].name.clone());
            icons.insert(ns.to_string(), mods[k].icon.clone());
        }
    }
    (names, icons)
}

/// A filter typed (`@mod`, `-@mod`): where it is in the words (bytes), whether it keeps out, and the ones of `Owners::list`
/// it means.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Filter {
    pub at: std::ops::Range<usize>,
    pub not: bool,
    pub meant: Vec<usize>,
}

/// Whom things come from, as met while finding.
#[derive(Default)]
pub(super) struct Owners {
    pub list: Vec<One>,            // the game first
    of: Vec<(usize, Owner)>,       // each namespace met (and each datapack): its one, made ready for `@`
    ns: HashMap<String, usize>,    // a namespace -> in `of`
    packs: HashMap<String, usize>, // a datapack's name -> in `of`
    named: HashMap<String, usize>, // a name -> in `list`
    by_mod: HashMap<String, usize>, // a mod's name, as its structures' files tell it -> in `of`
    pub hidden: usize,             // lines `@` keeps out
}

impl Owners {
    /// The game's and the mods' (`Win::mods`: a namespace -> the mod's name; `Win::icons`: -> its icon's address).
    pub fn new(mods: &HashMap<String, String>, icons: &HashMap<String, String>) -> Owners {
        let mut o = Owners::default();
        let game = o.add("Minecraft", "minecraft", "", "minecraft");
        o.list[0].game = true;
        o.ns.insert("minecraft".to_string(), game);
        let mut all: Vec<(&String, &String)> = mods.iter().filter(|(ns, _)| *ns != "minecraft").collect();
        all.sort();
        for (ns, name) in all {
            let k = o.add(name, ns, icons.get(ns).map_or("", String::as_str), &squash(name));
            o.ns.insert(ns.clone(), k);
        }
        o
    }

    fn add(&mut self, name: &str, ns: &str, icon: &str, word: &str) -> usize {
        let one = *self.named.entry(name.to_string()).or_insert_with(|| {
            self.list.push(One { name: name.to_string(), word: word.to_string(), icon: String::new(), game: false, n: 0 });
            self.list.len() - 1
        });
        if self.list[one].icon.is_empty() {
            self.list[one].icon = icon.to_string();
        }
        self.of.push((one, Owner::new(name, ns)));
        self.of.len() - 1
    }

    /// Of a namespace: its mod's, the game's, else its own (a mod no longer there).
    pub fn of_ns(&mut self, ns: &str) -> usize {
        if let Some(&k) = self.ns.get(ns) {
            return k;
        }
        let k = self.add(ns, ns, "", ns);
        self.ns.insert(ns.to_string(), k);
        k
    }

    /// Of an id ("farmersdelight:apple_pie"): of its namespace.
    pub fn of_id(&mut self, id: &str) -> usize {
        self.of_ns(id.split_once(':').map_or("minecraft", |p| p.0))
    }

    /// Of a structure of a mod whose files have it (`kinds::Source::Mod`): by the mod's name, a namespace being shared by
    /// a few mods at times (a series of structure mods).
    pub fn of_mod(&mut self, name: &str, ns: &str) -> usize {
        if let Some(&k) = self.ns.get(ns).filter(|&&k| self.list[self.of[k].0].name == name).or(self.by_mod.get(name)) {
            return k;
        }
        let k = self.add(name, ns, "", &squash(name));
        self.by_mod.insert(name.to_string(), k);
        k
    }

    /// Of a datapack's structure: by the datapack's name (`title`: as its section is called).
    pub fn of_pack(&mut self, name: &str, title: &str) -> usize {
        if let Some(&k) = self.packs.get(name) {
            return k;
        }
        // Known by its own name, not by the section's words.
        let k = self.add(title, name, "", &squash(name));
        self.of[k].1 = Owner::new(name, name);
        self.packs.insert(name.to_string(), k);
        k
    }

    /// The one of `of_*`, as `@` takes it.
    pub fn whose(&self, k: usize) -> Whose<'_> {
        self.of.get(k).map_or(Whose::Nobody, |o| Whose::Of(&o.1))
    }

    /// One more line found of it, `@` aside; `kept`: and shown.
    pub fn count(&mut self, k: usize, kept: bool) {
        if let Some(&(one, _)) = self.of.get(k) {
            self.list[one].n += 1;
        }
        self.hidden += !kept as usize;
    }

    /// Whether a mod (or the game, a datapack) of these is called just so (`squash`ed), by its name or namespace.
    pub fn knows(&self, word: &str) -> bool {
        self.of.iter().any(|o| o.1.called(word))
    }

    /// The ones `@word` means (in `list`).
    pub fn meant(&self, m: &ModWord) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        for (one, _) in self.of.iter().filter(|o| o.1.is(m)) {
            if !out.contains(one) {
                out.push(*one);
            }
        }
        out
    }

    /// The filters typed in `text`, each with the ones it means as the window names them: those something found would
    /// come from (if any), in the order offered. `@fa` while typed means a mod with nothing here as well, which says nothing.
    pub fn filters(&self, text: &str) -> Vec<Filter> {
        let mean = |word: String| {
            let mut meant = self.meant(&ModWord { exact: self.knows(&word), word });
            if meant.iter().any(|&k| self.list[k].n > 0) {
                meant.retain(|&k| self.list[k].n > 0);
            }
            self.in_order(&mut meant);
            meant
        };
        matching::mod_words(text).into_iter().map(|(at, not, word)| Filter { at, not, meant: mean(word) }).collect()
    }

    /// The ones `@` is offered as, `typed` the letters after it: those something found would come from, `in_order`.
    pub fn offered(&self, typed: &str) -> Vec<usize> {
        let mut out: Vec<usize> = self.meant(&ModWord { word: squash(typed), exact: false }).into_iter().filter(|&k| self.list[k].n > 0).collect();
        self.in_order(&mut out);
        out
    }

    /// The game first, then by how much would be found, then by name.
    fn in_order(&self, ks: &mut [usize]) {
        ks.sort_by(|&a, &b| {
            let (a, b) = (&self.list[a], &self.list[b]);
            b.game.cmp(&a.game).then(b.n.cmp(&a.n)).then_with(|| a.name.cmp(&b.name))
        });
    }

    /// The ones `text` keeps to (its `@`s), in the order typed.
    pub fn kept(&self, text: &str) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        for k in self.filters(text).into_iter().filter(|f| !f.not).flat_map(|f| f.meant) {
            if !out.contains(&k) {
                out.push(k);
            }
        }
        out
    }

    /// `text` keeping to `k` too: its `@word` at the end (and no `-@` keeping it out).
    pub fn keep(&self, text: &str, k: usize) -> String {
        let text = self.drop(text, k, true);
        format!("{text} @{}", self.list[k].word).trim_start().to_string()
    }

    /// `text` no longer keeping to `k`.
    pub fn unkeep(&self, text: &str, k: usize) -> String {
        self.drop(text, k, false)
    }

    /// `text` without the `@`s (`not`: the `-@`s) meaning `k`; one that meant others too is left as those of them that
    /// something found comes from.
    fn drop(&self, text: &str, k: usize, not: bool) -> String {
        let mut out = text.to_string();
        for f in self.filters(text).into_iter().rev().filter(|f| f.not == not && f.meant.contains(&k)) {
            let sign = if not { "-@" } else { "@" };
            let rest: Vec<String> = f.meant.iter().filter(|&&o| o != k && self.list[o].n > 0).map(|&o| format!("{sign}{}", self.list[o].word)).collect();
            out.replace_range(f.at, &rest.join(" "));
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matching::Ask;

    #[test]
    fn whom_things_come_from() {
        let mods: HashMap<String, String> = [("farmersdelight", "Farmer's Delight"), ("nova_structures", "Dungeons and Taverns"), ("create", "Create"), ("createdeco", "Create Deco")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let icons: HashMap<String, String> = [("farmersdelight".to_string(), "https://cdn.example/fd.png".to_string())].into();
        let mut o = Owners::new(&mods, &icons);
        assert_eq!(o.list[0].name, "Minecraft");
        let (pie, game, tavern, lost) = (o.of_id("farmersdelight:apple_pie"), o.of_id("minecraft:pumpkin_pie"), o.of_id("nova_structures:tavern"), o.of_id("lost_mod:thing"));
        assert_eq!(o.of_id("dirt"), game, "no namespace: the game's");
        let mut a = Ask::new("@farmersdelight");
        a.settle(|w| o.knows(w));
        let p = &a.parts()[0];
        assert!(p.lets(o.whose(pie)) && !p.lets(o.whose(game)));
        // A namespace of a mod called otherwise: by its namespace and by the mod's name.
        let mut a = Ask::new("@nova_structures @dungeons");
        a.settle(|w| o.knows(w));
        assert!(a.parts()[0].lets(o.whose(tavern)));
        // A mod no longer there: by its namespace, as its own.
        assert_eq!(o.list[o.meant(&ModWord { word: "lostmod".into(), exact: true })[0]].name, "lost_mod");
        assert!(matches!(o.whose(lost), Whose::Of(_)));
        // "@create" is Create alone; "@cre" both.
        let words = |o: &Owners, text: &str| {
            let mut a = Ask::new(text);
            a.settle(|w| o.knows(w));
            o.meant(&a.parts()[0].mods()[0]).into_iter().map(|k| o.list[k].name.clone()).collect::<Vec<_>>()
        };
        assert_eq!(words(&o, "@create"), ["Create"]);
        assert_eq!(words(&o, "@cre"), ["Create", "Create Deco"]);
        // A datapack by its name; counted.
        let pack = o.of_pack("Towers", "Датапак «Towers»");
        assert_eq!(words(&o, "@towers"), ["Датапак «Towers»"]);
        o.count(pie, true);
        o.count(pie, true);
        o.count(pack, false);
        assert_eq!((o.list[1].name.as_str(), o.list[1].n, o.list[1].icon.as_str()), ("Create", 0, ""));
        let fd = o.list.iter().find(|l| l.word == "farmersdelight").unwrap();
        assert_eq!((fd.n, fd.icon.as_str()), (2, "https://cdn.example/fd.png"));
        assert_eq!(o.hidden, 1);
    }

    #[test]
    fn a_namespace_several_mods_have() {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (fd, nat, trinkets, backpack, dnt) = (s(&["farmersdelight", "c", "trinkets"]), s(&["naturalist", "c"]), s(&["trinkets"]), s(&["travelersbackpack", "trinkets"]), s(&["nova_structures"]));
        let things = s(&["farmersdelight"]);
        let claim = |id, name: &str, content| Claim { id, name: name.to_string(), icon: format!("{name}.png"), content, things: &[] };
        let mods = [
            Claim { things: &things, ..claim("farmersdelight", "Farmer's Delight", &fd) },
            claim("naturalist", "Naturalist", &nat),
            claim("trinkets", "Trinkets", &trinkets),
            claim("travelersbackpack", "Traveler's Backpack", &backpack),
            claim("dungeons_and_taverns", "Dungeons and Taverns", &dnt),
        ];
        let (names, icons) = by_namespace(&mods);
        let name = |ns: &str| names.get(ns).map(String::as_str);
        assert_eq!(name("trinkets"), Some("Trinkets"), "the mod whose id it is, not the ones that bring its tags");
        assert_eq!(name("c"), None, "common tags: nobody's");
        assert_eq!((name("nova_structures"), name("farmersdelight")), (Some("Dungeons and Taverns"), Some("Farmer's Delight")));
        assert_eq!(icons.get("naturalist").map(String::as_str), Some("Naturalist.png"));
        // Structures of a series sharing a namespace: each by its mod.
        let mut o = Owners::new(&names, &icons);
        let (igloo, huts) = (o.of_mod("Epic Structures: Igloo", "epic"), o.of_mod("Epic Structures: Witch Huts", "epic"));
        assert_ne!(igloo, huts);
        assert_eq!(o.of_mod("Epic Structures: Igloo", "epic"), igloo);
        assert_eq!(o.of_mod("Dungeons and Taverns", "nova_structures"), o.of_id("nova_structures:tavern"));
    }

    #[test]
    fn ticked_and_unticked_by_the_words() {
        let mods: HashMap<String, String> = [("farmersdelight", "Farmer's Delight"), ("create", "Create"), ("createdeco", "Create Deco"), ("naturalist", "Naturalist")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let mut o = Owners::new(&mods, &HashMap::new());
        let name = |o: &Owners, ks: Vec<usize>| ks.into_iter().map(|k| o.list[k].name.clone()).collect::<Vec<_>>();
        for (id, n) in [("minecraft:pie", 1), ("farmersdelight:pie", 5), ("create:gear", 3), ("createdeco:brick", 3)] {
            let k = o.of_id(id);
            (0..n).for_each(|_| o.count(k, true));
        }
        assert_eq!(name(&o, o.offered("")), ["Minecraft", "Farmer's Delight", "Create", "Create Deco"], "the game first, then by how much; Naturalist has nothing");
        assert_eq!(name(&o, o.offered("cre")), ["Create", "Create Deco"]);
        let fd = o.kept("@farmersdelight")[0];
        let create = o.kept("@create")[0];
        assert_eq!(o.keep("пирог", fd), "пирог @farmersdelight");
        assert_eq!(o.keep("пирог -@farmersdelight", fd), "пирог @farmersdelight", "no longer kept out");
        assert_eq!(o.unkeep("пирог @farmersdelight -@minecraft", fd), "пирог -@minecraft");
        assert_eq!(o.unkeep("@cre шестерня", create), "@createdeco шестерня", "the other one @cre meant stays");
        assert_eq!(name(&o, o.kept("@fa @cre -@minecraft")), ["Farmer's Delight", "Create", "Create Deco"]);
        let f = o.filters("@nothing -@minecraft");
        assert!(f[0].meant.is_empty() && f[1].not && name(&o, f[1].meant.clone()) == ["Minecraft"]);
    }
}
