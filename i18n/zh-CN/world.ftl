# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = 正在读取世界……
world-reading-n = 正在读取世界：{ $done } / { $all }
world-head-land = 世界的地形占用 { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = 服务器的世界，仅供查看。地形占用 { $size }
world-open-folder = 打开世界文件夹
world-tab-map = 地图
# The tab's tip in a server's world.
world-map-about = 世界地图，可从上方或以 3D 查看：结构、玩家、他们的床和出生点。
world-tab-advancements = 进度
world-advancements-about = 这个世界里已经达成的和还没达成的：包括游戏本身和模组，每位玩家都能看。
world-tab-trim = 修剪
world-tab-copies = 副本
world-copies-about = 有了副本，就能把世界恢复成当时的样子。在游戏里或用备份模组做的副本也会显示在这里。
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = 主世界
world-dim-nether = 下界
world-dim-end = 末地

## The map's side: colours and height
world-legend-today = 今天

## Players and marks
world-player-unknown = 没有名字的玩家
world-mark-player = { $name }
world-mark-respawn = 床或重生锚：{ $name }
world-mark-death = 最后一次死亡：{ $name }
world-mark-spawn = 世界出生点
world-mark-waypoint = 路径点“{ $name }”
world-mark-xaero-death = Xaero 路径点：死亡地点

## What does not appear in a world by itself
world-finds = 珍贵的东西
    .text = 世界里永远不会自己出现的东西。游戏自己放在结构里的箱子和方块不算在内：它们会重新出现。修剪不会动这些地方。
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = 信标
    .line = 信标
world-find-diamond = 钻石块
    .line = 钻石块
world-find-netherite = 下界合金块
    .line = 下界合金块
world-find-shulker = 潜影盒
    .line = 潜影盒
world-find-items = 装着东西的箱子或木桶
    .line = 装着东西的箱子或木桶
world-find-portal = 下界传送门
    .line = 下界传送门
world-find-opened = 打开过的箱子或木桶
    .line = 打开过的箱子或木桶

## Under the pointer
world-here-nobody = 这里没有玩家来过
world-here-time = 玩家在这里待了 { $time }
world-here-unreadable = 这个区块读取失败：不会动它
world-here-saved = 最后一次：{ $when }
world-here-size = 这个区块占 { $size }
world-here-size-big = 这个区块超过 1 MB：它存放在单独的 .mcc 文件里
world-here-edge = 没做完的区块：游戏只是开始生成它
world-minutes = { $n } 分钟
world-hours = { $n } 小时

## Structures
world-structure = { $kind ->
        [village] 村庄
        [mineshaft] 废弃矿井
        [stronghold] 要塞
        [fortress] 下界要塞
        [bastion] 堡垒遗迹
        [end_city] 末地城
        [mansion] 林地府邸
        [monument] 海底神殿
        [temple] 神殿
        [hut] 沼泽小屋
        [igloo] 雪屋
        [shipwreck] 沉船
        [ruins] 海底废墟
        [trail_ruins] 古迹废墟
        [outpost] 掠夺者前哨站
        [ancient_city] 远古城市
        [trial_chambers] 试炼密室
        [portal] 废弃传送门
        [treasure] 埋藏的宝藏
        [fossil] 下界化石
        [camp] 废弃营地
       *[other] 结构
    }
world-structure-mod = { $name }（{ $mod_name }）
