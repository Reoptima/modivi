# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = 显示副本
copies_all_view-hide = 收起
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = 世界的副本还占用 { $size }。
copies_all_view-about = 如果世界出了问题，可以用副本恢复。勾选不再需要的副本。
copies_all_view-none = 还没有世界的副本。可以在世界窗口的“{ world-tab-copies }”标签页里做一份。
copies_all_view-extra = 选择除最新以外的全部
copies_all_view-delete = 删除所选
# After a world's name. $size: all of them together.
copies_all_view-head = { $n } 个副本 · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = 世界“{ $world }”的所有副本
copies_all_view-tick-copy = 世界“{ $world }”的副本：{ $when }
copies_all_view-folder-name = 显示世界“{ $world }”的副本文件：{ $when }
copies_all_view-back-name = 用副本恢复世界“{ $world }”：{ $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = 游戏
# Marks of a copy.
copies_all_view-newest = 最新
copies_all_view-only = 唯一
copies_all_view-before = 换到 { $mc } 之前
    .tip = 这个副本是游戏换到 { $mc } 之前我做的。有了它，撤销换版本时可以连世界一起恢复。
copies_all_view-broken = 已损坏
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = 完整副本和 { $n } 个追加部分
copies_all_view-grows = 模组会把新的内容追加到这个副本上，所以只能和这个模组以前的所有副本一起删除。
copies_all_view-sealed = 模组会把新的内容追加到这个副本上，而旁边还有一个 Modivi 读不了的该模组副本。所以不能删除这个。
copies_all_view-gone = 这些世界已经不在游戏里了
copies_all_view-gone-text = 只剩下这些副本。
# $size: "3,1 ГБ".
copies_all_view-rest = 这些文件夹里另外的 { $size } 不是世界的副本，或者是 Modivi 读不了的副本。Modivi 不会动它们。

## The question before copies are deleted for good
copies_all_view-ask = 要永久删除 { $n } 个世界副本（{ $size }）吗？
copies_all_view-ask-one = 要永久删除世界“{ $world }”的副本（{ $size }）吗？
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] 要永久删除世界“{ $world }”的最后一个副本吗？
       *[other] 要永久删除世界“{ $world }”的所有副本吗？
    }
copies_all_view-ask-text = { $n ->
        [1] 世界本身不会变。但是删除的副本找不回来：它不会出现在“{ history-title }”里。
       *[other] 世界本身不会变。但是删除的副本都找不回来：它们不会出现在“{ history-title }”里。
    }
copies_all_view-ask-only = 这个世界没有别的副本了。如果它出了问题，就没有东西可以用来恢复了。
copies_all_view-ask-gone = 这个世界已经不在游戏里了
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] 只剩下 { $when } 的副本（{ $size }）。删除以后，就没有东西可以用来恢复这个世界了。
       *[other] 只剩下这些副本（{ $size }）。删除以后，就没有东西可以用来恢复这个世界了。
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] 世界{ $names }已经不在游戏里了。没有副本，就没有东西可以用来恢复它了。
       *[other] 世界{ $names }都已经不在游戏里了。没有副本，就没有东西可以用来恢复它们了。
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = 世界“{ $world }”的副本（{ $when }）是换到 { $mc } 之前做的。没有它，游戏本身还能恢复，但这个世界不能。
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 在游戏里的列表中仍会显示已删除的副本，但已经不能用它们恢复。
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }：{ $n } 个副本
copies_all_view-ask-newest = 会保留最新的：{ $days ->
        [0] 今天 { $time }。
        [1] 昨天 { $time }。
       *[other] { $when }。
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = 剩下的里面最新的：{ $days ->
        [0] 今天 { $time }。
        [1] 昨天 { $time }。
       *[other] { $when }。
    }
copies_all_view-ask-nothing = 这个世界不会再有副本。
