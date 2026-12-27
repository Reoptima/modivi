# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = 修剪时会被去掉
world_trim-here-picked = 会被去掉：手动标记的
world_trim-here-important = 会被去掉：手动标记的，但这里有重要的东西
world_trim-here-pinned = 保留：手动固定的
world_trim-here-guarded = 保留：附近有重要的东西
world_trim-here-stays = { $n ->
        [0] 保留：不按时间去掉任何东西
       *[other] 保留：玩家在这里待了超过 { $n } 分钟
    }
world_trim-here-recent = 保留：最近有人来过
world_trim-here-played = 保留：离玩过的地方不超过 { $n } 个区块
world_trim-here-finished = 保留：游戏已经把这里做完了
world_trim-here-unreadable = 保留：读不出来

## The ways to trim
world_trim-ways = 怎么修剪
world_trim-way-gentle = 温和
    .text = 只去掉游戏开始做却没做完的世界边缘。
world_trim-way-usual = 普通
    .text = 玩家待了不到 { $minutes } 分钟、离玩过的地方超过 { $margin } 个区块的地方。重要东西周围 { $radius } 个区块不动。
world_trim-way-strong = 强力
    .text = 玩家待了不到 { $minutes } 分钟的地方。重要东西周围 { $radius } 个区块不动。
world_trim-way-stronger = 非常强力
    .text = 玩家待了不到 { $minutes } 分钟的地方。重要东西周围 { $radius } 个区块不动。
world_trim-way-own = 自定义
    .text = 按“{ world_trim-tune }”里的设置。
world_trim-tune = 调整
world_trim-tune-edges = 选“{ world_trim-way-gentle }”时不看时间和多久没人来：只去掉没做完的边缘。

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = 不管规则怎么说，这个区块都保留
world_trim-card-cut = { world_trim-tool-cut }
    .tip = 即使规则保留它，这个区块也会被去掉
world_trim-card-rules = 按规则决定
    .tip = 去掉还是保留，按上面的规则决定

## Trimming
world_trim-title = 修剪地形
    .text = 把玩家几乎没去过的地方从世界里去掉，世界就会变小。以后有人去那里时，游戏会按玩家来之前的样子重新生成这些地方。
world_trim-time = { $n ->
        [0] 不按时间去掉任何地方
       *[other] 去掉玩家待了不到 { $n } 分钟的地方
    }
world_trim-radius = 玩家、床、标记和珍贵东西周围不动：{ $n } 个区块（{ $blocks } 格）
    .tip = 区块是世界里 16 × 16 方块的一块。箱子和木桶只保护自己所在的区块。
world_trim-margin = { $n ->
        [0] 玩过的地方周围不留余量
       *[other] 玩过的地方周围保留 { $n } 个区块
    }
    .tip = 玩家至少待了上面那么久的地方。从那里能看到周围的地形，而且游戏和模组反正会在玩家周围生成它。没做完的边缘在这里也会去掉。
world_trim-margin-from = { $who ->
        [mod] { $name } 会在玩家周围 { $far } 个区块内生成地形。
        [lan] 世界用“对局域网开放”打开或在服务器上运行时，{ $name } 会在玩家周围 { $far } 个区块内生成地形。
       *[game] 游戏会在玩家周围 { $far } 个区块内生成地形：这是它设置里的“渲染距离”。
    }
world_trim-opened = 保留打开过的箱子
    .tip = 只是打开过箱子就离开的地方。取消勾选后，这些地方也可能被去掉，那里会重新出现关着的箱子。
world_trim-age = { $n ->
        [0] 不管最后一次有人来是什么时候
        [7] 并且一周没人来过的地方
        [30] 并且一个月没人来过的地方
        [90] 并且三个月没人来过的地方
        [180] 并且半年没人来过的地方
        [365] 并且一年没人来过的地方
       *[other] 并且 { $n } 天没人来过的地方
    }
    .tip = 最近有人来过的地方会留下，即使在那里待的时间很短。
world_trim-all = 在所有维度
    .tip = { world_trim-ask-all }
world_trim-hand = 手动标记
    .text = 选“{ world_trim-tool-keep }”或“{ world_trim-tool-cut }”，然后在地图上移动鼠标。也可以点一个区块，在它的卡片里决定。
world_trim-tool-look = 查看
world_trim-tool-keep = 保留
world_trim-tool-cut = 去掉
world_trim-tool-erase = 擦除标记
world_trim-brush = 画笔：
world_trim-brush-frame = 方框
    .tip = 拖动框选或依次点击两个对角。使用键盘时，在每个角按 Enter。方向键将中心移动一个区块，Esc 取消第一个角。
world_trim-hand-count = 已固定：{ $keep }，手动去掉：{ $cut }
world_trim-hand-clear = 清除标记
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = 撤销
    .tip = 撤销：{ $step }
    .none = 没有可以撤销的。
world_trim-redo = 重做
    .tip = 重做：{ $step }
    .none = 没有可以重做的。
    .keys = { $redo } 或 { $also }
world_trim-undone = 已撤销：{ $step }
world_trim-redone = 已重做：{ $step }
world_trim-undo-trimmed = 修剪已经写进世界了，可以在“{ history-title }”里恢复。
# A step; $n: the chunks it changed.
world_trim-step-keep = { $n } 个区块“{ world_trim-tool-keep }”
world_trim-step-cut = { $n } 个区块“{ world_trim-tool-cut }”
world_trim-step-erase = { $n } 个区块“{ world_trim-tool-erase }”
world_trim-step-rules = { $n } 个区块“{ world_trim-card-rules }”
world_trim-step-clear = “{ world_trim-hand-clear }”
world_trim-step-spare = { $n } 个区块“{ world_trim-spare }”
# $way: the way's name (world_trim-way-*).
world_trim-step-way = “{ $way }”
world_trim-step-tune = “{ world_trim-tune }”里的改动
world_trim-key-stays = 保留
world_trim-key-goes = 会被去掉
world_trim-key-guarded = 保留：附近有重要的东西
world_trim-key-pinned = 手动固定
world_trim-key-picked = 手动去掉
world_trim-key-important = 手动去掉，但那里有重要的东西
world_trim-plan-chunks = { $all } 个区块中会去掉 { $n } 个
world_trim-plan-size = 世界的地形会减少 { $size }
world_trim-plan-backup = 旧文件会先放进备份，这样修剪可以撤销。
world_trim-plan-unreadable = 读取失败的区块：{ $n } 个。不会动它们。
world_trim-warn = 你手动标记的地方有重要的东西
world_trim-warn-time = 玩家在那里最多待了 { $time }
world_trim-warn-mark = 附近：{ $what }
world_trim-warn-near = 附近有珍贵的东西
world_trim-warn-finds = 那里有：{ $what }
world_trim-spare = 不去掉重要的地方
    .tip = 把有重要东西的地方的“{ world_trim-tool-cut }”标记去掉。这些地方会保留。
world_trim-show = 显示
    .tip = 在地图上显示这些地方
world_trim-spared = 保留 { $n } 个有重要东西的区块
world_trim-shown = 有重要东西的地方：{ $n } 个区块
world_trim-trimming = 正在修剪：{ $done } / { $all }
world_trim-go = 修剪……
    .reading = 要先把世界读完
    .none = 没有要去掉的：移动滑块，或手动标记地方
    .game = 请先关闭游戏
    .elsewhere = 这个世界在另一个游戏的文件夹里。在 Modivi 里选择那个游戏后就可以修剪
world_trim-game-open = 游戏开着：关掉后再试一次。
world_trim-done = 去掉了 { $n } 个区块，世界的地形减少了 { $size }
world_trim-skipped = 保持原样的文件：{ $n } 个。
world_trim-stopped = 游戏已打开，修剪已停止。其余文件未更改。

## The question before trimming
world_trim-ask = 要修剪“{ $name }”吗？
world_trim-ask-what = 在“{ $place }”里会去掉 { $n } 个区块。世界的地形会减少 { $size }。
world_trim-ask-all = 将修剪所有维度。所有维度都会保留受保护的区块。手动标记删除仅在当前维度生效。
world_trim-ask-again = 以后有人再来到这些地方，游戏会按玩家来之前的样子重新生成它们：没有建筑，也没有痕迹。
world_trim-ask-backup = 旧文件会放进备份。等你在“{ history-title }”或“{ space-title }”里删掉这个备份，磁盘空间才会腾出来。
world_trim-ask-undo = 可以在“{ history-title }”里撤销。最好在再次进入这个世界之前撤销：撤销会把世界的这些部分整个恢复成现在的样子。
world_trim-ask-go = 修剪
world_trim-ask-wait = 等几秒钟，再看一遍会去掉什么

world_trim-close = 保存当前区域后停止修剪并关闭 Modivi 吗？可在“{ history-title }”中撤销已完成的更改。
world_trim-discard = 关闭会丢失所有维度的手动修剪标记。要关闭吗？
world_trim-finishing = 正在完成当前区域的保存……
world_trim-cancelled = 修剪已停止。其余区域未更改。
world_trim-busy = 请等待队列中的更改完成。
