# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = Поставить «{ $name }»?
# The button when something is updated too.
installing-and-update = Поставить и обновить
# The check is switched off, or did not work out.
installing-unchecked = Я не проверял, подойдёт ли это к твоим модам и что ещё встанет вместе с ним.
# $list: a mod and why, several joined.
installing-lost = Не получится поставить: { $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = мешает поставить { $names }
# The button under it. $name: the mod in the way.
installing-off = Выключить { $name } и поставить
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = Ищу версию, с которой ничего не придётся менять…
# Under that version's name, small.
installing-other = подойдёт к твоим модам: ничего обновлять и выключать не придётся
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] вышла { $date }
       *[other] вышла { $date } { $year } г.
    }
installing-other-take = Взять эту версию
# $n: how many versions were looked at.
installing-other-none = Посмотрел и другие версии мода ({ $n }): ни одна не встанет, если оставить всё как есть.
# In the question about that version, and the button back to the one there was before.
installing-other-picked = Эта версия взята, чтобы не менять твои моды.
installing-other-back = Вернуться к прежней версии
