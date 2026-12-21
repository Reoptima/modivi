# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Złowieszczy skarbiec
# What opens it, beside the key's picture.
vault_view-key = Otwiera się kluczem próby
vault_view-key-ominous = Otwiera się złowieszczym kluczem próby
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = Otwiera się: { $name }
vault_view-nobody = Jeszcze nikt go nie otworzył
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Już otwarty przez ciebie
vault_view-not-mine = Jeszcze nie otwarty przez ciebie
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Otwarty przez: { $names }
vault_view-also = Otwarty też przez: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } i { $n } innych
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } { $n ->
        [one] gracz
        [few] gracze
       *[many] graczy
    }
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = Gra pamięta tylko ostatnich { $n }: kto otworzył go wcześniej, może otworzyć ponownie

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · otwarte przez ciebie: { $n } z { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · otwarte przez ciebie: { $n }
