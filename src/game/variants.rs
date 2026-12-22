//! A project's versions for this game, as the versions window and «Поставить» show them: one number a line, a
//! re-upload of the same file once, and the files of one number side by side as its variants (Sildur's Vibrant
//! Shaders 2.02: Lite, Medium, High…; Day Counter 4: counted from 0 or from 1). A variant says itself only in the
//! version's name, so it is known by what the name has besides the project's name and the number.

use crate::game::model::Remote;

/// What a variant is called: its version's name without the project's name and the number ("Sildur's Vibrant
/// Shaders 2.02 Lite" → "Lite"); the file's name when nothing else is left.
pub fn label(v: &Remote, title: &str) -> String {
    let words = words(v, title);
    if words.is_empty() { v.file.rsplit_once('.').map_or(v.file.as_str(), |(n, _)| n).to_string() } else { words }
}

/// The same made plain, to find a variant again in a newer version: small letters, without the game's versions and
/// the words around them ("Count start from 0 - for Minecraft 26.1+" → "count start from 0"), and without its own
/// number where the name says only a part of it ("v3.1.0+beta3 ~ Fabric 26.3" of 3.1.0+beta3-fabric-26.3).
pub fn key(v: &Remote, title: &str) -> String {
    let (lower, number) = (words(v, title).to_lowercase(), v.version.to_lowercase());
    let plain = lower.split(|c: char| c.is_whitespace() || "()[]-|:,".contains(c)).filter(|w| !w.is_empty() && !game_version(w) && !own_number(w, &number) && !["for", "minecraft", "mc"].contains(w));
    plain.collect::<Vec<_>>().join(" ")
}

/// The versions by number, newest first as Modrinth sends them: the versions of each number (its variants), the
/// same variant twice (a re-upload) once.
pub fn numbers(list: &[Remote], title: &str) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (i, v) in list.iter().enumerate() {
        match out.iter_mut().find(|g| list[g[0]].version == v.version) {
            Some(g) if g.iter().any(|&j| key(&list[j], title) == key(v, title)) => {}
            Some(g) => g.push(i),
            None => out.push(vec![i]),
        }
    }
    out
}

/// The number «Поставить» takes (an index of `groups`): the newest of the updates offered (`offered`, by a
/// version's channel), else the newest of all (only betas for a new game).
pub fn advised(list: &[Remote], groups: &[Vec<usize>], offered: impl Fn(&str) -> bool) -> Option<usize> {
    groups.iter().position(|g| offered(&list[g[0]].channel)).or(if groups.is_empty() { None } else { Some(0) })
}

/// The version of a number that is the same variant as `have` (installed): None when that number has no such file.
pub fn same(list: &[Remote], group: &[usize], have: &Remote, title: &str) -> Option<usize> {
    let want = key(have, title);
    group.iter().copied().find(|&j| list[j].version_id == have.version_id || key(&list[j], title) == want)
}

/// The words of a name left once the project's name and the version's number are taken out, without the separators
/// around them and a lone "v" ("v2.02").
fn words(v: &Remote, title: &str) -> String {
    let name = cut(&cut(&v.name, title), &v.version);
    let w: Vec<&str> = name.split_whitespace().map(|w| w.trim_matches(|c: char| "-–|:,()[]".contains(c))).filter(|w| !w.is_empty() && !w.eq_ignore_ascii_case("v")).collect();
    w.join(" ")
}

/// `name` without the first `part` in it, whatever the letters' size.
fn cut(name: &str, part: &str) -> String {
    let (n, p) = (name.to_lowercase(), part.trim().to_lowercase());
    // Small letters of the same length (as almost every name has): the place found is the same in `name`. Letters
    // that grow and shrink by turns («ẞẞ x İİ») may keep the length and move the place, even into a letter: a name
    // from Modrinth is anyone's, and a cut there would close the program.
    match n.find(&p).filter(|_| !p.is_empty() && n.len() == name.len()) {
        Some(at) => match (name.get(..at), name.get(at + p.len()..)) {
            (Some(head), Some(tail)) => format!("{head} {tail}"),
            _ => name.to_string(),
        },
        None => name.to_string(),
    }
}

/// "v3.1.0+beta3", "beta3", "rc.1": a part of the version's `number`. A lone "0" or "16x" may be the variant itself.
fn own_number(w: &str, number: &str) -> bool {
    let w = w.strip_prefix('v').unwrap_or(w);
    let early = ["alpha", "beta", "rc", "pre"].iter().filter_map(|p| w.strip_prefix(p)).any(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.'));
    (early || w.contains('.') && w.starts_with(|c: char| c.is_ascii_digit())) && number.contains(w)
}

/// "26.1+", "1.21.4", "mc26.3": a game's version in a name.
fn game_version(w: &str) -> bool {
    let w = w.trim_start_matches("mc").trim_end_matches('+');
    w.contains('.') && w.chars().all(|c| c.is_ascii_digit() || c == '.' || c == 'x')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(id: &str, number: &str, name: &str, file: &str) -> Remote {
        Remote { version_id: id.into(), version: number.into(), name: name.into(), file: file.into(), channel: "release".into(), ..Default::default() }
    }

    /// A name whose letters grow and shrink in small letters by turns keeps its length but moves the place found,
    /// here into the middle of «ẞ»: the name is left whole, and nothing falls.
    #[test]
    fn odd_letters_in_a_name() {
        assert_eq!(cut("ẞẞ x İİ", "x"), "ẞẞ x İİ");
        assert_eq!(label(&v("a", "1.0", "ẞẞ x İİ 1.0", "a.zip"), "x"), "ẞẞ x İİ");
    }

    /// As Modrinth has them (19.11): Sildur's 2.02 in six files, Day Counter 4 counted from 0 and from 1, JEI
    /// uploaded twice under one number.
    #[test]
    fn variants_by_their_names() {
        let sildur = "Sildur's Vibrant Shaders";
        let list = [
            v("e", "2.02", "Sildur's Vibrant Shaders 2.02 Extreme", "Sildurs Vibrant Shaders v2.02 Extreme.zip"),
            v("h", "2.02", "Sildur's Vibrant Shaders 2.02 High", "Sildurs Vibrant Shaders v2.02 High.zip"),
            v("l", "2.02", "Sildur's Vibrant Shaders v2.02 Lite", "Sildurs Vibrant Shaders v2.02 Lite.zip"),
            v("l1", "2.01", "Sildur's Vibrant Shaders 2.01 Lite", "Sildurs Vibrant Shaders v2.01 Lite.zip"),
            v("e1", "2.01", "Sildur's Vibrant Shaders 2.01 Extreme", "Sildurs Vibrant Shaders v2.01 Extreme.zip"),
        ];
        assert_eq!(numbers(&list, sildur), [vec![0, 1, 2], vec![3, 4]]);
        assert_eq!(list.iter().map(|x| label(x, sildur)).collect::<Vec<_>>(), ["Extreme", "High", "Lite", "Lite", "Extreme"]);
        // The update of a Lite is the Lite of the newer number, not the Extreme Modrinth calls newest.
        assert_eq!(same(&list, &[0, 1, 2], &list[3], sildur), Some(2));
        assert_eq!(same(&list, &[0, 1], &list[3], sildur), None, "no Lite there: asked, not switched");

        let days = "Day Counter";
        let d = [v("a", "4", "Count start from 0 - for Minecraft 26.3", "dc0.zip"), v("b", "4", "Count start from 1 - for Minecraft 26.3", "dc1.zip"), v("c", "3", "Count start from 1 - for Minecraft 26.1+", "dc1-old.zip")];
        assert_eq!(key(&d[2], days), "count start from 1");
        assert_eq!(same(&d, &[0, 1], &d[2], days), Some(1), "from 1 stays from 1");

        // A re-upload: the same number and name once; a plain version's label is its file.
        let jei = [v("x", "31.15.0.77", "31.15.0.77", "jei-26.3-fabric-31.15.0.77.jar"), v("y", "31.15.0.77", "31.15.0.77", "jei-26.3-fabric-31.15.0.77.jar")];
        assert_eq!(numbers(&jei, "Just Enough Items"), [vec![0]]);
        assert_eq!(label(&jei[0], "Just Enough Items"), "jei-26.3-fabric-31.15.0.77");

        // Tectonic's own number in its name (21.12) is no variant; a pack's size is, in the number too.
        let key = |number: &str, name: &str| key(&v("t", number, name, "t.jar"), "Tectonic");
        for (number, name) in [("3.1.0+beta3-fabric-26.3", "v3.1.0+beta3 ~ Fabric 26.3"), ("3.1.0-beta3-fabric", "3.1.0 beta3 ~ Fabric 26.3")] {
            assert_eq!(key(number, name), key("3.0.32-fabric-26.3", "3.0.32 ~ Fabric 26.3"), "{name}");
        }
        assert_ne!(key("1.0-16x", "Pack 1.0 16x"), key("1.0-32x", "Pack 1.0 32x"));
        assert_ne!(key("10", "Count start from 0"), key("10", "Count start from 1"));

        // «Поставить» takes the newest of the updates offered, else the newest.
        let mut b = list.clone();
        b[0].channel = "beta".into();
        let groups = numbers(&b, sildur);
        assert_eq!(advised(&b, &groups, |c| c == "release"), Some(1));
        assert_eq!(advised(&b[..3], &numbers(&b[..3], sildur), |c| c == "alpha"), Some(0), "nothing offered: the newest");
    }
}
