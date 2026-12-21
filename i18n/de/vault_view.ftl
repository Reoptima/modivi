# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Unheilvoller Tresor
# What opens it, beside the key's picture.
vault_view-key = Öffnet sich mit einem Prüfungsschlüssel
vault_view-key-ominous = Öffnet sich mit einem unheilvollen Prüfungsschlüssel
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = Öffnet sich mit: { $name }
vault_view-nobody = Noch von niemandem geöffnet
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Schon von dir geöffnet
vault_view-not-mine = Von dir noch nicht geöffnet
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Geöffnet von: { $names }
vault_view-also = Auch geöffnet von: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } und { $n } weitere
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } Spieler
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = Das Spiel merkt sich nur die letzten { $n }: Wer ihn früher geöffnet hat, kann ihn wieder öffnen

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · von dir geöffnet: { $n } von { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · von dir geöffnet: { $n }
