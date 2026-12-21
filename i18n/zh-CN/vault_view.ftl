# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = 不祥宝库
# What opens it, beside the key's picture.
vault_view-key = 用试炼钥匙打开
vault_view-key-ominous = 用不祥试炼钥匙打开
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = 用这个打开：{ $name }
vault_view-nobody = 还没有人打开过
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = 你已经打开过了
vault_view-not-mine = 你还没打开过
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = 打开过的人：{ $names }
vault_view-also = 其他打开过的人：{ $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } 和另外 { $n } 人
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n } 名玩家
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = 游戏只记得最近的 { $n } 人：更早打开过的人可以再打开一次

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · 你打开过 { $n }/{ $all } 个
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · 你打开过 { $n } 个
