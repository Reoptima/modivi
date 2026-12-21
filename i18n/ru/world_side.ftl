# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = В этом мире ещё нет земли: в него пока не играли.

## Players and marks
world_side-players = Игроки
# $place: the dimension ("Обычный мир"); $x, $z: where they stand.
# $when: how long ago ("3 дня назад").
world_side-player-seen = Последний раз в игре { $when }
world_side-more = Подробнее
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Показать на карте
world_side-player-things = Вещи
    .tip = Что на игроке, в инвентаре и в эндер-сундуке
world_side-player-less = Свернуть
# $mode: 0 survival, 1 creative, 2 adventure, 3 spectator (the game's own words).
world_side-player-mode = { $mode ->
        [0] Режим выживания
        [1] Творческий режим
        [2] Режим приключения
        [3] Режим наблюдателя
       *[other] Режим игры неизвестен
    }
# $time: "12 ч".
world_side-player-played = В этом мире: { $time }
# $km: kilometres, with one decimal.
world_side-player-went = Путь: { $km } км — пешком, вплавь, верхом и в полёте
world_side-player-mined = Добыто блоков: { $n }, из них алмазной руды: { $diamonds }
world_side-player-fights = Мобов побеждено: { $kills }, смертей: { $deaths }
world_side-player-level = Уровень опыта: { $n }
# $list: things with how many of each: "Алмаз ×5, Факел ×64".
world_side-marks = Метки

## What does not appear in a world by itself
# $what: one of the things below; $n: in how many chunks.
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Следы игроков
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Открытые сундуки: { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }
    .text = Сундуки и бочки, которые открывали. Это не ценное, а след, что здесь были игроки: игра ставит сундуки закрытыми. Обрезка их оставляет, пока стоит галочка «Оставлять открытые сундуки».

## The chunk clicked on the map
# $x, $z: the chunk's place (in chunks, not blocks).
world_side-chunk = Чанк { $x }, { $z }
world_side-chunk-blocks = Блоки от { $x0 }, { $z0 } до { $x1 }, { $z1 }
world_side-chunk-none = Здесь нет чанка: игра его ещё не создавала
world_side-chunk-later = Это место ещё читается
world_side-chunk-spawners = Спавнеры мобов: { $n }
world_side-chunk-opened = Открытый сундук или бочка — след игроков
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Раскрасить карту: «{ $colors }»
world_side-chunk-copy = Скопировать координаты
    .short = Скопировать
    .tip = Координаты середины этого чанка: x и z. Их можно вставить куда угодно ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Скопировано: { $x } { $z }

## Structures: the game's own kinds have words of their own here (the game gives structures no names)
world_side-structures = Постройки

world_side-traders-chips = Выбери профессию: покажу этих торговцев списком и на карте
