# Texts of src/world/view3d/vault_view.rs: who opened a trial chambers' vault (the game keeps who got its reward).

## Over the 3D view, under the block's name
# Its name: the game calls both kinds the same, the ominous one is told apart.
vault_view-ominous = 불길한 금고
# What opens it, beside the key's picture.
vault_view-key = 시련의 열쇠로 열려요
vault_view-key-ominous = 불길한 시련의 열쇠로 열려요
# A mod's or a data pack's key; $name, the key's name.
vault_view-key-other = 여는 열쇠: { $name }
vault_view-nobody = 아직 아무도 열지 않았어요
# About the player Modivi takes for "you": the host of a world played alone, or the world's only player.
vault_view-mine = 이미 열었어요
vault_view-not-mine = 아직 열지 않았어요
# $names, the others who opened it (vault_view-and-more, vault_view-players, or names by commas).
vault_view-opened = 연 사람: { $names }
vault_view-also = 그 밖에 연 사람: { $names }
# $names, up to three names; $n, how many more (those whose names the game folder does not know too).
vault_view-and-more = { $names } 외 { $n }명
# Only players whose names the game folder does not know; $n, how many.
vault_view-players = { $n }명
# Grey, when the game keeps no more players for it; $n, how many it keeps (128).
vault_view-full = 게임은 마지막 { $n }명만 기억해요. 그보다 먼저 연 사람은 다시 열 수 있어요

## On the map, while finding lights the trial chambers
# $name, the structure's name; $n, how many of its vaults you opened; $all, how many there are.
vault_view-chamber = { $name } · 연 금고 { $n }/{ $all }
# In fair play, without how many there are.
vault_view-chamber-fair = { $name } · 연 금고 { $n }
