# Texts of src/world/view3d/study_view.rs: «Изучить» in the 3D view — a ruler between two blocks and a frame that counts
# what lies inside it.

study_view-name = Изучить
    .tip = Линейка и рамка: сколько блоков между двумя местами, что лежит внутри рамки, где руда и что растёт.
study_view-done = Готово
    .tip = Закрыть линейку и рамку (Esc)
study_view-ruler = Линейка
study_view-frame = Рамка
# The line at the bottom of the view. $what: ruler or frame; $step: the first click or the second; $mode: flying or turning
# round a point.
study_view-hint = { $mode ->
        [fly] Наведи крестик на блок и щёлкни или нажми Enter —
       *[orbit] Щёлкни по блоку или наведи на него и нажми Enter —
    } { $what ->
        [ruler] { $step ->
            [second] это вторая точка линейки.
           *[first] это первая точка линейки.
        }
       *[frame] { $step ->
            [second] это второй угол рамки.
           *[first] это первый угол рамки.
        }
    } { $mode ->
        [fly] Esc — отпустить мышь, ещё раз Esc — закрыть.
       *[orbit] Esc — закрыть.
    }

## Told to a screen reader as a point or the frame is set.
study_view-said-point = Точка: x { $x }, y { $y }, z { $z }
study_view-said-frame = Рамка { $x } × { $y } × { $z }

## The ruler
# Over the line between the points, in the view: the distance straight.
study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
# $n: 1 or 2.
study_view-point = Точка { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Щёлкни по двум блокам — линейка покажет, сколько между ними.
# The table's heads: the difference of coordinates, and the count of blocks with both ends.
study_view-diff = Разница
study_view-with-ends = Блоков с краями
study_view-along-x = По x (восток — запад)
study_view-along-y = По y (высота)
study_view-along-z = По z (юг — север)
study_view-straight = Напрямую: { $tenth ->
        [0] { $whole } { $whole ->
            [one] блок
            [few] блока
           *[many] блоков
        }
       *[other] { $whole },{ $tenth } блока
    }
study_view-copy-points = Координаты
    .tip = Скопировать координаты обеих точек
study_view-go-second = Ко второй точке
    .tip = Вид в 3D перенесётся ко второй точке.
study_view-reset = Сбросить
study_view-copied = Скопировано

## The frame
study_view-frame-hint = Щёлкни по двум блокам — это углы рамки. Внутри посчитается всё, и то, что в толще.
study_view-frame-second = Теперь щёлкни по второму углу.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] клетка
        [few] клетки
       *[many] клеток
    }
study_view-sides = Стороны
    .tip = Сдвинуть каждую сторону рамки на точное число блоков
study_view-new = Новая рамка
    .tip = Убрать эту рамку и поставить другую
study_view-edge = Дальше рамку не поставить: там кончаются загруженные блоки. Сдвинь вид или выбери участок побольше в «{ world_map-3d-looks }».
study_view-reading = Считаю, что внутри…
# The frame's sides: their names in the table «Стороны» and on the handles in the view.
study_view-west = Запад
study_view-east = Восток
study_view-bottom = Низ
study_view-top = Верх
study_view-north = Север
study_view-south = Юг
study_view-less = { $side }: на блок меньше
study_view-more = { $side }: на блок больше
study_view-handle = { $side }: тяни, чтобы сдвинуть сторону рамки

## The tabs, with how many there are.
study_view-tab-blocks = Блоки · { $n }
study_view-tab-things = Вещи · { $n }
study_view-tab-ore = Руда · { $n }
study_view-tab-farm = Ферма

## A row of a list, as a screen reader reads it and as it is copied.
study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
# Stacks of 64 (or 16) and what is left.
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] стопка
            [few] стопки
           *[many] стопок
        }
       *[other] { $stacks } { $stacks ->
            [one] стопка
            [few] стопки
           *[many] стопок
        } и { $rest }
    }
study_view-copy-list = Скопировать списком
    .tip = Скопировать список, чтобы вставить его в заметки или в чат

## «Блоки»
# $fits: 1 if it all goes into the inventory.
study_view-total = Всего { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    }: { $slots } { $slots ->
        [one] ячейка
        [few] ячейки
       *[many] ячеек
    }{ $fits ->
        [1] , влезет в инвентарь.
       *[0] , это { $boxes } { $boxes ->
            [one] шалкер
            [few] шалкера
           *[many] шалкеров
        }.
    }
study_view-blocks-note = Посчитано, как в игре: дверь и кровать — один предмет на две клетки, двойная плита — две плиты. Воздух, вода и лава не считаются.

## «Вещи»
study_view-holders = { $n ->
        [one] { $n } хранилище
        [few] { $n } хранилища
       *[many] { $n } хранилищ
    } в рамке
study_view-things-note = Вместе с тем, что лежит в шалкерах. Щёлкни по вещи — рамка покажет, где она лежит.

## «Руда»
# Each 4 blocks of height: from $from to $to.
study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = больше всего на { $at }
study_view-ore-by-height = { $name } по высоте
study_view-ore-deep = Из них в глубинном сланце: { $n }
study_view-ore-all = Показать все руды
study_view-ore-note = В рамке видна только руда. Щёлкни по руде — останется она одна, а ниже будет видно, на какой высоте её сколько.

## «Ферма»
study_view-mobs = Животные и мобы
study_view-young = { $n ->
        [one] { $n } детёныш
        [few] { $n } детёныша
       *[many] { $n } детёнышей
    }
study_view-crops = Посадки
study_view-ripe = { $n ->
        [one] созрел { $n }
       *[other] созрело { $n }
    }
study_view-farm-note = Созревшие — те, что уже можно собрать.

study_view-saved = Всё — как при последнем сохранении мира.
