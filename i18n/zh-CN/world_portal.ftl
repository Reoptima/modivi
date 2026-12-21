# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = 传送门
    .tip = 通往下界和返回的传送门。右边的数字是传送门的数量。在地图上点一下传送门，就能看到它通向哪里。

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] 通往下界的传送门
        [overworld] 通往主世界的传送门
       *[other] 下界传送门
    }
world_portal-looking = 正在查看传送门通向哪里……
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] 下界那一头：x { $x }，z { $z } 附近
       *[overworld] 主世界那一头：x { $x }，z { $z } 附近
    }
# $x, $z: the portal the game takes there.
world_portal-found = 那里已经有一个传送门：x { $x }，z { $z }，游戏会把你带到那里
world_portal-none = 附近没有传送门：游戏会新建一个
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] 还没有人去过下界。走进这个传送门时，游戏会在 x { $x }，z { $z } 附近建造另一头
       *[overworld] 还没有人去过主世界。走进这个传送门时，游戏会在 x { $x }，z { $z } 附近建造另一头
    }
world_portal-show = 显示
    .tip = { $to ->
        [nether] 在这个位置打开下界
       *[overworld] 在这个位置打开主世界
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] 在下界，这个地方在 x { $x }，z { $z } 附近
       *[overworld] 在主世界，这个地方在 x { $x }，z { $z } 附近
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] 主世界的传送门通到这里
       *[nether] 下界的传送门通到这里
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = 游戏在这里寻找传送门：每个方向 { $n } 格
world_portal-taken = 游戏会把你带到这个传送门

## More of a portal in a chunk's card
world_portal-gone = 这里已经没有传送门了：它在 Modivi 读取地图之后被拆掉了。
world_portal-one = x { $x }，y { $y }，z { $z } 处的传送门
world_portal-unseen = 游戏看不到这个传送门：世界的记录里没有它。用程序编辑过世界后会出现这种情况。把它熄灭再重新点燃，游戏就能看到了。
world_portal-either = 那里有两个一样近的传送门：游戏会选其中任意一个
world_portal-depends = 取决于你站在传送门的哪个位置：
world_portal-way = { $end ->
        [west] 西端：
        [east] 东端：
        [north] 北端：
        [south] 南端：
       *[some] 某一部分：
    }{ $what ->
        [place] 通往该位置的传送门
        [own] 通往你的新传送门
        [portal] 通往 x { $x }，y { $y }，z { $z } 处的传送门
        [either] 通往 x { $x }，y { $y }，z { $z } 等两个一样近的传送门之一
       *[new] 游戏会在 x { $x }，z { $z } 新建一个
    }
world_portal-mine = 准备拆掉
world_portal-mine-place = 你的传送门
world_portal-mine-new = 你的新传送门

## «Где строить портал», the planner
world_portal-plan = 传送门建在哪里
    .tip = 告诉你在哪里建传送门，才能去和回都成一对
world_portal-plan-off = 下界传送门只连接主世界和下界：末地和模组的维度 Modivi 不计算
world_portal-done = 完成
    .tip = 关闭“{ world_portal-plan }”（Esc）
world_portal-at = { $side ->
        [nether] 下界的传送门
       *[overworld] 主世界的传送门
    }
world_portal-field = { $of ->
        [own] 你的新传送门，{ $k }
       *[place] 位置，{ $k }
    }
world_portal-field-y = 站在传送门里时脚的高度（门洞最下面一排），和 F3 界面的 Y 一样
world_portal-copy = 复制
world_portal-copied = 已复制
world_portal-copy-named = { $button }：x { $x }，y { $y }，z { $z }
world_portal-pick = 或者选一个传送门
world_portal-pick-row = x { $x }，z { $z }：{ $n } 格
world_portal-ready = 现有传送门 { $w } × { $h }，沿 { $axis } 方向
world_portal-road = { $side ->
        [nether] { $from ->
            [player] 从玩家出发：在下界走 { $nether } 格；在主世界相当于 { $walk } 格
           *[spawn] 从出生点出发：在下界走 { $nether } 格；在主世界相当于 { $walk } 格
        }
       *[overworld] { $from ->
            [player] 从玩家出发：步行 { $walk } 格，或经下界约 { $nether } 格
           *[spawn] 从出生点出发：步行 { $walk } 格，或经下界约 { $nether } 格
        }
    }
world_portal-there-side = { $side ->
        [nether] 在下界
       *[overworld] 在主世界
    }
world_portal-build = 在这里建传送门：x { $x }，y { $y }，z { $z }
world_portal-square = [游戏寻找的范围](term-portal-search)：以这个点为中心的 { $n } × { $n } 正方形，任何高度
world_portal-empty = 这里没有传送门：游戏会在这个点旁边新建一个
world_portal-row = x { $x }，y { $y }，z { $z } 处的传送门：离{ $to ->
        [place] 位置
       *[point] 这个点
    } { $n } 格{ $taken ->
        [yes] ，游戏会选它
       *[no] {""}
    }
world_portal-break = 准备拆掉
    .tip = 当作这个传送门不存在来计算，并告诉你怎么拆掉它
world_portal-own = 我在这里自己建
    .tip = 在这个点把一个 4 × 5 框架里的 2 × 3 新传送门加入计划。可以用输入框或“{ world_portal-own-elsewhere }”来移动它。
world_portal-along = 沿 { $axis } 方向
world_portal-floor-fair = 那里还没人去过：在公平游戏中，Modivi 不显示那里是什么地面
world_portal-floor-here = 站在地面上：Y { $y }
world_portal-floor = 附近的地面：Y { $y }，比这个点{ $way ->
        [higher] 高
       *[lower] 低
    } { $n } 格
world_portal-floor-set = 放到地面上
world_portal-floor-none = 这个点附近没有地面
world_portal-lava = 这个位置下面有岩浆
world_portal-show-there = { $side ->
        [nether] 在下界中查看
       *[overworld] 在主世界中查看
    }
world_portal-show-place = 查看位置
world_portal-failed = 读取世界失败：稍后再试
world_portal-to-there = 去程：{ $what ->
        [place] 通往该位置的传送门
        [own] 通往你的新传送门
        [portal] 通往 x { $x }，y { $y }，z { $z } 处的传送门
        [either] 通往 x { $x }，y { $y }，z { $z } 等两个一样近的传送门之一
       *[new] 游戏会在 x { $x }，z { $z } 新建一个
    }
world_portal-to-there-depends = 去程：取决于你站在传送门的哪个位置
world_portal-back-from = 从 x { $x }，y { $y }，z { $z } 处的传送门：
world_portal-back = 回程：{ $what ->
        [place] 回到这里，这一对是匹配的
        [own] 通往你的新传送门：这是[单向传送门](term-portal-one-way)
        [portal] 通往 x { $x }，y { $y }，z { $z } 处的传送门：这是[单向传送门](term-portal-one-way)
        [either] 通往 x { $x }，y { $y }，z { $z } 等两个一样近的传送门之一：可能是[单向传送门](term-portal-one-way)
       *[new] 游戏会在 x { $x }，z { $z } 新建一个：这是[单向传送门](term-portal-one-way)
    }
world_portal-back-depends = 回程：取决于你站在传送门的哪个位置
world_portal-pair-ok = 这一对是匹配的
world_portal-fix-build = 要让这一对匹配，请把你的传送门正好建在 x { $x }，y { $y }，z { $z }
world_portal-fix-break = 要让这一对匹配，请拆掉{ $side ->
        [nether] 下界
       *[overworld] 主世界
    } x { $x }，y { $y }，z { $z } 处的传送门
world_portal-fix-none = 一步做不成一对：换个位置试试，或者拆掉附近的传送门
world_portal-changes = 还会改变的：
world_portal-change = { $side ->
        [nether] 下界
       *[overworld] 主世界
    } x { $x }，z { $z } 处的传送门将通往{ $will ->
        [place] 该位置的传送门
        [own] 你的新传送门
        [portal] x { $wx }，z { $wz } 处的传送门
        [new] 游戏新建的传送门
       *[some] 不同的地方，取决于你站在哪里
    }，而不是{ $was ->
        [place] 该位置的传送门
        [own] 你的新传送门
        [portal] x { $ox }，z { $oz } 处的传送门
        [new] 游戏本会新建的传送门
       *[some] 不同的地方
    }
world_portal-note = 拆掉{ $side ->
        [nether] 下界
       *[overworld] 主世界
    } x { $x }，y { $y }，z { $z } 处的传送门
world_portal-note-way = { $how ->
        [portal] 现在 x { $px }，z { $pz } 处的传送门通往它
        [here] 离位置 { $n } 格
       *[near] 离你的传送门通往的点 { $n } 格
    }
world_portal-note-take = 带上打火石或火焰弹，以及 10 块黑曜石。如果拆掉另一侧的传送门，在点燃新的之前就没有回去的路了。
world_portal-note-pick = 拆框架最快的是钻石镐或下界合金镐，每块约 9 秒；铁镐约 40 秒，空手约 4 分钟。拆掉框架上除角以外的任意一块。
world_portal-note-order = 先建好并点燃你的传送门，再拆这个：这样总有回去的路。
world_portal-saved = 一切都按世界最后一次保存时的样子。只计算主世界和下界：末地和模组的维度 Modivi 不计算。
world_portal-live = 游戏正在运行：它每 5 分钟保存一次世界，单人游戏中暂停（Esc）时也会保存。你刚点燃或拆掉的传送门，保存后 Modivi 才能看到。

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = 一个传送门
world_portal-mode-road = 经下界的路
    .tip = 主世界的两个地点，以及它们之间经过下界的路：传送门建在哪里、要走多远、往哪个方向
world_portal-route-end = { $n ->
        [1] 出发
       *[other] 到达
    }
world_portal-route-at = { $built ->
        [yes] 传送门：x { $x }，y { $y }，z { $z }
       *[no] 新传送门：x { $x }，y { $y }，z { $z }
    }
world_portal-route-details = 详细
    .tip = 在“{ world_portal-mode-one }”中打开这个地点：附近的传送门、“{ world_portal-break }”、地面、要带的东西
world_portal-route-of = 经下界的路的地点 { $n }
world_portal-route-pair = { $how ->
        [ok] 这一对匹配：下界那边在 x { $x }，y { $y }，z { $z }
        [own] 这一对匹配：下界那边是你的新传送门 x { $x }，y { $y }，z { $z }
        [new] 下界还没有传送门：游戏会在 x { $x }，y { $y }，z { $z } 周围 16 格内新建一个。具体位置事先说不准
        [cross] 这一对不匹配：在下界游戏会带你到地点 { $other } 的传送门（x { $x }，y { $y }，z { $z }）
        [cross-back] 这一对不匹配：回来时游戏会带你到地点 { $other }
        [back] 这一对不匹配：回来时游戏会带你到 x { $x }，y { $y }，z { $z } 的传送门：这是[单向传送门](term-portal-one-way)
        [back-new] 这一对不匹配：回来时游戏会在 x { $x }，z { $z } 新建传送门：这是[单向传送门](term-portal-one-way)
        [either] 下界那边是 x { $x }，y { $y }，z { $z } 处两个一样近的传送门之一：游戏选哪个事先说不准
       *[depends] 传送门通向哪里，取决于你站在门里的哪个位置：请看“{ world_portal-route-details }”
    }
world_portal-route-passed = { $far ->
        [yes] 游戏找不到你的新传送门：它离点 x { $x }，z { $z } 超过 16 格
       *[no] 游戏不会用你的新传送门：x { $x }，y { $y }，z { $z } 的传送门离点更近
    }
world_portal-route-cross = 两端会混在一起：游戏在下界寻找地点 1 和地点 2 的传送门的范围重叠了。
world_portal-route-fragile = 地点 1 和地点 2 在下界的搜索范围重叠了。只要地点 { $n } 在下界的传送门还在，这两对就匹配。如果拆掉它，地点 { $n } 会通向地点 { $other } 的传送门。
world_portal-route-edge = { $way ->
        [there] 地点 { $n } 在下界的点碰到了世界边界：游戏会把它挪到边界上。
       *[back] 地点 { $n } 的回程碰到了世界边界：游戏会把点挪到边界上，这一对可能不匹配。
    }
world_portal-route-title = 下界的路
world_portal-route-straight = 直走：向{ $dir ->
        [n] 北
        [ne] 东北
        [e] 东
        [se] 东南
        [s] 南
        [sw] 西南
        [w] 西
       *[nw] 西北
    } { $n } 格
    .tip = 转到 F3 界面 Facing 一行的第一个数约为 { $yaw } 的方向。回来时约为 { $back }。
world_portal-route-height = { $way ->
        [up] 上升 { $n }
        [down] 下降 { $n }
       *[flat] 平的
    }：下界传送门的高度是 { $a } 和 { $b }
world_portal-route-height-unknown = 等下界的传送门建好，才知道路的高度
world_portal-route-axes = 沿 x 和 z 走 { $n } 格：先向{ $xdir ->
        [e] 东
       *[w] 西
    }到 x { $x }，再向{ $zdir ->
        [s] 南
       *[n] 北
    }到 z { $z }
world_portal-route-compare = 经下界路程只有 { $k } 分之一：在主世界直线是 { $w } 格
world_portal-route-compare-not = { $way ->
        [little] 经下界只近一点点
       *[not] 经下界并不更近
    }：在主世界直线是 { $w } 格
world_portal-route-run = 跑步约 { $fast } { $fastm ->
        [yes] 分钟
       *[no] 秒
    }（主世界要 { $slow } { $slowm ->
        [yes] 分钟
       *[no] 秒
    }）
world_portal-route-both = 想让两对都一定匹配，就在下界的点上正好建好你自己的传送门。
world_portal-route-build-both = 两个都建
world_portal-route-over = 在主世界 { $n } 格
world_portal-route-overlap = 范围重叠了
world_portal-route-ok = 两对都匹配
world_portal-route-bad = 地点 { $n }：这一对不匹配

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] 放置地点 1：从哪里出发
           *[other] 放置地点 2：要去哪里
        }
        [point-again] { $n ->
            [1] 重新放置地点 1：从哪里出发
           *[other] 重新放置地点 2：要去哪里
        }
        [place] 放置传送门的地点
        [place-again] 重新放置传送门的地点
        [own] { $side ->
            [nether] 在下界放置你自己的传送门
           *[overworld] 在主世界放置你自己的传送门
        }
       *[point-own] 在下界放置地点 { $n } 你自己的传送门
    }
world_portal-put-how = { $how ->
        [map] 点击地图或传送门。
        [keys] 方向键移动地图，Enter 放在中间的十字处。
        [square] 点击方框内部：游戏会在那里找到它。
        [block] 点击一个方块。
        [aim] 把十字对准方块后点击，或按 Enter。
       *[catch] 点击视图后用鼠标环顾。然后把十字对准方块并点击。或者直接按 Enter：放在中间的方块。
    }{ $esc ->
        [mouse] Esc 松开鼠标。
        [again] Esc 保持原样。
       *[off] Esc 取消。
    }
world_portal-put-elsewhere = { $what ->
        [point] 路的地点要放在主世界。
        [place] { $side ->
            [nether] 这个地点在下界。
           *[overworld] 这个地点在主世界。
        }
       *[own] { $side ->
            [nether] 你自己的传送门要放在下界。
           *[overworld] 你自己的传送门要放在主世界。
        }
    }
world_portal-put-here = { $at ->
        [portal] 放在这里：传送门 x { $x }，y { $y }，z { $z }
        [gem] 放在这里：区块里的传送门 x { $x }，z { $z }
        [solid] 放在这里：{ $name }，x { $x }，y { $y }，z { $z }
        [spot] 放在这里：x { $x }，y { $y }，z { $z }
       *[block] 放在这里：x { $x }，z { $z }
    }
world_portal-put-off = { $again ->
        [yes] 保持原样
       *[no] 什么也没放
    }
world_portal-again = 重新放置
world_portal-put-start = 放置
world_portal-player = 玩家位置
    .tip = 世界上次保存时玩家所在的地方
world_portal-player-at = x { $x }，z { $z }
world_portal-by-coords = 按坐标
world_portal-typed = 坐标 { $k }
world_portal-own-elsewhere = 放到别处
world_portal-own-at-point = 放在点 x { $x }，z { $z }
world_portal-place-word = 传送门的地点
world_portal-route-state = { $state ->
        [put] 正在放置
        [again] 正在重新放置
        [wait] 在地点 { $n } 之后放置
       *[none] 还没放置
    }
world_portal-route-later = 两个地点都放好后，路就会出现。
world_portal-route-own = 你在下界自己的传送门 · 正在放置
world_portal-route-badge = { $n ->
        [1] 地点 1，从哪里出发。点击可重新放置。
       *[other] 地点 2，要去哪里。点击可重新放置。
    }
world_portal-route-click = 要重新放置地点：点卡片里的“{ world_portal-again }”，或点击地图上它的标记。按“{ world_portal-done }”后区块卡片会回来。
world_portal-click = 地点或你自己的传送门可以用卡片里的按钮重新放置。按“{ world_portal-done }”后区块卡片会回来。
