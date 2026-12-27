# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = 要安装“{ $name }”吗？
# The button when something is updated too.
installing-and-update = 安装并更新
# The check is switched off, or did not work out.
installing-unchecked = 没有检查它能不能和你的模组一起用，也没有检查还会装上什么。
# $list: a mod and why, several joined.
installing-lost = 没法安装：{ $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = 让 { $names } 装不上
# The button under it. $name: the mod in the way.
installing-off = 关闭 { $name } 并安装
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = 正在查找不需要改动任何东西的版本……
# Under that version's name, small.
installing-other = 适合你现有的模组：不需要更新或关闭任何东西
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] 发布于 { $date }
       *[other] 发布于 { $year }年{ $date }
    }
installing-other-take = 使用这个版本
# $n: how many versions were looked at.
installing-other-none = 也看了这个模组的其他版本（{ $n }）：保持现状的话，没有一个能装上。
# In the question about that version, and the button back to the one there was before.
installing-other-picked = 选用这个版本，是为了不改动你现有的模组。
installing-other-back = 回到之前的版本
