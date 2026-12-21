# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Зловещее хранилище
# What opens it, beside the key's picture.
vault_view-key = Открывается ключом испытаний
vault_view-key-ominous = Открывается зловещим ключом
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = Открывается: { $name }
vault_view-nobody = Ещё никем не открыто
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Уже открыто тобой
vault_view-not-mine = Тобой ещё не открыто
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Открыли: { $names }
vault_view-also = Ещё открыли: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } и ещё { $n }
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } { $n ->
        [one] игрок
        [few] игрока
       *[many] игроков
    }
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = Игра помнит только { $n } последних: тем, кто был раньше, оно откроется снова

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · тобой открыто { $n } из { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · тобой открыто { $n }
