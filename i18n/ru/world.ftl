# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Читаю мир…
# $done, $all: region files read (each holds 32 × 32 chunks).
world-reading-n = Читаю мир: { $done } из { $all }
# $size: what the world's land files take.
world-head-land = Земля мира занимает { $size }
# The same of a server's world («Свой сервер»), which has the tabs of the map and of the advancements alone.
world-head-server = Мир сервера, только для просмотра. Земля занимает { $size }
world-open-folder = Открыть папку мира
world-tab-map = Карта
# The tab's tip in a server's world.
world-map-about = Карта мира сверху и в 3D: постройки, игроки, их кровати и точка появления.
# As the game itself calls them.
world-tab-advancements = Достижения
world-advancements-about = Что уже достигнуто в этом мире и что осталось: в самой игре и в модах, у каждого игрока.
world-tab-trim = Обрезка
world-tab-copies = Копии
world-copies-about = Из копии мир можно вернуть таким, каким он был. Здесь видны и копии, сделанные в самой игре или модами для бэкапов.
# The screen «Место на диске» in «Ещё»: its own title.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Обычный мир
world-dim-nether = Незер
world-dim-end = Энд

## The map's side: colours and height
world-legend-today = сегодня

## Players and marks
world-player-unknown = Игрок без имени
world-mark-player = { $name }
world-mark-respawn = Кровать или якорь возрождения: { $name }
world-mark-death = Последняя смерть: { $name }
world-mark-spawn = Точка появления мира
world-mark-waypoint = Метка «{ $name }»
world-mark-xaero-death = Метка Xaero: место смерти

## What does not appear in a world by itself
world-finds = Ценное
    .text = То, что само в мире не появляется. Сундуки и блоки, которые игра сама ставит в постройках, сюда не входят: они появятся снова. Обрезка такие места не трогает.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = маяк
    .line = Маяк
world-find-diamond = алмазный блок
    .line = Алмазный блок
world-find-netherite = незеритовый блок
    .line = Незеритовый блок
world-find-shulker = шалкеровый ящик
    .line = Шалкеровый ящик
world-find-items = сундук или бочка с вещами
    .line = Сундук или бочка с вещами
world-find-portal = портал Незера
    .line = Портал Незера
world-find-opened = открытый сундук или бочка
    .line = Открытый сундук или бочка

## Under the pointer
world-here-nobody = Игроков здесь не было
# $time: "5 мин", "2 ч".
world-here-time = Игроки были здесь { $time }
world-here-unreadable = Этот чанк не получилось прочитать: его не трогаем
# $when: "сегодня", "3 дня назад".
world-here-saved = Последний раз — { $when }
# $size: "24 КБ".
world-here-size = Чанк занимает { $size }
world-here-size-big = Чанк занимает больше 1 МБ: он лежит в своём файле .mcc
world-here-edge = Недостроенный чанк: игра только начала его создавать
world-minutes = { $n } мин
world-hours = { $n } ч

## Structures: the game's own kinds have words of their own here (the game gives structures no names)
world-structure = { $kind ->
        [village] Деревня
        [mineshaft] Заброшенная шахта
        [stronghold] Крепость
        [fortress] Крепость Незера
        [bastion] Бастион
        [end_city] Город Энда
        [mansion] Лесной особняк
        [monument] Подводная крепость
        [temple] Храм
        [hut] Хижина ведьмы
        [igloo] Иглу
        [shipwreck] Затонувший корабль
        [ruins] Подводные руины
        [trail_ruins] Засыпанные руины
        [outpost] Аванпост разбойников
        [ancient_city] Древний город
        [trial_chambers] Камеры испытаний
        [portal] Разрушенный портал
        [treasure] Клад
        [fossil] Окаменелость Незера
        [camp] Заброшенный лагерь
       *[other] Постройка
    }
# A mod's structure: its name from its id, and the mod's name.
world-structure-mod = { $name } ({ $mod_name })
