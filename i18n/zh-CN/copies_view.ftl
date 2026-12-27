# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = 这个世界在另一个游戏的文件夹里。在 Modivi 里选择那个游戏，这里就会显示它的副本。

## A copy made now
copies_view-make = 现在复制世界
# "backups": the folder's own name, as it is.
copies_view-make-where = 副本是“backups”文件夹里的一个文件：游戏自己的副本也放在那里。
copies_view-make-game = 游戏开着。关掉它就可以复制了。
# $error: why, a small letter first.
copies_view-make-cannot = 没法复制：{ $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = 最多占用 { $need }，磁盘还剩 { $free }。
copies_view-make-need = 最多占用 { $need }。
copies_view-make-go = 制作副本
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = 空间不够：需要 { $need }，磁盘只剩 { $free }。请再腾出 { $lack }。

## While it goes. $got, $all: sizes
copies_view-waits = 做完其他事情后就开始
copies_view-paused = 工作已暂停
copies_view-paused-note = 关掉这个窗口，再点上面的“{ queue-go-on }”，我就开始。
copies_view-starts = 正在开始……
copies_view-waits-game = 关掉游戏后我就开始
copies_view-copying = 正在复制世界：{ $got } / { $all }
copies_view-copying-note = 可以关掉这个窗口：副本会自己做完。先别打开游戏，否则复制会停止。
copies_view-checking = 正在检查副本是否完整
copies_view-putting = 正在恢复世界：{ $got } / { $all }
copies_view-putting-note = 可以关掉这个窗口：世界会自己恢复。先别打开游戏，否则世界会保持现在的样子。

## The copies there are
copies_view-reading = 正在查看有哪些副本……
# A number stands after it.
copies_view-list = 这个世界的副本
copies_view-none = 还没有。在游戏里做的副本也会显示在这里。
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] 今天 { $time }
        [1] 昨天 { $time }
       *[other] { $when }
    }
copies_view-broken = 文件已损坏或没有写完：不能用它恢复
copies_view-folder = 显示副本文件
# For a screen reader: which copy the button is of.
copies_view-folder-name = 显示副本文件：{ $when }
copies_view-back = 恢复……
copies_view-back-name = 用副本恢复世界：{ $when }
copies_view-drop = 删除副本
copies_view-drop-name = 删除副本：{ $when }
copies_view-note = 想一次删除几个副本，包括别的世界的，可以用总列表。
    .link = 打开列表

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = 要用副本恢复世界“{ $world }”吗？
copies_view-ask-now = 现在
copies_view-ask-then = 恢复后
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] 今天 { $time } 玩过
        [1] 昨天 { $time } 玩过
       *[other] { $when } 玩过
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] 今天 { $time } 时的样子
        [1] 昨天 { $time } 时的样子
       *[other] { $when } 时的样子
    }
copies_view-ask-lost = { $when } 之后在这个世界里做的一切都会消失：新的建筑、物品、探索过的土地。
copies_view-ask-same = 世界从那以后没有变过：现在和副本里一样。
copies_view-ask-backup = 现在的世界会整个放进备份。如果改变主意，可以在“{ history-title }”里恢复它。
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = 游戏里没有这个世界
copies_view-ask-appears = 这个世界会重新出现在游戏的世界列表里。如果改变主意，可以在“{ history-title }”里撤销。
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = 副本来自 Minecraft { $mc }，而现在的游戏是 { $now }。请在 { $mc } 里打开这个世界：更旧的版本打开它会丢失内容，或者根本打不开。
copies_view-ask-older = 副本来自 Minecraft { $mc }，而现在的游戏是 { $now }。打开世界时，游戏会把它转换成 { $now } 的。副本本身不会变。
copies_view-ask-stays = 副本会留在原处，还可以再用。
copies_view-ask-room = 磁盘上需要 { $need }，还剩 { $free }。
copies_view-ask-close = 在这之前请关闭游戏。
copies_view-ask-go = 恢复世界
