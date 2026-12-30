## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Можна оновити
# While it is not checked which of them go in.
updating-list = Оновлення
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = { $n ->
        [1] Потрібні разом із ним
       *[other] Потрібні разом із ними
    }
updating-held = Не можна оновити через конфлікт
updating-stuck = { $what ->
        [new] Зараз не можна встановити
       *[old] Зараз не можна оновити
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = Вийшла { $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } до { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = разом із: { $names }
updating-refuses = не працює з «{ $name }» { $version }
updating-refused = «{ $name }» { $version } не працює з цією версією
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] «{ $name }» { $version } користується частинами цього мода, яких у цій версії немає
       *[0] «{ $name }» { $version } користується частинами цього мода, яких у цій версії немає, і може працювати з помилками
    }
updating-needs = { $what ->
        [new] потрібен мод «{ $name }», а його зараз не можна встановити
       *[old] потрібна нова версія «{ $name }»
    }
# Under a new mod that is here already.
updating-twice = уже стоїть: «{ $name }» { $version }
updating-unread = Не перевірено: файл не вдалося прочитати
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Перевірено не до кінця: частину файлу не вдалося прочитати заздалегідь
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Перевірено не до кінця: йому потрібен «{ $name }», а той прочитано не повністю
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] пакет ресурсів
        [shader] шейдер
       *[datapack] пакет даних
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = новий мод, потрібен для: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = Поставити { $name } { $version }
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = Цього мода в тебе ще немає. Опис не завантажився.
# Over it: a mod that is not here yet.
updating-about = Що це за мод: { $name }
# The title when not one can be updated.
updating-none = Оновити поки не можна
updating-checking = { $what ->
        [new] Перевіряю, чи підійде це до інших модів…
       *[old] Перевіряю, що з чим можна оновити…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] Не вдалося перевірити, чи підійде це до інших модів: { $error }
       *[old] Не вдалося перевірити, що можна оновити: { $error }
    }
updating-fine = { $what ->
        [new] Перевірено: за тим, що пишуть самі моди, нічого не зламається.
       *[old] Перевірено: за тим, що пишуть самі моди, після оновлення нічого не зламається.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] Якщо встановити все позначене, гра не запуститься: так написано в самих модах.
       *[old] Якщо оновити все позначене, гра не запуститься: так написано в самих модах.
    }
# $errors: what went wrong, several joined.
updating-not-read = Не всі файли вдалося прочитати: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Коли файли завантажаться, перевірю їх повністю. Якщо знайду проблему, нічого не заміню й скажу про неї.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = { $n ->
        [1] Ще потрібен мод
       *[other] Ще потрібні
    }: { $names }. Без { $n ->
        [1] цього мода
       *[other] цих модів
    } вибране не оновити, тому галочки вже стоять.
updating-said-on = { $what ->
        [new] Позначено ще: { $names }. «{ $name }» встановлюється лише разом із { $n ->
                [1] цим модом
               *[other] цими модами
            }.
       *[old] Позначено ще: { $names }. «{ $name }» оновлюється лише разом із { $n ->
                [1] цим модом
               *[other] цими модами
            }.
    }
updating-said-off = { $n ->
        [1] Знято ще одну галочку
       *[other] Знято й інші галочки
    }: { $names }. Без нової версії «{ $name }» { $n ->
        [1] цей мод
       *[other] ці моди
    } не оновити.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = Позначено ще: { $names }. «{ $name }» потрібен лише разом із цим.
updating-said-without = { $what ->
        [new] Без галочки біля «{ $name }» не встановити: { $names }. Ці галочки теж знято.
       *[old] Без «{ $name }» не оновити: { $names }. Ці галочки теж знято.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = Знято й галочку: { $names }. Без решти це не потрібно.
# The card on the right. $n: how many updates.
updating-card = Через конфлікт зараз не можна оновити: { $n }
    .text = Нові версії цих модів не працюють із тим, що в тебе стоїть. Якщо оновити хоча б один, гра не запуститься. Коли вийдуть версії без конфлікту, запропоную оновити знову.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Конфлікт із модом:
       *[other] Конфлікт із модами:
    }
# Under such a mod. $n: how many updates.
updating-holds = заважає оновити: { $n }
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] Є його альфа-версія { $version }, за описом вона підходить.
       *[beta] Є його бета-версія { $version }, за описом вона підходить.
    } Такі версії пропоную, якщо вибрати їх у «{ setup-title }» → «{ setup-channel-title }».
updating-blocker-needed = Цей мод потрібен іншим, тому вимкнути його не можна
updating-blocker-both = { $what ->
        [new] Заважає не лише цей мод
       *[old] Ці оновлення тримає не лише цей мод
    }
# The button beside it.
updating-off = Вимкнути й оновити { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = буде вимкнено
updating-keep = Не вимикати
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Зараз не можна оновити: { $n }
# On the right until one is picked.
updating-pick = { $what ->
        [new] Натисни на мод ліворуч — тут буде, що це за мод або що в ньому нового.
       *[old] Натисни на назву ліворуч — тут буде, що нового.
    }
# At the bottom, beside the buttons.
updating-back = Усе можна повернути у вікні «{ history-title }»
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = Нові моди
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = { $n ->
        [1] Оновляться разом із ним
       *[other] Оновляться разом із ними
    }
# Under one of them, small. $names: the mods that need it.
updating-wanted = нова версія потрібна для: { $names }
