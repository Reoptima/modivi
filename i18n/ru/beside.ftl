## «Поставить рядом»: a newer game version as an installation of its own beside the old one
## $from: the old game's version ("26.3"); $to: the new one's.

# The two cards at the top of the question of a move.
beside-way-move = Перейти
    .about = Эта же игра станет { $to }. Передумаешь — вернёшь одной кнопкой.
# The other card, and the button that does it.
beside-way = Поставить рядом
    .about = { $from } останется как есть, а { $to } станет отдельной установкой со своей папкой.
beside-title = Поставить Minecraft { $to } рядом?

## The box of worlds
beside-worlds = Скопирую миры в новую игру
    .about = В { $from } они останутся как есть. Дальше это разные миры: что построишь в одном, в другом не появится.
beside-reading = Смотрю миры и настройки…
# $count: how many worlds, $worlds: their names in quotes; $n: how many mods, $mods: their names.
beside-lost = { $count ->
        [1] В копии мира { $worlds }
       *[other] В копиях миров { $worlds }
    } пропадут вещи из { $mods }: для { $to } { $n ->
        [1] этого мода
       *[other] этих модов
    } ещё нет.

## What else to take: a heading in capitals, and ticks
beside-takes = ЧТО ЕЩЁ ВЗЯТЬ ИЗ { $from }
beside-take-own = Настройки игры и список серверов
beside-take-mods = Настройки модов
# $n: how many there are.
beside-take-packs = Ресурспаки и шейдеры: { $n }
beside-take-marks = Карты, метки и схемы из модов

## Three cards with a number over each word: what becomes of the mods
beside-down = скачаю
    .about = есть версии под { $to }
beside-keep = скопирую
    .about = скорее всего запустятся
beside-gone = не поставлю
    .about = для { $to } ещё нет
# Under the first two cards: the mods' names.
beside-names = { $names }.
# Under the third one. $n: how many.
beside-gone-names = { $names }. В { $from } { $n ->
        [1] он останется.
       *[other] они останутся.
    }
beside-wait = Ждать их: на «{ main-nav-home }» будет видно, когда они выйдут

## By the buttons. $need, $free, $lack: sizes
beside-room = Всё вместе займёт до { $need }, на диске свободно { $free }
beside-short = Всё вместе займёт до { $need }, на диске не хватает { $lack }. Сними галочку с того, что не нужно, или освободи место.
# For a game of Prism Launcher, which may stay open.
beside-close-game = Перед этим закрой игру.

## While it goes and in the log
# What is copied besides the worlds, in quotes after "копирую".
beside-rest = моды и настройки
beside-carried = Из { $version } скопировано всё, что отмечено

## The window when it is done
beside-made = Minecraft { $to } стоит рядом с { $from }
# $name: the new installation's name.
beside-made-official = В лаунчере Minecraft появилась установка «{ $name }». Саму игру он скачает, когда первый раз нажмёшь «Играть».
# $launcher: "Prism Launcher".
beside-made-theirs = В { $launcher } появилась установка «{ $name }». Саму игру он скачает при первом запуске.
# $own: "yes" with the player's settings of the game.
beside-made-mods = В ней { $n ->
        [one] { $n } мод
        [few] { $n } мода
       *[many] { $n } модов
    }{ $own ->
        [yes] {" "}и твои настройки игры.
       *[no] .
    }
# $names: the worlds in quotes.
beside-made-worlds = { $n ->
        [1] Скопирован мир { $names }.
       *[other] Скопированы миры { $names }.
    }
beside-made-old = { $from } не изменилась: те же моды, настройки и миры.
beside-made-failed = { $n ->
        [one] { $n } мод не скачался
        [few] { $n } мода не скачались
       *[many] { $n } модов не скачались
    }. Докачать можно в «{ queue-title }», кнопкой «{ ui-retry }».
# $wait: "yes" when they are waited for.
beside-made-gone = Для { $to } ещё не { $n ->
        [1] вышел { $names }. В новой игре его нет
       *[other] вышли { $names }. В новой игре их нет
    }{ $wait ->
        [yes] , на «{ main-nav-home }» будет видно, когда { $n ->
            [1] он выйдет.
           *[other] они выйдут.
        }
       *[no] .
    }
beside-made-now = Сейчас в Modivi открыта { $from }. Переключиться можно всегда: нажми на название игры на «{ main-nav-home }».
beside-made-open = Открыть { $to } в Modivi
beside-made-stay = Остаться в { $from }

## The new game taken away
# $launcher: "Prism Launcher".
beside-remove-theirs = Установка уйдёт из { $launcher }: её моды, настройки и миры переедут в копии Modivi. Ничего не удаляется, вернуть её можно в «{ history-title }».
# An orange box with the worlds and when each was played.
beside-played = В этих мирах там уже играли
    .about = Они уйдут вместе с папкой. В { $from } останутся прежние миры, без того, что построено в новой игре.
