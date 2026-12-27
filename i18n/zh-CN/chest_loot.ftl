# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = 看看里面有什么
    .tip = Modivi 会用与游戏打开它时相同的方式算出战利品。
chest_loot-fair = 公平模式下，Modivi 不会告诉你没打开过的容器里有什么。可以用地图上的“公平模式”按钮关掉公平模式。
# Suspicious sand or gravel.
chest_loot-unbrushed = 还没有人挖过它。

## What the game will put there
chest_loot-sealed = 还没打开过。打开时，里面会是这些。
chest_loot-brushed = 用刷子挖开会掉出：
chest_loot-hover = 打开时里面会有：
# Under a thing the game will put there.
chest_loot-coming = 打开时会出现在这里。
# What a screen reader says of it: $what, the thing.
chest_loot-will = 将会有：{ $what }
chest_loot-nothing = 打开时里面会是空的。
# The title's tip: $id, a loot table's name.
chest_loot-table = 战利品表：{ $id }
chest_loot-anyone = 谁打开都一样：玩家、漏斗还是爆炸。

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = 按没有幸运计算。如果打开的人有“幸运”效果，结果会不同。
chest_loot-code = 模组 { $mods } 可能会在这里加入自己的物品：这里没有显示它们，那样其余物品会落到别的格子里。
chest_loot-code-any = 可能不同：{ $mods } 用代码改变战利品，但改哪些容器从文件里看不出来。
chest_loot-rule = 可能不同：表里有 Modivi 不认识的模组 { $mods } 的规则。
# $tables, loot tables' names, $n of them.
chest_loot-old = 战利品表 { $tables } 是为旧版本写的：游戏会跳过其中一部分规则，Modivi 也同样计算。
chest_loot-items = 可能不同：模组物品会得到哪些附魔，取决于它的属性，而文件里没有这些。
chest_loot-map = 地图通向哪里，由游戏在打开时决定。找不到合适的地方，就不会有地图。
chest_loot-biome = 可能不同：表要看生物群系，而这个地方的生物群系读不出来。
chest_loot-opener = 可能不同：会掉出什么取决于谁来打开。
chest_loot-world = 可能不同：会掉出什么取决于打开那一刻的世界：天气、时间、结构。
chest_loot-odd = 可能不同：表里有一条规则，Modivi 的算法与游戏不同。
chest_loot-lost = 还有 { $n } 件放不下：游戏不会把它们放进去。
chest_loot-loose = 游戏会怎样把这些放进格子里，事先无法知道：模组容器有自己的格子数。

## What is not known
chest_loot-seed = 里面有什么事先无法知道：游戏会在打开时选出来。
chest_loot-seed-brushed = 里面有什么事先无法知道：游戏会在挖开时选出来。
chest_loot-version = 对于 Minecraft { $version }，Modivi 还不能事先算出战利品。
# $id, a loot table's name.
chest_loot-missing = 游戏和模组里都没有战利品表 { $id }：它很可能会是空的。
chest_loot-broken = Modivi 读不了战利品表 { $id }：里面有什么，这里无法知道。
# $list, things' names.
chest_loot-could = 可能会有：{ $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = 还有 { $n } 个没打开过的容器：看看里面有什么
# While what they hold is drawn.
chest_loot-find-drawing = 正在算出 { $n } 个没打开过的容器里有什么……
# A place of what was found; $name, the container.
chest_loot-place = { $name }（还没打开过）
chest_loot-place-brushed = 可疑的沙子或沙砾（还没挖过）
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = 可能不一样
