## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = 可以更新
# While it is not checked which of them go in.
updating-list = 更新
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = 需要一起更新
updating-held = 因为冲突，不能更新
updating-stuck = { $what ->
        [new] 现在不能安装
       *[old] 现在不能更新
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = { $ago }发布
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } 升到 { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = 一起更新：{ $names }
updating-refuses = 不能和“{ $name }”{ $version } 一起用
updating-refused = “{ $name }”{ $version } 不能和这个版本一起用
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] “{ $name }” { $version } 使用了此模组在这个版本中没有的部分
       *[0] “{ $name }” { $version } 使用了此模组在这个版本中没有的部分，可能无法正常工作
    }
updating-needs = { $what ->
        [new] 需要模组“{ $name }”，但它现在不能安装
       *[old] 需要“{ $name }”的新版本
    }
# Under a new mod that is here already.
updating-twice = 已经装了：“{ $name }”{ $version }
updating-unread = 没有检查：文件没能读取
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = 没有完全检查：文件的一部分没能提前读取
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = 没有完全检查：它需要“{ $name }”，而那个模组没有读完整
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] 资源包
        [shader] 光影
       *[datapack] 数据包
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = 新模组，这些需要它：{ $names }
# The same mod as a screen reader says its tick.
updating-new-line = 安装 { $name } { $version }
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = 你还没有这个模组。它的介绍没能加载。
# Over it: a mod that is not here yet.
updating-about = 这是什么模组：{ $name }
# The title when not one can be updated.
updating-none = 现在不能更新
updating-checking = { $what ->
        [new] 正在检查它能不能和其他模组一起用……
       *[old] 正在检查哪些可以一起更新……
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] 没能检查它能不能和其他模组一起用：{ $error }
       *[old] 没能检查哪些可以更新：{ $error }
    }
updating-fine = { $what ->
        [new] 检查过了：根据模组自己写的内容，不会出问题。
       *[old] 检查过了：根据模组自己写的内容，更新后不会出问题。
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] 把勾选的都装上，游戏会打不开：模组自己就是这么写的。
       *[old] 把勾选的都更新，游戏会打不开：模组自己就是这么写的。
    }
# $errors: what went wrong, several joined.
updating-not-read = 有些文件没能读取：{ $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = 文件下载后，我会完整检查。如果发现问题，就什么都不替换，并告诉你。
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = 还需要：{ $names }。没有{ $n ->
        [1] 它
       *[other] 它们
    }，你选的就不能更新，所以已经勾选了。
updating-said-on = { $what ->
        [new] 也勾选了：{ $names }。“{ $name }”只能和它们一起安装。
       *[old] 也勾选了：{ $names }。“{ $name }”只能和它们一起更新。
    }
updating-said-off = 也取消了勾选：{ $names }。没有“{ $name }”的新版本，它们不能更新。
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = 也勾选了：{ $names }。“{ $name }”只有和它们一起才需要。
updating-said-without = { $what ->
        [new] 不勾选“{ $name }”就不能安装：{ $names }。这些也取消了勾选。
       *[old] 没有“{ $name }”就不能更新：{ $names }。这些也取消了勾选。
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = 也取消了勾选：{ $names }。没有其他的，就不需要它。
# The card on the right. $n: how many updates.
updating-card = 因为冲突，现在不能更新：{ $n } 个
    .text = 这些模组的新版本不能和你现在装的东西一起用。哪怕只更新一个，游戏也会打不开。等没有冲突的版本发布后，我会再次提示你更新。
# Over the mods in the way. $n: how many.
updating-blockers = 与这些模组冲突：
# Under such a mod. $n: how many updates.
updating-holds = 挡住的更新：{ $n } 个
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] 它有一个 Alpha 版本 { $version }，按说明可以配合使用。
       *[beta] 它有一个 Beta 版本 { $version }，按说明可以配合使用。
    } 在“{ setup-title }”→“{ setup-channel-title }”中选择后，我会提供这类版本。
updating-blocker-needed = 其他模组需要它，所以不能关闭
updating-blocker-both = { $what ->
        [new] 碍事的不只是这个模组
       *[old] 挡住这些更新的不只是这个模组
    }
# The button beside it.
updating-off = 关闭并更新 { $n } 个
# Under it once that was pressed, and the way back.
updating-goes-off = 将会关闭
updating-keep = 不关闭
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = 现在不能更新：{ $n } 个
# On the right until one is picked.
updating-pick = { $what ->
        [new] 点左边的模组，这里会显示它是什么，或者有什么新内容。
       *[old] 点左边的名称，这里会显示它的新内容。
    }
# At the bottom, beside the buttons.
updating-back = 可以在“{ history-title }”里全部撤销
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = 新模组
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = 会一起更新
# Under one of them, small. $names: the mods that need it.
updating-wanted = 这些需要新版本：{ $names }
