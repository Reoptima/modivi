//! What is told of a trial chambers' vault (`world/vault.rs`): over the 3D view under the block's name, and beside a
//! chamber lit on the map.

use super::chest_view::Look;
use crate::world::Win;
use crate::world::stack::Stack;
use crate::world::vault::{self, OMINOUS_KEY, TRIAL_KEY, Told, Vault};
use eframe::egui::{self, RichText, Sense, vec2};

/// The key's picture beside its line.
const KEY: f32 = 18.0;

/// Its name over the plate, when it is not the game's: the game calls both kinds "Vault", the ominous one is told apart.
pub(super) fn title(v: &Vault) -> Option<String> {
    v.ominous.then(|| t!("vault_view-ominous"))
}

/// The key that opens it, for its picture (`chest::peek` makes it with the block's).
pub(super) fn key(v: &Vault) -> Stack {
    Stack { id: v.key.clone(), n: 1, ..Default::default() }
}

/// The lines under the block's name: what opens it, whether you opened it, who else did. In fair play only what the game
/// shows the player.
pub(super) fn lines(ui: &mut egui::Ui, w: &Win, v: &Vault, look: &Look) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(KEY, KEY), Sense::hover());
        super::chest_view::picture(ui.painter(), r, &key(v), look);
        ui.label(match v.key.as_str() {
            TRIAL_KEY => t!("vault_view-key"),
            OMINOUS_KEY => t!("vault_view-key-ominous"),
            other => t!("vault_view-key-other", name = crate::world::item_name(&w.words, other)),
        });
    });
    let t = vault::told(v, vault::me(&w.layer), |u| vault::name(&w.layer, u), w.fair.on);
    if t.nobody {
        ui.label(t!("vault_view-nobody"));
        return;
    }
    // No "you" (a server's world with several players): who is not guessed (`vault::me`).
    if let Some(mine) = t.mine {
        ui.label(if mine { RichText::new(t!("vault_view-mine")).color(*crate::ui::GREEN) } else { RichText::new(t!("vault_view-not-mine")) });
    }
    if let Some(names) = names(&t) {
        let line = if t.mine == Some(true) { t!("vault_view-also", names = names) } else { t!("vault_view-opened", names = names) };
        ui.add(egui::Label::new(line).wrap());
    }
    if t.full {
        ui.add(egui::Label::new(RichText::new(t!("vault_view-full", n = vault::MOST)).weak()).wrap());
    }
}

/// The others who opened it: "Kira, Tomas and 3 more", "3 players". None: nobody else.
fn names(t: &Told) -> Option<String> {
    match (t.others.is_empty(), t.more) {
        (true, 0) => None,
        (true, n) => Some(t!("vault_view-players", n = n)),
        (false, 0) => Some(t.others.join(", ")),
        (false, n) => Some(t!("vault_view-and-more", names = t.others.join(", "), n = n)),
    }
}

/// A chamber's name on the map, while finding lights the chambers: with how many of its vaults you opened, of how many
/// (in fair play not how many there are: that is found inside).
pub(in crate::world) fn chamber(name: &str, mine: usize, all: usize, fair: bool) -> String {
    if fair { t!("vault_view-chamber-fair", name = name, n = mine) } else { t!("vault_view-chamber", name = name, n = mine, all = all) }
}
