# Texts of src/world/copies_move.rs: the worlds copied before the game moves to another version, and offered back
# when that is undone.

# The box of worlds in the question. $mc, $from: the new version of the game and the one before.
copies_move-title = Сначала скопирую миры
copies_move-about = Мир, который откроешь в { $mc }, в { $from } уже не откроется как надо. Из копии его можно будет вернуть таким, как сейчас.
copies_move-reading = Смотрю миры и их копии…
# A button under the first five worlds. $n: how many more there are.
copies_move-more = Показать ещё { $n }
# $need, $free, $lack: sizes ("1,9 ГБ").
copies_move-room = Копии займут до { $need }, на диске свободно { $free }
# After when the world was played, with a check mark. $when: "5 дней назад".
copies_move-there = копия уже есть, сделана { $when }
# By the buttons of the question; the button «Место на диске» stands after it.
copies_move-short = Не хватает { $lack }. Сними галочку с мира, который не жалко, или освободи место.

## The move undone. $mc: the version it was to; $when: "22 декабря, 14:05"
copies_move-undo = Вернуть как было до перехода на { $mc }?
# $days: how many days ago; $time: "14:05".
copies_move-undo-as = { $days ->
        [0] Моды, загрузчик и установка в лаунчере станут такими, как сегодня в { $time }.
        [1] Моды, загрузчик и установка в лаунчере станут такими, как вчера в { $time }.
       *[other] Моды, загрузчик и установка в лаунчере станут такими, как { $when }.
    }
copies_move-back-title = Вернуть и миры из копий
copies_move-back-about = Эти миры уже открывались в { $mc }, старая игра их не откроет как надо. Перед переходом я сделал их копии.
# On the right of a world.
copies_move-of = копия от { $when }
copies_move-back-short = Не хватает { $lack }. Сними галочку с какого-нибудь мира или освободи место.
copies_move-back-lost = То, что сделано в отмеченных мирах после перехода, из них пропадёт.
copies_move-back-kept = Нынешние миры уйдут в бэкап: их тоже можно вернуть в «{ history-title }».
# Its copy, made before the move, is deleted.
copies_move-back-gone = Мир «{ $world }» останется таким, как сейчас: его копии, сделанной до перехода, уже нет.
# Several entries of «Что менял Modivi» picked to undo at once, a move among them.
copies_move-back-alone = Вместе с переходом на { $mc } миры из копий отсюда не вернутся. Чтобы вернуть и их, верни этот переход отдельно.

## The window when a world could not be copied
copies_move-not = Переход на { $mc } не начат
# The reason stands under it.
copies_move-not-copied = Не получилось скопировать мир «{ $world }»
copies_move-not-changed = Ничего не поменялось: игра, моды и миры такие же, как были.
# $names: the worlds, each in quotes; $n: how many.
copies_move-not-ready = { $n ->
        [1] Копия мира { $names } готова, второй раз её делать не буду.
       *[other] Копии миров { $names } готовы, второй раз их делать не буду.
    }
copies_move-not-again = Попробовать ещё раз
copies_move-not-leave = Не переходить
