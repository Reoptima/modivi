# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = 怪物可能生成的地方
    .tip = 游戏可以生成怪物的地方：合适的地面、两格高度，而且足够暗。亮度是世界上次保存时的样子。
spawn_view-always = 总是：白天也很暗
spawn_view-night = 只在夜晚和雷暴时
    .tip = 在地表，这几乎是全部地面。取消勾选后只剩洞穴和暗角。
spawn_view-nether = 这里放得下怪物
spawn_view-end = 这里可能生成末影人
spawn_view-nether-words = 在下界，亮度几乎没有影响。僵尸猪灵、恶魂、岩浆怪、猪灵和疣猪兽在熔岩和火把旁边也会生成。骷髅、凋灵骷髅和末影人只在方块亮度不超过 7 的地方生成。
spawn_view-unknown-dim = Modivi 不知道这个维度的规则：按主世界显示。
spawn_view-peaceful = 这个世界现在不会生成怪物：难度为和平。标出的是它们本会生成的地方。
spawn_view-off = 这个世界现在不会生成怪物：游戏规则如此设定。标出的是它们本会生成的地方。
spawn_view-old = 这是旧版游戏的世界：那时在较弱的方块光（不超过 7）下怪物也会生成。
spawn_view-saved-minutes = { $n ->
        [0] 亮度是世界刚刚保存时的样子
       *[other] 亮度是世界 { $n } 分钟前保存时的样子
    }
spawn_view-saved-hours = 亮度是世界 { $n } 小时前保存时的样子
spawn_view-saved-days = 亮度是世界 { $n } 天前保存时的样子
spawn_view-game-open = 游戏已打开：它每 5 分钟保存一次世界。
    .server = 服务器正在运行：它每 5 分钟保存一次世界。
spawn_view-unlit = 有 { $n } 个[区块](term-chunk)的亮度还没算出：那里什么也没标出。有人靠近时游戏会算出来。
spawn_view-why = [这里为什么没有标出](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = 怪物：总是
spawn_view-here-night = 怪物：只在夜晚
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = 放大地图即可看到这一层。
spawn_view-fair-cut = 在公平模式下，只有不使用剖面时才显示这一层：剖面会暴露玩家还没去过的洞穴。
