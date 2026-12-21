# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = У цьому світі ще немає землі: у нього поки не грали.

## Players and marks
world_side-players = Гравці
world_side-player-seen = Востаннє в грі { $when }
world_side-more = Докладніше
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Показати на мапі
world_side-player-things = Речі
    .tip = Що на гравці, в інвентарі та в скрині Краю
world_side-player-less = Згорнути
world_side-player-mode = { $mode ->
        [0] Режим виживання
        [1] Режим творчости
        [2] Режим пригод
        [3] Режим спостерігача
       *[other] Режим гри невідомий
    }
world_side-player-played = У цьому світі: { $time }
world_side-player-went = Шлях: { $km } км — пішки, вплав, верхи й у польоті
world_side-player-mined = Видобуто блоків: { $n }, з них діамантової руди: { $diamonds }
world_side-player-fights = Мобів переможено: { $kills }, смертей: { $deaths }
world_side-player-level = Рівень досвіду: { $n }
world_side-marks = Мітки

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Сліди гравців
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Відкриті скрині: { $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }
    .text = Скрині й діжки, які хтось відкривав. Це не цінне, а слід, що тут були гравці: гра ставить скрині закритими. Обрізання їх залишає, поки стоїть позначка «Залишати відкриті скрині».

## The chunk clicked on the map
world_side-chunk = Чанк { $x }, { $z }
world_side-chunk-blocks = Блоки від { $x0 }, { $z0 } до { $x1 }, { $z1 }
world_side-chunk-none = Тут немає чанка: гра його ще не створювала
world_side-chunk-later = Це місце ще читається
world_side-chunk-spawners = Породжувачі монстрів: { $n }
world_side-chunk-opened = Відкрита скриня або діжка — слід гравців
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Розфарбувати мапу: «{ $colors }»
world_side-chunk-copy = Скопіювати координати
    .short = Скопіювати
    .tip = Координати середини цього чанка: x і z. Їх можна вставити будь-куди ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Скопійовано: { $x } { $z }

## Structures
world_side-structures = Споруди

world_side-traders-chips = Вибери професію: покажу цих торговців списком і на мапі
