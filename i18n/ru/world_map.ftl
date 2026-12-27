# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Тяни карту мышкой, колесо — ближе и дальше. Щёлкни по месту — покажу, что там.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Слои
    .tip = Цвета карты и что показать на ней
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Честная игра
    .on = Карта как в выживании: видна земля, которую игроки могли увидеть, и постройки, к которым они подходили. Всё остальное под туманом; подземелий и спавнеров нет, срез — только в Незере. Нажми, чтобы показать всё.
    .off = Показать карту как в выживании: туман там, куда игроки не могли заглянуть, без подземелий, спавнеров и построек, к которым они не подходили.
# Under the pointer, over land in fair play's fog.
world_map-fog = В тумане: так далеко игроки не видели
# Over a map with everything hidden (F1): the one button left, bringing it all back.
world_map-bare-back = Вернуть всё на карту (F1 или Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Кнопки движения
    .tip = Стрелки, повороты, выше и ниже, ближе и дальше — кнопками, для тех, кому неудобно мышью или клавишами. Мышь и клавиши работают и без них.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Подсказка
    .tip = Показать или спрятать подсказку внизу
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Списки
    .tip = Игроки, метки, постройки, ценное и следы игроков
# For a screen reader: the map's name, and what is said after it.
world_map-map = Карта мира
    .tip = Стрелки двигают карту, плюс и минус приближают и отдаляют, Home — к игроку, M — объёмный вид. Всё, что есть на карте, есть и в «Списках».
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = В этом мире нет сохранённой земли — карте нечего показать.
    .old = Земля этого мира сохранена в формате очень старых версий игры (до 1.2) — такую Modivi не рисует.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = К игроку (Home)
    .none = В этом измерении игроков нет
world_map-whole = Весь мир
world_map-nearer = Ближе (+)
world_map-farther = Дальше (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Сдвинуть карту влево (стрелка влево)
world_map-up = Сдвинуть карту вверх (стрелка вверх)
world_map-down = Сдвинуть карту вниз (стрелка вниз)
world_map-right = Сдвинуть карту вправо (стрелка вправо)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Высота
world_map-height-top = Поверхность
    .tip = Земля сверху, как видно с неба.
world_map-height-whole = Целиком
    .tip = Весь Незер, без среза.
world_map-height-slice = Срез
    .tip = Видно то, что под этой высотой, как в пещерах на миникарте Xaero.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = Объёмный вид (M): участок вокруг выбранного чанка (проба)
    .back = Обратно к карте (M или Esc)
# For a screen reader: the view's name, and what is said after it.
# Here and below: W A S D, Q, E, R and F are taken by their place on the keyboard, the other letters by what they write.
# So a language whose players have another keyboard names its own letters: French has Z Q S D, and A for Q.
world_map-3d-view = Участок мира в объёме
    .tip = Стрелки и W A S D двигают, Q и E поворачивают, R и F наклоняют, плюс и минус приближают и отдаляют, C — приблизить взгляд, M или Esc — обратно к карте.
# Along the view's bottom.
world_map-3d-hint = Тяни мышкой — сдвинется, правой кнопкой — повернётся, колесо — ближе и дальше. C — приблизить взгляд, M — к карте.
world_map-3d-making = Собираю участок…
world_map-3d-empty = Здесь нет сохранённой земли — показать нечего.
world_map-3d-unsupported = Видеокарта этого компьютера не может показать объёмный вид.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Показать участок { $n } × { $n } { $n ->
            [one] чанк
            [few] чанка
           *[many] чанков
        }
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Повернуть влево (Q)
world_map-3d-right = Повернуть вправо (E)
world_map-3d-up = Смотреть сверху (R)
world_map-3d-down = Смотреть сбоку (F)
world_map-3d-move-left = Сдвинуть влево (стрелка влево или A)
world_map-3d-move-ahead = Сдвинуть вперёд (стрелка вверх или W)
world_map-3d-move-back = Сдвинуть назад (стрелка вниз или S)
world_map-3d-move-right = Сдвинуть вправо (стрелка вправо или D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Дальность
    .tip = Земля вокруг видна примерно на { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    } в каждую сторону. Чем ближе, тем легче видеокарте.
world_map-3d-reach-near = Близко
world_map-3d-reach-middle = Средне
world_map-3d-reach-far = Далеко
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Облёт
    .tip = Камера летает вокруг точки, на которую смотрит
world_map-3d-fly = Полёт
    .tip = Лететь самому, как наблюдатель в игре: W A S D, пробел — вверх, Shift — вниз
# A tick while flying: off, one walks.
world_map-3d-through = Сквозь блоки
    .tip = Сними галочку (или нажми N) — полёт как в творческом режиме: стены не пускают, пробел дважды — встать на ноги или взлететь.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = Вид в 3D
    .tip = Небо и время суток, красивая графика, что показывать и качество.
world_map-3d-sky = Небо
world_map-3d-show = Показывать
world_map-3d-quality = Качество
world_map-3d-own = Своё
world_map-3d-parts = Участок и дальность
world_map-3d-light-fancy = С красивой графикой свет включён всегда.
world_map-3d-hour-strip = Тяни солнце: время суток. Стрелки — на четверть часа.
world_map-3d-saving = Экономно
    .tip = Меньше памяти и работы для видеокарты: участок 8 × 8, только ближняя земля.
world_map-3d-usual = Обычно
    .tip = Участок 16 × 16, вся дальняя земля, ближняя её часть из блоков.
world_map-3d-full = Полностью
    .tip = Как «Обычно», и земля из блоков видна намного дальше.
world_map-3d-size = Участок
world_map-3d-fine = Земля вдали
    .tip = Из настоящих блоков с картинками и деревьями — до { $n } блоков вокруг (0 — только цветом и высотой)
world_map-3d-fine-plain = Простая
world_map-3d-fine-blocks = Из блоков
world_map-3d-fine-all = Из блоков, дальше
world_map-3d-things = Мобы и предметы
    .tip = Животные, монстры, жители, стойки, рамки, картины и вещи на земле — там, где их сохранила игра.
world_map-3d-roof = Крыша Незера
    .tip = Слой бедрока над всем Незером и то, что лежит на нём. Без крыши сверху видно пещеры под ней.
world_map-3d-thing-baby = Детёныш
world_map-3d-thing-tame = Приручено
world_map-3d-thing-health = Здоровье: { $n }
world_map-3d-thing-wears = Надето: { $list }
world_map-3d-thing-inside = Внутри: { $list }
world_map-3d-hour = Время суток
    .tip = Только в этом виде: в самом мире ничего не меняется.
world_map-3d-hour-plain = Всегда светло
world_map-3d-hour-world = Как в мире
world_map-3d-hour-dawn = Рассвет
world_map-3d-hour-noon = День
world_map-3d-hour-dusk = Закат
world_map-3d-hour-night = Ночь
world_map-3d-fancy = Красивая графика
    .tip = Тени от солнца, мягкий свет, волны и отражения, облака, погода. Видеокарта работает намного больше, а Modivi занимает больше памяти.
world_map-3d-fancy-none = Видеокарта этого компьютера не может показать красивую графику.
world_map-3d-weather-clear = Ясно
world_map-3d-weather-cloudy = Облачно
world_map-3d-weather-rain = Дождь
world_map-3d-weather-snow = Снег
world_map-3d-shoot = Снимок вида без кнопок — в «Загрузки» (F2)
world_map-3d-light = Свет как в игре
    .tip = Факелы, лава и окна светят так, как сохранено в мире. Совсем тёмными пещеры не становятся.
world_map-3d-moving = Вода, огонь, листва и трава движутся
    .tip = Пока включено, видеокарта работает всё время.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Щёлкни — посмотреть, что внутри
world_map-3d-chest-right = Правая кнопка мыши — посмотреть, что внутри
world_map-3d-chest-player-click = Щёлкни — посмотреть, что с собой
world_map-3d-chest-player-right = Правая кнопка мыши — посмотреть, что с собой
world_map-3d-chest-none = Прочитать не получилось: здесь нечего открыть.
world_map-3d-chest-player = Игрок
world_map-3d-chest-worn = Надето
world_map-3d-chest-hand = Вторая рука
world_map-3d-chest-carried = Инвентарь
world_map-3d-chest-ender = Эндер-сундук
world_map-3d-chest-ender-of = Эндер-сундук: { $who }
world_map-3d-chest-more = Руки и остальное
world_map-3d-chest-taken = Занято { $n } из { $all }
world_map-3d-chest-hint = Клеточки в углу вещи — в ней что-то лежит. Щёлкни, чтобы открыть; Esc — назад.
world_map-3d-chest-free = { $name }: пусто
world_map-3d-chest-look = { $name } (для вида)
world_map-3d-chest-place = { $place ->
    [head] Голова
    [chest] Тело
    [legs] Ноги
    [feet] Ступни
   *[hand] Вторая рука
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Прочность: { $left } из { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    }
world_map-3d-north = Повернуть на север
world_map-3d-surface = К поверхности
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, взгляд на { $way ->
        [north] север
        [east] восток
        [south] юг
       *[west] запад
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, взгляд на { $way ->
        [north] север
        [east] восток
        [south] юг
       *[west] запад
    }, { $speed } { $speed ->
        [one] блок
        [few] блока
       *[many] блоков
    } в секунду
# Buttons while flying.
world_map-3d-rise = Выше (пробел)
world_map-3d-sink = Ниже (Shift)
world_map-3d-faster = Быстрее (плюс или колесо)
world_map-3d-slower = Медленнее (минус или колесо)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Щёлкни по виду — мышь будет смотреть, Esc — отпустить. W A S D — лететь, пробел и Shift — вверх и вниз, Ctrl — быстрее, колесо — скорость, C — приблизить взгляд, M — к карте. { $mode ->
        [through] N — между блоками, как в творческом режиме.
       *[soars] Пробел дважды — идти, N — сквозь блоки.
    }
world_map-3d-walk-hint = Щёлкни по виду — мышь будет смотреть, Esc — отпустить. W A S D — идти, пробел — прыжок, Ctrl — бегом, Shift — красться, C — приблизить взгляд, M — к карте. Пробел дважды — лететь, N — сквозь блоки.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Созрел
world_map-3d-grown = Вырос на { $n } %
world_map-3d-power = Сигнал: { $n } из 15
world_map-3d-honey = Мёд: { $n } из { $all }
world_map-3d-zoom = Приблизить взгляд (держи C, колесо — сильнее)
world_map-3d-gate-none = Никто ещё не был там, куда ведёт этот портал: { $place }.
world_map-3d-gate-click = Щёлкни — пройти через портал
world_map-3d-gate-right = Влети или нажми правую кнопку — пройти через портал
world_map-3d-live = Мир открыт в игре: вид обновляется, когда игра сохраняет.
    .server = Сервер запущен: вид обновляется, когда он сохраняет мир.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = Здесь возрождается { $who }
world_map-3d-respawn-someone = Здесь чья-то точка возрождения (имя игрока неизвестно)
world_map-3d-loot = Ещё не открывали: игра положит добычу, когда откроют.
world_map-3d-empty-inside = Внутри пусто
world_map-3d-more = …и ещё { $n }
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } { $chunks ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }, { $faces } { $faces ->
        [one] грань
        [few] грани
       *[many] граней
    }, { $pictures } { $pictures ->
        [one] текстура
        [few] текстуры
       *[many] текстур
    }, { $size } в видеокарте, собран за { $ms } мс

world_map-3d-trader-right = Правая кнопка мыши — посмотреть товары
