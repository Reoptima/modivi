# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Coffre-fort funeste
# What opens it, beside the key's picture.
vault_view-key = S'ouvre avec une clé des épreuves
vault_view-key-ominous = S'ouvre avec une clé des épreuves funeste
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = S'ouvre avec : { $name }
vault_view-nobody = Personne ne l'a encore ouvert
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Déjà ouvert par toi
vault_view-not-mine = Pas encore ouvert par toi
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Ouvert par : { $names }
vault_view-also = Aussi ouvert par : { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } et { $n } { $n ->
        [one] autre
       *[other] autres
    }
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } { $n ->
        [one] joueur
       *[other] joueurs
    }
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = Le jeu ne retient que les { $n } derniers : ceux qui l'ont ouvert avant peuvent le rouvrir

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · ouverts par toi : { $n } sur { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · ouverts par toi : { $n }
