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
updating-stuck = Зараз не можна оновити
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [вийшли менше доби тому](term-fresh), тому без позначок
    .ticked = [вийшли менше доби тому](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n } { $n ->
        [one] без позначки: [вийшло менше доби тому](term-fresh)
        [few] без позначок: [вийшли менше доби тому](term-fresh)
       *[many] без позначок: [вийшли менше доби тому](term-fresh)
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [Вийшла { $ago }](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } до { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = разом із: { $names }
updating-refuses = не працює з «{ $name }» { $version }
updating-refused = «{ $name }» { $version } не працює з цією версією
updating-needs = потрібна нова версія «{ $name }»
updating-unread = Не перевірено: нову версію не вдалося прочитати
# The title when not one can be updated.
updating-none = Оновити поки не можна
updating-checking = Перевіряю, що з чим можна оновити…
# $error: what went wrong.
updating-failed = Не вдалося перевірити, що можна оновити: { $error }
updating-fine = Перевірено: за тим, що пишуть самі моди, після оновлення нічого не зламається.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = Якщо оновити все позначене, гра не запуститься: так написано в самих модах.
# $errors: what went wrong, several joined.
updating-not-read = Не всі нові версії вдалося прочитати: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Ще потрібні: { $names }. Без { $n ->
        [1] цього мода
       *[other] цих модів
    } вибране не оновити, тому позначки вже стоять.
updating-said-on = Позначено ще: { $names }. «{ $name }» оновлюється лише разом із { $n ->
        [1] цим модом
       *[other] цими модами
    }.
updating-said-off = { $n ->
        [1] Знято ще одну позначку
       *[other] Знято й інші позначки
    }: { $names }. Без нової версії «{ $name }» { $n ->
        [1] цей мод
       *[other] ці моди
    } не оновити.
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
updating-blocker-needed = Цей мод потрібен іншим, тому вимкнути його не можна
updating-blocker-both = Ці оновлення тримає не лише цей мод
# The button beside it.
updating-off = Вимкнути й оновити { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = буде вимкнено
updating-keep = Не вимикати
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Зараз не можна оновити: { $n }
# On the right until a mod is picked.
updating-pick = Натисни на мод ліворуч — тут буде, що в ньому нового.
# At the bottom, beside the buttons.
updating-back = Усе можна повернути у вікні «{ history-title }»
