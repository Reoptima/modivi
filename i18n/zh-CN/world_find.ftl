# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = 查找：物品、生物、结构、x z
# Over the list while nothing is typed.
world_find-tip = 输入要找的东西或地点：120 −340
world_find-none = 什么也没找到
    .text = 换个词或地点试试：120 −340
world_find-reading = 世界还在读取中：之后会找到更多
# The first line when a place is typed.
world_find-go = 前往 x { $x }，z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name }（{ $n }）
# A biome and how many chunks of it there are.
world_find-biome = { $name }（{ $n } 个区块）
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = 方块
world_find-blocks-all = 整个世界
world_find-blocks-twin = 连同“{ $name }”一起找
world_find-blocks-tip = 在整个世界里找一种方块：Modivi 会读取游戏在这个维度已经生成的所有区块，并在地图上标出它在哪里。
world_find-blocks-more = 还有 { $n } 个：请输入更准确的词
world_find-blocks-fair = 公平模式下不在整个世界里找方块
    .tip = 公平模式只显示玩家自己能看到的东西。可以用地图上的“公平模式”按钮关掉它。

world_find-blocks-stop = { common-stop }
    .tip = 已找到的会留在地图上
world_find-blocks-tick = 选上，和别的一起找（{ $keys }）
world_find-blocks-hint = ——打勾（{ $keys }），就能一次找好几种
world_find-blocks-find = 找选中的（{ $n }）
    .tip = 在整个世界里找选中的方块：所有地方放进一个列表，从近到远
world_find-blocks-most = 一次最多找 { $n } 种
world_find-said-block = { $name }，{ $on ->
        [yes] 已打勾
       *[other] 未打勾
    }。已选：{ $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = 正在显示：{ $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] 最近的地方
        [place] 最近的地方
        [spawner] 最近的
       *[other] 最近的
    }
    .tip = { $player ->
        [yes] 离玩家最近
       *[other] 离地图中间最近
    }
world_find-back = 上一处
    .tip = { $player ->
        [yes] 离玩家稍近一点
       *[other] 稍近一点
    }
world_find-next = 下一处
    .tip = { $player ->
        [yes] 离玩家稍远一点
       *[other] 稍远一点
    }
world_find-at = { $k } / { $n }
world_find-said = { $what } — { $k } / { $n }
world_find-round = 这是最远的一处，回到最近的
    .back = 这是最近的一处，现在是最远的
world_find-off = 不再显示

## Structures: their sections by where they come from, their variants
world_find-source-game = 游戏的结构
# $name: a datapack's name (its folder or file).
world_find-source-pack = 数据包“{ $name }”
world_find-source-unknown = 找不到模组或数据包
    .tip = 这些结构是已不在游戏文件夹里的模组或数据包留在世界里的。
# On hovering a structure whose name is made from its id.
world_find-from-id = 模组没有给这个结构起名：名字取自它在文件里的名称。
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = 普通
world_find-variant-n = 变体 { $n }
world_find-variant-mountain = 山地
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] 夏季
        [winter] 冬季
        [autumn] 秋季
       *[spring] 春季
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners }（{ $n }）

## Structures beside the map
world_find-structures-tip = 点一下，就在地图上显示所有同类结构

world_find-things-reading = 正在读取世界里的箱子：{ $n }%
world_find-things-full = 这个世界的物品非常多：这里没有列全
world_find-sells = 出售：{ $name }
world_find-buys = 收购：{ $name }
world_find-from = { $many ->
        [one] { $n } 颗绿宝石
       *[other] { $n } 颗绿宝石起
    }
world_find-xyz = x { $x }，z { $z }，高度 { $y }
world_find-away = 距离 { $n } 格
world_find-spot-n = { $n } 个 · { $at }
world_find-spot-price = { $n } 颗绿宝石 · { $at }
world_find-then-mobs = 接下来是生物身上的，由近到远
world_find-more-places = 还有 { $n } 处
world_find-more-kinds = 另有 { $n } 项：请输入更具体的词
world_find-ahead = 提前查看
    .tip = 接下来的村民会卖什么：根据世界种子计算
world_find-ahead-line = { $work }，{ $level }，第 { $n } 个 · { $price }

world_find-hidden = 还有 { $n } 个 — 在其他模组里
world_find-show-all = 全部显示
world_find-at-tip = 输入 @ 和模组名，只在这个模组里找
world_find-funnel = { suggest-title }
world_find-funnel-of = 只在一个模组里找：{ $name }
world_find-ticks = 只在模组里找
    .text = 数字：在这个模组里能找到多少
world_find-only-mods = 只要这个模组：
world_find-without-mods = 不要这个模组：
world_find-unfilter = 去掉筛选
world_find-unfilter-one = 去掉筛选：{ $name }
world_find-no-mod = 这个世界里没有“{ $name }”模组
world_find-mod-empty = 这个世界里没有来自“{ $name }”模组的东西
