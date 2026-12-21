# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Уйдёт при обрезке
world_trim-here-picked = Уйдёт: отмечено вручную
world_trim-here-important = Уйдёт: отмечено вручную, хотя здесь важное
world_trim-here-pinned = Не тронем: закреплено вручную
world_trim-here-guarded = Не тронем: рядом важное
world_trim-here-stays = { $n ->
        [0] Останется: по времени ничего не убираем
       *[other] Останется: игроки были здесь дольше { $n } мин
    }
world_trim-here-recent = Останется: здесь были недавно
# $n: chunks, the margin (world_trim-margin).
world_trim-here-played = Останется: до мест, где играли, не дальше { $n } { $n ->
        [one] чанка
       *[other] чанков
    }
world_trim-here-finished = Останется: игра доделала это место
world_trim-here-unreadable = Не тронем: не получилось прочитать

## The ways to trim
world_trim-ways = Как обрезать
world_trim-way-gentle = Бережно
    .text = Только недостроенные края мира: игра их начала и бросила.
# $minutes: players were there less than this; $margin: and it lies farther than this many chunks from where players
# stayed that long (world_trim-margin); $radius: chunks kept around players, beds, marks and valuables («важное»).
world_trim-way-usual = Обычно
    .text = Где игроки были меньше { $minutes } мин, дальше { $margin } { $margin ->
        [one] чанка
       *[other] чанков
    } от мест, где играли. { $radius } { $radius ->
        [one] чанк
        [few] чанка
       *[many] чанков
    } вокруг важного не трогаем.
# $minutes and $radius as for the usual way.
world_trim-way-strong = Сильно
    .text = Где игроки были меньше { $minutes } мин. { $radius } { $radius ->
        [one] чанк
        [few] чанка
       *[many] чанков
    } вокруг важного не трогаем.
# $minutes and $radius as for the usual way.
world_trim-way-stronger = Очень сильно
    .text = Где игроки были меньше { $minutes } мин. { $radius } { $radius ->
        [one] чанк
        [few] чанка
       *[many] чанков
    } вокруг важного не трогаем.
world_trim-way-own = Свой
    .text = Как настроено в «{ world_trim-tune }».
world_trim-tune = Настроить
world_trim-tune-edges = В «{ world_trim-way-gentle }» время и давность не важны: уходят только недостроенные края.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Этот чанк останется, что бы ни решили правила
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Этот чанк уйдёт, даже если правила его оставляют
world_trim-card-rules = Как решат правила
    .tip = Уйдёт или останется — как решат правила выше

## Trimming
world_trim-title = Обрезка местности
    .text = Убирает из мира места, где игроки почти не были, и мир становится меньше. Если потом туда прийти, игра создаст эти места заново — такими, какими они были до игроков.
# $n: minutes.
world_trim-time = { $n ->
        [0] По времени ничего не убирать
       *[other] Убрать, где игроки были меньше { $n } мин
    }
# A chunk is 16 × 16 blocks: $blocks = $n × 16.
world_trim-radius = Не трогать вокруг игроков, кроватей, меток и ценного: { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    } ({ $blocks } { $blocks ->
        [one] блок
        [few] блока
       *[many] блоков
    })
    .tip = Чанк — участок мира 16 × 16 блоков. Сундуки и бочки берегут только свой чанк.
# $n: chunks; 0: no margin.
world_trim-margin = { $n ->
        [0] Без запаса вокруг мест, где играли
       *[other] Вокруг мест, где играли, остаётся { $n } { $n ->
            [one] чанк
            [few] чанка
           *[many] чанков
        }
    }
    .tip = Места, где игроки пробыли не меньше времени выше. Землю вокруг них видно оттуда, а вокруг игрока её создают сама игра и моды. Недостроенные края уходят и здесь.
# Where the world's own margin comes from. $who: game, mod or lan (the mod makes land only on a server or in a world opened
# to the network); $name: the mod's name; $far: chunks. «Прорисовка» and «Открыть для сети» as the game calls them.
world_trim-margin-from = { $who ->
        [mod] { $name } создаёт землю на { $far } { $far ->
            [one] чанк
            [few] чанка
           *[many] чанков
        } вокруг игрока.
        [lan] { $name } создаёт землю на { $far } { $far ->
            [one] чанк
            [few] чанка
           *[many] чанков
        } вокруг игрока, если мир открыт кнопкой «Открыть для сети» или стоит на сервере.
       *[game] Игра создаёт землю на { $far } { $far ->
            [one] чанк
            [few] чанка
           *[many] чанков
        } вокруг игрока: так выставлена её настройка «Прорисовка».
    }
world_trim-opened = Оставлять открытые сундуки
    .tip = Места, где только открыли сундук и ушли. Если снять галочку, они тоже могут уйти, и там снова будут закрытые сундуки.
# $n: days; 0 when it does not count.
world_trim-age = { $n ->
        [0] Давность не важна
        [7] И где не были дольше недели
        [30] И где не были дольше месяца
        [90] И где не были дольше трёх месяцев
        [180] И где не были дольше полугода
        [365] И где не были дольше года
       *[other] И где не были дольше { $n } дн.
    }
    .tip = Не убирать места, где кто-то был недавно, даже если провёл там мало времени.
world_trim-all = Во всех измерениях
    .tip = { world_trim-ask-all }
world_trim-hand = Отметить вручную
    .text = Выбери «{ world_trim-tool-keep }» или «{ world_trim-tool-cut }» и веди мышкой по карте. Или щёлкни по чанку и реши в его карточке.
world_trim-tool-look = Смотреть
world_trim-tool-keep = Не трогать
world_trim-tool-cut = Убрать
world_trim-tool-erase = Стереть отметки
world_trim-brush = Кисть:
world_trim-brush-frame = Рамкой
    .tip = Протяни рамку или укажи два угла щелчками. С клавиатуры — Enter на каждом углу, стрелки сдвигают центр на один чанк. Esc отменяет первый угол.
world_trim-hand-count = Закреплено: { $keep }, убрать вручную: { $cut }
world_trim-hand-clear = Сбросить отметки
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Отменить
    .tip = Отменить: { $step }
    .none = Отменять нечего.
world_trim-redo = Повторить
    .tip = Повторить: { $step }
    .none = Повторять нечего.
    .keys = { $redo } или { $also }
world_trim-undone = Отменено: { $step }
world_trim-redone = Повторено: { $step }
world_trim-undo-trimmed = Обрезка уже записана в мир — её возвращает окно «{ history-title }».
# A step; $n: the chunks it changed.
world_trim-step-keep = «{ world_trim-tool-keep }» у { $n } { $n ->
        [one] чанка
       *[other] чанков
    }
world_trim-step-cut = «{ world_trim-tool-cut }» у { $n } { $n ->
        [one] чанка
       *[other] чанков
    }
world_trim-step-erase = «{ world_trim-tool-erase }» у { $n } { $n ->
        [one] чанка
       *[other] чанков
    }
world_trim-step-rules = «{ world_trim-card-rules }» у { $n } { $n ->
        [one] чанка
       *[other] чанков
    }
world_trim-step-clear = «{ world_trim-hand-clear }»
world_trim-step-spare = «{ world_trim-spare }» у { $n } { $n ->
        [one] чанка
       *[other] чанков
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = «{ $way }»
world_trim-step-tune = изменение в «{ world_trim-tune }»
world_trim-key-stays = Останется
world_trim-key-goes = Уйдёт
world_trim-key-guarded = Не тронем: рядом важное
world_trim-key-pinned = Закреплено вручную
world_trim-key-picked = Убрать вручную
world_trim-key-important = Убрать вручную, но там важное
# $n of $all chunks of this dimension.
world_trim-plan-chunks = Уйдёт { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    } из { $all }
world_trim-plan-size = Земля мира станет меньше на { $size }
world_trim-plan-backup = Старые файлы сначала лягут в бэкап, чтобы обрезку можно было отменить.
world_trim-plan-unreadable = Не получилось прочитать чанков: { $n }. Их не трогаем.
# $n: how many chunks marked by hand have something speaking against taking them.
world_trim-warn = { $n ->
        [one] В отмеченном вручную месте есть важное
       *[other] В отмеченных вручную местах есть важное
    }
# $time: "40 мин", "3 ч".
world_trim-warn-time = Игроки были там до { $time }
# $what: a mark ("Последняя смерть: Steve").
world_trim-warn-mark = Рядом: { $what }
world_trim-warn-near = Рядом ценное
world_trim-warn-finds = Там есть: { $what }
# The warning's buttons: the chunks marked «Убрать» that have something important are left to the rules (they stay);
# the map goes to them.
world_trim-spare = Не убирать важное
    .tip = Снять отметку «{ world_trim-tool-cut }» с мест, где есть важное. Они останутся.
world_trim-show = Показать
    .tip = Показать эти места на карте
# Said over the map for a moment; $n: chunks.
world_trim-spared = { $n ->
        [one] Останется { $n } чанк с важным
        [few] Останутся { $n } чанка с важным
       *[many] Останутся { $n } чанков с важным
    }
world_trim-shown = Места с важным: { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }
world_trim-trimming = Обрезаю: { $done } из { $all }
world_trim-go = Обрезать…
    .reading = Сначала мир нужно дочитать
    .none = Нечего убирать: передвинь ползунок или отметь места вручную
    .game = Сначала закрой игру
    .elsewhere = Этот мир лежит в папке другой игры. Выбери эту игру в Modivi, и тогда его можно будет обрезать
world_trim-game-open = Игра открыта: закрой её и попробуй снова.
world_trim-done = { $n ->
        [one] Убран
       *[other] Убрано
    } { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }, земля мира стала меньше на { $size }
world_trim-skipped = Не тронуто файлов: { $n }.
world_trim-stopped = Игра открыта. Обрезка остановлена, остальные файлы не изменены.

## The question before trimming
world_trim-ask = Обрезать «{ $name }»?
world_trim-ask-what = В измерении «{ $place }» уйдёт { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }. Земля мира станет меньше на { $size }.
world_trim-ask-all = Обрезка затронет все измерения. Защищённые места сохранятся во всех измерениях. Ручной выбор на удаление действует только здесь.
world_trim-ask-again = Когда кто-то снова придёт в эти места, игра создаст их заново — такими, какими они были до игроков: без построек и следов.
world_trim-ask-backup = Старые файлы лягут в бэкап. Место на диске освободится, когда удалишь этот бэкап в окне «{ history-title }» или в «Месте на диске».
world_trim-ask-undo = Отменить можно в окне «{ history-title }». Лучше до того, как снова играть в этом мире: отмена вернёт эти части мира целиком, такими, какие они сейчас.
world_trim-ask-go = Обрезать
# The tip of the main button while it waits a few seconds: why.
world_trim-ask-wait = Подожди несколько секунд и посмотри ещё раз, что уйдёт

world_trim-close = Остановить обрезку и закрыть Modivi после записи региона? Уже сделанное можно вернуть в «{ history-title }».
world_trim-discard = Закрыть и потерять ручные отметки обрезки во всех измерениях?
world_trim-finishing = Заканчиваю запись региона…
world_trim-cancelled = Обрезка остановлена. Остальные регионы не изменены.
world_trim-busy = Подожди, пока закончатся изменения в очереди.
