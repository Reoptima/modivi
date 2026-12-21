# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Зникне при обрізанні
world_trim-here-picked = Зникне: позначено вручну
world_trim-here-important = Зникне: позначено вручну, хоча тут є важливе
world_trim-here-pinned = Не чіпаємо: закріплено вручну
world_trim-here-guarded = Не чіпаємо: поруч важливе
world_trim-here-stays = { $n ->
        [0] Залишиться: за часом нічого не прибираємо
       *[other] Залишиться: гравці були тут довше за { $n } хв
    }
world_trim-here-recent = Залишиться: тут були нещодавно
world_trim-here-played = Залишиться: до місць, де грали, не далі { $n } { $n ->
        [one] чанка
       *[other] чанків
    }
world_trim-here-finished = Залишиться: гра доробила це місце
world_trim-here-unreadable = Не чіпаємо: не вдалося прочитати

## The ways to trim
world_trim-ways = Як обрізати
world_trim-way-gentle = Обережно
    .text = Лише недобудовані краї світу: гра їх почала й покинула.
world_trim-way-usual = Звичайно
    .text = Де гравці були менше { $minutes } хв, далі { $margin } { $margin ->
        [one] чанка
       *[other] чанків
    } від місць, де грали. { $radius } { $radius ->
        [one] чанк
        [few] чанки
       *[many] чанків
    } навколо важливого не чіпаємо.
world_trim-way-strong = Сильно
    .text = Де гравці були менше { $minutes } хв. { $radius } { $radius ->
        [one] чанк
        [few] чанки
       *[many] чанків
    } навколо важливого не чіпаємо.
world_trim-way-stronger = Дуже сильно
    .text = Де гравці були менше { $minutes } хв. { $radius } { $radius ->
        [one] чанк
        [few] чанки
       *[many] чанків
    } навколо важливого не чіпаємо.
world_trim-way-own = Свій
    .text = Як налаштовано в «{ world_trim-tune }».
world_trim-tune = Налаштувати
world_trim-tune-edges = В «{ world_trim-way-gentle }» час і давність не важливі: зникають лише недобудовані краї.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Цей чанк залишиться, хоч би що вирішили правила
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Цей чанк зникне, навіть якщо правила його залишають
world_trim-card-rules = Як вирішать правила
    .tip = Зникне чи залишиться — як вирішать правила вище

## Trimming
world_trim-title = Обрізання місцевості
    .text = Прибирає зі світу місця, де гравці майже не були, і світ стає меншим. Якщо потім туди прийти, гра створить ці місця заново — такими, якими вони були до гравців.
world_trim-time = { $n ->
        [0] За часом нічого не прибирати
       *[other] Прибрати, де гравці були менше { $n } хв
    }
world_trim-radius = Не чіпати навколо гравців, ліжок, міток і цінного: { $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    } ({ $blocks } { $blocks ->
        [one] блок
        [few] блоки
       *[many] блоків
    })
    .tip = Чанк — ділянка світу 16 × 16 блоків. Скрині й діжки бережуть лише свій чанк.
world_trim-margin = { $n ->
        [0] Без запасу навколо місць, де грали
       *[other] Навколо місць, де грали, залишається { $n } { $n ->
            [one] чанк
            [few] чанки
           *[many] чанків
        }
    }
    .tip = Місця, де гравці пробули не менше часу вище. Землю навколо них видно звідти, а навколо гравця її створюють сама гра й моди. Недобудовані краї зникають і тут.
world_trim-margin-from = { $who ->
        [mod] { $name } створює землю на { $far } { $far ->
                [one] чанк
                [few] чанки
               *[many] чанків
            } навколо гравця.
        [lan] { $name } створює землю на { $far } { $far ->
                [one] чанк
                [few] чанки
               *[many] чанків
            } навколо гравця, якщо світ відкрито кнопкою «Відкрити для LAN» або він на сервері.
       *[game] Гра створює землю на { $far } { $far ->
                [one] чанк
                [few] чанки
               *[many] чанків
            } навколо гравця: так виставлено її налаштування «Дальн. промальов.».
    }
world_trim-opened = Залишати відкриті скрині
    .tip = Місця, де хтось лише відкрив скриню й пішов. Якщо зняти позначку, вони теж можуть зникнути, і там знову будуть закриті скрині.
world_trim-age = { $n ->
        [0] Давність не важлива
        [7] І де не були довше тижня
        [30] І де не були довше місяця
        [90] І де не були довше трьох місяців
        [180] І де не були довше пів року
        [365] І де не були довше року
       *[other] І де не були довше { $n } дн.
    }
    .tip = Не прибирати місця, де хтось був нещодавно, навіть якщо провів там мало часу.
world_trim-all = В усіх вимірах
    .tip = { world_trim-ask-all }
world_trim-hand = Позначити вручну
    .text = Вибери «{ world_trim-tool-keep }» або «{ world_trim-tool-cut }» і веди мишкою по мапі. Або клацни по чанку й виріши в його картці.
world_trim-tool-look = Дивитися
world_trim-tool-keep = Не чіпати
world_trim-tool-cut = Прибрати
world_trim-tool-erase = Стерти позначки
world_trim-brush = Пензель:
world_trim-brush-frame = Рамкою
    .tip = Протягни рамку або клацни два кути. Натисни Enter на кожному куті. Стрілки переміщують центр на один чанк. Esc скасовує перший кут.
world_trim-hand-count = Закріплено: { $keep }, прибрати вручну: { $cut }
world_trim-hand-clear = Скинути позначки
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Скасувати
    .tip = Скасувати: { $step }
    .none = Скасовувати нічого.
world_trim-redo = Повторити
    .tip = Повторити: { $step }
    .none = Повторювати нічого.
    .keys = { $redo } або { $also }
world_trim-undone = Скасовано: { $step }
world_trim-redone = Повторено: { $step }
world_trim-undo-trimmed = Обрізання вже записане у світ — його повертає вікно «{ history-title }».
# A step; $n: the chunks it changed.
world_trim-step-keep = «{ world_trim-tool-keep }» у { $n } { $n ->
        [one] чанка
       *[other] чанків
    }
world_trim-step-cut = «{ world_trim-tool-cut }» у { $n } { $n ->
        [one] чанка
       *[other] чанків
    }
world_trim-step-erase = «{ world_trim-tool-erase }» у { $n } { $n ->
        [one] чанка
       *[other] чанків
    }
world_trim-step-rules = «{ world_trim-card-rules }» у { $n } { $n ->
        [one] чанка
       *[other] чанків
    }
world_trim-step-clear = «{ world_trim-hand-clear }»
world_trim-step-spare = «{ world_trim-spare }» у { $n } { $n ->
        [one] чанка
       *[other] чанків
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = «{ $way }»
world_trim-step-tune = зміна в «{ world_trim-tune }»
world_trim-key-stays = Залишиться
world_trim-key-goes = Зникне
world_trim-key-guarded = Не чіпаємо: поруч важливе
world_trim-key-pinned = Закріплено вручну
world_trim-key-picked = Прибрати вручну
world_trim-key-important = Прибрати вручну, але там важливе
world_trim-plan-chunks = Зникне { $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    } з { $all }
world_trim-plan-size = Земля світу стане меншою на { $size }
world_trim-plan-backup = Старі файли спершу ляжуть у резервну копію, щоб обрізання можна було скасувати.
world_trim-plan-unreadable = Не вдалося прочитати чанків: { $n }. Їх не чіпаємо.
world_trim-warn = { $n ->
        [1] У позначеному вручну місці є важливе
       *[other] У позначених вручну місцях є важливе
    }
world_trim-warn-time = Гравці були там до { $time }
world_trim-warn-mark = Поруч: { $what }
world_trim-warn-near = Поруч цінне
world_trim-warn-finds = Там є: { $what }
world_trim-spare = Не прибирати важливе
    .tip = Зняти позначку «{ world_trim-tool-cut }» з місць, де є важливе. Вони залишаться.
world_trim-show = Показати
    .tip = Показати ці місця на мапі
world_trim-spared = { $n ->
        [one] Залишиться { $n } чанк із важливим
        [few] Залишаться { $n } чанки з важливим
       *[many] Залишиться { $n } чанків із важливим
    }
world_trim-shown = Місця з важливим: { $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }
world_trim-trimming = Обрізаю: { $done } з { $all }
world_trim-go = Обрізати…
    .reading = Спершу світ треба дочитати
    .none = Нічого прибирати: посунь повзунок або познач місця вручну
    .game = Спершу закрий гру
    .elsewhere = Цей світ лежить у теці іншої гри. Обери цю гру в Modivi, і тоді його можна буде обрізати
world_trim-game-open = Гра відкрита: закрий її та спробуй знову.
world_trim-done = Прибрано { $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }, земля світу стала меншою на { $size }
world_trim-skipped = Не зачеплено файлів: { $n }.
world_trim-stopped = Гра відкрита. Обрізання зупинено, решта файлів без змін.

## The question before trimming
world_trim-ask = Обрізати «{ $name }»?
world_trim-ask-what = У вимірі «{ $place }» зникне { $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }. Земля світу стане меншою на { $size }.
world_trim-ask-all = Обрізання торкнеться всіх вимірів. Захищені чанки залишаться в усіх вимірах. Ручний вибір для видалення діє лише тут.
world_trim-ask-again = Коли хтось знову прийде в ці місця, гра створить їх заново — такими, якими вони були до гравців: без будівель і слідів.
world_trim-ask-backup = Старі файли ляжуть у резервну копію. Місце на диску звільниться, коли видалиш цю копію у вікні «{ history-title }» або в «Місці на диску».
world_trim-ask-undo = Скасувати можна у вікні «{ history-title }». Краще до того, як знову грати в цьому світі: скасування поверне ці частини світу цілком, такими, які вони зараз.
world_trim-ask-go = Обрізати
world_trim-ask-wait = Зачекай кілька секунд і ще раз подивись, що зникне

world_trim-close = Зупинити обрізання й закрити Modivi після запису регіону? Зміни можна скасувати в «{ history-title }».
world_trim-discard = Закрити й втратити ручні позначки обрізання в усіх вимірах?
world_trim-finishing = Завершую запис регіону…
world_trim-cancelled = Обрізання зупинено. Решта регіонів без змін.
world_trim-busy = Зачекай, доки завершаться зміни в черзі.
