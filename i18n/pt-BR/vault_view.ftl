# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Cofre sinistro
# What opens it, beside the key's picture.
vault_view-key = Abre com uma chave do desafio
vault_view-key-ominous = Abre com uma chave do desafio sinistra
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = Abre com: { $name }
vault_view-nobody = Ninguém abriu ainda
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Já aberto por você
vault_view-not-mine = Ainda não aberto por você
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Aberto por: { $names }
vault_view-also = Também aberto por: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } e mais { $n }
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } { $n ->
        [one] jogador
       *[other] jogadores
    }
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = O jogo só lembra dos últimos { $n }: quem abriu antes pode abrir de novo

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · abertos por você: { $n } de { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · abertos por você: { $n }
