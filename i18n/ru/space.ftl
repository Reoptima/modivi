# Texts of src/space.rs: «Место на диске», what takes room and what can be freed.

# The name of the screen: its card in «Ещё», its page, the button on the main page and in tips of crashes.
space-title = Место на диске
# The card's line in «Ещё».
space-tile = Сколько занимают миры, моды и кэши, и что можно освободить.
space-about = Что занимает место в папке игры и что из этого можно убрать без потерь.
# $when: how long ago ("2 минуты назад").
space-counted = Посчитано { $when }
space-counting = Считаю…
space-again = Посчитать заново
    .tip = Перечитать все папки, а не только те, где что-то поменялось
space-first = Считаю, сколько что занимает. Ждать не нужно: это идёт в фоне.
# $size: how much ("21.4 ГБ").
space-folder = Папка игры — { $size }
space-everything = Вместе с играми других лаунчеров — { $size }
# The button that shows a file or folder in Explorer.
space-reveal = Показать в папке

## The groups of the bar
space-group-worlds = Миры
space-group-caches = Кэши и данные модов
space-group-build = Моды, ресурспаки и настройки
space-group-game = Файлы игры и лаунчера
space-group-yours = Скриншоты, карты и записи
space-group-logs = Журналы и отчёты о вылетах
space-group-modivi = Данные Modivi
space-group-other = Другое

## The marks on the rows, and what each means (on hover)
space-label-needed = нужно для игры
    .tip = Без этого игра или моды не запустятся.
space-label-regen = пересоздаётся само
    .tip = Мод или программа сделает это заново, когда понадобится. Так пишет сам мод.
space-label-leftover = остатки удалённого мода
    .tip = Мода, которому это нужно, в этой игре больше нет.
space-label-old = старое
    .tip = Давние файлы, которые больше не используются.
space-label-yours = твоё личное
    .tip = Миры, скриншоты и карты. Сами они не появятся заново, поэтому Modivi их никогда не предлагает удалить.

## What each part is. .tip: on hover; .after: what happens once it is deleted
space-what-world =
    .tip = Мир без кэшей модов: местность, игроки, вещи. Нажми «Подробнее», чтобы увидеть, что в нём.
space-what-mods = Моды
    .tip = Папка mods: моды этой игры.
space-what-packs = Ресурспаки
    .tip = Папка resourcepacks.
space-what-shaders = Шейдеры
    .tip = Папка shaderpacks.
space-what-config = Настройки модов
    .tip = Папка config: настройки модов.
space-what-versions = Версии игры
    .tip = Сама игра каждой версии, которую ставил лаунчер.
space-what-libraries = Библиотеки
    .tip = Части игры и загрузчика модов, которые скачивает лаунчер.
space-what-assets = Звуки и языки игры
    .tip = Папка assets: звуки, музыка и языки всех версий игры. Их скачивает лаунчер.
space-what-runtime = Java для игры
    .tip = Java, которую лаунчер скачал, чтобы запускать игру.
space-what-launcher = Файлы лаунчера
    .tip = Журналы, настройки и временные файлы самого лаунчера Minecraft (bin, webcache2). Что из них пересоздаётся само, неизвестно.
space-what-screenshots = Скриншоты
    .tip = Снимки, которые ты делал в игре (F2).
space-what-xaero-map = Карта Xaero's World Map
    .tip = Карта мест, где ты побывал, в мирах и на серверах. Это не кэш: сама она заново не появится.
space-what-xaero-points = Метки Xaero's Minimap
    .tip = Метки на мини-карте: дом, шахта, порталы.
space-what-journeymap = Карта JourneyMap
    .tip = Карта мест, где ты побывал, и метки на ней. Сама она заново не появится.
space-what-logs = Журналы игры
    .tip = Что игра писала о себе во время последнего запуска.
space-what-old-logs = Старые журналы игры
    .tip = Сжатые журналы прошлых запусков игры (файлы .log.gz).
    .after = Пропадут журналы прошлых запусков. Новые игра пишет сама.
space-what-crashes = Отчёты о вылетах
    .tip = Последние 10 отчётов: по ним видно, почему игра закрылась.
space-what-old-crashes = Старые отчёты о вылетах
    .tip = Все отчёты о вылетах, кроме 10 последних.
    .after = Останутся 10 последних отчётов.
space-what-backups = Копии для окна «{ history-title }»
    .tip = Сюда Modivi кладёт заменённые и убранные файлы, чтобы любое изменение можно было вернуть.
space-what-old-backups = Копии старше месяца
    .tip = Копии файлов из изменений, сделанных больше месяца назад.
    .after = Эти изменения больше нельзя будет вернуть в окне «{ history-title }».
space-what-icons = Иконки модов
    .tip = Запас картинок для списка модов.
    .after = Иконки скачаются заново, когда понадобятся.
space-what-modivi = Остальное Modivi
    .tip = Что Modivi помнит о модах и мирах, чтобы проверять быстрее.
space-what-voxy = Voxy: дальняя местность
    .tip = Voxy хранит здесь дальнюю местность этого мира, чтобы рисовать её далеко за обычной прорисовкой.
    .after = Voxy соберёт её заново сам: рядом с тобой, пока ты играешь, а весь мир сразу — командой /voxy import current в этом мире.
space-what-voxy-servers = Voxy: дальняя местность серверов
    .tip = Voxy хранит здесь дальнюю местность серверов, на которых ты играл.
    .after = Пропадёт дальняя местность серверов. Она появится снова, когда ты там поиграешь.
# $name: the mod's name ("Voxy Server Side").
space-what-vss = { $name }: запас местности
    .tip = Мод заранее готовит здесь дальнюю местность, чтобы быстрее её показывать. Сам мод пишет, что это производные данные и удалять их всегда безопасно.
    .after = Мод соберёт запас заново, когда он понадобится.
space-what-vss-client = { $name }: данные мода
    .tip = Что мод скачал с серверов, и его служебные файлы.
space-what-dh = Distant Horizons: дальняя местность
    .tip = Distant Horizons хранит здесь дальнюю местность этого мира.
    .after = Если Distant Horizons стоит в игре, он построит её заново сам.
space-what-dh-servers = Distant Horizons: дальняя местность серверов
    .tip = Distant Horizons хранит здесь дальнюю местность серверов, на которых ты играл.
    .after = Пропадёт дальняя местность серверов. Она появится снова там, где ты побываешь.
space-what-bobby = Bobby: местность серверов
    .tip = Bobby запоминает местность, которую присылал сервер, чтобы видеть дальше, чем разрешает сервер.
    .after = Пропадёт запомненная местность. Bobby запомнит её снова, когда ты там поиграешь.
space-what-fabric = Fabric: копии вложенных модов
    .tip = При каждом запуске Fabric кладёт сюда моды, вложенные в другие моды. Старые копии остаются лежать.
    .after = Fabric заново положит нужные копии при следующем запуске игры.
space-what-mixin = Mixin: копии для отладки
    .tip = Копии изменённого кода игры для поиска ошибок. Mixin сам стирает их при каждом запуске.
    .after = Ничего не пропадёт: это только копии для отладки.
# Replays and voice recordings one made. $name: the mod ("ReplayMod").
space-what-recordings = { $name }: записи
    .tip = Записи игры или голоса, которые ты сделал. Сами они заново не появятся, поэтому Modivi их не предлагает удалить.
space-what-replay-cache = ReplayMod: файлы для просмотра
    .tip = ReplayMod готовит здесь записи к просмотру и сам убирает их через неделю.
    .after = ReplayMod приготовит их заново, когда ты откроешь запись.
space-what-world-backups = Копии миров
    .tip = Копии миров, которые сделала игра или мод для копий. Если с миром что-то случится, его можно вернуть из копии. Modivi их не удаляет.
# A map drawn for the browser. $name: the mod ("BlueMap").
space-what-web-map = { $name }: карта для браузера
    .tip = Картинки карты мира, которые мод рисует, чтобы смотреть её в браузере. Мод нарисует их заново сам, но это может занять несколько часов, поэтому Modivi их не предлагает удалить.
space-what-voxelmap = Карта VoxelMap
    .tip = Карта мест, где ты побывал на серверах. Сама она заново не появится.
space-what-schematics = Схемы построек
    .tip = Схемы построек Litematica и Create. Это твоё: сами они заново не появятся.
space-what-farsight = Farsight: местность серверов
    .tip = Farsight запоминает местность, которую присылал сервер, чтобы видеть дальше.
    .after = Пропадёт запомненная местность. Farsight запомнит её снова, когда ты там поиграешь.
space-what-essential =
    .tip = Файлы мода Essential: в основном то, что он скачал, но там же его вход в аккаунты. Modivi их не трогает.
space-what-block-log = Журнал изменений блоков
    .tip = Ledger записывает, кто какой блок поставил или сломал, чтобы это можно было откатить. Сам журнал заново не появится.
space-what-other =
    .tip = Эту папку Modivi не знает. Сколько она занимает, видно, а что в ней, лучше посмотреть самому.
space-what-loose = Файлы в папке игры
    .tip = Настройки игры (options.txt), список серверов и другие файлы прямо в папке игры.
# A world's land in one dimension. $dim: its name, as the game calls it ("Незер").
space-what-terrain = Местность: { $dim }
    .tip = Блоки, существа и постройки. Это и есть сам мир.
space-what-players = Игроки
    .tip = Вещи, достижения и статистика игроков этого мира.
space-what-world-data = Данные мира
    .tip = Карты, рейды, данные модов и другое, что мир хранит о себе.
space-what-datapacks = Датапаки
    .tip = Датапаки этого мира.
space-what-world-rest = Остальное
    .tip = Остальные файлы мира: его картинка, настройки и папки модов.
# A cache that is no mod's any more: what happens once it is deleted.
space-after-leftover = Мода, которому это было нужно, в игре нет. Если поставить его снова, он сделает это заново.
# The dimensions, as the game names them.
space-dim-overworld = Обычный мир
space-dim-nether = Незер
space-dim-end = Энд
# Beside a cache: its world. $name: the world's folder.
space-in-world = в мире «{ $name }»
# In the question: a cache with its world. $what: the cache ("Voxy: дальняя местность").
space-in-world-full = { $what } в мире «{ $name }»
space-world-open = Подробнее
    .tip = Открыть окно мира: что в нём занимает место и что можно освободить

## «Можно освободить»
space-free-title = Можно освободить
space-free-hint = Только то, что пересоздаётся само, остатки удалённых модов и старое. Отметь, что убрать.
# $size: how much is ticked.
space-free-button = Освободить { $size }
space-free-none = Освобождать нечего: кэшей, которые пересоздаются сами, остатков удалённых модов и старых файлов нет.

## The question before deleting or changing a setting
# $size: how much goes.
space-ask = Удалить навсегда { $size }?
    .text = Это не попадёт в окно «{ history-title }»: вернуть будет нельзя.
space-ask-go = { common-delete-forever }
# The tip of the main button while it waits a few seconds: why.
space-ask-wait = Подожди пару секунд и посмотри, что уйдёт
space-ask-game = Сначала закрой игру
    .text = Пока игра открыта, эти файлы заняты. Кнопка откроется, когда игра закроется.
# $name: the mod.
space-ask-setting = Изменить настройку { $name }?
    .text = Старый файл настроек сохранится в окне «{ history-title }»: его можно будет вернуть.
    .ok = Изменить
# In the question: a setting and its new value. $setting: its name ("Радиус Voxy Server Side"); $then: the value.
space-ask-row = { $setting }: { $then }
# $was: the value it has now.
space-ask-was = Сейчас: { $was }
# After a cleaning. $size: how much was freed.
space-freed = Освобождено { $size }
space-locked = Не получилось удалить: файлы заняты. Закрой игру и попробуй снова.
# A batch to delete that is not one of the history's copies (only a fault could ask for it).
space-not-batch = Это не копия из окна «{ history-title }»: удалять не стану.

## Settings of mods that fill the disk. $name: the mod; $chunks: chunks; $size: how much
space-hint-land = { $name } создаёт новую местность до { $chunks } { $chunks ->
        [one] чанка
       *[other] чанков
    } вокруг игрока. Местность таких миров уже занимает { $size }.
    .more = Так пишет сам мод в своих настройках: от этого растут файлы мира. Уже созданная местность останется, что бы ты ни выбрал.
space-hint-store = { $name } хранит запас дальней местности без предела: сейчас { $size }.
    .more = Мод пишет, что такой запас бывает размером с сам мир. Это готовая дальняя местность: её можно удалить выше, мод соберёт её заново.
# $cap: the limit ("5 ГБ").
space-hint-store-cap = { $name } хранит запас дальней местности до { $cap }: сейчас { $size }.
space-hint-gen = { $name } строит дальнюю картинку для Voxy до { $chunks } { $chunks ->
        [one] чанка
       *[other] чанков
    } вокруг игрока. Картинка Voxy во всех мирах уже занимает { $size }.
    .more = [Чанки](term-chunk) мира он при этом не создаёт, так пишет сам мод: растёт только папка Voxy.
    .ticket = Он строит её через обычные [чанки](term-chunk) игры, но в мир их не сохраняет: растёт только папка Voxy.
space-hint-detail = { $name } строит подробное кольцо дальней местности шириной { $chunks } { $chunks ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }. Картинка Voxy во всех мирах уже занимает { $size }.
    .more = Мод пишет, что такое кольцо может занять несколько гигабайт на каждые 100 [чанков](term-chunk) ширины.
# The button that writes the picked value. $value: it ("256 чанков").
space-hint-set = Поставить: { $value }
# Opens Modivi's own editor of the mod's settings, at this setting.
space-hint-tune = Открыть настройки мода
    .tip = Найти эту настройку среди всех настроек мода
space-hint-file = Показать файл настроек

## The values to pick. $n: chunks
space-value-chunks = { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }
space-value-land-off = Не создавать
space-value-store-off = Выключить запас
space-value-gen-off = Не строить
space-value-ring-off = Без кольца
space-value-unlimited = Без предела
# A limit of the store. $size: it ("5 ГБ").
space-value-cap = До { $size }
# Whole gigabytes, a limit of the store.
space-gb = { $n } ГБ
# The value set now. $value: it ("512 чанков").
space-value-now = { $value }, сейчас

## What a value gives. $n: chunks; $blocks: the same in blocks; $k: how many times
space-about-now = Так сейчас.
space-about-land-off = Новая местность создаваться не будет. Вдали { $name } покажет только ту местность, которая в мире уже есть.
space-about-land = Местность будет создаваться до { $n } { $n ->
        [one] чанка
       *[other] чанков
    } вокруг, это { $blocks } { $blocks ->
        [one] блок
        [few] блока
       *[many] блоков
    } в каждую сторону.
space-about-gen = Картинка будет строиться до { $n } { $n ->
        [one] чанка
       *[other] чанков
    } вокруг, это { $blocks } { $blocks ->
        [one] блок
        [few] блока
       *[many] блоков
    } в каждую сторону.
space-about-less = Площадь в { $k } { $k ->
        [one] раз
        [few] раза
       *[many] раз
    } меньше, чем сейчас: места будет уходить меньше.
space-about-more = Площадь в { $k } { $k ->
        [one] раз
        [few] раза
       *[many] раз
    } больше, чем сейчас: места будет уходить больше.
space-about-bit-less = Площадь немного меньше, чем сейчас.
space-about-bit-more = Площадь немного больше, чем сейчас.
space-about-voxy-same = Столько же, сколько рисует Voxy.
space-about-voxy-far = Voxy рисует только до { $n } { $n ->
        [one] чанка
       *[other] чанков
    }: что дальше, займёт место, но видно не будет.
space-about-default = Так мод ставит сам, когда его только установили.
space-about-gen-off = Voxygen ничего не будет строить. Вдали будет только то, что ты видел сам.
space-about-gen-off-vss = Voxygen ничего не будет строить. Вдали будет то, что ты видел сам, и то, что прислал { $name }.
space-about-store-off = Мод перестанет хранить запас и будет готовить дальнюю местность каждый раз заново. Уже собранный запас останется на диске, пока ты его не удалишь.
space-about-unlimited = Запас растёт без предела: мод пишет, что он бывает размером с сам мир.
space-about-cap = Мод будет держать готовой не больше { $size } дальней местности, а остальную приготовит заново, когда она понадобится. Это лишняя работа для компьютера.
space-about-cap-slow = Лишнее мод убирает понемногу, а не сразу. Чтобы освободить место сразу, удали запас выше: мод соберёт его заново, но уже не больше этого.
space-about-detail-off = Без подробного кольца: сразу за радиусом пойдёт грубый горизонт.
space-about-detail = Подробное кольцо шириной { $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }.
space-about-narrower = Оно уже, чем сейчас: места займёт меньше.
space-about-wider = Оно шире, чем сейчас: места займёт больше.

## The setting in the question. $name: the mod
space-knob-land = Радиус { $name }
space-knob-store = Запас { $name }
space-knob-gen = Радиус { $name }
space-knob-detail = Подробное кольцо { $name }

## Far land, drawn: the player in the middle, and how far each thing reaches. $n: chunks; $name: the mod
space-far-title = Как устроена дальняя местность
space-far-you = Ты
space-far-view = Обычная прорисовка игры
    .line = До { $n } { $n ->
        [one] чанка
       *[other] чанков
    }. Это настоящий мир, его рисует сама игра.
space-far-voxy = Дальняя картинка Voxy
    .line = До { $n } { $n ->
        [one] чанка
       *[other] чанков
    }. Это только картинка: сам мир от неё не меняется.
space-far-vss-make = { $name } создаёт настоящую местность
    .line = До { $n } { $n ->
        [one] чанка
       *[other] чанков
    }. Это новые чанки мира: от них растут его файлы.
space-far-vss-send = { $name } присылает дальнюю местность
    .line = До { $n } { $n ->
        [one] чанка
       *[other] чанков
    }, только ту, что в мире уже есть.
space-far-gen = { $name } строит картинку для Voxy
    .line = До { $n } { $n ->
        [one] чанка
       *[other] чанков
    }. Чанки мира при этом не создаются.
    .ticket = До { $n } { $n ->
        [one] чанка
       *[other] чанков
    }, через обычные чанки, но в мир они не сохраняются.
space-far-scale = Круги не в масштабе: иначе обычная прорисовка была бы точкой.

## What each file of far land is, and what goes if it is deleted. $size: how much
space-why-title = Что это за файлы и что будет, если их удалить
space-why-land = Местность мира — { $size }
    .what = Это сам мир: всё, что ты видел и построил.
    .vss = Сюда же { $name } дописывает новую местность, которую создаёт вдали, до { $n } { $n ->
        [one] чанка
       *[other] чанков
    } вокруг.
    .after = Её Modivi удалить не предлагает: это твоё.
space-why-voxy = Дальняя картинка Voxy — { $size }
    .what = Картинка мира вдали, чтобы видеть далеко. Сам мир в ней не меняется.
    .after = Если удалить, мир останется прежним. Рядом с тобой Voxy соберёт картинку снова, пока ты играешь.
    .vss = Чтобы { $name } прислал дальнюю местность заново, в его настройках (в настройках графики) есть кнопка «Re-download Terrain».
    .gen = { $name } построит свою часть снова сам: Modivi уберёт и его список уже построенного.
space-why-store = Запас { $name } — { $size }
    .what = Готовая дальняя местность, чтобы быстрее присылать её Voxy. Сам мир от неё не меняется.
    .after = Если удалить, мир и картинка Voxy останутся прежними. Мод соберёт запас заново, когда снова будет присылать местность.
space-why-dh = Distant Horizons — { $size }
    .what = Картинка мира вдали для Distant Horizons. Сам мир в ней не меняется.
    .after = Если удалить, мир останется прежним, а Distant Horizons построит картинку заново.
# About the world's «Обрезка» tab.
space-why-trim = Обрезка и эти файлы
    .text = Обрезка убирает только чанки мира, где почти никто не бывал. Дальние картинки и запасы модов — отдельные файлы: обрезка их не трогает, и вдали всё останется видно.
    .vss = Но местность, которую создал { $name }, — это настоящие чанки: обрезка может их убрать, а мод создаст их снова, пока создание включено и радиус прежний. Поэтому сначала уменьши радиус выше.

## The main page
# $size: how much can be freed (more than 1 GB).
space-home = Можно освободить { $size }: кэши модов и старые файлы.

## The biggest files of the build: each opens its page
space-big = Самые большие моды и ресурспаки
    .hint = Если какой-то не нужен — открой его и нажми «Убрать».

## Other launchers
space-others = Другие лаунчеры
    .about = Их игры лежат в своих папках. Чтобы разобрать игру подробно, открой её здесь.
space-others-shared = Общие файлы: версии игры, библиотеки, Java
space-others-shown = открыта сейчас
space-others-open = Открыть
    .tip = Показать эту игру в Modivi
space-official = Официальный лаунчер

## Inside a world's window
space-world-total = Мир занимает { $size }
space-world-caches = из них кэши модов — { $size }
space-what-downloads = Недокачанные файлы
    .tip = Куски файлов, скачивание которых оборвалось. Если повторить, Modivi продолжит с них.
    .after = Если повторить такое скачивание, оно начнётся сначала.
