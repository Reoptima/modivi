# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Читаю світ…
world-reading-n = Читаю світ: { $done } з { $all }
world-head-land = Земля світу займає { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = Світ сервера, лише для перегляду. Земля займає { $size }
world-open-folder = Відкрити теку світу
world-tab-map = Мапа
# The tab's tip in a server's world.
world-map-about = Карта світу згори та в 3D: споруди, гравці, їхні ліжка й точка появи.
world-tab-advancements = Досягнення
world-advancements-about = Що вже досягнуто в цьому світі й що залишилося: у самій грі та в модах, у кожного гравця.
world-tab-trim = Обрізання
world-tab-copies = Копії
world-copies-about = З копії світ можна повернути таким, яким він був. Тут видно й копії, зроблені в самій грі або модами для резервних копій.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Верхній світ
world-dim-nether = Незер
world-dim-end = Енд

## The map's side: colours and height
world-legend-today = сьогодні

## Players and marks
world-player-unknown = Гравець без імені
world-mark-player = { $name }
world-mark-respawn = Ліжко або якір відродження: { $name }
world-mark-death = Остання смерть: { $name }
world-mark-spawn = Точка появи світу
world-mark-waypoint = Мітка «{ $name }»
world-mark-xaero-death = Мітка Xaero: місце смерті

## What does not appear in a world by itself
world-finds = Цінне
    .text = Те, що саме у світі не з’являється. Скрині й блоки, які гра сама ставить у спорудах, сюди не входять: вони з’являться знову. Обрізання такі місця не чіпає.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = маяк
    .line = Маяк
world-find-diamond = блок діаманта
    .line = Блок діаманта
world-find-netherite = блок незериту
    .line = Блок незериту
world-find-shulker = шалкерова коробка
    .line = Шалкерова коробка
world-find-items = скриня або діжка з речами
    .line = Скриня або діжка з речами
world-find-portal = портал Незеру
    .line = Портал Незеру
world-find-opened = відкрита скриня або діжка
    .line = Відкрита скриня або діжка

## Under the pointer
world-here-nobody = Гравців тут не було
world-here-time = Гравці були тут { $time }
world-here-unreadable = Цей чанк не вдалося прочитати: його не чіпаємо
world-here-saved = Востаннє — { $when }
world-here-size = Чанк займає { $size }
world-here-size-big = Чанк займає понад 1 МБ: він лежить у власному файлі .mcc
world-here-edge = Недобудований чанк: гра лише почала його створювати
world-minutes = { $n } хв
world-hours = { $n } год

## Structures
world-structure = { $kind ->
        [village] Село
        [mineshaft] Покинута шахта
        [stronghold] Цитадель
        [fortress] Незерська фортеця
        [bastion] Залишки бастіону
        [end_city] Місто Енду
        [mansion] Лісовий маєток
        [monument] Океанічний монумент
        [temple] Храм
        [hut] Болотна хатина
        [igloo] Іглу
        [shipwreck] Уламки корабля
        [ruins] Підводні руїни
        [trail_ruins] Руїни стежки
        [outpost] Аванпост розбійників
        [ancient_city] Стародавнє місто
        [trial_chambers] Палац випробувань
        [portal] Зруйнований портал
        [treasure] Закопаний скарб
        [fossil] Незерська скам’янілість
        [camp] Покинутий табір
       *[other] Споруда
    }
world-structure-mod = { $name } ({ $mod_name })
