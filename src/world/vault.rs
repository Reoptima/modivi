//! The trial chambers' vaults (`minecraft:vault`): which key opens one, and who has opened it. The game keeps who got its
//! reward (`server_data.rewarded_players`: UUIDs as four numbers, in the order they opened it, the last 128:
//! `VaultServerData`, 26.3) and gives none of them a second; it lights up only for a player not among them, so the player
//! sees their own opened one dark. Told over the 3D view (`view3d::vault_view`) and beside the chambers lit on the map,
//! counted from what the census read.

use super::marks::Layer;
use super::nbt::Tag;

/// No more players a vault keeps (`VaultServerData.MAX_REWARD_PLAYERS`): a new one makes it forget the earliest.
pub const MOST: usize = 128;

/// No more are read of a broken or a mod's list: what a vault is told by needs no more.
const READ: usize = 4 * MOST;

/// No more names on a line: the rest are counted.
const NAMED: usize = 3;

pub const TRIAL_KEY: &str = "minecraft:trial_key";
pub const OMINOUS_KEY: &str = "minecraft:ominous_trial_key";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vault {
    pub key: String, // what opens it (`config.key_item`)
    pub ominous: bool,
    pub opened: Vec<[i32; 4]>, // who got its reward, the earliest first
}

/// A vault from its block entity and its block's state ("ominous=true,…"); None: not a vault.
pub fn read(e: &Tag, state: &str) -> Option<Vault> {
    (e.get("id")?.text()? == "minecraft:vault").then_some(())?;
    let key = e.get("config").and_then(|c| c.get("key_item")?.get("id")?.text()).map_or_else(|| TRIAL_KEY.to_string(), |k| k.into_owned());
    let ominous = state.split(',').any(|kv| kv == "ominous=true") || key == OMINOUS_KEY;
    Some(Vault { key, ominous, opened: opened(e) })
}

/// Who got a vault's reward, the earliest first.
pub fn opened(e: &Tag) -> Vec<[i32; 4]> {
    let list = e.get("server_data").and_then(|s| s.get("rewarded_players")).map_or(&[][..], Tag::items);
    list.iter().take(READ).filter_map(|u| u.ints()?.try_into().ok()).collect()
}

/// A UUID as the game folder's files name it: "0f1e2d3c-…".
pub fn text([a, b, c, d]: [i32; 4]) -> String {
    let h = format!("{:08x}{:08x}{:08x}{:08x}", a as u32, b as u32, c as u32, d as u32);
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

/// The player Modivi takes for "you": the host of a world played alone (or opened to the network: `level.dat`), else
/// the world's only player. None: a server's world, or several, none of them the host: "you" is not guessed, for told
/// of another it would be wrong.
pub fn me(layer: &Layer) -> Option<[i32; 4]> {
    let only = || (layer.players.len() == 1 && !layer.server).then(|| layer.players[0].uuid.as_str());
    super::trade::uuid(layer.host.as_deref().or_else(only)?)
}

/// A player's name as the game folder knows it (`usercache.json`); None: it has not seen them.
pub fn name(layer: &Layer, u: [i32; 4]) -> Option<String> {
    let id = text(u);
    layer.names.iter().find(|(k, n)| k.eq_ignore_ascii_case(&id) && !n.is_empty()).map(|(_, n)| n.clone())
}

/// What is told of a vault.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    pub mine: Option<bool>, // whether "you" (`me`) opened it; None: no "you"
    pub nobody: bool,       // nobody has opened it
    pub others: Vec<String>, // the names of others who opened it, the latest first
    pub more: usize,         // and so many more: past `NAMED`, and those the game folder has no name for
    pub full: bool,          // it keeps no more: the earliest may open it again
}

/// What to tell of `v`, with `name` for the players' names. In fair play (`fair`) only what the game shows the player:
/// whether they opened it.
pub fn told(v: &Vault, me: Option<[i32; 4]>, name: impl Fn([i32; 4]) -> Option<String>, fair: bool) -> Told {
    let mine = me.map(|m| v.opened.contains(&m));
    if fair {
        return Told { mine, ..Default::default() };
    }
    let others: Vec<[i32; 4]> = v.opened.iter().rev().filter(|u| Some(**u) != me).copied().collect();
    let names: Vec<String> = others.iter().filter_map(|u| name(*u)).take(NAMED).collect();
    let more = others.len() - names.len();
    Told { mine, nobody: v.opened.is_empty(), others: names, more, full: v.opened.len() >= MOST }
}

/// A vault where the census found it: what the chambers' counts need.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub at: [i32; 3],
    pub opened: Box<[[i32; 4]]>,
}

/// Of the vaults `all`, those in the box `bb` (x0, z0, x1, z1, y0, y1, as `chunk::starts` gives a structure's):
/// how many `me` opened, and how many there are.
pub fn count<'a>(all: impl Iterator<Item = &'a Seen>, bb: &[i32; 6], me: [i32; 4]) -> (usize, usize) {
    let inside = |[x, y, z]: [i32; 3]| (bb[0]..=bb[2]).contains(&x) && (bb[1]..=bb[3]).contains(&z) && (bb[4]..=bb[5]).contains(&y);
    let (mut mine, mut n) = (0, 0);
    for v in all.filter(|v| inside(v.at)) {
        n += 1;
        mine += usize::from(v.opened.contains(&me));
    }
    (mine, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::marks::Player;
    use crate::world::nbt::write::V;

    const HOST: [i32; 4] = [0x0f1e2d3c, -1, 7, 0x1234];
    const KIRA: [i32; 4] = [1, 2, 3, 4];
    const TOMAS: [i32; 4] = [5, 6, 7, 8];
    const LENA: [i32; 4] = [9, 10, 11, 12];
    const NAMELESS: [i32; 4] = [13, 14, 15, 16];

    fn vault(key: &'static str, players: &[[i32; 4]]) -> Vec<u8> {
        let list = V::List(11, players.iter().map(|p| V::Ints(p.to_vec())).collect());
        let server = if players.is_empty() { vec![] } else { vec![("rewarded_players", list)] };
        let config = V::C(vec![("key_item", V::C(vec![("id", V::S(key)), ("count", V::I(1))]))]);
        crate::world::nbt::write::file(V::C(vec![("id", V::S("minecraft:vault")), ("config", config), ("server_data", V::C(server)), ("x", V::I(1))]))
    }

    fn layer(host: Option<[i32; 4]>, players: &[[i32; 4]]) -> Layer {
        let names = [(HOST, "Me"), (KIRA, "Kira"), (TOMAS, "Tomas"), (LENA, "Lena")].iter().map(|(u, n)| (text(*u).to_uppercase(), n.to_string())).collect();
        let players = players.iter().map(|u| Player { uuid: text(*u), ..Default::default() }).collect();
        Layer { host: host.map(text), names, players, ..Default::default() }
    }

    /// Who opened a vault, as the game keeps them (four numbers each, the earliest first), and which key opens it; an
    /// ominous one by its block's state or by its key; one nobody opened keeps no list.
    #[test]
    fn read_from_the_world() {
        let b = vault(TRIAL_KEY, &[KIRA, HOST]);
        let v = read(&crate::world::nbt::read(&b).unwrap(), "facing=east,ominous=false,vault_state=inactive").unwrap();
        assert_eq!(v, Vault { key: TRIAL_KEY.into(), ominous: false, opened: vec![KIRA, HOST] });
        let b = vault(OMINOUS_KEY, &[]);
        let v = read(&crate::world::nbt::read(&b).unwrap(), "").unwrap();
        assert!(v.ominous && v.opened.is_empty());
        let b = vault(TRIAL_KEY, &[]);
        assert!(read(&crate::world::nbt::read(&b).unwrap(), "ominous=true").unwrap().ominous);
        let chest = crate::world::nbt::write::file(V::C(vec![("id", V::S("minecraft:chest"))]));
        assert_eq!(read(&crate::world::nbt::read(&chest).unwrap(), ""), None);
        assert_eq!(text(HOST), "0f1e2d3c-ffff-ffff-0000-000700001234");
        assert_eq!(crate::world::trade::uuid(&text(HOST)), Some(HOST), "read back as the files name it");
    }

    /// "You" is the host of a world played alone, else its only player; on a server's world with several, nobody.
    #[test]
    fn who_is_you() {
        assert_eq!(me(&layer(Some(HOST), &[KIRA, HOST])), Some(HOST));
        assert_eq!(me(&layer(None, &[KIRA])), Some(KIRA));
        assert_eq!(me(&layer(None, &[KIRA, TOMAS])), None);
        assert_eq!(name(&layer(None, &[]), KIRA).as_deref(), Some("Kira"), "names are found whatever their letters' case");
        assert_eq!(name(&layer(None, &[]), NAMELESS), None);
    }

    /// Nobody; you; others by name, the latest first, the nameless counted; fair play only about you; a full list.
    #[test]
    fn what_is_told() {
        let l = layer(Some(HOST), &[HOST]);
        let tell = |opened: Vec<[i32; 4]>, me: Option<[i32; 4]>, fair: bool| told(&Vault { opened, ..Default::default() }, me, |u| name(&l, u), fair);
        assert_eq!(tell(vec![], Some(HOST), false), Told { mine: Some(false), nobody: true, ..Default::default() });
        assert_eq!(tell(vec![HOST], Some(HOST), false), Told { mine: Some(true), ..Default::default() });
        let all = vec![KIRA, NAMELESS, HOST, TOMAS, LENA];
        assert_eq!(tell(all.clone(), Some(HOST), false), Told { mine: Some(true), others: vec!["Lena".into(), "Tomas".into(), "Kira".into()], more: 1, ..Default::default() });
        assert_eq!(tell(vec![KIRA, TOMAS], Some(HOST), false), Told { mine: Some(false), others: vec!["Tomas".into(), "Kira".into()], ..Default::default() });
        assert_eq!(tell(all.clone(), None, false).others.len() + tell(all.clone(), None, false).more, 5, "no you: all of them are others");
        assert_eq!(tell(all.clone(), Some(HOST), true), Told { mine: Some(true), ..Default::default() }, "fair play: only you");
        assert_eq!(tell(vec![], Some(HOST), true), Told { mine: Some(false), ..Default::default() }, "fair play: not that nobody did");
        assert_eq!(tell(all, None, true), Told::default());
        let many: Vec<[i32; 4]> = (0..MOST as i32).map(|k| [k, 0, 0, 1]).collect();
        assert!(!tell(many[..MOST - 1].to_vec(), Some(HOST), false).full);
        let t = tell(many, Some(HOST), false);
        assert!(t.full && t.mine == Some(false) && t.more == MOST, "{t:?}");
    }

    /// The vaults in a structure's box: how many you opened of how many.
    #[test]
    fn counted_in_a_chamber() {
        let at = |x, y, z, opened: &[[i32; 4]]| Seen { at: [x, y, z], opened: opened.into() };
        let all = [at(0, -20, 0, &[HOST]), at(10, -30, 5, &[KIRA]), at(20, -20, 20, &[]), at(21, -20, 0, &[HOST]), at(5, 40, 5, &[HOST])];
        assert_eq!(count(all.iter(), &[0, 0, 20, 20, -40, -10], HOST), (1, 3));
        assert_eq!(count(all.iter(), &[0, 0, 20, 20, -40, -10], KIRA), (1, 3));
        assert_eq!(count(all.iter(), &[100, 100, 120, 120, -40, -10], HOST), (0, 0));
    }
}
