# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Знайти: річ, моб, споруда, x z
# Over the list while nothing is typed.
world_find-tip = Впиши, що знайти, або місце: 120 −340
world_find-none = Нічого не знайшлося
    .text = Спробуй інше слово або місце: 120 −340
world_find-reading = Світ ще читається: потім знайдеться більше
# The first line when a place is typed.
world_find-go = Перейти до x { $x }, z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    })
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = Блоки
world_find-blocks-all = по всьому світу
world_find-blocks-twin = Разом із «{ $name }»
world_find-blocks-tip = Знайти блок по всьому світу: Modivi прочитає всі чанки цього виміру, які гра вже створила, і покаже на карті, де він лежить.
world_find-blocks-more = Ще { $n } — уточни слово
world_find-blocks-fair = У чесній грі блоки по всьому світу не шукаються
    .tip = Чесна гра показує лише те, що гравці могли побачити самі. Її вимикають кнопкою «Чесна гра» на карті.

world_find-blocks-stop = { common-stop }
    .tip = Знайдене залишиться на карті
world_find-blocks-tick = Вибрати, щоб шукати разом з іншими ({ $keys })
world_find-blocks-hint = — познач галочками ({ $keys }), щоб шукати кілька одразу
world_find-blocks-find = Шукати вибрані ({ $n })
    .tip = Знайти вибрані блоки по всьому світу: місця всіх — одним списком, від ближнього до дальнього
world_find-blocks-most = Більше { $n } одразу не знайти
world_find-said-block = { $name }, { $on ->
        [yes] з галочкою
       *[other] без галочки
    }. Вибрано: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Показано: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] Найближче місце
        [place] Найближче місце
        [spawner] Найближчий
       *[other] Найближча
    }
    .tip = { $player ->
        [yes] Найближче до гравця
       *[other] Найближче до середини мапи
    }
world_find-back = Попереднє місце
    .tip = { $player ->
        [yes] Трохи ближче до гравця
       *[other] Трохи ближче
    }
world_find-next = Наступне місце
    .tip = { $player ->
        [yes] Трохи далі від гравця
       *[other] Трохи далі
    }
world_find-at = { $k } з { $n }
world_find-said = { $what } — { $k } з { $n }
world_find-round = Це було найдальше, знову найближче
    .back = Це було найближче, тепер найдальше
world_find-off = Більше не показувати

## Structures: their sections by where they come from, their variants
world_find-source-game = Споруди гри
# $name: a datapack's name (its folder or file).
world_find-source-pack = Пакет даних «{ $name }»
world_find-source-unknown = Мод або пакет даних не знайдено
    .tip = Ці споруди лишилися у світі від мода чи пакета даних, якого вже немає в теці гри.
# On hovering a structure whose name is made from its id.
world_find-from-id = Мод не дає цій споруді назви: її взято з імені у файлах.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Звичайний вигляд
world_find-variant-n = Варіант { $n }
world_find-variant-mountain = Гори
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Літо
        [winter] Зима
        [autumn] Осінь
       *[spring] Весна
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Клацни — покажу всі такі на мапі

world_find-things-reading = Читаю скрині світу: { $n } %
world_find-things-full = У світі дуже багато речей: тут не всі
world_find-sells = Продають: { $name }
world_find-buys = Купують: { $name }
world_find-from = { $many ->
        [one] за { $n } { $n ->
            [one] смарагд
            [few] смарагди
           *[many] смарагдів
        }
       *[other] від { $n } { $n ->
            [one] смарагду
           *[other] смарагдів
        }
    }
world_find-xyz = x { $x }, z { $z }, висота { $y }
world_find-away = за { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }
world_find-spot-n = { $n } шт. · { $at }
world_find-spot-price = { $n } { $n ->
        [one] смарагд
        [few] смарагди
       *[many] смарагдів
    } · { $at }
world_find-then-mobs = Далі — у мобів, теж від найближчого
world_find-more-places = Ще { $n } { $n ->
        [one] місце
        [few] місця
       *[many] місць
    }
world_find-more-kinds = І ще { $n }: уточни слово
world_find-ahead = Зазирнути наперед
    .tip = Що продадуть наступні селяни: пораховано за зерном світу
world_find-ahead-line = { $work }, { $level }, { $n }-й · { $price }

world_find-hidden = Ще { $n } — в інших модах
world_find-show-all = Показати все
world_find-at-tip = Знак @ та назва мода — шукати лише в ньому
world_find-funnel = { suggest-title }
world_find-funnel-of = Шукати лише в моді: { $name }
world_find-ticks = Шукати лише в модах
    .text = Число — скільки знайшлося б у моді
world_find-only-mods = Лише з мода:
world_find-without-mods = Без мода:
world_find-unfilter = Прибрати фільтр
world_find-unfilter-one = Прибрати фільтр: { $name }
world_find-no-mod = Мода «{ $name }» у цьому світі немає
world_find-mod-empty = У цьому світі немає нічого з мода «{ $name }»
