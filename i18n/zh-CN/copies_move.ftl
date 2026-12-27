copies_move-title = 先复制世界
copies_move-about = 在 { $mc } 里打开过的世界，在 { $from } 里就没法正常打开了。有了副本，就能把它恢复成现在的样子。
copies_move-reading = 正在查看世界和它们的副本……
copies_move-more = 再显示 { $n } 个
copies_move-room = 副本最多占用 { $need }，磁盘还剩 { $free }
copies_move-there = 已经有副本了，{ $when }做的
copies_move-short = 还缺 { $lack }。取消勾选一个丢了也不可惜的世界，或者腾出空间。

copies_move-undo = 恢复到换到 { $mc } 之前的样子？
copies_move-undo-as = { $days ->
        [0] 模组、加载器和启动器里的配置会变回今天 { $time } 时的样子。
        [1] 模组、加载器和启动器里的配置会变回昨天 { $time } 时的样子。
       *[other] 模组、加载器和启动器里的配置会变回{ $when } 时的样子。
    }
copies_move-back-title = 世界也用副本恢复
copies_move-back-about = 这些世界已经在 { $mc } 里打开过，旧游戏没法正常打开它们。换版本之前我给它们做了副本。
copies_move-of = { $when } 的副本
copies_move-back-short = 还缺 { $lack }。取消勾选某个世界，或者腾出空间。
copies_move-back-lost = 换版本之后在勾选的世界里做的一切都会消失。
copies_move-back-kept = 现在的世界会放进备份：它们也可以在“{ history-title }”里恢复。
# Its copy, made before the move, is deleted.
copies_move-back-gone = 世界“{ $world }”会保持现在的样子：换版本之前做的副本已经没有了。
copies_move-back-alone = 这样撤回换到 { $mc } 的改动时，世界不会用副本恢复。想把世界也恢复，请单独撤回那次改动。

copies_move-not = 还没有开始换到 { $mc }
copies_move-not-copied = 没能复制世界“{ $world }”
copies_move-not-changed = 什么都没变：游戏、模组和世界都和原来一样。
copies_move-not-ready = { $n ->
       *[other] 世界{ $names }的副本已经做好，不会再做一次。
    }
copies_move-not-again = 再试一次
copies_move-not-leave = 不换了

copies_move-one = 先复制世界
copies_move-mod-about = { $n ->
        [1] 如果你改变主意，可以用副本把这个世界恢复成现在的样子。
       *[other] 如果你改变主意，可以用副本把这些世界恢复成现在的样子。
    }
copies_move-mod-back = { $n ->
        [1] 这些世界已经在没有这个模组的情况下玩过了。副本里还是有这个模组时的样子。
       *[other] 这些世界已经在没有这些模组的情况下玩过了。副本里还是有这些模组时的样子。
    }
copies_move-mod-lost = 从那以后在勾选的世界里做的一切都会消失。
copies_move-mod-gone = 世界“{ $world }”会保持现在的样子：副本已经没有了。
copies_move-mod-alone = 这样世界不会用副本恢复。想把世界也恢复，请单独撤回移除模组的改动。
copies_move-mod-not = { $n ->
        [1] 模组保持原样
       *[other] 模组都保持原样
    }
copies_move-mod-leave = 保持现状
copies_move-one-room = 副本最多占用 { $need }，磁盘还剩 { $free }
