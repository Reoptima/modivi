# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Bóveda ominosa
# What opens it, beside the key's picture.
vault_view-key = Se abre con una llave de desafío
vault_view-key-ominous = Se abre con una llave de desafío ominosa
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = Se abre con: { $name }
vault_view-nobody = Nadie la ha abierto aún
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Ya abierta por ti
vault_view-not-mine = Aún no abierta por ti
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Abierta por: { $names }
vault_view-also = También abierta por: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } y { $n } más
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } { $n ->
        [one] jugador
       *[other] jugadores
    }
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = El juego solo recuerda a los últimos { $n }: quienes la abrieron antes pueden abrirla de nuevo

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · abiertas por ti: { $n } de { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · abiertas por ti: { $n }
