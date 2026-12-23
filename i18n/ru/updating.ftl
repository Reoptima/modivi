## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Можно обновить
# While it is not checked which of them go in.
updating-list = Обновления
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = { $n ->
        [1] Нужны вместе с ним
       *[other] Нужны вместе с ними
    }
updating-held = Нельзя обновить из-за конфликта
updating-stuck = Сейчас нельзя обновить
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [вышли меньше суток назад](term-fresh), поэтому без галочек
    .ticked = [вышли меньше суток назад](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n } { $n ->
        [one] без галочки: [вышло меньше суток назад](term-fresh)
        [few] без галочек: [вышли меньше суток назад](term-fresh)
       *[many] без галочек: [вышли меньше суток назад](term-fresh)
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [Вышла { $ago }](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } до { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = вместе с: { $names }
updating-refuses = не работает с «{ $name }» { $version }
updating-refused = «{ $name }» { $version } не работает с этой версией
updating-needs = нужна новая версия «{ $name }»
updating-unread = Не проверен: новую версию не удалось прочитать
# The title when not one can be updated.
updating-none = Обновить пока нельзя
updating-checking = Проверяю, что с чем можно обновить…
# $error: what went wrong.
updating-failed = Проверить, что можно обновить, не получилось: { $error }
updating-fine = Проверил: по тому, что пишут сами моды, после обновления ничего не сломается.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = Если обновить всё отмеченное, игра не запустится: так написано в самих модах.
# $errors: what went wrong, several joined.
updating-not-read = Не все новые версии удалось прочитать: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Ещё нужны: { $names }. Без { $n ->
        [1] этого мода
       *[other] этих модов
    } выбранное не обновить, поэтому галочки уже стоят.
updating-said-on = Отмечено ещё: { $names }. «{ $name }» обновляется только вместе с { $n ->
        [1] этим модом
       *[other] этими модами
    }.
updating-said-off = { $n ->
        [1] Снята ещё одна галочка
       *[other] Сняты и другие галочки
    }: { $names }. Без новой версии «{ $name }» { $n ->
        [1] этот мод
       *[other] эти моды
    } не обновить.
# The card on the right. $n: how many updates.
updating-card = Из-за конфликта сейчас нельзя обновить: { $n }
    .text = Новые версии этих модов не работают с тем, что у тебя стоит. Если обновить хотя бы один, игра не запустится. Когда выйдут версии без конфликта, предложу обновить снова.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Конфликт с модом:
       *[other] Конфликт с модами:
    }
# Under such a mod. $n: how many updates.
updating-holds = мешает обновить: { $n }
updating-blocker-needed = Этот мод нужен другим, поэтому выключить его нельзя
updating-blocker-both = Эти обновления держит не только этот мод
# The button beside it.
updating-off = Выключить и обновить { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = будет выключен
updating-keep = Не выключать
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Сейчас нельзя обновить: { $n }
# On the right until a mod is picked.
updating-pick = Нажми на мод слева — здесь будет, что в нём нового.
# At the bottom, beside the buttons.
updating-back = Всё можно вернуть в окне «{ history-title }»
