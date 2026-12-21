# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = 不吉な宝庫
# What opens it, beside the key's picture.
vault_view-key = 試練の鍵で開きます
vault_view-key-ominous = 不吉な試練の鍵で開きます
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = 開ける鍵: { $name }
vault_view-nobody = まだ誰も開けていません
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = もう開けています
vault_view-not-mine = まだ開けていません
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = 開けた人: { $names }
vault_view-also = ほかに開けた人: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } ほか { $n } 人
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } 人
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = ゲームが覚えているのは最後の { $n } 人だけです。それより前に開けた人は、もう一度開けられます

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · 開けた宝庫 { $n } / { $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · 開けた宝庫 { $n }
