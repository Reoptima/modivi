# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Ominous Vault
# What opens it, beside the key's picture.
vault_view-key = Opens with a Trial Key
vault_view-key-ominous = Opens with an Ominous Trial Key
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = Opens with: { $name }
vault_view-nobody = Nobody has opened it yet
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Already opened by you
vault_view-not-mine = Not opened by you yet
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Opened by: { $names }
vault_view-also = Also opened by: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } and { $n } more
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } { $n ->
        [one] player
       *[other] players
    }
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = The game remembers only the last { $n }: those who opened it earlier can open it again

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · opened by you: { $n } of { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · opened by you: { $n }
