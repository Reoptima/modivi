# Texts of src/world_layers.rs: how the map is coloured and its legend, what it shows over its colours, the map as a picture.

## The layers' panel: the map's colours, one at a time; the legend under the one picked
world_layers-colors = Цвета карты
world_layers-colors-blocks = Блоки
    .tip = Мир сверху, как его видно с высоты: трава, вода, песок, снег.
world_layers-colors-time = Где были игроки
    .tip = Чем теплее цвет, тем дольше здесь были игроки. Серые места — там никто не задерживался.
world_layers-colors-age = Когда тут были игроки
    .tip = Только места, где были игроки: светлые — недавно, тёмные — давно (по дню, когда игра последний раз сохраняла место). Где никто не задерживался — серые.
world_layers-colors-size = Место на диске
    .tip = Сколько места на диске занимает каждый чанк. Самые яркие — самые тяжёлые.
world_layers-colors-edges = Недостроенные края
    .tip = Оранжевые чанки игра только начала создавать: на краю мира, где кто-то прошёл или пролетел мимо. Их можно убрать без потерь — игра доделает их, когда туда придут.
world_layers-colors-biome = Биомы
world_layers-legend-little = Мало
world_layers-legend-much = Долго
# Under «Когда тут были игроки»: the grey of the places nobody stayed in; and when there are none at all.
world_layers-legend-nobody = Тут никто не задерживался
world_layers-age-nobody = Здесь пока никто не задерживался.
world_layers-legend-edge = Недостроенные чанки
# The slider under «Когда были последний раз». $days: 7, 30, 90, 180, 365, or 0 for all of the time.
world_layers-recent =
    { $days ->
        [7] Только где были за последнюю неделю
        [30] Только где были за последний месяц
        [90] Только где были за последние 3 месяца
        [180] Только где были за последние полгода
        [365] Только где были за последний год
       *[all] Все места, где кто-то был
    }
    .tip = Сдвинь влево, чтобы видеть только недавние места. Остальное станет серым.
# $name: a biome, as the game names it; $n: in how many chunks.
world_layers-biome-line = { $name }: { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }
world_layers-biome-more = И ещё { $n } { $n ->
        [one] биом
        [few] биома
       *[many] биомов
    }
# Under all the biomes, once the list is open: it folds back to those there are most of.
world_layers-biome-less = Свернуть

## The layers' panel: what the map shows over its colours, each with its sign and how many; the indented ones belong to the one above them
world_layers-layers = Поверх карты
world_layers-layer-marks = Игроки
world_layers-layer-more-marks = Кровати, смерти и метки
world_layers-layer-opened = Открытые сундуки
    .tip = Сундуки и бочки, которые игроки открыли и опустошили: следы того, что они здесь были. Число справа — в скольких чанках они есть.
world_layers-layer-structures = { world_side-structures }
# Under «Постройки» while the map is cut at a height: only those at it are drawn. $y: the height.
world_layers-at-height = Видны только те, что на высоте Y { $y }
world_layers-layer-deep = Подземные постройки
    .tip = Шахты, древние города, крепости и другие постройки под землёй, пунктиром. В срезе видны только постройки на его высоте — с этой галочкой и без неё.
world_layers-layer-spawners = Спавнеры мобов
    .tip = Тёмные клетки: места, где появляются мобы. Видны, когда карта приближена.
world_layers-layer-finds = { world-finds }
# Folded under the other switches: what few look for.
world_layers-more = Ещё
    .tip = Реже нужное: открытые сундуки, подземные постройки, спавнеры мобов.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Скрыто в честной игре
# The game's keys, as switches under «Ещё».
world_layers-f3 = Подробно у указателя (F3)
    .tip = Как экран отладки в игре (F3): у указателя координаты блока, чанк, файл региона и биом.
world_layers-borders = Границы чанков (F3+G)
    .tip = Как F3+G в игре: сетка чанков и рамки регионов на любом масштабе.
# Under the words of what is worth keeping, on hovering its switch.
world_layers-in-chunks = Число справа — в скольких чанках они есть.
# Under a switch that is on, while the map is too far out to show its things.
world_layers-closer = Приблизь карту, чтобы увидеть
world_layers-picture = Сохранить карту картинкой (F2)
    .tip = Вся карта этого измерения в цветах, которые выбраны сейчас, — картинкой в «Загрузки».
world_layers-picture-saving = Сохраняю картинку…
# $file: the picture's file name in Downloads.
world_layers-picture-saved = Картинка в «Загрузках»: { $file }
world_layers-picture-none = Здесь пока нечего сохранять.
world_layers-picture-failed = Картинку сохранить не получилось: { $error }
# The layers' panel: a button that hides everything over the map, as the game's F1 hides its screen.
world_layers-bare = Спрятать всё поверх карты (F1)
    .tip = Как F1 в игре: всё поверх карты спрячется, останется одна карта. Вернуть — F1, Esc или кнопка в углу карты.

## Under the pointer
# $y: the spawner's height.
world_layers-spawner = Спавнер мобов, высота { $y }
# A badge on the map far out that stands for several structures near each other: the rarest one's name, and how
# many more are under it (the "+n" on the badge). Then a line a kind of those under it, the rest counted together,
# and what a click does.
world_layers-group = { $name } и ещё { $n } { $n ->
        [one] постройка
        [few] постройки
       *[many] построек
    }
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Другие: { $n }
world_layers-group-zoom = Нажми — карта приблизится, и у каждой будет свой значок

world_layers-layer-traders = { world_things-group-traders }
    .tip = Жители, которые торгуют, и странствующие торговцы. Щёлкни по значку — покажу товары.
world_layers-layer-pets = Мобы с именем и питомцы
    .tip = Мобы с биркой и приручённые
