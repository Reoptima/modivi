# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = Uğursuz Kasa
# What opens it, beside the key's picture.
vault_view-key = Deneme anahtarıyla açılır
vault_view-key-ominous = Uğursuz deneme anahtarıyla açılır
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = Şununla açılır: { $name }
vault_view-nobody = Henüz kimse açmadı
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = Bunu zaten açtın
vault_view-not-mine = Bunu henüz açmadın
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = Açanlar: { $names }
vault_view-also = Ayrıca açanlar: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } ve { $n } kişi daha
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } oyuncu
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = Oyun yalnızca son { $n } kişiyi hatırlar: daha önce açanlar onu yeniden açabilir

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · açtıkların: { $n }/{ $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · açtıkların: { $n }
