# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = 这个世界还没有地形：还没有人在里面玩过。

## Players and marks
world_side-players = 玩家
world_side-player-seen = 最后一次在游戏里：{ $when }
world_side-more = 详情
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = 在地图上显示
world_side-player-things = 物品
    .tip = 玩家的穿戴、携带物品和末影箱里的东西
world_side-player-less = 收起
world_side-player-mode = { $mode ->
        [0] 生存模式
        [1] 创造模式
        [2] 冒险模式
        [3] 旁观模式
       *[other] 游戏模式未知
    }
world_side-player-played = 在这个世界：{ $time }
world_side-player-went = 移动距离：走路、游泳、骑乘和飞行共 { $km } 千米
world_side-player-mined = 挖掘方块：{ $n }，其中钻石矿石：{ $diamonds }
world_side-player-fights = 打败的生物：{ $kills }，死亡次数：{ $deaths }
world_side-player-level = 经验等级：{ $n }
world_side-marks = 标记

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = 玩家的痕迹
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = 打开过的箱子：{ $n } 个区块
    .text = 有人打开过的箱子和木桶。它们不算珍贵，但说明有玩家来过这里：游戏放的箱子都是关着的。勾选“{ world_trim-opened }”时，修剪会留下它们。

## The chunk clicked on the map
world_side-chunk = 区块 { $x }, { $z }
world_side-chunk-blocks = 方块从 { $x0 }, { $z0 } 到 { $x1 }, { $z1 }
world_side-chunk-none = 这里没有区块：游戏还没有生成它
world_side-chunk-later = 这个地方还在读取
world_side-chunk-spawners = 刷怪笼：{ $n }
world_side-chunk-opened = 打开过的箱子或木桶——玩家的痕迹
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = 按“{ $colors }”给地图上色
world_side-chunk-copy = 复制坐标
    .short = 复制
    .tip = 这个区块中间的坐标：x 和 z。可以粘贴到任何地方（{ $keys }）。
# $x, $z: the coordinates copied.
world_side-chunk-copied = 已复制：{ $x } { $z }

## Structures
world_side-structures = 结构

world_side-traders-chips = 选择一种职业：列出这些商人并在地图上显示
