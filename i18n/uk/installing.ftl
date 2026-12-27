# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = Встановити «{ $name }»?
# The button when something is updated too.
installing-and-update = Встановити й оновити
# The check is switched off, or did not work out.
installing-unchecked = Перевірки, чи підійде це до твоїх модів і що ще встановиться разом, не було.
# $list: a mod and why, several joined.
installing-lost = Не вийде встановити: { $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = заважає встановити { $names }
# The button under it. $name: the mod in the way.
installing-off = Вимкнути { $name } і встановити
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = Шукаю версію, з якою нічого не доведеться змінювати…
# Under that version's name, small.
installing-other = підійде до твоїх модів: нічого оновлювати й вимикати не доведеться
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] вийшла { $date }
       *[other] вийшла { $date } { $year } р.
    }
installing-other-take = Взяти цю версію
# $n: how many versions were looked at.
installing-other-none = Подивився й інші версії мода ({ $n }): жодна не встановиться, якщо залишити все як є.
# In the question about that version, and the button back to the one there was before.
installing-other-picked = Цю версію взято, щоб не змінювати твої моди.
installing-other-back = Повернутися до попередньої версії
