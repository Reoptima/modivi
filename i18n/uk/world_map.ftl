# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Тягни мапу мишкою, коліщатко — ближче й далі. Клацни на місце — покажу, що там.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Шари
    .tip = Кольори мапи й що на ній показати
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Чесна гра
    .on = Мапа як у виживанні: видно землю, яку гравці могли побачити, і споруди, до яких вони підходили. Решта під туманом; підземель і породжувачів немає, зріз — лише в Незері. Натисни, щоб показати все.
    .off = Показати мапу як у виживанні: туман там, куди гравці не могли зазирнути, без підземель, породжувачів і споруд, до яких вони не підходили.
# Under the pointer, over land in fair play's fog.
world_map-fog = У тумані: так далеко гравці не бачили
world_map-bare-back = Повернути все на мапу (F1 або Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Кнопки руху
    .tip = Стрілки, повороти, вище й нижче, ближче й далі — кнопками, для тих, кому незручно мишкою чи клавішами. Мишка й клавіші працюють і без них.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Підказка
    .tip = Показати або сховати підказку внизу
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Списки
    .tip = Гравці, мітки, споруди, цінне й сліди гравців
# For a screen reader: the map's name, and what is said after it.
world_map-map = Мапа світу
    .tip = Стрілки рухають мапу, плюс і мінус наближають і віддаляють, Home — до гравця, M — об’ємний вигляд. Усе, що є на мапі, є і в «Списках».
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = У цьому світі немає збереженої землі — мапі нічого показати.
    .old = Землю цього світу збережено у форматі дуже старих версій гри (до 1.2) — таку Modivi не малює.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = До гравця (Home)
    .none = У цьому вимірі гравців немає
world_map-whole = Увесь світ
world_map-nearer = Ближче (+)
world_map-farther = Далі (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Зсунути мапу ліворуч (стрілка ліворуч)
world_map-up = Зсунути мапу вгору (стрілка вгору)
world_map-down = Зсунути мапу вниз (стрілка вниз)
world_map-right = Зсунути мапу праворуч (стрілка праворуч)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Висота
world_map-height-top = Поверхня
    .tip = Земля згори, як видно з неба.
world_map-height-whole = Цілком
    .tip = Увесь Незер, без зрізу.
world_map-height-slice = Зріз
    .tip = Видно те, що під цією висотою, як у печерах на мінімапі Xaero.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = Об’ємний вигляд (M): ділянка навколо вибраного чанка (проба)
    .back = Назад до мапи (M або Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Ділянка світу в об’ємі
    .tip = Стрілки та W A S D зсувають, Q та E повертають, R та F нахиляють, плюс і мінус наближають і віддаляють, C — наблизити погляд, M або Esc — назад до мапи.
# Along the view's bottom.
world_map-3d-hint = Тягни мишкою — зсунеться, правою кнопкою — повернеться, коліщатко — ближче й далі. C — наблизити погляд, M — до мапи.
world_map-3d-making = Збираю ділянку…
world_map-3d-empty = Тут немає збереженої землі — нічого показати.
world_map-3d-unsupported = Відеокарта цього комп’ютера не може показати об’ємний вигляд.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Показати ділянку { $n } × { $n } { $n ->
            [one] чанк
            [few] чанки
           *[many] чанків
        }
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Повернути ліворуч (Q)
world_map-3d-right = Повернути праворуч (E)
world_map-3d-up = Дивитися згори (R)
world_map-3d-down = Дивитися збоку (F)
world_map-3d-move-left = Зсунути ліворуч (стрілка ліворуч або A)
world_map-3d-move-ahead = Зсунути вперед (стрілка вгору або W)
world_map-3d-move-back = Зсунути назад (стрілка вниз або S)
world_map-3d-move-right = Зсунути праворуч (стрілка праворуч або D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Дальність
    .tip = Землю навколо видно приблизно на { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    } в кожен бік. Що ближче, то легше відеокарті.
world_map-3d-reach-near = Близько
world_map-3d-reach-middle = Середньо
world_map-3d-reach-far = Далеко
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Обліт
    .tip = Камера літає навколо точки, на яку дивиться
world_map-3d-fly = Політ
    .tip = Летіти самому, як спостерігач у грі: W A S D, пробіл — вгору, Shift — вниз
# A tick while flying: off, one walks.
world_map-3d-through = Крізь блоки
    .tip = Зніми галочку (або натисни N) — політ як у творчому режимі: стіни не пускають, пробіл двічі — стати на ноги чи злетіти.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = Вигляд у 3D
    .tip = Небо й час доби, гарна графіка, що показувати і якість.
world_map-3d-sky = Небо
world_map-3d-show = Показувати
world_map-3d-quality = Якість
world_map-3d-own = Своє
world_map-3d-parts = Ділянка й дальність
world_map-3d-light-fancy = З гарною графікою світло завжди ввімкнене.
world_map-3d-hour-strip = Тягни сонце: час доби. Стрілки — на чверть години.
world_map-3d-saving = Ощадно
    .tip = Менше пам’яті й роботи для відеокарти: ділянка 8 × 8, лише ближня земля.
world_map-3d-usual = Звичайно
    .tip = Ділянка 16 × 16, уся далека земля, ближня її частина з блоків.
world_map-3d-full = Повністю
    .tip = Як «Звичайно», і землю з блоків видно набагато далі.
world_map-3d-size = Ділянка
world_map-3d-fine = Земля вдалині
    .tip = Зі справжніх блоків із текстурами та деревами — до { $n } блоків довкола (0 — лише колір і висота)
world_map-3d-fine-plain = Проста
world_map-3d-fine-blocks = З блоків
world_map-3d-fine-all = З блоків, далі
world_map-3d-things = Моби та предмети
    .tip = Тварини, монстри, селяни, стійки, рамки, картини й речі на землі — там, де їх зберегла гра.
world_map-3d-roof = Дах Незеру
    .tip = Шар корінної породи над усім Незером і те, що на ньому лежить. Без даху згори видно печери під ним.
world_map-3d-thing-baby = Дитинча
world_map-3d-thing-tame = Приручено
world_map-3d-thing-health = Здоров’я: { $n }
world_map-3d-thing-wears = Вдягнено: { $list }
world_map-3d-thing-inside = Усередині: { $list }
world_map-3d-hour = Час доби
    .tip = Лише в цьому вигляді: у самому світі нічого не змінюється.
world_map-3d-hour-plain = Завжди світло
world_map-3d-hour-world = Як у світі
world_map-3d-hour-dawn = Світанок
world_map-3d-hour-noon = День
world_map-3d-hour-dusk = Захід сонця
world_map-3d-hour-night = Ніч
world_map-3d-fancy = Гарна графіка
    .tip = Тіні від сонця, м’яке світло, хвилі й відбиття, хмари, погода. Відеокарта працює набагато більше, а Modivi займає більше пам’яті.
world_map-3d-fancy-none = Відеокарта цього комп’ютера не може показати гарну графіку.
world_map-3d-weather-clear = Ясно
world_map-3d-weather-cloudy = Хмарно
world_map-3d-weather-rain = Дощ
world_map-3d-weather-snow = Сніг
world_map-3d-shoot = Знімок вигляду без кнопок — у «Завантаження» (F2)
world_map-3d-light = Світло як у грі
    .tip = Смолоскипи, лава й вікна світять так, як збережено у світі. Зовсім темними печери не стають.
world_map-3d-moving = Вода, вогонь, листя й трава рухаються
    .tip = Поки увімкнено, відеокарта працює весь час.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Клацни — подивитися, що всередині
world_map-3d-chest-right = Права кнопка миші — подивитися, що всередині
world_map-3d-chest-player-click = Клацни — подивитися, що з собою
world_map-3d-chest-player-right = Права кнопка миші — подивитися, що з собою
world_map-3d-chest-none = Тут немає чого відкривати.
world_map-3d-chest-player = Гравець
world_map-3d-chest-worn = Вдягнено
world_map-3d-chest-hand = Друга рука
world_map-3d-chest-carried = Інвентар
world_map-3d-chest-ender = Скриня Енду
world_map-3d-chest-ender-of = Скриня Енду: { $who }
world_map-3d-chest-more = Руки та решта
world_map-3d-chest-taken = Зайнято { $n } з { $all }
world_map-3d-chest-hint = Клітинки в кутку речі — у ній щось лежить. Клацни, щоб відкрити; Esc — назад.
world_map-3d-chest-free = { $name }: порожньо
world_map-3d-chest-look = { $name } (для вигляду)
world_map-3d-chest-place = { $place ->
    [head] Голова
    [chest] Тіло
    [legs] Ноги
    [feet] Ступні
   *[hand] Друга рука
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Міцність: { $left } з { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }
world_map-3d-north = Повернути на північ
world_map-3d-surface = На поверхню
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, погляд на { $way ->
        [north] північ
        [east] схід
        [south] південь
       *[west] захід
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, погляд на { $way ->
        [north] північ
        [east] схід
        [south] південь
       *[west] захід
    }, { $speed } { $speed ->
        [one] блок
        [few] блоки
       *[many] блоків
    } за секунду
# Buttons while flying.
world_map-3d-rise = Вище (пробіл)
world_map-3d-sink = Нижче (Shift)
world_map-3d-faster = Швидше (плюс або коліщатко)
world_map-3d-slower = Повільніше (мінус або коліщатко)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Клацни на вигляд, щоб озиратися мишкою, Esc — відпустити її. W A S D — летіти, пробіл і Shift — вгору й вниз, Ctrl — швидше, коліщатко — швидкість, C — наблизити погляд, M — до мапи. { $mode ->
        [through] N — між блоками, як у творчому режимі.
       *[soars] Пробіл двічі — йти, N — крізь блоки.
    }
world_map-3d-walk-hint = Клацни на вигляд, щоб озиратися мишкою, Esc — відпустити її. W A S D — йти, пробіл — стрибок, Ctrl — бігти, Shift — крастися, C — наблизити погляд, M — до мапи. Пробіл двічі — летіти, N — крізь блоки.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Достиг
world_map-3d-grown = Виріс на { $n } %
world_map-3d-power = Сигнал: { $n } з 15
world_map-3d-honey = Мед: { $n } з { $all }
world_map-3d-zoom = Наблизити погляд (тримай C, коліщатко — сильніше)
world_map-3d-gate-none = Ніхто ще не був там, куди веде цей портал: { $place }.
world_map-3d-gate-click = Клацни — пройти крізь портал
world_map-3d-gate-right = Влети або натисни праву кнопку — пройти крізь портал
world_map-3d-live = Світ відкрито в грі: вигляд оновлюється, коли гра зберігає.
    .server = Сервер запущений: вигляд оновлюється, коли він зберігає світ.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = Тут відроджується { $who }
world_map-3d-respawn-someone = Тут чиясь точка відродження (ім’я гравця невідоме)
world_map-3d-loot = Ще не відкривали: гра покладе здобич, коли відкриють.
world_map-3d-empty-inside = Всередині порожньо
world_map-3d-more = …і ще { $n }
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } { $chunks ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }, { $faces } { $faces ->
        [one] грань
        [few] грані
       *[many] граней
    }, { $pictures } { $pictures ->
        [one] текстура
        [few] текстури
       *[many] текстур
    }, { $size } у відеокарті, зібрано за { $ms } мс

world_map-3d-trader-right = Права кнопка миші — подивитися торги
